package org.proyectocondor.vpn

import java.io.Closeable
import java.io.IOException
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetSocketAddress

/** One outstanding request; no query names, payloads or resolver addresses are logged. */
class OriginalDnsForwarder(
    private val resolver: InetSocketAddress,
    private val bindAndProtect: (DatagramSocket) -> Unit,
) : Closeable {
    @Volatile private var socket: DatagramSocket? = null
    @Volatile private var closed = false

    fun exchange(query: ByteArray): ByteArray {
        if (closed || query.size < 12) throw IOException("DNS forwarding unavailable")
        DatagramSocket().use { connection ->
            socket = connection
            if (closed) throw IOException("DNS forwarding stopped")
            bindAndProtect(connection)
            connection.soTimeout = 2000
            connection.connect(resolver)
            connection.send(DatagramPacket(query, query.size))
            val packet = DatagramPacket(ByteArray(65507), 65507)
            connection.receive(packet)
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
