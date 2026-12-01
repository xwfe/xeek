package dev.keex.k007

import android.app.assist.AssistStructure
import android.content.Intent
import android.os.Parcelable
import android.service.autofill.Dataset
import android.view.autofill.AutofillManager
import android.view.autofill.AutofillValue

/** 自动填充的解锁入口和候选入口。来源按系统这次给的界面结构重新核对。 */
class FillActivity : UnlockActivity() {
    override fun respond(): Boolean {
        @Suppress("DEPRECATION")
        val structure = intent.getParcelableExtra<AssistStructure>(AutofillManager.EXTRA_ASSIST_STRUCTURE)
        val target = structure?.let { fillTarget(this, it) }
        var result: Parcelable? = null
        if (target != null) {
            val logins = VaultSession.logins(target.caller) ?: return false
            val entry = intent.data?.lastPathSegment
            result = if (entry == null) candidates(this, target, logins) else logins.find { it.id == entry }?.let { filled(target, it) }
        }
        setResult(if (result == null) RESULT_CANCELED else RESULT_OK, Intent().putExtra(AutofillManager.EXTRA_AUTHENTICATION_RESULT, result))
        finish()
        return true
    }

    /** 取密码时库已被锁就返回 null，按取消处理。 */
    private fun filled(target: FillTarget, login: Login): Dataset? {
        val password = VaultSession.password(login.id) ?: return null
        @Suppress("DEPRECATION")
        val dataset = Dataset.Builder(label(this, login.title)).setValue(target.password, AutofillValue.forText(password))
        target.username?.let { dataset.setValue(it, AutofillValue.forText(login.username)) }
        return dataset.build()
    }
}
