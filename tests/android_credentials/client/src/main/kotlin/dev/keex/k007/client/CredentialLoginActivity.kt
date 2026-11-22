package dev.keex.k007.client

import android.app.Activity
import android.os.Bundle
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.credentials.CredentialManager
import androidx.credentials.CredentialManagerCallback
import androidx.credentials.GetCredentialRequest
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPasswordOption
import androidx.credentials.PasswordCredential
import androidx.credentials.exceptions.GetCredentialException
import java.security.MessageDigest

/**
 * 经系统凭据管理器要密码的登录页（Android 14+）。启动参数 origin 让它像浏览器那样替网页报来源。
 * 结果行只显示用户名和密码的摘要前 16 位，失败时显示系统给的错误类型。
 */
class CredentialLoginActivity : Activity() {
    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        val origin = intent.getStringExtra("origin")
        val result = TextView(this)
        val login = Button(this).apply { text = "凭据登录" }
        login.setOnClickListener {
            result.text = ""
            val request = GetCredentialRequest(listOf(GetPasswordOption()), origin)
            val callback = object : CredentialManagerCallback<GetCredentialResponse, GetCredentialException> {
                override fun onResult(response: GetCredentialResponse) {
                    val credential = response.credential as PasswordCredential
                    val digest = MessageDigest.getInstance("SHA-256").digest(credential.password.toByteArray())
                    result.text = "结果：${credential.id}|" + digest.take(8).joinToString("") { "%02x".format(it) }
                }

                override fun onError(error: GetCredentialException) {
                    result.text = "失败：${error.type.substringAfterLast('.')}"
                }
            }
            try {
                CredentialManager.create(this).getCredentialAsync(this, request, null, mainExecutor, callback)
            } catch (error: SecurityException) {
                result.text = "失败：SecurityException"
            }
        }
        setContentView(
            LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(48, 48, 48, 48)
                fitsSystemWindows = true
                addView(TextView(context).apply { text = origin ?: context.packageName })
                addView(login)
                addView(result)
            },
        )
    }
}
