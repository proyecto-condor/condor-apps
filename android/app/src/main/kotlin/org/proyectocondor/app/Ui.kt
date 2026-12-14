package org.proyectocondor.app

import android.content.Context
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.provider.Settings
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView

internal fun Context.dp(value: Int): Int = (value * resources.displayMetrics.density + 0.5f).toInt()

@Suppress("DEPRECATION") // Context.getColor needs Android 6.
internal fun Context.colorOf(id: Int): Int = resources.getColor(id)

/** "Remove animations" in the system settings stops every loop. */
internal fun Context.animationsOff(): Boolean =
    Settings.Global.getFloat(contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f

internal fun Context.text(
    value: CharSequence,
    size: Float,
    color: Int = -1,
    bold: Boolean = false,
): TextView = TextView(this).apply {
    text = value
    textSize = size
    setTextColor(color)
    if (bold) typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
}

internal fun Context.column(vararg children: View): LinearLayout = LinearLayout(this).apply {
    orientation = LinearLayout.VERTICAL
    children.forEach { addView(it) }
}

internal fun Context.row(vararg children: View): LinearLayout = LinearLayout(this).apply {
    orientation = LinearLayout.HORIZONTAL
    children.forEach { addView(it) }
}

/** A grouped surface: a faint fill and a hairline, what stands for iOS's glass. */
internal fun Context.surface(radius: Int = 26): GradientDrawable = GradientDrawable().apply {
    setColor(colorOf(R.color.surface))
    setStroke(dp(1), colorOf(R.color.hairline))
    cornerRadius = dp(radius).toFloat()
}

/** The red dot that goes with what was blocked. */
internal fun Context.dot(): View = View(this).apply {
    background = GradientDrawable().apply {
        shape = GradientDrawable.OVAL
        setColor(colorOf(R.color.danger))
    }
    layoutParams = LinearLayout.LayoutParams(dp(7), dp(7)).apply { rightMargin = dp(7) }
}
