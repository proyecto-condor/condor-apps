package org.proyectocondor.vpn

import android.content.Context
import java.io.File
import java.util.TimeZone
import org.proyectocondor.core.CoreConfig
import org.proyectocondor.core.Resolver
import org.proyectocondor.core.Submission

/** The core's config: the files it needs on disk and what this build can send. */
internal fun coreConfig(context: Context): CoreConfig {
    val kept = File(context.filesDir, "core").apply { mkdirs() }
    val shipped = shippedFolder(context)
    val apiBase = BuildConfig.CONDOR_API_BASE
    return CoreConfig(
        listPath = File(kept, "list").path,
        sourcePath = File(shipped, "threat-list.txt").path,
        resolver = Resolver.UPSTREAM,
        utcOffsetSeconds = TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 1_000,
        sharedFolder = kept.path,
        popularPath = File(shipped, "popular-domains.bin").path,
        submission = if (apiBase.isEmpty()) Submission.Off else Submission.Http(apiBase),
        contributeBrowsing = Flag.contribution(context).isOn,
    )
}

/** The core reads paths, not Android assets: they are copied out once per installed version. */
private fun shippedFolder(context: Context): File {
    val installed = context.packageManager.getPackageInfo(context.packageName, 0).lastUpdateTime
    val folder = File(context.filesDir, "shipped-$installed")
    if (!folder.isDirectory) {
        context.filesDir.listFiles { file -> file.name.startsWith("shipped-") }
            ?.forEach { it.deleteRecursively() }
        val partial = File(context.filesDir, "shipped-partial").apply { mkdirs() }
        for (name in listOf("threat-list.txt", "popular-domains.bin")) {
            context.assets.open(name).use { input ->
                File(partial, name).outputStream().use { input.copyTo(it) }
            }
        }
        partial.renameTo(folder)
    }
    return folder
}
