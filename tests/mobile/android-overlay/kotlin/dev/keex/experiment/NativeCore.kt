package dev.keex.experiment

/** 和 Flutter 用的是同一个 libkeex_wasm_core.so，但走 JNI，不需要 Dart 也不需要 Flutter 引擎。 */
object NativeCore {
    init {
        System.loadLibrary("keex_wasm_core")
    }

    external fun open(data: ByteArray, password: String, budget: Long): Long
    external fun summary(handle: Long): String
    /** 候选条目的 JSON（ID、标题、用户名），不含密码。来源身份由调用方先用系统接口核实。 */
    external fun appLogins(handle: Long, packageName: String, certificate: String): String
    external fun webLogins(handle: Long, origin: String): String
    external fun field(handle: Long, entry: String, field: String): String
    /** 下面三个只在带 passkey 特性编出来的库里有（K007 的凭据提供实验）。origin 必须是系统认过的网页来源。 */
    external fun passkeys(handle: Long, origin: String, request: String): String
    external fun assertPasskey(handle: Long, entry: String, origin: String, request: String, clientDataHash: ByteArray, verified: Boolean): String
    external fun createPasskey(handle: Long, origin: String, request: String, clientDataHash: ByteArray, verified: Boolean): String
    external fun setUsername(handle: Long, entry: String, username: String)
    external fun setKdf(handle: Long, name: String, memoryMib: Int, iterations: Int, parallelism: Int)
    external fun save(handle: Long, password: String): ByteArray
    external fun testPanic()
    external fun close(handle: Long)
}
