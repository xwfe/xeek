package dev.keex.k007

import android.content.Intent
import androidx.annotation.RequiresApi
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPasswordOption
import androidx.credentials.PasswordCredential
import androidx.credentials.exceptions.NoCredentialException
import androidx.credentials.provider.PendingIntentHandler

/**
 * 凭据提供服务的解锁入口和候选入口。系统在最终阶段重新给出调用方，这里按它重新核对、重新查候选，
 * 选中的条目仍在候选里才取密码；第一阶段的结果一概不沿用。
 */
@RequiresApi(34)
class CredentialActivity : UnlockActivity() {
    override fun respond(): Boolean {
        val result = Intent()
        val begin = PendingIntentHandler.retrieveBeginGetCredentialRequest(intent)
        val get = PendingIntentHandler.retrieveProviderGetCredentialRequest(intent)
        if (begin != null) {
            if (!VaultSession.unlocked) return false
            PendingIntentHandler.setBeginGetCredentialResponse(result, beginGet(this, begin))
        } else if (get != null) {
            val caller = credentialCaller(get.callingAppInfo).takeIf { get.credentialOptions.any { it is GetPasswordOption } }
            val logins = if (caller == null) emptyList() else VaultSession.logins(caller) ?: return false
            val login = logins.find { it.id == intent.data?.lastPathSegment }
            val password = login?.let { VaultSession.password(it.id) }
            if (password == null) {
                PendingIntentHandler.setGetCredentialException(result, NoCredentialException())
            } else {
                PendingIntentHandler.setGetCredentialResponse(result, GetCredentialResponse(PasswordCredential(login.username, password)))
            }
        }
        setResult(RESULT_OK, result)
        finish()
        return true
    }
}
