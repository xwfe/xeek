#!/usr/bin/env python3
"""提醒专项设计契约静态验证；不启动浏览器，不安排真实通知。"""
from html.parser import HTMLParser
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent
PREVIEW = ROOT / "zh-CN"


class Assets(HTMLParser):
    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name in ("src", "href") and value and not value.startswith(("#", "data:")):
                assert (PREVIEW / value).is_file(), value


def main():
    html = (PREVIEW / "reminders.html").read_text()
    script = (PREVIEW / "reminders.js").read_text()
    css = (PREVIEW / "reminders.css").read_text()
    Assets().feed(html)
    nav = re.search(r"const NAV = \[(.*?)\n\];", script, re.S)
    assert nav
    assert re.findall(r"label:'([^']+)'", nav.group(1)) == ["密码", "验证", "证件", "金融", "设置"]
    assert re.findall(r"id:'([^']+)'", nav.group(1)) == ["password", "verify", "identity", "bank", "settings"]
    assert set(re.findall(r"page:'([^']+)'", script)) == {"password", "verify", "identity", "bank"}
    for name in ("offset", "channel", "trigger", "zone", "date", "time"):
        assert f'name="{name}"' in html, name
    for action in ("data-new", "data-edit", "data-toggle", "data-snooze", "data-done", "data-delete"):
        assert action in script, action
    assert "prefers-reduced-motion" in css and "IntersectionObserver" in script
    assert not re.search(r"\b(fetch|XMLHttpRequest|localStorage|sessionStorage|WebSocket)\b", script)
    assert "https://" not in css
    plan = (ROOT.parent / "REMINDER_PLAN.md").read_text()
    tasks = (ROOT.parent / "TASKS.md").read_text()
    for i in range(97, 106):
        key = f"K{i:03}"
        assert f"| {key} |" in tasks and f"| {key} |" in plan, key
    for path in ("app.js", "ios.js"):
        assert "reminders.html" in (PREVIEW / path).read_text()
    print("提醒专项：五导航/稳定ID、全部资料、规则控件、离线资源及9项任务关联通过；不代表浏览器或通知验收。")


if __name__ == "__main__":
    main()
