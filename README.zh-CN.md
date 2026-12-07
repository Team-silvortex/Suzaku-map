# Suzaku Map 朱雀

[English source](README.md) · 简体中文参考

Suzaku 是以本地优先的连续写作输入法，提供词与句子候选、可选模型预测和紧凑伴随面板。
当前重点是 Linux / IBus。英文文档是维护原文；中文参考单独提供，不改变程序界面语言设置。

## 下载与开始使用

[0.11.0 Linux Alpha](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.11.0)
提供 Debian 安装包、二进制 tar 包和对应校验文件。
基线为 Ubuntu 24.04 amd64、glibc 2.39、IBus、X11 或 GNOME/XWayland；
这是预发行版，不是稳定版。其他原生平台和完整 Wayland 支持仍属实验范围。

下载同一版本的安装包与校验文件，先验证再安装：

```sh
sha256sum -c suzaku_0.11.0_amd64.deb.sha256
sudo apt install ./suzaku_0.11.0_amd64.deb
```

安装不会自动注册、启动个人服务或切换输入法。
升级前结束草稿并从托盘完全退出 Suzaku。
之后按[开始使用](docs/zh-CN/users/getting-started.md)完成注册与激活。
[0.10.6](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.10.6)为直接回退版本，
[0.10.2](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.10.2)保留为较旧参考。
必须使用所选版本自身配套的安装包和校验文件。

## 连续写作

- 英语补全、中文拼音和基础日语罗马音／假名候选。
- 词与句子候选同时显示，支持分页。
- 普通草稿中，数字 1–6 采用候选但不提交；Alt+数字或数字小键盘输入数字。
- 空格和标点延续草稿；回车或无修饰候选点击明确提交。
- Ctrl+Shift+Space 在英语与中文之间切换并保留草稿。
- 本地原创词库可独立工作，可选词包通过纯数据 SDK 扩展，不依赖某个模型。

详细规则见[候选与输入](docs/zh-CN/ibus-candidates.md)和[快捷键](docs/zh-CN/shortcuts.md)。

## 模型与隐私

模型建议需明确启用；本地发现只检查已经运行的服务，不安装或启动模型服务器。
云端发送需要明确同意。Linux 候选偏好默认本地持久化，可从托盘清除；
摘要仍属敏感数据，不等于匿名化或加密。

请阅读[模型配置](docs/zh-CN/model-providers.md)、[隐私英文原文](docs/privacy.md)
与[已知限制英文原文](docs/known-limitations.md)。

## 文档入口

- [中文文档目录](docs/zh-CN/README.md)与[英文原文目录](docs/README.md)
- [使用指南](docs/zh-CN/users/README.md)
- [开发手册](docs/zh-CN/development/README.md)
- [功能网络](docs/zh-CN/functional-network.md)
- [发布记录](docs/zh-CN/releases/README.md)与[历史审计](docs/zh-CN/history/README.md)

0.11.0 包含独立配置的模型对话助手；应用操作仍需一次性确认，不等于无限制自动化。
历史说明保留原语言、日期和验收范围，不作为当前安装步骤。

采用 MIT 许可，详见 [LICENSE](LICENSE)。依赖和外部模型的再分发条件各自独立。
安全问题按[安全政策](SECURITY.md)私下报告。
