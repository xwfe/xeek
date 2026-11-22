package dev.keex.k007

import android.app.Activity
import android.app.assist.AssistStructure
import android.content.Intent
import android.os.Bundle
import android.os.Parcelable
import android.service.autofill.Dataset
import android.text.InputType
import android.view.View
import android.view.WindowManager
import android.view.autofill.AutofillManager
import android.view.autofill.AutofillValue
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.concurrent.thread

/** 系统在别的 App 上面拉起：解锁，或把选中的条目交还系统。来源按系统这次给的界面结构重新核对。 */
class FillActivity : Activity() {
    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        if (!respond()) showUnlock()
    }

    /** 已解锁就把结果交还系统并结束；已锁库返回 false。 */
    private fun respond(): Boolean {
        @Suppress("DEPRECATION")
        val structure = intent.getParcelableExtra<AssistStructure>(AutofillManager.EXTRA_ASSIST_STRUCTURE)
        val target = structure?.let { fillTarget(this, it) }
        var result: Parcelable? = null
        if (target != null) {
            val logins = VaultSession.logins(target.caller) ?: return false
            val entry = intent.data?.lastPathSegment
            result = if (entry == null) candidates(this, target, logins) else logins.find { it.id == entry }?.let { filled(target, it) }
        }
        setResult(if (result == null) RESULT_CANCELED else RESULT_OK, Intent().putExtra(AutofillManager.EXTRA_AUTHENTICATION_RESULT, result))
        finish()
        return true
    }

    /** 取密码时库已被锁就返回 null，按取消处理。 */
    private fun filled(target: FillTarget, login: Login): Dataset? {
        val password = VaultSession.password(login.id) ?: return null
        @Suppress("DEPRECATION")
        val dataset = Dataset.Builder(label(this, login.title)).setValue(target.password, AutofillValue.forText(password))
        target.username?.let { dataset.setValue(it, AutofillValue.forText(login.username)) }
        return dataset.build()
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
            val typed = password.text.toString()
            password.text.clear()
            unlock.isEnabled = false
            status.text = "正在解锁"
            thread {
                val opened = runCatching { VaultSession.unlock(assets.open("k007.kdbx").use { it.readBytes() }, typed) }.isSuccess
                runOnUiThread {
                    if (opened && respond()) return@runOnUiThread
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
                addView(TextView(this@FillActivity).apply { text = "解锁 keex" })
                addView(password)
                addView(unlock)
                addView(status)
            },
        )
    }
}
