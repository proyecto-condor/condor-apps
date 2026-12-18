package org.proyectocondor.app

import android.Manifest
import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.drawable.GradientDrawable
import android.net.VpnService
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Space
import android.widget.TextView
import org.proyectocondor.vpn.CondorVpnService
import org.proyectocondor.vpn.Flag
import org.proyectocondor.vpn.StatusChannel
import org.proyectocondor.vpn.TunnelStatus

/** The single screen: one big control, its state in words, and what the core reports. */
class MainActivity : Activity() {
    private lateinit var aurora: AuroraView
    private lateinit var power: PowerButton
    private lateinit var state: TextView
    private lateinit var cards: StatusCards

    private val handler = Handler(Looper.getMainLooper())
    private var receiver: BroadcastReceiver? = null
    private var status: TunnelStatus? = null
    private var answeredAt = 0L

    private val watch = object : Runnable {
        override fun run() {
            StatusChannel.ask(this@MainActivity)
            render()
            handler.postDelayed(this, if (phase() == Phase.CONNECTING) 500L else 3_000L)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(screen())
    }

    override fun onResume() {
        super.onResume()
        receiver = StatusChannel.onStatus(this) {
            status = it
            answeredAt = SystemClock.elapsedRealtime()
            render()
        }
        bringBack()
        handler.post(watch)
    }

    override fun onPause() {
        handler.removeCallbacks(watch)
        receiver?.let(::unregisterReceiver)
        receiver = null
        super.onPause()
    }

    /**
     * The person left protection on but the service may be gone: some phones don't start it after
     * a restart, or close it. Starting a running one changes nothing.
     */
    private fun bringBack() {
        val wanted = Flag.protection(this)
        if (!wanted.isOn) return
        if (VpnService.prepare(this) == null) CondorVpnService.turnOn(this) else wanted.isOn = false
    }

    /** On if the service answered lately; coming up while the person wants it and it has not. */
    private fun phase(): Phase = when {
        !Flag.protection(this).isOn -> Phase.OFF
        status != null && SystemClock.elapsedRealtime() - answeredAt < 7_000 -> Phase.ON
        else -> Phase.CONNECTING
    }

    private fun render() {
        val phase = phase()
        if (phase == Phase.ON && power.phase != Phase.ON) {
            power.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
        }
        aurora.phase = phase
        power.phase = phase
        state.setText(
            when (phase) {
                Phase.OFF -> R.string.state_off
                Phase.CONNECTING -> R.string.state_connecting
                Phase.ON -> R.string.state_on
            }
        )
        state.alpha = if (phase == Phase.ON) 1f else 0.75f
        cards.view.visibility = if (phase == Phase.ON) View.VISIBLE else View.INVISIBLE
        if (phase == Phase.ON) status?.let(cards::show)
    }

    private fun toggle() {
        if (Flag.protection(this).isOn) {
            CondorVpnService.turnOff(this)
            status = null
            render()
        } else {
            askNotifications()
        }
    }

    /** The one moment the app asks: when the person turns protection on. */
    private fun askNotifications() {
        val permission = Manifest.permission.POST_NOTIFICATIONS
        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission(permission) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(permission), NOTIFICATIONS)
        } else {
            askVpn()
        }
    }

    /** Protection goes on whatever the answer: denying only silences the block notices. */
    override fun onRequestPermissionsResult(code: Int, permissions: Array<out String>, results: IntArray) {
        if (code == NOTIFICATIONS) askVpn()
    }

    private fun askVpn() {
        val consent = VpnService.prepare(this) ?: return turnOn()
        startActivityForResult(consent, VPN)
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        if (requestCode == VPN && resultCode == RESULT_OK) turnOn()
    }

    private fun turnOn() {
        status = null
        CondorVpnService.turnOn(this)
        handler.removeCallbacks(watch)
        handler.post(watch)
    }

    private fun showSettings() {
        val flag = Flag.contribution(this)
        settingsSheet(this, flag.isOn) { on ->
            flag.isOn = on
            CondorVpnService.contributionChanged(this, running = phase() == Phase.ON)
        }.show()
    }

    private fun screen(): View {
        aurora = AuroraView(this)
        power = PowerButton(this).apply {
            setOnClickListener { toggle() }
            layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT)
        }
        state = text("", 22f, bold = true).apply {
            gravity = Gravity.CENTER
            layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT)
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }
        cards = StatusCards(this) { status?.let { blockedSheet(this, it.recentBlocks).show() } }

        val wordmark = ImageView(this).apply {
            setImageResource(R.drawable.wordmark)
            contentDescription = getString(R.string.app_name)
            layoutParams = LinearLayout.LayoutParams(dp(112), dp(38))
        }
        val gear = ImageView(this).apply {
            setImageResource(R.drawable.ic_settings)
            scaleType = ImageView.ScaleType.CENTER
            contentDescription = getString(R.string.settings_title)
            background = surface(22).apply { shape = GradientDrawable.OVAL }
            layoutParams = LinearLayout.LayoutParams(dp(44), dp(44))
            isFocusable = true
            setOnClickListener { showSettings() }
        }
        val header = row(wordmark, Space(this).apply { layoutParams = LinearLayout.LayoutParams(0, 0, 1f) }, gear)
            .apply { gravity = Gravity.CENTER_VERTICAL }

        val content = column(header, stretch(), power, state, stretch(), cards.view)
            .apply { setPadding(dp(20), dp(12), dp(20), dp(12)) }

        val scroll = ScrollView(this).apply {
            isFillViewport = true
            addView(content)
            // Android 15 draws every app under the system bars.
            fitsSystemWindows = true
        }
        return FrameLayout(this).apply {
            addView(aurora, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            addView(scroll, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        }
    }

    /** Takes the free height of the screen. */
    private fun stretch() = Space(this).apply {
        layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f)
    }

    private companion object {
        const val NOTIFICATIONS = 1
        const val VPN = 2
    }
}
