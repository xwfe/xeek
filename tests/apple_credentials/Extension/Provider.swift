// K008：凭据扩展。原生界面，Swift 经 C ABI 直调 Rust 核心，不加载 NSH、QuickJS、Flutter。只处理合成库。
import AuthenticationServices
import MachO
import UIKit

/// 扩展进程里的会话。系统可能留着这个进程接下一次请求，所以每次用之前都比对主程序的锁库代数。
enum Session {
    private static var vault: Vault?
    private static var epoch = -1

    /// 每个进程记一次：加载了哪些镜像、App Group 容器和共享 Keychain 是否可用。
    static let startup: Void = {
        let images = (0..<_dyld_image_count()).compactMap { _dyld_get_image_name($0).map { String(cString: $0) } }
        if let url = Store.container?.appendingPathComponent("extension-images.txt") {
            try? images.joined(separator: "\n").write(to: url, atomically: true, encoding: .utf8)
        }
        let flagged = images.filter { path in ["nsh", "quickjs", "flutter", "javascriptcore"].contains { path.lowercased().contains($0) } }
        let shared = KeychainProbe.read(group: Store.keychainGroup)
        let unlisted = KeychainProbe.read(group: "dev.keex.k008.unlisted")
        Store.log("ext", "process start pid=\(getpid()) images=\(images.count) flagged=\(flagged) container=\(Store.container != nil) keychain shared=\(shared.status)/\(shared.marker ?? "nil") unlisted=\(unlisted.status)/\(unlisted.marker ?? "nil")")
    }()

    static func current() -> Vault? {
        if vault != nil, epoch != Store.epoch() {
            vault = nil
            Store.log("ext", "session dropped: epoch changed")
        }
        return vault
    }

    static func lock() { vault = nil }

    /// 用主密码打开容器里的合成库。KDF 内存超过预算时核心在分配之前就拒绝。
    static func unlock(password: String) throws -> Vault {
        guard let url = Store.vault else { throw CoreError(description: "NO_CONTAINER") }
        let started = Store.epoch()
        let data = try Data(contentsOf: url)
        let needed = Vault.kdfMemory(data)
        let before = memoryFootprint()
        do {
            let opened = try Vault(data: data, password: password, budget: Store.extensionBudget)
            let after = memoryFootprint()
            Store.log("ext", "unlock ok kdf=\(needed) budget=\(Store.extensionBudget) footprint before=\(before.now) after=\(after.now) peak=\(after.peak)")
            (vault, epoch) = (opened, started)
            return opened
        } catch {
            let after = memoryFootprint()
            Store.log("ext", "unlock failed: \(error) kdf=\(needed) budget=\(Store.extensionBudget) footprint before=\(before.now) after=\(after.now) peak=\(after.peak)")
            throw error
        }
    }
}

struct Refusal: Error {
    let code: ASExtensionError.Code
    let reason: String
}

/// domain 类型只补 https scheme；URL 类型走页面 URL 接口。
func webOrigin(_ service: ASCredentialServiceIdentifier) -> String? {
    switch service.type {
    case .domain:
        return service.identifier.isEmpty || service.identifier.contains(where: { "/:@".contains($0) }) ? nil : "https://\(service.identifier)"
    case .URL:
        return nil
    default:
        return nil
    }
}

private struct PasskeyResponse: Decodable {
    struct Body: Decodable { let authenticatorData, signature, userHandle, attestationObject: String? }
    let id: String
    let response: Body
}

final class ProviderController: ASCredentialProviderViewController {
    private enum Request {
        case list(services: [ASCredentialServiceIdentifier], passkey: ASPasskeyCredentialRequestParameters?)
        case password(ASPasswordCredentialIdentity)
        case assertion(ASPasskeyCredentialRequest)
        case registration(ASPasskeyCredentialRequest)
        case configuration
    }

    private var request = Request.configuration
    /// 只有这次请求里用户在这个界面输对了主密码才为真。通行密钥的“用户已验证”只看它。
    private var verified = false
    private let message = UILabel()
    private let master = UITextField()
    private let unlockButton = UIButton(type: .system)
    private let candidates = UIStackView()
    private var choices: [() -> Void] = []

    // MARK: 系统入口

