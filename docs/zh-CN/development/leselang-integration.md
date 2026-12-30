# Suzaku 的 LeseLang 应用操作

[English source](../../development/leselang-integration.md) · 简体中文参考

[开发手册](README.md) · [桌面助手](../assistant.md) · [手机助手](../android/assistant.md) · [键盘预演](#键盘设置预演)

`suzaku_tool leselang` 在 Linux 上通过 LeseLang 官方 `lese.operations` 协议执行有界脚本。
每次运行都单独创建临时草稿或设置预演。脚本无法通过 Suzaku 接触日常 IBus 会话、
面板、模型服务、云账号或个人配置。

统一目录共有 **43 项不同的操作**。两种草稿目标共用 24 项，隔离草稿另有 3 项，原生桥另有 5 项。
设置目标增加 5 项。键盘目标复用设置版本读取，另增 6 项。

| 目标 | 操作数 | CLI | 面板 |
| --- | ---: | --- | --- |
| `local` | 27 | 默认目标，可在独立草稿里试用英中日候选 | 无 |
| `native` | 29 | 仅列出声明 | 在聚焦的公开输入框上执行一次获授权的操作 |
| `settings` | 5 | 从标准补全开始，在内存预演 | 在助手内确认补全模式、输入语言或翻译目标 |
| `keyboard` | 7 | 在独立状态中预演键盘设置 | Android 由用户在手机上确认组合卡片 |

桌面助手可准备 **33 项**操作，包括全部 29 项原生操作和 4 项设置操作。
可在 `leselang coverage` 的 `assistant_proposals.operations` 中查看允许的提案名称。
设置版本由面板管理。预演脚本可以读取自己的设置版本，助手不接受读取设置版本的提案或模型自行指定的版本号。

手机助手可准备 **13 项**操作。其中 6 项与桌面共用，6 项用于键盘偏好。
手机专用的 `suzaku.completion.tune` 依赖已开启的补全授权，不属于 worker 的 43 项操作。
用 `android_keyboard_proposals.operations` 查看手机集合，`keyboard_settings` 查看键盘指令。
位置参数顺序以 `command_arguments` 为准。例如 `/themes` 先浅色、后深色。

LeseLang 负责编译、类型检查、Fuel 和 Effect 调度。Suzaku 负责操作目录、显式权限、
状态版本、原生操作和实际结果。脚本无法自行增加权限，目录不提供系统提交、按键、shell、文件读写或网络操作。

## 构建与运行

离线工具不需要 `gpu` 特性，不创建窗口或初始化 GPU，也没有新增 Cargo 依赖：

```sh
cargo build --locked --no-default-features --bin suzaku_tool
target/debug/suzaku_tool leselang describe
target/debug/suzaku_tool leselang coverage
target/debug/suzaku_tool leselang describe --target native
target/debug/suzaku_tool leselang describe --target settings
target/debug/suzaku_tool leselang describe --target keyboard
```

<a id="准备-050-worker"></a>
<a id="准备-051-worker"></a>

### 准备 0.5.2 worker

Linux 命令行每次运行脚本都会启动独立的 worker，沿用标量协议 v4 和原有的授权与设置。
核对新构建后，将 `--worker` 指向新程序的绝对路径。
Android 助手使用[共享操作定义](../../../android/assistant.md#keyboard-settings-with-the-assistant)，
由用户在手机上确认更改。它不运行这个 Linux 程序。命令行预演键盘设置不会改动手机。

请使用同时包含[官方 0.5.2 候选版登记](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/project/version.json)和
[指定源码](https://github.com/Team-silvortex/leselang/blob/18e6d83c0eacebb96969839f1cd5e781ce6d22a5/hosts/registered/Cargo.toml)的可信本地仓库。
源码提交 `18e6d83c0eacebb96969839f1cd5e781ce6d22a5` 中的 `project/version.json` 仍登记 0.5.1。
[Suzaku 版本清单](../../../scripts/leselang-worker.json)分别记录两个提交和两套上游锁文件的摘要。

[离线构建工具](../../../scripts/prepare-leselang.py)需要 Linux、Python 3.12+、Git、
已通过 rustup 安装的 Rust 1.98.0 和本机依赖缓存，包含 `serde_json 1.0.157`。
如果本机缺少依赖，请单独检出指定源码，在该 LeseLang 目录运行 `cargo +1.98.0 fetch --locked`，分别加上
`--manifest-path hosts/registered/Cargo.toml` 和 `--manifest-path packages/rust/schema/Cargo.toml`。
随后在 Suzaku 根目录运行以下命令。

```sh
python3 -B scripts/prepare-leselang.py --checkout /path/to/leselang \
  --tool "$PWD/target/debug/suzaku_tool" &&
worker="$PWD/target/leselang/0.5.2/leselang-agent-worker" &&
"$worker" --version &&
target/debug/suzaku_tool leselang worker-check --worker "$worker"
```

请整段执行。准备失败时先停下，避免误用之前留下的文件。
`--version` 应显示 `leselang-agent-worker 0.5.2`。`worker-check` 单独核对标量协议能力，
无法验证可执行文件的来源。

工具从指定 Git 对象导出源码，核对版本、能力声明和编译限制，运行真实脚本，
再用上游 Rust 接口库核对四个目标的任务。通过后只在忽略目录内保留 worker 和
`build.json`，遇到已有产物冲突会停止。只想验证时，单独执行第一条 Python 命令并加
`--check-only`。它会丢弃这次构建的文件，后面的路径可能仍指向旧文件。
工具不会替换日常安装。Suzaku 也不会自动搜索或打包这个 worker。

### 运行脚本

请把以下示例的 worker 路径换成上一步得到的绝对路径。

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

target/debug/suzaku_tool leselang run examples/leselang/adopt-selected.lese \
  --worker /absolute/path/to/leselang-agent-worker \
  --text hel --allow suzaku.read --allow suzaku.edit
```

首个例子返回本地候选；第二个切到简体中文、输入 `nihao`、选择第 0 项，再读取草稿。
成功报告同时包含 evaluator 返回值和 Suzaku 实际观察的 `seed`、`draft`、`language`、
`revision`、候选正文及已执行操作数。选择只改变本次草稿，不向其他应用提交。
第三个例子演示替换、追加、Unicode 标量删除和候选导航，最终原始草稿为 `hell`。

默认没有授权，`--allow` 可重复指定不同权限。文本也可通过 `--text-file FILE` 注入，
不能与 `--text` 并用。以 `--` 开头的字面文本使用 `--text=--help` 这样的附着形式，
空草稿可写成 `--text=`；这些内容不是命令行选项或权限。文本作为宿主数据，不拼进 Lese 源代码。不要把私人正文放到可能
被记录的命令行参数里。脚本和文本文件都必须是有界 UTF-8 普通文件，不接受最终路径符号链接。

### 在内存中预演补全模式

运行[补全示例](../../../examples/leselang/completion-mode.lese)，分别授予读取和切换模式的权限。

```sh
target/debug/suzaku_tool leselang run examples/leselang/completion-mode.lese \
  --target settings --worker /absolute/path/to/leselang-agent-worker \
  --arg choice=deep --allow suzaku.read --allow suzaku.completion
```

示例依次读取预演版本、切换模式、读回结果。成功报告包含 `mode="isolated_settings_preview"`、
`completion_mode="deep"`、`revision="1"`、`effects=3` 和 `persisted=false`。
下一次运行仍从 `standard` 和版本 `"0"` 开始。预演不读取或写入个人设置，也不调用模型。
该目标拒绝 `--text`、`--text-file`、`--language` 和草稿编辑权限。
默认草稿目标拒绝 `suzaku.completion`。要切换实际使用的模式，请在助手内确认。

[语言工具示例](../../../examples/leselang/language-tools.lese)预演切换到日语输入和将翻译目标设为葡萄牙语，两项操作分别授权。

```sh
target/debug/suzaku_tool leselang run examples/leselang/language-tools.lese \
  --target settings --worker /absolute/path/to/leselang-agent-worker \
  --arg inputId=ja --arg targetId=pt \
  --allow suzaku.read --allow suzaku.language --allow suzaku.translation
```

成功报告应包含 `input_language="ja"`、`translation_target="pt"`、`revision="2"`、`effects=3` 和 `persisted=false`。
未设置的语言或目标为 `null`。预演不会读取草稿、打开面板或发送翻译请求。

Rust 入口为 `preview_settings(worker, source, grants, timeout, pairs)`，与草稿运行器共用
worker 协议、参数预算、时限和报告校验。字符串参数可通过 `--arg NAME=VALUE` 或
`--arg-file NAME=FILE` 传给 `main`。参数值不会拼入源码。

### 核对 worker 契约

```sh
target/debug/suzaku_tool leselang worker-check \
  --worker /absolute/path/to/leselang-agent-worker --timeout-ms 5000
```

该命令使用 `--describe-operations` 核对 worker v4 的标量协议，不发送源码、草稿、参数或授权。
当前 worker 每个目标最多容纳 32 项。隔离草稿余 5 项，原生桥余 3 项，设置目标余 27 项，
键盘目标余 25 项。
`worker_features` 分别报告 `compile_diagnostics_v1`、`compile_diagnostics_v2`
和 `execution_profile_v1`。版本列表缺失、重复或格式错误时，对应功能视为不可用。
如果 worker 要求的最小操作数超过 5 项，两种草稿可用时仍可能看到
`targets.settings.supported=false`。普通运行沿用直接启动流程，
选择可选功能后才会先做能力检查。

### 按任务名读取

[接口模块](../../../src/leselang/interface.rs)从同一份操作表生成
[Lese 接口 v1](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/docs/operation-interface.md)。
`interface` 返回操作签名、读写属性和任务步骤，`tasks` 返回 `lese.tasks` 任务目录。
两条发现命令都无需 worker 或授权。

```sh
target/debug/suzaku_tool leselang interface --target native
target/debug/suzaku_tool leselang tasks
target/debug/suzaku_tool leselang invoke preview_candidates \
  --worker "$worker" --allow suzaku.read --language zh-Hans --text nihao
target/debug/suzaku_tool leselang invoke read_completion_mode \
  --target settings --worker "$worker" --allow suzaku.read
target/debug/suzaku_tool leselang invoke read_settings_revision \
  --target keyboard --worker "$worker" --allow suzaku.read
```

本地草稿有 10 个任务，原生目标有 8 个，设置预演有 2 个，键盘预演有 1 个。
除原生目标外，其余三个目标均可使用 `invoke`。调用只接受 `suzaku.read` 授权，
任务不接收命名参数、脚本文件或自定义步骤。
`preview_candidates` 先读 `suzaku.revision`，把同一个版本值传给 `suzaku.candidates.list_at`，
示例结果中包含“你好”。宿主核对实际步骤、参数、结果类型和值，再返回任务标识、目标、
操作次数和结果，不附带其余草稿快照。需要编辑时可使用 `run`，原生操作仍需通过助手确认。

### 启用编译诊断或性能采样

0.5.2 新增的 [Rust 接口 `run_registered_v3_detailed`](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/hosts/registered/README.md)
可在进程内调用 GUI v3 时报告首个语法错误。Suzaku 命令行沿用以下标量协议 v4 诊断选项。
仅凭报错文字无法判断编辑是否已经生效。

```sh
target/debug/suzaku_tool leselang run examples/leselang/preview.lese \
  --worker "$worker" --allow suzaku.read --text hel \
  --compile-diagnostics v2 --execution-profile v1
```

`run` 和 `invoke` 都可以单独开启这两个选项。诊断 v1 区分未知操作与参数类型错误。
v2 还区分语法嵌套过深，以及编译阶段的调用数、节点数和深度限制。宿主只接受首次操作
之前的编译诊断，按 UTF-8 字节边界检查位置，输出固定错误码。其他拒绝沿用
`leselang_worker_rejected`。不回显源码、标识符或原始报错。

指定 `--execution-profile v1` 时，宿主必须收到准确的 `profile_ready` 才会发送源码、
参数和授权。成功结果的 `worker_profile` 包含 `compile_ns`、`vm_local_ns`、
`exchange_ns`、`exchange_count` 和 `effects_accepted`。缺失或无效的采样显示为 `null`。
这些数据只描述 worker 执行，不含进程启动时间，也无法证明设置保存或原生编辑提交。
不支持所选选项时会在执行前停止。

## 操作目录与目标

[统一目录](../../../src/leselang/registry.rs)同时定义参数、结果、权限、是否编辑和可用目标，
派发与发现共用这份定义。传给官方 worker 的声明严格保留协议允许的四个字段；
`coverage` 单独返回各目标可用性、`mutates` 和 `requires_revision`。
高亮采用和单次撤回操作追加在原有 25 项隔离草稿操作和 27 项原生操作之后。原有名称、签名及顺序保持不变。

### 键盘设置预演

准备好上面指定的 worker 后，在仓库根目录运行[键盘示例](../../../examples/leselang/keyboard.lese)。

```sh
target/debug/suzaku_tool leselang run examples/leselang/keyboard.lese --target keyboard \
  --worker "$worker" --allow suzaku.read --allow suzaku.keyboard \
  --arg side=right --arg day=baihu --arg night=xuanwu
```

[独立预演](../../../src/leselang/keyboard.rs)从版本 0 开始。两项提议依次预演右手布局和浅色白虎、深色玄武。
请检查 `persisted` 和 `device_attached` 都是 `false`。CLI 没有连接或修改手机。

[手机适配器](../../../src/assistant/mobile.rs)允许将 2 至 5 项不同设置组合成一个提议。
固定主题与日夜主题共用一项。重复或无效的操作会让整组失效。只有手机确认时偏好版本仍一致才能一起保存。

### 草稿与原生操作

以下 24 项同时用于隔离草稿与原生桥。

| 操作 | 结果 | 所需权限 |
| --- | --- | --- |
| `suzaku.revision()` | 当前草稿 revision，integer | `suzaku.read` |
| `suzaku.draft.read()` | 当前选中候选渲染的草稿，string | `suzaku.read` |
| `suzaku.seed.read()` | 原始输入草稿，string | `suzaku.read` |
| `suzaku.candidates.list()` | 当前候选正文，string_list | `suzaku.read` |
| `suzaku.candidates.count()` | 候选数，integer | `suzaku.read` |
| `suzaku.candidates.selected()` | 当前零起始索引，integer | `suzaku.read` |
| `suzaku.candidates.kind(index)` | 候选类型，string | `suzaku.read` |
| `suzaku.candidates.source(index)` | 候选来源，string | `suzaku.read` |
| `suzaku.candidates.weight(index)` | 排序权重，0 至 100 的 integer | `suzaku.read` |
| `suzaku.candidates.list_at(revision)` | 指定当前版本的候选正文，string_list | `suzaku.read` |
| `suzaku.candidates.kind_at(index, revision)` | 该版本的候选类型，string | `suzaku.read` |
| `suzaku.candidates.source_at(index, revision)` | 该版本的候选来源，string | `suzaku.read` |
| `suzaku.candidates.weight_at(index, revision)` | 该版本的排序权重，integer | `suzaku.read` |
| `suzaku.language.read()` | 当前语言 ID，string | `suzaku.read` |
| `suzaku.composition.mode()` | `idle` 或 `composing`，string | `suzaku.read` |
| `suzaku.draft.replace(text, revision)` | 编辑后的 revision，integer | `suzaku.edit` |
| `suzaku.draft.append(text, revision)` | 追加后的 revision，integer | `suzaku.edit` |
| `suzaku.draft.clear(revision)` | 清空当前草稿后的 revision，integer | `suzaku.edit` |
| `suzaku.draft.delete_last(revision)` | 删除末尾一个 Unicode 标量后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.select(index, revision)` | 选择后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.next(revision)` | 选择下一项后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.previous(revision)` | 选择上一项后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.adopt_selected(revision)` | 将高亮候选作为可编辑草稿后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.undo_adoption(revision)` | 恢复上次选词前原文后的 revision，integer | `suzaku.edit` |

[示例脚本](../../../examples/leselang/adopt-selected.lese)先移动到下一项，再采用整条候选并追加 `!`。
每次编辑都使用上一步返回的版本。候选为空或版本过期时，脚本会停止，不会向应用上屏。

[撤回示例](../../../examples/leselang/undo-adoption.lese)使用 `--text hel` 和
`suzaku.read`、`suzaku.edit`，在选词后立即恢复输入。隔离草稿只在本次运行的内存中
保留一次撤回。读取、拒绝编辑或重复采用相同文字不会消耗记录。其他成功的编辑、移动高亮
或切换语言会清空或替换记录。没有记录时返回 `no_adoption`，不会退格。

以下三项只用于隔离草稿：

| 操作 | 结果 | 所需权限 |
| --- | --- | --- |
| `suzaku.language.set(language, revision)` | 切换后的 revision，integer | `suzaku.language` |
| `suzaku.languages.list()` | 可用语言 ID，string_list | `suzaku.read` |
| `suzaku.prediction.status()` | 预测状态，string | `suzaku.read` |

原生桥另有五项操作，均需要 `suzaku.edit` 并返回确认后的 revision。

| 操作 | 宿主语义 |
| --- | --- |
| `suzaku.candidates.adopt(index, revision)` | 采用候选为可编辑草稿，不提交到目标应用 |
| `suzaku.draft.backspace(revision)` | 由宿主处理 Compose 取消、采用撤销或退格 |
| `suzaku.composition.continue(revision)` | 延续输入流，由宿主处理明确选择与空格 |
| `suzaku.candidates.page_next(revision)` | 选中下一页第一项，每页最多 6 项 |
| `suzaku.candidates.page_previous(revision)` | 选中上一页第一项，每页最多 6 项 |

翻页与原生面板使用相同的绝对索引。从索引 5 向后翻页选中索引 6，从索引 6 向前翻页选中索引 0。
空候选返回 `no_candidates`，找不到相邻页返回 `selection_boundary`。翻页不会循环或提交草稿。

[设置目标](../../../src/leselang/settings.rs)单独在内存中管理补全模式、可选语言和设置版本。

| 操作 | 结果 | 所需权限 |
| --- | --- | --- |
| `suzaku.settings.revision()` | 当前设置版本，integer | `suzaku.read` |
| `suzaku.completion.read()` | `standard` 或 `deep`，string | `suzaku.read` |
| `suzaku.completion.set(mode, revision)` | 下一个设置版本，integer | `suzaku.completion` |
| `suzaku.settings.language.set(language, revision)` | 下一个设置版本，integer | `suzaku.language` |
| `suzaku.translation.prepare(target, revision)` | 下一个设置版本，integer | `suzaku.translation` |

模式只接受完全匹配的 `standard` 或 `deep`。输入语言只接受 `en`、`zh-Hans`、`ja`，
翻译目标还可用 `ko`、`es`、`fr`、`de`、`pt`。写入须提供当前设置版本。
每次成功写入都递增内存对象的版本，重复选择同一模式也会递增。
无效参数、版本不符或溢出时，设置对象保持不变。仅面板能将用户确认的操作应用到实际环境。

命名参数 `text`、`language`、`target`、`mode` 为 string，`index`、`revision` 为 integer。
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

合并候选与元数据时，可先读取 `suzaku.revision()`，再将同一版本传给四个 `_at` 操作。
它们只核对版本，不递增版本，不触发模型。任何一次读取遇到 `stale_revision` 都应丢弃这组结果。
逐项校验没有冻结整个快照，具体用法见[候选观察示例](../../../examples/leselang/candidate-observation.lese)。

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
CLI 使用自己的请求预算，草稿运行和设置预演都不进入该队列。

所有者必须对每次订阅、焦点、隐私和上下文更新调用 `observe_frame`，断连时调用 `cancel`。
准备对象与后台任务共享同一可撤销执行凭据；撤权、取消、重绑和销毁都会使旧任务失效。
有任务在途时不能 `rebind`，即使已取消也要先排空完成事件，再查明实际副作用并显式恢复。
销毁会话取消任务、关闭队列并回收唯一线程，不留下继续发送的后台作业。

[`J` 编辑传输](../../../src/platform/linux_ime_sync/owned_edit.rs)只接受类型化非 Commit 操作，
请求同时绑定 host、context、revision。C 宿主在 IBus 主上下文复核请求，执行既有语义后
立即冻结 `1 + 单个 JSON 帧 + 换行`，再由现有非阻塞 IPC 写出。客户端要求同连接 EOF、
新 revision、同一公开上下文及无重复 JSON 字段；不使用订阅帧补全成功字节。
旧宿主不认识 `J` 时失败，不退回 `A`、`E` 或系统文本提交。
`J` 中的 `U` 只向当前宿主请求撤回选词，不接受替换文字。没有记录、Compose 尚未结束或
原文超出预算时拒绝恢复。客户端检查回执中的草稿非空且确实改变。旧宿主不支持该操作，
不会降级为退格。`J` 退格恢复原文前同样检查大小。用数字键或面板再次采用相同文字时
保留已有撤回记录。

`J` 的继续输入在未完成 Compose 时拒绝且不取消 Compose，避免隐藏状态一次生成多个标量
而绕过长度预算；原生桥也拒绝超预算的 Continue 回执。取消、超时或失去回执都只说明
未获确认，不能解释为未执行；迟到成功不自动采用，不重试、不回滚。

原生草稿桥可以翻页选择候选，不暴露屏幕几何信息。输入语言、补全模式和翻译目标由独立的设置目标管理。原生桥不提供预测状态、词包、翻译请求及云登录。
系统提交、shell、文件与电脑控制不在当前目录中。

### 面板本地操作助手

从托盘打开“助手”窗口。斜杠命令在本地处理。普通消息只有启用[独立的助手模型](../assistant.md)
后才使用模型，云端连接还需要单独同意。对话仅保存在内存，关闭窗口即丢弃。

独立面板展开时，按下并松开 **F6** 可打开或切回助手。再按 **F6** 回到面板，原草稿和光标位置保留。
在 Linux 上，如果两个窗口重叠，可以点输入框露出的部分继续打字。要回到原来的候选区，请用 **F6**。
先按 **↓** 进入候选区，再用 F6 直接往返，数字键仍可采纳原来的候选，Linux 下按 **Ctrl+Z** 撤销。
如果在看助手时收到了新候选，回来按 **3** 会输入数字。要选新的第 3 条，先按 **↓**，看过预览再按 **3**。
改动草稿或中途切到其他应用后，也会回到编辑状态。新回复和提案会翻到正文开头。
切回助手后按 **Tab** 从原光标处继续写，也可点击输入框。助手的输入法预编辑不会盖住独立面板的原稿。
模型设置中用 **Tab / Shift+Tab** 前后切换字段，**Esc** 返回对话。对话中按 **Esc** 会关闭助手并丢弃对话，
要保留消息草稿请用 **F6**。**Shift+Enter** 不发送消息或应用设置。

F6 只在 Suzaku 窗口内生效。先完成输入法预编辑，关闭独立的面板设置窗口。
外部候选窗、待确认的原生编辑、悬浮球或隐藏的面板均不参与切换。回到外部应用仍需自行切换窗口。
切换焦点不会执行提案、取回暂存的键盘文字或替你上屏。
如果先前手动打开了独立面板，外部应用上屏后，可在键盘收起的空面板上点击「助手」查看结果，
再按 **F6** 回到原独立草稿。自动弹出的候选窗没有这个返回入口。

每次只能准备一项提案。无论来自斜杠命令还是模型，都需用户在对应位置单次确认。
候选窗只有在操作名称和授权按钮都能完整显示时才允许执行。若提示放大窗口，先放大并核对操作，再授权。

在助手的模型设置中，「已加载助手设置」表示读到了已有配置。「更改尚未应用」表示表单还有改动，
此时可以停用当前模型或撤销云端授权。应用后，等到「助手设置已保存」再依赖重启后的配置。
读写期间可以继续编辑消息，也可以准备本地命令。普通消息需等读写结束后再主动发送。
重新加载会立即取消旧提案，读取完成后会保留等待期间新建的本地提案。

**补全设置。** 在 Linux 上输入 `/completion` 查看当前模式，输入 `/completion deep` 切到深度续写，
或用 `/completion standard` 切回标准补全。提交后，**直接在助手窗口点击一次对应按钮**，无需切回目标应用。
按钮绑定当前提案、模式和设置版本。若显示正在等待，请先让输入设置完成同步。
切换前核对当前模式和目标模式，例如「标准补全 → 深度补全」。
查看只需 `suzaku.read`，切换模式使用独立的 `suzaku.completion`。

查看或选择已生效的模式时，助手显示确认过的状态，无需写入。模式变化时，面板通过 Linux 输入设置
通道只提交本次模式变更，并等待匹配的回执。若未获确认，请先核对当前模式再重新准备。
设置请求中不含草稿正文。模型开关、云端授权和文本提交仍然独立。`/mode` 用于查看草稿是否处于组合输入状态。

**输入语言。** 输入 `/input en`、`/input zh` 或 `/input ja` 后，在助手内确认。
Linux 面板经独立通道请求宿主保留草稿并切换语言，等待宿主确认。旧宿主会拒绝，不回退到可能清空草稿的切换方式。
原生命令 `/language` 仍然只读，`/language ja` 无效。

**翻译。** 输入 `/translate fr` 等命令，目标可以是 `en`、`zh`、`ja`、`ko`、`es`、`fr`、`de`、`pt`。
确认仅打开翻译工具并选好目标。请核对原文，再点击“翻译”发出请求。提案不能附带正文、发送翻译请求或采用译文。
本地命令 `/input` 和 `/translate` 均支持 `zh-Hans` 及其简写 `zh`。

**原生输入。** 准备提案，回到目标应用的公开输入框，再在不抢焦点的原生候选面板
点击“单次授权”。每次授权只取得该操作需要的 `suzaku.read` 或 `suzaku.edit`，
绑定实际显示的 host、context、revision 和提案代次；按下与抬起必须来自同一指针、
同一成功呈现的按钮。提案只消费一次，失败也不自动重试。

| 命令 | 准备的操作 |
| --- | --- |
| `/draft`、`/seed`、`/candidates`、`/language` | 读取当前渲染草稿、原始草稿、候选或语言 |
| `/revision`、`/count`、`/selected`、`/mode` | 读取草稿版本、候选数、零起始选中索引或组合状态 |
| `/kind N`、`/source N`、`/weight N` | 读取候选类型、来源或权重，界面索引 `N` 从 1 开始 |
| `/next`、`/previous`、`/select N` | 导航或选择候选，界面索引 `N` 从 1 开始 |
| `/page next`、`/page previous` | 选中相邻页第一项。`/select N` 仍从整个列表的第一项计数 |
| `/adopt` | 采用高亮候选继续编辑，翻页后无需换算编号 |
| `/adopt N` | 采用整个列表中的第 N 项继续编辑，编号从 1 开始 |
| `/undo` | 如果上一笔选词仍可撤回，恢复选词前的原文 |
| `/append TEXT`、`/replace TEXT` | 追加或替换为字面文本 |
| `/clear`、`/backspace`、`/continue` | 清草稿、宿主退格、延续输入流 |

命令不隐式 trim、拼接执行或解析 shell/JSON/Lese。`TEXT` 保留命令后第一个分隔空格之外
的所有空白；最多 1024 字节、256 个 Unicode 标量，不含控制字符。
确认预编辑的 Enter 不准备操作提案。在“候选”组选择“原始输入”可准备查看草稿，
选择“采纳续写”可准备 `/adopt`。回到目标输入框并单次授权后，采用的内容仍可编辑。
显示的候选清单和授权条都从 1 编号，`/selected` 仍返回从 0 开始的索引。候选不存在时保留提案并禁用授权。
完整的 4096 字节候选正文和编号可分页查看，不会发给助手模型。
在“编辑”中选择“撤回选词”请求单次撤回。面板无法提前看到宿主是否保留了原文。
如果撤回未获确认，请先检查当前草稿。

进入任一应用编辑窗口、隐私变化、失焦、断线、草稿更新、缩放或关闭窗口都会撤销
旧目标或旧手势；断线边界即使被最新帧邮箱合并也保留。自己输入框的已知上下文不会
被选作原生目标。原生会话与旧面板 `A`/`E` 操作互斥发送，已有输入队列不会被助手清空。
350 ms 确认期限不因主面板隐藏而暂停；取消和超时仅表示未确认，不表示没有发生编辑。

候选是否可用由输入队列单独决定。助手操作结束后，即使没有新帧也会重新核对忙碌状态，
保留其他输入队列的屏障，不重建草稿或结束手写笔画。具体边界和隔离测试见
[英文回归记录](../../history/2026-12/assistant-candidate-busy.md)。

助手使用当前主题、字体和界面语言。底部布局为授权条预留空间，短屏容不下时隐藏该条，
不覆盖屏幕键盘。只有支持不抢焦点主面板的 Linux 路径开放原生授权，其他平台不执行原生操作。
多步骤 Lese 脚本、云账号控制和自动提交不属于本轮入口。

助手消息和已聚焦的模型字段支持点按定位、方向键、Home、End、Backspace 和 Delete。
每次移动或删除一个 Unicode 标量，组合字符可能需要多次操作。预编辑文字在光标处显示，
不会覆盖后面的内容。窗口缩小到看不见输入框时，已确认的文字保留，未确认的预编辑清除，
回车不会发送消息或保存设置。需要查看对话时，正文和翻页优先于快捷按钮。
如果补全设置的写入回执丢失，读回同一个值只能更新显示，助手仍会提示未确认，不自动重发。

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
| 命名任务参数 | 最多 8 个不同名称，每个字符串最多 4096 UTF-8 字节，值合计最多 16 KiB，不含 NUL |
| 本地候选列表 | 不截断；最多 64 项、总计 4096 UTF-8 字节，超限拒绝 |
| 整次时限 | 默认 5 秒，允许 100–10000 ms；不因收到一帧而重置 |
| 宿主操作 | 最多 64 次；每个 request 的预算为 1–5000 ms，并受总时限约束 |
| Fuel | 官方 worker 初始 10000，由 evaluator 计量 |
| wire | start 128 KiB、request 64 KiB、规范序列化 request 内部 32 KiB、report 文本 128 KiB、外层接收 512 KiB |
| stderr | 分开排空、总量 64 KiB；不回显正文，超限失败 |

每个任务都用明确指定的绝对路径启动独立进程，清空继承环境。普通执行使用
`--serve`，采样执行通过能力检查后使用 `--profile-operations=v1 --serve`。
能力检查、握手、收发、EOF 和进程退出共用同一截止时间。Linux 优先使用独占本地流，
以便 worker 直接发送完整帧。流初始化失败时，在启动前改用管道。两种路径都限制读取大小并使用
非阻塞方式。失败时关闭描述符、停止本次进程组并回收子进程。不调用 shell、不搜索 PATH、
不自动下载或重试，不跨任务复用 worker。

worker 是用户选择的可信本机可执行程序，`env_clear`、Fuel 和权限目录都不是操作系统沙箱。
原生候选计算有输入和返回预算，但 Fuel 不能抢占任意 Rust 回调。脚本后续失败不会回滚
已经发生的进程内编辑。失败运行不输出成功结果，临时草稿或设置预演随运行丢弃。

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

本次升级的验证范围见 [0.5.2 记录](../../history/2026-12/leselang-052.md)。
[0.5.1 联调记录](../../history/2026-12/leselang-051.md)在同一份 Suzaku 源码上对照了 0.5.0 和 0.5.1。
[前一次验收](../../history/2026-12/leselang-050.md)保留了与
[0.3.7 对照](../../history/2026-12/leselang-037-highlighted-candidate.md)的范围。

以下命令要求两个已构建的可执行程序，并严格核对 worker 版本和能力声明摘要。
每个[随附示例](../../../examples/leselang)都要有测试。测试会比较普通执行和开启计时后
两种诊断版本的结果，还会从每个场景中撤掉一项必要授权，确认不返回部分结果。
离线构建工具还会用指定源码复核接口、生成的脚本和嵌套调用。

```sh
python3 -B scripts/test-leselang-integration.py \
  --tool /absolute/path/to/suzaku_tool \
  --worker /absolute/path/to/leselang-agent-worker
```

### 历史验收记录

以下验收使用当时的[上游提交 `1122a92`](https://github.com/Team-silvortex/leselang/tree/1122a926b1aa80973dc526dc17180d39ff1fa577)。
后续[上游升级记录](../../history/2026-12/leselang-upstream-refresh.md)单独保留。旧结果不涵盖本次设置预演或助手确认。

2026-12-02 的输入操作专项验收：默认与无 GPU 构建下，库测试分别 62/62，CLI 测试分别
13/13；受控 worker 夹具 7/7；当时的官方 worker 互操作 26/26。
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

[12 月 13 日的接入反馈](../../history/2026-12/leselang-consumer-feedback-2026-12-13.md)记录了用辅助函数读取五行候选的方法，并附有只需官方 worker 即可运行的最小复现。

可查阅[官方标量宿主协议](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/docs/operations-host-protocol.md)、
[升级说明](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/docs/versioning.md#upgrade-from-051-to-052)、
[应用接线](../../../src/leselang.rs)和 [CLI](../../../src/bin/suzaku_tool/leselang.rs)。

Suzaku 要求 Serde `^1.0.229` 和 serde_json `^1.0.151`。LeseLang 0.5.2 的 worker 和
接口库要求 Serde `=1.0.228` 和 serde_json `^1.0.157`。两套上游锁文件均选用
serde_json `1.0.157`。单独构建 worker 无需改动 Suzaku 的锁文件。

助手提出类型明确的操作，由输入或设置宿主负责确认和回执。CLI 无法接入原生输入会话执行脚本。
