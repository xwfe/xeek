# 项目状态

## K108：7410746 的 Apple openSized 补测

已核对子会话 0b4fc66b 的三份日志，见 [K108 §14](evidence/K108_ANDROID_KEYBOARD.md#14-iosmacos-补测归档main-9f149d9)。iOS 两轮分别为运行器 48/58（10 败）、56/58（2 败），各 NSH_SKIP=22、NSH_FALLBACK=16 次/12 项，实跑通过 26、34；新增 7 项由 open 失败转为跳过，行为覆盖仍缺，第 2 轮实跑通过仍为 34，不是覆盖增加。剩余 Detail 空标题 30s 超时和模拟器不能改尺寸两项；首轮额外偶发 8 项（Detail 5、EditorTarget 1、GlobalSearch 2）原因未定。macOS --foreground 58/58，跳过 1（Lifecycle inactive）、回退 0，实跑通过 57；7 项详情均实跑通过，旧 DetailEscape 首项本次通过但仅一轮，不宣称已修复。全部仅模拟器/本机虚拟机结果；未提供 Detail 单跑日志，本会话未核对该单跑。K108 仍 DOING，不改代码、不改固定 NSH。

## 2026-12-13：归档 K108 iOS/macOS 补测

完整读取 macOS 子会话在 main 9f149d9 的报告及精确计数补充，见 [K108 §14](evidence/K108_ANDROID_KEYBOARD.md#14-iosmacos-补测归档main-9f149d9)。目标“点按结果后直接 Escape 分层关闭”在 iOS 两次全目录、单文件及 macOS 均通过，#21 对应 iOS 未验项按模拟器已验收口；不代表真机。运行器通过数不能直接当实跑数：headless 87/87，NSH_SKIP=0、NSH_FALLBACK=0，实跑通过 87（58 TSX + 29 项仅 headless 跑的 Rust 测试）；iOS 第 1 轮 40/58，NSH_SKIP=15、NSH_FALLBACK=16（12 项），实跑通过 25；第 2 轮 49/58，同为跳过 15、回退 16（12 项），实跑通过 34；iOS 单跑 GlobalSearch 7/7，NSH_SKIP=1、NSH_FALLBACK=0，实跑通过 6；macOS 57/58，NSH_SKIP=1（Lifecycle inactive）、NSH_FALLBACK=0，实跑通过 56。GlobalSearch 宽屏用例仅在三轮 iOS 均跳过，在 headless/macOS 均实跑通过；macOS 跳过的是 Lifecycle，不是 GlobalSearch。两轮 iOS 回退的 12 项用设备全屏尺寸，并非测试要求的尺寸。iOS 稳定 9 败中，K108 新增 DetailEscape 3 项及 DetailFocus 4 项因 open 参数不支持而未执行，计入失败、不计入跳过，列为不可移植开放项；另两项 Detail 在 83ff468 已有。额外偶发 9 败未定因。macOS DetailEscape 首项在 :25 初态焦点“其他”而非“详情外”，未测到 Escape，仍开放。模拟器硬件 Tab 写入搜索框仍可复现，真机/iPad 未验。全部为模拟器或 macOS 本机虚拟机结果，本 Linux 会话只归档、不重跑 Apple、不改代码；K108 DOING，K109/K110 与生产门禁不变。

## 2026-12-13：K108 宽屏 columns 优先实验撤回

同分支仅做一轮 TSX 短路实验、构建一个 APK。宽屏六组新对照和四组反证表明 columns 优先可保留左列及查询/翻页按钮实例，焦点不退宿主；但既有宽屏列表 Escape 后重开回归失败（实验目录 88/89），原生 Enter/Escape 关闭也回 NshView、不能直接重开来源项。按约定撤掉代码和实验专用测试，最终候选目录与 1b43985 一致、87/87；只保留证据，不追加修法。手机列表/全局搜索往返、Escape 分层及来源项恢复抽查通过，不能抵扣宽屏失败。见 [K108 §13](evidence/K108_ANDROID_KEYBOARD.md#13-main-整合与跨平台开放项归口)，证据 `~/k090-logs/k108-wide-tsx/`；原 APK、IME、TalkBack、字体、尺寸/密度及夜间模式恢复。K108 DOING，后续留给 NSH 插桩/布局回调时序复核，固定 NSH 和生产门禁不变。

## 2026-12-13：K108 宽屏焦点既有行为对照

PR #21 合入后，keex35 同为 w1120dp、明确停用 TalkBack，以留存 628295b APK 和新构建的 main 9f149d9 包跑普通列表详情开着时换查询、同词重搜、下一页：六组均回 NshView，定性为 628295b 已有行为，不是其后清理或 main 整合新引入。节点层级确认两包开关详情均替换左列，查询/翻页时原聚焦按钮移出层级；详情原本关闭的四组反证保留按钮实例及命名焦点。未插桩 Android 内部回退调用栈，不扩大为完整责任层定论，不改 TSX/固定 NSH，K108 仍 DOING。见 [K108 §13](evidence/K108_ANDROID_KEYBOARD.md#13-main-整合与跨平台开放项归口)，证据 `~/k090-logs/k108-wide-focus/`；原 APK、IME、TalkBack、字号、尺寸/密度与夜间模式均恢复。全局搜索、读屏瞬态及完整矩阵未在本轮复测，生产门禁不变。

## K091/K108 本地重放 main 与开放项归口

以包含 #18、#20 的 origin/main 重放 b2499c1 后 20 条 K091/K108 提交；保留 Apple 测试修正、K107 证据和 Android 后续补记，不重放已合入的 #18 提交，不改源分支。K108 去掉任务行临时提交号，补登 #20 的 iOS 驱动 Tab 写入输入框、点按结果后 Escape 差异；点按全局搜索测试恢复直接 Escape 并断言详情关闭，产品代码未另改，**未在 iOS 运行**。见 [K108 §13](evidence/K108_ANDROID_KEYBOARD.md#13-main-整合与跨平台开放项归口)。

手机单次 26/52ms 读屏回跳独立登记 K110 TODO，避免随 K108 关闭丢失；两套连续编号守卫同步到 K110。宽屏详情开着时换查询/重搜/翻页回宿主，交接先用 628295b 包复测是否既有，左列重建卸载触发按钮只是未验证猜测；本轮不做原生复测、不改固定 NSH。K091/K108 DOING，K107/K109/K110 TODO，生产门禁不变。

## 2026-12-07：K108 导航占位与详情标题最后一轮小修

导航常态预留 2dp 透明边框，先红后修；同一 APK 在 keex35 手机/w1120dp 的项目、图标、文字 bounds 聚焦前后一致，截图已核对。详情在既有返回按钮聚焦处调用公开 announce，不另移焦点；单轮手机标题全文 TTS 成功完成，早于用户下一次 Tab，保留代码，但仍有重复返回按钮语音，不称整体读屏通过。

130f731/86289b4 已包含在本次唯一 APK 中，原生清理补验保留完整结果与失败，不把“没有旧行抢焦点”等同于“保持命名控件焦点”：宽屏详情仍打开时清理查询等上下文，出现回空名宿主，责任未定。本分支不再修/重建；历史手机 26/52ms 回跳列为需 NSH 插桩的边界，不再深挖。证据 [K108 §12](evidence/K108_ANDROID_KEYBOARD.md#12-最后一轮导航与标题小修2026-12-07)、`~/k090-logs/k108-final/`。K108 DOING，IME 的 K109 TODO、完整矩阵及生产门禁不变。

## 2026-12-07：K108 IME 外层 TSX 单轮实验失败，转 K109

按建议仅做一轮：键盘 inset 从 Scroll 内容移到包住内容/导航的外层，源码契约先红后绿（不是运行时可见性断言），重建唯一 x86_64 实验 APK。手机完整 Gboard 下读取与底栏确已露出，但输入框回焦额外上移 461px；另一段仅 Shift+Tab 打开键盘时，原生编辑器仍聚焦却被缩短 viewport 裁掉。收拢为工具条态仍有 63px 根层缩量；真关 TalkBack 的路径未建立完整 Gboard 初态，不能算同条件通过。模拟 w1120dp 双列/侧栏与键盘可达性仅作非完整 IME 抽查。

**实验代码与专用契约已撤，未提交失败代码，不改固定 NSH**；登记 K109 TODO，需 NSH 层跟踪 padding、子布局与 reveal 时序，不把候选机制写成已确认根因。证据 [K108 §11](evidence/K108_ANDROID_KEYBOARD.md#11-ime-外层-tsx-单轮实验2026-12-07)，`~/k090-logs/k108-ime-tsx/`。仅保留翻页/同词重搜清理 returnFocus 及两项如实标名的源码契约回归；恢复实验前设备 APK/配置，原生新清理逻辑未验。K108 DOING；K091/K107 冻结历史、writer/真实库写入及其他生产门禁不变。

## 2026-12-07：K108 详情焦点预审补记

明确记录详情移焦的行为变化：读屏只听“返回列表”，不再播报“条目详情：标题”，属于未闭环项，后续用播报/窗格标题补语境，不靠挪焦点；26/52ms 仅手机单次采样，宽屏回焦依赖来源行再次 onLayout。补重开标题断言和查询/锁库清理待回焦请求；清理使用如实标名的源码契约回归，不冒充原生快速事件时序通过。见 [K108 §10](evidence/K108_ANDROID_KEYBOARD.md#10-详情焦点预审补充2026-12-07)。未重做新增清理逻辑的原生实测，导航位移保留，K108 DOING。

## 2026-12-07：K108 手机 IME 原场景对照

按 K091 §14 字段输入→Tab 到读取/底栏→DPAD，在 628295b 与 23939e3 旧候选均复现完整 Gboard 遮挡已聚焦控件；读取仅顶部约 6px 可见，底栏完全被盖。主对照沿用原脚本只写总开关的方式，转储证实 TalkBack 仍绑定；两包严格停用服务后的同路径没有完整软键盘，不能混作相同初态或据此认定读屏根因。与上轮锁库页/严格停用服务不同，不能归功于详情修复。

NSH 有 resize/insets 与 InputBox 周围的原生避让；TSX 已消费键盘 inset 为内容 padding，却未缩短 Scroll viewport，底栏只避 safeArea。分类 **未定**：未证明 TSX 可无损同时覆盖输入框/按钮/底栏，亦未排除 TSX 而断言需 NSH；本轮只写证据，未修 UI/NSH。见 [K108 §9](evidence/K108_ANDROID_KEYBOARD.md#9-手机-ime-遮挡原场景复现与分类2026-12-07)，证据 `~/k090-logs/k108-ime/`；原配置与当前头 APK 已恢复，K108 DOING，生产及冻结历史门禁不变。

## 2026-12-07：K108 详情命名焦点与原生宿主定位

两档 uiautomator 与 activity top 对照确认：原聚焦列表 Box 卸载后，空名全屏 focused 节点实际是 NshView 宿主；内部 framework 交接调用栈仍未定。先补四例 Enter/来源项恢复失败回归，再以首次 layout 后聚焦返回按钮、结果行 layout 后回焦的最小 TSX 修复，78/78。keex35 手机与 w1120dp 的 Tab/DPAD、返回按钮/Enter 和 Escape 均落到命名按钮并返回同一来源项，截图已核对；见 [K108 §8](evidence/K108_ANDROID_KEYBOARD.md#8-详情命名焦点与关闭回焦2026-12-07)，证据 `~/k090-logs/k108-detail-focus/`。

TalkBack 抽查最后稳定到返回按钮/用户下一站/来源行，但开关详情各有几十毫秒宿主 accessibility focus 回跳，不声称完全无扰动，责任仍未定。预审追加检查发现边框推动导航内容：手机文字右移 2px，宽屏右移 3px（2dp），仅记录未修。原偏好逐字节恢复，设备配置/IME/服务绑定与非 root adbd 复核；首次 baseline IME 即时核对失败及后续恢复证据保留。K108 DOING，IME 复现/分类为下一切片；K091/K107 历史与生产门禁不变。

## 2026-12-07：K108 导航与样本选择器焦点环

预审补充独立提交 0934ae0：1280dp 搜索详情一次 Escape 只关详情、再次才关搜索，并补测试索引，72/72。随后源码契约红测独立提交 41d0de2；这是源码契约回归，不是运行时焦点样式断言。将 ui.Button 既有边框提取为共享 buttonFocus，导航和三个样本选择器沿用同一 focusStyle / focusVisibleStyle 与主题 token，不改五导航顺序或 NSH；目录门禁 74/74。

重建候选，在 keex35 手机与模拟 w1120dp、亮/暗四组实测 Tab/DPAD，28 个焦点截图与树对应，环可辨、首尾未裁切，与搜索按钮正对照一致。证据及目视复核画廊在 `~/k090-logs/k108-focus-ring/`，见 [K108 §7](evidence/K108_ANDROID_KEYBOARD.md#7-导航与样本选择器可见焦点环2026-12-07)。首次恢复启用 IME 列表核对失败，后续记录原值已回到一致，仍显式恢复并复核尺寸/密度、字号、夜间模式、IME、TalkBack 绑定/触摸探索与非 root adbd；原始失败保留。K108 DOING，详情空名焦点与 IME 尚未完成；K091 历史、K107 与生产门禁不变。

## 2026-12-07：K108 详情 Escape 责任层隔离与最小修复

先以详情外焦点夹具取得两项 headless 断言失败，独立提交后把 EntryDetail 局部按键捕获改为组件 owner 管理的 always keymap；关闭释放与重开测试通过，目录门禁 71/71。固定 NSH 未改，以 CARGO_PROFILE_DEV_DEBUG=0 重建候选，在 keex35 旧包做“详情外不关闭 / 详情内关闭”反证对照；新包手机与模拟 w1120dp 在焦点仍落空名全屏节点时，Escape 均关闭详情并返回摘要。

两档导航不可见焦点仍在；搜索按钮的可见焦点正对照与源码共同定位导航 TSX 样式配置缺口，未实施其他样式修复。详情原生焦点仍待跨层隔离；手机显式唤起 IME 后 Tab 到导航时键盘已隐藏，本轮未复现遮挡，不归功于详情修复，也不强行归因 NSH。截图、树、焦点、配置、输入法/服务转储、logcat 与驱动纠正在 `~/k090-logs/k108-keyboard-isolate/`，见 [K108 Android 键盘证据](evidence/K108_ANDROID_KEYBOARD.md)。原恢复即时断言失败及独立服务绑定确认保留。K108 DOING；只修 Escape 不等于完整键盘验收，K091/K107 与生产写入门禁不变。

## 2026-12-07：K091 中文 IME 与 TalkBack 联合输入切片

同一 keex35、现有候选 APK，使用预装 Gboard 简体拼音，在 TalkBack 开启的用户名框逐键 hecheng→选“合成”，删除后实际整段为空，再逐键 hefa→选“合法”；修改后清空 UI，再从字段接口读回“合法”。普通锁库清除摘要/字段，另行重解锁后旧 ticket 探针显示“旧句柄已拒绝”。截图已目视复核，只有合成数据；树、实际 TTS/焦点与失败续测记录在 `~/k090-logs/k091-ime-talkback/`，见 [K091 Android 第 15 节](evidence/K091_ANDROID.md#15-中文-ime-与-talkback-联合输入切片2026-12-07)。

编辑只覆盖整段删除后插入，不宣称单字删除或中间插入通过；部分组字/选词提示调用成功但未完整播完，不以重绑播报补算完成。K107 双停靠照旧单列，不宣称中文听感、纯读屏连续流程或整体无障碍通过。已恢复原默认输入法、选中/启用子类型、TalkBack 原偏好与启用值、字号，确认原尺寸密度、绑定/触摸探索与非 root adbd；恢复驱动导入/转义错误及修正记录保留。未修改 UI/NSH、重建、安装输入法/工具链或新建 AVD；K091 DOING、K107 TODO，生产 writer/真实库写入门禁不变。

## 2026-12-07：K091 Android 键盘导航切片（未全过）

同一 keex35、现有 APK，在手机 w411dp 与模拟宽屏 w1120dp 以 Tab/Shift+Tab、DPAD、ENTER/SPACE、ESCAPE 实测。五导航正反顺序、各页激活/选中、列表翻页与搜索、合成字段修改清空再读、普通锁库与旧 ticket 拒绝均有按键证据。**键盘验收不通过**：两档导航/样本选择器无可辨焦点，手机 IME 还遮挡实际 focused 的底栏/读取控件；详情打开后 focused 落到空名全屏节点，一次 Escape 未关闭详情，键盘返回按钮仅作继续采集。未改 UI/NSH。见 [K091 Android 第 14 节](evidence/K091_ANDROID.md#14-android-键盘导航切片2026-12-07)；后续隔离、修复与未闭环项归 [K108](evidence/K108_ANDROID_KEYBOARD.md)。

证据 `~/k090-logs/k091-keyboard/` 含 392 次截图/树/焦点与命令记录、压缩窗口/logcat、1979 文件 SHA256SUMS。手机首轮驱动旧焦点环导致正反寻焦来回，原失败保留；仅修采集驱动后在原会话继续锁库撤权，不登记为产品焦点陷阱。关键截图已目视复核，结束恢复 size/density、字号、TalkBack 原启用值并确认绑定/触摸探索及非 root adbd。未重建、安装工具链或新建 AVD；不是实体键盘、真平板、TalkBack 联合、另存/oracle 或生产验收。K091 DOING、K107 TODO，writer/真实库写入门禁不变。

## 2026-12-07：K091 1100dp 双列断点切片

同一 keex35、未改动的候选 APK，以 240dpi 下 w1067dp / w1120dp 跨越 1100dp 断点：全屏从单列变双列，与 Android Settings 实际上下分屏后再从双列回到单列，候选窗口模式及配置、树和截图相互核对。双列为左侧密码库/摘要、右侧用户名/实验卡，四档侧栏均保持五导航同序。四段均完成列表翻页/搜索、合成用户名修改后清空重读、普通锁库及重新解锁后的旧 ticket 拒绝；已目视复核。**模拟器改尺寸，不是真平板。** 见 [K091 Android 第 13 节](evidence/K091_ANDROID.md#13-1100dp-双列断点与分屏切片2026-12-07)。

证据在 `~/k090-logs/k091-1100dp/`，375 个文件有 SHA256SUMS；首轮驱动未取到 resumed task ID 的错误及续测日志均保留。结束恢复原 size/density、字号与 TalkBack 启用值，确认服务绑定、触摸探索、底栏与已锁库状态。未改 UI/NSH、未重建、未新建 AVD、未装工具链或删缓存；未覆盖精确 1100dp 边界、详情/全局搜索双列、其他窗口组合、1k/10k、读屏/大字体联合、真机、另存/oracle、发行与独立复核。K091 DOING、K107 TODO，生产 writer/真实库写入门禁不变。

## 2026-12-07：K091 模拟宽屏与分屏切片

同一 keex35、未改动的候选 APK，以 `wm size/density` 模拟 w1067dp 宽屏，验证五导航同序侧栏及各页激活；改到 w667dp 与恢复原手机尺寸均回到底栏。freeform 请求仍落在 fullscreen，未计通过；改用 WMShell 后实际与 Android Settings 上下分屏，候选任务为 multi-window，分别记录 1067×848dp 与 667×528dp 窗口及截图。**模拟器改尺寸，不是真平板。** 见 [K091 Android 第 12 节](evidence/K091_ANDROID.md)。

宽屏全屏与宽分屏验证列表分页；三段均验证搜索、用户名修改后清空重读、普通锁库，以及另行重新解锁后用“锁库后旧句柄”验证 STALE_SESSION 拒绝。已目视复核最终宽/窄分屏、编辑、锁库与手机回归截图；窄窗需要滚动，不承诺 IME 下全部可见。恢复 size/density、原字体与 TalkBack 启用值，偏好未改，确认服务绑定、触摸探索与非 root adbd。未新建 AVD、删缓存或安装工具链；只改证据，不改 NSH/候选页。未补真实平板、freeform、1100dp 双列、大字体/TalkBack 多窗口联合、另存/oracle、真机、发行包或独立复核；K091 DOING、K107 TODO，生产 writer/真实库写入门禁不变。

## 2026-12-07：K091 大字体与 TalkBack 联合切片

从 PR #18 的 `b2499c1` 基线，在现有 keex35 用未改动的 `tests/nsh_candidate` 重新打包实测：系统字体 1.3/2.0 与 TalkBack 同时启用，两档均完成五导航连续正反向顺序、列表翻页、用户名修改后清空再读回、锁库后摘要与字段清空。实际语音、停靠节点、截图、树和分段续测限制见 [K091 Android 第 11 节](evidence/K091_ANDROID.md)。已目视复核重读与锁库状态；2.0 有换行和滚动，所测操作无新增阻断。

复杂页面中用户名名称站停在包装层，内部 EditText 仍另占一站，K107 未修复，不算新失败也不算无障碍验收通过。采集包含树导出后的重新定位、ADB 合成文本输入和键盘快捷键辅助，不是纯读屏连续全流程；未另存/oracle、平板/多窗口、中文 IME 联合读屏、真机、发行包或独立复核。恢复字号、TalkBack 原偏好与非 root adbd；未新建 AVD、未删两个缓存软链接，未改 NSH、未安装工具链。K091 DOING、K107 TODO，生产 writer/真实库写入门禁继续关闭。

## 2026-12-07：K107 名称站隔离对照

固定 NSH 与同一 keex35 完成 12 个空值配置、宿主扩展后默认配置复核及 2 组有值补充，见 [K107 第 7 节](evidence/K107_ANDROID_TALKBACK.md#7-2026-12-07名称站隔离变体)。默认名称站确定为 NshView 聚合包装层 label；外部 Text 也被聚合，缩小父容器无效。root/input accessible=true 分别把名称站移到 TSX 根/包装层，仍双停靠；仅在 app embedding host 上通过继承的公开 Android View API 关闭实际 NshView 的焦点或重要性，名称仍回落到包装层，不能靠删根焦点解决，前者还初始打开 IME。优先修复边界为 InputBox 原生语义所有权及 Mounter/A11y 路由，兼顾根键盘 fallback，未改 NSH。

无 label 或 accessible=false 的单站结果丢名称，不算修复；名称改 placeholder、同宿主原生 EditText+hint 均在空/有值单站，仍不能抵扣独立 label/hint、动态名称和 masked 等验收。保存每变体树、节点重要性/焦点属性、截图、录屏及 121 条有成功调用/回调的手势后实际语音文本；原音轨低电平且 guest 有音频 I/O 警告，不作听感质量验收。恢复 TalkBack 原偏好、默认日志与非 root adbd，spoken service/touch exploration 已复核。TASKS 与测试索引同步，issue 草稿未提交；K107 TODO、K091 DOING，writer/真实库写入/发行门禁不变。

## 2026-12-07：K107 单输入框独立复现

固定 NSH `2f51d861`、API 35 的 `keex35` 上独立打包单输入框，空值/有值均出现名称与编辑分离的两个 TalkBack 停靠，原生输入及清空可用。实际名称站是全屏 FrameLayout 祖先，不是日志已证明直接停靠 InputBox 包装层；已据此修正未提交的 issue 草稿和修复边界。截图、树、实际 SpeechController/TTS 回调及音轨摘要见 [K107 第 6 节](evidence/K107_ANDROID_TALKBACK.md#6-2026-12-07独立最小示例实测)。未改 NSH 或其固定版本、未提上游 issue；仅模拟器调试包复现，未修复，K107 TODO、K091 DOING，生产写入门禁不变。

## 2026-12-07：K091 iOS 剩余失败排查与测试修正

#19 留下的 4 条 iOS 失败均为测试侧问题：Detail 在途回复与 RejectedPage 是模拟器慢导致超时，UnlockState 与 GlobalSearch 分别假定了宽屏分栏和桌面 Tab 顺序。Detail 拆成两条，RejectedPage 单独设 90 s；宽屏与桌面 Tab 用例改 `openSized`，另加窄屏错误主密码和点按全局搜索两条 iOS 实跑用例，断言未放宽。iOS 51 条 = 35 实跑 + 15 跳过 + 1 失败（Detail 宽屏，模拟器不能改尺寸）；macOS 50 实跑 + 1 跳过；headless 72 条全过（51 TSX + 21 Rust）。iOS 硬件 Tab 写进输入框、点按后 Escape 在 native 与 headless 表现不同，两项记为未定开放项，待 K108 合入时归口登记；固定 NSH 与生产 KDBX 写门禁未动。见 [K091_APPLE §10](evidence/K091_APPLE.md#10-2026-12-07-ios-剩余-4-条失败排查与测试侧修正)。

## 2026-12-07：K008/K091 Apple 复核修正

按复核把 NSH 原生目标的视口/平台/lifecycle 注入改成可计数：`openSized` 与 `Lifecycle` 的原生不支持分支记录 `NSH_SKIP`，视口回退记录 `NSH_FALLBACK`；不再把提前 return 混算为实跑通过。K008 候选列表日志改为只记 `URL.host` 主机名。复跑 `python3.12 -B scripts/check.py` 5 组/63 项、Apple credential 单测 4/4、秘密扫描 517 文件 0 命中、K008 构建通过；NSH macOS `--foreground` 48 条运行器通过 = 47 实跑 + 1 跳过，iOS 48 条 = 30 实跑通过 + 13 跳过，另有 5 条实跑失败（清单见 K091_APPLE §9）。`--target` 48 与无目标 69 的差 21 是 Rust crate 20 lib + 1 host_revoke。K008 iOS 模拟器 AutoFill 仍以 `web-user-2` 实填通过；生产 KDBX 写门禁未动，无推送/PR，增量 bundle 供复核。

## PR #17：p10 附件归一表有效期

确认删除释放的附件编号会被新内容复用，旧归一表导致历史串内容，并可能漏报当前版本冲突。将表的构造移到删除阶段结束后，覆盖其全部使用点；新增两项先红后绿回归，同时核对内存与保存重开后的附件内容。九补丁 merge 25、API 16、oracle 8 项通过，官方 Sync 仍 13 同/1 差；未变输入沿用上一轮门禁，Dart 缺失与 worktree 缓存软链接限制保留，不报告全套新重跑或全绿。见 [K003_RUST_PATCH §17](evidence/K003_RUST_PATCH.md#17-pr-17p10-附件归一表有效期)。K003 DOING、K009 TODO，生产 merge/writer 门禁关闭，无新增依赖。

## PR #17：附件引用登记顺序

确认源独有条目复用附件后，删除旧持有者会释放池项，随后编号复用导致新条目读到错误文件。已增加当前/仅历史引用的先红后绿回归，导入时先登记存活引用；九补丁 merge 22 项、API 16 项、oracle 8 项通过，见 [K003_RUST_PATCH §15](evidence/K003_RUST_PATCH.md#15-pr-17附件引用登记顺序)。K003 DOING、K009 TODO、生产 merge/writer 门禁关闭不变。

第二条历史上限问题也属实：源独有条目未加入裁剪队列，新增先红后绿测试，覆盖空历史、条数/字节零上限和不限。现 merge 23/23、API 16/16、oracle 8/8；官方 Sync 仍 13 同/1 差；Rust Python 31、固定样本 8、native 20、宿主撤权 1、NSH 69 项均通过。额外全量 oracle 仍缺 Dart：189 项、1 error、4 项既有跳过，不报告全套绿色；详见 [§16](evidence/K003_RUST_PATCH.md#16-pr-17源独有条目历史上限与全套复跑)。无生产接入或新增依赖。

## 2026-12-06：K003 同时间历史去重与收敛修复

修复 09 的同时间历史每轮追加与方向相关顺序：统一按时间和内容排序、去重后再裁剪，新增重复、双向、上限和三副本四项先红后绿回归。merge 21/21、保留 API 16/16、oracle 8/8；官方 Sync 重跑仍为 13 同/1 差，但旧“仅多一版”登记已撤回，修复后才是稳定保留不同内容。完整结果见 [K003_RUST_PATCH §14](evidence/K003_RUST_PATCH.md#14-2026-12-06修复同时间历史重复与发散)。其余专项门禁通过；额外全量 oracle 仍缺 Dart，189 项、1 error、4 项既有跳过（reference helper 已可用，较前次少跳四项），未安装 Dart 或增加跳过，不能报告全套绿色。

仅记录不修：源附件池缺内容时附件名静默丢失；同时间各改当前版本时整次报错，生产前需用户侧策略。K003 仍 DOING、K009 仍 TODO；生产 merge/writer 门禁关闭，无新增依赖。

## 2026-12-06：K003 第九隔离合并补丁移植

从 main `2f508be` 先引入接手文档 `167323e`，再移植本地 `devin/1795347936-k003-merge-patch` 的 09-merge、`merge_fixed.rs` 与证据第 12 节。本轮原版 4 项、八补丁 5 项缺陷对照均保留，九补丁修复后 merge 17 项、原保留 API 16 项、独立 oracle 8 项通过；官方 Sync 投影 13 同/1 差。1k/10k 单次计时为 1/32 ms，不是预算门槛；Rust Python 31 项、官方固定样本 8 项、NSH 69 项、native lib 20 项及宿主撤权 1 项通过，统计有重叠不累加。

来源、历史失败和本轮结果分记 [K003_RUST_PATCH 第 12–13 节](evidence/K003_RUST_PATCH.md)、[K003](evidence/K003.md) 与 [K009](evidence/K009.md)。K003 保持 DOING，K009 保持 TODO；没有生产接入、writer 批准或新增依赖。复杂多副本、官方严格往返、移动/旧格式、真机/发行包与独立复核未补齐，生产 merge/writer 门禁仍关闭。

额外全量 oracle 运行 189 项，因环境缺 `dart` 在 `CandidateMinimalTest.setUpClass` 报错，另有 8 项既有 live helper 跳过，**不能报告全套绿色**。已核对不是已知 SDK 未加载 PATH；未安装工具、添加跳过或刷新样本，历史 250 项失败也保留。

## 2026-12-01：合成另存双回滚与已知限制

同样本 A/B 交错回滚时，仅在旧 receipt 的 `copy` 引用仍是现存文件时恢复该引用，否则删除当前自有 receipt；发布、恢复与副本删除共用同一进程内锁，receipt 格式不变。新增 A 发布→B 覆盖→A 回滚→B 回滚反例，以及旧引用为文件/缺失/目录的检查；不改变授权语义或开放生产写入。

已知限制：换库已成功、但 epoch 递增失败时，扩展的旧缓存在下次锁库之前仍然有效；这只影响合成库实验，本次未改相关代码。receipt 锁只在同一进程内生效，不提供跨进程提交或回滚协调；本次仅记录该限制，未扩展为跨进程锁。

## 2026-12-01：登记 K107 TalkBack 输入框双停靠

新增独立任务 [K107](evidence/K107_ANDROID_TALKBACK.md)，状态 TODO，依赖 NSH InputBox 语义映射。材料包含单个带名称输入框的最小复现候选、已实测树节点及截图/录音哈希、英文上游 issue 草稿（未提交）；最小片段尚未独立打包验证，不冒充新增实测。未修改 NSH、未向上游提交，焦点问题仍未修复，K091 继续保持 DOING，生产门禁不变。

## 2026-12-01：K091 Android 输入与无障碍增量，仍为 DOING

恢复唯一 `keex35` 后，activity/input_method 服务正常。使用预装 Gboard 中文拼音完成真实预编辑、候选提交及“合成”搜索；系统字号 2.0 下完成基础合成库解锁、搜索、读取/修改/重读、另存及导航，记录标题和按钮换行、键盘仍盖住底栏。预装 TalkBack/Google TTS 已录得关键控件实际朗读，并用模拟器硬件右/左划留存焦点序列，不以无障碍树或提示音计作朗读通过。

**焦点检查失败且尚未修复：** 用户名输入的有名称容器与内部原生编辑框出现两个连续停靠；不能用其余控件及“密码→验证→证件→金融→设置”顺序可达覆盖该问题。固定 NSH 的输入框语义映射需要进一步明确修复边界，本次未擅改上游源码/版本或删除名称来规避。仅文档提交，不宣称产品修复完成。逐项结论、复现命令、截图/录音摘要与哈希见 [K091_ANDROID 第 10 节](evidence/K091_ANDROID.md#10-中文组字大字体与-talkback-增量2026-12-01)。仅 Android API 35 x86_64 模拟器、调试密钥 APK；不计真机、ARM、发行包、完整读屏辅助流程或四端通过，生产 writer 和真实数据门禁仍关闭。

## K106：登记 Apple App Group 跨进程协调提交

将 [PR14 B3 跨进程整库覆盖风险](evidence/PR14_REVIEW.md#b3apple-跨进程整库覆盖风险升级未修复) 登记为独立任务 K106，状态 TODO。扩展注册通行密钥与主程序 KDF 实验从快照整份写回同一共享文件，缺版本检查，存在后写覆盖风险；本次只登记，未实施或动态复现。依赖 K009，并须先完成 macOS 双进程双向交错验证；生产写入门禁仍关闭，不阻塞当前合并。

## K009：writer 选型材料准备，仍未裁决

新增 [ADR-0009 提案](0009-rust-writer-selection.md) 与 [K009 证据索引](evidence/K009.md)，整理 keepass 0.15.3 原版/八补丁派生实验及 kdbx.dart 2.5.0 对照的固定来源、许可、维护缺口、支持矩阵、补丁成本和替换边界。引用原 12 组算法矩阵、官方往返 3 份/8 项但 strict_zero_diff=false、联合 merge 5 项与 preservation 16 项/独立 oracle 6 项等历史结果，不将反例通过计作 writer 获批，也不抹去历史全量失败。缺口按核心、质量、原生/Web、产品/许可和独立审查角色列出；未承诺人员或工期。

K009 按原“未列出即 TODO”规则保持 TODO，只在状态表显式登记材料准备。K003/K004/K007/K008 前置未齐；不批准任何 writer、不开放生产写入、不自动切回 Dart。本次 K009 提交仅文档，没有新增依赖、修改生产代码或重跑候选/性能矩阵；同分支此前审查修复的独立提交和平台边界另见下节。

## PR #14 本地后续：撤权交付与宿主打包审查

另存副本的 receipt 写后及最终返回前复查会话/宿主撤权，回滚保留原撤权码；receipt 同目录临时文件 sync_all 后 rename。Apple 重置先递增并保留 epoch；Android 请求提交时捕获撤权代数，熄屏锁库递增，开库完成与答复前复查。两份 Apple 宿主脚本拒绝删除无关非空目录，并从本次 Cargo JSON 获取真实可执行文件。native 17/17、宿主撤权 1/1、NSH headless 66/66、打包单元 6/6；Android JVM 取消 4、撤权 4、来源转交 13、填充目标 3。Apple Swift 编译、打包签名/运行、设备熄屏和视觉验证均未完成。Apple 两进程整库覆盖风险升级为设计任务，未修复。详见 [PR14_REVIEW](evidence/PR14_REVIEW.md) 的红例、命令及环境限制；不改变 K007/K008、writer、真实数据门槛。

## PR #13 本地后续：Apple 页面 URL 匹配

新增共享 Rust 页面 URL 专用入口及长度感知 C ABI；Apple `.URL` 的候选列表和取值复核均走新入口，`.domain` 与现有纯 origin 语义保持不变。页面原文先拒绝任意位置的原始空白、控制字符和反斜杠；百分号仅在 authority 中拒绝，path/query/fragment 允许百分号。authority 边界由既有 `https_host` 从原文 `https://` 后取到首个 `/`、`?` 或 `#`，不依赖解析后结果；复用既有 https/主机/端口/userinfo/IDN 策略，再提取来源匹配。路径、查询和片段不参与主机匹配。C ABI 保留 NUL 原文供 Rust 拒绝，旧 origin 入口尾部 NUL 行为未在本次扩大修改。

d26217b 后续单独调整百分号范围，先记录新接受用例修复前失败（2 通过、1 失败），保留其它拒绝用例并补编码主机/分隔符反例。a29f1b3 复跑默认 Rust 9/9、passkey 17/17、NSH 59/59、Android JVM 4+13+3、重建 APK 后 keex35 probe 30/30，三个系统服务设置恢复一致，不以旧头结果替代。

新增 Rust/ABI 红绿回归，d26217b 的默认 Rust 9/9、passkey 17/17、NSH 59/59、重建 APK 后 keex35 probe 30/30，不沿用旧 APK 结论。后续打包符号链接与副本撤权修复、红例摘要和仓库根复现命令见 [PR13_OUTPUT_REVIEW](evidence/PR13_OUTPUT_REVIEW.md)。Swift 编译和 e0f029f 的 iOS 模拟器回环访问均未验证，Rust 目标检查不能代替它们；K007/K008 仍 DOING，生产 writer 与真机/发行签名闸门不变。详见 [K007](evidence/K007.md) 与 [K008](evidence/K008.md)。

## 2026-11-29：金融与全资料提醒专项

现行一级导航将“银行”改为“金融”，内部 bank 标识不变。新增 [REMINDER_PLAN](REMINDER_PLAN.md)、K097–K105 和 [专项交互原型](design/zh-CN/reminders.html)，既有详情与设置增加专项入口。原型采用 Apple 风格、三种原创地域插图、明暗主题与减弱动效，使用内存合成规则；它不是此前 Atlas 全部页面的移植，也没有真正安排系统通知、邮件或 Webhook。K097–K105 均 TODO；不改变 writer、NSH、真实数据及现有实验状态。

本机浏览器 MCP 因启动 npx 失败不可用，现有项目未安装 Playwright；未安装新依赖。静态基线、JS 语法、依赖图检查与已有合成领域契约可复跑；实际桌面/手机渲染、读屏、系统通知和外部渠道投递仍待验证。详见专项计划的反例和 K099/K100/K105 验收。

更新：2026-11-22。每项任务的状态以 [TASKS.md](TASKS.md) 顶部状态表为准；本页说明做到哪、卡在哪，并保留各批工作的原始记录。

## 现在在哪

### K007：Android 模拟器解锁回归复测

排除自身 Autofill 目标、提前聚焦主密码框后，增加 probe 的 IME 就绪同步。候选首次复测第 9 轮遇到系统「应用无响应」，随后模拟器离线；没有足够证据归因。保持候选不变，在带宿主与来宾监测的单 `keex35` 上从头串行复测，通行密钥组 20 轮 `7/7`、完整组 10 轮 `30/30`，均未失败或中断。两类解锁失败与限制见 [K007 证据](evidence/K007.md)。K007 仍为 DOING，真机、发行签名、真实依赖方和安全复核未验收。

### 2026-11-29：K092 / K007 / K008 结果汇总

- **K092 保持 TODO：** K091 前置未齐，只汇总独立实验切片。[Windows](evidence/K092_WINDOWS.md) 为 Windows Server 2022 Standard 21H2 build 20348 / cloud-hypervisor 虚拟机，两种宿主均未签名；[Apple](evidence/K092_APPLE.md) 为 macOS 26.6.2 / Apple M4 Pro 虚拟机、Xcode 26.6，及 iPhone 17 / iOS 26.5 模拟器，应用包均 ad hoc 签名；[Android](evidence/K092_ANDROID.md) 为 Android 35 模拟器 debug 包。Windows/Apple 已对照默认与实验宿主、包内资源/空 grants 和原生事件直调 Rust 的最小撤权通路；Android 仍经 JS。直调只拒绝旧授权，不会立即清除已显示内容或解密内存，不等于正式 Swift/Kotlin 跨平台接口。
- **K092 的失败与 BLOCKED：** masked TSX 原始 trace 明文、macOS 调度中心不撤权/缩略图可见等问题不变；macOS 开发宿主自动测试仅 4/13，不以 headless 通过覆盖 9 项失败。Windows 睡眠/休眠需实体机或 S3/S4 虚拟机，RDP/口令解锁需专用测试账号及客户端，剪贴板历史/云同步需 Windows 10/11 及合成测试微软账号，桌面复制录屏/外接采集需 GPU 实体机及采集设备；发行签名/安装包需证书或签名服务授权。Apple iOS 真机需设备、开发者账号及签名材料，macOS 睡眠需实体 Mac 或可保证唤醒的虚拟机，发行签名/公证/Gatekeeper/资源完整性需 Developer ID 和公证凭据，VoiceOver 需自动化权限会话或人工听读。两端更新替换验证需测试签名根/密钥和本地源；正式撤权接口与 VaultSession 归属须决定并独立审查。安全输入、IME、系统剪贴板、快解锁等逐端验收仍未齐。
- **K007 保持 DOING：** [Android 证据](evidence/K007.md)来自 Android 35 x86_64 Google APIs 模拟器、debug 签名包、KDBX 4.1 合成库；系统界面 probe 30/30（自动填充 13、密码 10、通行密钥 7）。Rust 直调与 ES256 创建、持久化重开、合成依赖方验签不代表真机或真实网站。BLOCKED：Android 14+ 真机需设备；真实依赖方正反测试需 K048/K051 完成及测试网站/浏览器；发行包需签名钥匙；另需人工独立安全复核。KDF 预算、普通 App 来源/Digital Asset Links、包可见性/熄屏时序、冷启动/保存中断/低内存/多用户等仍未齐。
- **K008 保持 DOING：** [Apple 凭据扩展证据](evidence/K008.md)仅为 iPhone 17 / iOS 26.5 模拟器、Swift 6.3.3 / iOS SDK 26.5、ad hoc 签名，主程序/扩展分目标静态链接 Rust。已测密码正常路径、取消/错口令、终止主程序后扩展独立填充、App Group/Keychain 访问组。epoch 撤权只由宿主机改容器文件模拟；扩展没有自己的超时锁库。系统通行密钥全流程、来源/索引污染反例、Argon2id 64/256 MiB 预算、其余 entitlement 组合和 iOS 27.0 未测；AES-KDF 下约 36 MiB 占用不证明预算检查有效。BLOCKED：真机内存/数据保护/用户验证需设备、开发者账号、证书及描述文件；发行 entitlement 需登记 App ID/App Group 及配置；App Store entitlement 需提审；通行密钥 UV 需真机生物识别或设备密码；另需人工独立安全复核。
- BLOCKED 逐项解除条件统一列于 [TASKS](TASKS.md)。本次只重放本地证据与实验代码，不改 evidence 结论，不将模拟器/虚拟机、ad hoc/debug/未签名包、Linux 测试计作真机、发行、四端验收或 GN；生产 writer、merge 与真实资料闸门仍关闭。K003 的两个本地合并补丁只改隔离的 Rust preservation/merge 实验，未被 NSH/wasm_core 的八补丁构建引用，本次不带入；共享早期 NSH 祖先不等于功能依赖。

### 既有切片进展

- **K093 Web Chrome 切片：** Worker bridge 避开 NSH custom/getrandom wasm_js 直链冲突；完整 Web 组装与 Linux Chrome 156 headless 三样本分页/搜索/单字段编辑/下载、真实 receipt 和 oracle 5/5。错误口令/立即取消、旧句柄拒绝、锁库 Worker 归零及 CSP 事件 0 已测；favicon 404 保留。Firefox/Safari/移动 Web、读屏/IME/视觉、多标签、trap 重启、在途中途锁库未验证，Web 屏障返回 UNSUPPORTED_WEB。K093 为 DOING，K070/K071 前置未齐，Worker 不是秘密隔离边界，下载不是生产 writer；见 [K093](evidence/K093.md)。
- **K007 Android 自动填充与凭据提供服务合成实验：** Kotlin `AutofillService` 和 Android 14+ `CredentialProviderService` 直调共享 Rust 核心，在 Android 35 模拟器上经系统填充界面和系统凭据管理器界面实测 30/30（自动填充 13、密码 10、通行密钥 7）：锁库只给解锁入口、候选不带密码、选中后重新核对来源、同包名换钥匙重签和自报网页来源都拿不到条目；通行密钥合成样例（passkey-rs 0.5.0，ES256，只收白名单浏览器来源）能新建、保存后重开再签名，实验登录页验签通过，KeePassXC 能读回保存后的库。实测中更正了两件事：此前的合成库其实是 KDBX 3.1（现已改成 4.1 并全部重跑）；JNI 壳出错时会让进程崩溃（已修）。只是模拟器和 debug 包；依赖方不是真实网站，真机通行密钥未做，包可见性方案、熄屏广播时序、通行密钥备份标志待定，锁库收不回已交给系统的候选标题和用户名。K007 为 DOING，见 [K007](evidence/K007.md)。

- **K092 Android 模拟器切片：** NSH 默认宿主在 API 35 模拟器上进入最近任务不撤权（旧票据仍可读字段），任务卡片露出条目标题；清单带 `INTERNET` 且允许备份。实验宿主加 `FLAG_SECURE`、空 grants、无权限清单、禁备份和 `keex.revoke` 后，同一界面包对照撤权。撤权事件仍经 JS，Kotlin 直调 Rust 未做；开发宿主 13 项自动测试中 1 项因驱动不支持 `setLifecycle` 未验证。仅模拟器、debug 签名，K092 仍 TODO，见 [K092_ANDROID](evidence/K092_ANDROID.md)。

- **K092 独立准备：** Linux-headless 注入生命周期撤销 Rust 会话、确定性交付屏障、私有 MemoryClipboard 版本/到期策略已测；Rust 私有哨兵不进入原始 trace/普通 Storage/输出元数据。但 masked TSX 输入的原始 trace 已复现明文负控制，尚未解决。前置 K091 未完成，K092 仍 TODO，不能标 DONE；四端与签名未验收，见 [K092](evidence/K092.md)。

- **Linux 全量 Python 回归：** 生成器固定 gzip 头部 OS 字节后，原 11 项 Linux 失败剩 1 项（缺 Dart SDK，属 kdbx.dart 候选对照，不安装）。样本字节与样本摘要未改；清单来源登记的修订和守卫测试变更见 [K002_GZIP](evidence/K002_GZIP.md)，待独立复核与 macOS 复跑。K002 保持 REVIEW。

- **K003 合并持久化独立准备：** 已同步 K091 规模桥接基线；原版与八补丁联合 `_merge` 均复现“旧目的快照丢失、源附件未应用”，保存新副本/重开/再另存后由独立 oracle 确认。联合构建及原 16 项 API 测试通过，但合并会把追加历史倒序且写入文件。全量 Python 回归在本 Linux 环境未通过（缺 KeePassXC CLI、生成器环境/哈希差异），未刷新样本或豁免失败。K003 仍 DOING，生产合并/写入关闭，见 [K003](evidence/K003.md)。

- **K091 规模桥接：** 1k/10k 固定合成库已接入真实 TSX→Rust 分页/搜索/编辑新副本，三份输出交原 oracle；切库撤销旧 ticket，记录核心/桥接/渲染提交与可观察延迟。仅 Linux-headless，保持 DOING，不计四端，不解禁 writer；见 [K091](evidence/K091.md)。

- **阶段：P0 风险实验。** 仓库里只有方案、HTML 交互原型和合成测试工具；**还没有生产客户端或安全核心，NSH 尚未接入。**
- **当前路线：** [ADR-0008](0008-nsh-unified-clients.md) 已将 NSH + TSX / Rust 定为 Android/iOS/macOS/Windows 目标，Web 保留独立验收。K090 固定候选/权限/构建清单和 Linux 实跑已收尾；主任务状态见 TASKS，四原生端与浏览器验收尚未完成。K010 依赖 writer 裁决 K009 和迁移裁决 K094/GN，停止扩大 Flutter/ForUI 主 UI，保留旧实验证据。
- **写入闸门：关闭。** 两个候选写入库 keepass-rs 0.15.3、kdbx.dart 2.5.0 在同一批合成库上都没做到无损，见 [K003 证据](evidence/K003.md)。
- **K003 最新进展：** [隔离 Rust 补丁](evidence/K003_RUST_PATCH.md)已保留图标双字段、追加完整历史并补齐引用登记/重开重建；已修图标双字段、历史顺序、附件删除/替换的历史引用，按 KeePass/KeePassXC 的顺序先写条目后写子组，原 12 组算法矩阵往返已无差异；模型带不过去的 XML 现在拒绝保存，可能解错受保护值的文件拒绝打开；tracked 编辑按库里的上限裁剪历史，结果与 KeePassXC 对照一致；和 KeePassXC 轮流编辑时补丁库这边没有差异，文件头设置原样保留。本机能验证的保留问题告一段落。原候选保持不变。
- **K071 最新进展：** [浏览器存储实验](evidence/K071.md)在本机测过的范围内没有发现阻塞项：密文缓存只用 IndexedDB，磁盘写满和杀进程后旧版本都完好。授权后写回真实文件只能人点，还没测。
- **K072 最新进展：** [浏览器 WebDAV](evidence/K072.md) 能安全地条件提交，但只对实测通过的服务器成立：Apache 通过，WsgiDAV 既丢更新又会截断文件。OneDrive 没开始。
- **K070 最新进展：** [补丁版 keepass 的 WASM](evidence/K070.md) 在五个浏览器读改写通过独立核对；同一份 Rust 经一个 Dart 接口接到 FFI 和 Flutter Web 也走通了。kdbx.dart、kpasslib 进不了浏览器，ManyKee 分支会静默改密码。手机没测。
- **K004 最新进展：** [同一份 Rust 核心](evidence/K004.md)在 Android 真机上被 Flutter 主进程和不加载 Flutter 的 Kotlin 进程调用，都通过独立核对；结束核心进程不影响主程序。iOS 暂停。
- **K011 预实验：** 用 [forui 0.27.7 搭的合成数据页面](evidence/K011_FORUI.md)测了读屏、200% 大字、中文输入和 Web 严格 CSP。forui 有 7 处默认值要 keex 自己补，补上后都过了。Flutter 本身还有两个问题：Web 中文默认从谷歌下载字体，严格 CSP 下全成方块，自托管 97 片共 2.3 MiB 后正常；Web 开着读屏时打拼音会被提前处理。iOS 没测；该实验按 ADR-0008 保留作对照，现行 NSH 组件/输入/读屏需 K091/K093 重新验证，不再等待选择 ForUI 作为生产 UI。
- **真实数据：L0。** 只用公开合成数据，规则见 [REAL_DATA_RULES.md](REAL_DATA_RULES.md)。
- **测试与门禁：** Python 回归入口和数量见 [oracle 说明](../tests/kdbx_oracle/README.md)；提交前扫描完整暂存区，见 [扫描说明](../tests/secret_scan/README.md)。
- **云端接手：** [交接入口](../docs/CLOUD_HANDOFF.md)与[测试索引](../tests/README.md)已整理，`scripts/check.py` 提供无下载的标准库基线；当前推送因本机 Git 身份对目标仓库无写权限而受阻，远端已配置，未宣称发布成功。
- **下一步做什么** 见 [实施路线 §3](IMPLEMENTATION_PLAN.md)。

## 卡在哪

| 卡点 | 影响 | 怎么解除 |
| --- | --- | --- |
| 人工独立复核 | K001/K002/K068 停在 REVIEW；目前只有同型号模型复核，按 AGENTS.md 不能进 DONE | 由人复核协议兼容性、加密写入和权限结论 |
| 参考客户端与设备 | K002/K069 缺官方 KeePass、KeeAgent 和手机客户端来源；VT17 真机/扩展/浏览器资源覆盖不齐 | 按缺失客户端/平台补来源与测量；已有 Android K004 证据保留，不泛称所有设备都没有 |
| writer 裁决 | K009 尚需 Rust 补丁维护/许可、未知 XML、_merge 与旧格式策略；Dart 只作对照 | 收口既有反例与独立评审；UI 选型不解禁写入 |
| NSH 平台证据 | 只有上游资料与方案，尚无 keex 四原生端/Web 实验或签名证据 | 从 K090 固定版本/能力/资源清单开始，K091–K094 按 AC-NSH 逐端验证 |
| iOS 仍暂停 | 缺平台组件和可连真机；K008/K092 无证据将阻塞 GN | 保留既有暂停决定与资源缺口，不自动安装或宣称完成；具备执行条件后按原授权范围续接 |

## 历史记录

### 2026-11-21：K003 官方 KeePass 独立准备

固定 KeePass/KPScript 2.62 并核对官网 SHA-256，以 apt-get download + dpkg -x 用户级 Mono/Xvfb 跑通官方新建→补丁 Rust 编辑→官方重开再编辑；新增 3 份登记过的 L0 样本，不刷新旧 90 份。原 oracle 两腿各报两项根组三态 `Null`/`null` 表示差异，未放宽全局比较器；官方重开断言 nullable 语义不变，原始差异及自编辑控制单列，不能称严格零差异。原版 `_merge` 四项诊断复现空历史时旧快照缺失和附件不应用，并区分当前条目同时间冲突报错与历史同时间警告。详见 [K003 追加证据](evidence/K003.md)。

K003 保持 DOING；K002/K069 尚未 DONE。官方富功能/KeeAgent、手机客户端、补丁与合并联合验证及旧格式写回仍缺；写入闸门保持关闭，不代表四端、GN 或生产 writer 通过。

### 2026-11-21：K091 Linux-headless 纵向切片

NSH v0.6.1 的混合 Rust runner 链接原 wasm_core，TSX 只调用类型化分页摘要/单字段接口，已跑通固定 L0 样本解锁、编辑和新副本保存，原 oracle 严格核对预期历史与未修改语义。Rust 4 项、TSX 纵向 3 项及原导航/权限反例通过，取消与旧 epoch 拒绝留有输出；1k/10k 只记录核心分页/搜索计时，不冒称 UI 帧率。详见 [K091](evidence/K091.md)。

本机无 pkg-config/GTK 开发探测条件，选择不依赖 GTK 的专属 headless runner；没有安装全局依赖。四原生端、视觉、中文 IME/键盘/读屏均未运行，不计任一产品端通过；K091 保持 DOING，GN/writer 与真实数据门槛不变。当前 Rust 适配不是 K093 Web 实现，K090 Web 证据仍只对应其历史提交。

### 2026-11-21：K090 Linux 验证收尾

固定 CLI 构建、合成五导航 headless 与 network/openUrl 拒绝两项测试、wasm32 后端和 Web 静态打包通过；补用户级 clang/llvm-ar，移除无效 entry 配置并复验无告警。Web 打包要求仅 wasm-unsafe-eval 而非 unsafe-eval，浏览器 CSP 仍待 K093 实测。Linux 扫描依赖追加同版本官方 wheel 哈希，90 项回归及完整暂存扫描通过，仓库提交 hook 已启用，见 [K002_HOOKS](evidence/K002_HOOKS.md)。

K090 的固定输入、权限/可信交付方案和资源缺口交付完成，不等于 GN/writer。四原生端/视觉未运行；headless 中文底栏 16×17 测量留 K091，宿主 grants 与 NSH_APP_DIR 入口移除留 K091/K092，浏览器/CSP/Worker 留 K093。详细命令和实际输出见 [K090](evidence/K090.md)。

### 2026-11-21：K090 固定候选与权限准备

固定 NSH v0.6.1 完整提交，登记主 workspace 875 / GPUI workspace 1114 个 package 的版本和许可表达式，提供最小五导航合成 TSX、空 capabilities/grants 输入与拒绝反例。源码证实未配置 capabilities 保留 legacy 宽权限；stock 桌面 release 仍有 NSH_APP_DIR 入口，发行受控宿主需另验。四原生端与 Web 缺口见 [K090](evidence/K090.md)。

本批子代理按上游约束未 build/test NSH，CLI/wasm/反例待主会话执行，视觉未验证；Linux 秘密扫描依赖因 PyYAML wheel 哈希不符未能按锁安装，未绕过。K090 不标 DONE，原有 REVIEW、iOS 暂停、GN/writer 门槛保持。

以下按时间倒序保留各批原始记录，只统一了标题。其中的测试数量、任务状态和“未提交”“未初始化 Git”等描述都是当时的情况，现状以上两节为准。

### 2026-11-21：云端开发交接与仓库整理

精简 README，增加 `docs/CLOUD_HANDOFF.md`、`tests/README.md` 和 `scripts/check.py`，AGENTS 明确项目不依赖 GLD 或模型宿主。原有实验、合成样本、锁文件与设计稿保留原位，任务状态与安全门槛未改变，下一项仍是 K090。

本轮在 macOS / Python 3.12 的干净暂存树导出中，用 `python3 -I -S -B scripts/check.py` 验证通过：三组文档检查、96 项主任务与 24 项专项依赖无环、11 份设计原稿未改、63 项领域契约测试通过。导出不含原机依赖缓存或 SDK；没有执行 Linux、NSH 或原生平台验收。独立只读复核通过。

首次推送前核对：原有 367 个跟踪文件没有缓存/SDK/构建产物；102 个历史提交均符合 noreply 身份约定；673 个可达唯一 blob 中，571 个 UTF-8 blob 与提交消息未命中私人路径/标识规则。该定向检查不等于历史秘密格式或二进制内部审查；完整暂存区仍执行既有秘密扫描。

`origin` 已按用户要求配置为 `https://github.com/xwfe/xeek.git`；仓库为空且公开。SSH 认证失败；HTTPS 只读可访问，但本机既有身份的推送预检返回 403，当前 Git 凭据助手未找到目标账号的凭据。此处记录真实阻塞，不把配置远端或连接器可读写当成本地历史已经推送。

### 2026-11-21：NSH 路线并入现有计划

按用户确认新增 ADR-0008 和 K090–K096，更新主实施路线、任务依赖、设计交接、四端/Web 能力、安全模型与验收。macOS/Windows 资料客户端进入当前范围，桌面 SSH/浏览器扩展等增强仍后续。旧 Flutter/ForUI/Dart、Rust 补丁、移动/Web 实验及原任务状态保留。

本轮是计划与文档校验，不安装工具链、不运行 NSH、不接真实数据，不标记任何 NSH/生产任务完成。文档复核与验证结果见 [D07](evidence/D07.md)；K001/K002/K068 人工复核、iOS 暂停、writer 闸门和 L0 均不变。

### 2026-11-06：K011 forui 界面预实验

按用户要求评估 Flutter 社区组件库 forui 和 prism_ui。prism_ui 没进实验：5 天前才发布，GPL-3.0，进不了浏览器，也只有 iOS 风格。forui 0.27.7 搭了一个合成数据页面，五导航、1 万条列表、详情和设置页都有，在三处实测：28 项组件测试；Android 11 模拟器，用只读模式启动，不动原虚拟机；Chrome、Firefox、WebKit 的 JS 和 Wasm 两种编译。

forui 默认值有 7 处要补，补上后都过了：秘密框、日期框的读屏点击、48dp 点击区域、大字换行、字体、Material 来源、精确版本。Inter 字体 1.7 MiB 去不掉。Flutter 本身的两个问题：Web 中文字体被严格 CSP 拦下，自托管后正常；Web 读屏模式下打拼音会被提前处理，普通路径正常。iOS、TalkBack 和 VoiceOver 实听、真实中文输入法、真机性能都没测。详见 [K011 预实验证据](evidence/K011_FORUI.md)。没改 ADR，写入闸门不变。

### 2026-11-06：K003 编辑时间严格递增

顺着 ManyKee 的线索实测：补丁库同一秒内连续编辑时，历史和当前版本时间相同，经 KeePassXC 合并会丢中间版本（edit-1 没了）。补丁 08 让每次编辑的时间严格晚于被替换的版本。先红后绿，全量回归 oracle 191 项 + 领域 93 项通过。详见 [补丁证据 §11](evidence/K003_RUST_PATCH.md)。

### 2026-11-06：K004 移动端桥接（Android）

一份 Rust 核心加 WASM、C ABI、JNI、Dart FFI 四个薄壳。Pixel 9 Pro（Android 17）上，Kotlin 进程在主程序没开、没加载 Flutter 的情况下读改写合成库，Flutter 主进程走 Dart FFI 也一样，输出都通过独立 oracle 核对。Argon2id 64 MiB 约 110 毫秒、进程峰值 201 MiB；1 GiB 约 2.3 秒、峰值 1159 MiB；AES-KDF 100 万轮只要 16 毫秒。新增解锁前的 KDF 内存预算检查和 panic 防护。iOS 按要求暂停：缺 Xcode 的 iOS 26 组件和可连的 iPhone。详见 [K004 证据](evidence/K004.md)。这是预实验，不开放写入。

### 2026-10-31：K070 浏览器 KDBX 与 Flutter 联合方案

补丁版 keepass 编译成 WASM（gzip 后 359 KiB），在 Worker 里读全部 61 份样本，读改写结果和原生语义相同，KeePassXC 能打开。Argon2id 64 MiB 约 130 毫秒，AES-KDF 比原生慢约 23 倍；Argon2 内存上限不到 2 GiB，到 2 GiB 只崩 Worker。按用户要求调研了社区库：kdbx.dart、kpasslib 进不了浏览器；flutter_rust_bridge 的 Web 模式要跨源隔离；ManyKee 结构最接近，项目负责人同意后实测了它的 keepass-rs 分支：3.1/4.0 能写回、部分未知元素能保留，但同样会静默改密码，普通文件上还丢图标名称和空字段，不作 writer，只借鉴做法。实测走通的方案是一份 Rust 核心、一个 Dart 接口、原生 FFI 加 Web Worker，21 个用例和直接调 Rust 逐项相同。开放问题：官方 Safari 里 Flutter 页面反复重建 Worker 时停顿约 150 秒，原因没查清。详见 [K070 证据](evidence/K070.md)。这是预实验，不开放写入。

### 2026-10-31：K072 浏览器 WebDAV

能力探针加条件提交在五个浏览器上结果一致。Apache 2.4 通过；WsgiDAV 4.3.5 因 ETag 只到秒被判不安全，实测过期 If-Match 6/6 被覆盖，上传中断还会把文件截断。不安全的服务器只写随机名字的冲突副本，目标文件不动。最大的缺口是探针测不出“上传中断会截断”，K084 要决定是否在替换前先写备份。Nextcloud 镜像没拉下来，没测；全程本机明文，HTTPS 没测；OneDrive 没开始。详见 [K072 证据](evidence/K072.md)。这是预实验，不开放写入。

### 2026-10-30：K071 浏览器存储实验

Chrome、Edge、Firefox 与 WebKit 的 Playwright 版跑了全部场景，官方 Safari 27.0 跑了页面探针。密文缓存只用 IndexedDB，新版本、指针和条件检查在同一事务；两个写者抢提交无丢失，`kill -9` 8 轮无撕裂，磁盘写满后旧版本完好。定了几条规则：选中文件时立刻读完（Firefox 重读会悄悄拿到新内容）、离开页面就释放写锁并撤销会话、下载只能说“已交给浏览器”。修了 Firefox 写满后连接被强制关闭时的裸错误。授权后写回真实文件、官方 Firefox、真机还没测。详见 [K071 证据](evidence/K071.md)。依赖 K001/K068 仍在 REVIEW，这是预实验，不开放写入。

### 2026-10-30：K003 文件头设置

外层算法、压缩、KDF 参数、内层流算法和 PublicCustomData 都原样保留，种子、IV、盐每次保存都换新，没有发现缺陷，加了 7 项防回归测试。头部 Comment 字段保存后丢失，KeePassXC 也一样；未知头部字段拒绝打开。详见 [补丁证据 §10](evidence/K003_RUST_PATCH.md)。

### 2026-10-30：K003 与 KeePassXC 轮流编辑

补丁库和 KeePassXC 轮流改同一份文件（11 份输入，各 5 次编辑；另有 KeePassXC 建组、移动、删除、加删附件的结构变动），补丁库每一步全文比较，除目标条目外没有差异。过程中修了两个之前被样本掩盖的缺陷：上游给每个条目凭空写 `QualityCheck=True`；文件没写 `IsExpanded` 时读成折叠，而两个客户端默认展开。补丁累计 7 个、10 个文件、+591/-110 行，开销基本没有变化。只和 KeePassXC 2.8.0 跑过。详见 [补丁证据 §9](evidence/K003_RUST_PATCH.md)。K003 继续 DOING，写入闸门不变。

### 2026-10-30：K003 历史裁剪

上游不裁剪历史，HistoryMaxItems/HistoryMaxSize 不生效，直接给 `entry.history` 赋值还会把附件内容留在文件里并在遍历引用时 panic。06 补丁让 tracked 编辑裁剪这一个条目，引用和附件内容同步，另加调低上限后用的入口和清空入口。份数和大小的边界都与 KeePassXC 2.8.0 对照一致；只有两处不同，都是有意的：“最旧”按修改时间（KeePassXC 遇到最新在前的文件会删掉较新的版本），文件没写上限时不裁剪。自定义数据的大小差 KeePassXC 内存里多出的 42 字节。公开字段仍能直接赋值，接入产品时要封住。详见 [补丁证据 §8](evidence/K003_RUST_PATCH.md)。K003 继续 DOING，写入闸门不变。

### 2026-10-30：K003 未知内容

第五份隔离补丁在解析前扫描 XML：未知元素、属性可读不可存；未知内容带受保护值或文档顺序与解密顺序不一致时拒绝打开。修补前，后一种情况会静默把后面的受保护值解错并写回（40 次尝试全部如此）。61 份登记样本和 KeePassXC 2.8.0 现场样本都没有被误拦；未引用附件池项本来就保留。kdbx.dart 这一项更好：保留未知元素和属性。见 [补丁证据 §7](evidence/K003_RUST_PATCH.md)。

### 2026-10-30：K003 组与条目写出顺序

第四份隔离补丁让同一分组下先写条目、后写子组。核实 KeePassXC 2.7.12 源码、KeePass 2.x 模型和实际样本后确认：参考客户端都把子组和条目存成两个列表并先写条目，没有实现能表示任意交错，所以实施路线里“保留跨类型序列”的前提已更正。缺补丁时收紧后的两项期望失败，加上后通过；原 12 组算法矩阵按完整期望树比较不再有任何差异。见 [补丁证据 §6](evidence/K003_RUST_PATCH.md)。

### 2026-10-30：K003 附件生命周期补丁

新增第三份隔离补丁：删除或同名替换附件只去掉当前版本的引用，tracked 编辑开始时先把快照登记进历史，最后一个引用消失才删内容。4 项新 Rust 反例在缺这份补丁时全部失败（同名替换后读历史直接 panic），加上后全部通过；Python 专项与 257 项全量回归通过、无跳过。用登记过的 KeePassXC 样本覆盖共享和历史独占附件。“同一版本两个名称指向同一附件”和历史版本 add_attachment 未覆盖，见 [补丁证据 §5](evidence/K003_RUST_PATCH.md)。K003 仍 DOING，生产写入闸门关闭。

### 2026-10-27：K003 隔离 Rust 图标与历史补丁

固定 keepass 0.15.3，在校验后的临时源码副本应用两份补丁，沿用原 helper 和依赖锁，生成独立实验二进制。已验证图标双字段、历史追加及当前/历史引用；实际重开测试暴露的附件反向引用空集已修复。微型案例与原 12 组算法矩阵均按完整期望树比较，仅允许已知混排差异，见 [补丁证据](evidence/K003_RUST_PATCH.md)。

删除当前附件仍可能清掉历史引用并删除内容，已留明确 known_gap 反例；_merge、历史裁剪及其余生命周期未放行。下一切片先修删除/同名替换/共享附件，再处理混排。独立模型复核不代替人工门槛，K003 继续 DOING，L0 和生产写入闸门不变。

原候选源码、锁文件、固定样本、manifest 与 oracle 保持不变。用户要求的“避免过度兜底、界面文字只保留当前操作需要”已纳入 AGENTS.md，本批没有新增 UI。最终回归、门禁与小粒度提交由本批任务验收记录保存。

### 2026-10-27：K003 最小反例与修补边界

新增临时微型输入、真实双候选诊断及直接上游保存版本测试。输入绕过参考客户端的预先改写，覆盖空标准/自定义保护字段、当前/历史、CustomData 四个层级、图标双字段、混排和历史顺序；源码根因、独立只读复核、失败修正及复跑入口见 [K003_MINIMAL](evidence/K003_MINIMAL.md)。

实测修正两项旧结论：Rust 保留纯标准默认图标，标准 IconID 在与 CustomIconUUID 并存时才丢失；Dart 的空保护值及 CustomData 时间问题范围比旧大样本更广。Rust 原格式保存 3.1/4.0 返回 UnsupportedVersion 且不输出字节，并非自动升级。当前 KeePassXC 2.8.0 用于重开，旧 2.7.12 生成来源保留。

本批不新增持久密码库、不重写旧产物/清单、不改候选 helper 或锁文件。诊断测试通过不代表 writer 无损；K003 继续 DOING，人工与来源/设备门槛保留。下一切片为隔离的 Rust 保留补丁实验；最终回归与小粒度提交由本批任务验收记录保存。

### 2026-10-22：K003 双候选预实验与计划事实修正

K003 进入 DOING。K002/K069 剩余项（官方 KeePass、KeeAgent、手机参考客户端）需要 Mono/Windows 或 Android/iOS 设备，本机都没有，属资源阻塞；所以先做不依赖其结论的 K003 预实验。结论：**keepass-rs 0.15.3 与 kdbx.dart 2.5.0 都没达到无损**，写入闸门保持关闭。详见 [K003 证据](evidence/K003.md)。

- **kdbx.dart**：新增固定 2.5.0 的 Dart helper、生成器和 8 份合成输出。版本/算法保持、KDF 盐轮换、KeePassXC 可重开并再编辑；但丢空标准字段的保护标记、丢 4.1 的 Meta 元数据，不支持 Argon2id 和 3.1 外层 ChaCha20，GPL-3.0，同输入读+存 7.9–11.2 秒（keepass-rs 0.14–0.23 秒）。
- **keepass-rs**：源码确认只能保存 KDBX 4.1；本轮补上 12 份参考输出的 KeePassXC 再编辑，全部成功。
- **计划事实修正**：候选库许可/写入范围（ADR-0001、RESEARCH S03/S04）；子代理逐条查一手来源、主会话复核后修正 KeePassXC Passkey 别名与 BE/BS 默认值、iOS Passkey 索引必填字段、Android 指纹失效前提与 KeyInfo API、无障碍敏感 AUTO 规则、悬浮窗隐藏范围、OneDrive 带 If-Match 的最终提交路径、passkey-rs 只支持 ES256、Android Credential Transfer 现状（ADR-0002/0003/0004/0007、THREAT_MODEL、CAPABILITIES、M07）。
- **验证**：新增 18 项回归；全量入口 149 项 oracle + 93 项领域，共 242 项通过（其中 241 项一次全跑约 5 分钟，后加的 keepass-rs 再编辑项单独复跑通过）。两个生成器无操作核对通过，未重写产物。

依赖 kdbx 2.5.0 及 38 个传递依赖装在 `tests/dart_candidate/.pub-cache/`，未改全局环境。K001/K002/K068 仍 REVIEW、K069 仍 DOING；没有人工独立复核，没有真实数据。

Git：平台与协议事实修正单独提交为 `eac03f6`（只含本轮改动，门禁 0 命中）。K003 依赖此前一直未提交的 K002/K068/K069 改动，按用户决定先把那批改动原样提交为基线 `95d5b4c`：116 个文件，内容不改，原有登记已覆盖、门禁 0 命中，导出该 index 的快照上 224 项回归全部通过。基线里有 14 个文件末尾多一行空行，`upstream_kdbxweb/demo.key` 是上游原件的 CRLF 换行（哈希已登记），均保持原样；该提交说明误写成“16 个文件”，以此处为准。K003 随后单独提交，新增 8 份样本和 4 个文本文件的门禁登记（policy 现为 103 份文件、35 个文本例外版本）。

### 2026-10-19：本仓库提交前扫描接入

K002 的 pre-commit 实现已独立提交为 `493376d`，本仓库已显式安装；普通 `git commit` 会扫描本次完整 index，支持 `--only`、`-a` 和备用 index。安装/撤销保留既有配置与其他 hooks，遇到冲突拒绝覆盖。89 项扫描工具回归通过，其中 35 项新增 hook 用例包含真实 Git 提交；三类安装缺陷先复现再修复。详见 [K002_HOOKS](evidence/K002_HOOKS.md) 和[使用说明](../tests/secret_scan/README.md)。

K002 保持 REVIEW，既有其他任务状态不变；本轮不提升 L0 或生产 writer 门槛。CI 与其他生成提交的 Git 路径未接入。原有 100 条未提交改动保留，本轮只提交实现及对应文档增量；最终提交后的验证由任务验收会话记录。

### 2026-10-19：本地秘密与合成样本扫描

K002 开发扫描工具已交付：固定离线后端、完整暂存区与显式工作树扫描、按路径和完整 SHA-256 登记，以及受控错误输出。54 项测试通过；暂存区实测包含 37 份 KDBX，工作树实测包含 82 份，按实际在场文件分别计数。来源、三项失败复现及修复见 [K002_SECRETS](evidence/K002_SECRETS.md)。

实现拆为 `93632fb`（后端与固定依赖）和 `55e0a95`（Git 快照门禁与登记），本页和验收说明另作小提交；原有未提交改动保留。本轮不提升既有 REVIEW/DOING 状态，不开启生产 writer 或真实数据接入。扫描需主动执行，未自动安装 hook/CI；提交后验收结果由本轮任务记录保存。

### 2026-10-19：4.x 认证负载、资源反例与读取器修复

2026-10-19 继续 K002/K069。新增 278 个固定配方案例（8 正例、270 负例）与四份不压缩 KDBX，覆盖 4.0/4.1、AES/ChaCha20；此前 78 份留存字节保留。完整范围见 [K002_RESOURCES](evidence/K002_RESOURCES.md)。

- **实际修复**：gzip CRC/ISIZE/DEFLATE 与 XML base64 错误改为受控异常；重复内层保护流配置及非空结束字段明确拒绝，避免静默覆盖。拒绝歧义配置是 oracle 策略，未冒称完整规范强制。
- **验证到达**：除专测 HMAC 的反例外，最终头部和全部块认证均正确；分别核对目标层被调用和后续层未调用。八个安全正例由 KeePassXC 重新打开，完整 XML/附件相对源逐字核对。
- **回归与追溯**：26 项增量及 15 项旧 Rust 参考分项通过，无跳过；当前完整入口为 131 项 oracle + 93 项领域，共 224 项。旧 Rust 原生成哈希及 KDBX 保留，仅追加当前 reader 验证修订；完整回归、三套文档及三生成器无操作检查由任务 f26e346131e148b29624e5712db03028 验收会话记录。

本批复用现有 cryptography/Python/zlib，没有新增依赖或工具链。K001/K002/K068 保持 REVIEW，K069 保持 DOING，K003–K067、K070–K089 为 TODO。官方/移动参考客户端、其余参数、秘密扫描、设备/Web 资源、候选无损与人工门槛仍待完成；没有生产 writer、真实资料或 commit/push。

### 2026-10-19：Argon2d 与固定 Rust 参考库

2026-10-19 按用户使用成熟库加快开发的授权，复用现有工具链，增加项目内 argon2-cffi 25.1.0 / bindings 26.1.0，并固定 keepass = 0.15.3。K001/K002/K068 仍为 REVIEW，K069 为 DOING；K003–K067、K070–K089 保持 TODO。

- **算法与边界**：Argon2d v16/v19 向量通过；上游 4.0 / Argon2d / 外层 ChaCha20 原件现能完整解码。加入派生前资源预算、VariantDictionary 类型/长度/重复键及 XML 配置检查；Argon2d 非空 K/A 等未支持范围明确拒绝。
- **参考保存**：新增 12 份 KDBX 4.1，覆盖两类合成输入 × 三种 KDF × 两种外层密码。原字段/保护位、历史快照、全部附件内容及同 RP 凭据配对保留，KeePassXC 交叉读通过；根分组顺序、两个默认 IconID 移除和历史前插仍如实登记，全部 lossless_roundtrip=false。见 [K002_LIBRARIES](evidence/K002_LIBRARIES.md)。
- **验证**：新增 24 项边界 + 15 项参考保存/失败保护分项通过，9 项上游测试扩展后通过。当前入口为 105 项 oracle + 93 项领域，共 198 项；最终统一回归、三套文档、离线构建、格式和生成器无操作检查由本批任务 2aa485d1e10c40d1bb636c1126a7c369 的验收会话保存。

12 份新文件共 470330 字节，原有 66 份 KDBX 字节保留。生成源码与当前验证版本分别记录，生成前强制锁定离线构建；已有清单重跑不改写。Python 新依赖仅在项目测试目录，未安装新工具链或更改全局包。尚有官方 KeePass/KeeAgent/移动参考客户端、未覆盖参数、4.x 资源攻击、秘密扫描、设备/Web 预算与人工独立审查；K003 双候选和生产写入门槛未通过。

### 2026-10-19：多 Passkey、规模矩阵和公开算法原件

2026-10-19 按计划继续 K002/K069。新增 17 份 KeePassXC 2.7.12 合成库和 3 份固定上游公开原件，原 46 份样本及原两份清单保留。K001/K002/K068 为 REVIEW；K069 为 DOING；K003–K067、K070–K089 仍为 TODO。

- **同 RP 多 Passkey**：三格式各连续保存两次，39 个当前条目包含同 RP 的三个现代凭据；相同 user handle 下的两把独立密钥不会混为一条，私钥、保护标记、父关联和历史逐项保留。
- **1k/10k 规模**：四组小/大附件案例精确包含 1000/10000 个当前条目；10k 案例有 9200 条关系、400 条规则、800 条事件，编辑后历史 400 → 401。普通关系本块归属和全库动态 ID 唯一性含回收站。详情及本机资源原始记录见 [K069_MATRIX](evidence/K069_MATRIX.md)。
- **算法读取**：固定 kdbxweb 公开原件验证了 Argon2id + AES、3.1 外层 ChaCha20 + AES-KDF；Argon2d 文件由参考 CLI 打开，oracle 明确拒绝。原 writer/version 未证实，不算新增已知 writer 往返。见 [K002_ALGORITHMS](evidence/K002_ALGORITHMS.md)。
- **验证入口**：新增 27 项分项测试已通过，领域合计 93 项、oracle 合计 66 项，共 159 项。覆盖字段/历史/附件、错误凭据、内容损坏、清单失败及拒绝重跑。最终统一回归、文档静态校验和 diff 检查由本轮任务验收会话保存。

源码复核发现的测试局部性缺口和清理说明已修正。原始生成哈希保留，当前版本七案无操作重跑成功，没有重写样本。Python 10k 解码后加领域检查的新进程峰值约 327–350 MiB，仅为当前 Mac 合成记录；Flutter、Web、iOS 扩展及候选 writer 的预算没有通过。

继续处理 Argon2d/其它算法组合、有版本的多 writer、4.x 资源攻击、秘密扫描、设备实测和人工独立门槛，再按依赖进入 K003。现有工具链无需安装；本轮没有生产 writer、真实资料、commit 或 push。

### 2026-10-18–19：字段契约、比较器修复与领域合成库

2026-10-18–19 续接完成一批可审查的合成准备。K001/K002/K068 保持 REVIEW；K069 小库矩阵完成，因算法/来源/规模覆盖未齐继续 DOING。K003–K067、K070–K089 为 TODO，G0/GV0/GW0 不因测试规格通过而开放。

- **K068**：新增 13 类资料、62 个固定字段、11 种关系的机器字典与纯标准库检查器；覆盖金额来源原子组、日期精度/DST、关系槽冲突、未知数据、旧 Passkey 兼容。见 [字段契约](K068_FIELD_CONTRACT.md) / [K068 证据](evidence/K068.md)。
- **K002**：修复未知 XML、空字段扩展、混合文字/顺序、重复键路径和时间精度漏报，保留差异输出保护；原 37 份样本和原清单不变。见 [K002 增量](evidence/K002.md)。
- **K069**：新增三种 KDBX 格式各“导入/编辑1/编辑2”共九份库，24 条新资料覆盖所有类型。首次导入的参考客户端变异逐路径登记，后续两次单字段编辑没有改变其他原字段、旧历史和附件内容。见 [K069 证据](evidence/K069.md)。
- **验证**：75 项领域测试（63 契约 + 12 语料）与 57 项 K002 回归通过，共 132 项。独立源码复核问题已修正，人工门槛保留；文档静态检查与最终执行会话在本轮任务验收记录中登记。

现有 Cargo 1.98.0 已确认可运行，历史“无 cargo”不作为当前阻塞理由。本轮保留原有未提交文档，未安装依赖、接入真实资料、实现生产 writer 或提交/推送。下一步补 K002/K069 的算法、多来源和规模矩阵及人工复核，再按依赖进入 K003；生产 Flutter/Web、原生提供者、同步和通知仍未启动。

### 2026-10-16：个人数据保险柜与独立 Web 实施方案

按用户本轮要求，keex 在现有项目内扩展为个人数据保险柜：凭据、证件、金融账户、实体/虚拟卡、通信线路/SIM/eSIM/套餐、订阅与维护事项共用KDBX安全基础。Android/iOS保留；Web提升为当前独立验收路线；未来Rust原生桌面和小程序不随之启动。五导航不改，新增二级分类与全局资料/待办入口。

已落盘 [ADR-0006](0006-personal-data-vault.md)、[ADR-0007](0007-web-vault-client.md)、[领域规格](PERSONAL_VAULT_SPEC.md)、[专项实施计划](PERSONAL_VAULT_PLAN.md) 与 [16组研究来源](research/personal-vault-2026-10-16.md)。新增22项主任务K068–K089与18个VT验收场景；原有67项编号、M01–M24和U01–U08保留。同步更新项目契约、README、主路线、安全/能力/真实数据/验收文档，旧ADR-0005的Web后续安排明确标记为部分被取代。

**状态不冒进**：K001/K002仍为REVIEW，新安全增量不沿用历史审查批准；K003–K089全部TODO。D06完成的是研判、文档和规划静态检查，不是Flutter/Web、安全核心或新界面实现。新增字段编码、浏览器运行时、授权、保存和通知仍须按任务实测与独立复核。

本轮验证记录见 [evidence/D06.md](evidence/D06.md)。未安装工具链、连接真实账号、使用真实资料、实施自动金融/通信操作或创建git提交/推送；工作区保留本轮文档变更供审查。

已运行通用/iOS/保险柜三套文档静态校验与 `git diff --check`，均通过：89项主任务和24项专项任务唯一/无环，11个原始设计文件未变，新计划的22项任务/18个VT场景/16组PV来源完整。规划校验器另通过1个合法图与3个错误图反例自检；不将这些计作生产安全测试。

### 2026-10-16：范围收窄为移动端，K002 合成样本

**范围**：用户决定 keex 现在只做 iOS/Android，桌面端资料留给以后用 Rust 写的桌面应用。决定和影响记在 [ADR-0005](0005-mobile-first-scope.md)。具体改动：任务表里 11 个桌面任务标成“桌面”，K009/K055 不再依赖它们；验收、路线、能力矩阵、威胁模型同步收窄。威胁模型新增了“手机上的恶意 App”。桌面内容没有删，就地标注，并在 ADR-0005 里建了索引。

范围收窄的复核由同型号子 agent 只读完成，提了 5 条必须改，全部已改：

1. ADR-0001 还有三处把桌面和 SSH 代理写成当前目标。
2. 设置里的“代理配置”会让手机出现代理入口。
3. 拆表后有几处引用失效。
4. T4a 的承诺没有任务和验收承接。
5. K043 的验收等于要求手机签名。

对应提交是 `5beef5a`、`891d5e3`。建议项里采纳了这些：通知监听、仿冒解锁页、外部调起三个移动端攻击面；iOS 可选禁用第三方键盘；零散桌面句子的标注。没采纳的是“三种桌面标注统一成一种”，改为在 ADR-0005 里写明三种写法。交互原型里的“SSH 代理”已标“桌面功能”，这次没动原型。修正后没有再复核。

**K002**：交付了只读 KDBX 解码器和语义比较器（[tests/kdbx_oracle](../tests/kdbx_oracle/README.md)）、KeePassXC 2.7.12 生成的 3.1/4.0/4.1 黄金样本，以及从它们确定性变异出的损坏/攻击样本（[样本说明](../tests/fixtures/kdbx/README.md)）。没有装新依赖。样本数、测试结果和耗时只记在 [evidence/K002.md](evidence/K002.md)。

对后续影响最大的实测结果：KeePassXC 会丢数据（4.1 下分组和条目 CustomData 的时间被丢掉，4.x 附件全部被标成受保护）；在 KeePassXC 里删一条目，3.1 库就会升级到 4.1；KeePassXC 会照常打开尾部被加了数据的库和声称 4.2 的库，10 万层嵌套会让它崩溃。所以 K003 不能拿 KeePassXC 当裁判。

**没有做到的**：AC-KDBX 要求的 Argon2d、Argon2id、ChaCha20 外层加密都还没有样本。原因是 keepassxc-cli 不能选算法，而本机没有 KeePass/Mono，也没有 Argon2d 库。样本也还没有 KeePass、KeeAgent、移动端客户端写的版本。K003 需要 Rust 工具链和两个候选库，安装前得先征得同意。

K002 由同型号子 agent 只读复核，提了 6 条必须改和若干建议，全部已处理（`71df88b`、`7d8ed2c`、`6fa2133`、`76ed598`、`8efea07`）。问题和处理见 evidence/K002.md 的“复核”一节；复核报告原文没有存下来，修正后也没有再复核。按 AGENTS.md，范围收窄和 K002 都要人工独立复核后才能进 DONE。

### 2026-10-16：K001 威胁模型与首批提交

K001 从 TODO 进入 REVIEW。交付三份文档：[威胁模型](THREAT_MODEL.md)（9 类资产、14 类攻击者、锁库语义表、联网清单、隐私规则）、[能力状态与平台矩阵](CAPABILITIES.md)（六种状态及判定顺序、平台前提；当时是五端一张表，范围收窄后拆成移动端和未来桌面两张）、[真实数据使用规则](REAL_DATA_RULES.md)（L0–L3 分级、合成数据造法、泄露处理）。证据、两轮复核和未覆盖范围见 [evidence/K001.md](evidence/K001.md)。

顺带修正既有文档的错误：ACCEPTANCE、ADR-0001 §5 和设计说明把“头部/分块 HMAC”写成 KDBX 通用，实际 3.1 没有 HMAC；`.gitignore` 补上 OpenSSH 默认私钥名和 `.ppk`。

这是文档交付，没有代码、构建或真机测试。K001 进入 DONE 还需要人工独立复核；两轮复核都由同型号子 agent 完成，第二轮的修正没有再被复核。

Git：按用户要求开始提交。第一个 commit 把此前三轮的文档原样作为基线，之后每项改动单独提交；提交前用 `git checkout-index` 导出暂存内容跑 `verify.py`。提交身份是仓库级 `user.name=uxiew`，邮箱取自本机已有的全局配置（uxiew 的 GitHub noreply 地址）。没有改任何 git 配置，没有创建远端或推送。

### 2026-10-15：移动体验与 Git 初始化

已在项目根目录初始化本地Git，分支 `main`，仓库级 `user.name=uxiew`。没有更改全局身份、编造邮箱、执行提交或推送。新增 `.gitignore` 排除本机缓存、GLD状态、实际KDBX/密钥/签名材料等；不会全局忽略设计图、原始zip和锁文件。忽略规则不是安全扫描，后续合成库需显式审查放行。

补充 `design/BITWARDEN_MOBILE_REFERENCE.md`：8组官方资料、采纳边界及U01–U08生产验收；同步AGENTS、README和主路线。iOS合成原型新增范围搜索、收藏/分组、返回保留条件、模板选择、只读编辑、自定义字段说明、URI/再次验证与条目更多操作；修正显隐状态共享问题，现在只影响选中的字段。

新增31项DOM检查与原有60项分别在390×844、320×740通过（每视口91项）。最终控制台0错误/0警告；桌面1440视口的本轮切换调用被工具拦截，未把历史桌面结果算作新版本通过。没有像素级视觉复核或原生真机测试。浏览器页面已关闭，仅本次5178预览服务已停止；5173原有服务未被占用或终止。

验证摘要：`design/mobile-patterns-validation.json`。新测试脚本为 `design/zh-CN/tests/mobile-patterns-checks.js`。K001–K067、M01–M24和U01–U08生产任务仍为TODO；本轮没有Flutter/原生构建、真实密码库读写、联网账户或凭据操作。

### 2026-10-12：方案、中文原型与移动/同步调研

#### iOS、系统凭据、双云与高级 KDBX

完成Monica/Bitwarden iOS/Android选定源码及官方/社区资料调研，固定关键源码路径、commit或blob证据；新增ADR-0002/0003/0004、iOS设计规格及M01–M24专项子任务。iOS与Android同期进入设计/最小原生闭环，K041 OneDrive已提升到P3，主任务仍为67个且依赖无环。

新增交互入口 `adr/design/zh-CN/ios.html`，通用稿页脚和README均已链接。五tab、系统请求示意、WebDAV/OneDrive/文件提供者、冲突、高级字段、附件/历史、模拟系统版本边界均可预览。D03/D04完成的是资料/设计/原型，K与M实现任务仍全部TODO。

本轮执行：`node --check adr/design/zh-CN/ios.js`，`python3 adr/design/verify.py`，`python3 adr/design/verify_ios.py`；60项浏览器交互断言分别在1440×1000、390×844、320×740、844×390复跑通过，另检查真实鼠标点击底栏与Escape不跳过锁定。最终控制台0错误/0警告，浏览器及本机5173服务已停止。

首次浏览器检查发现三种系统凭据场景缺少渲染分派，已修复并重新加载页面、全量复测。没有掩盖最初失败。详细范围/命令见 [IOS_VALIDATION.md](design/IOS_VALIDATION.md)，机器可读摘要见 `adr/design/ios-validation-results.json`。

本轮没有运行Flutter/Swift/Kotlin构建、真实Face ID、系统自动填充、Passkey注册/认证、KDBX往返或云账号测试；没有安装SDK/依赖、初始化Git或创建提交。未完成像素级截图复核、原生Dynamic Type/读屏/真机测试。原型只加载本机静态资源，没有向外部服务发起请求、生成真实密钥或保存秘密。

以下“已执行验证”和截图限制保留**上一轮通用原型**记录，50项旧断言不计作本轮iOS新增测试。

#### 已完成

检查了原始五页 HTML 与 DESIGN.md；保留原始截图/HTML/压缩包。建立中文优先项目契约、五项导航设计说明、Flutter/KDBX架构、原生/SSH/同步安全边界、官方调研来源、阶段计划、67项实现/增强任务与验收标准。

中文交互原型已写入 `adr/design/zh-CN/`，支持五项导航、分类/收藏筛选、跨分类搜索、条目详情、演示秘密显隐、深浅主题、编辑/生成/保存流程说明和锁定演示。原型不读取密码库、不保存输入、不访问剪贴板或系统凭据服务。

#### 已执行验证

| 检查 | 实际结果 |
| --- | --- |
| `node --check adr/design/zh-CN/app.js` | exit 0，语法检查通过 |
| `python3 adr/design/verify.py` | exit 0；11个原始文件SHA-256未变；五导航顺序正确；17个本地链接可解析；67个任务唯一且依赖无环；无远程静态资源 |
| 桌面浏览器 1440×1000 | 25项断言通过：五页导航/内容、跨分类搜索/空结果、秘密显隐、编辑/生成器流程、深浅主题、锁定/解锁、无横向溢出、无外部资源 |
| 手机浏览器 390×844 | 14项断言通过：固定五导航、五页无横向溢出、Passkey/收藏筛选、详情开关、SSH详情和锁屏 |
| 小屏 320×740 / 平板 768×1024 | 各5页无横向溢出，平板为同序侧栏；共10项通过 |
| 键盘 Escape | 锁定演示不会被Escape跳过，1项通过 |
| 总计与控制台 | 50项浏览器断言通过；0 error、0 warning；不是50项生产安全测试 |
| 清理 | 本次浏览器页面已关闭；本机5173预览服务已停止，没有留下常驻开发服务 |

结果摘要见 `adr/design/validation-results.json`。浏览器通过本机GLD代理执行；只使用合成演示内容。尚未进行像素级截图复核、完整读屏、字体放大或真实移动设备测试。

#### 截图与工具限制

浏览器工具报告生成了 `keex-desktop-password.png` 和 `keex-mobile-password.png`，位于它自己的输出目录（本机浏览器缓存），**未复制进项目**。浏览器拒绝直接写入项目路径；`cp`不在GLD命令白名单；GLD图片读取限制在workspace内，拒绝读取该外部缓存。未更改这些权限，也未绕过限制。

因此 `adr/design/zh-CN/previews/` 目前仅有说明，不应声称其中已有PNG。可直接打开中文HTML预览完整修订；原始Stitch图片仍在原目录。设计原型和文档可交接，截图归档单独待处理。

#### 未完成

Flutter应用、安全核心、KDBX读写、SSH Agent、自动填充、Passkey、同步、备份、发布均未实现；K001–K067均TODO。当前目录未发现Git仓库，本次不初始化Git、不创建commit。

环境探针确认已有 `flutter` 和 `dart` 命令（`/opt/homebrew/bin/`），Node可用；本次没有安装任何SDK/依赖。没有Flutter应用源码，因此未执行Flutter构建或原生真机测试，不能归因为系统未装Flutter。

#### 下一步

按IMPLEMENTATION_PLAN首批任务，先做K001–K003及K007/K008；只有G0通过，才批准生产写入实现。不要将设计原型输入真实秘密。
