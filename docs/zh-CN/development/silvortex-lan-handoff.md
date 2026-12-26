# Suzaku 与 Silvortex 局域网联调回执

[English source](../../development/silvortex-lan-handoff.md) · 简体中文参考 · [开发手册](README.md)

以下为 2026-12-02 的局域网登记与验证记录。表中版本、系统和待办事项以当次联调为准。
查看[接口边界](silvortex-service-interface.md)与[应用需求](silvortex-service-integration.md)。

2026-12-02 20:22:32（Asia/Shanghai）平台已登记并启用公共客户端
`svx_client_suzaku_map_desktop`，对应 profile 为 `suzaku_map_desktop`。
唯一回调是 `http://127.0.0.1:43821/oidc/callback`。应用固定监听 IPv4 回环地址，
端口冲突失败，不使用随机备用端口或通配回调。

应用已将这个公开 Client ID 绑定到下表的精确 LAN issuer；其他环境不自动沿用。
Scope 仅 `openid`、授权码加 PKCE S256、token endpoint auth 为 `none`，
无客户端密钥或 refresh token。登记不建立本地登录，也不启用云候选、翻译或助手权限。
专用测试账号领取仍待平台安排。
Lese 操作目录和权限继续由应用宿主控制；平台登录不会增加本地操作、编辑或提交权限。

## 版本与环境

| 项目 | 本轮值 |
| --- | --- |
| 当次预览源码 | 0.10.7，build 57，`silvortex-preview-2` |
| 提交基线 | `2b927fe4b8709524d4af3e01f110e0cab1b36167`，本轮接口为其后的未提交修改 |
| 本机系统 | Ubuntu 26.04.1 LTS、GNOME 50.1 |
| IBus | 1.5.34~rc2-1 |
| 平台入口 | `https://id.silvortex.test:3443`，目标 IP `192.168.1.50` |
| 平台部署 | `790db4f01452ea9aed6d9e33fbf1911c36bf72a0`，由联调包声明 |
| 公共客户端 | `svx_client_suzaku_map_desktop`，已登记 active；真实登录待专用账号及系统信任就绪 |

公开登记包 SHA-256：`6b504794ca231ae0d5bd0579f74f11be5bf8a0d9bc12dd1b98c41d70c2d779cb`。
登记包的 CA、OpenAPI 和示例与首轮字节相同。平台回执说明正确配置的匿名
`prompt=none` 请求得到 `login_required`，错误回调和额外 scope 被拒绝；这是平台侧核验，
不作为应用已完成真实浏览器登录的证明。旧 identity-policy 空字段是跨环境模板，不覆盖本次登记。

本机构建不能充作 Ubuntu 24.04 / glibc 2.39 发布包。本轮不安装、不替换日常输入法，
不读取钥匙串、个人令牌或其他应用凭据。

首轮只读预览包为 `suzaku-silvortex-preview-1-0.10.7-ubuntu26.04-amd64.tar.gz`，当时交付在
`/tmp/`，不是 GitHub Release。包内仅诊断二进制、公开 CA、说明、manifest 和校验清单，
解包不安装任何服务或系统信任。

- 包 SHA-256：`57ee55812e7ff85d8b677279d85aeca094451c11c6232a1809d1138d95d50ed7`。
- 二进制 SHA-256：`44b8525c21365fa7b8e079d9126664b26616ab5539ef9101d98cbc361b5e85ea`。
- 注册实现/测试路径的源码快照 SHA-256：`91445cebd6da5dae9e17ebc1d2b1f72f7c2faf9f6fb5831467eb10594091dc13`，
  计算规则见 `scripts/functional-tensor.py`；它不是提交号或完整仓库归档摘要。

该旧包仍显示登记待定，不包含后续绑定和登录调度；保留它的摘要作为首轮历史，不覆盖旧资产。
首轮包内二进制已执行校验、固定回调绑定和三项匿名 GET，结果与下表一致。

## HTTPS 与路由

使用联调包公开 CA、原域名 SNI 和进程内显式地址覆盖后，独立 curl 检查结果如下。
全程启用证书链和主机名验证，不跟随重定向，不使用 `-k`。

| 检查 | 结果 |
| --- | --- |
| OIDC discovery | HTTP 200，证书验证成功，连接 IP 192.168.1.50 |
| `/inference/v1/capabilities` | HTTP 200；disabled、upstream=false、两个任务=false、models=[] |
| 匿名 `/inference/v1/permissions` | HTTP 401，authentication_required，not_started / not_charged |
| 网关响应约束 | 两个响应均带匹配正文的 X-Request-ID 和 Cache-Control: no-store |
| 只用系统 CA 的负对照 | 拒绝连接，证书校验错误 20，未信任该根 CA |
| 不覆盖解析、指定正确 CA 的负对照 | TLS 握手 EOF，未通过；不能解释为服务关闭或证书有效 |
| 系统浏览器 | 未验收；本机默认 Chrome，但当前自动化只开放内置浏览器，不开放系统 Chrome |

