package org.proyectocondor.vpn

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.os.Build

/** Every notification is local: posted on the phone, by the phone. Nothing is sent. */
internal class Notifications(private val context: Context) {
    private val manager = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
    private var blocks = 0

    /** The one Android requires while the tunnel runs. */
    fun protection(): Notification =
        builder("protection", R.string.channel_protection, high = false)
            .setContentTitle(context.getString(R.string.notification_protection_title))
            .setOngoing(true)
            .build()

    /** Takes the place of the one above while the tunnel is down and being tried again. */
    fun interrupted(): Notification =
        builder("protection", R.string.channel_protection, high = false)
            .setContentTitle(context.getString(R.string.notification_interrupted_title))
            .setContentText(context.getString(R.string.notification_interrupted_body))
            .setOngoing(true)
            .build()

    /** `site` comes defanged from the core. Shows nothing if the person denied notifications. */
    fun blocked(site: String) {
        val body = context.getString(R.string.notification_blocked_body, site)
        val notification = builder("blocks", R.string.channel_blocks, high = true)
            .setContentTitle(context.getString(R.string.notification_blocked_title))
            .setContentText(body)
            .setStyle(Notification.BigTextStyle().bigText(body))
            .setAutoCancel(true)
            .build()
        // Ids from 2: 1 is the protection notification.
        manager.notify(2 + blocks++ % 20, notification)
    }

    fun openApp(): PendingIntent? {
        val intent = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return null
        val flags = if (Build.VERSION.SDK_INT >= 23) PendingIntent.FLAG_IMMUTABLE else 0
        return PendingIntent.getActivity(context, 0, intent, flags)
    }

    @Suppress("DEPRECATION") // The channel-less builder is the only one before Android 8.
    private fun builder(channel: String, name: Int, high: Boolean): Notification.Builder {
        val builder = if (Build.VERSION.SDK_INT >= 26) {
            val importance =
                if (high) NotificationManager.IMPORTANCE_HIGH else NotificationManager.IMPORTANCE_LOW
            manager.createNotificationChannel(
                NotificationChannel(channel, context.getString(name), importance)
            )
            Notification.Builder(context, channel)
        } else {
            Notification.Builder(context)
                .setPriority(if (high) Notification.PRIORITY_HIGH else Notification.PRIORITY_LOW)
        }
        return builder.setSmallIcon(R.drawable.ic_notification).setContentIntent(openApp())
    }
}
