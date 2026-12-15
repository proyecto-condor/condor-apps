package org.proyectocondor.vpn

import java.io.IOException
import org.junit.Assert.*
import org.junit.Test

class DnsPacketTest {
    private fun request(): ByteArray {
        val packet = byteArrayOf(
            0x45, 0, 0, 40, 0, 1, 0, 0, 64, 17, 0, 0,
            10, 111, 0, 1, 10, 111, 0, 2,
            0x12, 0x34, 0, 53, 0, 20, 0, 0,
            0x12, 0x34, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        )
        fixChecksum(packet)
        return packet
    }

    private fun fixChecksum(packet: ByteArray) {
        packet[10] = 0; packet[11] = 0
        var sum = (0 until 20 step 2).sumOf { ((packet[it].toInt() and 255) shl 8) + (packet[it + 1].toInt() and 255) }
        while (sum ushr 16 != 0) sum = (sum and 65535) + (sum ushr 16)
        val checksum = sum.inv() and 65535
        packet[10] = (checksum ushr 8).toByte(); packet[11] = checksum.toByte()
    }

    @Test fun preservesPayloadAndReversesAddressesAndPorts() {
        val original = request()
        val frame = DnsPacket.parse(original)
        assertArrayEquals(original.copyOfRange(28, 40), frame.payload)
        val payload = frame.payload.copyOf().apply { this[2] = 0x81.toByte() }
        val answer = frame.response(payload)
        assertArrayEquals(original.copyOfRange(16, 20), answer.copyOfRange(12, 16))
        assertArrayEquals(original.copyOfRange(12, 16), answer.copyOfRange(16, 20))
        assertArrayEquals(byteArrayOf(0, 53, 0x12, 0x34), answer.copyOfRange(20, 24))
        assertArrayEquals(payload, answer.copyOfRange(28, 40))
        val checked = answer.copyOf(); fixChecksum(checked)
        assertArrayEquals(checked, answer)
    }

    @Test fun rejectsEveryTruncationAndInconsistentLengths() {
        val original = request()
        for (length in 0 until original.size) {
            assertThrows(IOException::class.java) { DnsPacket.parse(original.copyOf(length)) }
        }
        for (offset in listOf(2, 3, 24, 25)) {
            val broken = request().apply { this[offset] = (this[offset].toInt() xor 1).toByte() }
            fixChecksum(broken)
            assertThrows(IOException::class.java) { DnsPacket.parse(broken) }
        }
    }

    @Test fun rejectsUnsupportedTcpFragmentsAndOtherDestinations() {
        for ((offset, value) in listOf(9 to 6, 6 to 32, 7 to 1, 19 to 3, 23 to 54)) {
            val packet = request().apply { this[offset] = value.toByte() }
            fixChecksum(packet)
            assertThrows(IOException::class.java) { DnsPacket.parse(packet) }
        }
    }

    @Test fun rejectsCorruptHeaderAndUdpChecksum() {
        for (offset in listOf(10, 26)) {
            val broken = request().apply { this[offset] = 1 }
            assertThrows(IOException::class.java) { DnsPacket.parse(broken) }
        }
    }

    @Test fun responseBoundsPreventInvalidIpPackets() {
        val frame = DnsPacket.parse(request())
        for (length in listOf(0, 11, 65508)) {
            assertThrows(IOException::class.java) { frame.response(ByteArray(length)) }
        }
    }
}
