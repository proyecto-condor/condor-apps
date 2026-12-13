package org.proyectocondor.vpn

import java.net.InetAddress

internal enum class PrivateDnsMode { OFF, OPPORTUNISTIC, STRICT }

internal class NetworkSnapshot(
    val networkHandle: Long,
    val isVpn: Boolean,
    val privateDnsMode: PrivateDnsMode,
    val dnsServers: List<InetAddress>,
)

sealed interface NetworkReadiness {
    // This is a preflight result, not a claim that filtering is active.
    class Ready internal constructor(
        val networkHandle: Long,
        val dnsServers: List<InetAddress>,
    ) : NetworkReadiness

    enum class Unavailable : NetworkReadiness {
        NETWORK_UNAVAILABLE,
        VPN_ACTIVE,
        PRIVATE_DNS_STRICT,
        PRIVATE_DNS_ENCRYPTED,
        NO_DNS_SERVERS,
    }
}

internal fun assessNetwork(snapshot: NetworkSnapshot?): NetworkReadiness {
    if (snapshot == null) return NetworkReadiness.Unavailable.NETWORK_UNAVAILABLE
    if (snapshot.isVpn) return NetworkReadiness.Unavailable.VPN_ACTIVE
    when (snapshot.privateDnsMode) {
        PrivateDnsMode.STRICT -> return NetworkReadiness.Unavailable.PRIVATE_DNS_STRICT
        PrivateDnsMode.OPPORTUNISTIC -> return NetworkReadiness.Unavailable.PRIVATE_DNS_ENCRYPTED
        PrivateDnsMode.OFF -> Unit
    }
    if (snapshot.dnsServers.isEmpty()) return NetworkReadiness.Unavailable.NO_DNS_SERVERS
    return NetworkReadiness.Ready(snapshot.networkHandle, snapshot.dnsServers.toList())
}
