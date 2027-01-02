package ai.nodemode.formportal

import android.content.Context
import java.io.File
import java.util.concurrent.TimeUnit

class Engine(private val context: Context) {
    class Failed(message: String) : Exception(message)

    private val program = File(context.applicationInfo.nativeLibraryDir, "libformportal_cli.so")
    val root: File = File(context.filesDir, "FormPortal").apply { mkdirs() }
    val downloads: File = File(context.cacheDir, "downloads").apply { mkdirs() }
    private val percent = Regex("""(\d+)% of (\d+) bytes""")

    fun available(): Boolean = program.canExecute()

    private fun collect(args: List<String>, progress: ((Long, Long) -> Unit)?): String {
        val builder = ProcessBuilder(listOf(program.absolutePath) + args)
        builder.environment().apply {
            put("FORMPORTAL_ROOT", root.absolutePath)
            put("HOME", context.filesDir.absolutePath)
            put("TMPDIR", context.cacheDir.absolutePath)
        }
        builder.directory(context.filesDir)
        val process = builder.start()
        val lines = mutableListOf<String>()
        val reader = Thread {
            val stream = process.errorStream.bufferedReader()
            val part = StringBuilder()
            fun end() {
                val text = part.toString().trim()
                part.setLength(0)
                if (text.isEmpty()) return
                val m = percent.matchEntire(text)
                if (m != null) {
                    val total = m.groupValues[2].toLong()
                    progress?.invoke(total * m.groupValues[1].toLong() / 100, total)
                } else {
                    synchronized(lines) { lines.add(text) }
                }
            }
            while (true) {
                val c = stream.read()
                if (c < 0) break
                if (c == '\r'.code || c == '\n'.code) end() else part.append(c.toChar())
            }
            end()
        }.apply { start() }
        val out = process.inputStream.bufferedReader().readText()
        reader.join()
        if (!process.waitFor(15, TimeUnit.MINUTES)) {
            process.destroy()
            throw Failed("FormPortal's engine did not finish in time")
        }
        if (process.exitValue() != 0) {
            throw Failed(synchronized(lines) { lines.lastOrNull() } ?: "FormPortal's engine stopped without saying why")
        }
        return out
    }

    fun sweep() {
        downloads.listFiles { file -> file.extension == "apk" }?.forEach { it.delete() }
    }

    fun run(args: List<String>): String = collect(args, null)

    fun fetch(args: List<String>, progress: (Long, Long) -> Unit): String =
        collect(listOf("fetch") + args + listOf("--to", downloads.absolutePath), progress)
}
