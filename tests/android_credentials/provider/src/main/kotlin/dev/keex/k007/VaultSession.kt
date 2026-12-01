package dev.keex.k007

import android.content.Context
import dev.keex.experiment.NativeCore
import java.io.File
import java.io.FileOutputStream
import java.util.concurrent.atomic.AtomicLong
import org.json.JSONArray

class Login(val id: String, val title: String, val username: String)

/** 本进程里唯一的已解锁库。锁库就是释放 Rust 句柄，之后每个请求都要重新解锁。 */
object VaultSession {
    /** 给 KDF 的内存上限，超出时核心不分配、直接报错。 */
    private const val KDF_BUDGET = 256L shl 20
    private var handle = 0L
    private val revocation = AtomicLong(0)
    val generation get() = revocation.get()

    val unlocked @Synchronized get() = handle != 0L

    /** 新建通行密钥后保存的副本在私有目录里；没有时用安装包里的合成库。 */
    private fun file(context: Context) = File(context.filesDir, "k007.kdbx")

    @Synchronized
    fun unlock(context: Context, password: String, expectedGeneration: Long) {
        check(generation == expectedGeneration) { "STALE_SESSION" }
        if (handle != 0L) NativeCore.close(handle)
        handle = 0
        val vault = file(context).takeIf { it.exists() }?.readBytes() ?: context.assets.open("k007.kdbx").use { it.readBytes() }
        val opened = NativeCore.open(vault, password, KDF_BUDGET)
        if (generation != expectedGeneration) {
            NativeCore.close(opened)
            error("STALE_SESSION")
        }
        handle = opened
    }

    fun lock() {
        revocation.incrementAndGet()
        synchronized(this) {
            if (handle != 0L) NativeCore.close(handle)
            handle = 0
        }
    }

    /** 已锁库时返回 null。 */
    @Synchronized
    fun logins(caller: Caller): List<Login>? {
        if (handle == 0L) return null
        return parse(
            when (caller) {
                is Caller.App -> NativeCore.appLogins(handle, caller.packageName, caller.certificate)
                is Caller.Web -> NativeCore.webLogins(handle, caller.origin)
            },
        )
    }

    private fun parse(json: String): List<Login> {
        val found = JSONArray(json)
        return List(found.length()) { index ->
            found.getJSONObject(index).run { Login(getString("id"), getString("title"), getString("username")) }
        }
    }

    /** 已锁库时返回 null；来源或请求不合规时没有候选。 */
    @Synchronized
    fun passkeys(origin: String, request: String): List<Login>? {
        if (handle == 0L) return null
        return runCatching { parse(NativeCore.passkeys(handle, origin, request)) }.getOrDefault(emptyList())
    }

    /** 调用方刚在自己的界面里核对过主密码才能调用，所以这里声明用户已验证。已锁库或核心拒绝时返回 null。 */
    @Synchronized
    fun assertPasskey(entry: String, origin: String, request: String, hash: ByteArray): String? {
        if (handle == 0L) return null
        return runCatching { NativeCore.assertPasskey(handle, entry, origin, request, hash, true) }.getOrNull()
    }

    /**
     * 新建通行密钥：先把库保存到私有目录（写临时文件、落盘、改名），成功后才返回注册响应。
     * 中途失败就锁库，内存里没保存的新条目随之丢弃。前提同 [assertPasskey]。
     */
    @Synchronized
    fun createPasskey(context: Context, password: String, origin: String, request: String, hash: ByteArray): String? {
        if (handle == 0L) return null
        return runCatching {
            val response = NativeCore.createPasskey(handle, origin, request, hash, true)
            val pending = File(file(context).path + ".tmp")
            FileOutputStream(pending).use {
                it.write(NativeCore.save(handle, password))
                it.fd.sync()
            }
            check(pending.renameTo(file(context)))
            response
        }.onFailure { lock() }.getOrNull()
    }

    /** 已锁库时返回 null。 */
    @Synchronized
    fun password(entry: String): String? = if (handle == 0L) null else NativeCore.field(handle, entry, "Password")
}
