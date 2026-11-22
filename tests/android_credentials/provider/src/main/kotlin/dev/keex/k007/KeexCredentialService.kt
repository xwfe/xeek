package dev.keex.k007

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.CancellationSignal
import android.os.OutcomeReceiver
import androidx.annotation.RequiresApi
import androidx.credentials.exceptions.ClearCredentialException
import androidx.credentials.exceptions.CreateCredentialException
import androidx.credentials.exceptions.CreateCredentialUnsupportedException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.provider.AuthenticationAction
import androidx.credentials.provider.BeginCreateCredentialRequest
import androidx.credentials.provider.BeginCreateCredentialResponse
import androidx.credentials.provider.BeginGetCredentialRequest
import androidx.credentials.provider.BeginGetCredentialResponse
import androidx.credentials.provider.BeginGetPasswordOption
import androidx.credentials.provider.CallingAppInfo
import androidx.credentials.provider.CredentialProviderService
import androidx.credentials.provider.PasswordCredentialEntry
import androidx.credentials.provider.ProviderClearCredentialStateRequest
import org.json.JSONArray
import org.json.JSONObject

/** 可信浏览器白名单，写成 androidx.credentials 核对来源用的格式。 */
private val allowlist = JSONObject().put(
    "apps",
    JSONArray(
        trustedBrowsers.map { browser ->
            val (packageName, certificate) = browser.split(':')
            val signature = JSONObject().put("build", "release")
                .put("cert_fingerprint_sha256", certificate.chunked(2).joinToString(":").uppercase())
            JSONObject().put("type", "android")
                .put("info", JSONObject().put("package_name", packageName).put("signatures", JSONArray().put(signature)))
        },
    ),
).toString()

/**
 * 包名和签名由系统给。网页来源是调用方自己填的，只有白名单里的浏览器才采信；
 * 不在白名单却填了来源的调用方直接拒绝，不退回按包名匹配。
 */
@RequiresApi(34)
fun credentialCaller(info: CallingAppInfo): Caller? {
    val origin = try {
        info.getOrigin(allowlist)
    } catch (_: IllegalStateException) {
        return null
    }
    if (origin != null) return webCaller(origin)
    return fingerprint(info.signingInfo)?.let { Caller.App(info.packageName, it) }
}

private fun sender(context: Context, code: Int, entry: String?): PendingIntent {
    val intent = Intent(context, CredentialActivity::class.java).setData(Uri.parse("keex://credential/" + entry.orEmpty()))
    return PendingIntent.getActivity(context, code, intent, PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
}

/** 第一阶段：已锁库只给解锁入口；已解锁给候选，候选只带标题和用户名。 */
@RequiresApi(34)
fun beginGet(context: Context, request: BeginGetCredentialRequest): BeginGetCredentialResponse {
    val option = request.beginGetCredentialOptions.filterIsInstance<BeginGetPasswordOption>().firstOrNull()
    val caller = request.callingAppInfo?.let(::credentialCaller)
    if (option == null || caller == null) return BeginGetCredentialResponse()
    val logins = VaultSession.logins(caller)
        ?: return BeginGetCredentialResponse(authenticationActions = listOf(AuthenticationAction("解锁 keex", sender(context, 0, null))))
    return BeginGetCredentialResponse(
        logins.mapIndexed { index, login ->
            PasswordCredentialEntry.Builder(context, login.username, sender(context, index + 1, login.id), option)
                .setDisplayName(login.title)
                .build()
        },
    )
}

/** Android 14+ 凭据提供服务，只答复密码请求。系统直接拉起，不经过主界面。 */
@RequiresApi(34)
class KeexCredentialService : CredentialProviderService() {
    override fun onBeginGetCredentialRequest(
        request: BeginGetCredentialRequest,
        cancellationSignal: CancellationSignal,
        callback: OutcomeReceiver<BeginGetCredentialResponse, GetCredentialException>,
    ) = callback.onResult(beginGet(this, request))

    override fun onBeginCreateCredentialRequest(
        request: BeginCreateCredentialRequest,
        cancellationSignal: CancellationSignal,
        callback: OutcomeReceiver<BeginCreateCredentialResponse, CreateCredentialException>,
    ) = callback.onError(CreateCredentialUnsupportedException("本实验不保存"))

    override fun onClearCredentialStateRequest(
        request: ProviderClearCredentialStateRequest,
        cancellationSignal: CancellationSignal,
        callback: OutcomeReceiver<Void?, ClearCredentialException>,
    ) = callback.onResult(null)
}
