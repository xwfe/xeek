package dev.keex.k007

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.IntentSender
import android.net.Uri
import android.os.CancellationSignal
import android.service.autofill.AutofillService
import android.service.autofill.Dataset
import android.service.autofill.FillCallback
import android.service.autofill.FillRequest
import android.service.autofill.FillResponse
import android.service.autofill.SaveCallback
import android.service.autofill.SaveRequest
import android.widget.RemoteViews

fun label(context: Context, text: String) =
    RemoteViews(context.packageName, R.layout.candidate).apply { setTextViewText(R.id.candidate, text) }

/**
 * 交给系统的入口，点了才进 FillActivity。系统要往里补界面结构，所以按协议用 MUTABLE；
 * 目标写死，每个条目一个地址和 request code。
 */
private fun sender(context: Context, code: Int, entry: String?): IntentSender {
    val intent = Intent(context, FillActivity::class.java).setData(Uri.parse("keex://fill/" + entry.orEmpty()))
    return PendingIntent.getActivity(context, code, intent, PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_UPDATE_CURRENT).intentSender
}

/** 已锁库时只给解锁入口。 */
fun locked(context: Context, target: FillTarget): FillResponse =
    FillResponse.Builder().setAuthentication(target.ids, sender(context, 0, null), label(context, "解锁 keex")).build()

/** 候选只带标题和用户名；密码等用户选中、再核对一次之后才取。 */
fun candidates(context: Context, target: FillTarget, logins: List<Login>): FillResponse? {
    if (logins.isEmpty()) return null
    val response = FillResponse.Builder()
    logins.forEachIndexed { index, login ->
        val dataset = Dataset.Builder()
        target.ids.forEach { dataset.setValue(it, null, label(context, "${login.title}\n${login.username}")) }
        response.addDataset(dataset.setAuthentication(sender(context, index + 1, login.id)).build())
    }
    return response.build()
}

/** 系统直接拉起，不经过主界面。 */
class KeexAutofillService : AutofillService() {
    override fun onFillRequest(request: FillRequest, signal: CancellationSignal, callback: FillCallback) {
        val target = fillTarget(this, request.fillContexts.last().structure)
        val logins = target?.let { VaultSession.logins(it.caller) }
        callback.onSuccess(
            when {
                target == null -> null
                logins == null -> locked(this, target)
                else -> candidates(this, target, logins)
            },
        )
    }

    override fun onSaveRequest(request: SaveRequest, callback: SaveCallback) = callback.onFailure("本实验不保存")
}
