package dev.keex.k007.client

import android.app.Activity
import android.os.Bundle
import android.util.Base64
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.credentials.CreateCredentialResponse
import androidx.credentials.CreatePublicKeyCredentialRequest
import androidx.credentials.CreatePublicKeyCredentialResponse
import androidx.credentials.Credential
import androidx.credentials.CredentialManager
import androidx.credentials.CredentialManagerCallback
import androidx.credentials.CredentialOption
import androidx.credentials.GetCredentialRequest
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPasswordOption
import androidx.credentials.GetPublicKeyCredentialOption
import androidx.credentials.PasswordCredential
import androidx.credentials.PublicKeyCredential
import androidx.credentials.exceptions.CreateCredentialException
import androidx.credentials.exceptions.GetCredentialException
import java.security.KeyFactory
import java.security.MessageDigest
import java.security.SecureRandom
import java.security.Signature
import java.security.spec.X509EncodedKeySpec
import org.json.JSONArray
import org.json.JSONObject

private fun base64(bytes: ByteArray) = Base64.encodeToString(bytes, Base64.URL_SAFE or Base64.NO_PADDING or Base64.NO_WRAP)

private fun bytes(text: String) = Base64.decode(text, Base64.URL_SAFE)

private fun sha256(bytes: ByteArray) = MessageDigest.getInstance("SHA-256").digest(bytes)

/**
 * 经系统凭据管理器登录的页面（Android 14+）。启动参数 origin 让它像浏览器那样替网页报来源。
 *
 * 通行密钥这一半里它同时是依赖方：自己出挑战、自己拼 clientDataJSON 并把摘要交给系统，注册时记下公钥，
 * 登录时用记下的公钥验签。参数 rp 是请求里的 rpId，默认取来源的主机名。
 * 结果行不显示秘密：密码只显示摘要前 16 位，失败时显示系统给的错误类型。
 */
class CredentialLoginActivity : Activity() {
    private val origin by lazy { intent.getStringExtra("origin") }
    private val rp by lazy { intent.getStringExtra("rp") ?: origin.orEmpty().removePrefix("https://") }
    private val keys by lazy { getSharedPreferences("passkeys", MODE_PRIVATE) }
    private lateinit var result: TextView

    /** 浏览器那一侧的 clientDataJSON 摘要；提供方只拿到摘要。 */
    private fun clientDataHash(type: String, challenge: String) = sha256(
        JSONObject().put("type", type).put("challenge", challenge).put("origin", origin).put("crossOrigin", false).toString().toByteArray(),
    )

    private fun challenge() = base64(ByteArray(32).also(SecureRandom()::nextBytes))

    private fun failed(error: Exception) {
        result.text = "失败：" + ((error as? GetCredentialException)?.type ?: (error as? CreateCredentialException)?.type ?: error.javaClass.name).substringAfterLast('.')
    }

    private fun get(option: CredentialOption, done: (Credential) -> String) {
        val callback = object : CredentialManagerCallback<GetCredentialResponse, GetCredentialException> {
            override fun onResult(response: GetCredentialResponse) {
                result.text = runCatching { done(response.credential) }.getOrElse { "失败：${it.message}" }
            }

            override fun onError(error: GetCredentialException) = failed(error)
        }
        try {
            CredentialManager.create(this).getCredentialAsync(this, GetCredentialRequest(listOf(option), origin), null, mainExecutor, callback)
        } catch (error: SecurityException) {
            failed(error)
        }
    }

    private fun password() = get(GetPasswordOption()) { credential ->
        credential as PasswordCredential
        "结果：${credential.id}|" + sha256(credential.password.toByteArray()).take(8).joinToString("") { "%02x".format(it) }
    }

    private fun register() {
        val user = intent.getStringExtra("user") ?: "passkey-user"
        val challenge = challenge()
        val request = JSONObject()
            .put("rp", JSONObject().put("id", rp).put("name", "合成网站"))
            .put("user", JSONObject().put("id", base64(user.toByteArray())).put("name", user).put("displayName", user))
            .put("challenge", challenge)
            .put("pubKeyCredParams", JSONArray().put(JSONObject().put("type", "public-key").put("alg", -7)))
            .put("authenticatorSelection", JSONObject().put("residentKey", "required").put("userVerification", "required"))
        val callback = object : CredentialManagerCallback<CreateCredentialResponse, CreateCredentialException> {
            override fun onResult(response: CreateCredentialResponse) {
                val created = JSONObject((response as CreatePublicKeyCredentialResponse).registrationResponseJson)
                keys.edit().putString(created.getString("id"), created.getJSONObject("response").getString("publicKey")).commit()
                result.text = "结果：已注册|$user"
            }

            override fun onError(error: CreateCredentialException) = failed(error)
        }
        try {
            val create = CreatePublicKeyCredentialRequest(request.toString(), clientDataHash("webauthn.create", challenge), false, origin)
            CredentialManager.create(this).createCredentialAsync(this, create, null, mainExecutor, callback)
        } catch (error: SecurityException) {
            failed(error)
        }
    }

    private fun authenticate() {
        val challenge = challenge()
        val hash = clientDataHash("webauthn.get", challenge)
        val request = JSONObject().put("challenge", challenge).put("rpId", rp).put("userVerification", "required")
        get(GetPublicKeyCredentialOption(request.toString(), hash)) { credential ->
            val asserted = JSONObject((credential as PublicKeyCredential).authenticationResponseJson)
            val response = asserted.getJSONObject("response")
            val data = bytes(response.getString("authenticatorData"))
            val key = keys.getString(asserted.getString("id"), null) ?: return@get "失败：没注册过这把钥匙"
            val verifier = Signature.getInstance("SHA256withECDSA")
            verifier.initVerify(KeyFactory.getInstance("EC").generatePublic(X509EncodedKeySpec(bytes(key))))
            verifier.update(data + hash)
            val valid = verifier.verify(bytes(response.getString("signature"))) && data.take(32) == sha256(rp.toByteArray()).toList()
            // 标志位：01 用户在场，04 用户已验证。
            if (valid && data[32].toInt() and 0x05 == 0x05) "结果：验签通过|" + String(bytes(response.getString("userHandle"))) else "失败：验签"
        }
    }

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        result = TextView(this)
        setContentView(
            LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(48, 48, 48, 48)
                fitsSystemWindows = true
                addView(TextView(context).apply { text = origin ?: context.packageName })
                for ((label, action) in listOf("凭据登录" to ::password, "创建通行密钥" to ::register, "通行密钥登录" to ::authenticate)) {
                    addView(
                        Button(context).apply {
                            text = label
                            setOnClickListener {
                                result.text = ""
                                action()
                            }
                        },
                    )
                }
                addView(result)
            },
        )
    }
}
