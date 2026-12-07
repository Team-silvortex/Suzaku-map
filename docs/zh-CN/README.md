# Suzaku 文档目录

[English source](../README.md) · 简体中文参考

英文为当前维护原文。本页保留迁移前的中文说明；历史测试与发布结论仅适用于各自记录的版本和范围。


从任务选择入口。使用说明描述当前行为；开发手册解释实现与维护；历史记录保存当时的实验、失败和验收范围。

## 使用 Suzaku

- [开始使用](users/getting-started.md)：安装、注册、激活与第一段输入。
- [使用指南目录](users/README.md)：快捷键、候选、面板、模型、翻译和隐私。
- [已知限制](../known-limitations.md)：Linux Alpha 的支持范围和未完成能力。

## 开发 Suzaku

- [开发手册目录](development/README.md)：按开发任务查找文档。
- [架构与职责](development/architecture.md)：引擎、平台适配器、模型、数据和面板的边界。
- [构建与测试](development/testing.md)：常规检查、私有输入会话和打包验收。
- [词库维护](development/lexicons.md)：格式、顺序、预算和新增数据的回归要求。
- [Silvortex 共享服务接入](development/silvortex-service-integration.md)：首阶段需求、应用侧接口与待定登记项。
- [LeseLang 离线接入](development/leselang-integration.md)：受控脚本、独立草稿与真实 evaluator 验证。
- [功能网络](functional-network.md)：当前功能、实现切片和成熟度证据。
- [文档维护](development/documentation.md)：内容归属、归档和链接检查。

## 查看版本与历史

- [版本说明目录](releases/README.md)：源码版本、对外发行和发布回执。
- [0.11.0 版本说明](../releases/0.11.0.md)：当前 Linux Alpha 代表版本（预发行，非 latest stable）。
- [0.10.6 版本说明](../releases/0.10.6.md)：直接回退版本；[0.10.2](../releases/0.10.2.md)保留为较旧参考。
- [历史与审计目录](history/README.md)：原始开发流水和问题调查。

历史里的“当前”“未发布”和测试数量只代表记录当时的状态，不替代当前指南或新提交的验收结果。
不要把记录中的临时路径、旧命令和个人安装情况当成操作步骤。
