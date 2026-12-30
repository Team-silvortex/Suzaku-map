# 架构与模块边界

[English source](../../development/architecture.md) · 简体中文参考 · [开发手册](README.md) · [输入、改稿与委托](writing-decisions.md)

Rust 引擎管理草稿、语言转换和候选。平台宿主拥有输入连接，负责把用户选定的内容交给目标应用。
模型提供预测和操作提议，提交必须由宿主处理。Linux 与 Android 在展示候选、保存设置和授权时各自维护状态。

## Linux 输入链路

```text
应用键盘事件 → Linux IBus 桥 → HostImeSession → 共享引擎 → 语言转换与离线候选
                                               │
                                               ├→ 有界预测 worker → PredictionProvider → 服务适配器
                                               │
                                               └→ 候选快照 → 原生面板或 IBus 展示
用户明确提交 → 宿主复核当前输入上下文 → IBus CommitText → 目标应用
```

离线候选先可用，模型结果异步合并。编辑、语言变化、焦点或隐私边界变化会取消或淘汰旧预测；
一次展示的候选不能在异步刷新后被旧手势误提交。选择进入可编辑草稿，与最终提交是不同动作。

## 模块所有权

| 边界 | 代码入口 | 负责什么 |
| --- | --- | --- |
| 输入引擎 | [核心引擎](../../../src/ime/core_engine.rs)、[候选操作](../../../src/ime/candidates.rs) | 管理草稿、语言、选择、提交和会话上下文。桌面原生面板和 LeseLang 翻页时选中新页首项，离线键盘翻页时保留原有选择。 |
| 离线输入 | [OfflineSession](../../../src/ime/offline.rs)、[QWERTY 纠错](../../../src/ime/offline/typo.rs) | 每个编辑器独立管理草稿、翻页、选词与短续写。[词库预览](../../../src/bin/suzaku_tool/pack.rs)读取完整候选列表，关闭键盘纠错。 |
| 语言实现 | [languages](../../../src/languages/mod.rs) | 英文补全、中文拼音与日文罗马音的归一化、解码和语言策略 |
| 数据契约 | [lexicon.rs](../../../src/lexicon.rs)、[packs](../../../src/lexicon/packs.rs) | 有序词句、格式校验、可选包与启动快照 |
| 预测契约 | [prediction](../../../src/prediction/mod.rs) | 版本、请求编号、任务输入输出、预算、取消和类型化错误 |
| 模型适配 | [model.rs](../../../src/model.rs)、[model/](../../../src/model) | 部署配置、发现、HTTP 协议和响应解析 |
| 共享云接入准备 | [shared_services.rs](../../../src/shared_services.rs) | 独立会话门禁、候选/翻译授权与迟到结果隔离；[未接生产路径的应用侧接口](silvortex-service-interface.md)，不是已实现登录 |
| LeseLang 应用操作 | [leselang.rs](../../../src/leselang.rs)、[registry](../../../src/leselang/registry.rs)、[native_session](../../../src/leselang/native_session.rs)、[assistant_window](../../../src/bin/panel/assistant_window.rs) | [统一类型目录](leselang-integration.md)、[只读任务](../../../src/leselang/interface.rs)、隔离草稿与原生后台队列；本地助手只准备提案，候选面板单次授权接 IBus 同连接回执，不开放模型规划、CLI 原生脚本或系统提交 |
| 模型本地传输 | [local_http.rs](../../../src/model/local_http.rs) | loopback URL 校验、单次 socket 请求及有界 HTTP 解码；不依赖模型名称、部署配置或云凭据 |
| 编辑器会话 | [输入事件](../../../src/ime/editor.rs)、[桌面宿主](../../../src/ime_host.rs) | 两端共用激活、编辑、选词与提交规则。桌面端按完整列表下标选词，允许首次激活前预填草稿。离线键盘先激活，再按当前页下标选词。 |
| Linux 原生宿主 | [linux_ibus_host.rs](../../../src/platform/linux_ibus_host.rs)、[IBus C 桥](../../../src/linux/ibus_engine_bridge.c) | IBus 生命周期、按键与应用上下文、原生提交 |
| 面板 | [panel.rs](../../../src/bin/panel.rs)、[panel/](../../../src/bin/panel) | GPU 绘制、窗口、设置、候选手势、屏幕键盘和工具交互 |
| 共享呈现状态 | [呈现入口](../../../src/ime/presentation.rs)、[标签](../../../src/ime/presentation/labels.rs)、[分页](../../../src/ime/presentation/pages.rs)、[独立面板卡片](../../../src/ime/presentation/standalone.rs) | 处理预览、候选位置映射和主题、字体、语音状态，无需 GPU。原生页要求完整、有序的来源索引。独立面板固定前三张卡，第四张跟随选中项。 |
| 面板设置同步 | [settings_sync.rs](../../../src/bin/panel/settings_sync.rs)、[app_state.rs](../../../src/bin/panel/app_state.rs) | 比较显示设置差异、应用和保存；不拥有宿主设置 ACK、输入会话或 GPU 呈现 |
| 平台能力 | [platform](../../../src/platform/mod.rs) | 适配器契约、运行时能力、窗口与输出桥 |
| 偏好与持久化 | [preferences.rs](../../../src/preferences.rs)、[worker](../../../src/preferences/worker.rs) | 候选偏好、衰减、有界后台存储与清除 |
| 数据管理 | [data](../../../src/data.rs) | 受管路径、配置读写、备份恢复和并发租约 |

