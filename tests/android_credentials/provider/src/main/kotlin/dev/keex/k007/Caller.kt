package dev.keex.k007

import android.content.pm.SigningInfo
import java.security.MessageDigest

/** 来源只取系统给的事实：包名、签名证书，以及可信浏览器报的网页地址。 */
sealed interface Caller {
    data class App(val packageName: String, val certificate: String) : Caller
    data class Web(val origin: String) : Caller
}

/** 构建时写死的可信浏览器，每项是“包名:签名证书 SHA-256”。 */
val trustedBrowsers = BuildConfig.TRUSTED_BROWSERS.split(',')

/** 当前签名证书的 SHA-256。多签名者的包不处理。 */
fun fingerprint(signing: SigningInfo): String? {
    if (signing.hasMultipleSigners()) return null
    val current = signing.signingCertificateHistory.last().toByteArray()
    return MessageDigest.getInstance("SHA-256").digest(current).joinToString("") { "%02x".format(it) }
}

/** 原文交给 Rust 的统一 URL 策略判断，平台壳不提前解码或去掉端口。 */
fun webCaller(origin: String): Caller.Web = Caller.Web(origin)

internal fun isExternalFillTarget(activityPackage: String, providerPackage: String): Boolean =
    activityPackage != providerPackage
