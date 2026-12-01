// K008：主程序和凭据扩展共用的一层。Swift 经 C ABI 直调 Rust 核心，只处理合成库。
import Foundation
import KeexCoreC

struct CoreError: Error, CustomStringConvertible {
    let description: String
    static func last() -> CoreError { CoreError(description: keex_last_error().map { String(cString: $0) } ?? "unknown") }
}

struct Candidate: Decodable {
    let id: String
    let title: String
    let username: String
}

struct Identities: Decodable {
    struct Password: Decodable { let id, host, username: String }
    struct Passkey: Decodable { let id, rpId, username, credentialId, userHandle: String }
    let passwords: [Password]
    let passkeys: [Passkey]
}

func base64url(_ data: Data) -> String {
    data.base64EncodedString().replacingOccurrences(of: "+", with: "-").replacingOccurrences(of: "/", with: "_").replacingOccurrences(of: "=", with: "")
}

func base64urlDecode(_ text: String) -> Data? {
    var padded = text.replacingOccurrences(of: "-", with: "+").replacingOccurrences(of: "_", with: "/")
    padded += String(repeating: "=", count: (4 - padded.count % 4) % 4)
    return Data(base64Encoded: padded)
}

/// 已解锁的库。释放这个对象就是锁库：核心里的解密内容一起释放。
final class Vault {
    private let handle: OpaquePointer

    static func kdfMemory(_ data: Data) -> UInt64 {
        data.withUnsafeBytes { keex_kdf_memory_bytes($0.bindMemory(to: UInt8.self).baseAddress, data.count) }
    }

    /// `budget` 是 KDF 最多能用的字节数，超了在分配之前就拒绝（错误以 KDF_BUDGET 开头）。
    init(data: Data, password: String, budget: UInt64) throws {
        var out: OpaquePointer?
        let status = data.withUnsafeBytes { keex_vault_open($0.bindMemory(to: UInt8.self).baseAddress, data.count, password, budget, &out) }
        guard status == 0, let out else { throw CoreError.last() }
        handle = out
    }

    deinit { keex_vault_free(handle) }

    private func text(_ value: UnsafeMutablePointer<CChar>?) throws -> String {
        guard let value else { throw CoreError.last() }
        defer { keex_string_free(value) }
        return String(cString: value)
    }

    private func decode<T: Decodable>(_ value: UnsafeMutablePointer<CChar>?) throws -> T {
        try JSONDecoder().decode(T.self, from: Data(try text(value).utf8))
    }

    func identities() throws -> Identities { try decode(keex_vault_identities(handle)) }
    func logins(origin: String) throws -> [Candidate] { try decode(keex_vault_web_logins(handle, origin)) }
    func logins(pageURL: String) throws -> [Candidate] {
        try Array(pageURL.utf8).withUnsafeBufferPointer { bytes in
            try decode(keex_vault_page_logins(handle, bytes.baseAddress, bytes.count))
        }
    }
    func field(entry: String, name: String) throws -> String { try text(keex_vault_field(handle, entry, name)) }

    func passkeys(origin: String, request: String) throws -> [Candidate] { try decode(keex_vault_passkeys(handle, origin, request)) }

    func assertPasskey(entry: String, origin: String, request: String, hash: Data, verified: Bool) throws -> String {
        try text(hash.withUnsafeBytes { keex_vault_assert_passkey(handle, entry, origin, request, $0.bindMemory(to: UInt8.self).baseAddress, hash.count, verified ? 1 : 0) })
    }

    /// 只改内存。调用方要先 save 并写盘成功，再把结果交给系统。
    func createPasskey(origin: String, request: String, hash: Data, verified: Bool) throws -> String {
        try text(hash.withUnsafeBytes { keex_vault_create_passkey(handle, origin, request, $0.bindMemory(to: UInt8.self).baseAddress, hash.count, verified ? 1 : 0) })
    }

    func setKdf(name: String, memoryMiB: UInt32, iterations: UInt32, parallelism: UInt32) throws {
        guard keex_vault_set_kdf(handle, name, memoryMiB, iterations, parallelism) == 0 else { throw CoreError.last() }
    }

    func save(password: String) throws -> Data {
        var bytes: UnsafeMutablePointer<UInt8>?
        var length = 0
        guard keex_vault_save(handle, password, &bytes, &length) == 0, let bytes else { throw CoreError.last() }
        defer { keex_bytes_free(bytes, length) }
        return Data(bytes: bytes, count: length)
    }
}

/// App Group 容器里的共享状态：合成库的私有副本、锁库代数和实验日志。这里不放任何秘密。
enum Store {
    static let group = "group.dev.keex.k008"
    static let keychainGroup = "dev.keex.k008.shared"
    /// 扩展里 KDF 最多能用的内存。实验取值，真机上限要在 K049 用真机重测。
    static let extensionBudget: UInt64 = 80 << 20

    static var container: URL? { FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: group) }
    static var vault: URL? { container?.appendingPathComponent("k008.kdbx") }

    /// 主程序每锁一次库加一。扩展解锁时记下当时的值，之后每次请求都比对。
    static func epoch() -> Int {
        guard let url = container?.appendingPathComponent("epoch"), let text = try? String(contentsOf: url, encoding: .utf8) else { return 0 }
        return Int(text) ?? 0
    }

    static func bumpEpoch() throws {
        guard let url = container?.appendingPathComponent("epoch") else { throw CoreError(description: "NO_CONTAINER") }
        try String(epoch() + 1).write(to: url, atomically: true, encoding: .utf8)
    }

    /// 实验日志，探针靠它核对结果。调用方不得把密码、私钥或主密码写进来。
    static func log(_ who: String, _ event: String) {
        NSLog("K008 %@ %@", who, event)
        guard let url = container?.appendingPathComponent("events.log") else { return }
        let line = Data("\(who) \(event)\n".utf8)
        if let file = try? FileHandle(forWritingTo: url) {
            defer { try? file.close() }
            _ = try? file.seekToEnd()
            try? file.write(contentsOf: line)
        } else {
            try? line.write(to: url)
        }
    }
}

/// 进程当前和峰值的物理内存占用（字节）。
func memoryFootprint() -> (now: UInt64, peak: UInt64) {
    var info = task_vm_info_data_t()
    var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
    let status = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) { task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count) }
    }
    return status == KERN_SUCCESS ? (info.phys_footprint, UInt64(info.ledger_phys_footprint_peak)) : (0, 0)
}

/// 读写一条共享 Keychain 记录，只用来实测访问组；内容是公开标记，不是秘密。
enum KeychainProbe {
    private static func query(_ group: String) -> [String: Any] {
        [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: "dev.keex.k008.probe", kSecAttrAccount as String: "marker", kSecAttrAccessGroup as String: group]
    }

    static func write(group: String, marker: String) -> OSStatus {
        SecItemDelete(query(group) as CFDictionary)
        var item = query(group)
        item[kSecValueData as String] = Data(marker.utf8)
        item[kSecAttrAccessible as String] = kSecAttrAccessibleWhenUnlockedThisDeviceOnly
        return SecItemAdd(item as CFDictionary, nil)
    }

    static func read(group: String) -> (status: OSStatus, marker: String?) {
        var item = query(group)
        item[kSecReturnData as String] = true
        var result: CFTypeRef?
        let status = SecItemCopyMatching(item as CFDictionary, &result)
        return (status, (result as? Data).flatMap { String(data: $0, encoding: .utf8) })
    }
}