## 草稿和候选

`LanguageRegistry` 注册 `LanguagePlugin`。内置语言 ID 是 `en`、`zh-Hans` 和 `ja`；
新增语言要实现转换规则，添加同名 JSON 不能自动提供新的输入法。
提交使用完整候选正文。同名标签可能对应不同正文，独立面板在操作前会核对草稿、语言和可见候选的实际内容。[安卓键盘](../android/README.md)在编辑或切换输入框时取消旧手势，离线编辑器在一次操作中核对拼写、语言、页码、位置和完整正文。

词库只提供有序数据。匹配窗口、拼音解码、罗马音处理、大小写和前缀保留属于语言实现；
词句混排属于 [candidate_mix.rs](../../../src/ime/candidate_mix.rs)。
扩充语料不能通过改写历史首选或增加 UI 特例来绕过这些契约。
实际按键语义见 [快捷键](../shortcuts.md)与 [IBus 候选体验](../ibus-candidates.md)。

## 预测与模型

未转换的读音、本地给出的猜测和用户选定的文字要分开处理。
[预测策略](../../../src/prediction/policy.rs)允许模型为整段拼音或罗马音提供另一种读法，
保留用户已经选定的前缀。宿主根据输入目标和草稿版本决定能否展示、预览、采纳或上屏。
屏幕上的序号只在这一版视图里有效。

Android 混合模式为 AI 留出首位，Linux 的编号列表保留本地首选。
未来接入 Inazuma XR 时，确认选词也要复核输入框、草稿版本和原候选。即使指针或视线没动，候选更新后也不能沿用之前的确认动作。XR 设备输入尚未验证。
[跨平台回放](../../history/2026-12/android-hybrid.md)分别核对写入内容和候选来源，不依赖固定位置。

