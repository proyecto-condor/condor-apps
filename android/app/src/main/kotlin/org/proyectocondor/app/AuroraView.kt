package org.proyectocondor.app

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.Shader
import android.os.SystemClock
import android.view.View
import kotlin.math.cos
import kotlin.math.sin

/**
 * The light behind the screen: soft fields that drift slowly. Graphite when off, the green of
 * "active" when on. Gradients are built once per size and colour, for low-end phones.
 */
internal class AuroraView(context: Context) : View(context) {
    private class Field(val size: Float, val x: Float, val y: Float, val speed: Float, val offset: Float) {
        val paint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.DITHER_FLAG)
    }

    private val fields = listOf(
        Field(1.25f, 0.50f, 0.40f, 0.05f, 0.0f),
        Field(1.00f, 0.15f, 0.62f, 0.07f, 1.7f),
        Field(0.90f, 0.88f, 0.22f, 0.06f, 3.1f),
        Field(1.30f, 0.60f, 0.92f, 0.04f, 4.4f),
    )
    private val still = context.animationsOff()

    var phase = Phase.OFF
        set(value) {
            if (field != value) {
                field = value
                shade()
            }
        }

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) = shade()

    override fun onDraw(canvas: Canvas) {
        canvas.drawColor(Color.BLACK)
        val t = if (still) 0f else (SystemClock.uptimeMillis() % 3_600_000L) / 1_000f
        for (field in fields) {
            val cx = width * (field.x + 0.08f * sin(t * field.speed + field.offset))
            val cy = height * (field.y + 0.05f * cos(t * field.speed * 0.8f + field.offset))
            canvas.save()
            canvas.translate(cx, cy)
            canvas.drawCircle(0f, 0f, width * field.size / 2, field.paint)
            canvas.restore()
        }
        if (!still && isShown) postInvalidateDelayed(FRAME_MILLIS)
    }

    private fun shade() {
        if (width == 0) return
        val safe = context.colorOf(R.color.safe)
        fields.forEachIndexed { index, field ->
            val color = when {
                phase == Phase.OFF -> if (index == 0) Color.rgb(36, 36, 38) else Color.rgb(20, 23, 28)
                else -> withAlpha(safe, if (index == 0) 0.22f else 0.12f)
            }
            field.paint.shader = RadialGradient(
                0f, 0f, width * field.size / 2, color, withAlpha(color, 0f), Shader.TileMode.CLAMP,
            )
        }
        invalidate()
    }

    private companion object {
        const val FRAME_MILLIS = 50L
    }
}

internal fun withAlpha(color: Int, alpha: Float): Int =
    Color.argb((alpha * 255).toInt(), Color.red(color), Color.green(color), Color.blue(color))
