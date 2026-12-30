# Suzaku 功能网络与成熟度索引

[English source](../functional-network.md) · 简体中文参考

[开发手册](development/README.md) · [操作目录与目标](development/leselang-integration.md#操作目录与目标) · [按关系查询](#查询与维护)

这里用于定位功能的状态拥有者、实现路径和验证入口；完整评分与证据以
[functional-tensor.json](../functional-tensor.json) 为准。模块依赖详见
[架构手册](development/architecture.md)，运行验证见[测试手册](development/testing.md)。

源码变化见[版本目录](releases/README.md)，当前 Linux 下载见 [0.12.0 发布说明](../releases/0.12.0.md)。
[0.11.0](../releases/0.11.0.md) 是直接回退版本，也是张量中 R16 所记录的历史样例。
逐批词库扩充、旧测试结果和早期网络快照已归入
[重整前完整记录](../history/2026-10/pre-reorganization/functional-network.md)，不作为当前状态说明。
文档整理前的快照及全部原始证据保存在[历史张量](../history/2026-10/pre-reorganization/functional-tensor.json)。
八语界面行为见[界面语言](interface-languages.md)，对应回归范围见
[界面完善记录](../history/2026-10/interface-localization.md)与
[输入法错误提示记录](../history/2026-10/interface-diagnostics.md)，以及
[提示可用性记录](../history/2026-10/feedback-usability.md)与
[报告详情记录](../history/2026-10/report-details.md)。扩充译文和自动化覆盖不自动提高成熟度评分。

## 当前能力索引

当前数据包含 **10 个架构域、92 个功能、78 个实现切片、109 条有效关联**。
每条关联有四个评分槽位，展开为 **436 条 COO 记录**。另有 41 条契约关系和 334 条证据记录，包含[混合候选和 37 次真实生成](../history/2026-12/android-hybrid.md)、[分段选词与停止手势的离线复测](../history/2026-12/android-hybrid.md#keeping-a-partial-choice-when-the-keyboard-changes)、[展开候选与拼音分段选词](../history/2026-12/android-expanded-candidates.md)、[本机模型回放与拼音纠错](../history/2026-12/android-typing-replay.md)、[触控与恢复检查](../history/2026-12/android-ergonomics.md)、 [LeseLang 0.5.2 对照](../history/2026-12/leselang-052.md)及此前的 [K50 真机模型与本地输入对照](../history/2026-12/android-live-input.md)。
[0.12.3 校准](../history/2026-12/input-contracts-0.12.3.md)从 87 条扩至 105 条。[12 月 29 日复核](../history/2026-12/reading-and-resuming.md)保留这 105 条评分，新增四条可读性与局部改稿记录。F56 是 Android 总入口，按 F91 查可见动作，按 F92 查选一部分后继续编辑，按 R41 单查后续委托设想。

### 四个轴如何读

`T[a, f, i, m] = 0..4 | null`：架构、功能、实现、成熟度维度。
JSON 按 `(a,f,i)` 分组，`m=[I,T,V,O]`；实现记录平台范围、源码和测试，关联记录限制与证据。

| 维度 | 评估对象 | 读取边界 |
| --- | --- | --- |
| I 实现闭环 | 接口、真实路径和失败处理是否接通 | 源码闭环不等于完整产品验收 |
| T 自动化回归 | 从静态/单元入口到专项执行记录 | 历史运行只覆盖其时间、代码与测试范围 |
| V 真实环境验收 | 平台、应用、设备及长期使用 | 当前各格为 `null`，不能从隔离测试推断真人验收 |
| O 交付准备度 | 构建、维护、产物及升级回退 | 精确版本回执另列，不自动覆盖所有实现切片 |

评分是人工序数评估，不是概率或完成百分比；不取平均，也不用 I/T 抵消 V/O 缺口。
缺失坐标表示未枚举或不适用，不能补 0；已有坐标的 `null` 表示未知，不是失败。
`parents` 表示功能拆分。schema v2 增加契约关系，仍无法单凭这些记录确认精确快照的验收。
继续禁止 I4、T4、V>0、O≥3。版本发布不会自动提高评分。

### 如何看契约关系

R 编号记录提供方、使用方和依赖边界。`implemented`、`preview`、`planned` 描述关系状态，
不代表成熟度或运行许可。`hard`、`soft`、`research` 描述依赖类型。
证据分 D 设计、I 实现、R 回归、A 产物、X 联调、F 现场验证，各有自己的范围。
`prerequisites` 描述计划前置条件，运行时可以有循环。详见[关系与证据](../functional-network.md#relationships-evidence-and-selected-work)。

先从[重新校准记录](../history/2026-12/functional-network-recalibration.md)了解 v2，
再看[手机设置提议](../history/2026-12/lese-keyboard-settings.md)和[版本回归](../history/README.md#version-checks)。
桌面和手机的操作集合有重叠，实际支持范围按[各目标清单](development/leselang-integration.md#操作目录与目标)核对。

### 架构切片

| 架构 | 责任 | 典型功能 |
| --- | --- | --- |
| A01 Linux 原生输入与宿主 | 事件、用途分流、草稿、提交与宿主确认 | F08–F15、F42、F69 |
| A02 引擎、状态与候选策略 | 组合、混排、预算、偏好、快捷键 | F20–F21、F65–F66、F68–F69 |
| A03 语言与离线词库 | EN/ZH/JA、有界长稿、词库与扩展包 | F15–F19、F57–F59、F64、F67 |
| A04 模型与异步任务 | 配置、授权、发现、取消、校验、回退与独立助手连接 | F22–F28、F34、F71、F74、F81、F90 |
| A05 IPC 与伴随一致性 | 快照、动作、ACK、目标版本、显示租约与原生操作回执 | F14、F29–F30、F65、F72 |
| A06 面板交互与工具 | 独立编辑、手写、语音、LeseLang 脚本、助手提议与 worker 发现 | F31–F35、F70–F71、F75、F88–F89 |
| A07 呈现、窗口与本地化 | 窗口、外观、候选浏览、定位与底部模式 | F05、F13、F36–F41、F60–F62、F91 |
| A08 配置、数据与持久化 | 异步保存、路径、备份、恢复、锁和独立助手配置 | F42–F49、F71、F79–F80 |
| A09 生命周期、运维与交付 | 单实例、激活、释放、退出、诊断、分发和平台身份预览 | F01–F04、F06–F07、F50–F53、F73 |
| A10 跨平台适配 | IMK、TSF、Android 和自动布局策略 | F54–F56、F63、F76–F78、F81–F87、F91–F92 |

## 当前 Rust 模块与职责

主程序是单个 Rust crate，不是多库架构；显式 LeseLang 入口可启动独立 evaluator 进程。入口是
[lib.rs](../../src/lib.rs)；早期[概念地图](../../src/00-Map.md)不与当前目录逐项对应。

| 模块 | 拥有的责任 | 主要边界 |
| --- | --- | --- |
| [ime](../../src/ime.rs) | 组合状态、候选、采用/提交、预测 worker 与偏好接线 | 不以候选生成代替系统提交 |
| [languages](../../src/languages/mod.rs) | 三语解码、词句补全与局部长稿 | 使用冻结词库，不拥有 HTTP 模型实现 |
| [lexicon](../../src/lexicon.rs) / [packs](../../src/lexicon/packs.rs) | 有序数据契约、包管理与启动快照 | 不执行包代码，不在按键路径读包文件 |
| [prediction](../../src/prediction/mod.rs) | 版本化输入预测、取消与预算协议 | 返回完整草稿替换，不是提交命令 |
| [model](../../src/model.rs) | 本地/云部署、发现、HTTP 提供器 | 直接使用预测协议，prompt/policy 仍含语言策略 |
| [languages/translation](../../src/languages/translation.rs) | 显式翻译协议、worker 与结果校验 | 与输入预测协议分开 |
| [ime_host](../../src/ime_host.rs) | 宿主会话、FFI、装配和 Linux 偏好生命周期 | 其他宿主不自动继承 Linux 验收 |
| [platform](../../src/platform/mod.rs) / [IBus 桥](../../src/linux/ibus_engine_bridge.c) | 系统事件、隐私、IPC、输出及平台适配 | 平台实现不是完全可互换的纯接口 |
| [panel](../../src/bin/panel.rs) / [GPU](../../src/ime/gpu/mod.rs) | 原生镜像、独立编辑、工具和呈现 | 面板与宿主分别持有引擎状态 |
| [preferences](../../src/preferences.rs) / [data](../../src/data.rs) | 频率、文件 worker、配置备份和安全文件操作 | 偏好、个人词包和配置备份是不同数据集合 |
| [shared_services](../../src/shared_services.rs) | 共享云会话的独立内存门禁和既有任务包装 | [接入准备](development/silvortex-service-interface.md)，未接生产登录或模型调用路径 |
| [leselang](../../src/leselang.rs) | 官方 worker v4 的离线标量宿主与独立草稿 | [显式 CLI 接入](development/leselang-integration.md)，不等于真实桌面控制或云模型能力 |

模型规范入口为 `suzaku_map::model`；旧 `languages::model` 仅公开转导出，
私有 [model/legacy.rs](../../src/model/legacy.rs) 承担旧联想接口与英文工厂兼容。
`model/translation.rs` 是 `TranslationProvider` 的 HTTP 实现；
共享部署不表示预测和翻译共用一种任务协议。
云端配置的离线预检、临时单次测试与显式协议配置档见[模型服务](model-providers.md)；
一次官方英文请求的范围与延迟记录见[接口验证](../history/2026-11/model-api-configuration.md)，
不代表默认实时输入预算或日常宿主已验收。
设置中的“配置路径与指南”与 `model guide` 共用八语只读指引；`model paths` 不读文件，
只有显式 `model check --credentials` 检查当前进程的凭据格式，不检查宿主或自动读取钥匙串。
`model setup` 提供离线终端逐项配置，预览后明确保存并拒绝覆盖并发修改；不自动授予云端授权、
读取密钥或测试服务。它不替代宿主凭据注入和托盘重载，也不是图形字段编辑器。
显式低推理档与 Sol/Astra 三语候选链实测见同一接口验证记录。后续窄修覆盖无类型日语名词
扩展分类及在途云请求取消；不把 5000 ms 预算内的单样例通过当作默认实时体验或通用质量验收。
独立面板标题反馈读取自身预测状态，失败而候选未变也重绘；IBus 托盘仅展示按需读取的宿主快照，
不把本地同文加权称为新 AI 候选，也不把私密上下文的 Disabled 说成等待输入。
独立面板的模型候选刷新会作废旧画面；数字采用和 Enter 发送须等待有效呈现，不排队重放。
Enter 优先尊重明确选中项，未选择仍用主候选；外部发送失败保稿，不回退改发首项。
独立面板的 D/R 信号调试同步候选与呈现，不重播草稿或取消翻译；重复已校准信号保持状态，
原生输入上下文不发替换命令。首次校准与活动插件变更仍须刷新，不按快照相等猜测无操作。

离线包入口仍为 `lexicon::packs`：私有 `format` 校验数据，`catalog` 合并目录，
`store` 管注册表事务，`runtime` 冻结进程快照。
当前可选目录为 **25 包（EN 8 / ZH 8 / JA 9）**；最多安装 **16 包**，禁用仍占名额。
浏览不等于安装；宿主和面板分别正常重启后读取变更，不支持热加载。
包契约与制包步骤见[离线包说明](data/offline-packs/README.md)和 [SDK](sdk/offline-packs/README.md)。

[Cargo features](../../Cargo.toml) 目前是 `default = []`、`linux-ibus → gpu`，
[build.rs](../../build.rs) 还编译平台桥。共享库与离线工具可用 `--no-default-features` 构建，
字体、主题及语音状态不依赖渲染器，GPU 原类型路径保留兼容重导出。
CI 保留 `--all-features` 门禁，并额外检查无 GPU 组合；它不替代原生平台运行验收，
也不表示已经拆成独立 crate。

## 运行时路由

Linux 先显示本地候选，再按授权加入经校验的模型结果。Android 默认分开显示两种来源，切换时保留拼写。混合模式给 AI 预留首位，旁边的本地词随时可选。
IBus 原生草稿归宿主，独立草稿归面板。Android 的写作工作区和助手问题也各自持有内容。
显示租约只协调候选呈现。请求能否显示、任务是否结束、资源何时释放和目标是否已写入各有自己的依据，见[异步生命周期表](../history/2026-12/input-contracts-0.12.3.md#asynchronous-work-and-editor-ownership)。

下图与[英文图源](../functional-network.mmd)采用相同的节点和连接。虚线仅表示尚未接入产品的共享平台预览。

```mermaid
flowchart TB
    subgraph DESKTOP["Linux 输入"]
        APP["目标编辑器"] -->|R01 和 R04 输入边界| HOST["IBus 草稿"]
        DATA["R14 偏好与 R15 词库包"] -->|本地策略| MIX
        HOST -->|R02| MIX["本地候选"]
        MIX -->|R03 按需启用| PREDICT["桌面预测"]
        PREDICT -->|R33 有效结果| MIX
        MIX -->|R05 显示租约| PANEL["面板展开标签 R39 或系统候选条"]
        PANEL -->|采纳或撤销| HOST
        HOST -->|R17 明确上屏| APP
        PANEL -->|独立草稿| STANDALONE["独立编辑器"]
        STANDALONE -->|独立请求| PREDICT
        PREDICT -->|对应结果| STANDALONE
        STANDALONE -->|核对目标| HOST
    end
    subgraph PHONE["Android 个人试用"]
        FIELD["当前输入框"] -->|R18 输入策略| IME["键盘"]
        IME -->|R20 按键与 R38 控件| ROW["本地、纯 AI 或混合"]
        IME -->|R22 输入授权| AI["R24 模型请求"]
        AI -->|有效结果| ROW
        ROW -->|R25 选词或 R40 分段| IME
        ROW -->|R26 预览| FAN["轮盘"]
        FAN -->|随打采纳| IME
        IME -->|打开长文| WRITE["R27 工作区"]
        FAN -->|采纳到工作稿| WRITE
        WRITE -->|选好范围后点按| AI
        WRITE -->|明确请求写入| FIELD
        IME -->|用户选择| FIELD
        IME -->|R28 独立会话| CHAT["键盘助手"]
        CHAT -->|R30 审阅后应用| PREFS["本机设置"]
    end
    STANDALONE <-->|R32 只移交焦点| DESKCHAT["R06 桌面助手"]
    DESKCHAT -->|R07 保存设置| STORE["私有配置"]
    DESKCHAT -->|R08 审阅| PLAN["单项提案"]
    PLAN -->|R09 单次授权与回执| HOST
    CLI["Linux 命令行"] -->|R11 检查| CAPS["worker 能力"]
    CLI -->|R10 本次授权| WORKER["Lese worker"]
    WORKER -->|R31 仅预览| TEMP["隔离状态"]
    LOGIN["R12 登录预览"] -.->|独立任务授权| GATE["R13 网关预览"]
```

IBus 按本页数字采纳，空格继续编辑，回车提交。直接点击系统候选可立即上屏。Android 随打按回车通常保留原拼写。智能模式可以采用短转换，混合模式在没有合格的智能首选时还可采用本地首选。
在写作区点选只改工作稿，「写入」「替换拼写」「替换选区」或明确选择「再写入」才请求写回原框。「核稿」只打开草稿。宿主回执和接收应用保存正文是两个阶段。
Linux 偏好由宿主和后台 worker 协调；含 key 的指纹文件仍敏感，清除须等完成确认。

### 按契约查找

41 条契约中，36 条有对应实现，R12–R13 处于预览，R36–R37 和 R41 仍属规划。R35 记录的是门禁正确阻止放行。

| 契约 | 操作与完成条件 |
| --- | --- |
| R01–R02 | IBus 检查输入用途与目标。语言引擎为当前草稿生成本地候选。 |
| R03–R04 | 模型结果必须匹配原请求和当前草稿。进入私密框即撤销旧结果的显示资格。 |
| R05 | 原生候选窗实际绘制有效版本后才持有显示租约。 |
| R06–R07 | 助手回复和配置落盘有各自的时限、状态和回执。 |
| R08–R09 | 操作提案需要审阅，原生编辑还要单次授权和同一连接的回执。 |
| R10–R11 | [0.5.2 与 0.5.1](../history/2026-12/leselang-052.md) 的能力描述相同。用 `--version` 确认版本。兼容性检查不授予操作权限。脚本需核对最终报告、两个输出流结束和进程退出。 |
| R12–R13 | 平台登录与候选、翻译的授权分别核对。应用助手未接入该网关。 |
| R14–R15 | 清除本地偏好要等待对应回执。词库包变化在各进程下次启动时生效。 |
| R16 | 保留 0.11.0 的独立交付回执。 |
| R17 | 核对完整候选与当前目标后才能提交。 |
| R18–R20 | [触控与恢复记录](../history/2026-12/android-ergonomics.md)区分收起和缩成球，核对输入框、拼写、页码与仍按住的键。跨输入框不移交草稿。[连接重建时](../history/2026-12/android-composition.md#when-the-caret-stays-put-through-a-turn)，光标没动也可能已经换了组字范围。即使没有列表可展开，[向下拖动](../history/2026-12/keyboard-readback.md#pulling-on-a-word-without-opening-a-list)也不应选中当前词。 |
| R21–R23 | 桌面密钥环、手机任务授权和离线导入分别确认。生成分享码不能证明已导入。 |
| R24–R25 | 候选只属于当前草稿。用回车采纳候选时，按下与松开时须为同一条完整可见的首选。按住发送时编辑会取消这次发送。[双手选词和按字母](../history/2026-12/android-ergonomics.md#selecting-a-word-with-the-other-thumb-already-down)按松手顺序生效，新拼写要能继续编辑。 |
| R26–R27 | 轮盘比较分支。「长文」内采纳只改工作稿，写回原框需要另行点按。 |
| R28–R29 | 打开语言菜单会中断收音。[听写复测](../history/2026-12/keyboard-readback.md)检查了转写未完成时插入按钮保持禁用。图片与文字操作避开原贴纸网格。[独立应用](../history/2026-12/android-ergonomics.md#an-editor-in-a-different-app)已核对拒收和单张 PNG 的临时读取权限。接收应用可能立即发送已接受的图片。 |
| R30–R31 | 手机只接受当前提案的确认。Linux 脚本预览只改临时状态。 |
| R32–R33 | 桌面焦点返回与长句采纳都会复核候选身份。 |
| R34–R35 | [0.12.0](../releases/0.12.0.md) 有发布回执。[0.12.3](../history/2026-12/input-contracts-0.12.3.md#build-and-evidence-boundaries) 汇总失败。 |
| R36–R37 | [AI Tune 与词库分发](../history/2026-12/input-contracts-0.12.3.md#decisions-still-open) 各自需要明确授权，目前只有设计记录。 |
| R38–R39 | [键盘和桌面](../history/2026-12/reading-and-resuming.md)分别核对可见文字和完整触控范围。[长转写预览](../history/2026-12/keyboard-readback.md#what-the-editor-could-still-show)还要给原输入框留出完整的光标行。在[短窗口](../history/2026-12/in-flight-edits.md#short-input-windows)打开指令后，要看到整个空格键。[缩放中的桌面面板](../history/2026-12/in-flight-edits.md#keeping-a-candidate-in-view)保留读到的候选，松开先前的按压不会写入。高度不足时，[看不清的细条](../history/2026-12/in-flight-edits.md#a-clickable-strip-with-no-readable-word)不能当作候选。[长句换行](../history/2026-12/keyboard-readback.md#when-the-last-line-gets-cut-off)要看清第二行下沿。 |
| R40 | 选词后保留前缀，或在写作区保留采纳的段落。返回时检查剩余文字。[周四改周五](../history/2026-12/in-flight-edits.md#changing-thursday-to-friday)的试写保留了修改，再次续写由作者点按发起。改稿后按住的操作失效，[写入结果不明](../history/2026-12/in-flight-edits.md#two-insertions-before-the-next-report)时不会自动重试。 |
| R41 | [把余下的改稿交回去](development/writing-decisions.md#把改稿交回助手)仅为设计方向，没有执行证据。 |

## 功能分组与实现入口

下表覆盖 F01–F92。同一个功能可能涉及多个架构模块。
具体实现范围、各格评分和证据用 `--slice F编号` 查询。

| 分组 | 功能 | 实现入口与边界 |
| --- | --- | --- |
| 启动与生命周期 | F01 单实例启动 | [instance](../../src/bin/panel/instance.rs)；重复启动唤出现有实例 |
| | F02 宿主服务联动 | [service](../../src/bin/panel/input_method_service.rs)；仅管理已注册服务 |
| | F03 激活并记录原输入法 | [input_method](../../src/bin/panel/input_method.rs)；就绪后切换并确认 |
| | F04 释放并恢复原输入法 | 同上；尊重用户已手动切走的输入法 |
| | F05 显隐、收球与关闭到托盘 | [windowing](../../src/bin/panel/windowing.rs)；隐藏不自动提交 |
| | F06 安全退出与停止宿主 | [service](../../src/bin/panel/input_method_service.rs)；恢复/停止失败须报告 |
| | F07 分层状态诊断 | [suzaku_tool](../../src/bin/suzaku_tool.rs)；注册文件不等于运行就绪 |
| 原生输入与草稿 | F08 输入事件和用途分流 | [IBus 桥](../../src/linux/ibus_engine_bridge.c)；密码等用途绕过组合 |
| | F09 Compose与死键 | [Compose](../../src/linux/ibus_compose.inc.c)；未完成序列不进模型 |
| | F10 连续原文草稿 | [宿主](../../src/ime_host.rs)与[输入事件](../../src/ime/editor.rs)，空格和标点保留草稿 |
| | F11 导航、选择与采用 | [引擎](../../src/ime/core_engine.rs)；页内数字选择，字面数字另有入口 |
| | F12 单步补全撤回与清稿 | [IBus 桥](../../src/linux/ibus_engine_bridge.c)；不撤销应用已接收正文 |
| | F13 完整候选精确提交 | [宿主](../../src/ime_host.rs)；装饰与省略标签不进入正文 |
| | F14 目标、焦点与隐私隔离 | [原生同步](../../src/bin/panel/native_sync.rs)；旧动作不跨目标 |
| 语言与候选 | F15 输入语言注册与切换 | [语言注册](../../src/languages/mod.rs)；输入/UI/翻译语言独立 |
| | F16 英文词前缀补全 | [english](../../src/languages/english.rs)；有限词库，保护原文 |
| | F17 英文下一词与句子续写 | 同上；固定语境不是通用语法分析 |
| | F18 中文拼音与已转换前缀续写 | [中文转换](../../src/languages/chinese.rs) · 有限词库内的全拼、[整词与简拼](../../src/languages/chinese/whole.rs)及续写 |
| | F19 日文罗马音与假名转换 | [japanese](../../src/languages/japanese.rs)；无完整形态分析器 |
| | F20 词句混排、权重与来源 | [candidate_mix](../../src/ime/candidate_mix.rs)；IBus 最多 12 项，每页 6 项 |
| | F21 信号降级与确认门控 | [core_engine](../../src/ime/core_engine.rs)；不表示已接入 XR 设备 |
| 模型与异步任务 | F22 模型配置和显式云授权 | [model](../../src/model.rs)；不暗中切到云端 |
| | F23 本机模型自动发现 | [runtime](../../src/model/runtime.rs)；发现不等于可按期生成 |
| | F24 模型状态与显式探针 | [模型 CLI](../../src/bin/suzaku_tool/model.rs)；区分状态和实际请求 |
| | F25 显式本地模型预热 | 同上；用户显式触发 |
| | F26 异步防抖与过期任务取消 | [预测线程](../../src/ime/prediction.rs)采用[自动或固定等待](model-providers.md#调整等待时间)，排队过期的草稿不再发送。[独立面板](../history/2026-12/panel-prediction-ownership-0.11.8.md)自行请求联想，立即撤销可[复用已完成的候选](../../src/ime/core_engine.rs)。 |
| | F27 模型结果验证与候选合并 | [协议](../../src/prediction/mod.rs)和[草稿规则](../../src/prediction/policy.rs)约束前缀和新增文字。[中日文采纳](../../src/ime/adoption.rs)保留已选文字。引用内容仍需核对。 |
| | F28 模型失败、关闭与隐私回退 | Linux 的[传输](../../src/model/transport.rs)失败、[深度续写只补标点](../history/2026-12/cloud-adoption-0.11.8.md)时仍可使用本地候选。 |
| 面板与工具 | F29 原生镜像与系统候选回退 | [显示租约](../../src/bin/panel/native_presentation.rs)；失效恢复系统显示 |
| | F30 屏幕键盘续写与ACK屏障 | [native_typing](../../src/bin/panel/native_typing.rs)；等完整宿主结果再续写 |
| | F31 独立编辑与确认发送 | [controller](../../src/bin/panel/controller.rs)；失败保留草稿 |
| | F32 有限手写与结果回填 | [handwriting](../../src/bin/panel/handwriting.rs)；非通用 OCR |
| | F33 语音工具与转写回填 | [Linux 桥](../../src/linux/speech_bridge.c)；Linux 仍为模拟链路 |
| | F34 八语模型翻译 | [翻译](../../src/languages/translation.rs)；需模型，无离线词库翻译 |
| | F35 工具采用、取消与失效 | [工具控制](../../src/bin/panel/translation.rs)；回填不是提交 |
| 呈现与设置 | F36 内容缩放与窗口适配 | [windowing](../../src/bin/panel/windowing.rs)；尺寸与命中同步 |
| | F37 非功能区拖动与吸边 | [controller](../../src/bin/panel/controller.rs)；功能区不做拖拽背景 |
| | F38 朱雀与其他主题 | [brand](../../src/ime/gpu/brand.rs)；不改变输入语言 |
| | F39 清晰文本与字体回退 | [font_raster](../../src/bin/panel/font_raster.rs)；依赖系统字体 |
| | F40 设置布局与窗口装饰 | [settings_scene](../../src/ime/gpu/settings_scene.rs)；保留应用关闭入口 |
| | F41 八语界面本地化 | [ui](../../src/ui.rs)；静态资源，不翻译用户草稿 |
| | F42 多入口设置同步与确认 | [prediction_settings](../../src/bin/panel/prediction_settings.rs)；刷新不是保存 ACK |
| 数据与恢复 | F43 XDG路径与数据状态 | [paths](../../src/data/paths.rs)；不扫描输入数据或模型目录 |
| | F44 设置保存和模型重载 | [control](../../src/ime_host/control.rs)；异步 I/O 后再校验应用 |
| | F45 白名单配置备份 | [backup](../../src/data/backup.rs)；不含正文、权重或密钥值 |
| | F46 备份验证与恢复预览 | 同上；裸 restore 只预览 |
| | F47 配置恢复与失败回退 | 同上；双文件不是断电原子事务 |
| | F48 打开数据目录 | [data](../../src/data.rs)；失败返回路径，不重启文件管理器 |
| | F49 运行锁与维护锁 | [files](../../src/data/files.rs)；不夺锁或杀个人进程 |
| 交付与其他平台 | F50 Linux分发包构建 | [package-linux](../../scripts/package-linux.sh)；不带模型或个人数据 |
| | F51 包内容与文档链接验收 | [包检查](../../scripts/test-linux-package.sh)；SHA256 不是来源签名 |
| | F52 安装、注册、升级与移除 | [注册命令](../../src/platform/linux_ime_command.rs)；安装不自动激活 |
| | F53 分层CI与发行门禁 | [CI](../../.github/workflows/ci.yml)；精确提交、分层验收 |
| | F54 macOS原生IMK实验 | [macOS](../../src/platform/macos_ime.rs)；原生运行须单独验收 |
| | F55 Windows TSF预留 | [Windows](../../src/platform/windows_ime.rs)；尚无原生提交闭环 |
| | F56 Android原生IME实验 | [Android 键盘](android/README.md)、[离线编辑器](../../src/ime/editor.rs)、[共享会话](../../src/ime/offline.rs)、[JNI 和设备验证](android/development.md)、[候选来源](android/smart-mode.md#混合候选) |
| 离线包 | F57 离线包契约与小型SDK | [SDK](../../sdk/offline-packs/suzaku_pack.py)；仅纯数据 |
| | F58 离线包安装和注册表事务 | [pack CLI](../../src/bin/suzaku_tool/pack.rs)；显式启停与原子持久化 |
| | F59 启动冻结扩展词库 | [packs/runtime](../../src/lexicon/packs/runtime.rs)；需各进程重启 |
| 交叉能力 | F60 原生候选展开、分页与六槽操作 | [下拉或点击展开](ibus-candidates.md)。[滚动](../../src/bin/panel/candidate_list.rs)保留原数字页，[点选](../../src/ime/gpu/panel_scene_native_candidates_block.rs)用原序号。 |
| | F61 光标跟随与屏幕避让 | [native_position](../../src/bin/panel/native_position.rs) 按整块显示器的边界定位。参见[候选区高度变化与延迟实测](../history/2026-12/candidate-latency-0.11.7.md)。 |
| | F62 底部屏幕布局 | [bottom_layout](../../src/bin/panel/bottom_layout.rs)；覆盖窗口，不保留系统区域 |
| | F63 平台探测与自动布局 | [panel_layout](../../src/platform/panel_layout.rs)；手动覆盖优先 |
| | F64 长草稿局部续写 | [有界转换](../../src/languages/draft.rs)保留完整前缀。日文长稿仅在明确采纳后转换新输入的读音，最多 256 个字符。 |
| | F65 候选字节预算与索引一致 | [companion](../../src/ime/companion.rs)；裁真实列表，不只裁标签 |
| | F66 偏好频率学习、衰减与清除 | [preferences](../../src/preferences.rs)；只给已有候选加权 |
| | F67 词库数据与算法解耦 | [lexicon](../../src/lexicon.rs)；有限 fallback，不是模型质量证明 |
| | F68 人机工程学快捷键方案与组合配置 | [快捷键](shortcuts.md)跟随焦点，在[独立面板](shortcuts.md#独立面板候选键盘操作)按 ↓ 可进入数字选词。 |
| | F69 输入偏好文件存储与恢复 | [persistence](../../src/ime_host/persistence.rs)；Linux 默认持久化，其他宿主仍内存 |
| LeseLang | F70 独立草稿和设置预演 | [操作与任务](development/leselang-integration.md#操作目录与目标) |
| 助手 | F71 模型无关的对话和提议 | [桌面助手](assistant.md)和[手机助手](android/assistant.md)各自管理授权与确认。[K50 实测](../history/2026-12/android-live-input.md#typing-with-the-regular-prompt)覆盖对话和三次设置预览，未确认执行。Silvortex 托管助手仍待验证。 |
| 原生操作 | F72 原生 Lese 操作与回执 | [原生会话](../../src/leselang/native_session.rs)检查目标和结果 |
| 平台预览 | F73 平台身份与登录预览 | [固定回调与联调](development/silvortex-lan-handoff.md) |
| | F74 平台任务授权与网关预览 | [独立权限](development/silvortex-service-interface.md) |
| worker | F75 显式检查 worker 的兼容性 | [核对 worker](development/leselang-integration.md#核对-worker-契约) |
| Android | F76 输入框准入与重启 | `android_field` · R18 区分隐私、直输、仅本地转换和普通文本。[粘贴](android/typing.md#粘贴前先核对)前核对当前内容和预览是否一致。 |
| | F77 键盘与悬浮球交接 | `android_handoff` · R19 核对[切回上一键盘和取消系统选择器](../history/2026-12/android-ergonomics.md#returning-to-another-keyboard)后的光标和候选。点按箭头收起，长按缩成球。键盘内悬浮球无需悬浮窗权限。 |
| | F78 语言、分页和按键 | `android_keys` · [下拉展开](android/typing.md#翻页与轮盘)后仍能看到拼写。R20 区分字母区横滑与候选翻页，拒绝页面或语言变化前遗留的按压，[快速改字](../history/2026-12/android-ergonomics.md#punctuation-and-immediate-corrections)后仍可继续组字。 |
| 服务 | F79 凭证与授权 | `ubuntu_slots` · `android_access` · R21–R22 分开核对存储、服务地址与任务授权。 |
| | F80 可信设备间导入 | `ubuntu_pair` · `android_pair` · R23 区分生成、确认导入和后续使用。 |
| 智能输入 | F81 候选来源和请求时限 | `android_source` · `mobile_prediction` · R24 让旧结果失效，远端是否停止另计。[K50 实测](../history/2026-12/android-live-input.md#fixed-cases)分别记录本地、均衡和深入档。 |
| | F82 可见短首选 | `android_choice` · R25 规定回车采纳候选时，按下与松开时的首选须一致且完整可见。没有合格首选则保留拼写。移动光标后需要重新点选[应用自带候选](../history/2026-12/android-ergonomics.md#suggestions-supplied-by-an-editor)。 |
| | F83 轮盘与分支 | `android_wheel` · R26 回到上一轮不重新请求。 |
| | F84 写作工作区 | `android_write` · R27 区分上下文预览、采纳和插入。 |
| 手机工具 | F85 助手和语音 | `android_assistant` · R28 分开处理听写、对话和批准操作。模拟器用合成语音回调核对了[长转写预览](../history/2026-12/keyboard-readback.md)。[K50 试用](../history/2026-12/android-voice-entry.md)验证了听写插入和助手入口。[真机 API 测试](../history/2026-12/android-live-input.md#typing-with-the-regular-prompt)覆盖三组三轮对话和三次设置预览。 |
| | F86 贴纸与文字 | `android_stickers` · R29 图片被拒后不自动补发文字。 |
| | F87 设置审阅 | `android_settings` · R30 只在原设置修订号仍有效时一次应用。 |
| Linux | F88 键盘预览 | `keyboard_preview` · R31 只更新临时修订号，不连接手机。 |
| | F89 从助手返回 | `panel_return` · R32 核对原候选后才能恢复数字选择。 |
| | F90 长句候选 | `desktop_continuation` · R33 使用完整替换内容，不从预览标签反推。 |
| 可见选择 | F91 识别下一步 | `android_legibility` 和 `panel_legibility` · R38、R39 区分可见标签、操作范围和完整候选。 |
| 手机改稿 | F92 保留已选部分 | `android_segment` 和 `android_write` · R40 是现有编辑行为，R41 仅有设计依据。 |

## 交汇风险与验证边界

| 交汇点 | 必须同时检查 |
| --- | --- |
| 焦点、隐私与异步任务 | 旧模型结果、工具手势和排队按键不能流入新字段；PRIVATE 不公开镜像/预测 |
| 草稿、候选与正文 | 采用、提交、ACK 和目标应用保存是不同阶段；字面前缀与完整载荷保持一致 |
| 镜像、分页与显示租约 | 页内索引对应当前版本；未绘制或失效租约不能压掉系统候选 |
| 设置、托盘与恢复 | 持久化确认后应用；旧状态不能覆盖新选择；失败保留可恢复状态 |
| 窗口与输入命中 | 缩放、DPI、收球、拖动及候选变化后，几何与点击区一起更新 |
| 偏好与文件锁 | 指纹仍敏感；进程所有权、fork、清除和关闭路径单独验证 |
| 安装与运行状态 | 包文件、用户注册、自启偏好及运行锁分开检查；不把安装视作激活 |

支持范围和未完成能力见[已知限制](known-limitations.md)。
Linux/IBus 的 X11、GNOME/XWayland 路径不等于原生 Wayland、Fcitx 或任意桌面兼容。
八语 UI/翻译不代表八套输入法；有限词库、手写和模拟语音也不代表通用语言或识别能力。
Android 另有显式剪贴板抽屉，不能把桌面“不读取选区/剪贴板”的边界推广到整个仓库。

## 验证入口索引

详细命令、依赖和隔离范围见[测试手册](development/testing.md)。
功能索引只提供入口，实际通过结果应读取对应版本或审计记录，不从测试文件存在推断成功。

| 层次 | 入口 | 检查什么 |
| --- | --- | --- |
| 引擎、语言与协议 | [Rust 测试目录](tests/README.md)、模块单测 | 候选、前缀、采用/撤回、预算与取消 |
| 原生 IBus 与面板 | [test-linux-ci.sh](../../scripts/test-linux-ci.sh) | 私有 D-Bus/Xvfb 的事件、镜像、租约和 UI |
| 实际应用与恢复 | [test-linux-apps.sh](../../scripts/test-linux-apps.sh) | GTK、浏览器、Qt、编辑器、焦点和重启 |
| 用户服务 | [test-linux-service.sh](../../scripts/test-linux-service.sh) | 容器内真实用户管理器、重试与停止 |
| 离线包与 SDK | [offline_packs](../../tests/offline_packs.rs)、[发包清单](../../scripts/test-offline-pack-shipping.py) | 数据契约、注册表、冻结快照与装包内容 |
| 配置与偏好 | [data CLI](../../tests/data_management_cli.rs)、[fork 锁回归](../../tests/preference_lock_fork.rs) | 隔离文件、恢复、锁及错误回退 |
| Linux 分发 | [包检查](../../scripts/test-linux-package.sh)、[安装检查](../../scripts/test-linux-install.sh) | 归档、manifest、干净容器安装/升级/移除 |
| 模型质量 | [显式实模测试](../../scripts/test-linux-model-live.py) | 真实请求与采用；合成服务和离线兜底不替代质量验收 |

## 查询与维护

在仓库根目录运行下列命令。`--trace F81` 同时显示设备来源开关和模型请求，`--trace R24` 只返回该契约的直接证据。前置依赖单列，规划项不会继承实现分数。

```bash
python3 scripts/functional-tensor.py --check
python3 scripts/functional-tensor.py --slice F60
python3 scripts/functional-tensor.py --slice A05
python3 scripts/functional-tensor.py --slice chinese
python3 scripts/functional-tensor.py --relations
python3 scripts/functional-tensor.py --relation R09
python3 scripts/functional-tensor.py --trace F81
python3 scripts/functional-tensor.py --trace R24
python3 scripts/functional-tensor.py --impact android/app/src/main/java/dev/suzaku/android/ime/WritingReturn.kt
python3 scripts/functional-tensor.py --coo
python3 scripts/test-functional-tensor.py
```

用 `--impact` 传入一个或多个相对仓库根目录的完整文件名。结果先列文件较少的实现，
并给出涉及的功能和测试。例如上面的长文改动可以先看 F84，跑[语言和长文两组测试](android/development.md#按功能迭代)。
`contracts` 只列明文引用该文件的契约，`dependent_ids` 列依赖这些契约的后续链路。
共享功能或历史记录不会自动建立依赖。任一路径未登记，整条查询都会报错。

若结构有效但当前源码摘要与记录不符，查询仍会展示排查范围，同时标出
`source_matches_snapshot: false` 并以状态码 1 退出。摘要一致也要另跑实际测试。

`--check` 校验引用、关系、坐标、分数、路径和源码摘要，不运行产品测试，也不判断人工评分是否合理。
修改源码后先复核受影响的实现、限制和证据，再用 `--digest` 更新 `snapshot.source_sha256`，
不要盲刷摘要。摘要仅覆盖已登记实现/测试路径，不是整个仓库或 Git 干净状态的证明。

维护时保留已有 F 编号与历史失败记录；新能力优先复用现有编号，必要时在尾部追加。
图只记录逻辑路由，运行历史进入[历史归档](../history/2026-10/pre-reorganization/functional-network.md)，
版本交付进入[发布说明](releases/README.md)，不再把逐批日志追加到本页。
