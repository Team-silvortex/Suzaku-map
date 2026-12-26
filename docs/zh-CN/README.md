# Suzaku 文档目录

[English source](../README.md) · 简体中文参考 · [项目首页](../../README.zh-CN.md)

| 从这里开始 | 你可以做什么 |
| --- | --- |
| **[普通用户](users/README.md)** | 试打第一句话，选词、撤回，切回常用输入法。 |
| **[进阶用户](advanced/README.md)** | 选模型、控制发送范围、反复修改长文，按自己的习惯调键盘。 |
| **[开发者](development/README.md)** | 构建和测试，追踪输入事件，接入模型、LeseLang 或平台服务。 |

## 使用 Suzaku

| 使用环境 | 第一步 | 遇到问题 |
| --- | --- | --- |
| **Linux Alpha** · Ubuntu 24.04 amd64 | [安装 0.12.0](users/getting-started.md#安装与升级)，可以先[在独立面板练习](users/getting-started.md#试用独立面板)再启用 IBus | [检查激活和恢复](users/getting-started.md#遇到问题时) |
| **Android** · Android 10 及以上的个人试用版 | [选择试用包](android/README.md)，打开[本地试打](android/typing.md#试打与切换) | [没有候选或出现两个球](known-limitations.md#安卓键盘) |

两端都可以先离线试用。准备使用模型时，先看[哪些内容会发出](privacy.md)，
再[选择服务](advanced/README.md#选择模型)。其他环境的支持情况见[已知限制](known-limitations.md)。

## 开发 Suzaku

- [准备开发环境](DEVELOPMENT.md) · [构建 Android 试用包](android/development.md) · [在独立环境测试](development/testing.md)
- [定位负责状态的模块](development/architecture.md) · [模型、LeseLang 和 Silvortex 接口](development/README.md#接入与集成)
- [维护文档](development/documentation.md) · [查找中英文对照](../languages.md)

## 查看版本与历史

[版本目录](releases/README.md)区分源码更新和公开下载。[0.12.4](../releases/0.12.4.md)
的 Android 新功能需要从源码构建。Linux 当前下载版是 [0.12.0](../releases/0.12.0.md)，
回退版是 [0.11.0](../releases/0.11.0.md)。

[功能网络](functional-network.md)记录功能与实现的关系。[历史与审计](history/README.md)
保留各次调查的原始结果，旧命令、临时路径和测试结论只适用于当时的版本。
