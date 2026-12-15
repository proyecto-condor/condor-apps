package org.proyectocondor.vpn

import java.io.IOException

/** IPv4/UDP transport only. DNS names and verdicts belong to Rust. */
class DnsPacket private constructor(
    val payload: ByteArray,
    private val source: ByteArray,
    private val sourcePort: Int,
) {
    fun response(payload: ByteArray): ByteArray {
        if (payload.size !in 12..65507) throw IOException("Unsupported DNS response length")
        val result = ByteArray(28 + payload.size)
        result[0] = 0x45
        put16(result, 2, result.size)
        result[8] = 64
        result[9] = 17
        ADDRESS.copyInto(result, 12)
        source.copyInto(result, 16)
        put16(result, 10, checksum(result, 0, 20))
        put16(result, 20, 53)
        put16(result, 22, sourcePort)
        put16(result, 24, payload.size + 8)
        payload.copyInto(result, 28)
        // IPv4 permits a zero UDP checksum. The IP header checksum is mandatory.
        return result
    }

    companion object {
        const val DNS_ADDRESS = "10.111.0.2"
        const val CLIENT_ADDRESS = "10.111.0.1"
        private val ADDRESS = byteArrayOf(10, 111, 0, 2)

        fun parse(packet: ByteArray): DnsPacket {
            if (packet.size < 28 || packet[0].toInt() and 0xff != 0x45 ||
                packet[9].toInt() != 17 || get16(packet, 2) != packet.size ||
                get16(packet, 6) and 0x3fff != 0 || checksum(packet, 0, 20) != 0 ||
                !packet.copyOfRange(16, 20).contentEquals(ADDRESS) ||
                get16(packet, 22) != 53 || get16(packet, 24) != packet.size - 20 ||
                get16(packet, 20) == 0 || packet.size < 40
            ) throw IOException("Unsupported tunnel packet")
            if (get16(packet, 26) != 0) {
                val pseudo = ByteArray(12 + packet.size - 20)
                packet.copyInto(pseudo, 0, 12, 20)
                pseudo[9] = 17
                put16(pseudo, 10, packet.size - 20)
                packet.copyInto(pseudo, 12, 20)
                if (checksum(pseudo, 0, pseudo.size) != 0) throw IOException("Invalid UDP checksum")
            }
            return DnsPacket(packet.copyOfRange(28, packet.size), packet.copyOfRange(12, 16), get16(packet, 20))
        }

        private fun get16(bytes: ByteArray, offset: Int) =
            ((bytes[offset].toInt() and 255) shl 8) or (bytes[offset + 1].toInt() and 255)

        private fun put16(bytes: ByteArray, offset: Int, value: Int) {
            bytes[offset] = (value ushr 8).toByte()
            bytes[offset + 1] = value.toByte()
        }

        private fun checksum(bytes: ByteArray, offset: Int, length: Int): Int {
            var sum = 0
            for (i in offset until offset + length step 2) {
                sum += (bytes[i].toInt() and 255) shl 8
                if (i + 1 < offset + length) sum += bytes[i + 1].toInt() and 255
            }
            while (sum ushr 16 != 0) sum = (sum and 65535) + (sum ushr 16)
            return sum.inv() and 65535
        }
    }
}
