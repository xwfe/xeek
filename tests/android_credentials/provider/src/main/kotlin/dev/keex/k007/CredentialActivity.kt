package dev.keex.k007

import android.content.Intent
import androidx.annotation.RequiresApi
import androidx.credentials.CreatePublicKeyCredentialRequest
import androidx.credentials.CreatePublicKeyCredentialResponse
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPasswordOption
import androidx.credentials.GetPublicKeyCredentialOption
import androidx.credentials.PasswordCredential
import androidx.credentials.PublicKeyCredential
import androidx.credentials.exceptions.CreateCredentialUnknownException
import androidx.credentials.exceptions.NoCredentialException
import androidx.credentials.provider.PendingIntentHandler

/**
 * 凭据提供服务的解锁入口、候选入口和新建入口。系统在最终阶段重新给出调用方和请求，这里按它们重新核对、
 * 重新查候选，选中的条目仍在候选里才取密码或签名；第一阶段的结果一概不沿用。
 *
 * 通行密钥的签名和新建都要求用户刚在这个界面输过主密码，库已经解锁也一样：响应里的“用户已验证”说的是这一次。
 */
@RequiresApi(34)
class CredentialActivity : UnlockActivity() {
    override fun respond(): Boolean {
        val result = Intent()
        val begin = PendingIntentHandler.retrieveBeginGetCredentialRequest(intent)
        val get = PendingIntentHandler.retrieveProviderGetCredentialRequest(intent)
        val create = PendingIntentHandler.retrieveProviderCreateCredentialRequest(intent)
        val entry = intent.data?.lastPathSegment.orEmpty()
        if (begin != null) {
            if (!VaultSession.unlocked) return false
            PendingIntentHandler.setBeginGetCredentialResponse(result, beginGet(this, begin))
        } else if (get != null) {
            val credential = if (intent.data?.pathSegments?.firstOrNull() == "passkey") {
                val option = get.credentialOptions.filterIsInstance<GetPublicKeyCredentialOption>().firstOrNull()
                val origin = passkeyOrigin(get.callingAppInfo)
                val hash = option?.clientDataHash
                if (option == null || origin == null || hash == null) {
                    null
                } else {
                    verified ?: return false
                    VaultSession.assertPasskey(entry, origin, option.requestJson, hash)?.let(::PublicKeyCredential)
                }
            } else {
                val caller = credentialCaller(get.callingAppInfo).takeIf { get.credentialOptions.any { it is GetPasswordOption } }
                val logins = if (caller == null) emptyList() else VaultSession.logins(caller) ?: return false
                val login = logins.find { it.id == entry }
                login?.let { VaultSession.password(it.id) }?.let { PasswordCredential(login.username, it) }
            }
            if (credential == null) {
                PendingIntentHandler.setGetCredentialException(result, NoCredentialException())
            } else {
                PendingIntentHandler.setGetCredentialResponse(result, GetCredentialResponse(credential))
            }
        } else if (create != null) {
            val request = create.callingRequest as? CreatePublicKeyCredentialRequest
            val origin = passkeyOrigin(create.callingAppInfo)
            val hash = request?.clientDataHash
            val response = if (request == null || origin == null || hash == null) {
                null
            } else {
                VaultSession.createPasskey(applicationContext, verified ?: return false, origin, request.requestJson, hash)
            }
            if (response == null) {
                PendingIntentHandler.setCreateCredentialException(result, CreateCredentialUnknownException("没有保存"))
            } else {
                PendingIntentHandler.setCreateCredentialResponse(result, CreatePublicKeyCredentialResponse(response))
            }
        }
        setResult(RESULT_OK, result)
        finish()
        return true
    }
}
