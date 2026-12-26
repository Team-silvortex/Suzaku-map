# 参与贡献

[English source](../../CONTRIBUTING.md) · 简体中文参考 · [开发手册](development/README.md) · [测试索引](tests/README.md)

先确认改动影响哪个入口。Linux 侧看 [IBus 规则](ibus-candidates.md)和[构建与测试](development/testing.md)，
Android 侧看[键盘行为](android/typing.md)和[隔离验证](android/development.md#隔离验证)。
共用引擎改动要检查两个入口的状态归属。

## 准备改动

- 用合成文本复现，记录版本、系统、应用、语言和具体按键。请在独立会话测试，避免影响个人桌面和手机。
- 保留原有断言、时限和最早的失败记录。空筛选、缺依赖、超时和内存不足都不能计为通过。
- 校验焦点、输入目标和草稿版本。发送结果不明确时不要自动重放。网络和模型任务放在输入与界面线程之外。
- 词条按[有序数据](development/lexicons.md)维护，保留原有顺序和预算。可选扩展包使用[制包 SDK](sdk/offline-packs/README.md)。
- 改行为时先更新英文原文，再核对中文参考、旧书签和[文档清单](../documentation.json)。详见[维护约定](development/documentation.md)。
- 个人配置、密钥、真实输入记录、模型权重和打包产物不要放进提交。敏感问题用[私密渠道](SECURITY.md)。

## 版本与产物

版本格式为 `x.y.z`。`z` 从 0 到 9，`y` 从 0 到 20，达到上限再进位。
例如 `0.12.9` 后是 `0.13.0`，`0.20.9` 后是 `1.0.0`。平台构建号另计。

日常源码更新和公开下载分开。选定公开发布时，同一提交的八项 CI 都须通过，
再核验验收包、四个资产和安装流程。按[公开下载保留原则](../../CONTRIBUTING.md#release-cadence-and-published-history-retention)
保留完整下载与回退方案。

本地构建清理先核对来源、占用和使用状态，再预览范围。不要整目录删除缓存或个人数据。
详见[磁盘使用与保留策略](../../CONTRIBUTING.md#keeping-local-disk-use-bounded)。代码采用 [MIT 许可](../../LICENSE)，
外部依赖和资源保留各自的许可与声明。
