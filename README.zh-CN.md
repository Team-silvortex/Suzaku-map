# <img src="src/assets/icons/suzaku-bird.svg" alt="" width="38" height="38" align="top"> Suzaku Map 朱雀

**按数字选词，按回车整句上屏。** 朱雀支持 Linux 上的 IBus，也有供个人试用的 Android 键盘。
选完词可以接着写，也可以一步撤回。英语、中文拼音和基础日语罗马音都能离线使用，无需账号或模型。

**[下载 Linux Alpha](#下载与开始使用)** · [设置 IBus](docs/zh-CN/users/getting-started.md) · [Android 试用](docs/zh-CN/android/README.md) · [隐私说明](#模型与隐私) · [English](README.md)

[普通用户](docs/zh-CN/users/README.md) · [进阶用户](docs/zh-CN/advanced/README.md) · [开发者](docs/zh-CN/development/README.md)

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/users/first-draft.webp">
  <img src="docs/users/first-draft.png" alt="输入 hel，IBus 同时给出 hello 和 hello, how are you?。按 2 采用 hello，退格恢复 hel，再按 2、空格、输入 world，回车一次提交 hello world。">
</picture>

[重播 11 秒演示](docs/users/first-draft.webp) · [查看静态图](docs/users/first-draft.png) · [跟着练习](docs/zh-CN/users/getting-started.md#写第一段文字)

演示使用 **0.11.5 源码版**离线录制，GTK 测试编辑器显示按键和写入次数。
0.12.0 更新了面板样式，演示中的按键仍然适用。

## 什么时候才会上屏？

| 在 IBus 英语模式下操作 | 朱雀草稿 | 编辑器 |
| --- | --- | --- |
| 输入 `hel`，按 `hello` 旁的数字 | `hello` | 空白 |
| 立即按 <kbd>Backspace</kbd> | `hel` | 空白 |
| 再选 `hello`，按空格，输入 `world` | `hello world` | 空白 |
| 按 <kbd>Enter</kbd> | 已清空 | `hello world` |

**鼠标左键点击 IBus 候选会立即上屏。** 想接着写，请按当前页的 <kbd>1</kbd>–<kbd>6</kbd>。
候选顺序可能变化。草稿中输入数字请用 <kbd>Alt</kbd> + 数字键或数字小键盘。

## 下载与开始使用

当前公开下载面向 **Linux**。**Android** 个人试用包可[从源码构建](docs/zh-CN/android/development.md#构建试用包)。

**[0.12.0 Linux Alpha](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.12.0)** · [Ubuntu amd64 安装包](https://github.com/Team-silvortex/Suzaku-map/releases/download/v0.12.0/suzaku_0.12.0_amd64.deb) · [SHA-256 校验文件](https://github.com/Team-silvortex/Suzaku-map/releases/download/v0.12.0/suzaku_0.12.0_amd64.deb.sha256)

适用环境为 **Ubuntu 24.04 amd64**（glibc 2.39）、**IBus** 和 **X11 或 GNOME/XWayland**。
原生 Wayland 和其他平台仍属实验范围，请先看[已知限制](docs/zh-CN/known-limitations.md)。

1. **安装。** 把两个文件放在同一目录，按指南[先校验再安装](docs/zh-CN/users/getting-started.md#安装与升级)。升级前先从托盘完全退出 Suzaku。
2. **激活。** 用普通用户身份[向 IBus 注册](docs/zh-CN/users/getting-started.md#首次注册与激活)。首次注册会启动 systemd 用户服务并启用登录自启动。打开面板，从托盘选择**激活 Suzaku 输入法**。
3. **切回原输入法。** 先提交或取消草稿，再选择**释放并恢复**。选择**退出 Suzaku** 还会停止受管服务。

发布页另有二进制 tar 包。如需回退，请使用 [0.11.0](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.11.0) 的配套文件。
查看 [0.12.0 的变化](docs/releases/0.12.0.md)或浏览[发布记录](docs/zh-CN/releases/README.md)。

在 [0.12.6 源码版](docs/releases/0.12.6.md)中，试试 Android 本地拼音。输入 `mingtianxiawuqu`，
点**明天**就能继续改 `xiawuqu`，立即退格可以撤销这次选词。想看更多词，[下拉候选栏](docs/zh-CN/android/typing.md#翻页与轮盘)即可。
Android 联网试用版可以直接从候选栏[开启 AI 补全](docs/zh-CN/android/smart-mode.md#从键盘开启)。
选用[混合候选](docs/zh-CN/android/smart-mode.md#混合候选)后，等模型回复时也能随手选本地词。
上排的 [AI 助手](docs/zh-CN/android/assistant.md)单独打开对话。两项功能可以分开选择模型、单独授权。
在 Linux 上可以先[试用独立面板](docs/zh-CN/users/getting-started.md#试用独立面板)，再注册 IBus。

## 连续写作

- **切换语言。** 英语试试 `hel`，中文拼音试试 `nihao`，日语罗马音试试 `nihongo`。按 <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Space</kbd> 可保留草稿切换中英文。切换到日语前，请先结束草稿，再从托盘切换。
- **调整面板。** 让面板跟随光标或停在屏幕底部。也可以[自定义快捷键](docs/zh-CN/shortcuts.md)，了解[如何翻页选词](docs/zh-CN/ibus-candidates.md)。
- **扩充词库。** 浏览[离线词库包](docs/zh-CN/data/offline-packs/README.md)，或按语言、主题[制作自己的词库包](docs/zh-CN/sdk/offline-packs/README.md)。

## 四神兽主题

在**设置 → 外观 → 主题**中切换，面板、悬浮球和 Linux 托盘图标会一起变化，启动器保留朱雀标识。
以下是开发版中同一段离线草稿的实拍，图标比上方演示中的版本更新。点图可放大。

| <img src="src/assets/icons/suzaku-bird.svg" width="28" height="28" align="middle" alt=""> **朱雀 · 朱红** | <img src="src/assets/icons/baihu.svg" width="28" height="28" align="middle" alt=""> **白虎 · 米白** |
| :---: | :---: |
| [![暖色面板与朱雀标识](docs/users/themes/suzaku.png)](docs/users/themes/suzaku.png) | [![米白面板与白虎标识](docs/users/themes/baihu.png)](docs/users/themes/baihu.png) |

| <img src="src/assets/icons/qinglong.svg" width="28" height="28" align="middle" alt=""> **青龙 · 青紫** | <img src="src/assets/icons/xuanwu.svg" width="28" height="28" align="middle" alt=""> **玄武 · 靛蓝** |
| :---: | :---: |
| [![青紫面板与青龙标识](docs/users/themes/qinglong.png)](docs/users/themes/qinglong.png) | [![靛蓝面板与龟蛇相绕的玄武标识](docs/users/themes/xuanwu.png)](docs/users/themes/xuanwu.png) |

## 模型与隐私

内置词库离线可用。Linux 下默认在本机保存候选偏好的指纹和计数。
这些属于敏感数据，可从托盘清除。[查看本地数据说明](docs/zh-CN/privacy.md#本地数据)。

Linux 的[模型联想](docs/zh-CN/model-providers.md)默认关闭。开启后，服务商会收到草稿、本地转换结果，
以及本次聚焦期间最近上屏的最多 160 个字符。云端发送需要明确同意。
[对话助手](docs/zh-CN/assistant.md)单独配置模型，执行操作前需要你确认。
朱雀只在内存里保留对话，[服务商可能留存请求](docs/zh-CN/privacy.md#发送范围)。

Android 的[智能补全](docs/zh-CN/android/smart-mode.md#随打与切换)和对话单独授权。
[写作区](docs/zh-CN/android/smart-mode.md#写作区)可以在请求前预览将要发出的前文。

## 文档入口

[中文目录](docs/zh-CN/README.md) · [英文原文](docs/README.md) · [常见问题](docs/zh-CN/known-limitations.md) · [接入与集成](docs/zh-CN/development/README.md#接入与集成) · [功能网络](docs/zh-CN/functional-network.md)

**缺词，或者想选的词排得太靠后？** 欢迎[提交候选建议](https://github.com/Team-silvortex/Suzaku-map/issues/new?template=candidate_feedback.yml)。
反馈公开可见，请用虚构的例子说明按了哪些键、希望看到什么结果。

**在 Linux 上试用时遇到了问题？** 请在[问题反馈](https://github.com/Team-silvortex/Suzaku-map/issues/new?template=bug_report.yml)里说明卡在哪一步，
附上版本、桌面环境、会话类型、IBus 和编辑器信息。请使用示例文字并隐去个人信息。
安全问题按[安全政策](docs/zh-CN/SECURITY.md)私下报告。

## 构建与贡献

[开发环境](docs/zh-CN/DEVELOPMENT.md) · [测试指南](docs/zh-CN/development/testing.md) · [参与贡献](docs/zh-CN/CONTRIBUTING.md) · [文档维护](docs/zh-CN/development/documentation.md) · [历史记录](docs/zh-CN/history/README.md)

采用 [MIT 许可](LICENSE)。安装包包含依赖的许可声明，外部模型权重另有各自的许可。