    override func prepareCredentialList(for serviceIdentifiers: [ASCredentialServiceIdentifier]) {
        begin(.list(services: serviceIdentifiers, passkey: nil), "list services=\(describe(serviceIdentifiers))")
    }

    override func prepareCredentialList(for serviceIdentifiers: [ASCredentialServiceIdentifier], requestParameters: ASPasskeyCredentialRequestParameters) {
        begin(.list(services: serviceIdentifiers, passkey: requestParameters), "list services=\(describe(serviceIdentifiers)) passkey rp=\(requestParameters.relyingPartyIdentifier) uv=\(requestParameters.userVerificationPreference.rawValue) allowed=\(requestParameters.allowedCredentials.count)")
    }

    /// 不出界面的路径：只有这个进程里库还开着、锁库代数没变才答复，否则让系统改走带界面的路径。
    override func provideCredentialWithoutUserInteraction(for credentialRequest: ASCredentialRequest) {
        _ = Session.startup
        guard let vault = Session.current() else { return refuse(Refusal(code: .userInteractionRequired, reason: "no-ui type=\(credentialRequest.type.rawValue): locked")) }
        do {
            switch credentialRequest {
            case let passkey as ASPasskeyCredentialRequest:
                // 没有在这次请求里验证过用户，就只接明说不要验证的请求。
                guard passkey.userVerificationPreference == .discouraged else { throw Refusal(code: .userInteractionRequired, reason: "no-ui passkey: verification wanted") }
                complete(try assertion(passkey, vault: vault))
            default:
                guard let identity = credentialRequest.credentialIdentity as? ASPasswordCredentialIdentity else { throw Refusal(code: .failed, reason: "no-ui: unsupported request") }
                complete(try password(identity.serviceIdentifier, record: identity.recordIdentifier, vault: vault), "no-ui")
            }
        } catch {
            refuse(error)
        }
    }

    override func prepareInterfaceToProvideCredential(for credentialRequest: ASCredentialRequest) {
        if let passkey = credentialRequest as? ASPasskeyCredentialRequest {
            begin(.assertion(passkey), "ui passkey assertion rp=\((passkey.credentialIdentity as? ASPasskeyCredentialIdentity)?.relyingPartyIdentifier ?? "?") uv=\(passkey.userVerificationPreference.rawValue)")
        } else if let identity = credentialRequest.credentialIdentity as? ASPasswordCredentialIdentity {
            begin(.password(identity), "ui password service=\(describe([identity.serviceIdentifier])) record=\(identity.recordIdentifier ?? "nil")")
        } else {
            _ = Session.startup
            refuse(Refusal(code: .failed, reason: "ui: unsupported request"))
        }
    }

    override func prepareInterface(forPasskeyRegistration registrationRequest: ASCredentialRequest) {
        guard let passkey = registrationRequest as? ASPasskeyCredentialRequest else {
            _ = Session.startup
            return refuse(Refusal(code: .failed, reason: "registration: unsupported request"))
        }
        begin(.registration(passkey), "ui passkey registration rp=\((passkey.credentialIdentity as? ASPasskeyCredentialIdentity)?.relyingPartyIdentifier ?? "?") uv=\(passkey.userVerificationPreference.rawValue) algorithms=\(passkey.supportedAlgorithms.map(\.rawValue))")
    }

    override func prepareInterfaceForExtensionConfiguration() {
        begin(.configuration, "configuration")
    }

