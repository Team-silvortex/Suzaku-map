# Android 构建与测试

[English source](../../../android/development.md) · 简体中文参考 · [开发手册](../development/README.md) · [手机试用](README.md)

## 构建试用包

在 Linux 上准备 JDK 17、Android SDK Platform 35、Build Tools 35.0.0、platform-tools、
NDK 28.0.13004108 和 Rust。设置 `JAVA_HOME` 和 `ANDROID_HOME`。
以下命令从仓库根目录开始，选用 ARM64 手机和 x86-64 模拟器两个目标。
只需要一个架构时，按[架构表](../../../android/development.md#build-on-linux)缩减目标。

```sh
export SUZAKU_ANDROID_ABIS=arm64-v8a,x86_64
rustup target add aarch64-linux-android x86_64-linux-android
cargo android-doctor
cd android
./gradlew --max-workers=2 :app:assembleOnline :app:assemblePreview
```

| 类型 | 输出目录（相对 `android/`） | 用途 |
| --- | --- | --- |
| Online | `app/build/outputs/apk/online/` | `.online` 个人试用，声明联网权限。补全与对话另行授权。 |
| Preview | `app/build/outputs/apk/preview/` | `.preview` 离线试用，移除联网权限。 |
| Debug | `app/build/outputs/apk/debug/` | 声明联网权限，供合成输入框和仪器测试使用，需要另行构建。 |

这组命令只构建。试用包使用本地开发签名，覆盖更新要保持应用 ID 和签名一致。
Gradle 的 `--offline` 只控制依赖下载。APK 的联网权限取决于构建类型。

只改 Kotlin 或 XML 时，Gradle 仍会让 Cargo 检查所选目标，可直接复用未变化的 Rust 库。
修改 Rust 模块、内嵌词典或离线包仍会触发原生构建。以后给 [Android 构建脚本](../../../build.rs)
增加读取的文件时，也要声明这些输入，验证修改后会重建。

## 按功能迭代

先看[各模块的职责](../development/architecture.md#键盘重建时谁保管状态)。要改某个文件时，
在 `android/` 下运行下面任一行，按当前改动或指定文件查询。工具只列出建议命令，
无需启动 Gradle、ADB 或模拟器。

```sh
python3 -B ../scripts/android-checks.py --changed
python3 -B ../scripts/android-checks.py WritingReturn.kt
python3 -B ../scripts/android-checks.py ImeRestartCases.kt
python3 -B ../scripts/android-checks.py ime_voice_drawer.xml
python3 -B ../scripts/android-checks.py InlineDraft.kt app/src/main/res/layout/writing_workspace.xml
```

`--changed` 只看 Git 在 `android/app/src` 下记录的改动，包括已暂存、未暂存和未被忽略的新文件。
如果删除、改名或冲突导致无法确定完整范围，先复核涉及的模块，再跑两套完整模拟器测试。
只看某个功能时，用唯一文件名或准确路径即可，无需 Git。

先看涉及的模块、直接契约和下游影响，再按清单复测。工具逐个文件查询
[功能张量](../functional-network.md)，合并各专项的测试。某个文件只有 Android 总表，
或键盘测试只有整类映射时，会列出两套完整模拟器命令。重名、缺失或未映射会报错。
源码摘要变化时依然列出原有范围，并以失败状态退出，方便复核变更。局部复测后仍需完整验收。

指定 `WritingTarget.kt` 会在两台模拟器上检查长文和写回。320 dp 的模拟器使用双倍字号，核对「核稿」和「再写入」能否看清。定向检查只在包含系统明暗切换用例时给 Android 10 加 `--night-mode`。用例总数按名称去重。

[重建输入连接](../../history/2026-12/android-composition.md#when-the-caret-stays-put-through-a-turn)也要看两端。Android 10 保留原文，从新拼写开始。Android 15 能核实原拼写就可以接着改，组字范围变化时不能恢复旧拼写。即使与主题或写作检查合并，计划也会在两端保留 `--group restart`。其他组也包含重启场景，仍需完整回归。

改动候选宽度时，先检查窄屏上手指按住与直接点击的行为。例如 `SmartChoiceLayout.kt` 会在双倍字号下同时选中 `candidate` 和 `overlap`。如果同时改了公共视图，两套完整计划之外还会单列一次窄屏检查，只跑涉及的候选和写作组。见[清单与执行结果的区别](../../history/2026-12/android-composition.md#catching-a-broken-test-plan-before-a-guest-starts)。

移动文件或重命名测试类后，在 `android/` 运行 `python3 -B ../scripts/test-functional-tensor.py`。
它直接读取源码，检查计划里的 JVM 类名和设备测试入口，无需 Android SDK。
实际编译和执行结果仍需由 Gradle 和模拟器验证。

也可以用 `--list` 查看测试名，手动选择。运行模拟器前重建应用和测试两个 APK。

```sh
python3 -B ../scripts/android-emulator.py --list --group language --group writing
./gradlew :app:testDebugUnitTest --tests '*SuzakuNativeCandidatesTest' --tests '*CandidateSizingTest'
SUZAKU_ANDROID_ABIS=x86_64 ./gradlew :app:assembleDebug :app:assembleDebugAndroidTest
python3 -B ../scripts/android-emulator.py --api 35 --group language --group writing
python3 -B ../scripts/android-emulator.py --api 35 --focus retiredToolButtons --repeat 3
python3 -B ../scripts/android-emulator.py --api 35 --app-locale zh-CN --font-scale 2.0 \
  --focus choosingLanguagesNeverMoves --focus slidingBackCancelsTheHide --save-frames
```

`--help` 列出组名。`--focus` 按类名和方法名的一部分匹配，忽略大小写。
多个筛选取并集，任一条件无匹配就报错。选中 `appearance` 时要用 `--api 29 --night-mode`。
`--repeat` 在同一个临时模拟器上每轮启动新的测试进程，首次失败就停。完整验收仍要另跑下方两项。
若 adb 中断或超时，运行器只从完整事件中提取已知用例名，提示首个失败和中断时尚未结束的用例。
即使设备已打印成功字样，中断仍算失败。

最后一条命令让调试包绘制初始键盘、第二页候选、语言菜单和滑动收起过程。只收集
[`captureKeyboard`](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestSession.kt)
上报的键盘图，不截取设备屏幕。默认不留图。传入 `--save-frames` 后会核对尺寸和指定字号，
全部通过后才保留 `target/keyboard-frames-Suzaku*/pass-*/` 中的 PNG 和 `frames.txt`。
没有上报画面、名称重复或任一轮失败时停止导出。API 35 可通过 `--app-locale`
为调试包指定 `en` 或 `zh-CN`，不改变系统语言。

新增场景时，在对应的 `Ime*Cases.kt` 中写 `internal fun ImeTestSession.example()`，
再给 [SuzakuImeTest](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt)
添加同名入口 `@Test fun example() = ime.example()`。运行器会核对源文件、入口和实际回报的名称。
[英文索引](../../../android/development.md#work-on-one-keyboard-feature)列出各功能优先运行的测试组。
也可以在仓库根目录用 [`--impact` 查文件关联的测试](../functional-network.md#查询与维护)。

测试额外打开的页面用 [`finishTestWindows`](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/TestActivityWindows.kt)
收尾，按子页、父页的顺序传入。它会等待旧窗口移除和焦点转移，只核对窗口标识与焦点。
需要验证返回键或切换输入框时，仍在场景内执行真实操作。

切框时用 `ImeTestSession.focus` 核对输入法当前连接、包名和输入框 ID。
跨应用测试可为不同输入框分别设置「完成」「下一项」「搜索」，等对应按键出现。
按屏幕坐标点按前还要等键盘窗口停止移动。同一布局收起再展开时，
[动画结束后第一次读到的位置](../../history/2026-12/android-iteration.md#screen-taps-after-returning-to-the-keyboard)
仍可能在屏幕外。先核对按键回到原位，再点按并在接收端核对文字、选区和组字范围。
点按返回成功也有可能没写进去，不能向新输入框补发按键。

同一测试进程的画面名称必须唯一。共用辅助函数时，给不同路径分配不同前缀，
如[语音修改设置的两条路径](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeSettingsCases.kt)。
用 `--save-frames` 一起验，才能发现互相覆盖。

[长文和助手](../../../android/app/src/main/java/dev/suzaku/android/ime/InlineDraft.kt)
共用按键处理，回车只在多行写作区加换行。它们的按键不能直接写进应用输入框。
[从长文返回](../../../android/app/src/main/java/dev/suzaku/android/ime/WritingReturn.kt)时，
只换语言就只保留语言组合。助手面板、输入连接、原来的候选页和返回预览一起失效。
迟到的结果只能更新仍有效的原会话。

候选显示由[候选栏](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateRow.kt)负责。
状态提示单独排版，不复用可点击的词。改动宽度时一起跑
`--group candidate --group overlap --font-scale 2.0`，分别验证手指按压和无触摸点击。
两种操作都要在选用前确认能看清完整词句。参见[测量记录](../../history/2026-12/android-iteration.md#candidate-width-and-activation)。
[原生候选适配层](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuNativeCandidates.kt)
只在准备成功后领取一次结果。原生库拒绝选择时就停止。只有缺少新版提交接口时，
才重新核对整页并走旧版流程。JVM 可测调用顺序，真实 JNI 和输入框写入仍由模拟器验证。

[多行候选](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateGrid.kt)在原键盘区域内展开。
浏览时只读两页。点选后由输入法服务重新核对输入框、候选来源、原页码和序号。
[拼音分段](../../../android/app/src/main/java/dev/suzaku/android/ime/PinyinParts.kt)由[读音校验](../../../src/languages/chinese/segments.rs)确定，
不占用原生候选序号。选中前半段后只更新一次组字区，立即撤销和展开不会追加模型请求。
相关测试组为 `candidategrid`、`candidate`、`overlap` 和 `smartsession`。详见[模拟器验收记录](../../history/2026-12/android-expanded-candidates.md)。

[混合候选](../../../android/app/src/main/java/dev/suzaku/android/ime/HybridCandidates.kt)先核对输入框、语言、拼写和已选前缀。
展开后保留各自的候选序号和可编辑分段。触摸期间只推迟换词，过期请求仍立即失效，回车只认按下时的候选。
用 `--focus hybrid` 运行[输入回放](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHybridCases.kt)
和[独立的设置检查](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ByokFlowTest.kt)，无需真实模型。

[短窗口附加检查](../../history/2026-12/in-flight-edits.md#short-input-windows)只缩短临时模拟器的显示高度，保留镜像、宽度和像素密度。
打开数字行后核对空格键，改档后核对指令提示，再从语言指令切回手写板。点得到控件也要看它是否完整露出。
从帮助返回后，还要在同一屏幕坐标系里确认光标所在行的下沿没有越过键盘顶端。
即使键盘挡住了这一整行，输入框自己也可能报告可见。

```sh
python3 -B ../scripts/android-emulator.py --api 29 --short-window --font-scale 2.0 \
  --focus commandsWithANumberRow --focus commandStripRetires --focus assistantCommandsAndHandwriting
python3 -B ../scripts/android-emulator.py --api 35 --short-window --app-locale zh-CN --font-scale 2.0 \
  --focus commandsWithANumberRow --focus commandStripRetires --focus assistantCommandsAndHandwriting
```

以上分辨率分别为 320 × 520 和 1080 × 1260 像素。`--short-window` 需要配合 `--focus` 或 `--group` 使用，两个标准尺寸仍要单独完成整轮检查。

改候选栏或展开列表时，可以先把[听写中换组、短拉和长句换行](../../history/2026-12/keyboard-readback.md#pulling-on-a-word-without-opening-a-list)放在同一轮。
先看清单。当前共 7 项，覆盖误选、主动展开、听写和中英日长句。重新构建两个 Debug 包后，
在同一个终端里逐台运行。检查日文第二行是否完整，再看取消混排长句后是否保留 `ni`。
这组定向检查不会替代两个标准尺寸的完整回归。

```sh
suzaku_review_suggestions() {
  python3 -B ../scripts/android-emulator.py --short-window --font-scale 2.0 \
    --focus aShortPullCannotChoose --focus browsingWordsDuringDictation \
    --focus pullingASingleModelWord --focus candidateGridKeepsShortPulls \
    --focus candidateGridKeepsJapaneseRank --focus candidateGridReviews "$@"
}
suzaku_review_suggestions --list
suzaku_review_suggestions --api 29 --save-frames
suzaku_review_suggestions --api 35 --app-locale zh-CN --save-frames
```

用 `--group hybridlead` 单独核对[两个来源的同名首选](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHybridLeadCases.kt)。
宽屏要读到轮盘组的数量。窄屏要保留完整可选的词。横向浏览时调窄 AI 栏，回到开头再核对可选的首词。
这项试验只改变控件宽度，真实转屏另验。

排查[分段恢复、停止等待和双手交替点按](../../history/2026-12/android-hybrid.md#keeping-a-partial-choice-when-the-keyboard-changes)时，
也要覆盖本地和纯 AI 模式。先关闭画面采集跑一次。为了检查布局而额外绘制键盘，可能掩盖新旧按钮交替时的误触。

```sh
python3 -B ../scripts/android-emulator.py --api 29 --focus hybrid \
  --focus pinyinHandoff --focus aiStop --focus releasingAnOldWord
```

Android 通过 `for_touch_keyboard` 启用英文键位纠错和[本地拼音换位](../../../src/languages/chinese/whole.rs)。
普通输入框只剩原拼写时，才对 5–32 个小写字母尝试一次相邻换位。完整读音必须有多个音节，
每个音节对应一个汉字。需要分隔符、同音多解或多处换位都能命中时跳过。
原拼写保留在第一项。仅转换模式、AI 候选栏和词库预览不加纠错项。

若第二项按单词边界续写多词草稿，[候选栏](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidates.kt)
可以只显示新增部分。测量两个完整标签后再省略，槽位与原文不变。点缩写先预览。
用 `aSharedEnglishOpeningRevealsTheEndingBeforeReview` 复查常规和大字号。

## 隔离验证

改动共享键盘逻辑时，在 `android/` 运行[完整的三种构建、JVM 测试与 lint](../../../android/development.md#check-both-trial-variants)，
同时生成 Debug 应用和测试 APK。涉及 Rust 或 JNI 时从仓库根目录做
[Android 目标 Clippy](../../../android/development.md#check-android-specific-rust-code)。

Linux 主机有 KVM 和对应的 x86-64 镜像时，在 `android/` 依次运行下面两项。
API 35 使用 `google_apis_playstore`，API 29 使用 `google_apis`。

```sh
python3 -B ../scripts/android-emulator.py --api 35
python3 -B ../scripts/android-emulator.py --api 29 --night-mode
```

[运行器](../../../scripts/android-emulator.py)创建独立设备，只在临时设备中安装 Debug 和测试包、切换输入法。
第二条单独覆盖系统明暗切换。未带该参数的跳过项要如实记录。预留临时磁盘空间，
包括 `/tmp`。模拟器结果、真机体验和真实服务调用各自记录。

需要取消时，给运行器发一次 `SIGTERM`，等它停掉临时模拟器并清理目录。命令以 143 退出，
本轮不算通过。子进程回收后，运行器最多等两秒，确认 ADB 移除了对应的设备条目。
运行器不会主动断开设备。启动时已有同名设备，即使是 `offline` 也会停止。
`SIGKILL` 强制结束可能留下文件，清理前要确认对应的模拟器已经停止。

在任一命令后加 `--font-scale 2.0`，可在 200% 字号下复跑全套测试，也可以选 `1.3` 或 `1.5`。
运行器先在临时设备里核对字号，再安装两个 APK。省略该选项时不改字号。
用例和时限都保持不变。运行器还会逐项匹配类名、方法名和序号，避免重复结果掩盖漏测。

[双指测试](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/TwoThumbStroke.kt)让两根手指交错按键，
按抬手顺序核对结果。全宽、左手和右手布局都要保留原稿，按键之间不等待重绘。
选词和按字母要分两种松手顺序。先松「你好」再松 H 时，核对 `h` 的组字区间为 2–3，
再打 `ao` 选「好」。只有文字匹配仍可能丢失下划线。应用提供候选时还要核对接收的记录 ID 和次数。

[手写选词](../../history/2026-12/in-flight-edits.md#which-handwriting-choice-will-go-into-the-draft)分别测助手里按住填入再换词，以及普通输入框内快速点到滚动栏边缘的词。
既要检查当前高亮的词，也要读回对应草稿中实际出现的词。

[连续改字](../../history/2026-12/android-ergonomics.md#punctuation-and-immediate-corrections)还要交替按标点、空格和 H，
或用退格删掉字母、表情、正向和反向选区后立即打 H。再按 I，核对 `hi` 仍属于同一段拼写。
另用 `x🌍` 连按两次退格，运行 `individualLateBackspaceReportsCannotDetachTheFirstLetter`，
在 H 松开后逐次回报两次光标变化。同进程的编辑器可能合并通知，掩盖新词被拆开的问题。
再用 [`backspaceBetweenTaps`](../../history/2026-12/android-ergonomics.md#two-fast-backspaces)
核对第二次按住时的行为。上次删除的回报应保留本次按键，再移动一次光标则必须取消，
即使两次移动的方向和距离都相同。

多行测试修改输入类型时，系统可能先建一条临时连接。测试在 `privateImeOptions` 中标识本轮
明确请求的连接，确认后才按键。在临时模拟器上给
`aPlainLineBreakAfterTheOtherThumbsSpaceStillFollowsReleaseOrder` 加 `-e lineBreakTrials 60`，
每轮都应在原输入框追加一个空格和一个换行。

在 320 dp 宽和 1080 × 2400 像素（420 dpi）的模拟器上把字号调到 200%。
保留来源切换键，在本地中文模式输入 `ni`，确认两页首选「你」「你们」都能完整显示。
短 AI 转换完整显示时点一次即可采用，被截断时先看全文。检查服务地址和触发方式，
滚动查看长地址时，取消和确认按钮应留在原位。

在 280 dp 窄窗、130% 字号下，用混合模式回放 `mingtianxiawuqu`。
AI 首选旁的「明天」「明天下午」都应完整显示。点**更多**后，**展开全部候选**至少要有
48 dp 见方的点按区域。助手和字母键应留在原位，模式按钮仍可点按，展开后候选再接替字母键。
320 dp 下也要核对来源切换键的位置。280 dp 下单手布局键暂用它的位置，收起工具后应恢复。
切到本地模式，输入 `ni`，点**更多**后直接按 **h**，确认拼写变为 `nih`，候选栏重新出现。

[窗口测试](../../history/2026-12/android-ergonomics.md#screen-coordinates-and-moving-keys)另外核对收起后点原输入框、
回到第二页并继续拼写的过程。给 `windowTouchesCanHideTapTheFieldAndContinueTheSecondPage`
加上测试参数 `-e routeTrials 12` 可在同一次测试中重复 12 轮。每轮之间点两次退格，
默认还会重建输入连接。再加 `-e routeEditor continuous` 可在同一连接里对照。

遇到[应用自带候选](../../history/2026-12/android-ergonomics.md#suggestions-supplied-by-an-editor)，
按住一项，在松手前移动光标或用另一根手指打字，确认应用没有收到旧选项。
再让应用从 `afterTextChanged` 提前送达新候选，检查光标回执之后仍然可以点选，
并核对编辑器只收到一次对应的 `CompletionInfo`。

长按地球键打开系统选择器后取消，分别检查原框和文字相同的另一个框。
[回切记录](../../history/2026-12/android-ergonomics.md#returning-to-another-keyboard)
区分直接切回、手动选择和取消返回。对应用自己提供的候选，按住时用另一根手指输入，
再移动光标单测一次。替换为同名选项后，只有最新一次选中的编号可以送到应用。

从[键盘首次开启 AI 补全](smart-mode.md#从键盘开启)时，先存一个测试服务，保留补全和对话关闭。
确认星标可见，按返回仍能继续输入，更换服务后旧确认失效。开启后只能点按发送已有拼写，
新一段才按设置触发。另测**试 AI**切到独立试用框，原本地文字留在原处。

## 定位问题

| 现象 | 从这里追踪 |
| --- | --- |
| 选错页、重复上屏、焦点改变后仍有动作 | [离线编辑器、JNI 和输入连接](../../../android/development.md#input-boundaries) |
| 语音和助手入口、转写没有插入、旧识别结果 | [K50 与模拟器记录](../../history/2026-12/android-voice-entry.md) |
| 换布局后按住的键仍在生效 | [按键、视图和当前输入框](../../../android/development.md#view-and-editor-ownership) |
| 切换来源后旧结果出现 | [定时与请求](../../../android/app/src/main/java/dev/suzaku/android/ime/SmartCompletions.kt) · [请求与授权](../../../android/app/src/main/java/dev/suzaku/android/ime/SmartRequests.kt) |
| 助手回复越过编辑或停止操作 | [会话、授权、执行和结果确认](../../../android/development.md#mobile-chat-lifetime) |
| 设置提议与实际保存不一致 | [移动端操作校验](../../../src/assistant/mobile.rs) · [手机端卡片](../../../android/app/src/main/java/dev/suzaku/android/ime/KeyboardChange.kt) |

CLI 的 `--target keyboard` 只在本机预览，不能接管已连手机。
[示例与约束](../development/leselang-integration.md#操作目录与目标)说明两端共用的设置类型。
可复核[历次试用](../../history/2026-12/android-trials.md)与 [0.12.6 源码验证](../../history/2026-12/release-0.12.6.md)。
