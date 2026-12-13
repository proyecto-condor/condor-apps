package org.proyectocondor.app

import android.app.Activity
import android.os.Build
import android.os.Bundle
import android.view.WindowInsets
import android.widget.TextView
import org.proyectocondor.core.CoreStatus
import org.proyectocondor.core.MobileCore

class MainActivity : Activity() {
    @Suppress("DEPRECATION")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        val root = findViewById<android.view.View>(R.id.screen)
        root.setOnApplyWindowInsetsListener { view, insets ->
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                val bars = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
                view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            } else {
                view.setPadding(insets.systemWindowInsetLeft, insets.systemWindowInsetTop,
                    insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
            }
            insets
        }
        root.requestApplyInsets()
        val description = findViewById<TextView>(R.id.description)
        description.setText(readStatus())
    }

    private fun readStatus(): Int = try {
        MobileCore().use { core ->
            when (core.status()) {
                CoreStatus.UNAVAILABLE -> R.string.core_unavailable
                CoreStatus.NO_VERIFIED_LIST, CoreStatus.STOPPED, CoreStatus.ACTIVE -> R.string.protection_pending
            }
        }
    } catch (_: LinkageError) {
        R.string.core_unavailable
    } catch (_: RuntimeException) {
        R.string.core_unavailable
    }
}