每个引擎的 [PredictionWorker](../../../src/ime/prediction.rs) 在首次遇到符合条件的草稿时启动。
同一时间最多执行一次模型调用，只保留一份待处理草稿和一份结果。
切换服务或停用后重新开启预测时，请求编号继续递增。引擎接收结果前还会检查本地修订号。
[采纳状态](../../../src/ime/adoption.rs)只记录中日文已选部分的边界。引擎另行保留最多
[一份已完成的候选列表](../model-providers.md#试用和撤销候选)，只能在明确撤销时恢复。

切换服务会立即发出取消信号。如果旧服务忽略取消，最新可用草稿要等这次调用返回才能开始预测。
服务适配器需要自行限制网络等待时间。预测期间不持有引擎会话锁，输入线程也不会等待工作线程退出，
用户仍可继续输入和选择本地候选。`PredictionProvider` 第一版返回可替换完整草稿的候选。

`HttpModelProvider` 将该任务适配为 Ollama 或 OpenAI-compatible 请求。
模型名称、部署在本地还是云端、HTTP 格式是独立选项；本地发现偏好已安装的 LLaMA，
并不绑定某个家族或版本。词库查询不发起模型请求。
旧 `languages::model`、`languages::llama` 和旧联想接口是兼容入口，不是另一套服务。

本地 HTTP 的唯一实现位于私有 `model::local_http`。`transport` 按显式部署配置选择本地或云端
传输，`runtime` 负责有界发现并直接复用本地传输；二者不再从模型根模块导入 socket 实现。
根模块保留配置和 provider 编排，并重导出原来的 `model::is_local_llm_endpoint` 公共入口。
本地传输不读取凭据、不做 DNS 解析，也不承担发现、模型协议或候选排序策略。

当前协议仍共享语言前缀与提示策略，并非完全没有语言依赖的独立 crate。
显式翻译使用独立的 `TranslationProvider`，共享服务配置和传输，不复用候选任务。
两种任务各自保留预算、取消与结果校验规则，不能因共用传输而合并成同一种请求策略。
预算、配置和接入方法统一见 [模型服务](../model-providers.md)。

## Linux 宿主与面板

[linux_ime_host](../../../src/bin/linux_ime_host.rs) 在输入循环启动前初始化词包和偏好，
再进入 IBus 宿主。C 桥负责 IBus 事件与应用上下文；Rust 会话负责输入状态。
候选默认由 Suzaku 原生面板呈现，IBus 展示保留为兼容路径，不能同时建立两个互不相干的草稿。

[linux_ime_sync](../../../src/platform/linux_ime_sync.rs) 与 [linux_ipc](../../../src/platform/linux_ipc.rs)
连接宿主和面板。面板采用宿主快照；动作必须绑定当前目标和展示状态。
独立面板的输出同样需要送达确认，失败或未知结果不能当作成功清空草稿。
窗口定位、缩放、设置交互属于面板；不能通过扩大系统按键钩子来实现普通 UI 功能。

面板的 `settings_sync` 在同一个 `PanelState` 上应用设置；私有差异计划只比较当前与传入值，
不创建窗口、访问磁盘或调用模型。实际保存仍委托 `app_state` 的原有格式和原子写入，
保留独立设置窗口不直接写盘、实时窗口缩放覆盖保存值以及保存失败反馈。
`prediction_settings::PanelImeSettingsSync` 仍独立负责宿主已确认/在途状态，不能把显示设置
复制、状态刷新或本地保存成功当作原生设置 ACK。

Linux 助手把[本地指令与模型提议](../assistant.md#预览与确认)交给同一套[操作校验](leselang-integration.md#原生操作桥与宿主职责)。
展示提议时不执行。原生编辑需要一次性授权，核对宿主、输入上下文和修订号，再检查宿主回执。
在 Windows 或 macOS 上通过编译检查，只能证明对应目标能编译。

## Android 输入链路

[输入法服务](../android/development.md#定位问题)核对输入框和连接，再分发事件。
同一输入框重复激活时保留草稿，换框前停用会话并丢弃未领取的提交。
[JNI 适配层](../../../src/platform/android_jni_bridge/session.rs)映射语言和分页。创建或预热离线会话前先加载可选包。
每份待上屏文字只能领取一次，实际交付由服务负责。

### 键盘重建时谁保管状态

旋转后，原来的拼写可以继续保留，但控件已经换了一套。切到另一个输入框时，
同一套控件又可能面对不同的编辑器。操作生效前要同时核对窗口和输入目标。

| 归属 | 管理内容 |
| --- | --- |
| [输入法服务](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuInputMethodService.kt) | 确认输入框、连接和当前模式，决定能否启动工具、向哪里写入。 |
| [草稿归属](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuDraftField.kt) | 随打、写作和收起返回共用绑定对象、应用、字段 ID、输入类型与选项的校验。匹配后，各入口还要核对光标和自己的草稿。 |
| [候选栏](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateRow.kt) | 持有当前页、按压和滚动状态。应用提供的候选只传回页和序号，服务核对后再取原始记录。 |
| [原生候选适配层](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuNativeCandidates.kt) | 区分旧库缺少接口和当前接口拒绝选择。准备成功后只领取一次文本，交给输入法服务处理。 |
| [工具栏](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardToolbar.kt)和[组字栏](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuComposeBar.kt) | 只接受当前键盘的操作。语言菜单关掉时恢复它原来替换的那一行。 |
| [工具面板](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuDrawerViews.kt) | 贴纸、听写、手写、剪贴板各有一份独立布局。首次打开才创建，切换输入框时清掉临时内容，重建键盘时一起释放。 |

改工具时只调整对应的 [`ime_*_drawer.xml`](../../../android/app/src/main/res/layout)，
[公共容器](../../../android/app/src/main/res/layout/ime_auxiliary_drawers.xml)只管定位和滚动。
清理旧状态时只访问已加载的面板。用 `--focus aToolLoadsOnly` 加上相关功能组，
确认不会提前创建其他工具，主题切换后也没有旧控件继续响应。

尺寸计算先用纯 Kotlin 测试，再用[分组回归](../android/development.md#按功能迭代)确认实际文字、触摸范围和无障碍位置。
有可能迟到的操作，还要在更换窗口后触发一次，检查新键盘和编辑器都没有被改动。

### 输入和设置的决定权

| 操作 | 状态归属 |
| --- | --- |
| [智能补全](../android/smart-mode.md) | 输入框策略决定能否联想。本地、纯 AI 和混合模式都保留每条候选的原始来源。输入目标或拼写已变时丢弃旧回复。 |
| [键盘助手](../android/assistant.md#一起调整多项设置) | 消息和授权与补全分开。手机先校验整组提议，用户确认时还要复核本地设置修订号。 |
| [命令行键盘目标](leselang-integration.md#键盘设置预演) | 在隔离状态中预演。要检查设置是否保存，需在 Android 上验证。 |

## 桌面助手与模型配置

桌面补全、显式翻译共用输入服务配置。助手可以复制服务地址、协议、模型和凭据引用，
但对话授权、任务预算和取消各自独立。每个桌面助手回复至多提议一项操作。
模型切换、清空对话或关闭窗口都会使旧回复失效。取消不能撤回已经发出的请求。

后台工作线程保存独立的 `assistant.json`。会话正文留在内存，配置文件不存明文凭据。
输入法和面板的配置备份不包含该文件。详见[桌面助手](../assistant.md)和
[完整的保存与请求边界](../../development/architecture.md#assistant-conversation-and-model-configuration)。

## 数据与隐私

内置 JSON 经 `include_str!` 嵌入并在首次使用时校验缓存。
可选词包在进程启动时合成不可变快照；输入路径不读磁盘或网络，运行中安装包不会热替换索引。
包是数据，不加载其脚本或动态库；详见 [词库维护](lexicons.md)。

候选偏好与模型配置无关。文件读写由后台 worker 承担，文件存储使用私有路径和单写者租约；
存储不可用时保留内存候选，不阻塞打字。偏好摘要仍属于敏感数据，不因未保存原文而公开分发。
焦点和隐私边界也要清理提交上下文；密码/PIN 不进入普通候选与模型链。
具体数据位置、清除方法和云端授权见 [隐私说明](../privacy.md)及[数据管理](../linux-packaging-data.md)。

## 继续调查

[功能网络](../functional-network.md)将功能、实现和证据连接起来；
[测试手册](testing.md)说明如何独立验证这些边界。
早期架构描述保留在 [整理前开发记录](../../history/2026-10/pre-reorganization/development.md)，
不作为当前平台成熟度或性能承诺。
