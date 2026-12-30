# 构建与测试

[English source](../../development/testing.md) · 简体中文参考 · [开发手册](README.md)

以下 Linux 与 Rust 命令从仓库根目录运行。默认隔离测试不注册个人输入法，不切换桌面引擎，也不需要模型账号。
Android 试用包、JNI 和模拟器另见[手机构建与测试](../android/development.md)。

## 环境与构建

[CI 工作流](../../../.github/workflows/ci.yml)使用 Rust 1.95.0、Ubuntu 24.04 和已提交的 `Cargo.lock`。
Linux 全功能构建需要 C 编译器、`pkg-config`、IBus/GLib、X11、xkbcommon、Wayland/EGL/Vulkan 开发依赖。
图形和应用回归还需要 D-Bus、Xvfb、CJK 字体、Python GI、GTK、Qt 及工作流列出的测试程序。
以工作流的依赖清单为准。因缺少依赖而跳过的检查不能计为通过。

```sh
cargo build --locked --all-features --bin panel --bin linux_ime_host --bin linux_ime_probe --bin suzaku_tool
```

仅使用离线 CLI 或共享库时可省去渲染依赖。

```sh
cargo build --locked --no-default-features --bin suzaku_tool --bin macos_ime_host
```

Linux 只构建 `macos_ime_host` 骨架，原生链接和输入需在 macOS 上验证。
为节省空间，开发与测试配置将调试信息设为 0 并关闭增量构建。资源有限时用 `-j 2`，不要同时运行多个完整构建。
依赖已全部缓存时可加 `--offline`。下载依赖与运行模型是两项独立操作。

## Rust 必须项

```sh
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features -- --test-threads=1
```

完整特性检查之外，还需运行独立的无 GPU 门禁。

```sh
cargo clippy --locked --no-default-features --all-targets -- -D warnings
cargo test --locked --no-default-features --lib --bin suzaku_tool --bin macos_ime_host --test leselang_worker -- --test-threads=1
```

部分 FFI 测试共享进程状态，完整套件须单线程运行。记录原退出码、失败和忽略项，局部重试单列，不能合并算作完整通过。
默认忽略的 native/UI 项只能通过下方隔离入口另验，禁止给整个套件加 `--ignored`。
桌面验收须使用全功能构建。精简特性的编译结果不能作为原生验收依据。
词库小范围回归见[词库维护](lexicons.md)，跨模块改动或版本准备仍需完整套件。

### 快速核对候选窗口缩放

依赖已缓存时可离线运行以下三项，无需打开桌面窗口。这里只检查布局，验收仍需完整 Rust 回归。

```sh
cargo test --locked --offline --all-features --lib -- --exact --test-threads=1 \
  ime::gpu::candidate_list::tests::middle_source_survives_regrouping_until_the_next_user_scroll \
  ime::gpu::scene_basics::bottom_dock_tests::a_full_native_page_can_reuse_the_last_single_row_viewport \
  ime::gpu::scene_basics::bottom_dock_tests::a_compressed_native_row_cannot_steal_a_click_without_room_for_its_label
```

