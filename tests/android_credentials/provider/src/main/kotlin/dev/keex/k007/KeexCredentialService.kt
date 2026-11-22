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
import androidx.credentials.provider.BeginCreatePublicKeyCredentialRequest
import androidx.credentials.provider.BeginGetCredentialRequest
import androidx.credentials.provider.BeginGetCredentialResponse
import androidx.credentials.provider.BeginGetPasswordOption
import androidx.credentials.provider.BeginGetPublicKeyCredentialOption
import androidx.credentials.provider.CallingAppInfo
import androidx.credentials.provider.CreateEntry
import androidx.credentials.provider.CredentialEntry
import androidx.credentials.provider.CredentialProviderService
import androidx.credentials.provider.PasswordCredentialEntry
import androidx.credentials.provider.ProviderClearCredentialStateRequest
import androidx.credentials.provider.PublicKeyCredentialEntry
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

/**
 * 通行密钥只收白名单浏览器报的网页来源。普通 App 要先核对它和网站的 Digital Asset Links 才能用网站的
 * 通行密钥，这一步没做，所以一律不给。
 */
@RequiresApi(34)
fun passkeyOrigin(info: CallingAppInfo): String? = try {
    info.getOrigin(allowlist)
} catch (_: IllegalStateException) {
    null
}

/** 系统点开候选时拉起 [CredentialActivity]；地址里带着候选的种类和条目 ID。 */
private fun sender(context: Context, path: String): PendingIntent {
    val intent = Intent(context, CredentialActivity::class.java).setData(Uri.parse("keex://credential/$path"))
    return PendingIntent.getActivity(context, 0, intent, PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
}

/** 第一阶段：已锁库只给解锁入口；已解锁给候选，候选只带标题和用户名。 */
@RequiresApi(34)
fun beginGet(context: Context, request: BeginGetCredentialRequest): BeginGetCredentialResponse {
    val info = request.callingAppInfo ?: return BeginGetCredentialResponse()
    val locked = BeginGetCredentialResponse(authenticationActions = listOf(AuthenticationAction("解锁 keex", sender(context, "unlock"))))
    val entries = mutableListOf<CredentialEntry>()
    for (option in request.beginGetCredentialOptions) {
        when (option) {
            is BeginGetPasswordOption -> {
                val logins = VaultSession.logins(credentialCaller(info) ?: continue) ?: return locked
                logins.mapTo(entries) { login ->
                    PasswordCredentialEntry.Builder(context, login.username, sender(context, "password/${login.id}"), option)
                        .setDisplayName(login.title)
                        .build()
                }
            }
            is BeginGetPublicKeyCredentialOption -> {
                val logins = VaultSession.passkeys(passkeyOrigin(info) ?: continue, option.requestJson) ?: return locked
                logins.mapTo(entries) { login ->
                    PublicKeyCredentialEntry.Builder(context, login.username, sender(context, "passkey/${login.id}"), option)
                        .setDisplayName(login.title)
                        .build()
                }
            }
        }
    }
    return BeginGetCredentialResponse(entries)
}

/** 新建只接可信浏览器来的通行密钥请求；密码不保存。这一步不读库，所以不用先解锁。 */
@RequiresApi(34)
fun beginCreate(context: Context, request: BeginCreateCredentialRequest): BeginCreateCredentialResponse? {
    val trusted = request is BeginCreatePublicKeyCredentialRequest && request.callingAppInfo?.let(::passkeyOrigin) != null
    return if (trusted) BeginCreateCredentialResponse(listOf(CreateEntry("keex 合成库", sender(context, "create")))) else null
}

/** Android 14+ 凭据提供服务：答复密码和通行密钥请求，新建只接通行密钥。系统直接拉起，不经过主界面。 */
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
    ) = beginCreate(this, request)?.let(callback::onResult) ?: callback.onError(CreateCredentialUnsupportedException("本实验不保存"))

    override fun onClearCredentialStateRequest(
        request: ProviderClearCredentialStateRequest,
        cancellationSignal: CancellationSignal,
        callback: OutcomeReceiver<Void?, ClearCredentialException>,
    ) = callback.onResult(null)
}
