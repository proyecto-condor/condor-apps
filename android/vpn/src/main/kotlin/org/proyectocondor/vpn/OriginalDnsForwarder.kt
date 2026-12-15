package org.proyectocondor.vpn

import java.io.Closeable
import java.io.IOException
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetSocketAddress
import java.net.PortUnreachableException
import java.net.SocketTimeoutException
import java.util.concurrent.TimeUnit

/** One outstanding request; no query names, payloads or resolver addresses are logged. */
class OriginalDnsForwarder(
    resolvers: List<InetSocketAddress>,
    private val bindAndProtect: (DatagramSocket) -> Unit,
) : Closeable {
    private val resolvers = resolvers.toList()
    @Volatile private var socket: DatagramSocket? = null
    @Volatile private var closed = false

    fun exchange(query: ByteArray): ByteArray {
        if (closed || query.size !in 12..65507 || resolvers.isEmpty()) {
            throw IOException("DNS forwarding unavailable")
        }
        val deadline = System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(2000)
        for ((index, resolver) in resolvers.withIndex()) {
            if (closed || System.nanoTime() >= deadline) throw IOException("DNS forwarding stopped")
            val reply = exchangeWith(resolver, query, deadline, resolvers.size - index)
            if (reply != null) return reply
        }
        throw IOException("Original DNS servers unavailable")
    }

    private fun exchangeWith(
        resolver: InetSocketAddress,
        query: ByteArray,
        deadline: Long,
        remainingResolvers: Int,
    ): ByteArray? {
        DatagramSocket().use { connection ->
            socket = connection
            if (closed) throw IOException("DNS forwarding stopped")
            bindAndProtect(connection)
            val remaining = deadline - System.nanoTime()
            if (closed || remaining <= 0) throw IOException("DNS forwarding stopped")
            // Share one deadline so a silent first server cannot consume the whole receive budget.
            connection.soTimeout = TimeUnit.NANOSECONDS.toMillis(remaining / remainingResolvers)
                .coerceAtLeast(1).toInt()
            val packet = DatagramPacket(ByteArray(65507), 65507)
            try {
                connection.connect(resolver)
                connection.send(DatagramPacket(query, query.size))
                connection.receive(packet)
            } catch (_: SocketTimeoutException) {
                return null
            } catch (_: PortUnreachableException) {
                return null
            }
            val reply = packet.data.copyOf(packet.length)
            if (reply.size < 12 || reply[0] != query[0] || reply[1] != query[1] ||
                reply[2].toInt() and 0x80 == 0
            ) throw IOException("Invalid DNS response")
            return reply
        }
    }

    override fun close() {
        closed = true
        socket?.close()
    }
}
