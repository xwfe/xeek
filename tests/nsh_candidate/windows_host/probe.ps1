# K092 Windows：经 UI Automation 驱动实验页，供逐个系统事件核对是否撤权（虚拟机结果，不是实体机结果）。
# 用法：probe.ps1 -ProcessId <pid> -Step setup|check|status|revoke
#   setup  用公开合成口令解锁基础库并读一个字段（-Search 先按标题搜索）；
#   check  报告状态文字，再点“保留票据”：STALE_SESSION 表示已撤权，ERROR_AUTH 表示旧票据仍能读；
#   status 只报告状态文字和字段框内容长度；
#   revoke 向实验宿主的监视窗口投递测试消息（只有 trace 构建处理），窗口留在前台时单独触发撤权。
param([int]$ProcessId, [string]$Step = "status", [string]$Search = "")
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$A = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]
function Window {
  $A::RootElement.FindFirst($scope::Children,
    (New-Object System.Windows.Automation.PropertyCondition($A::ProcessIdProperty, $ProcessId)))
}
function ById($id) {
  (Window).FindFirst($scope::Descendants,
    (New-Object System.Windows.Automation.PropertyCondition($A::AutomationIdProperty, $id)))
}
function Press($id) { (ById $id).GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }
function Value($id) { (ById $id).GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value }
function Status {
  $all = (Window).FindAll($scope::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
  for ($i = 0; $i -lt $all.Count; $i++) { if ($all[$i].Current.AutomationId -eq "lock") { return $all[$i + 1].Current.Name } }
}
function Report($label) { "$label status=$(Status) field_length=$((Value 'field').Length)" }

if (-not (Window)) { "NO_WINDOW"; exit 1 }
switch ($Step) {
  "setup" {
    (ById "vault-password").GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue("keex-synthetic-V41-VAULT")
    Press "unlock"; Start-Sleep -Milliseconds 1500
    Report "unlocked"
    if ($Search) {
      (ById "search").GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue($Search)
      Press "search-submit"; Start-Sleep -Milliseconds 800
    }
    Press "read"; Start-Sleep -Milliseconds 800
    Report "read"
  }
  "check" {
    Report "after-event"
    Press "probe-retained"; Start-Sleep -Milliseconds 800
    Report "retained-ticket"
  }
  "revoke" {
    Add-Type -Namespace Keex -Name Post -MemberDefinition @"
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, string title);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hwnd, uint message, IntPtr w, IntPtr l);
"@
    $after = [IntPtr]::Zero
    while ($true) {
      $after = [Keex.Post]::FindWindowExW([IntPtr](-3), $after, "KeexK092Watch", $null)
      if ($after -eq [IntPtr]::Zero) { "NO_WATCH_WINDOW"; exit 1 }
      $owner = 0; [void][Keex.Post]::GetWindowThreadProcessId($after, [ref]$owner)
      if ($owner -eq $ProcessId) { "posted=$([Keex.Post]::PostMessageW($after, 0x8001, [IntPtr]::Zero, [IntPtr]::Zero))"; break }
    }
  }
  default { Report "now" }
}
