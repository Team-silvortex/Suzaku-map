# Rust 集成测试

[English source](../../../tests/README.md) · 简体中文参考 · [测试手册](../development/testing.md) · [Android 仪器测试](../android/development.md#隔离验证)

## 按改动选测试

| 目标 | 覆盖重点 |
| --- | --- |
| `draft_edits` | 草稿历史、编辑生命周期、未完成的操作和迟到的模型结果 |
| `english_context` | 英文空格、上下文边界和长草稿 |
| `pinyin`、`romaji` | 拼音、罗马音、部分读音和续写顺序 |
| `ime_engine`、`panel_layout` | 引擎、界面、尺寸、主题、标签和对齐 |
| `daily_english`、`daily_chinese`、`daily_japanese` | 三种语言的日常词库 |
| `daily_compatibility` | 固定顺序、历史指纹和跨语言回放 |

在仓库根目录先列出实际用例再跑子集。筛选出 0 个测试时，命令也可能正常退出。

```sh
cargo test --locked --all-features --test pinyin -- --list
cargo test --locked --all-features --test pinyin chinese_reading_boundaries:: -- --test-threads=1
```

## 增加或查找用例

顶层文件或带 `main.rs` 的子目录各自形成一个测试目标。同一进程内可共用环境的用例可放进同一目标，
在 `main.rs` 中声明模块。会重新启动自身或留下进程全局状态的用例需要单独评估隔离方式。

旧文件名可能已成为模块名。查看[旧路径与当前入口](../../../tests/README.md#paths-in-the-october-archive)。
新增模块要同步[功能网络](../functional-network.md)的证据路径，并运行 `python3 -B scripts/test-functional-tensor.py`。
发布前另按[完整测试流程](../development/testing.md)验收。
