package org.proyectocondor.vpn

import android.os.ParcelFileDescriptor
import android.system.ErrnoException
import android.system.Os
import android.system.OsConstants
import android.system.StructPollfd
import android.util.Log
import java.io.FileDescriptor
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.IOException
import org.proyectocondor.core.CondorCore
import org.proyectocondor.core.DnsAction

/** Moves packets between the tunnel and the core, which decides each one. No name is logged. */
internal class Tunnel(
    private val descriptor: ParcelFileDescriptor,
    private val core: CondorCore,
    private val upstream: Upstream,
    private val onBlock: (site: String) -> Unit,
    private val onBroken: () -> Unit,
) {
    private val output = FileOutputStream(descriptor.fileDescriptor)

    // Closing a descriptor does not wake a blocked read on Android, so the loop also watches a pipe.
    private val wake: Array<FileDescriptor> = Os.pipe()
    private val thread = Thread(::run, "condor-mobile-tunnel")

    @Volatile private var closing = false

    fun start() = thread.start()

    fun close() {
        closing = true
        try {
            Os.write(wake[1], ByteArray(1), 0, 1)
            thread.join(1_000)
            Os.close(wake[0])
            Os.close(wake[1])
            descriptor.close()
        } catch (error: ErrnoException) {
            Log.w(TAG, "close: ${error.message}")
        } catch (error: IOException) {
            Log.w(TAG, "close: ${error.message}")
        }
    }

    private fun run() {
        val input = FileInputStream(descriptor.fileDescriptor)
        val buffer = ByteArray(MAX_PACKET)
        val watched = arrayOf(poll(descriptor.fileDescriptor), poll(wake[0]))
        try {
            while (!closing) {
                Os.poll(watched, -1)
                if (closing) break
                val length = input.read(buffer)
                if (length < 0) break
                if (length > 0) handle(buffer.copyOf(length))
            }
        } catch (error: ErrnoException) {
            Log.e(TAG, "tunnel: ${error.message}")
        } catch (error: IOException) {
            Log.e(TAG, "tunnel: ${error.message}")
        }
        // A tunnel nobody reads would swallow every DNS query: take it down (CLAUDE.md rule 5).
        if (!closing) onBroken()
    }

    private fun handle(packet: ByteArray) {
        when (val action = core.handleDnsPacket(packet)) {
            is DnsAction.Reply -> write(action.packet)
            is DnsAction.Forward -> upstream.resolve(action.query) { answer ->
                if (!closing) core.relayAnswer(packet, answer)?.let(::write)
            }
            DnsAction.Ignore -> Unit
        }
        core.takeBlockNotice()?.let(onBlock)
    }

    @Synchronized
    private fun write(packet: ByteArray) {
        try {
            output.write(packet)
        } catch (error: IOException) {
            Log.w(TAG, "write: ${error.message}")
        }
    }

    private fun poll(descriptor: FileDescriptor) = StructPollfd().apply {
        fd = descriptor
        events = OsConstants.POLLIN.toShort()
    }

    private companion object {
        const val TAG = "condor-mobile"
        const val MAX_PACKET = 32_767
    }
}
