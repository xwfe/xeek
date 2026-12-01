package dev.keex.k007

import android.app.assist.AssistStructure
import android.app.assist.AssistStructure.ViewNode
import android.content.Context
import android.content.pm.PackageManager
import android.text.InputType
import android.view.View
import android.view.autofill.AutofillId

class FillTarget(val caller: Caller, val username: AutofillId?, val password: AutofillId) {
    val ids get() = listOfNotNull(username, password).toTypedArray()
}

private const val MAX_DEPTH = 40
private const val MAX_NODES = 5000

private class Fields {
    var nodes = 0
    var tooLarge = false
    var username: AutofillId? = null
    var password: AutofillId? = null
    val origins = HashSet<String?>()
}

private fun isPassword(inputType: Int): Boolean {
    val variation = inputType and InputType.TYPE_MASK_VARIATION
    return inputType and InputType.TYPE_MASK_CLASS == InputType.TYPE_CLASS_TEXT &&
        (variation == InputType.TYPE_TEXT_VARIATION_PASSWORD || variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD)
}

private fun visit(node: ViewNode, depth: Int, inherited: String?, found: Fields) {
    if (depth > MAX_DEPTH || ++found.nodes > MAX_NODES) {
        found.tooLarge = true
        return
    }
    val origin = node.webDomain?.let { "${node.webScheme}://$it" } ?: inherited
    val id = node.autofillId
    if (id != null && node.autofillType == View.AUTOFILL_TYPE_TEXT) {
        val hints = node.autofillHints.orEmpty()
        if (View.AUTOFILL_HINT_PASSWORD in hints || isPassword(node.inputType)) {
            if (found.password == null) {
                found.password = id
                found.origins += origin
            }
        } else if (View.AUTOFILL_HINT_USERNAME in hints || View.AUTOFILL_HINT_EMAIL_ADDRESS in hints) {
            if (found.username == null) {
                found.username = id
                found.origins += origin
            }
        }
    }
    for (index in 0 until node.childCount) visit(node.getChildAt(index), depth + 1, origin, found)
}

/** 被填充 App 的签名证书。系统不让看的包（没有启动入口）返回 null。 */
private fun certificate(packages: PackageManager, name: String): String? = try {
    packages.getPackageInfo(name, PackageManager.GET_SIGNING_CERTIFICATES).signingInfo?.let(::fingerprint)
} catch (_: PackageManager.NameNotFoundException) {
    null
}

/**
 * 找出要填的字段和来源；认不出、界面树过大、字段分属不同网页时返回 null，不填。
 *
 * 网页地址是被填充的 App 自己报的，只有白名单里验过签名的浏览器才采信，而且只认 https；
 * 其他 App 报了也按它自己的包名和签名匹配。
 */
fun fillTarget(context: Context, structure: AssistStructure): FillTarget? {
    val packageName = structure.activityComponent.packageName
    if (!isExternalFillTarget(packageName, context.packageName)) return null
    val found = Fields()
    for (index in 0 until structure.windowNodeCount) visit(structure.getWindowNodeAt(index).rootViewNode, 0, null, found)
    val password = found.password ?: return null
    if (found.tooLarge || found.origins.size != 1) return null
    val certificate = certificate(context.packageManager, packageName) ?: return null
    val origin = found.origins.single()
    val caller = if (origin != null && "$packageName:$certificate" in trustedBrowsers) {
        webCaller(origin)
    } else {
        Caller.App(packageName, certificate)
    }
    return FillTarget(caller, found.username, password)
}