系统解析当前得到 Clash 合成 IPv6 `2001:2::1fe`，`/etc/hosts` 未配置目标。
环境代理指向本机 7890，Meta TUN 和策略路由同时启用。`--noproxy` 只不使用 HTTP
代理，**不证明绕过 TUN**；显式目标检查只能证明此条件下的 HTTPS 通路可用。

系统 DNS / CA 变更需要管理员认证，本机 `sudo -n` 不具备权限。本轮没有修改 hosts、
根信任、Clash 或网络路由。管理员后续应：

1. 核实下述 DER 指纹后，将公开 CA 安装到受控的本机信任库；不要导入任何私钥。
2. 为 `id.silvortex.test` 配置 `192.168.1.50` 的精确解析，并按现有 Clash 管理方式
   排除该域名的 fake-IP 和代理干扰；保留其他应用路由，不替换整份配置。
3. 重新检查系统解析与无覆盖的 curl，再在系统浏览器打开 discovery。
   遇到安全警告停止，不点击忽略或降低验证。

登记后复查，系统解析仍为上述合成 IPv6，`sudo -n` 仍要求交互式管理员认证。
这不是 OIDC 登记故障。不要把系统密码、测试账号密码或令牌发到聊天或源码配置。

公开 CA DER SHA-256：
`3d3d723226ba922249dfdf2b9d04a7b0eeb08861fa5221266f14ed3be0ca935e`。
PEM 文件 SHA-256 为
`6e4f09ce0e3501bfb8a9ef43dc580c11851c2cd6f9606f8fd7e1b7c73c3d48d6`；两种摘要对象不同。

## 当前 OpenAPI 差异

按联调包 `gateway-v1.openapi.json` 的 `1.0.0-proposal.1` 实现独立 wire 层。
原文件 SHA-256：`1b1585f1b36b6aa1cddd379b02ffeb3b069cc6af051109da8a621686eeb48ce9`。
ZIP SHA-256：`c1504925bcc2d78d7a17665fb4f51397b6d04c721e5b9d150896b5f695377bb5`。

| 差异或依赖 | 应用侧处理与平台需知 |
| --- | --- |
| 本地翻译 source=None 是自动检测；网关要求八语之一 | 不猜来源、不改 wire；平台路径需要显式选择来源语言 |
| 网关候选允许 LF/TAB；本地候选禁止控制字符 | 本地更严格的保护保持，不用替换字符修复输出 |
| 本地翻译允许 CR；网关只允许 LF/TAB | 平台发送前拒绝 CR，不静默修改原文 |
| 网关空候选是合法成功；本地 provider 用 NoCandidates | 不当成授权或服务故障，不清空现有本地候选 |
| 长候选的 draft / conversion 前缀规则与本地预算不完全相同 | 两侧检查都需通过；不放宽本地较小预算，不截断原稿 |
| capabilities 的 tasks.translations 与 permissions.translation 名称不同 | 按现有契约分别解析，不请求统一命名 |
| 联调包能力摘要带 verified_subset，缺完整 wire 字段 | 摘要不当作正式 fixture；真实完整响应已读取 |
| 旧 identity-policy 中 issuer/client_id/redirect_uris 是空的跨环境模板 | 本 LAN 采用已生效登记回执的精确三项值，不再次登记、不借用 Leserpent 身份 |

这些差异暂不要求平台放宽预算或增加通用 messages、resource、audience、客户端密钥。
现有自配 OpenAI-compatible provider 不复用于平台任务 API。

## 本轮实现边界

新增独立的 [platform 模块](../../../src/shared_services/platform.rs)：

- discovery 绑定已配置 issuer，限定同源 HTTPS、code、S256、RS256、openid 和 public-client none。
- 固定回环接收器和 PKCE；未配置登记时不开始事务，先绑定再产生授权 URL。
  校验 state、nonce、签名、issuer、audience/azp、有效期；内存会话最多 900 秒，无 refresh。
- 任务 JSON、标量/字节预算、精确前缀、关联号、epoch、错误和 usage 检查；不保留服务器错误正文。
- 单调总期限、有界 HTTPS、取消、禁代理继承、禁重定向和自动重试；地址覆盖不改变 TLS 域名。
- CLI `platform callback-check` 与 `platform probe`。后者仅 discovery、公开能力和匿名权限三项 GET，
  没有令牌、正文、生成、浏览器或持久化配置入口。

登记后补充独立登录调度库，连接 discovery、固定回调、单次 code 换码、同源 JWKS 和验签，
以外部 BrowserLauncher 接口衔接系统浏览器；整个事务使用同一个总期限并可取消。
返回值仅为内存 VerifiedSession，不打印、持久化令牌或自动授予云功能。