    // MARK: 界面

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        let title = UILabel()
        title.text = "keex 合成实验"
        title.font = .preferredFont(forTextStyle: .title2)
        message.numberOfLines = 0
        message.accessibilityIdentifier = "k008-ext-message"
        master.placeholder = "主密码"
        master.isSecureTextEntry = true
        master.borderStyle = .roundedRect
        master.accessibilityIdentifier = "k008-ext-master"
        master.addTarget(self, action: #selector(unlock), for: .editingDidEndOnExit)
        unlockButton.setTitle("解锁", for: .normal)
        unlockButton.addTarget(self, action: #selector(unlock), for: .touchUpInside)
        candidates.axis = .vertical
        candidates.spacing = 8
        let cancel = UIButton(type: .system)
        cancel.setTitle("取消", for: .normal)
        cancel.addTarget(self, action: #selector(cancelRequest), for: .touchUpInside)
        let stack = UIStackView(arrangedSubviews: [title, message, master, unlockButton, candidates, cancel])
        stack.axis = .vertical
        stack.spacing = 12
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 24),
            stack.leadingAnchor.constraint(equalTo: view.layoutMarginsGuide.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: view.layoutMarginsGuide.trailingAnchor),
        ])
    }

    private func begin(_ request: Request, _ event: String) {
        _ = Session.startup
        Store.log("ext", event)
        self.request = request
        verified = false
        loadViewIfNeeded()
        render()
    }

    /// 要不要先输主密码：库锁着，或者这次请求需要“用户已验证”而这次还没验证过。
    private var needsUnlock: Bool {
        if Session.current() == nil { return true }
        if verified { return false }
        switch request {
        case .registration: return true
        case let .assertion(passkey): return passkey.userVerificationPreference != .discouraged
        case let .list(_, passkey): return passkey.map { $0.userVerificationPreference != .discouraged } ?? false
        case .password, .configuration: return false
        }
    }

    private func render() {
        candidates.arrangedSubviews.forEach { $0.removeFromSuperview() }
        choices = []
        if case .configuration = request {
            (master.isHidden, unlockButton.isHidden) = (true, true)
            message.text = "已启用。这里只处理合成库。"
            return
        }
        let locked = needsUnlock
        (master.isHidden, unlockButton.isHidden) = (!locked, !locked)
        guard !locked, let vault = Session.current() else {
            message.text = "已锁库，输入主密码"
            return
        }
        do {
            switch request {
            case let .password(identity): complete(try password(identity.serviceIdentifier, record: identity.recordIdentifier, vault: vault), "ui")
            case let .assertion(passkey): complete(try assertion(passkey, vault: vault))
            case let .list(services, passkey): try list(services, passkey: passkey, vault: vault)
            case .registration, .configuration: break  // 注册在 unlock 里直接做：保存要用刚输入的主密码，不留着它。
            }
        } catch {
            refuse(error)
        }
    }

    private static func serviceHost(_ identifier: String) -> String {
        guard let url = URL(string: identifier), let host = url.host, !host.isEmpty else { return identifier }
        return host
    }

    /// 候选只有标题和用户名。密码和签名要等用户点了某一条，再按这次请求重新查库。
    private func list(_ services: [ASCredentialServiceIdentifier], passkey: ASPasskeyCredentialRequestParameters?, vault: Vault) throws {
        for service in services {
            for login in try candidates(service, vault: vault) {
                choose("密码：\(login.title)（\(login.username)）") { [weak self] in
                    guard let self, let vault = Session.current() else { return }
                    do {
                        self.complete(try self.password(service, record: login.id, vault: vault), "list")
                    } catch {
                        self.refuse(error)
                    }
                }
            }
        }
        var passkeys = 0
        if let passkey {
            let query = Self.requestJSON(rp: passkey.relyingPartyIdentifier, uv: passkey.userVerificationPreference.rawValue, verified: verified, allowed: passkey.allowedCredentials)
            for login in try vault.passkeys(origin: "https://\(passkey.relyingPartyIdentifier)", request: query) {
                passkeys += 1
                choose("通行密钥：\(login.title)（\(login.username)）") { [weak self] in
                    guard let self, let vault = Session.current() else { return }
                    do {
                        self.complete(try self.sign(rp: passkey.relyingPartyIdentifier, record: login.id, hash: passkey.clientDataHash, query: query, vault: vault))
                    } catch {
                        self.refuse(error)
                    }
                }
            }
        }
        Store.log("ext", "list shown hosts=\(services.map { Self.serviceHost($0.identifier) }.joined(separator: ",")) passwords=\(choices.count - passkeys) passkeys=\(passkeys)")
        message.text = choices.isEmpty ? "没有可用的条目" : "选择要填的条目"
    }

    private func choose(_ title: String, _ action: @escaping () -> Void) {
        let button = UIButton(type: .system)
        button.setTitle(title, for: .normal)
        button.tag = choices.count
        button.addTarget(self, action: #selector(pick(_:)), for: .touchUpInside)
        choices.append(action)
        candidates.addArrangedSubview(button)
    }

    @objc private func pick(_ sender: UIButton) { choices[sender.tag]() }

    @objc private func unlock() {
        let typed = master.text ?? ""
        master.text = ""
        do {
            let vault = try Session.unlock(password: typed)
            verified = true
            if case let .registration(passkey) = request {
                complete(try register(passkey, vault: vault, password: typed))
            } else {
                render()
            }
        } catch let error as CoreError {
            if case .registration = request { Session.lock() }
            message.text = error.description.hasPrefix("KDF_BUDGET") ? "这个库解锁要用的内存超过扩展上限" : "解锁失败"
        } catch {
            refuse(error)
        }
    }

    @objc private func cancelRequest() {
        refuse(Refusal(code: .userCanceled, reason: "user canceled"))
    }

    // MARK: 取凭据

    private func candidates(_ service: ASCredentialServiceIdentifier, vault: Vault) throws -> [Candidate] {
        if service.type == .URL { return try vault.logins(pageURL: service.identifier) }
        guard let origin = webOrigin(service) else { return [] }
        return try vault.logins(origin: origin)
    }

    /// 不信系统索引和界面上的旧列表：按这次的来源重新查候选，条目还在才取密码。
    private func password(_ service: ASCredentialServiceIdentifier, record: String?, vault: Vault) throws -> ASPasswordCredential {
        guard let record, let login = try candidates(service, vault: vault).first(where: { $0.id == record }) else {
            throw Refusal(code: .credentialIdentityNotFound, reason: "record is not a candidate for \(describe([service]))")
        }
        return ASPasswordCredential(user: login.username, password: try vault.field(entry: record, name: "Password"))
    }

    private static func requestJSON(rp: String, uv: String, verified: Bool, allowed: [Data]) -> String {
        // passkey-rs 0.5.0 把缺省的 preferred 当成必须验证，所以没验证过时只能按 discouraged 提交。
        let request: [String: Any] = [
            "challenge": "AA", "rpId": rp, "userVerification": verified ? uv : "discouraged",
            "allowCredentials": allowed.map { ["type": "public-key", "id": base64url($0)] },
        ]
        return String(decoding: try! JSONSerialization.data(withJSONObject: request), as: UTF8.self)
    }

    private func assertion(_ passkey: ASPasskeyCredentialRequest, vault: Vault) throws -> ASPasskeyAssertionCredential {
        guard let identity = passkey.credentialIdentity as? ASPasskeyCredentialIdentity else { throw Refusal(code: .failed, reason: "assertion: no passkey identity") }
        let query = Self.requestJSON(rp: identity.relyingPartyIdentifier, uv: passkey.userVerificationPreference.rawValue, verified: verified, allowed: [identity.credentialID])
        return try sign(rp: identity.relyingPartyIdentifier, record: identity.recordIdentifier, hash: passkey.clientDataHash, query: query, vault: vault)
    }

    /// 系统不把网页来源交给扩展，只给 rpId；这里用 https://rpId 当来源去查库和签名。
    private func sign(rp: String, record: String?, hash: Data, query: String, vault: Vault) throws -> ASPasskeyAssertionCredential {
        let origin = "https://\(rp)"
        guard let login = try vault.passkeys(origin: origin, request: query).first(where: { record == nil || $0.id == record }) else {
            throw Refusal(code: .credentialIdentityNotFound, reason: "passkey record \(record ?? "nil") is not a candidate for \(rp)")
        }
        let signed = try JSONDecoder().decode(PasskeyResponse.self, from: Data(try vault.assertPasskey(entry: login.id, origin: origin, request: query, hash: hash, verified: verified).utf8))
        guard let credential = base64urlDecode(signed.id), let data = signed.response.authenticatorData.flatMap(base64urlDecode), let signature = signed.response.signature.flatMap(base64urlDecode) else {
            throw Refusal(code: .failed, reason: "assertion: malformed core response")
        }
        Store.log("ext", "passkey signed rp=\(rp) verified=\(verified) flags=0x\(String(data.count > 32 ? data[data.startIndex + 32] : 0, radix: 16))")
        return ASPasskeyAssertionCredential(userHandle: signed.response.userHandle.flatMap(base64urlDecode) ?? Data(), relyingParty: rp, signature: signature, clientDataHash: hash, authenticatorData: data, credentialID: credential)
    }

    /// 新建通行密钥：先写进合成库的私有副本并回读核对，都成功了才把结果交给系统。
    private func register(_ passkey: ASPasskeyCredentialRequest, vault: Vault, password: String) throws -> ASPasskeyRegistrationCredential {
        guard let identity = passkey.credentialIdentity as? ASPasskeyCredentialIdentity, let url = Store.vault else { throw Refusal(code: .failed, reason: "registration: no passkey identity") }
        guard passkey.supportedAlgorithms.isEmpty || passkey.supportedAlgorithms.contains(.ES256) else { throw Refusal(code: .failed, reason: "registration: ES256 not accepted") }
        let rp = identity.relyingPartyIdentifier
        let creation: [String: Any] = [
            "rp": ["id": rp, "name": rp],
            "user": ["id": base64url(identity.userHandle), "name": identity.userName, "displayName": identity.userName],
            "challenge": "AA",
            "pubKeyCredParams": [["type": "public-key", "alg": -7]],
            "authenticatorSelection": ["residentKey": "required", "userVerification": passkey.userVerificationPreference.rawValue],
        ]
        do {
            let created = try JSONDecoder().decode(PasskeyResponse.self, from: Data(try vault.createPasskey(origin: "https://\(rp)", request: String(decoding: try JSONSerialization.data(withJSONObject: creation), as: UTF8.self), hash: passkey.clientDataHash, verified: verified).utf8))
            guard let credential = base64urlDecode(created.id), let attestation = created.response.attestationObject.flatMap(base64urlDecode) else {
                throw Refusal(code: .failed, reason: "registration: malformed core response")
            }
            let saved = try vault.save(password: password)
            try saved.write(to: url, options: .atomic)
            let reread = try Vault(data: try Data(contentsOf: url), password: password, budget: Store.extensionBudget)
            guard let stored = try reread.identities().passkeys.first(where: { $0.credentialId == created.id }) else { throw Refusal(code: .failed, reason: "registration: saved vault has no such credential") }
            Store.log("ext", "passkey saved rp=\(rp) bytes=\(saved.count) record=\(stored.id) verified=\(verified); replying to system")
            ASCredentialIdentityStore.shared.saveCredentialIdentities([ASPasskeyCredentialIdentity(relyingPartyIdentifier: rp, userName: identity.userName, credentialID: credential, userHandle: identity.userHandle, recordIdentifier: stored.id)]) { done, error in
                Store.log("ext", "passkey identity saved done=\(done) error=\(error.map { "\($0)" } ?? "nil")")
            }
            return ASPasskeyRegistrationCredential(relyingParty: rp, clientDataHash: passkey.clientDataHash, credentialID: credential, attestationObject: attestation)
        } catch {
            // 内存里的库可能已经多了一条没存下来的凭据，整个丢掉，不让它被后面的请求用到。
            Session.lock()
            throw (error as? Refusal) ?? Refusal(code: .failed, reason: "registration not saved, nothing returned: \(error)")
        }
    }

    // MARK: 答复系统

    private func complete(_ credential: ASPasswordCredential, _ path: String) {
        Store.log("ext", "password provided path=\(path) user=\(credential.user)")
        extensionContext.completeRequest(withSelectedCredential: credential)
    }

    private func complete(_ credential: ASPasskeyAssertionCredential) {
        extensionContext.completeAssertionRequest(using: credential)
    }

    private func complete(_ credential: ASPasskeyRegistrationCredential) {
        extensionContext.completeRegistrationRequest(using: credential)
    }

    private func refuse(_ error: Error) {
        let refusal = (error as? Refusal) ?? Refusal(code: .failed, reason: "\(error)")
        Store.log("ext", "refused code=\(refusal.code.rawValue) \(refusal.reason)")
        extensionContext.cancelRequest(withError: NSError(domain: ASExtensionErrorDomain, code: refusal.code.rawValue))
    }

    private func describe(_ services: [ASCredentialServiceIdentifier]) -> String {
        "[" + services.map { "\($0.type == .URL ? "url" : "domain"):\($0.identifier)" }.joined(separator: ", ") + "]"
    }
}
