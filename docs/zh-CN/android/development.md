# Android 构建与测试

[English source](../../../android/development.md) · 简体中文参考 · [开发手册](../development/README.md) · [手机试用](README.md)

## 构建试用包

在 Linux 上准备 JDK 17、Android SDK Platform 35、Build Tools 35.0.0、platform-tools、
NDK 28.0.13004108 和 Rust。设置 `JAVA_HOME` 和 `ANDROID_HOME`。
以下命令从仓库根目录开始，选用 ARM64 手机和 x86-64 模拟器两个目标。
只需要一个架构时，按[架构表](../../../android/development.md#build-on-linux)缩减目标。

```sh
export SUZAKU_ANDROID_ABIS=arm64-v8a,x86_64
rustup target add aarch64-linux-android x86_64-linux-android
cargo android-doctor
cd android
./gradlew --max-workers=2 :app:assembleOnline :app:assemblePreview
```

| 类型 | 输出目录（相对 `android/`） | 用途 |
| --- | --- | --- |
| Online | `app/build/outputs/apk/online/` | `.online` 个人试用，声明联网权限。补全与对话另行授权。 |
| Preview | `app/build/outputs/apk/preview/` | `.preview` 离线试用，移除联网权限。 |
| Debug | `app/build/outputs/apk/debug/` | 声明联网权限，供合成输入框和仪器测试使用，需要另行构建。 |

这组命令只构建。试用包使用本地开发签名，覆盖更新要保持应用 ID 和签名一致。
Gradle 的 `--offline` 只控制依赖下载。APK 的联网权限取决于构建类型。

## 隔离验证

改动共享键盘逻辑时，在 `android/` 运行[完整的三种构建、JVM 测试与 lint](../../../android/development.md#check-both-trial-variants)，
同时生成 Debug 应用和测试 APK。涉及 Rust 或 JNI 时从仓库根目录做
[Android 目标 Clippy](../../../android/development.md#check-android-specific-rust-code)。

Linux 主机有 KVM 和对应的 x86-64 镜像时，在 `android/` 依次运行下面两项。
API 35 使用 `google_apis_playstore`，API 29 使用 `google_apis`。

```sh
python3 -B ../scripts/android-emulator.py --api 35
python3 -B ../scripts/android-emulator.py --api 29 --night-mode
```

[运行器](../../../scripts/android-emulator.py)创建独立设备，只在临时设备中安装 Debug 和测试包、切换输入法。
第二条单独覆盖系统明暗切换。未带该参数的跳过项要如实记录。预留临时磁盘空间，
包括 `/tmp`。模拟器结果、真机体验和真实服务调用各自记录。

从[键盘首次开启 AI 补全](smart-mode.md#从键盘开启)时，先存一个测试服务，保留补全和对话关闭。
确认星标可见，按返回仍能继续输入，更换服务后旧确认失效。开启后只能点按发送已有拼写，
新一段才按设置触发。另测**试 AI**切到独立试用框，原本地文字留在原处。

## 定位问题

| 现象 | 从这里追踪 |
| --- | --- |
| 选错页、重复上屏、焦点改变后仍有动作 | [离线编辑器、JNI 和输入连接](../../../android/development.md#input-boundaries) |
| 语音和助手入口、转写没有插入、旧识别结果 | [K50 与模拟器记录](../../history/2026-12/android-voice-entry.md) |
| 换布局后按住的键仍在生效 | [按键、视图和当前输入框](../../../android/development.md#view-and-editor-ownership) |
| 切换来源后旧结果出现 | [定时与请求](../../../android/app/src/main/java/dev/suzaku/android/ime/SmartCompletions.kt) · [请求与授权](../../../android/app/src/main/java/dev/suzaku/android/ime/SmartRequests.kt) |
| 助手回复越过编辑或停止操作 | [会话、授权、执行和结果确认](../../../android/development.md#mobile-chat-lifetime) |
| 设置提议与实际保存不一致 | [移动端操作校验](../../../src/assistant/mobile.rs) · [手机端卡片](../../../android/app/src/main/java/dev/suzaku/android/ime/KeyboardChange.kt) |

CLI 的 `--target keyboard` 只在本机预览，不能接管已连手机。
[示例与约束](../development/leselang-integration.md#操作目录与目标)说明两端共用的设置类型。
可复核[历次试用](../../history/2026-12/android-trials.md)与 [0.12.4 源码验证](../../history/2026-12/release-0.12.4.md)。
