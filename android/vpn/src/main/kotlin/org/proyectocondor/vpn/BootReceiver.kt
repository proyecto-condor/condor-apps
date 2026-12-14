package org.proyectocondor.vpn

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.VpnService

/** Brings protection back with the phone, or after an update, if the person left it on (AD-3). */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val expected = intent.action == Intent.ACTION_BOOT_COMPLETED ||
            intent.action == Intent.ACTION_MY_PACKAGE_REPLACED
        if (expected && Flag.protection(context).isOn && VpnService.prepare(context) == null) {
            CondorVpnService.turnOn(context)
        }
    }
}
