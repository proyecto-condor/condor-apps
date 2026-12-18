package org.proyectocondor.app

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import kotlin.math.min

/** Where protection is, as the person sees it. */
internal enum class Phase { OFF, CONNECTING, ON }

/**
 * The one big control, as VPN apps have it: a disc with the power glyph. Rings breathe while
 * protection is on; an arc turns while it comes up.
 */
internal class PowerButton(context: Context) : View(context) {
    private val diameter = context.dp(176).toFloat()
    private val safe = context.colorOf(R.color.safe)
    private val still = context.animationsOff()
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.DITHER_FLAG)
    private val glow = RadialGradient(
        0f, 0f, diameter * 0.95f,
        intArrayOf(withAlpha(safe, 0.32f), withAlpha(safe, 0.32f), withAlpha(safe, 0f)),
        floatArrayOf(0f, 0.2f, 1f), Shader.TileMode.CLAMP,
    )
    private val box = RectF()

    var phase = Phase.OFF
        set(value) {
            field = value
            contentDescription = context.getString(
                if (value == Phase.OFF) R.string.action_turn_on else R.string.action_turn_off
            )
            invalidate()
        }

    init {
        isClickable = true
        isFocusable = true
        phase = Phase.OFF
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val side = (diameter + context.dp(110)).toInt()
        setMeasuredDimension(resolveSize(side, widthMeasureSpec), resolveSize(side, heightMeasureSpec))
    }

    /** A slight press. */
    override fun onTouchEvent(event: MotionEvent): Boolean {
        val pressed = event.action == MotionEvent.ACTION_DOWN || event.action == MotionEvent.ACTION_MOVE
        animate().scaleX(if (pressed) 0.96f else 1f).scaleY(if (pressed) 0.96f else 1f).duration = 120
        return super.onTouchEvent(event)
    }

    override fun onDraw(canvas: Canvas) {
        // Narrow screens of old phones shrink the whole drawing.
        val fit = min(1f, min(width, height) / (diameter + context.dp(110)))
        canvas.translate(width / 2f, height / 2f)
        canvas.scale(fit, fit)
        val seconds = SystemClock.uptimeMillis() / 1_000.0
        val radius = diameter / 2

        if (phase != Phase.OFF) {
            paint.style = Paint.Style.FILL
            paint.color = Color.BLACK
            paint.shader = glow
            paint.alpha = if (phase == Phase.ON) 255 else 90
            canvas.drawCircle(0f, 0f, diameter * 0.95f, paint)
            paint.shader = null
        }
        if (phase == Phase.ON) rings(canvas, radius, seconds)
        if (phase != Phase.ON) stroke(canvas, radius + context.dp(14), withAlpha(Color.WHITE, 0.10f), 1f)
        if (phase == Phase.CONNECTING) arc(canvas, radius + context.dp(13), seconds)

        paint.style = Paint.Style.FILL
        paint.color = if (phase == Phase.ON) withAlpha(safe, 0.12f) else withAlpha(Color.WHITE, 0.05f)
        canvas.drawCircle(0f, 0f, radius, paint)
        stroke(canvas, radius, withAlpha(Color.WHITE, 0.10f), 1f)
        glyph(canvas)

        if (!still && phase != Phase.OFF && isShown) postInvalidateDelayed(33)
    }

    private fun rings(canvas: Canvas, radius: Float, seconds: Double) {
        if (still) return stroke(canvas, radius + context.dp(22), withAlpha(safe, 0.35f), 1.5f)
        repeat(3) { index ->
            val progress = ((seconds / 3.6 + index / 3.0) % 1.0).toFloat()
            stroke(
                canvas, (radius + context.dp(4)) * (1 + progress * 0.42f),
                withAlpha(safe, 0.45f * (1 - progress)), 1.5f,
            )
        }
    }

    private fun arc(canvas: Canvas, radius: Float, seconds: Double) {
        lines(safe, 3f)
        box.set(-radius, -radius, radius, radius)
        val start = if (still) -90f else ((seconds * 300) % 360).toFloat()
        canvas.drawArc(box, start, 86f, false, paint)
    }

    private fun glyph(canvas: Canvas) {
        val color = when (phase) {
            Phase.OFF -> withAlpha(Color.WHITE, 0.88f)
            Phase.CONNECTING -> withAlpha(Color.WHITE, 0.55f)
            Phase.ON -> safe
        }
        val half = diameter * 0.13f
        lines(color, 0f)
        paint.strokeWidth = diameter * 0.026f
        box.set(-half, -half, half, half)
        canvas.drawArc(box, -50f, 280f, false, paint)
        canvas.drawLine(0f, -half * 1.2f, 0f, -half * 0.1f, paint)
    }

    private fun stroke(canvas: Canvas, radius: Float, color: Int, width: Float) {
        lines(color, width)
        canvas.drawCircle(0f, 0f, radius, paint)
    }

    private fun lines(color: Int, widthDp: Float) {
        paint.style = Paint.Style.STROKE
        paint.strokeCap = Paint.Cap.ROUND
        paint.color = color
        paint.strokeWidth = widthDp * resources.displayMetrics.density
    }
}
