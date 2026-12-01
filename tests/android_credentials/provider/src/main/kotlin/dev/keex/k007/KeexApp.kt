package dev.keex.k007

import android.app.Activity
import android.app.Application
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.view.autofill.AutofillManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

class LockReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = VaultSession.lock()
}

class KeexApp : Application() {
    override fun onCreate() {
        super.onCreate()
        registerReceiver(LockReceiver(), IntentFilter(Intent.ACTION_SCREEN_OFF), Context.RECEIVER_NOT_EXPORTED)
    }
}

/** 只有状态、锁库和去系统设置三样；解锁只在填充流程里发生。 */
class MainActivity : Activity() {
    private lateinit var status: TextView

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        status = TextView(this)
        setContentView(
            LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(48, 48, 48, 48)
                fitsSystemWindows = true
                addView(status)
                addView(Button(this@MainActivity).apply {
                    text = "锁库"
                    setOnClickListener {
                        VaultSession.lock()
                        show()
                    }
                })
                addView(Button(this@MainActivity).apply {
                    text = "设为自动填充服务"
                    setOnClickListener {
                        startActivity(Intent(Settings.ACTION_REQUEST_SET_AUTOFILL_SERVICE, Uri.parse("package:$packageName")))
                    }
                })
            },
        )
    }

    override fun onResume() {
        super.onResume()
        show()
    }

    private fun show() {
        val chosen = getSystemService(AutofillManager::class.java).hasEnabledAutofillServices()
        status.text = (if (VaultSession.unlocked) "已解锁" else "已锁库") + (if (chosen) "，自动填充已启用" else "，自动填充未启用")
    }
}
