#!/usr/bin/env python3
"""在本机桌面会话里解锁合成库，触发一次真实系统事件，回前台后报告是否已撤权。

用法：probe.py <.app 路径> <minimize|switch|hide|mission|window|clipboard|prepare> [截图目录]
      probe.py check <pid> [截图目录]
prepare 只解锁并读取后留下进程；锁屏、睡眠这类脚本回不来的事件用 prepare、人工操作、check 三步。
需要给终端“辅助功能”权限；只读界面文本和公开合成口令，结果只代表本机 ad hoc 包。
"""
import pathlib, plistlib, subprocess, sys, time

SYNTHETIC_PHRASE = "keex-synthetic-V41-VAULT"
shots = None
log = None  # 宿主 stderr（原生通知记录）写到截图目录下的 host.log


def osa(script):
    result = subprocess.run(["osascript", "-e", script], capture_output=True, text=True)
    if result.returncode:
        raise SystemExit(f"界面脚本失败：{result.stderr.strip()}")
    return result.stdout.strip()


def ui(pid, body):
    return osa(f'tell application "System Events" to tell (first process whose unix id is {pid})\n{body}\nend tell')


def texts(pid):
    return ui(pid, "get value of every static text of window 1").split(", ")


def status(pid):
    # 状态文本紧跟在“锁库”按钮之后，是窗口里第二个静态文本。
    return texts(pid)[1]


def press(pid, name):
    # NSH 控件的中文名称在辅助功能的 description 里，name 为空。
    ui(pid, f'click (first button of window 1 whose description is "{name}")')


def front(pid):
    ui(pid, "set frontmost to true")
    time.sleep(1.5)


def shot(name):
    if shots:
        subprocess.run(["screencapture", "-x", str(shots / f"{name}.png")], check=True)


def wait_status(pid, wanted, seconds=20):
    deadline = time.time() + seconds
    while time.time() < deadline:
        if status(pid) == wanted:
            return
        time.sleep(0.3)
    raise SystemExit(f"等待“{wanted}”超时，当前“{status(pid)}”")


def prepare(app):
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    process = subprocess.Popen([str(app / "Contents/MacOS" / info["CFBundleExecutable"])],
                               stdout=subprocess.DEVNULL, stderr=open(log, "ab") if log else subprocess.DEVNULL,
                               start_new_session=True)
    pid = process.pid
    for _ in range(40):
        time.sleep(0.5)
        if ui(pid, "count windows") != "0":
            break
    front(pid)
    # 直接改辅助功能的值不会触发 NSH 输入事件，所以聚焦后按键输入（输入法须为 ABC）。
    ui(pid, 'set focused of text field 1 of (first group of window 1 whose description is "口令") to true')
    osa(f'tell application "System Events" to keystroke "{SYNTHETIC_PHRASE}"')
    time.sleep(0.5)
    press(pid, "解锁")
    wait_status(pid, "摘要已加载")
    press(pid, "读取")
    wait_status(pid, "单字段已读取")
    return pid


def check(pid, label):
    time.sleep(1)
    after = status(pid)
    shot(f"{label}-after")
    press(pid, "保留票据")
    time.sleep(1.5)
    retained = status(pid)
    shot(f"{label}-retained")
    verdict = {"STALE_SESSION": "已撤权", "ERROR_AUTH": "未撤权，旧票据仍可读"}.get(retained, "未知")
    print(f"{label}: 回前台状态={after} 保留票据={retained} → {verdict}")


def pasteboard():
    return subprocess.run(["pbpaste"], capture_output=True, text=True).stdout


def copy_field(pid, group):
    ui(pid, f'set focused of text field 1 of (first group of window 1 whose description is "{group}") to true')
    osa('tell application "System Events" to keystroke "a" using command down')
    osa('tell application "System Events" to keystroke "c" using command down')
    time.sleep(0.5)
    return pasteboard()


