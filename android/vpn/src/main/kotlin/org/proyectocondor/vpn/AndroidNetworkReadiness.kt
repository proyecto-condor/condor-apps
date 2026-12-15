package org.proyectocondor.vpn

import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.Build

/** Call before starting our VPN. This reads network configuration without changing or logging it. */
class AndroidNetworkReadiness(private val connectivity: ConnectivityManager) {
    fun read(): NetworkReadiness {
        val network = connectivity.activeNetwork
            ?: return NetworkReadiness.Unavailable.NETWORK_UNAVAILABLE
        val capabilities = connectivity.getNetworkCapabilities(network)
            ?: return NetworkReadiness.Unavailable.NETWORK_UNAVAILABLE
        if (capabilities.hasTransport(NetworkCapabilities.TRANSPORT_VPN)) {
            return NetworkReadiness.Unavailable.VPN_ACTIVE
        }
        val properties = connectivity.getLinkProperties(network)
            ?: return NetworkReadiness.Unavailable.NETWORK_UNAVAILABLE
        val privateDns = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            when {
                properties.privateDnsServerName != null -> PrivateDnsMode.STRICT
                properties.isPrivateDnsActive -> PrivateDnsMode.OPPORTUNISTIC
                else -> PrivateDnsMode.OFF
            }
        } else {
            PrivateDnsMode.OFF
        }
        // A network handover must not pair one connection's DNS servers with another connection.
        if (connectivity.activeNetwork != network) {
            return NetworkReadiness.Unavailable.NETWORK_UNAVAILABLE
        }
        return assessNetwork(
            NetworkSnapshot(
                network.networkHandle,
                false,
                privateDns,
                properties.dnsServers,
            ),
        )
    }
}
