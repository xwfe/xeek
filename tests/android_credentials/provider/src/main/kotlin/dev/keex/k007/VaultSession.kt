package dev.keex.k007

import dev.keex.experiment.NativeCore
import org.json.JSONArray

class Login(val id: String, val title: String, val username: String)

/** 本进程里唯一的已解锁库。锁库就是释放 Rust 句柄，之后每个请求都要重新解锁。 */
object VaultSession {
    /** 给 KDF 的内存上限，超出时核心不分配、直接报错。 */
    private const val KDF_BUDGET = 256L shl 20
    private var handle = 0L

    val unlocked @Synchronized get() = handle != 0L

    @Synchronized
    fun unlock(vault: ByteArray, password: String) {
        lock()
        handle = NativeCore.open(vault, password, KDF_BUDGET)
    }

    @Synchronized
    fun lock() {
        if (handle != 0L) NativeCore.close(handle)
        handle = 0
    }

    /** 已锁库时返回 null。 */
    @Synchronized
    fun logins(caller: Caller): List<Login>? {
        if (handle == 0L) return null
        val found = JSONArray(
            when (caller) {
                is Caller.App -> NativeCore.appLogins(handle, caller.packageName, caller.certificate)
                is Caller.Web -> NativeCore.webLogins(handle, caller.host)
            },
        )
        return List(found.length()) { index ->
            found.getJSONObject(index).run { Login(getString("id"), getString("title"), getString("username")) }
        }
    }

    /** 已锁库时返回 null。 */
    @Synchronized
    fun password(entry: String): String? = if (handle == 0L) null else NativeCore.field(handle, entry, "Password")
}
