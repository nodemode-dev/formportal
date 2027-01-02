package ai.nodemode.formportal

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import java.io.File
import java.io.FileInputStream

object Files {
    const val STATUS = "ai.nodemode.formportal.PACKAGE_STATUS"
    const val TOKEN = "token"
    private val plainPackage = Regex("^[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*)+$")

    fun plain(identifier: String): Boolean = plainPackage.matches(identifier)

    fun installedVersion(context: Context, identifier: String): String? = runCatching {
        context.packageManager.getPackageInfo(identifier, PackageManager.PackageInfoFlags.of(0)).versionName ?: ""
    }.getOrNull()

    fun packageOf(context: Context, apk: File): String? =
        context.packageManager.getPackageArchiveInfo(apk.absolutePath, PackageManager.PackageInfoFlags.of(0))?.packageName

    fun launch(context: Context, identifier: String): Boolean {
        val start = context.packageManager.getLaunchIntentForPackage(identifier) ?: return false
        context.startActivity(start.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        return true
    }

    private fun receiver(context: Context, token: Int): PendingIntent {
        val back = Intent(STATUS).setPackage(context.packageName).putExtra(TOKEN, token)
        return PendingIntent.getBroadcast(context, token, back, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE)
    }

    fun install(context: Context, apk: File, identifier: String, token: Int) {
        val installer = context.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply {
            setAppPackageName(identifier)
            setSize(apk.length())
            setInstallReason(PackageManager.INSTALL_REASON_USER)
        }
        val id = installer.createSession(params)
        val session = runCatching { installer.openSession(id) }.getOrElse {
            runCatching { installer.abandonSession(id) }
            throw it
        }
        session.use {
            try {
                FileInputStream(apk).use { input ->
                    session.openWrite("base.apk", 0, apk.length()).use { out ->
                        input.copyTo(out)
                        session.fsync(out)
                    }
                }
                session.commit(receiver(context, token).intentSender)
            } catch (failed: Exception) {
                runCatching { session.abandon() }
                throw failed
            }
        }
    }

    fun uninstall(context: Context, identifier: String, token: Int) {
        context.packageManager.packageInstaller.uninstall(identifier, receiver(context, token).intentSender)
    }
}
