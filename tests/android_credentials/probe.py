#!/usr/bin/env python3
"""K007 模拟器实测：把 build.py 的四个 debug 包装进模拟器，经系统自动填充界面和系统凭据管理器界面各走一遍并核对结果。

只对 adb 里唯一的模拟器运行；会把系统的自动填充服务和凭据提供服务改成本实验，结束时改回去。
需要 PATH 里有 adb、apksigner、keytool。结果只代表这台模拟器和 debug 包。
"""
import hashlib, pathlib, re, subprocess, sys, tempfile, time, zipfile
import xml.etree.ElementTree as ET

from build import ENTRIES, PASSWORD

HERE = pathlib.Path(__file__).resolve().parent
PROVIDER = "dev.keex.k007"
SERVICE = f"{PROVIDER}/.KeexAutofillService"
CREDENTIAL_SERVICE = f"{PROVIDER}/{PROVIDER}.KeexCredentialService"
# 临时改掉、结束时改回的系统设置
SETTINGS = {"autofill_service": SERVICE, "credential_service": CREDENTIAL_SERVICE, "credential_service_primary": CREDENTIAL_SERVICE}
APP, BROWSER, EVIL = (f"{PROVIDER}.{name}" for name in ("client", "browser", "evil"))
SECRETS = ["app-synthetic-pw", "web-synthetic-pw", "web-synthetic-pw-2", "deleted-pw"]
UNLOCK = "解锁 keex"
APP_LOGIN = "合成 App 登录\napp-user"
WEB_LOGINS = {"合成网站登录\nweb-user", "第二个网站账号\nweb-user-2"}
SIGN_IN, CREATE, PASSKEY = "凭据登录", "创建通行密钥", "通行密钥登录"
SITE = "https://login.example.com"
NO_CREDENTIAL = "失败：TYPE_NO_CREDENTIAL"
CANCELED = "失败：TYPE_USER_CANCELED"
NO_CREATE = "失败：TYPE_NO_CREATE_OPTIONS"
# 系统自带的“用其他设备”入口，不经过 keex：登录时和新建时各一种说法。
OTHER_DEVICE = {"Sign in another way", "Create passkey on another device?"}
NODE = re.compile(r'text="([^"]*)"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"')


def adb(*command, **options):
    return subprocess.run(["adb", *command], check=True, capture_output=True, text=True, **options).stdout


def apk(module, flavor=""):
    return next((HERE / module / "build/outputs/apk" / flavor).glob("**/*.apk"))


