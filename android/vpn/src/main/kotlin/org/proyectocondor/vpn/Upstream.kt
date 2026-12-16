package org.proyectocondor.vpn

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.SystemClock
import android.util.Log
import java.io.IOException
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.InetSocketAddress
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/**
 * Sends the queries the core allows to the DNS server of the phone's own network (AD-1). The app
 * is excluded from its tunnel, so these sockets cannot loop back into it.
 */
internal class Upstream(context: Context) {
    private val connectivity =
        context.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager

    // Few threads and a short queue for low-end phones; a dropped query is retried by whoever asked.
    private val pool = ThreadPoolExecutor(
        8, 8, 10, TimeUnit.SECONDS, ArrayBlockingQueue(128),
        { task -> Thread(task, "condor-mobile-dns") },
        ThreadPoolExecutor.DiscardOldestPolicy(),
    ).apply { allowCoreThreadTimeOut(true) }

    private var server: InetAddress? = null
    private var serverReadAt = 0L

    /** `answer` is not called when the resolver does not answer, as with any lost DNS packet. */
    fun resolve(query: ByteArray, answer: (ByteArray) -> Unit) = pool.execute {
        try {
            DatagramSocket().use { socket ->
                socket.soTimeout = TIMEOUT_MILLIS
                socket.connect(InetSocketAddress(server(), DNS_PORT))
                socket.send(DatagramPacket(query, query.size))
                val received = DatagramPacket(ByteArray(MAX_ANSWER), MAX_ANSWER)
                socket.receive(received)
                answer(received.data.copyOf(received.length))
            }
        } catch (error: IOException) {
            Log.w(TAG, "upstream failed: ${error.javaClass.simpleName}")
        }
    }

    fun close() {
        pool.shutdownNow()
    }

    @Synchronized
    private fun server(): InetAddress {
        val now = SystemClock.elapsedRealtime()
        server?.takeIf { now - serverReadAt < REFRESH_MILLIS }?.let { return it }
        serverReadAt = now
        val network = networks().asSequence()
            .mapNotNull { connectivity.getLinkProperties(it)?.dnsServers?.firstOrNull() }
            .firstOrNull { it.hostAddress != CondorVpnService.RESOLVER }
        return (network ?: InetAddress.getByName(FALLBACK)).also { server = it }
    }

    /** The default network first; before Android 6 there is no way to ask which one it is. */
    @Suppress("DEPRECATION")
    private fun networks(): List<Network> {
        val active = if (Build.VERSION.SDK_INT >= 23) connectivity.activeNetwork else null
        return listOfNotNull(active) + connectivity.allNetworks
    }

    private companion object {
        const val TAG = "condor-mobile"
        const val DNS_PORT = 53
        const val MAX_ANSWER = 4096
        const val TIMEOUT_MILLIS = 5_000
        const val REFRESH_MILLIS = 5_000L
        /** Used when the network names no resolver: never leave the phone without DNS. */
        const val FALLBACK = "1.1.1.1"
    }
}
