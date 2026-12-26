# Suzaku 共享云服务应用侧接口

[English source](../../development/silvortex-service-interface.md) · 简体中文参考 · [开发手册](README.md)

这里记录平台预览接口。日常使用自己的模型服务，请走[桌面配置](../model-providers.md)或[手机配置](../android/smart-mode.md)。

[`shared_services`](../../../src/shared_services.rs) 提供进程内会话门禁与两种 provider 包装器，
用于准备 Silvortex 接入。门禁本身不创建账号、不验证 OAuth/OIDC、不读取令牌、不联网或落盘，
也未接到现有面板或 IBus 宿主。新增的独立 [platform 预览](silvortex-lan-handoff.md)
提供身份核心、任务 wire、有界 HTTPS 和只读 CLI 诊断；LAN 公共客户端已登记并绑定，
但专用账号与系统信任仍待就绪，未完成真实登录或云输入。
现在安装运行仍沿用原来的本地/自配云模型路径。
平台应提供的能力、数据范围和待定项以[十项接入需求](silvortex-service-integration.md)为准。

## 接口边界

```text
未来平台身份适配器             未来平台模型适配器
验证身份与权限、管理短会话      持有凭据、有界 HTTPS、映射平台错误
           │                              │
           ▼                              ▼
  CloudAccessGate ── 会话与授权 ── SharedPredictionProvider
           │                      SharedTranslationProvider
           │                              │
           └─ 不含账号资料或令牌            ├─ PredictionProvider v1
                                          └─ TranslationProvider
```

只有两层 adapter 都完成、通过真实联调且显式接线后，才算接入云服务。
`PredictionRequest` 仍是应用内协议，不是平台 HTTP API。platform 预览按 2026-12-02
明确交付的任务 OpenAPI 单独编解码，不猜 client_id，不把原聊天模型封装发给网关。

## 会话与独立授权

| API | 作用 |
| --- | --- |
| `CloudAccessGate::default()` | 默认无会话，两种云授权均关闭 |
| `replace_verified_session(valid_until: Instant)` | 由未来身份适配器在验证成功后调用；建立新的进程内绑定，清除两种授权 |
| `set_consent(&handle, CloudCapability, enabled)` | 用户明确操作后变更指定能力的授权，旧会话的 UI 操作不能授权新会话 |
| `logout(&handle)` | 清除当前绑定；旧绑定不能登出新账号；即使当前会话已过期也能清理 |
| `CloudCapability::Prediction` / `Translation` | 候选与显式翻译独立，登录本身不授权任一能力 |
| `SharedSessionHandle` | 仅可克隆的进程内句柄，无身份字符串、令牌、序列化或持久化格式 |

`replace_verified_session` 的名字是调用方前置条件，不是身份验证证明。身份适配器必须
先核对可信 issuer、受众、授权事务和账号/工作区有效性，再从可信到期信息保守计算
单调时钟期限；不能把未经验证的 JSON、模型输出或本地设置当成登录成功。
过期的新期限会被拒绝，现有绑定不因此被替换。
首期会话到期重新登录；这里没有无感续期 API，不能把替换绑定当作令牌刷新。

每次成功建立会话都会生成新句柄，即使还是同一账号。对象标记也区分不同门禁实例，
旧句柄、跨实例句柄及“登出再登录”都不能复活过去的授权或结果。
实际改变某项授权会更新该能力的租约；重复设置相同值不使在途任务失效，
改变翻译授权也不会撤销仍获授权的候选任务，反之亦然。

会话过期后拒绝请求和授权修改；内部状态锁损坏时关闭访问，不恢复旧权限。
账号停用、刷新失败或平台撤销通知须由未来身份适配器触发登出和 worker 清理，
本模块不轮询服务器，也不能自行获知远端已撤销但尚未到期的凭据。

## 复用已有任务契约

