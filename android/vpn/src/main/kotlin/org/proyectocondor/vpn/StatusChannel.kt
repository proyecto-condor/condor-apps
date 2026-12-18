package org.proyectocondor.vpn

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Build

/** What the screen shows about a running tunnel: the core's `Status`, across processes. */
data class TunnelStatus(
    val listVersion: Long?,
    val lastSyncAt: Long?,
    val blockedToday: Int,
    /** Newest first: defanged site and Unix seconds. */
    val recentBlocks: List<Pair<String, Long>>,
)

/**
 * The screen asks and the service answers, by broadcasts that never leave the app: both sides
 * require a signature permission.
 */
object StatusChannel {
    private const val ASK = "org.proyectocondor.vpn.ASK_STATUS"
    private const val TELL = "org.proyectocondor.vpn.STATUS"

    fun ask(context: Context) = send(context, Intent(ASK))

    fun tell(context: Context, status: TunnelStatus) = send(
        context,
        Intent(TELL)
            .putExtra("listVersion", status.listVersion ?: -1L)
            .putExtra("lastSyncAt", status.lastSyncAt ?: -1L)
            .putExtra("blockedToday", status.blockedToday)
            .putExtra("sites", status.recentBlocks.map { it.first }.toTypedArray())
            .putExtra("times", status.recentBlocks.map { it.second }.toLongArray()),
    )

    fun onAsk(context: Context, answer: () -> Unit): BroadcastReceiver =
        listen(context, ASK) { answer() }

    fun onStatus(context: Context, show: (TunnelStatus) -> Unit): BroadcastReceiver =
        listen(context, TELL) { intent ->
            val sites = intent.getStringArrayExtra("sites").orEmpty()
            val times = intent.getLongArrayExtra("times") ?: LongArray(0)
            show(
                TunnelStatus(
                    listVersion = intent.getLongExtra("listVersion", -1).takeIf { it >= 0 },
                    lastSyncAt = intent.getLongExtra("lastSyncAt", -1).takeIf { it >= 0 },
                    blockedToday = intent.getIntExtra("blockedToday", 0),
                    recentBlocks = sites.zip(times.toList()),
                )
            )
        }

    private fun permission(context: Context) = "${context.packageName}.permission.STATUS"

    private fun send(context: Context, intent: Intent) =
        context.sendBroadcast(intent.setPackage(context.packageName), permission(context))

    private fun listen(context: Context, action: String, handle: (Intent) -> Unit): BroadcastReceiver {
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) = handle(intent)
        }
        val filter = IntentFilter(action)
        if (Build.VERSION.SDK_INT >= 33) {
            context.registerReceiver(receiver, filter, permission(context), null, Context.RECEIVER_NOT_EXPORTED)
        } else {
            context.registerReceiver(receiver, filter, permission(context), null)
        }
        return receiver
    }
}
