package org.proyectocondor.app

import android.content.Context
import android.graphics.Typeface
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import org.proyectocondor.vpn.TunnelStatus

/** What the core reports: today's blocks and the list in use. */
internal class StatusCards(private val context: Context, showBlocks: () -> Unit) {
    private val secondary = context.colorOf(R.color.secondary)
    private val site = context.text("", 16f).apply { typeface = Typeface.MONOSPACE }
    private val ago = context.text("", 13f, secondary)
    private val count = context.text("", 34f, bold = true)
    private val syncedOn = context.text("", 16f, bold = true)
    private val version = context.text("", 14f, secondary)

    private val lastBlock: View = card(
        context.row(
            label(R.string.status_last_block, dot = true)
                .apply { layoutParams = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f) },
            ago,
        ).apply { gravity = Gravity.CENTER_VERTICAL },
        site,
    ).apply {
        isClickable = true
        isFocusable = true
        setOnClickListener { showBlocks() }
    }

    val view: View = context.column(
        lastBlock.apply {
            layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT)
                .apply { bottomMargin = context.dp(12) }
        },
        context.row(
            card(label(R.string.status_blocked_today, dot = true), count).apply {
                layoutParams = LinearLayout.LayoutParams(0, MATCH_PARENT, 1f)
                    .apply { rightMargin = context.dp(12) }
            },
            card(label(R.string.status_last_sync, dot = false), syncedOn, version).apply {
                layoutParams = LinearLayout.LayoutParams(0, MATCH_PARENT, 1f)
            },
        ),
    )

    fun show(status: TunnelStatus) {
        val last = status.recentBlocks.firstOrNull()
        lastBlock.visibility = if (last == null) View.GONE else View.VISIBLE
        if (last != null) {
            site.text = last.first
            ago.text = ago(last.second)
        }
        count.text = status.blockedToday.toString()
        syncedOn.text = status.lastSyncAt
            ?.let { SimpleDateFormat("d 'de' MMMM", Locale.forLanguageTag("es")).format(Date(it * 1_000)) }
            .orEmpty()
        version.text = status.listVersion
            ?.let { context.getString(R.string.status_version, it) }
            ?: context.getString(R.string.status_no_list)
    }

    private fun ago(unixSeconds: Long): String {
        val minutes = ((System.currentTimeMillis() / 1_000 - unixSeconds) / 60).toInt()
        return when {
            minutes < 1 -> context.getString(R.string.ago_now)
            minutes < 60 -> context.getString(R.string.ago_minutes, minutes)
            else -> context.getString(R.string.ago_hours, minutes / 60)
        }
    }

    private fun label(text: Int, dot: Boolean): LinearLayout {
        val label = context.text(context.getString(text), 13f, context.colorOf(R.color.secondary), bold = true)
        val row = if (dot) context.row(context.dot(), label) else context.row(label)
        return row.apply { gravity = Gravity.CENTER_VERTICAL }
    }

    private fun card(vararg children: View) = context.column(*children).apply {
        background = context.surface()
        setPadding(context.dp(18), context.dp(16), context.dp(18), context.dp(16))
    }
}
