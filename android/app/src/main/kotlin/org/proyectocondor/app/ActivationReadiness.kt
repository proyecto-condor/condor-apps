package org.proyectocondor.app

import android.content.Context
import android.net.ConnectivityManager
import org.proyectocondor.core.CoreStatus
import org.proyectocondor.core.MobileCore
import org.proyectocondor.vpn.AndroidNetworkReadiness
import org.proyectocondor.vpn.NetworkReadiness

internal fun networkFailure(readiness: NetworkReadiness): ProtectionStatus? = when (readiness) {
    is NetworkReadiness.Ready -> null
    NetworkReadiness.Unavailable.NETWORK_UNAVAILABLE -> ProtectionStatus.NO_NETWORK
    NetworkReadiness.Unavailable.VPN_ACTIVE -> ProtectionStatus.OTHER_VPN
    NetworkReadiness.Unavailable.PRIVATE_DNS_STRICT,
    NetworkReadiness.Unavailable.PRIVATE_DNS_ENCRYPTED -> ProtectionStatus.PRIVATE_DNS
    NetworkReadiness.Unavailable.NO_DNS_SERVERS -> ProtectionStatus.NO_RESOLVER
}

internal fun activationFailure(context: Context): ProtectionStatus? {
    val connectivity = context.getSystemService(ConnectivityManager::class.java)
    networkFailure(AndroidNetworkReadiness(connectivity).read())?.let { return it }
    return try {
        MobileCore().use { core ->
            when (core.status()) {
                CoreStatus.NO_VERIFIED_LIST -> ProtectionStatus.NO_LIST
                CoreStatus.UNAVAILABLE -> ProtectionStatus.CORE_UNAVAILABLE
                CoreStatus.STOPPED, CoreStatus.ACTIVE -> null
            }
        }
    } catch (_: LinkageError) {
        ProtectionStatus.CORE_UNAVAILABLE
    } catch (_: RuntimeException) {
        ProtectionStatus.CORE_UNAVAILABLE
    }
}