def clipboard(pid):
    """系统剪贴板的实际行为；与 Rust 私有 MemoryClipboard 实验无关。只打印是否等于标记，不打印字段值。"""
    marker = "keex-k092-marker"
    subprocess.run(["pbcopy"], input=marker, text=True, check=True)
    press(pid, "复制密码")
    time.sleep(1)
    private = [text for text in texts(pid) if text.startswith("剪贴板")]
    print(f"clipboard: 点“复制密码”后 系统剪贴板仍是标记={pasteboard() == marker} 应用内状态={private}")
    # 首条条目的用户名可能为空，所以先键入一段合成文本再复制：测的是普通输入框到系统剪贴板的通路。
    typed = "synthetic-copy"
    ui(pid, 'set focused of text field 1 of (first group of window 1 whose description is "用户名") to true')
    osa(f'tell application "System Events" to keystroke "{typed}"')
    copied = copy_field(pid, "用户名")
    print(f"clipboard: 用户名输入框 键入合成文本后全选+复制 系统剪贴板含该文本={typed in copied}")
    print("clipboard: 剪贴板类型=" + osa("clipboard info"))
    press(pid, "锁库")
    time.sleep(1)
    print(f"clipboard: 锁库后 状态={status(pid)} 系统剪贴板仍是复制出的值={pasteboard() == copied}")
    subprocess.run(["pbcopy"], input=marker, text=True, check=True)
    ui(pid, 'set focused of text field 1 of (first group of window 1 whose description is "口令") to true')
    osa(f'tell application "System Events" to keystroke "{SYNTHETIC_PHRASE}"')
    copied = copy_field(pid, "口令")
    print(f"clipboard: 口令输入框 全选+复制 后 系统剪贴板仍是标记={copied == marker}")
    subprocess.run(["pbcopy"], input="", text=True, check=True)


def frontmost():
    return osa('tell application "System Events" to get name of first process whose frontmost is true')


def event(pid, case):
    during = ""
    if case == "minimize":
        osa('tell application "System Events" to keystroke "m" using command down')
        time.sleep(3)
        during = frontmost()
        shot("minimize-during")
        ui(pid, 'set value of attribute "AXMinimized" of window 1 to false')
    elif case == "switch":
        # AppleScript 的 activate 在本机不会真的切走前台，所以用 open 打开访达窗口并核对前台应用。
        subprocess.run(["open", "-a", "Finder", str(pathlib.Path.home())], check=True)
        time.sleep(3)
        during = frontmost()
        if during != "Finder":
            raise SystemExit(f"没有切到访达，前台仍是 {during}，本次不计")
        shot("switch-during")
    elif case == "hide":
        osa('tell application "System Events" to keystroke "h" using command down')
        time.sleep(3)
        during = frontmost()
        shot("hide-during")
    elif case == "mission":
        subprocess.run(["open", "-a", "Mission Control"], check=True)
        time.sleep(3)
        during = frontmost()
        shot("mission-during")
        osa('tell application "System Events" to key code 53')
        time.sleep(2)
    elif case == "window":
        # 同一应用的另一个窗口成为键盘窗口：应用菜单第一项“关于”面板。
        ui(pid, "click menu item 1 of menu 1 of menu bar item 2 of menu bar 1")
        time.sleep(3)
        during = frontmost()
        shot("window-during")
        ui(pid, 'click (first button of (first window whose subrole is "AXDialog" or subrole is "AXFloatingWindow" or name is "") whose subrole is "AXCloseButton")')
        time.sleep(1)
    else:
        raise SystemExit(f"未知事件：{case}")
    print(f"{case}: 事件期间前台应用={during}")
    front(pid)


if sys.argv[1] == "check":
    shots = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else None
    check(int(sys.argv[2]), "manual")
else:
    app, case = pathlib.Path(sys.argv[1]), sys.argv[2]
    shots = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else None
    log = shots / "host.log" if shots else None
    pid = prepare(app)
    if case == "prepare":
        print(f"pid={pid} 状态={status(pid)}")
    elif case == "clipboard":
        clipboard(pid)
        subprocess.run(["kill", str(pid)])
    else:
        shot(f"{case}-before")
        event(pid, case)
        check(pid, case)
        subprocess.run(["kill", str(pid)])
