# 历史与审计

[English source](../../history/README.md) · 简体中文参考

这里保留各次调查的版本、环境、失败和证据。当前操作见[文档目录](../README.md)，
源码与实际下载见[版本目录](../releases/README.md)。

## 查找记录

| 关注的内容 | 原始资料 |
| --- | --- |
| 源码版本 | [0.12.6 源码准备](../../history/2026-12/release-0.12.6.md) · [0.12.5 源码准备](../../history/2026-12/release-0.12.5.md) · [0.12.4 源码准备](../../history/2026-12/release-0.12.4.md) · [0.12.3 源码准备](../../history/2026-12/release-0.12.3.md) · [项目整理](../../history/2026-12/project-maintenance.md) |
| 模型与键盘 | [本机模型九条请求、拼音纠错与轮盘预览](../../history/2026-12/android-typing-replay.md) |
| 阅读与改稿 | [控件可读性、局部选词与继续改稿的范围](../../history/2026-12/reading-and-resuming.md) · [缩放中保留阅读位置、快速返回和迟到的光标回报](../../history/2026-12/in-flight-edits.md) |
| Android 编辑 | [听写时改选、下拉和末行裁切](../../history/2026-12/keyboard-readback.md) · [重连和连续选词](../../history/2026-12/android-composition.md) · [核对测试范围](../../history/2026-12/android-composition.md#catching-a-broken-test-plan-before-a-guest-starts) |
| Android | [K50 真机模型与本地简拼对照](../../history/2026-12/android-live-input.md) · [K50 助手入口与听写](../../history/2026-12/android-voice-entry.md) · [真机与模拟器](../../history/2026-12/android-trials.md) · [日常输入](../../history/2026-12/android-everyday-input.md) · [语音和文字调整设置](../../history/2026-12/lese-keyboard-settings.md) |
| 桌面 | [按键、候选与窗口](../../history/2026-12/input-performance-0.11.6.md) · [IBus 延迟](../../history/2026-12/candidate-latency-0.11.7.md) · [助手与面板焦点](../../history/2026-12/assistant-window-handoff.md) |
| 接入与架构 | [0.12.3 输入契约与证据](../../history/2026-12/input-contracts-0.12.3.md) · [长句实测](../../history/2026-12/long-completion-0.11.9.md) · [LeseLang 0.5.0](../../history/2026-12/leselang-050.md) · [0.5.1 联调对照](../../history/2026-12/leselang-051.md) · [0.5.2 命令行对照](../../history/2026-12/leselang-052.md) · [功能网络校准](../../history/2026-12/functional-network-recalibration.md) |
| 文档 | [按读者重整与旧链接验证](../../history/2026-12/documentation-by-audience.md) · [英文原版与中文参考](../../history/2026-12/documentation-english-default.md) |
| 全部记录 | [按功能查](../../history/README.md#development-records) · [按版本查](../../history/README.md#version-checks) · [早期问题](#问题调查) · [归档原件](#文档整理前的完整记录) |

## 早期版本记录

[2026-10-28 文档整理记录](../../history/2026-10/documentation-reorganization.md)说明当时的迁移与验证范围。
[2026-10-28 八语界面完善](../../history/2026-10/interface-localization.md)记录候选标签、模型提示与工具页头的回归。
[2026-10-28 输入法错误提示](../../history/2026-10/interface-diagnostics.md)记录激活、恢复、偏好清除与数据操作的八语边界。
[2026-10-28 提示可用性](../../history/2026-10/feedback-usability.md)记录设置窗与悬浮球的错误显示、字号和布局回归。
[2026-10-28 报告详情](../../history/2026-10/report-details.md)记录只读分页、关闭手势和设置状态保真。
[2026-11-04 版本准备](../../history/2026-11/release-0.10.1.md)记录 0.10.1 的原始失败与独立验收边界。
[2026-11-04 模型 API 与候选交互](../../history/2026-11/model-api-configuration.md)记录配置、真实单次观察及后续窄修。
[2026-11 0.10.2 验收与发布](../../history/2026-11/release-0.10.2.md)记录新版本的验证范围和发布状态。
[2026-11-11 架构边界整理](../../history/2026-11/architecture-boundaries.md)记录本地 HTTP、面板设置同步、兼容不变量和各轮独立验证范围。
[2026-11-11 0.10.3 源码版本](../../history/2026-11/release-0.10.3.md)记录仅提交推送的升版与独立本地验收。
[2026-11-13 0.10.4 源码版本](../../history/2026-11/release-0.10.4.md)记录输入可靠性修复的升版、独立本地验收与源码推送状态。
[2026-11-13 0.10.5 源码版本](../../history/2026-11/release-0.10.5.md)记录面板交互修复的升版、完整本地验收及其边界。
[2026-11 0.10.6 验收与发布](../../history/2026-11/release-0.10.6.md)保留 11 月 13 日准备、独立本地终局及首轮中断，并追加 11 月 20 日准确源码的远端 CI、包验收、草稿校验工具修正和正式发布回读。
[2026-12-02 0.10.7 源码版本](../../history/2026-12/release-0.10.7.md)区分升版前完整回归、版本元数据校验与升版后针对性结果；仅提交推送，不发布安装包。

## 文档整理前的完整记录

2026-10-28 从提交 `e3ce76e1620fd52ece28d2fe88dedd2bee0e1938` 归档了以下入口，
移除了它们与现行指南之间的重复正文。记录中的日期、失败、测试数量和限制原样保留；
只机械重定位 Markdown 链接，重定位清单可逆恢复原始 Git 字节。

- [原项目 README](../../history/2026-10/pre-reorganization/project-readme.md)：发布回执和重复批次摘要。
- [原开发流水](../../history/2026-10/pre-reorganization/development.md)：历次开发、测试、失败和平台探索。
- [原词库扩充记录](../../history/2026-10/pre-reorganization/lexicons.md)：各批数据、排序指纹及回归范围。
- [原功能网络记录](../../history/2026-10/pre-reorganization/functional-network.md)：历次网络审计与功能扩充。
- [原链路图](../../history/2026-10/pre-reorganization/functional-network.mmd)与[原张量](../../history/2026-10/pre-reorganization/functional-tensor.json)。
- [归档来源与校验清单](../../history/2026-10/pre-reorganization/manifest.json)：原路径、来源提交、原始/归档哈希与链接重定位记录。

当前张量中的历史 evidence 路径指向这些归档，而不是已瘦身的入口文件。
历史文字中的“当前”“未提交”“待验收”仅指记录当时；不要把不同运行、局部重试或子进程结果相加。
临时目录可能随系统清理消失，保留的失败记录不因后续通过而删除。

## 问题调查

审计文件暂保留原地址，避免既有提交、发布说明和安装包引用失效。

| 主题 | 代表记录 |
| --- | --- |
| 安装、注册和数据 | [打包与注册](../../bug-audit-packaging-2026-09-13.md) · [0.7.0 安装](../../install-audit-0.7.0-2026-09-27.md) · [0.8.6 安装](../../install-audit-0.8.6-2026-10-11.md) |
| 连续输入、草稿和候选 | [采用后的续写](../../bug-audit-adopted-continuation-2026-09-27.md) · [句子进度](../../bug-audit-sentence-progress-2026-09-27.md) · [中英链路](../../bug-audit-bilingual-core-2026-09-24.md) |
| 模型请求和异步取消 | [模型延迟](../../bug-audit-model-latency-2026-09-24.md) · [取消](../../bug-audit-model-cancellation-2026-09-24.md) |
| 应用、焦点和恢复 | [跨应用](../../bug-audit-cross-apps-2026-09-23.md) · [生命周期](../../bug-audit-app-lifecycle-2026-09-23.md) · [服务恢复](../../bug-audit-service-recovery-2026-09-24.md) |
| 人机交互与设置 | [人机工程](../../ergonomics-audit-2026-09-25.md) · [快捷键焦点](../../bug-audit-shortcut-focus-2026-09-24.md) · [设置 I/O](../../bug-audit-settings-io-2026-09-27.md) |

其他 `bug-audit-*`、`install-audit-*` 和 `ci-*-followup-*` 文件也属于历史证据。
新增调查按年月放入本目录，并从相关功能 evidence 链接；不要再复制到 README、词库说明和功能网络。