预期通过 3 项。列数变化时，[同名候选](../../../src/ime/gpu/candidate_list.rs)应保持原有阅读位置。
[两项高度检查](../../../src/ime/gpu/bottom_dock_tests.rs)要求能放下一行时六个词都可选，连文字都放不下时移除点击区域和选词提示。
按住候选时切换输入框或缩放窗口，另跑[隔离图形检查](#私有-ibus-和图形回归)。
编辑框实际收到的文字见 [GTK 试验](../../history/2026-12/in-flight-edits.md#a-clickable-strip-with-no-readable-word)。

## 静态守卫与文档

这些入口检查 CI 图、功能证据、发包目录和测试脚本的结构，不启动个人输入法。

```sh
python3 -B scripts/check-documentation.py
python3 -B scripts/test-documentation.py
python3 -B scripts/test-package-docs.py
python3 -B scripts/test-ci-release-graph.py
python3 -B scripts/functional-tensor.py --check
python3 -B scripts/test-functional-tensor.py
python3 -B scripts/test-offline-pack-shipping.py
python3 -B scripts/test-local-artifacts.py
python3 -B scripts/test-android-emulator.py
python3 -B scripts/test-gtk3-event-observer.py
python3 -B scripts/check-package-audit-links.py .
python3 -B scripts/test-ast-guard.py
python3 -B scripts/run-ast-guard.py test-native-model-fixture.py
```

CI 还分别执行语言、数字键、快捷键、编辑器观察、IBus 借用生命周期等守卫，完整列表随工作流维护。
`run-ast-guard.py` 必须用于工作流指定的 AST 测试，不用导入测试模块代替正式入口。
Shell 改动须同时通过 `shellcheck` 和 `bash -n`，后者只检查语法。

GTK 3 观察器测试使用合成事件和文件，覆盖日志在一个汉字中间截断、完整记录损坏等情况。窗口再次画出相同内容时可能没有第二条日志。判断候选恢复还要核对屏幕上的目标和测试输入框收到的文字。

修改功能实现或其测试后，按 [功能网络](../functional-network.md)的规则更新来源摘要和证据。
文档移动还要检查相对链接及安装包静态文档清单。

## 私有 IBus 和图形回归

```sh
bash scripts/test-linux-ci.sh ibus
bash scripts/test-linux-ci.sh ibus-custom-shortcuts
LIBGL_ALWAYS_SOFTWARE=1 bash scripts/test-linux-ci.sh ui
```

脚本创建独立 D-Bus、IBus 地址、XDG 目录及必要的虚拟显示，并设置临时配置与 socket。
它们使用本地合成服务测试模型失败、迟到结果及温度等行为，不下载或启动真实模型。
`ibus` 完整入口依次运行各私有分区。专用 `ONLY` 环境变量的结果只覆盖对应专项。
`ui` 逐个精确检查 opt-in 测试，并验证实际程序的单实例启动门禁，缺测试不会变成零项成功。

不要移除脚本的私有会话封装、超时、必需项清单或失败传播。
不要把桌面的 `DISPLAY`、`IBUS_ADDRESS`、个人配置或现用 host 目录传进这些测试。
权限不足时保留诊断并解决测试环境，不改用个人会话绕过隔离。

### 图形初始化失败的诊断

```sh
SUZAKU_PANEL_SURFACE_DIAGNOSTICS=1 bash scripts/test-settings-chain-audit.sh
```

以上命令仅为本次私有测试打开详细日志。默认只输出失败摘要，开关启用后才显示详细名称和驱动信息。
`Suzaku GPU init:` 后是单行 JSON，按进程、初始化编号、步骤和设备尝试编号关联 `start` 与 `success` / `failure`。
表面创建、适配器选择和设备请求分步记录，发起请求前已列出适配器及后端。可选的透明模式 `alpha-preference`
失败后仍尝试 `selected-adapter`。开关不启用软件回退。字段和错误来源链有界，不记录输入文本或模型配置。

`Parent device is lost` 是图形库合并后的错误，不能单凭文案判断整卡失效。
保留原进程退出码、完整日志和对应时间的内核记录。设备丢失后不要反复压力重跑。
`LIBGL_ALWAYS_SOFTWARE=1` 不保证 Vulkan 使用软件驱动。需要软件对照时，先核实本机
已安装的 Mesa Vulkan ICD / EGL vendor 文件，再只对该次命令指定它们，并用日志核对
实际适配器。软件对照不替代硬件验收，也不应修改系统驱动选择或掩盖原硬件失败。

## 真实应用工作流

以下脚本同样在独立显示与会话里创建自己的应用窗口。

```sh
bash scripts/test-linux-apps.sh gtk3
bash scripts/test-linux-apps.sh candidates
bash scripts/test-linux-apps.sh latency
bash scripts/test-linux-apps.sh cloud-wait
bash scripts/test-linux-apps.sh panel-wait
bash scripts/test-linux-apps.sh assistant
bash scripts/test-linux-apps.sh assistant-mutter
bash scripts/test-linux-apps.sh bottom-layout
bash scripts/test-linux-apps.sh auto-layout
bash scripts/test-linux-apps.sh vocabulary
bash scripts/test-linux-apps.sh keyboard
bash scripts/test-linux-apps.sh lifecycle
bash scripts/test-linux-apps.sh qt5
bash scripts/test-linux-apps.sh qt6
```

[候选延迟测试](../../history/2026-12/candidate-latency-0.11.7.md)对英、中、日三语各测 100 次本地编辑，记录从注入合成按键到面板按目标尺寸提交候选帧的用时。
设置 `SUZAKU_CANDIDATE_QA_BURST=1` 可分别测量连打五个字母和连续退格五次后，最后一次按键到候选稳定显示的延迟。

可选的 [cloud-wait 测试](../../../scripts/fixtures/candidate_wait.py)在隔离桌面运行 GTK3 和原生候选面板。
一个回环端口模拟 TLS 握手停滞，另一个检测是否意外使用了代理环境变量。
它检查云端授权、连续输入、取消、自动与固定时限，以及超时后本地候选是否保留。
本地 HTTP 测试服务还会在 GTK3 中[回放五份模型回答](../../history/2026-12/cloud-adoption-0.11.8.md)，另测日语采纳后等到下一条联想再撤销。
三语[长句回放](../../history/2026-12/long-completion-0.11.9.md)检查新内容是否可辨，撤销后改选另一个句尾，并确认只插入一次完整原文。
核对候选排序、数字采纳、退格撤销和回车实际插入的文字。中英日长句还会在等待时退格，再输回同一字符，检查旧回复会不会出现在新候选页里。
无需账号、VPN 或密钥。设置 `SUZAKU_GTK3_QA_SYNC_MODE=1` 可复测同步 IBus。

[panel-wait](../../../scripts/test-linux-panel-wait.py) 统计独立面板采纳、撤销期间的回环请求，
检查长按方向键、鼠标收起键盘、等待时继续编辑和从设置关闭联想。重新开启联想后，
按下方向键进入候选区，分别采纳和撤销折叠面板上的两条英文长句。
两项脚本都能离线运行，详见[输入入口对照记录](../../history/2026-12/panel-prediction-ownership-0.11.8.md)。

可选的[助手专项](../../../scripts/test-linux-assistant.py)需要 xprop、xwininfo 和 GNOME 文本编辑器。
`assistant` 使用 Xvfb 和 JWM，`assistant-mutter` 使用无头 Mutter 和 Xwayland。
两者都检查快速 F6 往返、数字选词、撤销、单次授权读取、独立草稿的光标和最终文件内容。
后者还会移动和缩放助手窗口，检查重叠处的点击归属。两种环境均可用 `SUZAKU_GTK3_QA_SYNC_MODE=1`
复测同步 IBus。详见[桌面测试记录](../../history/2026-12/assistant-window-handoff.md)。

编辑器、浏览器、恢复、设置和数据等专项见工作流的 `linux-apps` 作业。
GTK3、候选定位和布局须分别验证默认及同步 IBus 传输。
`vocabulary` 默认运行全部内置词库分区。`packs` 沿用原来的 14 包子集，不能据此认定推荐目录的 25 包均已通过原生应用验收。

脚本只向任务拥有的测试窗口注入输入。个人桌面的真实键盘、焦点切换和日常安装试用另行安排，
不能因为用户切回聊天，就把测试窗口失焦解释成输入法故障。

## 打包与干净安装

使用本次源码构建，输出到专供本次任务使用的新目录。

```sh
suzaku_package_output=$(mktemp -d /tmp/suzaku-package-check.XXXXXX)
bash scripts/package-linux.sh --output "$suzaku_package_output"
bash scripts/test-linux-package.sh "$suzaku_package_output"
bash scripts/test-linux-install.sh "$suzaku_package_output"
```

打包不安装或启动用户服务。内容测试会运行本次构建的包内诊断程序。最后一步需要 Docker，
在受控 Ubuntu 容器中测试安装、升级和卸载，可能联网取得容器依赖，不挂载个人目录或桌面 socket。
第三方下载包应先只读验证，不能把以上执行型测试当作无风险的归档查看器。
正式发布仍需准确提交的远端 CI、accepted artifact 和独立资产验证，见 [发布要求](../linux-packaging-data.md)。

## 验证范围

合成 HTTP fixtures 能证明传输和交互契约，不能证明真实模型的语言质量或端到端延迟。
真实模型专项需要显式选择已安装模型与服务，并与默认回归结果分开记录。
Windows/macOS CI 的 desktop check 只证明对应目标的编译，不证明原生输入、窗口或安装链已运行。
历史成绩留在 [版本记录](../releases/README.md)与[归档](../history/README.md)，不抄成新提交的通过结果。
