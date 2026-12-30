# Suzaku 开发手册

[English source](../../development/README.md) · 简体中文参考 · [文档目录](../README.md) · [普通用户](../users/README.md) · [进阶用户](../advanced/README.md)

## 按任务阅读

先用示例草稿在实际入口复现问题，再追到负责提交文本的组件。两端共用 Rust 引擎，
输入框的生命周期和授权由各自宿主管理。

| 准备改什么 | 从哪里看实现 | 先怎么验证 |
| --- | --- | --- |
| Linux 面板、按键、焦点或上屏 | [宿主与面板](architecture.md) | [准备 Linux 环境](../DEVELOPMENT.md#本机开发起步) · [隔离 IBus 与图形测试](testing.md) |
| Android 键盘、候选页或输入连接 | [键盘状态归属](architecture.md#键盘重建时谁保管状态) · [界面和编辑器](../android/development.md#定位问题) | [按功能迭代](../android/development.md#按功能迭代) · [构建不同试用包](../android/development.md#构建试用包) · [隔离模拟器](../android/development.md#隔离验证) |
| 选词、改写和交回余下工作 | [设计原则与范围](writing-decisions.md) | [查看局部修改与返回的证据](../../history/2026-12/reading-and-resuming.md) |
| 预测、助手或待确认设置 | [模型与状态](architecture.md#预测与模型) · [手机请求](../android/development.md#定位问题) | [Rust 测试目录](../tests/README.md) · [Lese 验证](leselang-integration.md#验证入口) |
| 词库和排序 | [内置数据](../data/lexicons/README.md) · [词库维护](lexicons.md) | [词库回归命令](lexicons.md#回归入口) |
| 可选离线包 | [目录](../data/offline-packs/README.md) · [制包 SDK](../sdk/offline-packs/README.md) | [包格式与边界](../linux-packaging-data.md#包格式与边界) · [静态检查](testing.md) |
| 指南、发布说明或翻译 | [文档约定](documentation.md) · [中英文对照](../../languages.md) | [链接、归档与打包检查](documentation.md#链接和归档) |

完整环境与验证顺序见[构建测试手册](testing.md)。跨模块变更从[功能网络](../functional-network.md)追踪。
按语言分发官方大包和 AI Tune 仍在[方案阶段](lexicons.md#语言包与-ai-tune-设想)。

如果手机上的迟到候选替换了错误的拼写，先在仓库根目录运行
`python3 scripts/functional-tensor.py --trace F81`，查看[哪一步还有权改动文字](../../history/2026-12/input-contracts-0.12.3.md#which-action-can-still-change-the-text)，
再判断是否需要调整模型提示词。

## 接入与集成

| 接口 | 参考资料 | 关键边界 |
| --- | --- | --- |
| 直连模型 | [预测协议](../model-providers.md#输入预测协议-v1开发版) · [对话助手](../assistant.md) | 补全和对话单独授权。结果能否用于当前草稿由宿主判断。 |
| LeseLang | [worker 与任务](leselang-integration.md) · [操作目标](leselang-integration.md#操作目录与目标) | CLI 的键盘目标使用独立预览状态。手机上的设置由[手机端](../android/assistant.md#一起调整多项设置)确认并应用。 |
| Silvortex | [接入需求](silvortex-service-integration.md) · [应用接口](silvortex-service-interface.md) · [局域网联调](silvortex-lan-handoff.md) | 客户端登记、测试账号、分任务授权、模型可用和正式上线要分别验收。 |

## 先明确边界

普通构建无需注册个人输入法或接入真实模型。原生输入回归使用独立的 Xvfb、D-Bus 和 XDG 目录，
手机测试用临时模拟器和合成输入框，安装回归用受控容器。
[Linux 打包与数据管理](../linux-packaging-data.md)和[验收步骤](testing.md#打包与干净安装)
分别说明打包与安装检查。源码验证、对应提交的 CI 和公开资产分别记录。
[支持范围](../known-limitations.md)区分 Linux Alpha、Android 试用包和其他桌面的编译检查。

## 保持文档可维护

当前方法写在操作指南，版本变化写在[发布说明](../releases/README.md)，原始失败与验收范围留在[历史记录](../history/README.md)。
保留[早期开发记录](../../history/2026-10/pre-reorganization/development.md)的地址供复查。

[开发入口](../DEVELOPMENT.md) · [参与贡献](../CONTRIBUTING.md) · [私下反馈安全问题](../SECURITY.md) · [项目首页](../../../README.zh-CN.md)
