package org.proyectocondor.vpn

import android.content.Context
import java.io.File

/**
 * A yes/no choice of the person, kept as a file: the screen and the service are two processes,
 * and SharedPreferences are not safe across them.
 */
class Flag private constructor(private val file: File) {
    var isOn: Boolean
        get() = file.exists()
        set(value) {
            if (value) file.createNewFile() else file.delete()
        }

    companion object {
        /** The person turned protection on, so it comes back after a restart. */
        fun protection(context: Context) = Flag(File(context.filesDir, "protection-on"))

        /** "Enviar sitios nuevos para revisión", off by default (ADR 0010). */
        fun contribution(context: Context) = Flag(File(context.filesDir, "contribute-browsing"))
    }
}
