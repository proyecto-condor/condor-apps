package org.proyectocondor.vpn

import java.net.InetAddress
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class NetworkReadinessTest {
    private val ipv4 = InetAddress.getByAddress(byteArrayOf(192.toByte(), 0, 2, 53))
    private val ipv6 = InetAddress.getByAddress(
        byteArrayOf(0x20, 0x01, 0x0d, 0xb8.toByte(), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 53),
    )

    private fun snapshot(
        vpn: Boolean = false,
        privateDns: PrivateDnsMode = PrivateDnsMode.OFF,
        servers: List<InetAddress> = listOf(ipv4),
    ) = NetworkSnapshot(42L, vpn, privateDns, servers)

    @Test fun missingNetworkCannotStartFiltering() {
        assertEquals(NetworkReadiness.Unavailable.NETWORK_UNAVAILABLE, assessNetwork(null))
    }

    @Test fun activeVpnIsNotSilentlyReplaced() {
        assertEquals(NetworkReadiness.Unavailable.VPN_ACTIVE, assessNetwork(snapshot(vpn = true)))
    }

    @Test fun strictPrivateDnsCannotBeBypassed() {
        assertEquals(
            NetworkReadiness.Unavailable.PRIVATE_DNS_STRICT,
            assessNetwork(snapshot(privateDns = PrivateDnsMode.STRICT)),
        )
    }

    @Test fun opportunisticEncryptedDnsIsNotDowngradedToPlaintext() {
        assertEquals(
            NetworkReadiness.Unavailable.PRIVATE_DNS_ENCRYPTED,
            assessNetwork(snapshot(privateDns = PrivateDnsMode.OPPORTUNISTIC)),
        )
    }

    @Test fun absentDnsDoesNotFallBackToAnExternalResolver() {
        assertEquals(
            NetworkReadiness.Unavailable.NO_DNS_SERVERS,
            assessNetwork(snapshot(servers = emptyList())),
        )
    }

    @Test fun preservesOriginalNetworkAndResolverPreferenceIncludingIpv6() {
        val result = assessNetwork(snapshot(servers = listOf(ipv6, ipv4)))
        assertTrue(result is NetworkReadiness.Ready)
        result as NetworkReadiness.Ready
        assertEquals(42L, result.networkHandle)
        assertEquals(listOf(ipv6, ipv4), result.dnsServers)
    }

    @Test fun networkChangesCannotMutateAnAlreadyReturnedResolverList() {
        val original = mutableListOf(ipv4, ipv6)
        val result = assessNetwork(snapshot(servers = original)) as NetworkReadiness.Ready
        original.clear()
        assertEquals(listOf(ipv4, ipv6), result.dnsServers)
    }

    @Test fun diagnosticStringsDoNotExposeNetworkOrResolverAddresses() {
        val source = snapshot()
        val result = assessNetwork(source)
        for (description in listOf(source.toString(), result.toString())) {
            assertFalse(description.contains("192.0.2.53"))
            assertFalse(description.contains("networkHandle="))
        }
    }
}