这不是端到端云输入完成：系统浏览器 launcher/UI、实际会话所有者、平台任务
provider 工厂、两个用户开关 UI、任务许可准入、UUID 幂等键和 worker 世代接线仍待后续。
已有 [内存门禁](silvortex-service-interface.md) 保持默认关闭，本轮不把新网络层接到面板或 IBus。
实际登录和权限隔离先等待系统 DNS/CA 与专用测试账号；实际云调用、三语候选、八语翻译、
撤销和延迟验收另等待分任务许可及平台模型配置。现有网关没有助手任务协议，登记不扩展其能力。

## 可复查入口

```sh
cargo test --offline --lib shared_services::platform -- --test-threads=1
cargo test --offline --bin suzaku_tool platform::tests
cargo build --offline --bin suzaku_tool
target/debug/suzaku_tool platform callback-check
target/debug/suzaku_tool platform probe --ca /absolute/path/root-ca.crt --connect-ip 192.168.1.50
```

回环 TLS fixture 和回调测试需要测试环境允许本机 socket；不能跳过后声称通过。
CLI probe 的 CA 和地址覆盖只作用于该进程，不安装系统信任或修改浏览器。
单独的本地故障、超时和协议测试不能替代真实账号、跨进程 IBus 或模型验收。

## 首轮预览验证记录

最终定向检查各自实际 exit 0：平台模块 43 通过 / 0 失败 / 0 忽略（其余 667 项被筛除），
CLI 两项通过，原共享门禁 11 项通过；all-target/all-feature 严格 Clippy 通过，43.39 秒。
格式检查、25 项文档守卫、32 项张量守卫和文档链接检查通过。本轮没有声称重新跑完整项目回归。

平台测试覆盖合成 RS256 签名、错误 claims、PKCE 标准向量、固定端口冲突、回调重放、
超时和取消、TLS 错域、重定向、响应截断与超限、16 KiB 请求边界、结构化成功和 16 种错误。
原门禁合成测试覆盖默认零调用、独立授权、换账号/登出/撤权后的迟到成功和错误。
这不等于平台断网下的实际 IBus 本地回退、真实 OIDC 或服务端撤销验收。

保留的问题及修正：首轮 30 通过 / 9 失败中七项来自沙箱禁止 socket，另两项发现
required-but-nullable 字段缺失仍被 serde 接受，已修为“必须存在、允许 null”，原断言保留。
允许本机 socket 后的下一轮 39 通过 / 2 失败，暴露取消/超时后连接 driver 被停驱动的
current-thread runtime 保留；改为每请求独占 client/runtime 并回收其异步任务，原期限和
关闭连接断言保持，没有靠 sleep 掩盖。交叉审查另修正 ID token 亚秒期限和最终发布点的
事务期限复核。最终 43 项完整模块检查独立通过，不把局部重试拼成全绿。

每请求创建 client/runtime 不主张吞吐或 TLS 复用性能改善；取消仍不能撤回已发送文本、
停止远端处理/计费或取消已启动的 OS DNS。后续生产 worker 接线需继续限制并发与待处理任务。
原始检查日志在本轮临时目录 `/tmp/suzaku-platform-handoff.Zo9shX/`，随系统清理可能消失。

## 登记后绑定与调度验证

`silvortex-preview-2` 源码新增 [login 调度库](../../../src/shared_services/platform/login.rs)，
已重建诊断 CLI，未生成新的正式版本、提交、安装包或 Release。源码快照为
`9326210da3d7293b35428cc0bdfc373ec53d5a0827409d44d1b105fd57b84b7f`，
与上文首轮包的快照不同；普通输入和既有 provider 工厂保持原接线。

最终定向检查实际 exit 0：模块 61 通过 / 0 失败 / 0 忽略（另 667 项筛除）、
CLI 3 项、原共享门禁 11 项；all-target/all-feature 严格 Clippy 通过，42.02 秒。
格式、25 项文档守卫、32 项张量守卫和源码敏感信息扫描通过。这是各组独立定向检查，
不称作完整项目回归或真实身份端到端测试。

新增测试验证精确 LAN 登记不用于其他环境、无登记/错误 origin/预取消时零浏览器操作、
单一绝对期限、token form 五字段与编码、OIDC 与网关错误分离，以及回调等待/读写取消。
BrowserLauncher 当前仍是外部调用者接口，尚无生产系统浏览器 launcher；此轮没有账号登录、
真实 token POST、完整 TLS 换码合成流程、GUI/IBus 会话或平台任务 provider 接线。
后续会话所有者还须核对本地登录 generation，防止退出/换账号后的旧登录结果覆盖新状态。

新 CLI 实际检查：固定回调可绑定并释放；显式 CA/IP 时 discovery 和 capabilities 均 200、
匿名 permissions 为 401；正确展示已登记 Client ID、authenticated=false、disabled 和零生成调用。
诊断 GET 不重新证明登记，输出明确标为 `registration_verified_by_probe=false`。
系统 DNS/CA/Chrome 仍待管理员配置，专用账号与分任务许可仍待平台发放，模型仍关闭。
