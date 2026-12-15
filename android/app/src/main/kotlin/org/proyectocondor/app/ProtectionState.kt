package org.proyectocondor.app

import java.util.concurrent.CopyOnWriteArraySet

internal enum class ProtectionStatus {
    INACTIVE, STARTING, ACTIVE, NO_LIST, NO_NETWORK, OTHER_VPN, PRIVATE_DNS,
    NO_RESOLVER, CORE_UNAVAILABLE, CONNECTION_LOST, CONSENT_DENIED,
}

/** Process-local state: a process restart must never restore a stale protected label. */
internal object ProtectionState {
    var status = ProtectionStatus.INACTIVE
        private set
    val listeners = CopyOnWriteArraySet<() -> Unit>()

    fun update(value: ProtectionStatus) {
        status = value
        listeners.forEach { it() }
    }
}
