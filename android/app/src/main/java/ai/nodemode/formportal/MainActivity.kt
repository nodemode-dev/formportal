package ai.nodemode.formportal

import android.annotation.SuppressLint
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageInstaller
import android.content.res.Configuration
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.provider.Settings
import android.view.InputDevice
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.webkit.WebViewAssetLoader
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger

class MainActivity : AppCompatActivity() {
    private lateinit var root: FrameLayout
    private var web: WebView? = null
    private val io = Executors.newFixedThreadPool(3)
    private val tokens = AtomicInteger(1)
    private val waiting = HashMap<Int, (Result<Unit>) -> Unit>()
    private var allowWait: ((Boolean) -> Unit)? = null
    private val identifiers = LinkedHashMap<String, String>()
    private val stable = HashMap<String, Pair<String, JSONObject?>>()
    @Volatile private var fetched: Pair<List<String>, Long>? = null
    private val engine get() = (application as FormportalApp).engine
    private val prefs by lazy { getSharedPreferences("formportal", MODE_PRIVATE) }

    private val statuses = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            val token = intent.getIntExtra(Files.TOKEN, 0)
            when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
                PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                    val confirm = if (Build.VERSION.SDK_INT >= 33) intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java)
                        else @Suppress("DEPRECATION") intent.getParcelableExtra(Intent.EXTRA_INTENT)
                    if (confirm != null) runCatching { startActivity(confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }.onFailure { settle(token, Result.failure(it)) }
                }
                PackageInstaller.STATUS_SUCCESS -> settle(token, Result.success(Unit))
                PackageInstaller.STATUS_FAILURE_ABORTED -> settle(token, Result.failure(Engine.Failed("cancelled on Android's confirm screen")))
                else -> settle(token, Result.failure(Engine.Failed(intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE) ?: "Android did not finish it")))
            }
        }
    }

    private fun settle(token: Int, result: Result<Unit>) {
        val done = synchronized(waiting) { waiting.remove(token) } ?: return
        done(result)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        root = FrameLayout(this).apply { setBackgroundColor(Color.rgb(5, 5, 5)) }
        setContentView(root)
        ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                val view = web
                if (view != null && view.canGoBack()) view.goBack() else moveTaskToBack(true)
            }
        })
        ContextCompat.registerReceiver(this, statuses, IntentFilter(Files.STATUS), ContextCompat.RECEIVER_NOT_EXPORTED)
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
            say(getString(R.string.webview_old))
            return
        }
        open()
    }

    override fun onResume() {
        super.onResume()
        val waitingFor = allowWait ?: return
        allowWait = null
        waitingFor(packageManager.canRequestPackageInstalls())
    }

    override fun onDestroy() {
        runCatching { unregisterReceiver(statuses) }
        web?.let {
            root.removeView(it)
            it.destroy()
        }
        web = null
        super.onDestroy()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        val form = JSONObject.quote(form())
        web?.evaluateJavascript("window.__FORM_PLATFORM__&&(window.__FORM_PLATFORM__.form=$form);document.documentElement.setAttribute('data-form',$form);", null)
    }

    private fun say(text: String) {
        root.removeAllViews()
        root.addView(TextView(this).apply {
            setTextColor(Color.rgb(237, 237, 237))
            textSize = 16f
            setPadding(48, 48, 48, 48)
            this.text = text
        })
    }

    private fun pointer(): Boolean = InputDevice.getDeviceIds().any { id ->
        InputDevice.getDevice(id)?.let { it.supportsSource(InputDevice.SOURCE_MOUSE) || it.supportsSource(InputDevice.SOURCE_TOUCHPAD) } == true
    }

    private fun form(): String {
        val width = resources.configuration.screenWidthDp
        return when {
            width >= 1024 && pointer() -> "desktop"
            width >= 600 -> "tablet"
            else -> "phone"
        }
    }

    private fun shim(): String {
        val form = JSONObject.quote(form())
        return """
            (function () {
              var d = document.documentElement;
              d.setAttribute('data-titlebar', 'android');
              d.setAttribute('data-form', $form);
              window.__FORM_PLATFORM__ = { os: 'android', form: $form };
              var waiting = {}, listeners = {}, next = 1;
              window.__formportalAndroidReply = function (id, ok, text) {
                var w = waiting[id]; if (!w) return; delete waiting[id];
                var value = JSON.parse(text);
                if (ok) w[0](value); else w[1](new Error(String(value)));
              };
              window.__formportalAndroidEvent = function (name, text) {
                var payload = JSON.parse(text);
                (listeners[name] || []).slice().forEach(function (h) { h({ payload: payload }); });
              };
              window.__FORMPORTAL_ANDROID__ = {
                core: { invoke: function (cmd, args) {
                  return new Promise(function (resolve, reject) {
                    var id = next++; waiting[id] = [resolve, reject];
                    FormportalAndroid.invoke(id, cmd, JSON.stringify(args || {}));
                  });
                } },
                event: { listen: function (name, handler) {
                  (listeners[name] = listeners[name] || []).push(handler);
                  return Promise.resolve(function () { var l = listeners[name] || []; var i = l.indexOf(handler); if (i >= 0) l.splice(i, 1); });
                } }
              };
            })();
        """.trimIndent()
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun open() {
        val loader = WebViewAssetLoader.Builder().addPathHandler("/", WebViewAssetLoader.AssetsPathHandler(this)).build()
        val view = WebView(this)
        web = view
        view.setBackgroundColor(Color.rgb(5, 5, 5))
        view.visibility = View.INVISIBLE
        view.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            setSupportMultipleWindows(false)
            setSupportZoom(false)
            builtInZoomControls = false
            displayZoomControls = false
            textZoom = 100
            userAgentString = "$userAgentString FormPortal-Android/${BuildConfig.VERSION_NAME}"
        }
        WebViewCompat.addDocumentStartJavaScript(view, shim(), setOf(ORIGIN))
        view.addJavascriptInterface(Bridge(), "FormportalAndroid")
        view.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? = loader.shouldInterceptRequest(request.url)

            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                if (ours(request.url)) return false
                if (request.url.scheme == "https") runCatching { startActivity(Intent(Intent.ACTION_VIEW, request.url).addCategory(Intent.CATEGORY_BROWSABLE)) }
                return true
            }

            override fun onPageFinished(view: WebView, url: String?) {
                if (ours(Uri.parse(url ?: ""))) view.visibility = View.VISIBLE
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                root.removeView(view)
                view.destroy()
                web = null
                recreate()
                return true
            }
        }
        root.addView(view, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        view.loadUrl("$ORIGIN/${prefs.getString("page", "index.html")}")
    }

    private fun ours(uri: Uri): Boolean = uri.scheme == "https" && uri.host == Uri.parse(ORIGIN).host

    private fun reply(id: Int, result: Result<Any?>) {
        val text = result.fold({ value ->
            when (value) {
                null -> "null"
                is JSONObject, is JSONArray -> value.toString()
                is String -> if (value.trimStart().let { it.startsWith("{") || it.startsWith("[") }) value else JSONObject.quote(value)
                else -> value.toString()
            }
        }, { JSONObject.quote(it.message ?: it.javaClass.simpleName) })
        runOnUiThread { web?.evaluateJavascript("window.__formportalAndroidReply($id, ${result.isSuccess}, ${JSONObject.quote(text)})", null) }
    }

    private fun emit(name: String, payload: JSONObject) {
        runOnUiThread { web?.evaluateJavascript("window.__formportalAndroidEvent(${JSONObject.quote(name)}, ${JSONObject.quote(payload.toString())})", null) }
    }

    private fun source(args: JSONObject): List<String> {
        val words = mutableListOf("--source", args.optString("url").ifBlank { DEFAULT_CATALOG })
        if (args.optBoolean("allowUnsigned")) words.add("--allow-unsigned")
        return words
    }

    private fun remember(text: String): String {
        val products = runCatching { JSONObject(text).optJSONArray("products") }.getOrNull() ?: return text
        synchronized(identifiers) {
            for (i in 0 until products.length()) {
                val p = products.optJSONObject(i) ?: continue
                val id = p.optString("id")
                val identifier = p.optString("identifier")
                if (id.isNotEmpty() && Files.plain(identifier)) identifiers[id] = identifier
                val release = p.optJSONObject("channels")?.optJSONObject("stable")
                if (release != null) {
                    val apk = release.optJSONArray("artifacts")?.let { list -> (0 until list.length()).mapNotNull { list.optJSONObject(it) }.firstOrNull { it.optString("platform") == "android" && it.optString("arch") == "arm64" } }
                    stable[id] = release.optString("version") to apk?.put("notes", release.optString("notes"))
                }
            }
        }
        return text
    }

    private fun catalog(args: JSONObject): String {
        val from = source(args)
        val text = remember(engine.run(listOf("catalog") + from))
        fetched = from to SystemClock.elapsedRealtime()
        return text
    }

    private fun known() {
        if (synchronized(identifiers) { identifiers.isNotEmpty() }) return
        runCatching { remember(engine.run(listOf("catalog", "--kept"))) }
    }

    private fun identifier(product: String): String {
        known()
        return synchronized(identifiers) { identifiers[product] } ?: throw Engine.Failed("$product is not in the catalogue FormPortal has")
    }

    private fun installedPackage(product: String, listed: String): String? {
        val learned = prefs.getString(PACKAGE + product, null)
        listOfNotNull(learned, listed).firstOrNull { EngineProvider.installed(this, it) }?.let { return it }
        return "$FAMILY.$product".takeIf { EngineProvider.installed(this, it) && EngineProvider.sameSigner(this, it) }
    }

    private fun installedPackage(product: String): String =
        installedPackage(product, identifier(product)) ?: throw Engine.Failed("$product is not installed")

    private fun record(product: String, version: String): JSONObject =
        JSONObject().put("product", product).put("channel", "stable").put("current", JSONObject().put("version", version)).put("previous", JSONObject.NULL)

    private fun installs(): JSONArray {
        known()
        val out = JSONArray()
        val list = synchronized(identifiers) { identifiers.toList() }
        for ((product, identifier) in list) {
            if (identifier == packageName) continue
            installedPackage(product, identifier)?.let { Files.installedVersion(this, it) }?.let { out.put(record(product, it)) }
        }
        return out
    }

    private fun newer(candidate: String, current: String): Boolean {
        fun parts(v: String) = v.trim().removePrefix("v").substringBefore('+').substringBefore('-').split('.').map { it.toIntOrNull() ?: 0 }
        val a = parts(candidate)
        val b = parts(current)
        for (i in 0 until maxOf(a.size, b.size)) {
            val x = a.getOrElse(i) { 0 }
            val y = b.getOrElse(i) { 0 }
            if (x != y) return x > y
        }
        return false
    }

    private fun updates(): JSONArray {
        val out = JSONArray()
        val have = installs()
        for (i in 0 until have.length()) {
            val row = have.getJSONObject(i)
            val product = row.getString("product")
            val current = row.getJSONObject("current").getString("version")
            val (version, apk) = synchronized(identifiers) { stable[product] } ?: continue
            if (apk == null || !newer(version, current)) continue
            out.put(JSONObject().put("product", product).put("channel", "stable").put("from", current).put("to", version).put("bytes", apk.optLong("bytes")).put("notes", apk.optString("notes")).put("open", false).put("automatic", false).put("later", false))
        }
        return out
    }

    private fun termuxAgents(): JSONArray {
        val lock = Object()
        var state: Termux.State? = null
        Termux.probe(this) { s -> synchronized(lock) { state = s; lock.notifyAll() } }
        synchronized(lock) { while (state == null) lock.wait() }
        val seen = state!!
        val out = JSONArray()
        if (seen.ready()) {
            seen.found.forEach { out.put(JSONObject().put("client", it.id).put("label", it.label).put("path", "termux").put("hint", JSONObject.NULL)) }
        } else {
            val steps = listOf(seen.note).filter { it.isNotBlank() } + Termux.STEPS
            out.put(JSONObject().put("client", "termux").put("label", "Termux").put("path", JSONObject.NULL).put("hint", steps.joinToString(" ")))
        }
        return out
    }

    private fun allowed(): Boolean {
        if (packageManager.canRequestPackageInstalls()) return true
        val lock = Object()
        var answer = false
        var done = false
        runOnUiThread {
            val settings = Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName"))
            val finish = { ok: Boolean -> synchronized(lock) { answer = ok; done = true; lock.notifyAll() } }
            val go = {
                allowWait = finish
                runCatching { startActivity(settings) }.onFailure { allowWait = null; finish(false) }
            }
            if (prefs.getBoolean("guided", false)) {
                go()
            } else {
                AlertDialog.Builder(this)
                    .setTitle(R.string.unknown_title)
                    .setMessage(R.string.unknown_body)
                    .setPositiveButton(R.string.unknown_open) { _, _ ->
                        prefs.edit().putBoolean("guided", true).apply()
                        go()
                    }
                    .setNegativeButton(R.string.unknown_later) { _, _ -> finish(false) }
                    .setOnCancelListener { finish(false) }
                    .show()
            }
        }
        synchronized(lock) { while (!done) lock.wait() }
        return answer
    }

    private fun await(start: (Int) -> Unit) {
        val token = tokens.getAndIncrement()
        val lock = Object()
        var outcome: Result<Unit>? = null
        synchronized(waiting) { waiting[token] = { r -> synchronized(lock) { outcome = r; lock.notifyAll() } } }
        start(token)
        synchronized(lock) { while (outcome == null) lock.wait() }
        outcome!!.getOrThrow()
    }

    private fun hand(got: JSONObject, product: String): String {
        if (got.optString("kind") != "apk") throw Engine.Failed("the catalogue's Android file for $product is not an APK")
        val apk = File(got.getString("file"))
        try {
            val inside = Files.packageOf(this, apk) ?: throw Engine.Failed("Android could not read ${apk.name}")
            if ((inside == packageName) != (product == SELF)) throw Engine.Failed("${apk.name} holds $inside, which is not $product")
            await { token -> Files.install(this, apk, inside, token) }
            return inside
        } finally {
            apk.delete()
        }
    }

    private fun selfUpdateCheck(args: JSONObject): JSONObject {
        val last = fetched
        if (last == null || last.first != source(args) || SystemClock.elapsedRealtime() - last.second > FRESH) catalog(args)
        val (version, apk) = synchronized(identifiers) { stable[SELF] } ?: ("" to null)
        val offered = apk != null && newer(version, BuildConfig.VERSION_NAME)
        return JSONObject()
            .put("configured", true)
            .put("current", BuildConfig.VERSION_NAME)
            .put("available", if (offered) version else JSONObject.NULL)
            .put("notes", if (offered) apk?.optString("notes") else JSONObject.NULL)
            .put("action", if (offered) "install" else "none")
            .put("page", DOWNLOAD_PAGE)
            .put("asks_password", false)
    }

    private fun selfUpdateInstall() {
        if (!allowed()) throw Engine.Failed(getString(R.string.unknown_again))
        val version = synchronized(identifiers) { stable[SELF] }?.first.orEmpty()
        val stage = { step: String, have: Long, total: Long ->
            emit("self-update", JSONObject().put("version", version).put("step", step).put("have", have).put("total", total))
        }
        val from = fetched?.first ?: source(JSONObject())
        val got = JSONObject(engine.fetch(listOf(SELF, "--channel", "stable") + from) { have, total -> stage("download", have, total) })
        stage("install", got.optLong("bytes"), got.optLong("bytes"))
        hand(got, SELF)
    }

    private fun install(args: JSONObject): JSONObject {
        val product = args.getString("product")
        if (identifier(product) == packageName) throw Engine.Failed("FormPortal updates itself: use Check for a newer FormPortal in the File menu")
        if (!allowed()) throw Engine.Failed(getString(R.string.unknown_again))
        val words = mutableListOf(product, "--channel", args.optString("channel").ifBlank { "stable" })
        if (!args.isNull("version") && args.optString("version").isNotBlank()) words += listOf("--version", args.getString("version"))
        val got = JSONObject(engine.fetch(words + source(args)) { have, total ->
            emit("install-progress", JSONObject().put("product", product).put("channel", "stable").put("have", have).put("total", total))
        })
        emit("install-step", JSONObject().put("product", product).put("channel", "stable").put("step", "unpack").put("detail", File(got.getString("file")).name))
        val inside = hand(got, product)
        prefs.edit().putString(PACKAGE + product, inside).apply()
        return record(product, Files.installedVersion(this, inside) ?: got.optString("version"))
    }

    inner class Bridge {
        @JavascriptInterface
        fun invoke(id: Int, cmd: String, raw: String) {
            io.execute {
                val result = runCatching {
                    val args = runCatching { JSONObject(raw) }.getOrDefault(JSONObject())
                    when (cmd) {
                        "platform" -> JSONObject().put("os", "android").put("arch", "arm64")
                        "notices" -> assets.open("THIRD-PARTY-NOTICES.txt").bufferedReader().readText()
                        "catalog" -> catalog(args)
                        "catalog_kept" -> remember(engine.run(listOf("catalog", "--kept") + source(args)))
                        "benchmarks" -> JSONObject(engine.run(listOf("benchmarks", "--view") + (if (args.optBoolean("ask")) listOf("--ask-site") else emptyList()) + (if (args.optBoolean("again")) listOf("--again") else emptyList())))
                        "installs" -> installs()
                        "updates" -> updates()
                        "install" -> install(args)
                        "open" -> if (Files.launch(this@MainActivity, installedPackage(args.getString("product")))) 0 else throw Engine.Failed("Android has no way to open it")
                        "remove" -> {
                            val name = installedPackage(args.getString("product"))
                            await { token -> Files.uninstall(this@MainActivity, name, token) }
                            null
                        }
                        "self_update_check" -> selfUpdateCheck(args)
                        "self_update_install" -> {
                            selfUpdateInstall()
                            null
                        }
                        "assistant_agents" -> termuxAgents()
                        "assistant_ask" -> {
                            val client = args.optString("client")
                            val agent = Termux.AGENTS.firstOrNull { it.id == client } ?: throw Engine.Failed(getString(R.string.not_on_android))
                            if (!Termux.start(this@MainActivity, client)) throw Engine.Failed(Termux.STEPS.joinToString(" "))
                            JSONObject().put("client", client).put("answer", getString(R.string.termux_started, agent.label))
                        }
                        "still_open", "closes_first", "later_list", "auto_update" -> JSONArray()
                        "open_web" -> {
                            val url = Uri.parse(args.optString("url"))
                            if (url.scheme != "https") throw Engine.Failed("FormPortal opens only https pages")
                            startActivity(Intent(Intent.ACTION_VIEW, url).addCategory(Intent.CATEGORY_BROWSABLE).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
                            null
                        }
                        "preferences" -> JSONObject(engine.run(listOf("preferences"))).getJSONObject("preferences")
                        "set_preferences" -> {
                            val saved = synchronized(prefs) { JSONObject(engine.run(listOf("preferences", "--json", args.getJSONObject("preferences").toString()))) }
                            prefs.edit().putString("page", saved.getString("page")).apply()
                            null
                        }
                        "app_ready", "set_window_title", "set_app_icon", "menu_set" -> null
                        "policy" -> null
                        "launch_package" -> null
                        else -> throw Engine.Failed(getString(R.string.not_on_android))
                    }
                }
                reply(id, result)
            }
        }
    }

    companion object {
        const val ORIGIN = "https://appassets.androidplatform.net"
        const val DEFAULT_CATALOG = "https://dl.formai.tools/catalog/apps.json"
        const val DOWNLOAD_PAGE = "https://formai.tools/download/"
        const val SELF = "formai"
        const val FAMILY = "ai.nodemode"
        const val PACKAGE = "package."
        const val FRESH = 90_000L
    }
}
