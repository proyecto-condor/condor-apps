package org.proyectocondor.app

import android.app.Dialog
import android.content.Context
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Switch
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** A panel from the bottom with its title and close button. */
private fun sheet(context: Context, title: Int, content: View): Dialog {
    val dialog = Dialog(context, R.style.Theme_Condor_Sheet)
    val close = context.text("✕", 20f).apply {
        gravity = Gravity.CENTER
        contentDescription = context.getString(R.string.settings_close)
        background = context.surface(22)
        layoutParams = LinearLayout.LayoutParams(context.dp(44), context.dp(44))
        isFocusable = true
        setOnClickListener { dialog.dismiss() }
    }
    val header = context.row(
        context.text(context.getString(title), 22f, bold = true).apply {
            layoutParams = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f)
        },
        close,
    ).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(0, 0, 0, context.dp(18))
    }
    val corner = context.dp(28).toFloat()
    val panel = context.column(header, content).apply {
        background = GradientDrawable().apply {
            setColor(context.colorOf(R.color.sheet))
            cornerRadii = floatArrayOf(corner, corner, corner, corner, 0f, 0f, 0f, 0f)
        }
        setPadding(context.dp(20), context.dp(20), context.dp(20), context.dp(32))
    }
    dialog.setContentView(ScrollView(context).apply { addView(panel) })
    dialog.window?.apply {
        setLayout(MATCH_PARENT, WRAP_CONTENT)
        setGravity(Gravity.BOTTOM)
    }
    return dialog
}

/** The one choice of the person: sending rare domains (ADR 0010). */
internal fun settingsSheet(context: Context, contribute: Boolean, change: (Boolean) -> Unit): Dialog {
    val choice = Switch(context).apply {
        isChecked = contribute
        setText(R.string.settings_browsing_title)
        textSize = 16f
        setTextColor(-1)
        typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        setOnCheckedChangeListener { _, on -> change(on) }
    }
    val detail = context.text(
        context.getString(R.string.settings_browsing_detail), 13f, context.colorOf(R.color.secondary),
    ).apply { setPadding(0, context.dp(4), context.dp(56), 0) }
    val card = context.column(choice, detail).apply {
        background = context.surface(24)
        setPadding(context.dp(18), context.dp(18), context.dp(18), context.dp(18))
    }
    return sheet(context, R.string.settings_title, card)
}

/** Today's blocked sites, newest first. Defanged by the core and never clickable. */
internal fun blockedSheet(context: Context, blocks: List<Pair<String, Long>>): Dialog {
    val time = SimpleDateFormat("HH:mm", Locale.forLanguageTag("es"))
    val list = context.column().apply { background = context.surface(24) }
    blocks.forEachIndexed { index, (site, at) ->
        if (index > 0) {
            list.addView(
                View(context).apply { setBackgroundColor(context.colorOf(R.color.hairline)) },
                LinearLayout.LayoutParams(MATCH_PARENT, context.dp(1)).apply { leftMargin = context.dp(30) },
            )
        }
        val name = context.text(site, 14f).apply {
            typeface = Typeface.MONOSPACE
            layoutParams = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f)
        }
        val clock = context.text(time.format(Date(at * 1_000)), 13f, context.colorOf(R.color.secondary))
        list.addView(context.row(context.dot(), name, clock).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(context.dp(16), context.dp(14), context.dp(16), context.dp(14))
        })
    }
    return sheet(context, R.string.status_blocked_today, list)
}
