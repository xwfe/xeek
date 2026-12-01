package dev.keex.k007.client

import android.app.Activity
import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.View
import android.view.ViewStructure
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import java.security.MessageDigest

/**
 * 被填充的登录页。启动参数 domain 让它像浏览器那样自报网页地址，用来验证填充方不轻信这个地址。
 * 结果行只显示用户名和密码的摘要前 16 位，给测试脚本核对。
 */
class LoginActivity : Activity() {
    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        val domain = intent.getStringExtra("domain")
        val username = EditText(this).apply {
            hint = "用户名"
            setAutofillHints(View.AUTOFILL_HINT_USERNAME)
        }
        val password = EditText(this).apply {
            hint = "密码"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
            setAutofillHints(View.AUTOFILL_HINT_PASSWORD)
        }
        val result = TextView(this)
        val watcher = object : TextWatcher {
            override fun beforeTextChanged(text: CharSequence, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(text: CharSequence, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(text: Editable) {
                val digest = MessageDigest.getInstance("SHA-256").digest(password.text.toString().toByteArray())
                result.text = "结果：${username.text}|" + digest.take(8).joinToString("") { "%02x".format(it) }
            }
        }
        username.addTextChangedListener(watcher)
        password.addTextChangedListener(watcher)
        val form = object : LinearLayout(this) {
            override fun onProvideAutofillStructure(structure: ViewStructure, flags: Int) {
                super.onProvideAutofillStructure(structure, flags)
                domain?.let(structure::setWebDomain)
            }
        }
        setContentView(
            form.apply {
                orientation = LinearLayout.VERTICAL
                importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_YES
                setPadding(48, 48, 48, 48)
                fitsSystemWindows = true
                addView(TextView(context).apply { text = domain ?: context.packageName })
                addView(username)
                addView(password)
                addView(result)
            },
        )
    }
}