def screen():
    """当前所有窗口里有文字的节点：文字 -> 中心坐标。"""
    adb("shell", "uiautomator", "dump", "--windows", "/sdcard/k007.xml")
    nodes = {}
    for text, left, top, right, bottom in NODE.findall(adb("shell", "cat", "/sdcard/k007.xml")):
        if text:
            nodes[text.replace("&#10;", "\n")] = ((int(left) + int(right)) // 2, (int(top) + int(bottom)) // 2)
    return nodes


def tap(text):
    adb("shell", "input", "tap", *map(str, screen()[text]))


def wait(present, seconds=30):
    deadline = time.time() + seconds
    while time.time() < deadline:
        nodes = screen()
        if present(nodes):
            return nodes
        time.sleep(0.5)
    raise AssertionError(f"等不到预期界面，当前：{sorted(nodes)}")


def login_page(package, domain=None):
    """重开登录页并点用户名框，返回 5 秒内系统弹出的填充选项（没有就是空集）。"""
    adb("shell", "am", "force-stop", package)
    extra = ["--es", "domain", domain] if domain else []
    adb("shell", "am", "start", "-W", "-n", f"{package}/dev.keex.k007.client.LoginActivity", *extra)
    wait(lambda nodes: "用户名" in nodes)
    tap("用户名")
    offered = set()
    deadline = time.time() + 5
    while not offered and time.time() < deadline:
        offered = {text for text in screen() if text == UNLOCK or "\n" in text}
    return offered


def result():
    return next((text.removeprefix("结果：") for text in screen() if text.startswith("结果：")), "")


def filled(username, password):
    return f"{username}|{hashlib.sha256(password.encode()).hexdigest()[:16]}"


def type_master_password(text):
    tapped = False

    def ready(nodes):
        nonlocal tapped
        if "主密码" not in nodes and "解锁失败" not in nodes:
            return False
        root = ET.fromstring(adb("shell", "cat", "/sdcard/k007.xml"))
        edits = root.iterfind(f".//node[@package='{PROVIDER}'][@class='android.widget.EditText']")
        field = next((edit for edit in edits if edit.get("password") == "true"), None)
        if field is None:
            return False
        if field.get("focused") == "true" and "mInputShown=true" in adb("shell", "dumpsys", "input_method"):
            return True
        if not tapped:
            left, top, right, bottom = map(int, re.findall(r"\d+", field.attrib["bounds"]))
            adb("shell", "input", "tap", str((left + right) // 2), str((top + bottom) // 2))
            tapped = True
        return False

    wait(ready)
    adb("shell", "input", "text", text)
    tap("解锁")


def lock():
    adb("shell", "am", "broadcast", "-a", f"{PROVIDER}.LOCK", "-n", f"{PROVIDER}/.LockReceiver")


def resigned(source, name):
    """同一个包换一把临时钥匙重签，模拟冒用包名。"""
    build = HERE / "build"
    store = build / "other.keystore"
    if not store.exists():
        subprocess.run(["keytool", "-genkeypair", "-keystore", store, "-storepass", "android", "-alias", "other", "-keyalg", "RSA",
                        "-keysize", "2048", "-validity", "30", "-dname", "CN=keex K007 other"], check=True, capture_output=True)
    target = build / name
    subprocess.run(["apksigner", "sign", "--ks", store, "--ks-pass", "pass:android", "--out", target, source], check=True, capture_output=True)
    return target


def reinstall(package, path):
    adb("uninstall", package)
    adb("install", path)


def package_facts():
    provider = apk("provider")
    libraries = sorted({pathlib.PurePosixPath(name).name for name in zipfile.ZipFile(provider).namelist() if name.startswith("lib/")})
    assert libraries == ["libkeex_wasm_core.so"], libraries
    dump = adb("shell", "dumpsys", "package", PROVIDER)
    granted = dump.split("requested permissions:")[1].split("install permissions:")[0] if "requested permissions:" in dump else ""
    assert "INTERNET" not in granted, granted
    assert "ALLOW_BACKUP" not in dump.split("pkgFlags=")[1].splitlines()[0]
    return f"包内原生库只有 {libraries[0]}；未申请联网权限；不参与系统备份"


def loaded_libraries():
    """原生库不解压，直接从安装包映射，所以看的是：可执行映射只来自本包，且全进程没有界面引擎。"""
    pid = adb("shell", "pidof", PROVIDER).strip()
    maps = adb("shell", "run-as", PROVIDER, "cat", f"/proc/{pid}/maps")
    code = {line.split()[-1] for line in maps.splitlines() if "/data/app/" in line and line.split()[1].startswith("r-x")}
    assert len(code) == 1 and f"/{PROVIDER}-" in next(iter(code)) and next(iter(code)).endswith("/base.apk"), code
    assert not re.search(r"quickjs|libnsh|flutter", maps, re.I)
    return "解锁后填充进程里 /data/app 下的可执行映射只有本包（包内唯一原生库是 Rust 核心），没有 NSH、QuickJS、Flutter"


def locked_offers_unlock_only():
    assert login_page(APP) == {UNLOCK}
    return "只有“解锁 keex”"


def cancelled_unlock_fills_nothing():
    tap(UNLOCK)
    wait(lambda nodes: "主密码" in nodes)
    adb("shell", "input", "keyevent", "BACK")
    wait(lambda nodes: "用户名" in nodes)
    assert result() == ""
    return "返回后两个框都是空的"


def wrong_then_right_master_password():
    assert login_page(APP) == {UNLOCK}
    tap(UNLOCK)
    type_master_password("wrong-password")
    wait(lambda nodes: "解锁失败" in nodes, 120)
    tap("主密码")
    type_master_password(PASSWORD)
    wait(lambda nodes: APP_LOGIN in nodes, 120)
    assert result() == ""
    return "错的报“解锁失败”，对的回到登录页并给出 1 个候选"


def candidates_carry_no_password():
    assert APP_LOGIN in screen()
    seen = adb("shell", "dumpsys", "autofill") + adb("logcat", "-d")
    leaked = [secret for secret in SECRETS + [PASSWORD] if secret in seen]
    assert not leaked, leaked
    return "候选显示期间，系统自动填充转储和 logcat 里没有任何合成密码或主密码"


def chosen_candidate_fills():
    tap(APP_LOGIN)
    wait(lambda nodes: any(text.startswith("结果：app-user|") for text in nodes))
    assert result() == filled("app-user", "app-synthetic-pw"), result()
    return "用户名和密码与合成条目一致"


def lock_after_candidates_shown():
    assert login_page(APP) == {APP_LOGIN}
    lock()
    tap(APP_LOGIN)
    wait(lambda nodes: "主密码" in nodes)
    adb("shell", "input", "keyevent", "BACK")
    wait(lambda nodes: "用户名" in nodes)
    assert result() == ""
    return "候选还在屏幕上时锁库，点候选只得到解锁界面，取消后没有填入"


def unlock():
    assert login_page(APP) == {UNLOCK}
    tap(UNLOCK)
    type_master_password(PASSWORD)
    wait(lambda nodes: APP_LOGIN in nodes, 120)


def other_package_gets_nothing():
    unlock()
    assert login_page(EVIL) == set()
    assert login_page(EVIL, "https://login.example.com") == set()
    return "同证书、别的包名：没有候选；自报网页地址也没有"


def trusted_browser_matches_whole_https_host():
    assert login_page(BROWSER, "https://login.example.com") == WEB_LOGINS
    tap("第二个网站账号\nweb-user-2")
    wait(lambda nodes: any(text.startswith("结果：web-user-2|") for text in nodes))
    assert result() == filled("web-user-2", "web-synthetic-pw-2"), result()
    for domain in ("http://login.example.com", "https://sub.login.example.com", "https://example.com", "login.example.com", None):
        assert login_page(BROWSER, domain) == set(), domain
    return "完整 https 主机给出 2 个候选（回收站里的不在内）并填入所选；http、子域、上级域、无协议、不报地址都没有候选"


def resigned_packages_get_nothing():
    try:
        reinstall(APP, resigned(apk("client", "app"), "app-other.apk"))
        reinstall(BROWSER, resigned(apk("client", "browser"), "browser-other.apk"))
        assert login_page(APP) == set()
        assert login_page(BROWSER, "https://login.example.com") == set()
    finally:
        reinstall(APP, apk("client", "app"))
        reinstall(BROWSER, apk("client", "browser"))
    assert login_page(APP) == {APP_LOGIN}
    return "同包名换钥匙重签：App 条目和网站条目都不给；换回原签名后恢复"


def screen_off_locks():
    assert login_page(APP) == {APP_LOGIN}
    adb("shell", "input", "keyevent", "SLEEP")
    time.sleep(3)
    adb("shell", "input", "keyevent", "WAKEUP")
    adb("shell", "wm", "dismiss-keyguard")
    time.sleep(2)
    assert login_page(APP) == {UNLOCK}
    return "熄屏再亮屏后只有“解锁 keex”"


def killed_process_is_locked():
    unlock()
    adb("shell", "am", "force-stop", PROVIDER)
    assert login_page(APP) == {UNLOCK}
    return "填充进程被杀后只有“解锁 keex”"


def back():
    adb("shell", "input", "keyevent", "BACK")


def sign_in(package, origin=None, button=SIGN_IN, **extras):
    """重开凭据登录页并点一个按钮，返回系统选择界面或登录页结果行出现后的全部文字。"""
    adb("shell", "am", "force-stop", package)
    extra = [part for name, value in {"origin": origin, **extras}.items() if value for part in ("--es", name, value)]
    adb("shell", "am", "start", "-W", "-n", f"{package}/dev.keex.k007.client.CredentialLoginActivity", *extra)
    wait(lambda nodes: button in nodes)
    tap(button)
    return wait(lambda nodes: "keex" in nodes or OTHER_DEVICE & set(nodes) or any(text.startswith(("结果：", "失败：")) for text in nodes))


def outcome():
    """登录页的结果行。"""
    nodes = wait(lambda nodes: any(text.startswith(("结果：", "失败：")) for text in nodes))
    return next(text for text in nodes if text.startswith(("结果：", "失败：")))


def credential_locked_offers_unlock_only():
    lock()
    nodes = sign_in(APP)
    assert UNLOCK in nodes and "app-user" not in nodes, sorted(nodes)
    return "系统选择界面里只有“解锁 keex”"


def credential_cancelled_unlock_returns_nothing():
    tap(UNLOCK)
    wait(lambda nodes: "主密码" in nodes)
    back()
    wait(lambda nodes: UNLOCK in nodes and "主密码" not in nodes)
    back()
    assert outcome() == CANCELED, outcome()
    return "退出解锁界面回到系统选择界面，再退出后登录页收到“用户取消”，没有凭据"


def credential_wrong_then_right_master_password():
    sign_in(APP)
    tap(UNLOCK)
    type_master_password("wrong-password")
    wait(lambda nodes: "解锁失败" in nodes, 120)
    tap("主密码")
    type_master_password(PASSWORD)
    nodes = wait(lambda nodes: "app-user" in nodes, 120)
    assert "合成 App 登录" in nodes and not any(text.startswith("结果：") for text in nodes), sorted(nodes)
    return "错的报“解锁失败”，对的回到系统选择界面并给出 1 个候选"


def credential_candidates_carry_no_password():
    nodes = screen()
    assert "app-user" in nodes
    seen = "\n".join(nodes) + adb("logcat", "-d")
    leaked = [secret for secret in SECRETS + [PASSWORD] if secret in seen]
    assert not leaked, leaked
    return "候选显示期间，系统选择界面的文字和 logcat 里没有任何合成密码或主密码"


def credential_chosen_candidate_returns_password():
    tap("app-user")
    assert outcome() == "结果：" + filled("app-user", "app-synthetic-pw"), outcome()
    return "登录页收到的用户名和密码与合成条目一致"


def credential_lock_after_candidates_shown():
    assert "app-user" in sign_in(APP)
    lock()
    tap("app-user")
    wait(lambda nodes: "主密码" in nodes)
    back()
    wait(lambda nodes: "app-user" in nodes and "主密码" not in nodes)
    back()
    assert outcome() == CANCELED, outcome()
    return "候选还在屏幕上时锁库，点候选只得到解锁界面；取消后登录页收到“用户取消”。锁库后候选的标题和用户名仍留在系统界面上"


def credential_unlock():
    sign_in(APP)
    tap(UNLOCK)
    type_master_password(PASSWORD)
    wait(lambda nodes: "app-user" in nodes, 120)
    back()
    assert outcome() == CANCELED


def credential_untrusted_origin_gets_nothing():
    credential_unlock()
    assert NO_CREDENTIAL in sign_in(EVIL)
    assert NO_CREDENTIAL in sign_in(EVIL, "https://login.example.com")
    assert NO_CREDENTIAL in sign_in(APP, "https://login.example.com")
    return "别的包名没有候选；不在白名单的 App 自报网页来源，网站条目不给，它自己的 App 条目也不给"


def credential_trusted_browser_matches_whole_origin():
    nodes = sign_in(BROWSER, "https://login.example.com")
    assert {"web-user", "web-user-2"} <= set(nodes) and "deleted-user" not in nodes, sorted(nodes)
    tap("web-user-2")
    assert outcome() == "结果：" + filled("web-user-2", "web-synthetic-pw-2"), outcome()
    rejected = ("http://login.example.com", "https://login.example.com:8443", "https://login.example.com/", "https://sub.login.example.com",
                "https://example.com", "login.example.com", None)
    for origin in rejected:
        assert NO_CREDENTIAL in sign_in(BROWSER, origin), origin
    return "完整 https 来源给出 2 个候选（回收站里的不在内）并返回所选；http、带端口、带路径、子域、上级域、无协议、不报来源都没有凭据"


def credential_resigned_packages_get_nothing():
    try:
        reinstall(APP, resigned(apk("client", "app"), "app-other.apk"))
        reinstall(BROWSER, resigned(apk("client", "browser"), "browser-other.apk"))
        assert NO_CREDENTIAL in sign_in(APP)
        assert NO_CREDENTIAL in sign_in(BROWSER, "https://login.example.com")
    finally:
        reinstall(APP, apk("client", "app"))
        reinstall(BROWSER, apk("client", "browser"))
    assert "app-user" in sign_in(APP)
    back()
    assert outcome() == CANCELED
    return "同包名换钥匙重签：App 条目和网站条目都不给；换回原签名后恢复"


def credential_killed_process_is_locked():
    adb("shell", "am", "force-stop", PROVIDER)
    nodes = sign_in(APP)
    assert UNLOCK in nodes and "app-user" not in nodes, sorted(nodes)
    back()
    assert outcome() == CANCELED
    return "提供方进程被杀后系统选择界面里只有“解锁 keex”"


def choose(name):
    """系统界面只有一个候选时要点“Continue”，多个时点候选本身。"""
    nodes = screen()
    assert name in nodes, sorted(nodes)
    tap("Continue" if "Continue" in nodes else name)


def saved_vault():
    return adb("shell", "run-as", PROVIDER, "ls", "files").split()


def provider_pid():
    return adb("shell", f"pidof {PROVIDER} || true").strip()


def passkey_created_after_the_vault_is_saved():
    lock()
    nodes = sign_in(BROWSER, SITE, CREATE, user="passkey-user")
    assert {"keex", "passkey-user", "Continue"} <= set(nodes), sorted(nodes)
    tap("Continue")
    type_master_password("wrong-password")
    wait(lambda nodes: "解锁失败" in nodes, 120)
    assert saved_vault() == [], saved_vault()
    tap("主密码")
    type_master_password(PASSWORD)
    assert outcome() == "结果：已注册|passkey-user", outcome()
    assert saved_vault() == ["k007.kdbx"], saved_vault()
    return "系统新建界面选 keex 后要主密码；输错不新建也不写盘，输对后库先存进私有目录，登录页才收到注册响应"


def passkey_signs_after_process_death():
    adb("shell", "am", "force-stop", PROVIDER)
    nodes = sign_in(BROWSER, SITE, PASSKEY)
    assert UNLOCK in nodes and "passkey-user" not in nodes, sorted(nodes)
    tap(UNLOCK)
    type_master_password(PASSWORD)
    nodes = wait(lambda nodes: "passkey-user" in nodes, 120)
    seen = "\n".join(nodes) + adb("logcat", "-d")
    leaked = [secret for secret in SECRETS + [PASSWORD, "PRIVATE KEY"] if secret in seen]
    assert not leaked, leaked
    choose("passkey-user")
    type_master_password(PASSWORD)
    assert outcome() == "结果：验签通过|passkey-user", outcome()
    return "杀掉提供方进程后重新解锁，候选来自保存下来的库；登录页用注册时记下的公钥验签通过，标志位含用户在场和用户已验证"


def passkey_always_asks_master_password():
    nodes = sign_in(BROWSER, SITE, PASSKEY)
    assert "passkey-user" in nodes and UNLOCK not in nodes, sorted(nodes)
    choose("passkey-user")
    wait(lambda nodes: "主密码" in nodes)
    back()
    wait(lambda nodes: "passkey-user" in nodes and "主密码" not in nodes)
    back()
    assert outcome() == CANCELED, outcome()
    return "库已解锁时点候选仍然先要主密码；取消后登录页收到“用户取消”，没有签名"


def nothing_from_keex(nodes):
    """keex 什么都没给：登录页直接收到“没有凭据”或“没有新建入口”，或者系统界面里只剩它自带的“用其他设备”。"""
    if OTHER_DEVICE & set(nodes) and "keex" not in nodes:
        back()
        return outcome() == CANCELED
    return NO_CREDENTIAL in nodes or NO_CREATE in nodes


def passkey_origin_rules():
    pid = provider_pid()
    rejected = [(EVIL, SITE, "login.example.com"), (APP, None, "login.example.com"), (BROWSER, "https://evil.example", "login.example.com"),
                (BROWSER, "https://evillogin.example.com", "login.example.com"), (BROWSER, "http://login.example.com", "login.example.com"),
                (BROWSER, "https://login.example.com/", "login.example.com"), (BROWSER, SITE, "com")]
    for package, origin, rp in rejected:
        assert nothing_from_keex(sign_in(package, origin, PASSKEY, rp=rp)), (package, origin, rp)
    for package, origin in ((EVIL, SITE), (APP, None)):
        assert nothing_from_keex(sign_in(package, origin, CREATE, rp="login.example.com")), (package, origin)
    assert pid and provider_pid() == pid, (pid, provider_pid())
    nodes = sign_in(BROWSER, "https://sub.login.example.com", PASSKEY, rp="login.example.com")
    assert "passkey-user" in nodes, sorted(nodes)
    choose("passkey-user")
    type_master_password(PASSWORD)
    assert outcome() == "结果：验签通过|passkey-user", outcome()
    return ("不在白名单的 App 自报来源、普通 App、别的网站、主机名只是字符串后缀相同、http、带路径、rpId 是公共后缀：都没有通行密钥；"
            "前两种也不给新建入口；核心拒绝时提供方进程没有崩。子域用父域 rpId 可以签")


def passkey_second_credential_does_not_replace_the_first():
    sign_in(BROWSER, SITE, CREATE, user="passkey-user-2")
    tap("Continue")
    type_master_password(PASSWORD)
    assert outcome() == "结果：已注册|passkey-user-2", outcome()
    nodes = sign_in(BROWSER, SITE, PASSKEY)
    assert {"passkey-user", "passkey-user-2"} <= set(nodes), sorted(nodes)
    choose("passkey-user-2")
    type_master_password(PASSWORD)
    assert outcome() == "结果：验签通过|passkey-user-2", outcome()
    return "同一网站再建一把：两个候选都在，选第二个得到第二个用户句柄并验签通过"


def passkey_vault_opens_in_keepassxc():
    data = subprocess.run(["adb", "exec-out", "run-as", PROVIDER, "cat", "files/k007.kdbx"], check=True, capture_output=True).stdout
    assert data[8:12] == bytes([1, 0, 4, 0]), data[8:12]
    with tempfile.TemporaryDirectory() as folder:
        vault = pathlib.Path(folder) / "k007.kdbx"
        vault.write_bytes(data)
        exported = subprocess.run(["keepassxc-cli", "export", "-q", "-f", "xml", vault], input=PASSWORD + "\n", check=True, capture_output=True, text=True).stdout
    entries = [{string.findtext("Key"): string.find("Value") for string in entry.findall("String")} for entry in ET.fromstring(exported).iter("Entry")
               if entry.find("String") is not None]
    passwords = {values["Title"].text: values["Password"].text for values in entries if "Password" in values and "KPEX_PASSKEY_RELYING_PARTY" not in values}
    assert passwords == {title: password for title, _, _, password, _, _ in ENTRIES}, sorted(passwords)
    passkeys = [values for values in entries if "KPEX_PASSKEY_RELYING_PARTY" in values]
    assert sorted(values["KPEX_PASSKEY_USERNAME"].text for values in passkeys) == ["passkey-user", "passkey-user-2"]
    for values in passkeys:
        key = values["KPEX_PASSKEY_PRIVATE_KEY_PEM"]
        assert values["KPEX_PASSKEY_RELYING_PARTY"].text == "login.example.com"
        assert "PRIVATE KEY" in key.text.splitlines()[0] and key.get("ProtectInMemory") == "True", key.attrib
        assert values["KPEX_PASSKEY_CREDENTIAL_ID"].get("ProtectInMemory") == "True"
    return "从模拟器取回保存后的库：文件头是 KDBX 4.1，KeePassXC 命令行能打开，原有 4 个条目和密码都在，2 个通行密钥条目的字段可读、私钥标为受保护"


def passkey_resigned_browser_gets_nothing():
    try:
        reinstall(BROWSER, resigned(apk("client", "browser"), "browser-other.apk"))
        assert nothing_from_keex(sign_in(BROWSER, SITE, PASSKEY))
        assert nothing_from_keex(sign_in(BROWSER, SITE, CREATE))
    finally:
        reinstall(BROWSER, apk("client", "browser"))
    return "浏览器同包名换钥匙重签：没有通行密钥，也没有新建入口"


CASES = [
    ("安装包", package_facts),
    ("已锁库", locked_offers_unlock_only),
    ("取消解锁", cancelled_unlock_fills_nothing),
    ("主密码", wrong_then_right_master_password),
    ("候选不带密码", candidates_carry_no_password),
    ("选中后填入", chosen_candidate_fills),
    ("进程加载的库", loaded_libraries),
    ("候选显示后锁库", lock_after_candidates_shown),
    ("别的包名", other_package_gets_nothing),
    ("可信浏览器", trusted_browser_matches_whole_https_host),
    ("冒用包名", resigned_packages_get_nothing),
    ("熄屏", screen_off_locks),
    ("进程被杀", killed_process_is_locked),
    ("凭据管理器·已锁库", credential_locked_offers_unlock_only),
    ("凭据管理器·取消解锁", credential_cancelled_unlock_returns_nothing),
    ("凭据管理器·主密码", credential_wrong_then_right_master_password),
    ("凭据管理器·候选不带密码", credential_candidates_carry_no_password),
    ("凭据管理器·选中后返回", credential_chosen_candidate_returns_password),
    ("凭据管理器·候选显示后锁库", credential_lock_after_candidates_shown),
    ("凭据管理器·不可信来源", credential_untrusted_origin_gets_nothing),
    ("凭据管理器·可信浏览器", credential_trusted_browser_matches_whole_origin),
    ("凭据管理器·冒用包名", credential_resigned_packages_get_nothing),
    ("凭据管理器·进程被杀", credential_killed_process_is_locked),
    ("通行密钥·新建", passkey_created_after_the_vault_is_saved),
    ("通行密钥·进程被杀后验签", passkey_signs_after_process_death),
    ("通行密钥·已解锁也要主密码", passkey_always_asks_master_password),
    ("通行密钥·来源", passkey_origin_rules),
    ("通行密钥·第二把", passkey_second_credential_does_not_replace_the_first),
    ("通行密钥·KeePassXC 读回", passkey_vault_opens_in_keepassxc),
    ("通行密钥·冒用浏览器", passkey_resigned_browser_gets_nothing),
]


def main():
    devices = [line.split()[0] for line in adb("devices").splitlines()[1:] if line.strip()]
    assert len(devices) == 1 and devices[0].startswith("emulator-"), devices
    print("模拟器 API", adb("shell", "getprop", "ro.build.version.sdk").strip(), adb("shell", "getprop", "ro.product.cpu.abi").strip())
    for path in (apk("provider"), apk("client", "app"), apk("client", "browser"), apk("client", "evil")):
        adb("install", "-r", path)
    previous = {name: adb("shell", "settings", "get", "secure", name).strip() for name in SETTINGS}
    for name, value in SETTINGS.items():
        adb("shell", "settings", "put", "secure", name, value)
    # 清掉上一轮留下的库副本和登录页记下的公钥。
    for package in (PROVIDER, BROWSER):
        adb("shell", "pm", "clear", package)
    adb("logcat", "-c")
    cases = [(name, case) for name, case in CASES if all(word in name for word in sys.argv[1:])]
    failed = 0
    try:
        for name, case in cases:
            try:
                print(f"通过  {name}：{case()}", flush=True)
            except (AssertionError, KeyError, subprocess.CalledProcessError) as error:
                failed += 1
                print(f"失败  {name}：{type(error).__name__} {error}", flush=True)
    finally:
        for name, value in previous.items():
            adb("shell", "settings", "put", "secure", name, value)
    print(f"{len(cases) - failed}/{len(cases)} 通过")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
