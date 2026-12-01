package dev.keex.k007

import android.app.Activity
import android.os.Bundle
import android.text.InputType
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.concurrent.thread

/** 系统在别的 App 上面拉起的界面：已解锁就直接答复系统，已锁库先要主密码。 */
abstract class UnlockActivity : Activity() {
    private var attempt: UnlockAttempt? = null

    override fun finish() {
        attempt?.cancel()
        super.finish()
    }

    override fun onDestroy() {
        attempt?.cancel()
        verified = null
        super.onDestroy()
    }

    /** 已解锁时把结果交还系统并结束；返回 false 表示要先在这里输主密码。 */
    protected abstract fun respond(): Boolean

    /** 用户刚在这个界面输对的主密码，只在随后那一次 [respond] 里有值。 */
    protected var verified: String? = null
        private set

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        if (!respond()) showUnlock()
    }

    private fun showUnlock() {
        val status = TextView(this)
        val password = EditText(this).apply {
            hint = "主密码"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
            importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO
        }
        val unlock = Button(this).apply { text = "解锁" }
        unlock.setOnClickListener {
            val generation = VaultSession.generation
            val pending = UnlockAttempt { VaultSession.generation == generation }
            attempt = pending
            val typed = password.text.toString()
            password.text.clear()
            unlock.isEnabled = false
            status.text = "正在解锁"
            thread {
                val opened = runCatching {
                    pending.unlock({ VaultSession.unlock(applicationContext, typed, generation) }, VaultSession::lock)
                }.getOrDefault(false)
                runOnUiThread {
                    val done = opened && pending.complete({
                        verified = typed
                        try { respond() } finally { verified = null }
                    }, VaultSession::lock)
                    if (done) return@runOnUiThread
                    status.text = "解锁失败"
                    unlock.isEnabled = true
                }
            }
        }
        setContentView(
            LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(48, 48, 48, 48)
                fitsSystemWindows = true
                addView(TextView(context).apply { text = "解锁 keex" })
                addView(password)
                addView(unlock)
                addView(status)
            },
        )
        password.requestFocus()
    }
}
