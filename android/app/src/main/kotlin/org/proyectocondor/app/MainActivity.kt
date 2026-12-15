package org.proyectocondor.app

import android.app.Activity
import android.content.Intent
import android.net.VpnService
import android.widget.Button
import android.os.Build
import android.os.Bundle
import android.view.WindowInsets
import android.widget.TextView

class MainActivity : Activity() {
    private val listener: () -> Unit = { render() }
    @Suppress("DEPRECATION")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        val root = findViewById<android.view.View>(R.id.screen)
        root.setOnApplyWindowInsetsListener { view, insets ->
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                val bars = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
                view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            } else {
                view.setPadding(insets.systemWindowInsetLeft, insets.systemWindowInsetTop,
                    insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
            }
            insets
        }
        root.requestApplyInsets()
        findViewById<Button>(R.id.action).setOnClickListener {
            if (ProtectionState.status == ProtectionStatus.ACTIVE || ProtectionState.status == ProtectionStatus.STARTING) {
                stopService(Intent(this, DnsVpnService::class.java))
                ProtectionState.update(ProtectionStatus.INACTIVE)
            } else {
                activate()
            }
        }
    }

    override fun onStart() {
        super.onStart()
        ProtectionState.listeners.add(listener)
        if (ProtectionState.status != ProtectionStatus.ACTIVE && ProtectionState.status != ProtectionStatus.STARTING) {
            ProtectionState.update(activationFailure(this) ?: ProtectionStatus.INACTIVE)
        }
        render()
    }

    override fun onStop() {
        ProtectionState.listeners.remove(listener)
        super.onStop()
    }

    @Suppress("DEPRECATION")
    private fun activate() {
        activationFailure(this)?.let { ProtectionState.update(it); return }
        val consent = VpnService.prepare(this)
        if (consent != null) startActivityForResult(consent, VPN_CONSENT) else startVpn()
    }

    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == VPN_CONSENT) {
            if (resultCode == RESULT_OK) startVpn()
            else ProtectionState.update(ProtectionStatus.CONSENT_DENIED)
        }
    }

    private fun startVpn() {
        activationFailure(this)?.let { ProtectionState.update(it); return }
        try {
            startService(Intent(this, DnsVpnService::class.java))
        } catch (_: RuntimeException) {
            ProtectionState.update(ProtectionStatus.CORE_UNAVAILABLE)
        }
    }

    private fun render() {
        val state = ProtectionState.status
        findViewById<TextView>(R.id.status).setText(when (state) {
            ProtectionStatus.ACTIVE -> R.string.status_active
            ProtectionStatus.STARTING -> R.string.status_starting
            else -> R.string.status_inactive
        })
        findViewById<TextView>(R.id.description).setText(when (state) {
            ProtectionStatus.ACTIVE -> R.string.protection_active
            ProtectionStatus.STARTING -> R.string.protection_starting
            ProtectionStatus.NO_NETWORK -> R.string.no_network
            ProtectionStatus.OTHER_VPN -> R.string.other_vpn
            ProtectionStatus.PRIVATE_DNS -> R.string.private_dns
            ProtectionStatus.NO_RESOLVER -> R.string.no_resolver
            ProtectionStatus.CORE_UNAVAILABLE -> R.string.core_unavailable
            ProtectionStatus.CONNECTION_LOST -> R.string.connection_lost
            ProtectionStatus.CONSENT_DENIED -> R.string.consent_denied
            ProtectionStatus.NO_LIST -> R.string.protection_pending
            ProtectionStatus.INACTIVE -> R.string.protection_inactive
        })
        findViewById<Button>(R.id.action).setText(when (state) {
            ProtectionStatus.ACTIVE, ProtectionStatus.STARTING -> R.string.stop_protection
            ProtectionStatus.INACTIVE -> R.string.activate_protection
            else -> R.string.check_again
        })
    }

    companion object { private const val VPN_CONSENT = 1 }
}