`SharedPredictionProvider::new(gate, handle, backend)` 包装一个
`Arc<dyn PredictionProvider>`；`SharedTranslationProvider::new` 同样包装独立的
`Arc<dyn TranslationProvider>`。两个对象都绑定固定的会话句柄，构造不授予权限。
后端应由平台 adapter 工厂创建并绑定同一账号、环境、受众和目标，不能沿用旧账号
的凭据或通过改环境变量悄悄切换收件方。

调用顺序是：原请求校验 → 当前会话、期限及相应授权检查 → 后端调用 →
原结果校验和会话租约复核。候选同时保留调用方的取消信号；翻译保留独立的原文、
长度、脚本和问句保护。门禁锁不跨越后端调用，不创建额外任务线程或重试。

新包装器不修改原任务类型、候选权重、语言混排、字符/token/响应体预算或 HTTP 行为。
结构错误仍用既有 `PredictionError` / `TranslationError`，无效候选不能借由云接入放行。
输入语义的最终保护、草稿/焦点/语言的 revision 屏障仍归现有 worker 和引擎。

| 情况 | 返回到任务层 |
| --- | --- |
| 无会话或会话过期 | `MissingCredentials`；翻译以 `TranslationError::Provider` 承载 |
| 相应能力未授权 | `CloudConsentRequired`，后端调用次数为零 |
| 存在其他当前绑定时的旧/跨实例句柄，或调用中撤权、登出、替换绑定 | `Cancelled`，迟到的成功和错误都不复用到新会话 |
| 状态锁不可用 | `Unavailable`，不默认开启访问 |
| 权限未变的后端错误 | 原错误保留，无自动重试或供应商切换 |

门禁操作自身返回无载荷的 `CloudAccessError`，不把 URL、账号、原文、令牌或服务响应
带进错误。它不是服务端权限/额度状态，也不是计费结果。

## 后续接线顺序

1. 确认各环境的 issuer、原生客户端/回调登记、网关地址与 TLS 信任。地址未定时保持关闭，
   不扫描局域网，不把本地服务器自动认作可信 Local 模型。
2. 实现外部浏览器授权与身份验证 adapter，明确令牌刷新/撤销以及跨进程会话所有者。
   初次采用内存短会话；令牌不经过候选 IPC、备份或设置文件。
3. 创建独立的平台模型 adapter。当前任务 API 与 `HttpModelProvider` 的聊天封装不兼容，
   使用独立 wire/HTTPS 并接短令牌来源；现有环境变量静态凭据入口不是账号会话实现，不为每个按键改写环境。
4. 在宿主、独立面板及翻译的 provider 工厂增加显式平台选项，同时保留本地和自配服务。
   不在输入引擎内处理 OAuth 或额度，不让登录影响基础输入。
5. 账号、工作区、环境、目标变化或退出时，先关闭旧门禁，取消/清除预测与翻译 worker 的
   pending/result/context/已呈现结果，再安装新绑定和 provider。切换账号的登录尝试开始前
   就处理旧上下文，不能等新账号成功后再清理。
6. 按十项需求的验收表分别完成合成协议、私有 IBus/UI 和真实平台联调，不用本模块测试
   替代真实浏览器回调、令牌签名验证、服务端权限或额度验收。

门禁只能在授权检查和结果复核的时点作决定；撤权与真实网络发送之间不是跨线程原子事务。
它不停止后端 I/O，不撤回已发文本，不承诺服务器停止执行或计费。翻译原 trait 没有
取消参数，迟到结果丢弃不等于取消网络。呈现前仍需 worker 的独立过期检查。

## 合成验证入口

```sh
cargo test --locked --offline --all-features -j 2 --lib shared_services:: -- --test-threads=1
cargo test --locked --offline --all-features -j 2 --test shared_cloud_access -- --test-threads=1
```

测试用注入的同步后端覆盖默认关闭、独立授权、旧/跨实例句柄、重新登录、撤权后重授权、
迟到成功/错误、期限、锁损坏、请求/响应约束和取消。后端内同步回调门禁也检查没有跨调用
持锁。没有真实凭据、HTTP、浏览器、输入法服务、平台存储或计费调用。

这些入口是接口准备范围的测试，不是完成 P0 闭环或真实跨线程时序/平台性能的证据。
