package dev.keex.k007

import android.content.pm.SigningInfo
import java.security.MessageDigest

/** 来源只取系统给的事实：包名、签名证书，以及可信浏览器报的网页地址。 */
sealed interface Caller {
    data class App(val packageName: String, val certificate: String) : Caller
    data class Web(val host: String) : Caller
}

/** 构建时写死的可信浏览器，每项是“包名:签名证书 SHA-256”。 */
val trustedBrowsers = BuildConfig.TRUSTED_BROWSERS.split(',')

/** 当前签名证书的 SHA-256。多签名者的包不处理。 */
fun fingerprint(signing: SigningInfo): String? {
    if (signing.hasMultipleSigners()) return null
    val current = signing.signingCertificateHistory.last().toByteArray()
    return MessageDigest.getInstance("SHA-256").digest(current).joinToString("") { "%02x".format(it) }
}

/** 网页来源只认 https；主机之后带的端口、路径原样留着，由核心按整串比对，对不上就没有候选。 */
fun webCaller(origin: String): Caller.Web? =
    if (origin.startsWith("https://")) Caller.Web(origin.removePrefix("https://").lowercase()) else null
