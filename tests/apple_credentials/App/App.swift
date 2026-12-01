// K008：最小主程序。把合成库放进 App Group 容器，登记最小身份，锁库。只处理合成库，不是产品界面。
import AuthenticationServices
import UIKit

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    var window: UIWindow?

    func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        window = UIWindow(frame: UIScreen.main.bounds)
        window?.rootViewController = MainController()
        window?.makeKeyAndVisible()
        return true
    }
}

final class MainController: UIViewController {
    private let status = UILabel()
    private let master = UITextField()
    private let identityStore = ASCredentialIdentityStore.shared

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        let title = UILabel()
        title.text = "keex K008 合成实验"
        title.font = .preferredFont(forTextStyle: .title2)
        master.placeholder = "合成主密码"
        master.isSecureTextEntry = true
        master.borderStyle = .roundedRect
        master.accessibilityIdentifier = "k008-app-master"
        status.numberOfLines = 0
        status.font = .preferredFont(forTextStyle: .footnote)
        status.accessibilityIdentifier = "k008-app-status"
        let actions: [(String, Selector)] = [
            ("解锁并登记身份", #selector(tapRegister)), ("锁库", #selector(tapLock)), ("清除身份", #selector(tapClear)),
            ("请求启用自动填充", #selector(tapEnable)), ("重置合成库", #selector(tapReset)),
        ]
        let buttons = actions.map { name, action -> UIButton in
            let button = UIButton(type: .system)
            button.setTitle(name, for: .normal)
            button.addTarget(self, action: action, for: .touchUpInside)
            return button
        }
        let stack = UIStackView(arrangedSubviews: [title, master] + buttons + [status])
        stack.axis = .vertical
        stack.spacing = 10
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 16),
            stack.leadingAnchor.constraint(equalTo: view.layoutMarginsGuide.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: view.layoutMarginsGuide.trailingAnchor),
        ])
        if Store.vault.map({ !FileManager.default.fileExists(atPath: $0.path) }) ?? false { reset() }
        // 探针用启动参数驱动：-k008 <动作> [-k008pw <合成主密码>]。只有这个实验壳有，产品里没有。
        let defaults = UserDefaults.standard
        if let action = defaults.string(forKey: "k008") { run(action, password: defaults.string(forKey: "k008pw") ?? "") }
    }

    private func report(_ event: String) {
        Store.log("app", event)
        DispatchQueue.main.async { self.status.text = event }
    }

    @objc private func tapRegister() { run("register", password: master.text ?? "") }
    @objc private func tapLock() { run("lock", password: "") }
    @objc private func tapClear() { run("clear", password: "") }
    @objc private func tapEnable() { run("enable", password: "") }
    @objc private func tapReset() { run("reset", password: "") }

    private func run(_ action: String, password: String) {
        do {
            switch action {
            case "reset": reset()
            case "register": try register(password: password, stale: false)
            case "stale": try register(password: password, stale: true)
            case "lock":
                try Store.bumpEpoch()
                report("lock epoch=\(Store.epoch())")
            case "clear": identityStore.removeAllCredentialIdentities { done, error in self.report("clear done=\(done) error=\(error.map { "\($0)" } ?? "nil")") }
            case "state": identityStore.getState { self.report("state enabled=\($0.isEnabled) incremental=\($0.supportsIncrementalUpdates)") }
            case "enable":
                if #available(iOS 18.0, *) {
                    ASSettingsHelper.requestToTurnOnCredentialProviderExtension { self.report("enable accepted=\($0)") }
                } else {
                    ASSettingsHelper.openCredentialProviderAppSettings { self.report("enable settings error=\($0.map { "\($0)" } ?? "nil")") }
                }
            case "keychain": report("keychain write status=\(KeychainProbe.write(group: Store.keychainGroup, marker: "k008-shared-marker")) other=\(KeychainProbe.write(group: "dev.keex.k008.unlisted", marker: "k008-unlisted-marker"))")
            case "one":
                // 反例：系统索引里只留一个身份，好让系统面板只提示它（-k008host / -k008user / -k008record）。
                let defaults = UserDefaults.standard
                let identity = ASPasswordCredentialIdentity(
                    serviceIdentifier: ASCredentialServiceIdentifier(identifier: defaults.string(forKey: "k008host") ?? "", type: .domain),
                    user: defaults.string(forKey: "k008user") ?? "", recordIdentifier: defaults.string(forKey: "k008record"))
                identityStore.replaceCredentialIdentities([identity]) { done, error in
                    self.report("one host=\(identity.serviceIdentifier.identifier) user=\(identity.user) done=\(done) error=\(error.map { "\($0)" } ?? "nil")")
                }
            case "bigkdf": try bigKdf(password: password, memoryMiB: UInt32(UserDefaults.standard.integer(forKey: "k008kdf")))
            case "probe": report("probe container=\(Store.container != nil) keychain=\(KeychainProbe.read(group: Store.keychainGroup))")
            default: report("unknown action \(action)")
            }
        } catch {
            report("\(action) failed: \(error)")
        }
    }

    /// 把随包的合成库拷进 App Group 容器。之后扩展新建通行密钥只写这份私有副本。
    private func reset() {
        guard let container = Store.container, let target = Store.vault, let source = Bundle.main.url(forResource: "k008", withExtension: "kdbx") else {
            return report("reset failed: container=\(Store.container != nil)")
        }
        do {
            try Store.bumpEpoch()
            for name in ["k008.kdbx", "events.log", "extension-images.txt"] { try? FileManager.default.removeItem(at: container.appendingPathComponent(name)) }
            try FileManager.default.copyItem(at: source, to: target)
            report("reset ok bytes=\((try? Data(contentsOf: target))?.count ?? -1)")
        } catch {
            report("reset failed: \(error)")
        }
    }

    private func open(password: String) throws -> Vault {
        guard let url = Store.vault else { throw CoreError(description: "NO_CONTAINER") }
        return try Vault(data: try Data(contentsOf: url), password: password, budget: 0)
    }

    /// 登记给系统的只有：网站主机名或 rpId、用户名、条目 ID，通行密钥另有凭据 ID 和用户句柄。没有密码。
    private func register(password: String, stale: Bool) throws {
        let found = try open(password: password).identities()
        var identities: [ASCredentialIdentity] = found.passwords.map {
            ASPasswordCredentialIdentity(serviceIdentifier: ASCredentialServiceIdentifier(identifier: $0.host, type: .domain), user: $0.username, recordIdentifier: $0.id)
        }
        for passkey in found.passkeys {
            guard let credential = base64urlDecode(passkey.credentialId), let handle = base64urlDecode(passkey.userHandle) else { continue }
            identities.append(ASPasskeyCredentialIdentity(relyingPartyIdentifier: passkey.rpId, userName: passkey.username, credentialID: credential, userHandle: handle, recordIdentifier: passkey.id))
        }
        if stale {
            // 反例：系统索引里留着库里已经给不出的身份。扩展不能信索引，要自己重新查。
            for (host, user, record) in StaleIdentities.all {
                identities.append(ASPasswordCredentialIdentity(serviceIdentifier: ASCredentialServiceIdentifier(identifier: host, type: .domain), user: user, recordIdentifier: record))
            }
        }
        identityStore.replaceCredentialIdentities(identities) { done, error in
            self.report("register passwords=\(found.passwords.count) passkeys=\(found.passkeys.count) stale=\(stale) done=\(done) error=\(error.map { "\($0)" } ?? "nil")")
        }
    }

    /// 把合成库副本的 KDF 换成 Argon2id 并指定内存（-k008kdf <MiB>），用来看扩展的预算检查和实际内存。
    private func bigKdf(password: String, memoryMiB: UInt32) throws {
        guard let url = Store.vault else { throw CoreError(description: "NO_CONTAINER") }
        let vault = try open(password: password)
        try vault.setKdf(name: "argon2id", memoryMiB: memoryMiB, iterations: 2, parallelism: 2)
        let saved = try vault.save(password: password)
        try saved.write(to: url, options: .atomic)
        report("bigkdf ok kdf=\(Vault.kdfMemory(saved))")
    }
}
