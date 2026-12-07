# Suzaku 的 LeseLang 应用操作

[English source](../../development/leselang-integration.md) · 简体中文参考

英文为当前维护原文。本页保留迁移前的中文说明；历史测试与发布结论仅适用于各自记录的版本和范围。

2026-12-07 更新提示：当前适配已跟进上游完整提交
[`a7be15b66108fbfe9a6a914cec03f6fb213ae173`](https://github.com/Team-silvortex/leselang/tree/a7be15b66108fbfe9a6a914cec03f6fb213ae173)。
提交标题为 `0.3.1`，但上游正式版本记录和 worker 仍标为 `0.3.0`，不能只靠版本号确认来源。
新增的显式 `suzaku_tool leselang worker-check --worker /绝对路径/leselang-agent-worker`
只检查能力契约，不发送草稿、不授权、不接管输入法；旧 worker 的独立运行路径保持兼容。
当前目录为总计 28 项、隔离与原生各 25 项；下方旧提交和 21/18 项目录是历史参考，
请以[英文现行指南](../../development/leselang-integration.md)的构建、能力检查和测试说明为准。

同日补充：候选可用状态与宿主文本版本分离；助手操作完成后，即使没有新帧也会重新核对忙碌状态，
保留其他输入队列的屏障，不重建草稿或结束手写笔画。具体边界和隔离测试以
[英文回归记录](../../history/2026-12/assistant-candidate-busy.md)为准。

`suzaku_tool leselang` 通过同组织 LeseLang 的官方 `lese.operations` 协议执行有界脚本。
每次 CLI 运行创建独立内存草稿，复用 Suzaku 的英中日候选与语言选择，不连接日常 IBus、
面板、模型服务、云账号或个人配置。当前运行传输仅支持 Linux。

统一类型目录维护 21 项操作：隔离草稿可执行 18 项，原生操作桥支持其中另一组 18 项。
Linux 另提供显式原生会话队列和 IBus 同连接编辑回执，面板通过本地操作助手接入；
CLI 脚本运行仍保持隔离草稿，
`describe --target native` 只发现桥的声明，不会连接正在运行的输入法。

这不是模型 API。LeseLang 负责编译、类型检查、Fuel 和 Effect 调度，Suzaku 负责操作目录、
显式权限、草稿 revision、原生操作和实际结果。脚本不能增加权限，也没有系统提交、
按键、shell、文件读写或网络操作。

## 构建与运行

离线工具不需要 `gpu` 特性，不创建窗口或初始化 GPU，也没有新增 Cargo 依赖：

```sh
cargo build --locked --no-default-features --bin suzaku_tool
target/debug/suzaku_tool leselang describe
target/debug/suzaku_tool leselang coverage
target/debug/suzaku_tool leselang describe --target native
```

evaluator 使用官方源码的固定提交
[`1122a926b1aa80973dc526dc17180d39ff1fa577`](https://github.com/Team-silvortex/leselang/tree/1122a926b1aa80973dc526dc17180d39ff1fa577)。
在独立 LeseLang checkout 核对提交，再按其工具链说明构建 worker：

```sh
git rev-parse HEAD
cargo build --locked --manifest-path hosts/registered/Cargo.toml --profile lean --bin leselang-agent-worker
```

官方工作区固定 Rust 1.98.0；此提交没有声明 MSRV。本机额外用 1.95.0 编译验证了该独立
worker，但不据此改变上游工具链政策。示例中的路径需要替换为自己构建产物的绝对路径：

```sh
target/debug/suzaku_tool leselang run examples/leselang/preview.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --language zh-Hans --text nihao --allow suzaku.read

target/debug/suzaku_tool leselang run examples/leselang/compose.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --allow suzaku.read --allow suzaku.edit --allow suzaku.language

target/debug/suzaku_tool leselang run examples/leselang/controls.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --allow suzaku.read --allow suzaku.edit
```

首个例子返回本地候选；第二个切到简体中文、输入 `nihao`、选择第 0 项，再读取草稿。
成功报告同时包含 evaluator 返回值和 Suzaku 实际观察的 `seed`、`draft`、`language`、
`revision`、候选正文及已执行操作数。选择只改变本次草稿，不向其他应用提交。
第三个例子演示替换、追加、Unicode 标量删除和候选导航，最终原始草稿为 `hell`。

默认没有授权，`--allow` 可重复指定不同权限。文本也可通过 `--text-file FILE` 注入，
不能与 `--text` 并用。以 `--` 开头的字面文本使用 `--text=--help` 这样的附着形式，
空草稿可写成 `--text=`；这些内容不是命令行选项或权限。文本作为宿主数据，不拼进 Lese 源代码。不要把私人正文放到可能
被记录的命令行参数里。脚本和文本文件都必须是有界 UTF-8 普通文件，不接受最终路径符号链接。

## 操作目录与目标

[统一目录](../../../src/leselang/registry.rs)同时定义参数、结果、权限、是否编辑和可用目标，
派发与发现共用这份定义。传给官方 worker 的声明严格保留协议允许的四个字段；
`coverage` 单独返回执行范围，不把目标元数据塞进 worker catalog。原有七项声明和顺序保持兼容。

以下 15 项同时用于隔离草稿与原生桥：

| 操作 | 结果 | 所需权限 |
| --- | --- | --- |
| `suzaku.revision()` | 当前草稿 revision，integer | `suzaku.read` |
| `suzaku.draft.read()` | 当前选中候选渲染的草稿，string | `suzaku.read` |
| `suzaku.seed.read()` | 原始输入草稿，string | `suzaku.read` |
| `suzaku.candidates.list()` | 当前候选正文，string_list | `suzaku.read` |
| `suzaku.candidates.count()` | 候选数，integer | `suzaku.read` |
| `suzaku.candidates.selected()` | 当前零起始索引，integer | `suzaku.read` |
| `suzaku.language.read()` | 当前语言 ID，string | `suzaku.read` |
| `suzaku.composition.mode()` | `idle` 或 `composing`，string | `suzaku.read` |
| `suzaku.draft.replace(text, revision)` | 编辑后的 revision，integer | `suzaku.edit` |
| `suzaku.draft.append(text, revision)` | 追加后的 revision，integer | `suzaku.edit` |
| `suzaku.draft.clear(revision)` | 清空当前草稿后的 revision，integer | `suzaku.edit` |
| `suzaku.draft.delete_last(revision)` | 删除末尾一个 Unicode 标量后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.select(index, revision)` | 选择后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.next(revision)` | 选择下一项后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.previous(revision)` | 选择上一项后的 revision，integer | `suzaku.edit` |

以下三项只用于隔离草稿：

| 操作 | 结果 | 所需权限 |
| --- | --- | --- |
| `suzaku.language.set(language, revision)` | 切换后的 revision，integer | `suzaku.language` |
| `suzaku.languages.list()` | 可用语言 ID，string_list | `suzaku.read` |
| `suzaku.prediction.status()` | 预测状态，string | `suzaku.read` |

原生桥另有三项宿主语义操作，均需要 `suzaku.edit` 并返回确认后的 revision：

| 操作 | 宿主语义 |
| --- | --- |
| `suzaku.candidates.adopt(index, revision)` | 采用候选为可编辑草稿，不提交到目标应用 |
| `suzaku.draft.backspace(revision)` | 由宿主处理 Compose 取消、采用撤销或退格 |
| `suzaku.composition.continue(revision)` | 延续输入流，由宿主处理明确选择与空格 |

命名参数 `text`、`language` 为 string，`index`、`revision` 为 integer。
源程序使用命名参数和整数表达式。
wire 的 integer 是规范十进制字符串，不使用可能丢失精度的浮点 JSON 数字。

隔离草稿的写操作必须携带当前 revision，每次成功写入递增，重复写相同值也会使旧 revision 失效。
非法语言、越界索引、旧 revision 或多余参数显式失败，不沿用引擎底层的静默 no-op。
草稿替换复用语言引擎的 seed 归一化，不能视为保留全部空白的通用文本编辑器。
候选取 `Candidate.text`，不采用包含装饰的显示标签。

`seed.read` 与 `draft.read` 有意区分：输入 `hel`、预览 `hello` 后，追加操作仍从 `hel`
开始，按字面连接片段，不自动插入空格。`delete_last` 删除一个 Unicode 标量，不等同于
字素簇删除或原生退格。空草稿删除返回 `empty_draft`；空候选时读取选中索引或导航返回
`no_candidates`，越界索引返回 `invalid_candidate_index`，导航越过首尾返回 `selection_boundary`。
失败不改变 revision。清空只清当前草稿，不清会话历史。
隔离模式不连接模型，所以其预测状态为 `disabled`。

## 原生操作桥与宿主职责

[原生桥](../../../src/leselang/native.rs)绑定公开且聚焦的 `NativeComposition`，
每项操作复核显式授权、host、context 和宿主 revision。草稿编辑转换为既有 `NativeOperation`；
原生退格与继续输入不退化成猜测文本的 Replace。桥只允许一项编辑待确认，不自行发送 IPC。

可信宿主的接线顺序是 `dispatch → 排队并执行一次 → accept`。`dispatch` 返回只读标量或
不可复制的 `PreparedNativeEdit`；准备成功不等于执行成功。宿主必须将该准备对象关联到
**同一次操作的权威回执**，异步订阅快照不能充当回执。`accept` 校验目标、更新后的 revision
及可判定的编辑结果，返回宿主实际 revision，而不是自行假定加一。

失焦、隐私变化、换上下文、撤销待执行授权、超时、取消或无可信回执会使绑定进入
`uncertain`。必须由宿主查明在途操作，再显式 `rebind`；不自动重发，不声称回滚。
重新授权或重新绑定不会复活旧准备对象，已观察的较新 revision 也不能被迟到回执倒退。
桥的显式写入仍受草稿预算限制；继续输入因公开帧不含明确选择锁，保守检查所有可能采用文本加空格后的预算。

### Linux 原生会话队列

[`NativeSession`](../../../src/leselang/native_session.rs)由应用所有者使用明确的绝对 socket 路径、
当前公开帧和授权创建，不自动发现日常输入法。`dispatch` 立即返回只读标量或 `Queued`；
`poll` 非阻塞接收 `NativeEditReceipt`，其中包含校验通过的结果与权威帧。
每个会话只有一个后台线程、一格队列和一个待确认操作，不在 UI/IBus 调用线程等待网络。
固定 350 ms 的原生编辑总期限覆盖准备、排队、连接、写入、读取和所有者接收，不能出队后重置。
这不是 CLI worker 的逐请求预算接线，`leselang run` 仍只运行隔离草稿。

所有者必须对每次订阅、焦点、隐私和上下文更新调用 `observe_frame`，断连时调用 `cancel`。
准备对象与后台任务共享同一可撤销执行凭据；撤权、取消、重绑和销毁都会使旧任务失效。
有任务在途时不能 `rebind`，即使已取消也要先排空完成事件，再查明实际副作用并显式恢复。
销毁会话取消任务、关闭队列并回收唯一线程，不留下继续发送的后台作业。

[`J` 编辑传输](../../../src/platform/linux_ime_sync/owned_edit.rs)只接受类型化非 Commit 操作，
请求同时绑定 host、context、revision。C 宿主在 IBus 主上下文复核请求，执行既有语义后
立即冻结 `1 + 单个 JSON 帧 + 换行`，再由现有非阻塞 IPC 写出。客户端要求同连接 EOF、
新 revision、同一公开上下文及无重复 JSON 字段；不使用订阅帧补全成功字节。
旧宿主不认识 `J` 时失败，不退回 `A`、`E` 或系统文本提交。旧面板的 `A`/`E` 行为不变。

`J` 的继续输入在未完成 Compose 时拒绝且不取消 Compose，避免隐藏状态一次生成多个标量
而绕过长度预算；原生桥也拒绝超预算的 Continue 回执。取消、超时或失去回执都只说明
未获确认，不能解释为未执行；迟到成功不自动采用，不重试、不回滚。

原生语言切换、预测状态、分页几何、设置、词包、翻译及云登录尚未接线。
后续应由各模块所有者增加真实类型操作，按目标拆分有界 catalog，而非先发布无法执行的名称。
系统提交、shell、文件与电脑控制不在当前目录中。

### 面板本地操作助手

从托盘的“助手”打开独立窗口。当前是确定性本地命令入口，明确显示“模型未连接”，
不发送云请求，不把命令当作自然语言模型回答。输入框和最多 16 条历史仅保存在内存，
关闭窗口即丢弃，不复制到主面板草稿、设置搜索或持久化偏好中。

助手窗口只能准备单项提案，不能授予执行权限。进入助手输入框会使原应用失焦，
因此操作顺序是：准备提案，回到目标应用的公开输入框，再在不抢焦点的原生候选面板
点击“单次授权”。每次授权只取得该操作需要的 `suzaku.read` 或 `suzaku.edit`，
绑定实际显示的 host、context、revision 和提案代次；按下与抬起必须来自同一指针、
同一成功呈现的按钮。提案只消费一次，失败也不自动重试。

| 命令 | 准备的操作 |
| --- | --- |
| `/draft`、`/seed`、`/candidates`、`/language` | 读取当前渲染草稿、原始草稿、候选或语言 |
| `/next`、`/previous`、`/select N` | 导航或选择候选，界面索引 `N` 从 1 开始 |
| `/adopt N` | 将候选采用为可编辑草稿，不提交到应用 |
| `/append TEXT`、`/replace TEXT` | 追加或替换为字面文本 |
| `/clear`、`/backspace`、`/continue` | 清草稿、宿主退格、延续输入流 |

命令不隐式 trim、拼接执行或解析 shell/JSON/Lese。`TEXT` 保留命令后第一个分隔空格之外
的所有空白；最多 1024 字节、256 个 Unicode 标量，不含控制字符。
输入框当前支持末尾输入和退格，预编辑只预览，确认预编辑的 Enter 不准备操作提案。

进入任一应用编辑窗口、隐私变化、失焦、断线、草稿更新、缩放或关闭窗口都会撤销
旧目标或旧手势；断线边界即使被最新帧邮箱合并也保留。自己输入框的已知上下文不会
被选作原生目标。原生会话与旧面板 `A`/`E` 操作互斥发送，已有输入队列不会被助手清空。
350 ms 确认期限不因主面板隐藏而暂停；取消和超时仅表示未确认，不表示没有发生编辑。

助手使用当前主题、字体和界面语言；底部布局为授权条预留空间，短屏容不下时隐藏该条，
不覆盖屏幕键盘。只有支持不抢焦点主面板的 Linux 路径开放原生授权，其他平台不执行原生操作。
模型规划、多步骤 Lese 脚本、云账号控制和自动提交不属于本轮入口。

## 执行与失败边界

```text
脚本与调用者授权 → evaluator 编译及类型检查
                        ↓ request
Suzaku 校验版本、scope、序号、challenge、权限和 revision
                        ↓ reply
evaluator 接受并继续 → 最终报告 → EOF 和实际 exit 0 → 输出本次结果
```

使用 worker v4、`lese.operations` profile 和 transport v1；每次运行生成新随机 scope，
拒绝重复 challenge、旧/跨 scope 请求、非连续 ID、重复 JSON 字段、额外字段和错误类型。
报告必须匹配实际成功操作数、profile、标量边界及 Fuel 范围，后续多余输出或非零退出都失败。

| 预算 | 当前值 |
| --- | --- |
| 源代码 | 16 KiB，不含 NUL |
| 输入草稿 | 1024 UTF-8 字节且最多 256 个 Unicode 标量，无控制字符 |
| 本地候选列表 | 不截断；最多 64 项、总计 4096 UTF-8 字节，超限拒绝 |
| 整次时限 | 默认 5 秒，允许 100–10000 ms；不因收到一帧而重置 |
| 宿主操作 | 最多 64 次；每个 request 的预算为 1–5000 ms，并受总时限约束 |
| Fuel | 官方 worker 初始 10000，由 evaluator 计量 |
| wire | start 128 KiB、request 64 KiB、规范序列化 request 内部 32 KiB、report 文本 128 KiB、外层接收 512 KiB |
| stderr | 分开排空、总量 64 KiB；不回显正文，超限失败 |

传输固定执行用户显式指定的绝对路径和 `--serve`，清空继承环境，不经 shell、不搜 PATH、
不自动下载或重试。Linux 管线非阻塞，总时限覆盖发送、接收和实际退出；失败时关闭管线、
终止本次独立进程组并回收子进程。状态中的失败文本使用脱敏代码，不回显 evaluator 的源码诊断。

worker 是用户选择的可信本机可执行程序，`env_clear`、Fuel 和权限目录都不是操作系统沙箱。
原生候选计算有输入和返回预算，但 Fuel 不能抢占任意 Rust 回调。脚本后续失败不会回滚
已经发生的进程内编辑；失败运行不输出成功结果，整个临时草稿随运行丢弃。

## 验证入口

常规测试不需要下载 LeseLang，使用纯内存操作测试和本机受控 worker 夹具验证失败路径：

```sh
cargo test --locked --all-features --lib leselang:: -- --test-threads=1
cargo test --locked --all-features --bin suzaku_tool leselang:: -- --test-threads=1
cargo test --locked --all-features --test leselang_worker -- --test-threads=1
cargo test --locked --all-features --lib platform::linux_ime_sync:: -- --test-threads=1
cargo test --locked --all-features --bin panel assistant -- --test-threads=1
```

CI 另行执行 `--no-default-features` 的严格 Clippy、库与工具回归及工具构建，
保留完整特性的原有门禁；共享主题、字体和语音状态类型不要求 GPU，旧 GPU 类型路径继续兼容。

真实 evaluator 互操作需显式指定两个已构建的程序，不在缺失依赖时跳过或下载：

```sh
python3 -B scripts/test-leselang-integration.py \
  --tool /absolute/path/to/suzaku_tool \
  --worker /absolute/path/to/leselang-agent-worker
```

2026-12-02 的输入操作专项验收：默认与无 GPU 构建下，库测试分别 62/62，CLI 测试分别
13/13；受控 worker 夹具 7/7；上述固定官方 worker 互操作 26/26。
严格全目标全特性及无 GPU Clippy、格式、功能张量和文档检查通过。
原生桥的测试使用内存帧与模拟宿主回执，不是个人 IBus、助手 UI 或真实模型验收。

原生协议另有[私有 IBus 测试](../../../scripts/test-leselang-native.py)，先构建新的宿主，再运行：

```sh
cargo build --locked --features linux-ibus --bin linux_ime_host
/usr/bin/python3 -B -u scripts/test-leselang-native.py \
  --host /absolute/path/to/new/linux_ime_host
```

该测试创建独立 HOME/XDG、D-Bus、IBus 和合成 Factory engine，不连接桌面输入上下文、
不发送按键、不读取用户 Compose 或配置。它验证真实 C 宿主协议与引擎，
而不是助手 UI、物理键盘、桌面焦点或完整 Lese worker 到日常应用的工作流。

2026-12-03 的原生队列专项：全特性 Lese 库 72/72、原生同步 17/17、CLI 13/13、
受控 worker 夹具 7/7，官方 worker 离线互操作 26/26；私有真实 IBus 协议 7/7 组通过。
严格全目标全特性与无 GPU Clippy 均通过。新队列的单飞、撤权、断连、取消、Drop 回收、
绝对期限和旧宿主仅返回 ACK 的路径均有回归；重复字段拒绝与超预算 Compose 回执另有冻结向量。
这些结果是各专项完整运行，不是完整项目回归或发布验收。

同日面板接线验收：普通面板回归 367 通过、29 项环境专项显式忽略；独立完整 UI 门禁
另行运行 24 项私有 Xvfb 面板测试和 1 项启动/单实例测试，全部通过。Lese 库 72/72、
严格全目标全特性及无 GPU Clippy 均独立通过。助手用例经过真实
GPU 窗口呈现和生产事件路由，使用合成 IME/窗口事件及原生帧验证仅准备提案、失焦后
拒绝迟到文字、IME Enter 持有、AltGr、无效旧手势、单次只读授权和关闭时丢弃内存。
它没有向桌面注入按键，也未发送 `J` 编辑或调用模型；真实 C 宿主编辑协议仍由上一专项
的私有 IBus 测试覆盖。首轮 UI 发现无助手状态仍触发清理/尺寸调整，修为无操作后，
原始完整门禁独立通过，未放宽呈现断言或期限。

源码级参考：[官方标量宿主协议](https://github.com/Team-silvortex/leselang/blob/1122a926b1aa80973dc526dc17180d39ff1fa577/docs/operations-host-protocol.md)、
[应用接线](../../../src/leselang.rs)、[CLI](../../../src/bin/suzaku_tool/leselang.rs)。

直接 Rust 嵌入目前被两项目的 Serde 约束冲突阻断：Suzaku 为 `^1.0.229`，该 LeseLang
提交固定 `=1.0.228`。本轮保留各自依赖与锁文件，使用官方跨进程协议，不复制或修改语言运行时。
当前面板接线不改变 CLI 隔离执行边界，也不把本地单项提案冒充模型规划或完整原生脚本执行。
