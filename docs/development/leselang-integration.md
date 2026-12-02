# Suzaku 的 LeseLang 离线接入

`suzaku_tool leselang` 通过同组织 LeseLang 的官方 `lese.operations` 协议执行有界脚本。
每次运行创建独立内存草稿，复用 Suzaku 的英中日候选与语言选择，不连接日常 IBus、
面板、模型服务、云账号或个人配置。当前运行传输仅支持 Linux。

这不是模型 API。LeseLang 负责编译、类型检查、Fuel 和 Effect 调度，Suzaku 负责操作目录、
显式权限、草稿 revision、原生操作和实际结果。脚本不能增加权限，也没有系统提交、
按键、shell、文件读写或网络操作。

## 构建与运行

离线工具不需要 `gpu` 特性，不创建窗口或初始化 GPU，也没有新增 Cargo 依赖：

```sh
cargo build --locked --no-default-features --bin suzaku_tool
target/debug/suzaku_tool leselang describe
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
```

首个例子返回本地候选；第二个切到简体中文、输入 `nihao`、选择第 0 项，再读取草稿。
成功报告同时包含 evaluator 返回值和 Suzaku 实际观察的 `seed`、`draft`、`language`、
`revision`、候选正文及已执行操作数。选择只改变本次草稿，不向其他应用提交。

默认没有授权，`--allow` 可重复指定不同权限。文本也可通过 `--text-file FILE` 注入，
不能与 `--text` 并用。以 `--` 开头的字面文本使用 `--text=--help` 这样的附着形式，
空草稿可写成 `--text=`；这些内容不是命令行选项或权限。文本作为宿主数据，不拼进 Lese 源代码。不要把私人正文放到可能
被记录的命令行参数里。脚本和文本文件都必须是有界 UTF-8 普通文件，不接受最终路径符号链接。

## 应用操作目录

| 操作 | 结果 | 所需权限 |
| --- | --- | --- |
| `suzaku.revision()` | 当前草稿 revision，integer | `suzaku.read` |
| `suzaku.draft.read()` | 当前选中候选渲染的草稿，string | `suzaku.read` |
| `suzaku.candidates.list()` | 当前候选正文，string_list | `suzaku.read` |
| `suzaku.language.read()` | 当前语言 ID，string | `suzaku.read` |
| `suzaku.draft.replace(text, revision)` | 编辑后的 revision，integer | `suzaku.edit` |
| `suzaku.candidates.select(index, revision)` | 选择后的 revision，integer | `suzaku.edit` |
| `suzaku.language.set(language, revision)` | 切换后的 revision，integer | `suzaku.language` |

命名参数 `text`、`language` 为 string，`index`、`revision` 为 integer。
源程序使用命名参数和整数表达式。
wire 的 integer 是规范十进制字符串，不使用可能丢失精度的浮点 JSON 数字。

写操作必须携带当前 revision，每次成功写入递增，重复写相同值也会使旧 revision 失效。
非法语言、越界索引、旧 revision 或多余参数显式失败，不沿用引擎底层的静默 no-op。
草稿替换复用语言引擎的 seed 归一化，不能视为保留全部空白的通用文本编辑器。
候选取 `Candidate.text`，不采用包含装饰的显示标签。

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
```

CI 另行执行 `--no-default-features` 的严格 Clippy、库与工具回归及工具构建，
保留完整特性的原有门禁；共享主题、字体和语音状态类型不要求 GPU，旧 GPU 类型路径继续兼容。

真实 evaluator 互操作需显式指定两个已构建的程序，不在缺失依赖时跳过或下载：

```sh
python3 -B scripts/test-leselang-integration.py \
  --tool /absolute/path/to/suzaku_tool \
  --worker /absolute/path/to/leselang-agent-worker
```

源码级参考：[官方标量宿主协议](https://github.com/Team-silvortex/leselang/blob/1122a926b1aa80973dc526dc17180d39ff1fa577/docs/operations-host-protocol.md)、
[应用接线](../../src/leselang.rs)、[CLI](../../src/bin/suzaku_tool/leselang.rs)。

直接 Rust 嵌入目前被两项目的 Serde 约束冲突阻断：Suzaku 为 `^1.0.229`，该 LeseLang
提交固定 `=1.0.228`。本轮保留各自依赖与锁文件，使用官方跨进程协议，不复制或修改语言运行时。
未来接实际面板/宿主还需绑定接收者、焦点、隐私、授权撤销和展示 revision；本次离线测试
不代表这些桌面输入链路已经完成，也不会自动开放提交权限。
