# 进阶使用指南

[English source](../../advanced/README.md) · 简体中文参考 · [普通用户](../users/README.md) · [文档目录](../README.md) · [开发者](../development/README.md)

## 选择模型

先决定想让模型帮你做哪件事。**智能补全**在输入时提供候选，**助手对话**处理你准备发给助手的消息。
两项单独授权，可以共用一个服务，也能分别选服务和模型。

| 目标 | Linux 桌面 | Android 联网试用版 |
| --- | --- | --- |
| 保持离线 | 关闭模型联想、云任务和助手对话，按需[管理本地候选偏好](../linux-packaging-data.md#候选偏好文件)。 | 选**本地**并关闭对话，或用离线试用版。[本地试打](../android/typing.md)始终只用本机键盘。 |
| 配置自己的服务 | [发现本地模型](../model-providers.md#本地发现)或[运行配置向导](../model-providers.md#交互式配置向导)。 | [在手机保存密钥](../android/smart-mode.md#第一次配置)，核对模型，选补全或对话。 |
| 开启前先测试 | [离线预检和单次测试](../model-providers.md#离线预检与单次测试)分开进行。 | 单次试用只发固定补全样例。启用前再[核对每项的服务](../android/smart-mode.md#服务与授权)。 |
| 和助手对话 | 独立面板按 [F6 打开助手](../assistant.md#打开与返回)，[单独配置对话](../assistant.md#配置与保存)。 | [启用对话](../android/assistant.md#开启对话)后在普通输入框点 **AI 助手**。窄屏上按钮写着**助手**。本地命令无需模型。 |

**发送前**先看[每项会发送什么](../privacy.md)。测试也可能计费，停止等待无法撤回已经发出的内容。
第一次建议用虚构例句，只开启自己需要的功能。

## 连续写作

**Linux** 等待模型时仍有本地候选。可以[调整等待时间](../model-providers.md#调整等待时间)
或[查看预测状态](../model-providers.md#读取候选预测状态)。
想翻译时主动打开面板的[翻译工具](../translation.md)，检查译文后再替换草稿。翻译沿用输入模型和云端授权。

**Android** 默认分开显示本地和 AI 候选。0.12.6 联网试用版可以开启[混合模式](../android/smart-mode.md#混合候选)，在 AI 首选旁直接选本地词。模型慢时可以继续打字、停止等待或切到**本地**，拼写会留下。
重启后仍记住本地选择。切回 AI 时这段拼写仍需[主动点按请求](../android/smart-mode.md#随打与切换)。
完成或清空后，新的拼写才会恢复自动联想。

| 手机上想做什么 | 如何操作 |
| --- | --- |
| 减少自动请求 | [选择仅点按或调整档位](../android/smart-mode.md#触发与档位)。档位控制等待上限和候选数量。 |
| 看同一句的几种写法 | [展开轮盘](../android/typing.md#翻页与轮盘)。继续生成会发新请求，回到上一轮只用本机记录。 |
| 反复修改后一次写入 | 打开[写作区](../android/smart-mode.md#写作区)，先看模型能看到的前文，再点按生成。确认后点**写入**。 |
| 口述一段话再改 | [用语音问助手](../android/assistant.md#语音改稿)。默认先核对文字，也可以单独授权说完一句后自动提问。 |

## 个性化与恢复

- **手机设置。** 可以用[本地命令或组合提议](../android/assistant.md#一起调整多项设置)。
  试着说“键盘靠右，打开数字行，关闭振动”，在一张卡上检查三处变化，也可以保留原设置。手动调整会立即保存。
- **桌面操作。** [改快捷键](../shortcuts.md#自定义组合087)、[找回原草稿](../assistant.md#打开与返回)或[调整面板](../users/README.md#面板与托盘)。
- **Linux 词库与数据。** 查看[内置资源](../data/lexicons/README.md)、[安装离线词库包](../linux-packaging-data.md#先选语言和主题再查看与安装)、
  [备份设置](../linux-packaging-data.md#数据位置和托盘入口)或[预览恢复](../linux-packaging-data.md#恢复先预览再应用)。
  换机前先核对[备份不包含哪些数据](../privacy.md#本地数据)。
- **凭证。** [Android 服务密钥](../android/smart-mode.md#管理密钥)与 [Ubuntu 密钥环](../model-providers.md#ubuntu-密钥环)分别管理。
  Linux 密钥环和[当面扫码](../model-providers.md#当面双向扫码)需要比[公开下载版](../releases/README.md)更新的源码构建。
  导入后可以独立使用，操作前先看[转移限制](../privacy.md#凭证与转移)。

功能找不到时，先核对[版本、输入框和权限](../known-limitations.md)。集成时能提议哪些操作，见 [LeseLang 接入](../development/leselang-integration.md)。
