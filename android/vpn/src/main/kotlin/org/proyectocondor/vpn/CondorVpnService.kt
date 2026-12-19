package org.proyectocondor.vpn

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.VpnService
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.system.OsConstants
import android.util.Log
import java.io.IOException
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import org.proyectocondor.core.CondorCore
import org.proyectocondor.core.CoreException

/**
 * A local VPN that claims one address only, a virtual DNS resolver: every lookup goes to it and
 * no other traffic enters the tunnel (ADR 0003). Every failure ends with the phone's normal DNS.
 */
class CondorVpnService : VpnService() {
    private var core: CondorCore? = null
    private var tunnel: Tunnel? = null
    private var upstream: Upstream? = null
    private var syncing: ScheduledExecutorService? = null
    private var listener: BroadcastReceiver? = null
    private val notifications by lazy { Notifications(this) }
    private val handler = Handler(Looper.getMainLooper())
    private val retry = Runnable { startUp() }
    private val broken = Runnable { tunnelBroke() }
    private var retrying = false
    private var failures = 0
    private var startedAt = 0L

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> shutDown()
            ACTION_CONTRIBUTION -> applyContribution()
            // Our own start, a restart by the system, or Android's "always-on VPN".
            else -> startUp()
        }
        val wanted = tunnel != null || retrying
        if (!wanted) stopSelf(startId)
        return if (wanted) START_STICKY else START_NOT_STICKY
    }

    /** Another VPN took over, or the person removed the permission. */
    override fun onRevoke() {
        Log.i(TAG, "revoked by the system")
        Flag.protection(this).isOn = false
        shutDown()
        stopSelf()
    }

    override fun onDestroy() {
        release()
        super.onDestroy()
    }

    private fun startUp() {
        handler.removeCallbacks(retry)
        startForeground(
            PROTECTION_ID,
            if (retrying) notifications.interrupted() else notifications.protection(),
        )
        if (tunnel != null) return
        if (prepare(this) != null) {
            Flag.protection(this).isOn = false
            return shutDown()
        }
        try {
            val started = CondorCore.start(coreConfig(this))
            core = started
            val descriptor = establish() ?: return interrupted()
            val resolver = Upstream(this).also { upstream = it }
            tunnel = Tunnel(descriptor, started, resolver, notifications::blocked) {
                handler.post(broken)
            }.also { it.start() }
            startedAt = SystemClock.elapsedRealtime()
            retrying = false
            startForeground(PROTECTION_ID, notifications.protection())
            listener = StatusChannel.onAsk(this) { report() }
            startSyncing(started)
        } catch (error: CoreException) {
            Log.e(TAG, "core did not start: ${error.message}")
            interrupted()
        } catch (error: IOException) {
            Log.e(TAG, "core files: ${error.message}")
            interrupted()
        }
    }

    private fun tunnelBroke() {
        if (SystemClock.elapsedRealtime() - startedAt > STABLE_MILLIS) failures = 0
        interrupted()
    }

    /**
     * The person still wants protection: the phone goes back to its normal DNS and the tunnel is
     * tried again, waiting longer each time. Android can drop a VPN for reasons that pass.
     */
    private fun interrupted() {
        release()
        retrying = true
        startForeground(PROTECTION_ID, notifications.interrupted())
        val wait = (FIRST_RETRY_MILLIS shl failures.coerceAtMost(6)).coerceAtMost(LAST_RETRY_MILLIS)
        failures++
        Log.w(TAG, "interrupted, trying again in ${wait / 1_000} s")
        handler.postDelayed(retry, wait)
    }

    private fun establish() = Builder()
        .setSession(getString(R.string.vpn_name))
        .addAddress(DEVICE, 32)
        .addDnsServer(RESOLVER)
        .addRoute(RESOLVER, 32)
        .setMtu(1500)
        .setBlocking(true)
        // Without this Android would block IPv6, which the tunnel does not carry.
        .allowFamily(OsConstants.AF_INET6)
        .setConfigureIntent(notifications.openApp() ?: throw IOException("no launcher activity"))
        .also { builder ->
            try {
                builder.addDisallowedApplication(packageName)
            } catch (error: PackageManager.NameNotFoundException) {
                throw IOException(error)
            }
            if (Build.VERSION.SDK_INT >= 29) builder.setMetered(false)
        }
        .establish()

    /** Loads the list, checks for a newer one and sends what waits, then every hour. */
    private fun startSyncing(started: CondorCore) {
        syncing = Executors.newSingleThreadScheduledExecutor { Thread(it, "condor-mobile-sync") }
            .also { it.scheduleWithFixedDelay({ sync(started) }, 0, SYNC_HOURS, TimeUnit.HOURS) }
    }

    private fun sync(started: CondorCore) {
        try {
            started.syncNow()
        } catch (error: CoreException) {
            Log.w(TAG, "sync: ${error.message}")
        }
        report()
    }

    private fun applyContribution() {
        try {
            core?.setContribution(Flag.contribution(this).isOn)
        } catch (error: CoreException) {
            Log.w(TAG, "contribution: ${error.message}")
        }
    }

    private fun report() {
        val status = core?.takeIf { tunnel != null }?.status() ?: return
        StatusChannel.tell(
            this,
            TunnelStatus(
                listVersion = status.listVersion?.toLong(),
                lastSyncAt = status.lastSyncAt?.toLong(),
                blockedToday = status.blockedToday.toInt(),
                recentBlocks = status.recentBlocks.map { it.site to it.at.toLong() },
            ),
        )
    }

    private fun shutDown() {
        release()
        retrying = false
        failures = 0
        @Suppress("DEPRECATION") // The replacement needs Android 7.
        stopForeground(true)
    }

    private fun release() {
        handler.removeCallbacks(retry)
        handler.removeCallbacks(broken)
        listener?.let(::unregisterReceiver)
        listener = null
        syncing?.shutdownNow()
        syncing = null
        tunnel?.close()
        tunnel = null
        upstream?.close()
        upstream = null
        // Not destroyed here: an upstream answer may still be calling it; the cleaner frees it.
        try {
            core?.stop()
        } catch (error: CoreException) {
            Log.w(TAG, "stop: ${error.message}")
        }
        core = null
    }

    companion object {
        /** RFC 2544 benchmarking range: never a real host on the person's network. */
        internal const val RESOLVER = "198.18.0.1"
        private const val DEVICE = "198.18.0.2"
        private const val TAG = "condor-mobile"
        private const val PROTECTION_ID = 1
        private const val SYNC_HOURS = 1L
        private const val FIRST_RETRY_MILLIS = 1_000L
        private const val LAST_RETRY_MILLIS = 60_000L
        /** A tunnel that lasted this long starts the waits over. */
        private const val STABLE_MILLIS = 60_000L
        private const val ACTION_STOP = "org.proyectocondor.vpn.STOP"
        private const val ACTION_CONTRIBUTION = "org.proyectocondor.vpn.CONTRIBUTION"

        /** Call once the VPN permission is granted. */
        fun turnOn(context: Context) {
            Flag.protection(context).isOn = true
            val intent = Intent(context, CondorVpnService::class.java)
            if (Build.VERSION.SDK_INT >= 26) context.startForegroundService(intent) else context.startService(intent)
        }

        fun turnOff(context: Context) {
            Flag.protection(context).isOn = false
            context.startService(Intent(context, CondorVpnService::class.java).setAction(ACTION_STOP))
        }

        /** The running tunnel picks up the person's choice; off also deletes what waits. */
        fun contributionChanged(context: Context, running: Boolean) {
            if (running) {
                context.startService(
                    Intent(context, CondorVpnService::class.java).setAction(ACTION_CONTRIBUTION)
                )
            }
        }
    }
}
