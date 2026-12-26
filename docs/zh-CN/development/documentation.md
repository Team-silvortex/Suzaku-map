# 文档维护

[English source](../../development/documentation.md) · 简体中文参考 · [开发手册](README.md)

当前指南先写英文原版，再维护中文参考。一个任务只保留一处详细说明，其他入口链接这处正文。
两种语言的项目首页和文档目录都要能直接进入普通用户、进阶用户和开发者指南。各指南提供同语言的返回链接。

## 内容归属

| 内容 | 位置 |
| --- | --- |
| 简介、当前下载和最短上手路径 | 根 README |
| 按任务查找全部文档 | docs/README.md |
| 第一句话、选词、切换与恢复 | [普通用户](../users/README.md) |
| 可选服务、授权、定制与本地数据 | [进阶用户](../advanced/README.md) |
| 构建、测试、架构和集成契约 | [开发者](README.md) |
| 手机端操作与隔离测试 | [Android 试用](../android/README.md)与[构建验证](../android/development.md) |
| Rust 测试目标 | [测试目录](../tests/README.md) |
| 当前功能关系与成熟度 | functional-network.md 与 functional-tensor.json |
| 某版变化、迁移和发布回执 | docs/releases/对应版本.md |
| 原始调查、失败、批次数据和逐轮验收 | docs/history/按年月/ |

把新指南和中文参考一起加入[清单](../../documentation.json)、[中英对照](../../languages.md)和相应入口。
只有中英对照页本身共用一份。成对页面互相链接。离线词包与 SDK 的两份英文 README 随资源分发，
通过中英对照页提供中文入口。翻译时保留命令、参数、预算、授权和失败边界。
有移动需求时同时维护旧地址、标题锚点、打包副本和张量证据路径。

## 每次改动

1. 先判断是当前行为变化、源码版本变化，还是一次实验记录。
2. 只改所属正文；其他入口只更新必要链接，不复制整段日志。
3. 历史记录保留日期、准确来源、真实失败和限制，不把局部结果拼成完整验收。
4. 发布说明和当前下载只在发布真实完成后更新；源码版本不自动代表已发布安装包。
5. 更新功能证据时用链接定位完整记录，简短说明证据支持的范围；不因整理文档提高评分。

[中文](../releases/README.md)和[英文](../../releases/README.md)版本目录都列出所有版本说明，包括只发布源码的版本。
前两个下载标签依次对应推荐版与回退版。
两种语言的 README 和入门指南都要与它们保持一致。文档检查会核对推荐版的附件名、
下载地址和安装命令。仅升级源码版本时保留原下载信息，演示单独标注实录版本。

README 和开发导航应短于 120 行；长命令列表、逐批数量和发布哈希表不回填首页。
词库 README 只保留当前资源概览与维护导航，原始批次数据留在历史记录。

## 四神兽图形

图形与配色统一在 `src/ime/gpu/guardians.rs` 中维护。小图要在深浅两种托盘上检查 16、22 和 32 像素的效果。
用 `cargo run --locked --example guardian_assets -- --write` 生成 SVG 和 Android 图标。
在装有 PyGObject、librsvg 和 Pycairo 的 Linux 上执行 `/usr/bin/python3 -B scripts/export-macos-icon.py` 生成共享 ICNS。
用 `cargo test --locked --example guardian_assets` 检查图形，再在同一渲染环境中给 Python 命令加上 `--check` 核对 ICNS。

四张面板截图使用相同尺寸和同一段离线示例草稿。旧演示保留原录制版本标注。
两种语言的首页和离线文档包使用同一组文件。

## 链接和归档

使用相对路径链接仓库内文档。源码文件链接可在仓库中阅读，但不意味着二进制包附带源码。
用户操作说明与历史实验分开；代码块中的临时命令不当成活动导航。

2026-10 的整理保留了完整旧入口。归档清单记录来源 Git 提交、原始与归档字节的哈希，
以及逐个链接的可逆重定位；可从归档恢复原始字节核验，不靠重新抄写历史。
这份清单是只读来源记录，后续批次应建立新文件，不修改已归档的记录。

```sh
python3 -B scripts/check-documentation.py
python3 -B scripts/test-documentation.py
python3 -B scripts/test-package-docs.py
python3 -B scripts/test-offline-pack-shipping.py
python3 -B scripts/check-package-audit-links.py .
python3 -B scripts/functional-tensor.py --check
python3 -B scripts/test-functional-tensor.py
```

检查包括首页三条直达路径、各指南同语言可达、逐行翻译配对、版本索引、历史链接及两种离线文档布局。
实际安装、升级和卸载仍需另行验证。`docs/` 目录之外的独立指南要按精确路径加入
[打包清单](../../../scripts/package-docs.py)的 `LINKED_GUIDES`，避免夹带源文件或构建产物。
