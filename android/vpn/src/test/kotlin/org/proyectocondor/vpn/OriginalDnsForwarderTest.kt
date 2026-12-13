package org.proyectocondor.vpn

import java.io.IOException
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.InetSocketAddress
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import org.junit.Assert.*
import org.junit.Test

class OriginalDnsForwarderTest {
    private val query = byteArrayOf(0x12, 0x34, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0)

    private fun roundTrip(wrongId: Boolean, check: (OriginalDnsForwarder) -> Unit) {
        DatagramSocket(0, InetAddress.getLoopbackAddress()).use { server ->
            server.soTimeout = 3000
            val executor = Executors.newSingleThreadExecutor()
            try {
                val received = executor.submit<ByteArray> {
                    val packet = DatagramPacket(ByteArray(512), 512)
                    server.receive(packet)
                    val bytes = packet.data.copyOf(packet.length)
                    val reply = bytes.copyOf().apply {
                        this[2] = 0x81.toByte()
                        if (wrongId) this[0] = 0
                    }
                    server.send(DatagramPacket(reply, reply.size, packet.socketAddress))
                    bytes
                }
                var prepared = false
                OriginalDnsForwarder(InetSocketAddress(server.localAddress, server.localPort)) {
                    assertFalse(it.isConnected)
                    prepared = true
                }.use(check)
                assertTrue(prepared)
                assertArrayEquals(query, received.get(4, TimeUnit.SECONDS))
            } finally {
                executor.shutdownNow()
            }
        }
    }

    @Test fun preservesOriginalRequestAndReceivesFromOriginalResolver() = roundTrip(false) { forwarder ->
        val expected = query.copyOf().apply { this[2] = 0x81.toByte() }
        assertArrayEquals(expected, forwarder.exchange(query))
    }

    @Test fun rejectsResponsesForAnotherTransaction() = roundTrip(true) { forwarder ->
        assertThrows(IOException::class.java) { forwarder.exchange(query) }
    }

    @Test fun closedForwarderCannotSendAnotherRequest() {
        val forwarder = OriginalDnsForwarder(InetSocketAddress(InetAddress.getLoopbackAddress(), 53)) {
            fail("Closed forwarder must not open a socket")
        }
        forwarder.close()
        assertThrows(IOException::class.java) { forwarder.exchange(query) }
    }

    @Test fun closingForwarderUnblocksPendingReceive() {
        DatagramSocket(0, InetAddress.getLoopbackAddress()).use { server ->
            server.soTimeout = 3000
            val executor = Executors.newSingleThreadExecutor()
            OriginalDnsForwarder(InetSocketAddress(server.localAddress, server.localPort)) {}.use { forwarder ->
                try {
                    val request = executor.submit<ByteArray> { forwarder.exchange(query) }
                    server.receive(DatagramPacket(ByteArray(512), 512))
                    forwarder.close()
                    val failure = assertThrows(java.util.concurrent.ExecutionException::class.java) {
                        request.get(1, TimeUnit.SECONDS)
                    }
                    assertTrue(failure.cause is IOException)
                } finally {
                    executor.shutdownNow()
                }
            }
        }
    }

    @Test fun protectionFailureDoesNotSendTheQuery() {
        OriginalDnsForwarder(InetSocketAddress(InetAddress.getLoopbackAddress(), 53)) {
            throw IOException("Not protected")
        }.use { forwarder ->
            assertThrows(IOException::class.java) { forwarder.exchange(query) }
        }
    }
}
