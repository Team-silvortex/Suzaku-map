# Development notes and history

<!-- release-0.10.0-preparation:start -->
## 0.10.0 / build 50 preparation — 2026-10-28

This selected Linux Alpha milestone collects seven batches since 0.9.9: 22 contexts and 44 authored sentences per language, **66 contexts / 132 sentences** combined, with no new English forms or Chinese/Japanese readings. Current totals: EN 6216 / 968 / 1900 (64 layers), ZH 3442 / 959 / 1916, JA 638 / 447 / 893. The 6216 English first-seen ranks, complete CJK reading arrays, 25 recommended packs and offline-pack SDK remain unchanged. [Release notes](../../../releases/0.10.0.md) describe the accumulated dialogue and exact candidate-compatibility boundaries.

The Linux preference store explicitly unlocks its lease only in the acquiring process, preventing a fork child awaiting exec from extending the writer's released lease or unlocking an active parent. Contention and other I/O errors are classified separately. Controlled regressions cover the real writer, inherited guard disposal, failed opens and cancelled reset; the earlier intermittent Busy remains unattributed. Drop provides best-effort cleanup, and memory fallback does not automatically return to disk persistence when another writer exits.

<!-- release-0.10.0-local-validation:start -->
**Completed local acceptance:** the actual independent complete Cargo process exits 0 with **2982 passed / zero failures / 32 original explicit ignores**, in **321 unique unfiltered top-level result groups**: complete lib, ten binary/main targets, 309 integration targets and Doc-tests. All **53 new Rust cases** occur once (48 vocabulary, three unit lock cases, two fork integration cases). Earlier bounded runs, preflights and captured private children are not added to this total. Full log: `/tmp/suzaku-release-0.10.0-1T0Gpc/full-rust.log`.

Separately, **19/19 isolated UI gates** exit 0 (96.709 seconds). The initial sandbox socket-bind refusal ran no UI cases; its evidence is retained. The permitted private-socket run completes all nineteen gates without changing assertions or deadlines. Strict locked/offline all-feature/all-target Clippy with `-D warnings` and two build jobs exits 0 (36.581 seconds wall clock; Cargo reports 36.36 seconds). All 22 Python groups pass **315 tests with zero skips**; 250 packaged audit links, five authoritative version sources/eight values, eleven shell syntax checks, formatting and diff checks pass. ShellCheck is unavailable locally and was not run; it remains required in remote CI.

Private native gates also exit 0 independently: the complete default IBus four-partition run (156.643 seconds), inline-preedit four-partition run (156.893 seconds) and custom-shortcut run (8.487 seconds). Their PASS lines are not case totals and are not added to Rust/UI counts. Static, UI, native and Clippy evidence is retained in `/tmp/suzaku-0.10.0-static.nZImes/`. These isolated runs do not establish physical-keyboard, personal-desktop, full native Wayland, real-model quality or new performance acceptance.
<!-- release-0.10.0-local-validation:end -->
<!-- release-0.10.0-remote-validation:start -->
**Publication acceptance completed:** [0.10.0 / build 50](https://github.com/chiharu-kiryu/Suzaku-map/releases/tag/v0.10.0) published at `2026-10-28T11:42:04Z` as Linux Alpha prerelease, not latest stable; Release ID `426593249`. All eight jobs of [CI 40676977245](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/40676977245) passed for exact source `05ca67930b2a6784860f98954248c2b6663d4617`. Accepted artifact `12813215443` passed independent safe archive, checksum, tar/deb manifest, source and pack/SDK verification; all four uploaded assets were re-downloaded and compared by actual chunks, independent SHA-256 and sizes before publication. The final published Release metadata matches the four accepted asset IDs, sizes and digests. The upload receipt's earlier `publication_pending` flag records its pre-publication phase; the final publication receipt supersedes it. [Asset fingerprints and receipt](../../../releases/0.10.0.md#publication-receipt-2026-10-28) retain this evidence. Personal installation/settings/services and the cancelled automation remain unchanged.
<!-- release-0.10.0-remote-validation:end -->

The older uncommitted/pending labels, source versions and results below describe their recorded snapshots. They are retained without rewriting their assertions or treating them as the current 0.10.0 acceptance status.
<!-- release-0.10.0-preparation:end -->

**Previous published baseline: [0.9.7 / build 47](https://github.com/chiharu-kiryu/Suzaku-map/releases/tag/v0.9.7), exact source `354030b1107b20ad2447a9f93aaa6cf6beba1c40`.** All eight gates of [CI 40081142818](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/40081142818) passed; accepted artifact `12556460951` and all four uploaded Linux assets were independently validated and re-downloaded for byte comparison before publication. Linux Alpha prerelease, not latest stable. The source-preparation pending and earlier uncommitted labels below are historical. The personal installation is unchanged and the cancelled automation remains cancelled.

<!-- day-coordination-followup:start -->
**当前未提交：日常安排与协调跟进（2026-10-28）。** 三语各新增 4 个语境、8 条候选句，共 12 个语境、24 条句子：英文涵盖快速通话、预留时间、链接反馈和时间协调；中文涵盖日程、集合点、预计到达和提醒；日文涵盖返信待ち、予約確認、合流地点和延長。复用已有词形和读音。当前总量：英文 6216 词形 / 968 语境 / 1900 句；中文 3442 读音 / 959 语境 / 1916 句；日文 638 读音 / 447 语境 / 893 句。完整库及 99 个相关集成目标的同轮回归为 1350 通过、0 失败、2 项原有忽略；覆盖候选提交、拼音声调、日语假名、模拟模型不可用及推荐离线包共存。下方各批次及偏好锁修复记录保留为历史快照；版本仍为 0.9.9，本轮改动未提交。

本轮预检捕获两处候选变化：英文新增 which 补全挤掉旧 please let me know 池末句，改用 would you prefer to meet；日语 hos 的新補足説明句挤掉旧保証書句，改用延長。逐字段前后对照及原有哈希保持，调整后的同轮回归独立通过；定向与子进程结果不加总到1350。首轮预检日志位于 /tmp/suzaku-mainline-arrangements-SBDsW5/preflight.log，日语前后向量保存在 /tmp/suzaku-cjk-mainline.hkRrSE/。相关回归日志和目标清单位于 /tmp/suzaku-mainline-arrangements-SBDsW5/。
严格全目标 Clippy 与格式检查通过。
<!-- day-coordination-followup:end -->

<!-- preference-fork-lease:start -->
**当前未提交：Linux 偏好文件锁继承保护。** 偏好租约在持锁进程释放时主动解锁，fork 子进程析构继承的租约不会释放父进程锁；锁竞争与其他 I/O 错误分别归类。针对真实写入器、子进程 exec 前继承、子进程析构、早退和正常互斥的测试，以及私有 D-Bus 偏好宿主回归，共 660 通过、2 项原有忽略。修复前受控隔离实验重现了子进程继承造成的 Busy；此前一次间歇 Busy 是否由此触发仍无法确定。非中断型 unlock 错误和进程异常退出无法由 Drop 保证立即释放；启动失败后的持久化自动恢复未改变。未安装、提交或改变个人配置。
<!-- preference-fork-lease:end -->

<!-- daily-errands-followup:start -->
**当前未提交：日常事务与出行跟进（2026-10-28）。** 三语各新增 3 个语境、6 条候选句，共 9 个语境、18 条句子：英文涵盖天气、收据和充电；中文涵盖申请表、备用电池和停车场；日文涵盖申请书、送り状和順序。复用已有词形和读音。当前总量：英文 6216 词形 / 964 语境 / 1892 句；中文 3442 读音 / 955 语境 / 1908 句；日文 638 读音 / 443 语境 / 885 句。全功能库及 89 个相关集成目标的独立回归为 1286 通过、0 失败、2 项原有忽略。首轮因新增英文句子的 clears 和 papers 改变索引，调整句子复用旧词后保留旧断言通过；另一次完整库回归中的偏好临时锁 Busy 失败没有在单独测试及最终回归中重现，原因未确认。下方结果均为历史快照；本轮不代表全仓、真实模型或安装验收。
严格全目标 Clippy、格式和词库结构检查通过；本批和之前的未提交改动仍在工作区。
<!-- daily-errands-followup:end -->

<!-- daily-service-followup:start -->
**当前未提交：生活与服务跟进（2026-10-28）。** 三语各新增 3 个语境、6 条候选句，共 9 个语境、18 条句子：英文涵盖点餐确认成分、休息补水和抵达消息；中文涵盖取件凭证、预约凭证和报修；日文涵盖失物、受付时间和故障。复用已有词形和读音。当前总量：英文 6216 词形 / 961 语境 / 1886 句；中文 3442 读音 / 952 语境 / 1902 句；日文 638 读音 / 440 语境 / 879 句。全功能库及 85 个相关集成目标的独立回归为 1255 通过、0 失败、2 项原有忽略。首轮“售后申请”改变旧中文候选快照，原失败保留；改用“取件凭证”后完整相关回归通过，旧断言和候选规则不变。下方记录为历史快照；本轮不代表全仓、真实模型或安装验收。
严格全目标 Clippy、格式和词库结构检查通过；本批和之前的未提交改动仍在工作区。
<!-- daily-service-followup:end -->

<!-- daily-outing-services:start -->
**当前未提交：日常出门与服务沟通（2026-10-28）。** 三语各新增 3 个语境、6 条候选句，共 9 个语境、18 条句子，涵盖出门检查、随身物品、用餐和服务预约、包裹、服务台。当前总量：英文 6216 词形 / 958 语境 / 1880 句；中文 3442 读音 / 949 语境 / 1896 句；日文 638 读音 / 437 语境 / 873 句。全功能库及 79 个相关集成目标的独立回归为 1217 通过、0 失败、2 项原有忽略。首轮新增“取号”续写改变旧 qu hao 向量，原失败保留；改用“服务台”后重跑通过，旧断言和候选规则不变。以下各批次为历史快照；本轮不代表全仓、真实模型或安装验收。
严格全目标 Clippy、格式和词库结构检查通过；本批与之前的未提交改动仍在工作区。
<!-- daily-outing-services:end -->

<!-- work-collaboration:start -->
**当前未提交：工作协作与文件沟通（2026-10-28）。** 三语各新增 3 个语境、6 条候选句，覆盖工作阻塞、审阅确认、时间调整、文件权限与网络沟通，复用已有词形和读音。当前总量：英文 6216 词形 / 955 语境 / 1874 句；中文 3442 读音 / 946 语境 / 1890 句；日文 638 读音 / 434 语境 / 867 句。全功能库测试及 78 个相关集成目标通过，库测试有 2 项原有忽略；6 项新测试覆盖输入候选、提交、合成模型不可用及离线包共存。严格全目标 Clippy 与格式检查通过。沙箱内首次全功能回归因本地套接字权限失败，允许本地套接字后重跑通过；旧批次结果仍是历史快照，不代表本轮全仓、真实模型或安装验收。
<!-- work-collaboration:end -->

<!-- work-followup:start -->
**当前未提交：工作安排与进度跟进（2026-10-28）。** 三语各新增3个语境、6条候选句，覆盖行动项、期限、进度及交接；复用已有词形和读音。当前英文6216词形/952语境/1868句，中文3442读音/943语境/1884句，日文638读音/431语境/861句。本轮有界回归 1205 通过、0失败、2 原有忽略，涵盖完整库与77个相关集成目标；6项新增测试覆盖罗马音、拼音及声调、假名、候选提交、原文保留、模型不可用和推荐离线包共存。严格全目标 Clippy 和格式检查通过。旧数据顺序、模型接口和生产候选预算保持；版本仍为0.9.9，未提交。

本批次及下方各批次的数量和验证结果保留为当时快照，当前总量以最新记录为准。
<!-- work-followup:end -->

<!-- work-clarification:start -->
**当前未提交：工作澄清与异步回复（2026-10-28）。** 三语各新增3语境、6条作者句，共9语境、18句，复用已有词形/读音；EN6216/949/1862（64层，末层34/68）、ZH3442/940/1878、JA638/428/855。独立有界回归实际1482过、0失败、2原ignore，共115唯一组（完整lib+114集成目标），新12项各计一次；严格全target/all-feature Clippy -D warnings通过（67.26秒）。原before4过8失败、首预检新套件10过2失败和首115组的reply快照失败证据保留，不叠加为本轮通过；仅新测试纠正xiu gai yi jia同时完整拼出旧“修改衣架”的歧义预期：新两句固定索引5/6、跨六行页界可选择，完整jian和汉字仍双句首页。reply仅追加两新句，完整四项向量逐字段确认后精确逆回，旧hash未改；用語以完整ようご为纯假名正例，宽よう仅测literal与旧要点。旧作者/读音/rank、25包/SDK、生产算法及配额不变；有限作者表达，不执行工作或发消息。版本仍0.9.9/build49，本批不在已推送f3a7417内，未提交/推送/安装；不声明全仓、Doc-tests、UI/原生、实模、CI或性能验收，不恢复自动化。
<!-- work-clarification:end -->

<!-- release-0.9.9-source:start -->
**0.9.9 / build 49 源码更新：仅提交与推送，不创建对外发行。** 五批日常及工作交流新增三语 48 个语境、96 条作者句，零新词形或读音。总量 EN 6216 / 946 / 1856（64 层）、ZH 3442 / 937 / 1872、JA 638 / 425 / 849；英文空 words 末层 31 语境、62 作者句，6216 首次 rank 与旧读音保持。本版独立完整 Rust 实际 2929 过、0 失败、32 原 ignore，313 唯一组，包含完整 lib、10 个 binary/main、301 个集成套件及 Doc-tests，零筛除；七个新套件的 64 项各计一次。另 19 项私有 Xvfb/D-Bus/XDG 隔离 UI 门禁和严格全 target/all-feature Clippy -D warnings 实际通过（64.19 秒），不加完整 Rust 总数。原候选短池可随作者数据变化；旧 goldens、语料与算法保持，精确 test-only 逆回不冒称旧尾项仍在短池。先前 pending/未提交与有界记录原样保留为历史，不借作本版通过。准确提交的远端 CI 另行确认；不声明实模、原生 IBus/Wayland、物理键盘、性能、包或安装验收。不创建 0.9.9 tag、GitHub Release、安装包，不更改个人安装/服务/配置，不恢复已取消 timer；已发布 0.9.7 仍是下载基线。

Earlier pending/uncommitted and bounded labels below describe their original snapshots, not the current 0.9.9 source-validation status.
<!-- release-0.9.9-source:end -->

<!-- work-communication:start -->
**当前未提交：工作进度、需求范围、会议协调与交接反馈（2026-10-26）**。每语新增 4 个语境、8 条作者句，共 12 语境、24 作者句，零新词形或读音。总量 EN 6216 / 946 / 1856（64 层）、ZH 3442 / 937 / 1872、JA 638 / 425 / 849；英文空 words 末层 31 语境、62 作者句。独立有界回归实际 1470 过、0 失败、2 原 ignore，114 唯一组（完整 lib + 113 集成目标），新 work 12 项与严格兼容 2 项各计一次；严格全 target/all-feature Clippy -D warnings 通过（64.94 秒）。真实 before 4 过 / 8 失败、首轮预检真实 180 过 / 4 失败 / 25 组原证据保留；独立最终预检 186 过 / 26 组及私有子进程不叠加。日语 A/B 182 条有序记录中 180 条不变，仅两模式 henk 池改变；旧返却/返金 Word 被挤出短输入池，不能称原池保持。xu'qi 保留旧续期 Word 歧义；担当保留旧担当者 Word，均不为旧 Word 虚增作者句。かい 仅作宽根/literal 边界，会議的纯假名正例使用完整かいぎ；不宣称任意短英文候选池不变。仍为 0.9.8 / build 48，未提交；不声明全仓、Doc-tests、UI/原生、实模、安装、远端 CI 或性能验收，不提交推送、不执行工作/日历/消息或启用自动化。
<!-- work-communication:end -->

<!-- daily-apology:start -->
**当前未提交：认错、迟回、漏看与更正说明（2026-10-26）**。新增三语 9 个语境、18 条作者句，零新词形或读音。总量 EN 6216 / 942 / 1848（64 层）、ZH 3442 / 933 / 1864、JA 638 / 421 / 841；英文空 words 末层 27 语境、54 作者句。独立有界回归实际 1446 过、0 失败、2 原 ignore，110 唯一组（完整 lib + 109 集成目标），新 12 项各计一次；严格全 target/all-feature Clippy -D warnings 通过（71.49 秒）。真实 before 4 过 / 8 失败、独立预检 146 过 / 19 组及私有子进程不叠加。日文謝罪偏正式书面表达；saiso 等短输入保留旧再送信 Word 歧义，不为旧 Word 虚增作者句，也不实际发送/重发消息。仍为 0.9.8 / build 48，未提交；不声明全仓、Doc-tests、UI/原生、实模、安装、远端 CI 或性能验收，不升版、提交、安装或启用自动化。
<!-- daily-apology:end -->

<!-- daily-reassurance:start -->
**当前未提交：报平安、关心近况与慢慢来（2026-10-26）**。新增三语 9 个语境、18 条作者句，零新词形或读音。总量 EN 6216 / 939 / 1842（64 层）、ZH 3442 / 930 / 1858、JA 638 / 418 / 835；英文空 words 末层 24 语境、48 作者句。独立有界回归实际 1413 过、0 失败、2 原 ignore，106 唯一组（完整 lib + 105 集成目标），新 12 项各计一次；严格全 target/all-feature Clippy -D warnings 通过（59.91 秒）。真实 before 4 过 / 8 缺、独立预检 113 过 / 15 组及私有子进程不叠加。日文居眠り仅为诚实的疲倦/迟回说明，不是诊疗、状态检测或自动消息。仍为 0.9.8 / build 48，未提交；不声明全仓、Doc-tests、UI/原生、实模、安装、远端 CI 或性能验收，不升版、提交、安装或启用自动化。
<!-- daily-reassurance:end -->

<!-- daily-farewell:start -->
**当前未提交：聊天收尾与告别（2026-10-26）**。本批新增三语 9 个语境、18 条作者句，不增词形或读音。总量为 EN 6216 / 936 / 1836（64 层）、ZH 3442 / 927 / 1852、JA 638 / 415 / 829；英文空 words 末层现有 21 个语境、42 条作者句。独立有界回归实际 1384 过、0 失败、2 原 ignore，103 唯一组（完整 lib + 102 集成目标），新 12 项与独立兼容性 2 项各计一次；严格 Clippy -D warnings 通过（65.06 秒）。首轮 11 组预检 80 过 / 2 失败如实保留；完整 130 向量 A/B 中 129 不变，仅 i s 合理新增一个 Word，严格断言当前全向量后仅作 test-only 历史投影，旧 golden、语料、配额和运行时不改。before 4 过 8 缺、独立重跑 12 组预检 84 过及诊断/私有子进程不叠加。日文包含拜访结束和面对面送别，并非聊天逐句翻译。仍为 0.9.8 / build 48，未提交；不声明本轮全仓、Doc-tests、UI、原生、实模、性能、安装或 CI 验收，不发包、不改个人配置或自动化。
<!-- daily-farewell:end -->

<!-- daily-consideration:start -->
**当前未提交：婉拒、体谅与不给压力（2026-10-26）**。新增三语9组语境、18条作者句，零新词形/读音：EN6216/933/1830（64层）、ZH3442/924/1846、JA638/412/823。英文末层words仍为空，现18语境36作者句，6216首次rank及全部中日读音保持。独立有界回归实际1343过、0失败、2原ignore，96唯一组零筛除（完整lib+95集成目标），新12项只计一次；严格locked/offline全target/all-feature Clippy-Dwarnings通过（60.94s）。Cargo/父等待/独立核验均实际0。真实before4过8缺、独立7组预检57过与私有子进程均不叠加。仅有限作者输入，不推断偏好、发送消息或执行任务；生产算法、模型协议、25包/SDK及分页配额不变。仍0.9.8/build48，未提交；不是本轮全仓/Doc-tests/UI/原生/实模/性能/安装/CI验收，不升版、发包、替换个人安装或恢复自动化。下方旧发布与研发记录原样保留。
<!-- daily-consideration:end -->

<!-- release-0.9.8-source:start -->
**0.9.8 / build48 源码版本准备：只提交与推送，不创建对外发行。** 五批日常交流新增45组三语语境、90条作者句，零新词形或读音。EN6216/930/1824（64层）、ZH3442/921/1840、JA638/409/817；全部6216英文首次rank、既有中日读音/flags/顺序保持。新版本独立完整Rust实际2865过、0失败、32原ignore，306唯一组含Doc-tests且零筛除，60新项只计一次。另19项隔离UI门禁、严格locked/offline全target/all-feature Clippy-Dwarnings实际通过（60.24s），Python合计100项（含17项临时文件工具测试）独立记录，不加Rust总数。手工本地产物保留工具及文档纳入源码，不执行清理；生产输入算法、模型协议、25包/SDK和分页配额保持。远端准确提交CI尚待独立确认；不声明新包验收、实模、物理键盘、性能或个人安装。不创建0.9.8标签、GitHub Release或安装包，不恢复定时任务；已发布0.9.7仍是下载基线。

## Earlier development records (historical)

The pending and uncommitted labels below describe their recorded snapshots; they are not the current0.9.8 source-validation status.
<!-- release-0.9.8-source:end -->

<!-- daily-rescheduling:start -->
**当前未提交：日常临时变动、改期与计划调整（2026-10-25）**。复用既有词形和读音，新增三语9组语境、18条作者句：EN6216/930/1824（64层），ZH3442/921/1840，JA638/409/817。英文继续扩充第64层daily_presence_dialogue，words仍为空，本层现15语境30作者句，不增第65层；全部6216首次rank保持。独立有界回归1318过、0失败、2原ignore，93唯一组零筛除（完整lib+92集成目标），新12项只计一次；严格locked/offline全target/all-feature Clippy-Dwarnings实际main/owning均0（72.87s main process）。终局QA实际Cargo主进程/独立核验均0，父等待进程实际0，与Cargo主退出码分别记录。本轮真实before为4过8失败，main/owning实际101/1；before、独立预检及私有子进程结果不加终局总数。有限作者输入，不读取日历或代为改约；生产算法、模型协议、25包/SDK及分页配额保持。本轮不是全仓/Doc-tests/UI/原生键盘/实模/性能/安装/远端CI验收。仍0.9.7/47未提交，不在已发布0.9.7包内；不提交推送、发布、替换日常安装或恢复定时任务。下方旧记录完整保留为历史。
<!-- daily-rescheduling:end -->

<!-- daily-alternatives:start -->
**当前未提交：日常备选、选择与商量（2026-10-25）**。复用既有词形和读音，新增三语9组语境、18条作者句：EN6216/927/1818（64层），ZH3442/918/1834，JA638/406/811。英文继续扩充第64层`daily_presence_dialogue`，`words`仍为空，不增第65层；全部6216首次rank保持。独立有界回归1280过、0失败、2原ignore，87唯一组零筛除（完整lib+86集成目标），新12项只计一次；严格locked/offline全target/all-feature Clippy-Dwarnings实际main/owning均0（70.63s main process）。终局QA实际Cargo主进程/独立核验均0，父等待进程实际0，与Cargo主退出码分别记录。真实before为4过8失败，main/owning实际101/1；另保留首RED3过9失败：新fixture把作者句子串误认成独立JSON值，仅精确修该guard，作者常量、test名字和旧断言不动后重跑before。before、独立预检及私有子进程结果不加终局总数。有限作者输入，不推断真实偏好或代做决定；生产算法、模型协议、25包/SDK及分页配额保持。本轮不是全仓/Doc-tests/UI/原生键盘/实模/性能/安装/远端CI验收。仍0.9.7/47未提交，不在已发布0.9.7包内；不提交推送、发布、替换日常安装或恢复定时任务。下方旧记录完整保留为历史。
<!-- daily-alternatives:end -->

<!-- daily-rephrasing:start -->
**当前未提交：日常改口、换述与不确定表达（2026-10-25）**。复用既有词形和读音，新增三语9组语境、18条作者句：EN6216/924/1812（64层），ZH3442/915/1828，JA638/403/805。英文继续扩充现有第64层`daily_presence_dialogue`，`words`仍为空，不增第65层；全部6216首次rank保持。独立有界回归1242过、0失败、2原ignore，82唯一组零筛除（完整lib+81集成目标），新12项只计一次；严格locked/offline全target/all-feature Clippy-Dwarnings实际main/owning均0（58.68s main process）。终局QA实际Cargo主进程/独立核验均0，父等待进程实际0；父等待进程状态与Cargo退出码分别记录。首有界轮父等待进程143且Cargo主退出码未获证实，保留为未验收；真实before为4过8失败（main/tool101）；before、5目标预检、首未验收轮及子进程结果不加终局总数。仅有限作者输入，不是硬编码翻译、状态感知或事实核查，也不验证内容真伪；生产算法、模型协议、25包/SDK及分页配额保持。本轮不是全仓/Doc-tests/UI/原生键盘/实模/性能/安装/远端CI验收。仍0.9.7/47未提交，不在已发布0.9.7包内；不提交推送、发布、替换日常安装或恢复定时任务。下方旧记录完整保留为历史。
<!-- daily-rephrasing:end -->

<!-- daily-turntaking:start -->
**当前未提交：日常接话与配合（2026-10-25）**。复用既有词形和读音，新增三语9组语境、18条作者句：EN6216/921/1806（64层），ZH3442/912/1822，JA638/400/799。英文扩充现有第64层`daily_presence_dialogue`，`words`仍为空，不增第65层；全部6216首次rank保持。首次独立有界回归1406过、0失败、2原ignore，110组零筛除（完整lib+109集成目标），属于测试模块接线修正前的源码。首次严格Clippy因重复加载测试helper失败（exit101）；仅修两处测试模块引用。修正后的独立终局8集成目标/8组零筛除，75过、0失败、0ignore，新12项已含一次；严格locked/offline全target/all-feature Clippy-Dwarnings实际通过（10.52s）。两次测试结果分别记录，不相加，也不把修正前1406项称为修正后完整源码验收。仅有限接话、等候与配合输入表达；生产算法、模型协议、25包/SDK及分页配额保持。本轮不是全仓/Doc-tests/UI/原生键盘/实模/性能/安装/远端CI验收。仍0.9.7/47未提交，不在已发布0.9.7包内；不感知状态、不执行任务、不发送消息，不提交推送、发布、替换日常安装或恢复定时任务。下方旧记录完整保留为历史。
<!-- daily-turntaking:end -->

<!-- daily-presence:start -->
**当前未提交：暂离与回来继续交流（2026-10-25）**。新增三语9组语境、18条作者句，零新词形/读音：EN6216/918/1800（64层），ZH3442/909/1816，JA638/397/793。英文追加独立末层，原63层及全部6216首次rank保持；25包/SDK、生产算法、模型协议和分页配额不变。独立有界回归1316过、0失败、2原ignore，100唯一组（完整lib+99集成目标）零筛除，新12项只计一次；严格全target/all-feature Clippy-Dwarnings通过（58.49s）。仅有限输入表达，不探测在线状态、发送消息或安排任务；不是全仓/Doc-tests/UI/原生键盘/实模/性能/安装/远端CI验收。仍0.9.7/47未提交，不在已发布0.9.7包内，不替换日常安装、不恢复定时任务。下方旧准备期pending和未提交记录保留为历史。
<!-- daily-presence:end -->

<!-- release-0.9.7:start -->
**New source candidate: 0.9.7 / build 47 — Everyday dialogue fallback.** Six batches add 57 trilingual contexts / 114 authored sentences, three English forms and one Chinese Word reading. One independent versioned full Rust run passes 2,805 tests / zero failures / 32 original ignores in 301 unfiltered groups including Doc-tests; all 70 new cases occur once. Separately, 19 isolated UI gates and strict all-target/all-feature locked-offline Clippy with warnings denied pass (61.25s main process), not added to the Rust total. Only six data strings were withdrawn to restore old Chinese pools; production algorithms, model protocols, 25 packs/SDK and candidate budgets remain unchanged. Exact-commit remote CI and accepted-package validation remain pending; no 0.9.7 tag, download or publication is claimed. The six uncommitted batch records below remain historical. The personal installation and cancelled automation remain unchanged. See [0.9.7 preparation](../../../releases/0.9.7.md).
<!-- release-0.9.7:end -->

**当前未提交：日常进度反馈（2026-10-24）**。复用既有词，新增三语9语境、18作者句，零新词形/读音；EN6216/915/1794（63层），ZH3442/906/1810，JA638/394/787。独立单次有界回归1194过、0失败、2原ignore，83组零筛除（完整lib+82指定集成目标），11新项只计一次；严格all-target/all-feature Clippy-Dwarnings实际通过（59.61s main process）。旧数据、模型协议、生产算法、25包/SDK、分页配额和0.9.6/46版本不变。仅有限进度表达，不执行任务、发送消息或自动催办；非本轮全仓/Doc-tests/UI/原生/实模/性能/安装/远端CI验收，未提交、不在已发布0.9.6包内，不恢复已取消自动跟进。

**当前未提交：日常澄清与确认（2026-10-24）**。复用既有词，新增三语9语境、18作者句，零新词形/读音；EN6216/912/1788（63层），ZH3442/903/1804，JA638/391/781。独立单次有界回归1319过、0失败、2原ignore，99组零筛除（完整lib+98指定集成目标），11新项只计一次；严格all-target/all-feature Clippy-Dwarnings实际通过（62.53s main process）。旧数据、模型协议、生产算法、25包/SDK、分页配额和0.9.6/46版本不变。仅有限澄清表达，不执行预约、任务或通用问答；非本轮全仓/Doc-tests/UI/原生/实模/性能/安装/远端CI验收，未提交、不在已发布0.9.6包内，不恢复已取消自动跟进。

**当前未提交：日常沟通与安排（2026-10-24）**。复用既有词，新增三语9语境、18作者句，零新词形/读音；EN6216/909/1782（63层），ZH3442/900/1798，JA638/388/775。独立单次有界回归1215过、0失败、2原ignore，83组零筛除（完整lib+82指定集成目标），10新项只计一次；严格all-target/all-feature Clippy-Dwarnings实际通过（71.93s main process）。旧数据、模型协议、生产算法、25包/SDK、分页配额和0.9.6/46版本不变。仅日常沟通表达，不实际发送消息或安排预约；非本轮全仓/Doc-tests/UI/原生/实模/性能/安装/远端CI验收，未提交、不在已发布0.9.6包内，不恢复已取消自动跟进。

**Uncommitted follow-up — small everyday essentials (2026-10-24).** Before 0.10.0, high-frequency authored EN/ZH/JA fallback remains the focus. This batch adds three English forms, `comb`, `handkerchief` and `hairbrush`, plus nine trilingual contexts / 18 authored sentences; no new Chinese/Japanese readings. The existing author-token index registers the three forms, while layer63 `daily_essentials_dialogue.words` stays empty. Totals: EN 6,216 / 906 / 1,776 (63 layers); ZH 3,442 / 897 / 1,792; JA 638 / 385 / 769. One independent bounded run passes 1,311 tests, zero failures and two original explicit ignores in 93 unfiltered groups (complete library plus 92 selected integration targets); the 11 new cases are included once. Strict all-target/all-feature Clippy with warnings denied passes. The retained first bounded run failed one old Japanese replay; only the new sock-author context was replaced by an existing raincoat word before the independent final rerun. Old 6,213 first-seen ranks, production algorithms, model protocols, 25 packs/SDK and version 0.9.6/46 remain unchanged. This is finite location dialogue, not item sensing, advice or device control. No new full-repository, Doc-tests, native/UI, real-model, installation, performance or remote-CI acceptance. The batch is uncommitted and absent from the published 0.9.6 assets.

**Uncommitted follow-up — personal items and everyday accessories (2026-10-24).** Before 0.10.0, authored EN/ZH/JA fallback coverage remains the main development focus. This batch adds 12 contexts / 24 authored sentences, with no new word forms or readings: EN 6,213 forms / 63 layers / 903 contexts / 1,770 sentences; ZH 3,442 / 894 / 1,786; JA 638 / 382 / 763. One independent bounded run passes 1,135 tests, zero failures and two original explicit ignores in 70 unfiltered groups (complete library plus 69 selected integration targets); the 11 new cases are included once. Strict all-target/all-feature Clippy with warnings denied passes. Production algorithms, model protocols, 25 packs/SDK and version 0.9.6/46 are unchanged. This is finite text, not item sensing or accessory advice. No new full-repository, Doc-tests, native/UI, real-model, installation, performance or remote-CI acceptance. The batch is uncommitted and absent from the published 0.9.6 assets.

**Uncommitted follow-up — living-room small items (2026-10-24).** Adds one Chinese Word reading (`yao'kong'qi → 遥控器`) and nine contexts / 18 authored sentences across EN/ZH/JA. English reuses all 6,213 forms: 62 layers / 897 contexts / 1,758 sentences; Chinese 3,442 readings / 891 contexts / 1,780 sentences; Japanese 638 readings / 379 contexts / 757 continuations. One independent bounded run passes 1,093 tests, zero failures and two original explicit ignores in 66 unfiltered groups (complete library plus 65 selected integration targets). The 12 new cases are included once; strict all-target/all-feature Clippy with warnings denied passes. Old data, historical windows/hashes, production algorithms, model protocols, 25 packs/SDK and version 0.9.6/46 remain unchanged except the explicit data append and current test-total maintenance. This is finite text, not item sensing or device/battery advice. No new full-repository, Doc-tests, native/UI, real-model, installation, performance or remote-CI acceptance. The batch is not in the published 0.9.6 assets.

<!-- release-0.9.6:start -->
**New source candidate: 0.9.6 / build 46 — Everyday fallback and candidate continuity.** This includes six vocabulary batches (20 English builtin forms, 31 Chinese and 16 Japanese Word readings, 81 contexts and 162 authored sentences) plus three bounded Chinese/Japanese candidate-compatibility repairs. The independent versioned full Rust run passes 2,735 tests / zero failures / 32 original ignores in 294 unfiltered groups including Doc-tests. Separately, 19 exact isolated UI gates and strict all-target/all-feature Clippy with warnings denied (58.69s) pass. Exact-commit remote CI and accepted-package validation remain pending; no 0.9.6 tag, download or publication is claimed yet. The cancelled automation stays cancelled and the personal installation is unchanged. Earlier source/uncommitted/pending records below remain historical. See [0.9.6 release preparation](../../../releases/0.9.6.md).

Source-preparation evidence: `/tmp/suzaku-release-0.9.6.8swV1x/`. The actual pre-version dirty archive has 983 files; 972 immutable files and five exact metadata authorities (eight values) are retained. The complete-run result must come from this version, never the earlier 2705-pass full run or 1021-pass bounded run. Isolated UI uses private Xvfb/D-Bus/XDG; it is not personal-desktop or physical-keyboard acceptance.
<!-- release-0.9.6:end -->

Historical implementation notes, including earlier behavior and experimental platforms.
Start with the [README](project-readme.md) and [known limitations](../../../known-limitations.md).

**Current published baseline: 0.9.5 / build 45, exact source
`de42d39a0b9b24799f45fd5424a10e5859b37532`.** All eight required gates of
[CI run 39894489515](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/39894489515)
passed. Accepted artifact `12476299897` was independently validated, and the Linux tar/deb
plus their two checksum assets were re-downloaded and compared before publishing the
[non-latest Linux Alpha prerelease](https://github.com/chiharu-kiryu/Suzaku-map/releases/tag/v0.9.5).
The personal installation remains unchanged; the cancelled publication automation remains
cancelled. The current recycling vocabulary follow-up is still uncommitted at version0.9.5/45
and is not in those release assets. No new CI, installation or automation is part of this batch.

The overview and preparation paragraphs immediately below retain their original historical
candidate/pending labels. They do not undo the completed0.9.5 publication or constitute
acceptance for the newer recycling work; its own work record is below.

**New source candidate:0.9.5 /build45 — Kitchen and bedtime fallback.** The release-preparation
record below supersedes earlier current/uncommitted labels without rewriting their history.
New versioned local and exact-commit package acceptance are required; no cancelled automation
is resumed and the personal installation remains unchanged.

Current source candidate: **0.9.4 / build 44 — Everyday spaces and candidate continuity**.
The uncommitted kitchen-vocabulary follow-up below starts from clean `d2b0a1a` and does not
resume the cancelled release automation, change versions or update the personal installation.

The route-coordination, call-recovery, storage and restocking vocabulary follow-ups,
plus basic washcare/paper vocabulary, immutable-catalog indexes and Japanese authored-progress/long-vowel slot repairs, now follow released source `4108bc0`.
They are now included in published 0.9.3, not that older commit's CI, package acceptance
or release assets. Current follow-up validation is recorded below, separately from historical
0.9.2 work. Earlier "uncommitted/unreleased" headings retain their development-time scope.
Published/installed status must not be inferred from source version synchronization.

The released baseline is **0.9.3 / build 43**, a [Linux Alpha prerelease](https://github.com/chiharu-kiryu/Suzaku-map/releases/tag/v0.9.3), not latest.
Its release and four Linux package/checksum assets are published. The dressing, room-comfort,
stationery, reading and plants follow-ups are included in the 0.9.4 source candidate, outside
those published 0.9.3 packages; the personal installation is unchanged.
The historical **0.9.2 source preparation** includes the everyday-messaging,
appointment/walk-in and aftercare/packaging follow-ups, plus the retained English/Japanese
candidate hot-path work. Candidate version synchronization does not change published assets.
Historical unreleased/uncommitted headings retain their development-time status.
The published 0.9.1 baseline includes the earlier model/pack organization, sharing,
belongings, borrowing, basic Chinese readings and candidate-source repairs below;
individual validation records retain their original scope. Parent `ef0e920`
contains sharing and the native core-session repair; those changes are included,
not new English-provider changes. The additional Japanese pagination repair
below was included in 0.9.1. Its preparation-time candidate records remain
historical. A source commit
and local validation do not substitute for exact-commit package acceptance.
See [0.9.2 release notes](../../../releases/0.9.2.md). Earlier failed release runs remain
historical evidence; their artifacts must not supply this version.

## Current priority: Chinese and English input on Linux

Polish these two input languages before expanding language coverage or visual features.
English focuses on word endings, context-sensitive next words and short-sentence continuation.
Simplified Chinese focuses on continuous/separated Pinyin, unfinished readings, useful word/sentence
choices and continued typing after conversion. Both must retain literal input, deliberate adoption,
one-step completion undo, Space continuity and exact explicit submission, with or without a model.

Gradually extend basic Japanese Romaji/Kana and everyday fallback while keeping Chinese/English
as the core. Preserve the existing interface/translation languages; do not equate eight interface
languages with eight complete native input systems. Mixed Chinese/English,
broader vocabulary and real-model latency/quality still need work. Treat input-state correctness,
authored offline examples and real-model quality as separate acceptance gates.

The [local lexicon](lexicons.md) is the fallback when model capabilities are
unavailable, not a substitute for open-ended model generation. Publish local candidates immediately,
including while prediction is pending; disabled, missing, failed, timed-out or empty providers must
not block basic word/sentence adoption, editing or exact commits. Prioritize high-frequency gaps
over corpus size, preserve old ranks, and keep vocabulary data independent of model and host code.

The paired [English](../../../../tests/english_completion_quality.rs) and
[Chinese](../../../../tests/chinese_completion_quality.rs) regression suites provide a reproducible starting point,
not a general language-quality score. The first follow-up fixes separated Pinyin within existing
dictionary entries; see the [N47 audit](../../../bug-audit-bilingual-core-2026-09-24.md).

<!-- work-followup-detail:start -->
## Work follow-up vocabulary — 2026-10-28

Added three authored contexts and six sentences per language for meeting action items, deadlines, progress, handover and consultation. English uses existing word forms; Chinese and Japanese use existing readings. The predecessor includes the uncommitted work-clarification batch, which is retained byte-for-byte after removing this batch.

The independent local regression ran 78 groups (library and 77 integrations): 1205 passed, 0 failed, 2 existing ignores, no filtering. The six new tests are included once. They cover local word and sentence candidates, exact commit/undo, Chinese tone and spacing, Japanese kana, unavailable-model fallback and coexistence with private recommended packs. Strict all-target/all-feature Clippy also passed in 64.10 seconds. The source digest for both checks is 450d66f3e23dc50708da399add002a253d2531e196d36f64e640df20a4d8777a; regression log SHA256 e31d3c4a004a7b4a637218f415fa34b0f251364be2b28b6643c5ff9bb667789b. This is targeted local verification, not full-repository, installed-desktop, native IBus or real-model acceptance.

An earlier broad-test command named two nonexistent targets and ran no tests; the target list was corrected before the independent regression. This batch remains uncommitted and does not change the 0.9.9 source version or published installation.
<!-- work-followup-detail:end -->

<!-- work-clarification-detail:start -->
## Work clarification and asynchronous replies — 2026-10-28

This uncommitted data-only batch follows source commit f3a7417d9e16357b550a463da1d0f91b0415e5fc. It adds three contexts and six fixed authors per language: checking version/unchanged scope before edits, asking for concrete feedback and allowing dependency checks before an asynchronous reply. Chinese reuses 待确认 / 修改意见 / 不急着回复; Japanese reuses 役割 / 用語 / 情報. No form, reading, rank, provider, decoder or budget changes.

Actual fresh bounded validation: 1482 passes, zero failures, 2 original ignores, 115 unique groups (complete library plus 114 selected integrations), zero filtered or measured cases. The twelve new cases occur once; child private-pack results, preflights and earlier full runs are not summed. Report 0b908b3816ab42bcaf01225f665efec51b5a4ef3b2abd8423dfeb87e839c7516; log 315eb71fdff440054d7d8d244839996cf402385fe6bec0aeb1b75df1a4a999b0; receipt 5f118056d33248aeb687551530d7d4c7eb53262eb17ae49a3b91a22997a6b976; invocation d212c2a76d9942c3b54941ddf4d0fe58; source path/mode/content digest 3dca9570e33b4e7f267f8d52cf90403e0970ce85a43f3201281a29eeb29f9ca4. Independent strict all-target/all-feature Clippy (-D warnings) completes in 67.255164679 seconds; report 91048095d7598d91fb942d027593c8e2a860fb9e07cc32962658899221148785; log 8542cbaecf1303821242d5d68a3e4a1200eab9befd884a93597e08e165916ef3; invocation 20ad89ab9b1d4957b66bea19e8bd8bd9. Each actual Cargo, owning process and evidence verifier exits zero. This is not all-repository/Doc-tests/UI/native/model/performance/installation/remote-CI acceptance.

The original tests-first run really returned Cargo 101 with four passes/eight failures. The first ten-target preflight retained a 10-pass/2-failure new suite: xiu gai yi jia completely spells older 修改衣架 while also prefixing 修改意见 (jian). Both new sentences exist, at zero-based slots 5 and 6 with scores 78.5/78.0, across the unchanged six-row page boundary. The first fixture 8408b192cb40f5b5b98df24ca40e1033a169465cf729fdbdad20d906d3eb5741 is retained in the task directory with both failing logs; only this exact new-fixture probe was corrected to require the measured ten-slot pool, old 修改衣架 choice, new Word at slot 1, both exact sentence slots/scores, and exact commits. Other tested Chinese and Japanese positive inputs require both authors on page one; each English branch requires its matching author on page one. Full jian and Han forms remain positive. The first complete 115-group bounded run then really failed only the legacy English reply vector: two new sentences at scores 79/78.5 extend the unchanged reply/replying Word pair at 100/92. A 37-line exact test-only guard checks every field and row of that four-item current vector before removing only the two additions; the original b5264003914456ef golden is independently recomputed from the exact old pair and remains unchanged. That failed log is preserved, not combined into the independent final run. No production assertion, limit, old golden or author was relaxed. Japanese よう is only a literal/old-Word boundary, not a promise for both new 用語 authors; full ようご is positive. Existing short pools may evolve with data; a selected frozen replay pass is not a universal arbitrary-prefix invariance claim.

The 55 count-maintenance paths change 157 lines/207 numeric operands only; exact inverse checks restore HEAD bytes. The previous work resource helper receives only five outer-inverse wiring lines, and the messaging fixture only the 37-line exact reply guard. Old readings, data order, English 6216 first-seen ranks and all 25 packs/SDK remain unchanged. Version/build remains 0.9.9/49. This batch is not in pushed f3a7417; no new commit/push/tag/Release/package/install or timer is performed.
<!-- work-clarification-detail:end -->

<!-- release-0.9.9-source-detail:start -->
## 0.9.9 source-only local validation — completed 2026-10-28

This update combines consideration/declines, farewells, reassurance/check-ins, apologies/corrections and workplace progress/scope/meeting/handover feedback. The first four batches add three contexts and six authors per language; the workplace batch adds four and eight. Combined growth is 48 contexts / 96 authored sentences, with no new English forms or Chinese/Japanese readings. Totals are EN 6216 / 946 / 1856 / 64 layers, ZH 3442 / 937 / 1872 and JA 638 / 425 / 849. The empty-words English last layer has 31 contexts / 62 authors.

The fresh versioned whole Rust run actually passes 2929 tests, zero failures and 32 original ignores in 313 complete unfiltered groups: library, ten binary/main targets, 301 integrations and Doc-tests. All 306 previous complete group identities, test order/status and ignore details are exact; five twelve-case dialogue suites plus two two-case compatibility suites contribute 64 new tests once. Actual child / owner / verifier exits are 0 / 0 / 0. Full report 84b36f2df7c969d91be9b3b898730d22c3f77224a45e0b78305d86989e4345fd; log 8d178db741b06116918b8faa36279dec2ed248d23cbf5797d42873324bd4a285; receipt 11717dee396d1ee2932c15e1347cc9556faf569c1e4f71b4eb8e0b0b248507c0; invocation fd78e6812d484abb878996f1d96d133b. Earlier bounded counts, before/preflight failures or successes, A/B diagnostics and private child summaries are not added to the full result.

Separately, 19 exact named UI gates pass: eighteen panel gates and one startup/instance gate on private Xvfb/D-Bus/XDG with the original 90-second envelopes. Discovery-only --list output and 270 unselected panel cases per exact run are not passes. This is not personal-desktop, native IBus, physical-keyboard or hardware acceptance. UI report 27bc808d100317371e4754b3425842ac1407ef735c7e2d404296a2fdf5375df3; log 61405550e14f58902a8ea2fc209bdf56cbfdaa1c862afee29ca2fd6823e16d95; receipt a5775a6689dd018ebca146196862021ff46b55d12184e955212320c25ca5c3bc; invocation ee39215f7db245a49c89bec95b60d06b. Strict locked/offline all-target/all-feature Clippy with warnings denied actually completes in 64.194548129 seconds; report 136e296ba546072a9e2e8a335b2e7fcaf0273fd3119e2d2489b2154dfb1715d9; log 62a6ae3aae7480d8ed0bb884938064ebf7869536592fda006b10215730bb5cad; receipt 10b9401a595bb0c1c755a6d1d2dd67161d725f1c2a2e3fc93089d8881fae64fd; invocation 9965c357081d41ee8cc9a74cee3301b3. UI and Clippy exits are observed separately from their durable child statuses. All three phases bind the same non-seven-document path/mode/content SHA256 6b8a1cd0f4bffbd382f409b6919034dd1f3c216c870c11af0381ed4e66d5ce20.

The English farewell i s and Japanese workplace henk pools have explicit measured data deltas. For henk, 180 of 182 ordered A/B records are unchanged; older 返却 / 返金 Words leave that twelve-slot short pool while complete readings remain selectable. The adapter checks every current vector field, row count and order before restoring the exact complete predecessor, including evicted tails and old score bits. Original goldens, corpora, production input logic, weights, model/provider protocols, 25 data-only packs/SDK, candidate/paging budgets and reading order remain unchanged. Chinese xu'qi still has older 续期 ambiguity; 担当 also prefixes work-pack 担当者 without invented old authors, and broad kana かい is not a first-page new-author promise.

Only source commit and push are authorized. No 0.9.9 tag, GitHub Release, package/upload, personal installation, IME service/configuration change or timer is performed by this validation. Published 0.9.7 downloads and all old development/release records remain unchanged. Exact-commit remote CI, real-model quality, native IBus/Wayland, physical-keyboard, new performance and installation acceptance remain separate.
<!-- release-0.9.9-source-detail:end -->

<!-- work-communication-detail:start -->
## Work progress, scope, meeting coordination and handover feedback — 2026-10-26

Adds four contexts and eight fixed authored sentences per language: twelve contexts and twenty-four authors in total, with no new forms or readings. English covers progress blockers, agreeing scope/deadlines, meeting participation and handover review. Chinese 同步进度、需求、线上会议 and 反馈汇总 cover progress, scope and coordination; Japanese 担当、対象、会議 and 変更履歴 cover responsibility, included work, meeting arrangements and change/handover review. These are finite authored suggestions, not actual work, approval, scheduling, messaging or task execution. Totals: EN 6216 / 946 / 1856 / 64 layers; ZH 3442 / 937 / 1872; JA 638 / 425 / 849. The existing empty-words English last layer now has 31 contexts and 62 authors.

The predecessor is the real 1017-file dirty archive SHA256 096265c82015739b32854644b226892733c6d02ce19e3b805f6bfbbb75d6376c, retaining all four prior uncommitted batches. The frozen twelve-test suite iterates all four cases per language and records an actual outer before result of 4 passes / 8 failures (Cargo / owner / verifier 101 / 1 / 0; log 6ed8f55f3666cdab7a81916299e6e5280f1698e28fe7e1eebc27b595e955f96a). The first 25-target preflight really failed: 180 passes / 4 failures, Cargo / owner 101 / 1, log e73189256919f4906d3683910139e027c1d02c0718df7812022620d47e9792aa; its original log, receipt and failure evidence remain unchanged. A separate final preflight records 186 passes across 26 complete targets; log 263c8639b37fdd3fd02fbf92351e95eb9394e81a2b255ff12e11d226bf936a1d, report 0d4d1e29db2017851826385062d1bb4167165a6d4aa5655e18b8f711c25951e1. Neither preflight, the before phase, A/B diagnostics nor captured private children contributes to final totals.

Fresh bounded QA records 1470 passes, zero failures and two original library ignores in 114 unique unfiltered groups: the complete library plus 113 complete integration targets. The twelve work-communication tests and two strict Japanese replay compatibility tests are new. All previous 110 groups retain their exact test identities/status/reasons; work_pack_japanese and offline_pack_boundaries are older complete targets compared against their original full-run rosters, not counted as new cases. QA report f8385db6d4a8a2cbe76eccd4b7b20cd40d271fb1c3513d9886e6ceada9761cfb; log 58872e13b4d692708f0c177bea5b34f0135556142c417fc365111b88dfbc1399; durable receipt fc8a780f9ea7eb8410cb47babe48e3a225ffaa64fe9520e9062d8e38708ea207. Strict locked/offline all-target/all-feature Clippy with warnings denied completes in 64.937220706 seconds; report a4b63ae3b3728049086cb425f589de532755ee62bec2a10a7d7e59128b476d79; log e1271f77c20744f7962564b4c5c17348aa616fe298e7285fefac0af4befebc74. Both have actual Cargo / owner / verifier exits 0 / 0 / 0 and bind the same non-six-document path/mode/content SHA256 be21a18a54fea5b591eecb000fe17356408be821530bd4a358c24df353fb7142.

The actual Japanese A/B diagnostics compare 182 ordered records (91 per mode, not deduplicated by seed); 180 are byte-for-byte equal, and only index 36, henk, changes in builtin and fixed nine-pack modes. The two new 変更履歴 authored sentences occupy zero-based slots 4/5. The older 返却期限 sentences move to 8/9 with changed score bits; the literal and 返却場所 Word move to 10/11. Older 返却 and 返金 Words are evicted from this twelve-slot short-input pool; the new compatibility tests check their complete readings remain selectable. The test-only adapter first asserts every field, count and order in the complete measured current twelve-row vector and only then restores the exact complete predecessor vector, including the two evicted tails and old sentence score bits. All other replay inputs remain identity; the original corpora, old golden values and production runtime remain untouched. A/B report e79e7ab0d2d60cdad46b33e887e27df0755ecaa0225853d5b75ed880779bad5b; before/after logs 8bce0ea5e95ee410a8bafebe2dc3d88cff4ad5d17cb27823c2abc57738f80465 / c55ca4dea15327b68e2529a7bdec60f943815539aa74a9091ed458c0a2072361.

The near Chinese input xu'qi genuinely also denotes the older 续期 Word; its Word/literal controls remain, and no authored continuation is invented for it. 担当 readings can also prefix the older optional work-pack Word 担当者, which likewise has no authored continuation. These inputs are not presented as unique. Pure kana かい is a broad ambiguity/literal-boundary probe, not a first-page positive for the new authors; full かいぎ is the pure-kana positive for 会議, alongside the fixed Roman/mixed-kana probes. Generic short English inputs may gain candidates, so arbitrary short-root vectors are not promised unchanged. All prior authored bytes, first-seen English ranks, complete Chinese/Japanese reading arrays, old replay goldens, runtime algorithms, model protocols, 25 packs/SDK and 12-row/6-item paging budgets remain unchanged. The exact test-only outer work-communication inverse restores the entire dirty predecessor resource; earlier inverse slices, hashes and assertions remain historical. This is bounded local regression, not full-repository, Doc-tests, UI/native, real-model, installation, remote-CI or performance acceptance. Version remains 0.9.8 / build 48 and this batch is uncommitted. No commit, push, release, installation, personal configuration change or automation is performed; all previous records and published download links remain unchanged.
<!-- work-communication-detail:end -->

<!-- daily-apology-detail:start -->
## Daily apologies, late replies and corrections — 2026-10-26

Adds three contexts and six fixed authored sentences per language, with no new forms or readings. English covers late replies, accepting a correction and taking responsibility; Chinese 漏看消息、看错了 and 抱歉让你等了 cover missed messages and correcting a misunderstanding. Japanese 謝罪 is comparatively formal written apology, not an interchangeable casual-chat equivalent. 再送 and お知らせ cover resending or correcting a notice as finite authored input, not actual delivery, automatic resending or message execution. Totals: EN 6216 / 942 / 1848 / 64 layers; ZH 3442 / 933 / 1864; JA 638 / 421 / 841. The existing empty-words English last layer now has 27 contexts and 54 authors.

The predecessor is the real 1015-file dirty archive SHA256 b507bd40029006f46178e1f850772867ff892ba83ec2815ad40450953df35440, retaining all three prior uncommitted batches. The frozen twelve-case fixture records an actual outer before result of 4 passes / 8 failures (Cargo / owner / verifier 101 / 1 / 0; log 3e50802575cfe03b6ed0f017e1180c0f3ecbb248fb8b0f7613f4486aa94e9ea2). Separate preflight records 146 passes across 19 complete targets; log a03e1b2789390cf1a19cea4808a17996cd2c4e033970614014839319c2ad3720. Neither phase nor captured private children contributes to final totals.

Fresh bounded QA records 1446 passes, zero failures and two original library ignores in 110 unique unfiltered groups: the complete library plus 109 complete integration targets. Only the twelve apology cases are new. All previous 106 groups retain their exact test identities/status/reasons; the three older adjacent targets daily_messaging_chinese, daily_contact_japanese and daily_sharing_japanese are compared against their original full-run rosters, not counted as new cases. QA report 52aec1bc3e14b868b5b417007bebfef43b3ce544a67797f7a0eb98013ad18b0f; log 0c3f7563eeb413ab527b94f08958ea182a40cb158fe55de58f4159168fee12be; durable receipt ef75c2d2366144d1918da2508f3b2d0444b4062f40387d454d83ae2cff3dd2a2. Strict locked/offline all-target/all-feature Clippy with warnings denied completes in 71.490399488 seconds; report ff1b4f5803e6f39280d6e67a9266f3d2f20a593817c4bde1001797bf97eb5135; log e4c296d9a898959a28b295e63a90b6b8287811a6b236a083b0b3e8cebcc677f3. Both have actual Cargo / owner / verifier exits 0 / 0 / 0 and bind the same non-six-document path/mode/content SHA256 096bfbd65d38fa85367cacdd1448e12356ebc530c03e0a00116a7cabdff863e1.

The short Japanese inputs saiso / SAISO / さいそ remain genuinely ambiguous with the older 再送信 Word; the old complete readings and absence of authored continuations for that Word remain unchanged. Finite English sorry/thanks/that branches do not promise invariant arbitrary short-root candidate pools. All prior authored bytes, first-seen English ranks, complete Chinese/Japanese reading arrays, old replay goldens, runtime algorithms, model protocols, 25 packs/SDK and 12-row/6-item paging budgets remain unchanged. The exact test-only outer apology inverse restores the entire dirty predecessor resource; earlier inverse slices, hashes and assertions remain historical. This is bounded local regression, not full-repository, Doc-tests, UI/native, real-model, installation, remote-CI or performance acceptance. Version remains 0.9.8 / build 48 and this batch is uncommitted. No commit, release, installation, personal configuration change or automation is performed; all previous records and published download links remain unchanged.
<!-- daily-apology-detail:end -->

<!-- daily-reassurance-detail:start -->
## Daily check-ins, reassurance and taking things slowly — 2026-10-26

Adds three contexts and six fixed authored sentences per language, with no new forms or readings. English covers arrival check-ins; Chinese 别担心、慢慢来 and 注意身体 cover reassurance and everyday care. Japanese お元気ですか and お久しぶり check in or reconnect; 居眠り honestly explains tiredness or a late reply, not diagnosis, monitoring, proof of safety or automatic messaging. Totals: EN 6216 / 939 / 1842 / 64 layers; ZH 3442 / 930 / 1858; JA 638 / 418 / 835. The existing empty-words English last layer now has 24 contexts and 48 authors.

The predecessor is the real 1013-file dirty archive SHA256 7f2318f53198c9e8940f3e5bb903ddd8d970754f53558de557ca42117fc553aa, retaining both prior uncommitted batches. The frozen twelve-case fixture records an actual outer before result of 4 passes / 8 failures (Cargo / owner / verifier 101 / 1 / 0; log b4cfb917de1e5948ebc72c7cea50c8b76f788bf2b594fee3c95dd94d572eec22). Separate preflight records 113 passes across 15 complete targets; log 1270b6c483410b369e78cdf06634457fc8fd8afccf14f2f2ad26f88d3e321b43. Neither phase nor captured private children contributes to final totals.

Fresh bounded QA records 1413 passes, zero failures and two original library ignores in 106 unique unfiltered groups: the complete library plus 105 complete integration targets. Only the twelve reassurance cases are new. All previous 103 groups retain their exact test identities/status/reasons; the two older CJK neighbors daily_chinese_vocabulary and daily_routine_japanese are compared against their original full-run rosters, not counted as new cases. QA report f2d6827cf36386ea396a23cd09d66e84ce0fe2f337e5f8ac513bf7d51ae3495f; log c59274e41583f201bc259cd21cbcd78c86bf5fb311dabe4d14db1aee39ec365a; durable receipt 2f617c303883da80383ad238de0d9719e2ac239cdacdcdad1911c0bbadf61a3b. Strict locked/offline all-target/all-feature Clippy with warnings denied completes in 59.909290656 seconds; report ab280c3d6291710a59ea95f4c5f5d9c31e6a526d424c0b391bb4d21988867879; log 3e0cf90af1917f5e36429ad587340b49d67c9303d301f683e74a6a69e8e90354. Both have actual Cargo / owner / verifier exits 0 / 0 / 0 and bind the same non-six-document path/mode/content SHA256 71a564d2a18cdf8f4ca000ed94c6c0b85d08b3c6c663dbe47b0bc990273f9e96.

All prior authored bytes, first-seen English ranks, complete Chinese/Japanese reading arrays, old replay goldens, runtime algorithms, model protocols, 25 packs/SDK and 12-row/6-item paging budgets remain unchanged. The exact test-only outer reassurance inverse restores the entire dirty predecessor resource; earlier inverse slices, hashes and assertions remain historical. Finite authored choices do not promise invariant arbitrary short-root candidate pools. This is bounded local regression, not full-repository, Doc-tests, UI/native, real-model, installation, remote-CI or performance acceptance. Version remains 0.9.8 / build 48 and this batch is uncommitted. No commit, release, installation, personal configuration change or automation is performed; all previous records and published download links remain unchanged.
<!-- daily-reassurance-detail:end -->

<!-- daily-farewell-detail:start -->
## Daily conversation endings and farewells — 2026-10-26

Adds three contexts and six fixed authored sentences per language, with no new forms or readings. English covers returning to work or dinner, keeping in touch, and ending a chat. Chinese uses 先这样吧、下次再聊 and 保持联系. Japanese お邪魔しました、おかげ and 見送り cover ending a visit and face-to-face leave-taking; they are not sentence-by-sentence chat translations. Totals: EN 6216 / 936 / 1836 / 64 layers; ZH 3442 / 927 / 1852; JA 638 / 415 / 829.

The predecessor is the real 1009-file dirty archive, SHA256 c3bea5e1340a5c749cae3ceb61fbcbf3f90711bdcb037b6abc6f9b1ec0e2fe47, including the uncommitted consideration batch. The fixed twelve-case fixture records an actual outer RED of 4 passes / 8 missing-choice failures (Cargo / owner / verifier 101 / 1 / 0; log e078a2b080793c2c9fc59945c3d8c0d91c2e3b318fd951b9a6ae47b236398756). The initial 11-target preflight actually records 80 passes / 2 failures (Cargo / owner / verifier 101 / 1 / 0), both original English complete-vector fingerprint guards; its unchanged log f82b7c4f100da9b3ca5efe7e28289afc1c8eb158a68cfd340ce97ede5c2acbe8 and receipt 81dfcc6319bca09aae1c14976dcf501dd69173cea73e80dfa262640fdb50b3f6 are retained. The separate final 12-target preflight is rerun and passes 84; log efeb0bc222887511f5fbb11acb6c56d46ed842fa9523d73a6a1004dd164eadce. Before, both preflights, diagnostic A/B and captured private-child results are excluded from final totals.

The same public diagnostic corpus was executed against the real dirty-before resources and the appended resources with every other source path, mode and byte unchanged. All 130 ordered vectors, including repeated seeds, were compared across text, label, kind, source and score bits: 129 are completely unchanged. Only seed i s adds the second-page i should Word at zero-based position 6 (score bits 1118568448), from 10 rows to 11; no old row is evicted or rescored. A/B report d9bd4ee964a7fb397c2d72c0aad3be4769ab98809979d9e9417c6b835bed6c1e; before log 1b8bf878e008b4abd8e80e9ebff80f39ec4ddc6fc4f367405b51c2c50c24af05; after log 11c8cf10209a3b08ed68cf7628ff4193e4548a6d08f18c8cbe2ced4276e4c608. Both actual Cargo / owner exits are 0 / 0; these are diagnostic executions, not additional acceptance passes.

Fresh bounded QA passes 1384, with zero failures and two original library ignores across 103 unique unfiltered groups: the complete library plus 102 complete integration targets. All twelve new authored-resource tests and both independent compatibility regressions occur once. QA report 4e2484ffbca034b88840d3cdfdb92634866f3cadd00d1bb5e60fa7431d970229; log b67733c89bc7f6e2ce735ae21ad519a3976936e7a0621b8427b9ff97343511c4; execution receipt 5f11b9c358d7936406b9d9da71075a89b23eef859d10abe227f8e39f8c8d490b. Strict locked/offline all-target/all-feature Clippy with warnings denied passes in 65.064043453 seconds. Clippy report de4a09be4f15658222020d96f17dfdbf9af7e5beafadf44e5aabc9e88e86de13; log e1271f77c20744f7962564b4c5c17348aa616fe298e7285fefac0af4befebc74. Both have actual Cargo / owner / verifier exits 0 / 0 / 0 and bind the same non-six-document path/mode/content SHA256 44bfd732e53d871ae8571774640527cbc20880b030f91b70e539bb5fb9f19b82.

The first 63 English layers, all 6216 first-seen ranks, complete Chinese/Japanese reading arrays, 25 packs/SDK, model protocols and 12-row/6-item paging budgets remain unchanged. Test-only raw inverses restore the full dirty predecessor bytes; runtime candidates use the complete current resources. Generic English i should and thanks pools may gain choices, so arbitrary short-prefix invariance is not claimed. The prior consideration helper receives only the exact outer farewell adapter. The separate replay helper is test-only: it gates exactly en / i s / no packs, asserts all eleven current rows and every field, then removes only the measured added Word before the existing historical replay chain. Independent literal before/after vectors, the two raw 130-vector hashes and mutation/scope guards cover this projection. The original optimization goldens, corpus, row and paging quotas, scores, runtime logic and all other historical projections remain unchanged.

Version remains 0.9.8 / build 48 and this batch is uncommitted. These are finite authored suggestions, not contact management, sending messages or detecting that a conversation has ended. This bounded run does not establish full-repository, Doc-tests, UI/native, real-model, performance, installation or remote-CI acceptance. Published 0.9.7 links and all previous records remain unchanged; no release, personal configuration change or automation is claimed.
<!-- daily-farewell-detail:end -->

<!-- daily-consideration-detail:start -->
## Daily considerate declines and no-pressure replies — 2026 10 26

Adds three contexts/six fixed authored sentences per language, with zero new forms or readings. EN: thanks for the offer, but i'd rather (wait/stay); you can take your time and (reply/decide); please don't feel bad about (saying/asking). ZH: 心意领了 / 不用特意 / 看你方便. JA: ゆっくり / よろしければ / ご親切. EN 6216/933/1830/64; ZH 3442/924/1846; JA 638/412/823. The existing empty-words layer 64 now has 18 contexts/36 authors; the first 63 layers, all 6216 English first-seen ranks and complete Chinese/Japanese reading arrays remain exact.

The frozen twelve-case fixture has a real before result of 4 passes/8 missing-choice failures (Cargo/owner/verifier 101/1/0; log SHA256 4d4d61bae48a7627ec72e81a027dbcae328048ce7e7d10fc203b5cf78f0c3078). The separate seven-target preflight passes 57 (log SHA256 2cde92f407a5e15bac879d1c587bac9ed6a894f98076f217711cb31d86daa3e5). Neither run nor captured private children contribute to the final total. The initial before verifier rejected captured child diagnostics; its failure record is retained, and outer-roster parsing was corrected without changing the fixture, helper or authored constants.

Fresh bounded QA passes 1343, zero failures and the two original library ignores in 96 unique unfiltered groups: complete lib plus 95 complete integration targets. The twelve new tests each pass once, including private 8/8/9-pack workflows and synthetic model-unavailable states. QA report SHA256 6c6aaf0225675b4721bbaafbedc6229ed8f0cacaeb24e27c2019216885e64aa5; log SHA256 10c65fd12951bab024a305442ead223e4c10787d40b4057795d9a17a0507c635; durable execution SHA256 26a9410f71cffebb7e43616a5fa07536a500e4c8576b050e83526a29c4a5e2b1. Strict locked/offline all-target/all-feature Clippy with warnings denied passes in 60.943850236 s main process; report SHA256 a6115f8a01954b6d1423da8ad291525212658ce09cb7e212d9cdcf81156ca4a0; log SHA256 9e3ee3bebb4a120a2f3d62573618086a5b20186123f010daf097a88ef816a5cd. Both have actual Cargo/owning/verifier exits 0/0/0 and bind the same current non-six-document path/mode/content source SHA256 70cb43c875e65ec71eaf23a49cd43b56aa178af11cc56e648bb040b64320fa56.

Only the explicit full/near-complete Pinyin and Romaji, fixed kana/partial kana, tones and six horizontal gaps are covered. Roman partials preserve the actual r/b/ts leftovers; gaps split yukku+ri, yoroshi+kereba and goshinse+tsu. CJK heads/authors have no old bidirectional prefix collision across their builtin plus 8/9 packs. English still has generic thanks/you/please prefixes, so no all-language zero-prefix-collision claim is made. Old kan and yuk/床 controls, both complete-vector optimization goldens and nasal-stem boundaries remain in scope; arbitrary short-root pools are not promised stable. Raw test-resource inverses restore entire old bytes and hashes, never filter runtime candidates. The old rescheduling helper gains only the exact outer consideration inverse adapter.

Production algorithms/weights, model protocols, 25 packs/SDK, 12-row/6-item paging and version 0.9.8/build 48 remain unchanged. This is finite authored input, not preference inference, message sending or task execution. No new full-repository/Doc-tests/UI/native/real-model/performance/install/remote-CI acceptance, release, personal configuration change or automation is claimed. Published 0.9.7 headings/download links and every earlier evidence/note remain historical.
<!-- daily-consideration-detail:end -->

<!-- release-0.9.8-source-detail:start -->
## 0.9.8 source-only validation — 2026 10 25

This source update prepares version0.9.8/build48 for commit and push under the selective release policy already committed in560ce56. The published0.9.7 source 354030b1107b20ad2447a9f93aaa6cf6beba1c40 remains the vocabulary comparison and download baseline. No0.9.8 tag, GitHub Release, installer package, upload or automation is created or authorized by this record. Published0.9.7 headings and installation links remain intact.

Five batches cover stepping away/returning, turn-taking/help, rephrasing/uncertainty, alternatives/preferences and temporary plan changes/rescheduling. Each adds three contexts and six authored sentences per language: fifteen contexts/thirty authors per language, forty-five contexts/ninety authors combined. There are zero new English forms or Chinese/Japanese readings. The single empty-words English layer64 contains fifteen contexts/thirty authors; all prior63 layers and all6216 first-seen ranks remain exact. Current totals are EN6216/930/1824/64, ZH3442/921/1840, JA638/409/817. Five twelve-case integration fixtures add sixty Rust tests. Production input algorithms, weights, model/provider protocols,25 data-only packs/SDK, candidate capacity, six-row paging and work budgets remain unchanged.

The fresh independent versioned complete Rust run actually passes 2865 tests with zero failures and 32 original ignores, in 306 unique unfiltered groups including Doc-tests, unit suzaku-098-full-sjygpp.service, invocation_id 97c43b243e2849b5bf2ddc1a7109519c. All sixty new dialogue cases occur once. Its actual main, parent/owning and verifier exits are recorded separately as 0/0/0; log SHA256 c5656b02ccc6fd44bf52ebbccbd9c752217eb03727f8785486853d8d2981bb13. Durable execution receipt SHA256 175e07aa9268a659d86fa59e4a122168dd92b2066c291812205da800251f7960. Earlier bounded batch results, preflights, private children and interrupted or unaccepted attempts are historical; none is added to this complete-run total.

Separately, 19 exact isolated UI gates pass on private Xvfb/D-Bus/XDG with their selected/filtered counts retained explicitly; they are not added to the full Rust total, unit suzaku-098-ui-sjygpp.service, invocation_id 99f08d4461834254880a380fb2fb98a6. UI log SHA256 2339d00ba73d1e9a4ddfdeb1e04d1c92cab76ca8a3c44b6ff83e384711af6055. Strict locked/offline all-target/all-feature Clippy with warnings denied actually passes in 60.24s main process, unit suzaku-098-clippy-sjygpp.service, invocation_id c247c084db5948d7bc7a08ad77555ff4; log SHA256 9e3ee3bebb4a120a2f3d62573618086a5b20186123f010daf097a88ef816a5cd. The Python check report independently records 100 passing tests, including 17 synthetic local-artifact tests; log SHA256 0ef6b39538b7871b341e44379b6ddb55bc99053a57887aac672b23f1ffcd25db. Format and documentation/audit-link checks (250 audited links), plus diff checking, are reported with their own actual statuses. All fresh acceptance receipts bind the same current non-seven-document path/mode/content source digest ee58ae0629c60621e8ab9a5cf5f34ac95bc3a7692edda7c492860d31571f945e. No earlier release result is reused.

The developer-only artifact planner uses an explicit inventory, preview by default, exact plan SHA, externally confirmed inactivity, retained/deleted-file identity/hash checks, Cargo profile locks and enumerated single-file unlinks. Its seventeen synthetic tests use temporary fixtures. It does not detect active processes automatically or perform cleanup in this source update. The old source contracts, historical resource inverses, candidate-vector goldens and frozen short-root checks remain in the complete Rust run; arbitrary short-root pool invariance is not claimed. The additional tensor evidence and four F16-F19 references preserve all151 old evidence objects, notes, scores, maturity, routes and order, with no new implementation/test indices.

These are finite authored input suggestions, not presence sensing, fact checking, calendar interaction, automatic negotiation/rescheduling, message sending or task execution. This local source validation does not establish exact-commit remote CI, accepted packages, installation/upgrade/removal, real-model quality, physical keyboard/native Wayland support or new performance acceptance. The personal installation, IME services/configuration and cancelled automation remain unchanged.
<!-- release-0.9.8-source-detail:end -->

<!-- daily-rescheduling-detail:start -->
## Daily temporary changes, rescheduling and plan adjustments — 2026 10 25

Continue the pre-0.10.0 focus on authored English/Simplified Chinese core fallback and gradual basic Japanese coverage. This finite batch adds three contexts and six authored sentences per language: EN something came up, could we meet (tomorrow/later), if you are running late, we can (wait/start), let's keep the same place and change the (time/day); ZH 临时有安排 / 改个时间吧 / 改约时间; JA 来週 / 日程 / 調整. All word forms and readings already exist. The complete Chinese heads already have Word readings. The English empty-words daily_presence_dialogue remains layer64, with its twelve old contexts/twenty-four authors followed by three new contexts/six authors: fifteen contexts/thirty authors in that layer. No layer65 or larger layer budget is introduced. All6216 English first-seen ranks remain exact; Chinese/Japanese reading arrays, flags and order remain exact. Totals: EN6216/930/1824/64; ZH3442/921/1840; JA638/409/817.

The actual saved before run for this frozen new fixture reports 4 passes / 8 failures in its outer unfiltered twelve-case result, main/owning exits 101/1, unit `suzaku-rescheduling-before-ooltkq.service`, invocation_id `7bac1d3add7541379b3684b889737552`; log SHA256 403d351cacf07b937218f97a8e8a86e998f490ab1406073c345efcd0c49ce4a4. The result is derived from the current durable execution and complete outer test roster. Nested private child results are not additional top-level results. The separate 7-group preflight reports 68 passes with actual main/owning exits0, unit `suzaku-rescheduling-preflight-ooltkq.service`, invocation_id `4eb3419a6bd0460c9fb1e2a52522a64e`; log SHA256 3d6ab17bdf9cbe7f596ca47d15f2363327e49dd444cd28831e8433ed5f2bcaea. Before, separate preflight and private child repetitions are excluded from final acceptance totals. All earlier records remain historical.

The fresh independent bounded run passes 1318 tests, zero failures and two original library ignores in 93 unique unfiltered groups: the complete library plus 92 explicit complete integration targets, unit `suzaku-rescheduling-bounded-ooltkq.service`, invocation_id `ebf2051329724f86b20b923f4ee254fa`. The twelve new cases each occur once, including private 8/8/9-pack child workflows, old nearby word/author controls and synthetic pending, disabled, typed-error and empty-model checks. QA log SHA256 44cd046cc6b9b6dec8dd694044296981b82fa24d35bbc6e32d86485b70c4a251. Strict locked/offline all-target/all-feature Clippy with warnings denied has actual main/owning exit0 (72.87s main process), unit `suzaku-rescheduling-clippy-ooltkq.service`, invocation_id `33e63086cfdb4992ab571632e3b4eadd`; log SHA256 9434fc3ceb7720afce3e916ad9d724d57ff5a2ee2280350db105cbea03744b4a. Actual Cargo main exit0 is durably recorded from the process wait, with its log and source state bound before the wrapper exits; the independent verifier actually exits0. Durable execution receipt SHA256 4a45fd73d24d226972e14368e7f9549972401a984c258656b5892b01df7b659d. The original parent wait actually exits0, recorded separately from Cargo and verifier exits. Both final receipts bind the current non-six-document path/mode/content source digest 76e55beb7bcf72e14708a1e5e00816e43a309915f69a7ef2c4ab8c91a384eff4. These fresh results do not borrow or combine earlier batches.

Both complete-vector optimization goldens, Japanese terminal-n/stem boundaries and old short-root controls remain in the bounded scope. The new strict outer test-only raw-resource inverse accepts only its whole baseline SHA or the exact appended tail followed by that whole baseline SHA. The old alternatives helper keeps its exact-baseline early return before invoking the rescheduling inverse and reparsing the restored resource. Old raw hashes, candidate-vector goldens, weights, budgets and deadlines remain intact. Runtime candidate assertions use the actual expanded resources; the helper reverses resource bytes only for historical source-contract checks. The explicitly frozen Chinese lin pool remains checked. The new long Chinese heads and three Japanese heads were selected after reviewing gai/lin and the Japanese reading neighborhoods. Only the fixture's explicit full and near-complete readings, fixed Japanese kana, Chinese tones and finite authored tails are promised; arbitrary short-root candidate pools are not claimed stable.

These are finite authored input continuations, not calendar interaction, automatic rescheduling, live communication or model-generated content. Production conversion/weight logic, 12-row/6-item paging, model protocols, 25 packs/SDK, version0.9.7/build47 and the personal installation remain unchanged. This bounded local QA is not full-repository/Doc-tests/native/UI/physical-keyboard/real-model/performance/install/remote-CI acceptance. No commit, push, release, installation or automation is performed.
<!-- daily-rescheduling-detail:end -->

<!-- daily-alternatives-detail:start -->
## Daily alternatives, choices and negotiation — 2026 10 25

Continue the pre-0.10.0 focus on authored English/Simplified Chinese core fallback and gradual basic Japanese coverage. This finite batch adds three contexts and six authored sentences per language: EN `if that does not work, we could` (try/wait), `would you be happy with` (tea/coffee), `we could go with the` (first/second); ZH 备选 / 替代 / 商量; JA 好き / 片方 / 決める. All word forms and readings already exist. The English empty-words `daily_presence_dialogue` remains layer64, with its nine old contexts/eighteen authors followed by three new contexts/six authors. No layer65 or larger layer budget is introduced. All 6216 English first-seen ranks remain exact; Chinese/Japanese reading arrays, flags and order remain exact. Totals: EN6216/927/1818/64; ZH3442/918/1834; JA638/406/811.

The retained first RED run reports three passes / nine failures, actual Cargo exit101 (the parent wrapper was observed separately with exit1). One failure was a new-fixture precision bug: the unquoted string 好きな方を選んでください。 was found inside the old value どちらでも好きな方を選んでください。. Only the new guard and mutation target were changed to match a JSON-quoted exact value. Reversing those exact two replacements recovers the whole initial fixture SHA256 `83e9d96f8fc600807a293ee772793341d0e424dfbcc8b69dae26d5a34e5a9807` from final fixture SHA256 `09083feaaa5e6716f7308c91709bdfa5acfeceb03ee92a5497ae98dc295a449b`; authors, test names and old assertions did not change. Initial execution receipt SHA256 `3f7e4fbe5ee0663ab0562c307aaa8da262aba0acd4487fafdc63c1b29c1cefc3`, log SHA256 `8e7a1ac74a5e4654826be9bb21e5c80a780b0c2b64cd2ab5e09d0dd740636ec8`. The precision failure and its original log remain retained and are not relabeled as a missing-candidate result.

The separate exact-value before rerun reports 4 passes / 8 failures in its outer unfiltered twelve-case result, main/owning exits 101/1, unit `suzaku-alternatives-before-exact-kwty8t.service`, invocation_id `05e32b3cd6e2413dafa33f8c5c441687`; log SHA256 `317a614c151a8ca19ae70cbc4eab08260c11825764d3af0f636dea72ee076005`. Nested private child results are not additional top-level results. The separate 6-group preflight reports 56 passes with actual main/owning exits0, unit `suzaku-alternatives-preflight-kwty8t.service`, invocation_id `70fa012e3d394620a95da69918249bd4`; log SHA256 `5453339465a91b92a41087505d8d82a2c4807e12a5f864951f52cd952ee3ca45`. Before, separate preflight and private child repetitions are excluded from final acceptance totals.

The fresh independent bounded run passes 1280 tests, zero failures and two original library ignores in 87 unique unfiltered groups: the complete library plus 86 explicit complete integration targets, unit `suzaku-alternatives-bounded-kwty8t.service`, invocation_id `d9da2b6808b245f0a76b21987cc7c78c`. The twelve new cases each occur once, including private 8/8/9-pack child workflows, old nearby word/author controls and synthetic pending, disabled, typed-error and empty-model checks. QA log SHA256 `61bea09595beacb4b8f09dcb36914c66096bf9a4ffb48ae8a82c83631fffaa6d`. Strict locked/offline all-target/all-feature Clippy with warnings denied has actual main/owning exit0 (70.63s main process), unit `suzaku-alternatives-clippy-kwty8t.service`, invocation_id `50c6c95538244b96b412bcceea02bd18`; log SHA256 `a510e04eb81c1902b1c9d1848d3bea95302b22d2c0713cd29b46d143759a8a84`. Actual Cargo main exit0 is durably recorded from the process wait, with its log and source state bound before the wrapper exits; the independent verifier actually exits0. Durable execution receipt SHA256 `96275c6de04e40d12d87532cb3e425a5ba9b8067a09eacf89ef0924ec86480d0`. The original parent wait actually exits0, recorded separately from Cargo and verifier exits. Both final receipts bind the current non-six-document path/mode/content source digest `3e10f518753d0def85659ed256249754418af9ba5be646c73720674c56f7f1d6`. These fresh results do not borrow or combine earlier batches.

Both complete-vector optimization goldens, Japanese terminal-n/stem boundaries and old short-root controls remain in the bounded scope. The new strict outer test-only raw-resource inverse accepts only its whole baseline SHA or the exact appended tail followed by that whole baseline SHA. The old rephrasing helper keeps its exact-baseline early return before invoking the alternatives inverse and reparsing the restored resource. Old raw hashes, candidate-vector goldens, weights, budgets and deadlines remain intact. Runtime candidate assertions use the actual expanded resources; the helper reverses resource bytes only for historical source-contract checks. Reviewing the existing Japanese ryou/ER neighborhoods guided the choice of 好き / 片方 / 決める for this append. The fixture promises only its explicit full and near-complete readings and finite authored tails, with fixed Japanese kana expectations, Chinese tones and literal raw rescue.

These are finite authored input continuations, not automatic preference inference, negotiation or decision making. Production conversion/weight logic, 12-row/6-item paging, model protocols, 25 packs/SDK, version0.9.7/build47 and the personal installation remain unchanged. This bounded local QA is not full-repository/Doc-tests/native/UI/physical-keyboard/real-model/performance/install/remote-CI acceptance. No commit, push, release, installation or automation is performed.
<!-- daily-alternatives-detail:end -->

<!-- daily-rephrasing-detail:start -->
## Daily correction, rephrasing and uncertainty — 2026 10 25

Continue the pre-0.10.0 focus on authored English/Simplified Chinese core fallback and gradual basic Japanese coverage. This finite batch adds three contexts and six authored sentences per language: EN `actually, i meant`, `let me put that a little more`, `could we check the`; ZH 记错了 / 换一种说法 / 暂不确定; JA 要約 / 詳細 / 事実. All forms and readings already exist. The English empty-words `daily_presence_dialogue` remains layer64, with its six old contexts/twelve authors followed by three new contexts/six authors. No layer65 or larger layer budget is introduced. All 6216 English first-seen ranks remain exact; Chinese/Japanese reading arrays, flags and order remain exact. Totals: EN6216/924/1812/64; ZH3442/915/1828; JA638/403/805.

The actual saved before run reports four passes / eight failures in its outer unfiltered twelve-case result, main/tool exit101; log SHA256 `fe244d19ce188253d9fddaf705aa17c687a2345717e1989afc7b3d0f27a0ada5`. Its nested private child failure is not another top-level result. The separate five-target preflight log contains 44 passing tests and no failures or ignores, including the new fixture and old raw-resource guards, with actual main/owning exit0, unit `suzaku-rephrasing-preflight-oazmhp.service`, invocation_id `3736d48fd9444c2eab55a3d8fcbfa033`; its log SHA256 is `7595726d4866dc8a43981074bcfbc4ef6ebbda6ccfb8a20366b5282e9c9e6210`. Neither before nor preflight nor private child repetitions are added to final acceptance totals.

The first bounded attempt remains unaccepted: its original systemd-run parent wait actually exited143, the unit was garbage-collected before a read-only observer could attach, and the retained journal has no EXIT_STATUS. The actual Cargo main exit is unknown; the completed-looking log is not used as acceptance or as a source of final test totals. Retained unaccepted receipt SHA256 `b50663801e3139813ecc9d788c701210286bac5efcab049efa024bdef54e96f6`, log SHA256 `dc2231fd61b6435288ec7b0c653bfa2c18d299989a190cf197d1cab4eb74e162`, journal SHA256 `7b64557fedb58c28c7c73c151051e0a6ac2059b5920c35a007cbfc6d7b468157`. No source, test oracle or test deadline changed for the fresh rerun of the same frozen 82-group plan.

The fresh independent bounded run passes 1242 tests, zero failures and two original library ignores in 82 unique unfiltered groups: the complete library plus 81 explicit complete integration targets, unit `suzaku-rephrasing-bounded-final-oazmhp.service`, invocation_id `59da18e721da4469a583b4ca440ac2a8`. The twelve new cases each occur once, including private 8/8/9-pack child workflows without child-count inflation, old nearby word/author controls, and synthetic pending, disabled, typed-error and empty-model checks. QA log SHA256 `e34f618f5e0f4a3479d0f446fc5337f07630abf0026859030eef87c1f268af6d`. Strict locked/offline all-target/all-feature Clippy with warnings denied has actual main/owning exit0 (58.68s main process), unit `suzaku-rephrasing-clippy-oazmhp.service`; log SHA256 `af2ff9e99af6a443f2fb98b8466be71ae33f3807aa8a4c5f009b08469b3c4ea3`. Final QA actual Cargo main exit0 is durably recorded from Popen.wait(), with log fsync and source-state verification before and after; the independent verifier actually exits0. Durable execution-final.json SHA256 `1fd076bf776d6565728e8f524925130d0e32b7cfcdde1fe1408e47650bad8aeb`. The final original parent wait actually exits0; this is recorded separately from the Cargo main and verifier exits. Both final receipts bind the same current non-six-document path/mode/content source digest `d0c15b5574f641da4ca871c0eb2618e378ed688b92499160bdd97107e90766fd`. These are the fresh final source receipts; historical acceptance counts from earlier batches are not borrowed or combined.

Both complete-vector optimization goldens, the eight old Chinese restock pools, complete Japanese terminal-n and release-tail checks remain in the bounded scope. The new strict outer test-only raw-resource inverse accepts only its whole baseline SHA or the exact appended tail followed by that whole baseline SHA. The old turn-taking helper still returns immediately for its exact old presence SHA before invoking the new outer inverse, then reparses the restored resource. Old raw hashes, candidate-vector goldens, weights, budgets and deadlines remain intact. No runtime candidates are projected or filtered by these test-only resource inverses; candidate checks use the actual expanded resources. Broad English actually/let/could, Chinese ji/huan/zan and Japanese you/shou/ji roots retain their existing competition; no arbitrary short-root pool stability or universal first-page promotion for new authors is claimed.

These are finite authored input continuations, not hardcoded translation, sensing, fact checking or validation of truth. They do not detect corrections or verify the facts expressed by the text. Production conversion/weight logic, 12-row/6-item paging, model protocols, 25 packs/SDK, version0.9.7/build47 and the personal installation remain unchanged. This bounded local QA is not full-repository/Doc-tests/native/UI/physical-keyboard/real-model/performance/install/remote-CI acceptance. No commit, push, release, installation or automation is performed.
<!-- daily-rephrasing-detail:end -->

<!-- daily-turntaking-detail:start -->
## Daily turn-taking and cooperation — 2026 10 25

Continue the pre-0.10.0 focus on authored English/Simplified Chinese core fallback and gradual basic Japanese coverage. This finite batch covers readiness, offering help, waiting, asking for a moment and checking understanding. EN: `are you ready to`, `if you need a hand with the`, `while we're waiting, we could`; ZH: 要是有空 / 麻烦稍等片刻 / 明白你的意思了; JA: 今から / 少し / 差し支えなければ. It adds nine contexts and eighteen authored sentences with zero new forms or readings. The existing empty-words `daily_presence_dialogue` layer remains the 64th and final English layer, with its three old contexts/six authors followed by three new contexts/six authors. No 65th layer or larger layer budget is introduced. The complete set of 6216 English first-seen ranks remains exact; Chinese/Japanese reading arrays, flags and order remain exact. Totals: EN6216/921/1806/64; ZH3442/912/1822; JA638/400/799.

The actual saved before run reports 4 passes / 8 failures, with main/tool exit101; its log SHA256 is `4eccdf839053840b5b0f7b46e4539fc1ea32276e20cf14f979605a582ce2aac6`. This was the original twelve-case fixture before the context-token membership assertion was added to the rank test. That later assertion strengthens the existing-token proof; it changes no candidate oracle, historical hash, score, deadline or budget. Red/first-attempt/child results are not summed into final acceptance. The first independent bounded run actually passes 1406 tests, zero failures and two original library ignores in 110 unique unfiltered groups (complete library plus 109 explicit integration targets), unit `suzaku-turntaking-bounded-70ls2b.service`, invocation_id `f8a7e5b885344b39877ab3e5bb31594f`; its log SHA256 is `297c02967fa8f5851b301a02c84226ffb9e7d1b832f5099887b5abb29af044d1` and source fingerprint is `a0e3479589720edf53ff9f06ef9f96319558cbaee7147603c33cc21599a29999`. That successful run precedes the test-only module-import repair. The first strict Clippy run then fails with `duplicate_mod`, main/tool exit101 (57.983745s main process), because `turntaking_resource.rs` is loaded twice through direct and nested modules in the presence fixture. The retained failure log SHA256 is `b7c4fe4349aa6359b09492471622cd8a640a8c229b318f55ff313ab5ce15b9ea`. The repair changes only test module wiring in two files: re-export the helper through `presence_resource` and use that re-export from the presence fixture, removing its duplicate direct `mod`. No candidate oracle, authored data, old resource hash, production code, rank, budget or deadline changes.

The independent final check of all seven existing presence-helper consumers plus the new fixture actually passes 75 tests, zero failures and 0 ignores in 8 unique unfiltered integration groups (8 complete integration targets, no library rerun), unit `suzaku-turntaking-import-check-70ls2b.service`, invocation_id `0aae7771226c4ac08e8cbf8311336959`. The new twelve cases occur once, including private 8/8/9-pack child workflows without child-count inflation, and synthetic pending, disabled, typed-error and empty-model checks. QA log SHA256: `595a141f7ed03db9b91888695de1ee34d1d79b25f500d16cdc39f2f31cf8181e`. Strict locked/offline all-target/all-feature Clippy with warnings denied has actual main/owning exit0 (10.52s main process), unit `suzaku-turntaking-clippy-final-70ls2b.service`, invocation_id `72dea0c710cb40f4b3c7d1bfd8750028`; log SHA256 `a0573ed334693c385dee1242e23d1e35ab97903905aeea3dfe5f85cf95cff676`. Both final receipts bind the same current non-document source `728ba537cd80ed52f394fd77a67b74bb964e5db7825b009649eb2770b3ef0029`. The 1406-pass pre-wiring run and final focused run are separate evidence; their counts are not aggregated, and the earlier complete-library result is not claimed as a complete run of the final post-wiring source.

The earlier 110-group regression scope includes both original complete-vector optimization goldens, old Chinese restock pools, complete terminal-n and release-tail checks, and nearby word/author controls. The test-only exact-byte inverse removes only this append before historical resource guards; runtime candidate checks use the expanded resources. Existing English are/if/while roots and the Japanese `ima`/居間 optional-pack overlap do not imply arbitrary short-root pool stability or universal first-page promotion for new authors. This is finite authored dialogue, not a new codec, conversational-state detector, presence sensing or task execution. Production conversion/weight logic, 12-row/6-item paging, model protocols, 25 packs/SDK, version0.9.7/build47 and personal installation stay fixed. This bounded local QA is not a new full-repository/Doc-tests/native/UI/physical-keyboard/real-model/performance/install/remote-CI acceptance. No commit, push, new release, installation or automation is performed.
<!-- daily-turntaking-detail:end -->

<!-- daily-presence-detail:start -->
## Daily presence and returning to a conversation — 2026 10 25

Append finite authored EN/ZH/JA fallback, not presence sensing, scheduling or model quality. EN: `i need to step away from the`, `i'm back and can`, `let's continue this after`; ZH: 暂停一下 / 几点回来 / 稍后讨论; JA: ただいま / 不在 / 退室. All forms/readings already exist. A new empty-words English layer keeps every one of the 6216 published first-seen ranks; the existing layer budget remains 64, not enlarged. All prior layers, CJK reading fields/flags/order and context prefixes are exact.

The initial 12-case specification actually reports 5 passes / 7 failures before data. A 71-pass / 9-group preflight is separate. The first bounded run had an unused shared-helper warning and was explicitly stopped (SIGTERM15 despite owning wait exit0); its partial results are not accepted or added. Only the new structural resource test was strengthened with an additional real shared exact-byte guard call; no warning suppression, candidate oracle, historical hash, rank, deadline or budget changed. The fresh final run passes 1316 / zero failures / two original library ignores in 100 unfiltered groups, invocation `f024d24539464d72ae67c77af26fdb36`, log `769c2e9bfb0450bb8af5af5ea68171caec3215db69561c15f6603402dfd1daf8`. Its 12 new cases occur once, including private 8/8/9-pack child workflows without child-count inflation. Strict locked/offline all-target/all-feature Clippy with warnings denied actually exits zero (58.49s main process), log `1286cfcd65692de5e145abff7f03675e03eef6e9cd5728af8ec57d06c30fac4d`. Source fingerprint: `ee97cc669194c0ae2dbb8831f263636d55673fdd670d394bc791617de8834c54`.

Retain both complete candidate-vector goldens, eight old Chinese restock pools, complete terminal-n seven and release-tail eight. The test-only inverse checks exact new tails plus the entire published resource SHA before historical raw guards; runtime candidate tests still use the actual expanded lexicons. Generic EN i/let/let's and the ZH 稍后讨论/稍后 prefix relation are disclosed; arbitrary short-root pools or new-author first-page positions are not promised. Original conversion, 12-row/6-row paging, model protocols, 25 packs/SDK, version0.9.7/build47 and installation remain unchanged. This is bounded local QA, not full-repository/Doc-tests/native/UI/physical-keyboard/real-model/performance/install/remote-CI acceptance. No commit, push, new release or automation is performed.
<!-- daily-presence-detail:end -->

<!-- release-0.9.7-evidence:start -->
## 0.9.7 versioned source evidence — 2026 10 24

独立0.9.7/build47完整Rust实际main/independent-waiter均0：2805过、0失败、32原ignore、301唯一组含Doc-tests且零筛除，70新项只计一次；invocation `35cca015d12141f2bd7400a5c4978072`，log `b8809939765219560d78f2701cb64443fc9336db32de96e25c1bbfb86ad37bb7`。隔离UI另19项实际工具0，log `385a76eb04082d18721f1f58b744e051690e4f4aab47a11682bcd10ae1d1e800`；严格all-target/all-feature locked-offline Clippy-Dwarnings实际main/own均0（61.25s），log `9eba4ce44fb132b74aaedb4c5300dcf3acfa3fdc844d2e47ad7e17a85d9bf28d`，三者不叠加。首完整轮2799过/2失败/32ignore/300组，main101但owning工具真实143，不假写own101或通过。新4项before为0过/4失败，完整8旧向量聚合暴露`shou na`与`ni de hua mian ka zhu le`两个冲突；65过/0失败/10组focused只作修复预检，不加终局。仅两个未发布语境的六个data字符串替换：收纳袋→耳塞，卡住→未完成；原Word/全部readings/flags保留。六个source路径精确修订及两个新增test-only文件受独立逆向审计，所有旧候选golden、raw hash、历史窗口、运行算法、预算和期限不改；helper只在严格slots896/903与完整readings字节前缀后逆回raw，不投影runtime候选。五版本权威八值为0.9.7/47；同源987文件摘要 `be6b926c23325199e3b024a0dbbc8e7351fb6decdf47c5a68867707eb4aab401`。145旧证据、49实现、79cells/评分、完整snapshot.note/head/date/dirty及路由保持；仅新发布证据、中文test索引一处和F16–F19四引用。准确提交的CI、accepted包、不可移动tag及发布仍待验收；不承诺实模/物理键盘/个人安装/性能，不恢复定时任务。详见[0.9.7说明](../../../releases/0.9.7.md)。
<!-- release-0.9.7-evidence:end -->

## Daily progress dialogue — 2026 10 24

本轮从真实990文件dirty基线追加日常进度反馈：EN `the first part is`、`one detail is still`、`once this part is done, we can`；ZH 卡住/还在核对/后续安排；JA 終わりました/遅延/未送信。真实before为4过/7失败（新增进度表达尚未入库，7项因缺少新数据或候选失败；旧once/one六作者及前一批clarity正控通过。）。保留真实失败和修正记录，不把before、首after、focused或子进程加总成终局通过。独立终局1194过/0失败/2原ignore/83组零筛除，invocation `c405817313744fb39b4c595362d6c178`，log `7a48551b5be0124273c092c661e7e5fb7167fe5c016755e454fdf717e01e55b9`；严格Clippy实际exit0（59.61s main process），log `57c1cfcfd8c371751b933713bf839262d1380856bfd321d14e659cf04abad076`。上一批clarity的>=15/30及900/388固定3条历史窗口、原作者字面量和raw/set hash原样；本轮不再修改历史guard。EN6216集合和旧6213首见rank摘要保持，三个较晚词comb/hairbrush/handkerchief各后移6至20010/20018/20028；不宣称全部6216 rank或任意短根候选池不变。同源non-doc摘要 `45c288ac4ca8aefd39e131a84a55297d49afe60e3df5152f936be8bbd4e7316e`，fixture `a19bbf91289a8d838ffde3dc11b3c0ebc678ba96bf0208574a968e9c3abe019e`。仅添加本批证据、三语言test索引及F16–F19四引用；144旧证据、49实现、79cells/评分、路由和snapshot.note/head/date/dirty原样。证据在`/tmp/suzaku-daily-progress.6ZQtsK/`；仍0.9.6/46未提交，不新增全仓、Doc-tests、UI/原生、实模、性能、安装、CI或自动化验收。

## Daily clarity dialogue — 2026 10 24

本轮从真实989文件dirty基线追加日常澄清与确认：EN `before we start, i want to confirm`、`by later, do you mean`、`for our next meeting, would you prefer`；ZH 分歧/步骤/疑问；JA 必要/手順/未確認。真实before为4过/7失败/1组（实际补充前11项规格，新增句子缺失；旧coordination及before六条作者正控通过。生成器在写仓库前有一次全文/partial替换顺序自检失败，先修生成器再冻结44b115规格，未运行错误规格。）。真实after-preflight为41过/2失败/8组（两套Chinese107旧golden真实失败。独立107向量诊断发现i20至25的旧组合“购买凭证怎么理解”命中新理解语境，拼接出不自然新句。仅撤回本轮理解语境和两作者，改为既有分歧fen'qi及两句；理解的旧Word/readings、原golden/helper/生产后缀规则均不动。拒绝版本和diagnostic-vectors.json保留；23项focused复测通过不计入终局，临时探针已移除。）。保留真实失败和修正记录，不把before、首after、focused或子进程加总成终局通过。独立终局1319过/0失败/2原ignore/99组零筛除，invocation `c26a2e7df902496d9b9196526e8aed66`，log `0883fe086f011769efed6d827926544ee38eb74fe6325180e4c12d4e87e5345c`；严格Clippy实际exit0（62.53s main process），log `06db73242f74e307fe8bad9b8e9893f38204a06e60a3aea07a79438cfd2cca6b`。上一批coordination仅把自身全长断言改为历史下界、尾窗口限定原3条；原作者字面量、897/385起点、raw/set hash不动。EN6216集合和旧6213首见rank摘要保持，三个较晚词comb/hairbrush/handkerchief各后移6至20004/20012/20022；不宣称全部6216 rank或任意短根候选池不变。同源non-doc摘要 `b5fb8998c75c707b6ab582f94b248747dd87a2fe0b58ed9e8f20cb4c73361584`，fixture `f357b2f83904b9f56d01e260fa90017f622ff46538c463580adb826aac2bf4de`。仅添加本批证据、三语言test索引及F16–F19四引用；143旧证据、49实现、79cells/评分、路由和snapshot.note/head/date/dirty原样。证据在`/tmp/suzaku-daily-clarity.IAGvNy/`；仍0.9.6/46未提交，不新增全仓、Doc-tests、UI/原生、实模、性能、安装、CI或自动化验收。

## Daily coordination dialogue — 2026 10 24

本轮从含前序小物批次的真实988文件dirty基线开始，不按干净HEAD推断。英文最终语境为`give me a moment to`、`we can talk again`、`tell me when you are`；中文为碰头/空闲/稍后联系，日语为予定変更/到着予定/分担，均复用既有Word。真实before为3过7缺；首after-preflight为40过1失败（8组），旧`let me know`完整向量hash发生变化。保留原日志/冻结规格，仅撤回新`let me know when you are`语境及其两条作者句三个strings，改为`tell me when you are`；旧oracle、hash、权重、容量和生产逻辑不改。终局是新的独立单次运行，不把before、首after、focused或子进程加总为通过。实际终局1215过/0失败/2原ignore/83组零筛除，invocation `2309b7580a6948898d98ae5a9d5f23d4`，log SHA256 `9e9985e5b212593039c2d81a0f5644ca2ea5d69975d42c57df5d1a238a37d375`；严格Clippy实际exit0（71.93s main process），log `3e27a5c011fbe086df26ac856d5d5698f2efa687ccd1cab288cc20f202f0231e`。同源non-doc摘要 `3a378f585c5b6472dc474327b5f736407ca5fad65a1144322bfe1123cf5ee933`；最终fixture `412900093bac8eb6a695ea52b98486b7b3e963d620b28373a6b9600606c5fe1d`。两个历史419/91 replay、旧room/entryway和原末n等链路属于本次选定范围；不承诺任意短前缀双作者首页。25包JSON及README、SDK3保持原bytes/mode；中日readings整数组/flags/顺序原样。EN6216词形集合不变；旧6213首见rank摘要保持，comb/hairbrush/handkerchief仅因前插6个next-word值各后移6，不宣称全部6216 rank不变。仅添加`E-daily-coordination-dialogue`、三语言test索引和F16–F19四引用；142旧证据、49实现、79cells/评分、路由及完整snapshot.note/head/date保持。证据在`/tmp/suzaku-daily-coordination.eNT6Cd/`；仍0.9.6/46未提交，不新增全仓、Doc-tests、UI/原生键盘、实模、性能、安装、CI或自动化验收。

## Daily small everyday essentials — 2026 10 24

**Uncommitted follow-up — small everyday essentials (2026-10-24).** Before 0.10.0, high-frequency authored EN/ZH/JA fallback remains the focus. This batch adds three English forms, `comb`, `handkerchief` and `hairbrush`, plus nine trilingual contexts / 18 authored sentences; no new Chinese/Japanese readings. The existing author-token index registers the three forms, while layer63 `daily_essentials_dialogue.words` stays empty. Totals: EN 6,216 / 906 / 1,776 (63 layers); ZH 3,442 / 897 / 1,792; JA 638 / 385 / 769. One independent bounded run passes 1,311 tests, zero failures and two original explicit ignores in 93 unfiltered groups (complete library plus 92 selected integration targets); the 11 new cases are included once. Strict all-target/all-feature Clippy with warnings denied passes. The retained first bounded run failed one old Japanese replay; only the new sock-author context was replaced by an existing raincoat word before the independent final rerun. Old 6,213 first-seen ranks, production algorithms, model protocols, 25 packs/SDK and version 0.9.6/46 remain unchanged. This is finite location dialogue, not item sensing, advice or device control. No new full-repository, Doc-tests, native/UI, real-model, installation, performance or remote-CI acceptance. The batch is uncommitted and absent from the published 0.9.6 assets.

Baseline is the actual dirty987-file archive `/tmp/suzaku-small-essentials.eCGq7q/baseline.tar`, SHA256 `494cb653d0f93acda3abcc814dd13db876f97ebb2e3ecf2f8baadb2056c3150e`, including the previous personal-items and living-room batches, not a clean published source. The earliest new fixture template accidentally formed the long-draft completion `drawet`; the initial old-data missing-candidate failure occurred before reaching that bad expectation, so it did not validate the template. That new test text was corrected before appending data, and an independent before-fixed run still reports three passes / eight missing-data failures (actual exit101). The initial candidate target-only after-data run passed its11 fixed cases; that was not final acceptance. The initial log and corrected-before log remain evidence. The initial fixture is retained as an exact one-word reconstruction verified against its captured before-fix SHA256 `2d9f175ab703f6707d2ca411b85b5b0a4dcba67f38726b300f669d90c72db3ee`; no product algorithm or old assertion was changed to satisfy a template error.

The first complete bounded run actually failed:1310 passes /one failure /two original ignores in93 groups, main and owning-wait exit101. The failing old test was `daily_room_comfort_compatibility::room_preserves_six_actual_japanese_neighbour_pools` for `kutsu`: the two newly authored 靴下 sentences displaced the two old 靴ひも sentences at indices9/10. The original failure receipt and log SHA256 `18d3cd26e8a9f7afd335af744635052873b14e12d5898bb26a4d20ae55290407` are retained. Only the new `kutsushita` context and its two authored sentences were withdrawn, replaced by the already registered `reinko-to / レインコート` context and two location sentences. The existing 靴下 Word/readings were not deleted, and no old replay/helper/golden/assertion, score, capacity or runtime logic changed. The rejected content and fixture remain saved. A separate four-case old replay plus eleven-case revised target check passed (actual tool chunk `bbd322`); those15 passes are not combined with the rejected run or added to the final independent1311. Final content SHA256 `ebd1f7c63e90efbe858aca034c9bf4325354756d9f34a17d38fa6f33aad88a67`; final Japanese resource SHA256 `537be7069924d76339c1f4ed64b09450510a6d57f5249bea1077654b5394962d`.

The three new English forms are absent from the old builtin6213 and all8 English optional packs. They enter the unchanged `indexed_words` path through authored sentence tokens, not new entries in `words[]`, a new layer or automatic plural derivation. The exact old6213 first-seen rank serialization remains SHA256 `1de0362ce9facd60cbf612f4565e0351bb13f207a6cae39999081dd39f59fc83`; this snapshot registers comb at19992, hairbrush at20000 and handkerchief at20010. Those three new numeric ranks are snapshot-specific: later next-word additions in this layer precede its author tokens in index traversal, and optional-pack-only ranks may also move. No claim that every short-root pool, page or future numeric rank is invariant is made. Bare `com` keeps its old anchors; comb is not promoted to that broad prefix first page. Complete `comb` remains registered and literal text can be committed; `handkerchie` and `hairbrus` have concrete positive completion checks.

The old personal-items no-new-form loop now inspects only its literal first12 authored sentences and first6 next-word value lists, with two explanatory comments. Its `words.is_empty`, old known6213 set, fixed data windows and original raw hash are unchanged. New exact three-form delta and complete raw inverse guards preserve every old prefix. The reading helper stays byte-identical at `22526aa969a88f53db8f5f1cd789955c1c7d2eb723a181e29037bfc13c8e5b84`, and the shared helper remains `db7e48b0f76785c7b945fcd4f1d36b0486628b50f1ea5d985ecc553656abc51b`. The final eleven-case fixture is frozen at `326536d2211e996bd1af8ee7d96fec84e2578f9550d21d4e1da30c004966ebd9`. Source audit accounts for 981 old non-document files:918 byte/mode-identical and63 exact modified paths, including59 current-total paths/133 operands, three JSON appends and one catalog outer wrapper; one new fixture is added. Old CJK reading fields/flags/order and all prior context/author records remain. Production prefixes, 25 packs plus README, SDK3, dependencies and five version authorities are unchanged.

The independent single bounded process actually exits zero, invocation `82786693189b41b3a773ba75f1d3623a`, log SHA256 `861490705ba47b609b31fcc8da453615a2b888d4f0e20331bfd33b05ae6ee9c7`. It contains the complete library and92 selected integration targets, 93 unique unfiltered groups /1311 passes /zero failures /two original explicit ignores; all11 new cases occur once. Old reports supply only exact name/order/status/ignore rosters, never current passes. Neither the rejected1310/1 run, target-only first-after, focused15, private-child summaries nor the preceding1135-pass bounded run is added to1311. Strict Clippy actually exits zero (57.28s main process); log SHA256 `539e95b3e3a3e6afc0400afa6864fe4babb038cfd8a5b777dc164b59f1c762de`. Only evidenceE-daily-small-essentials, three language test indices and fourF16–F19 references are added; all141 old evidence objects,49 implementations,79 cells/scores, graph routes and the complete historical snapshot note/head/date remain. The implementation/test source digest is refreshed without changing maturity. Evidence stays under `/tmp/suzaku-small-essentials.eCGq7q/`. No commit/push/version bump, personal configuration/service, installation, cancelled automation, full-repository/Doc-tests/UI/native/real-model/performance or remote-CI claim belongs to this follow-up. Earlier published/development records remain verbatim.

## Daily personal items and everyday accessories — 2026 10 24

**Uncommitted follow-up — personal items and everyday accessories (2026-10-24).** Before 0.10.0, authored EN/ZH/JA fallback coverage remains the main development focus. This batch adds 12 contexts / 24 authored sentences, with no new word forms or readings: EN 6,213 forms / 63 layers / 903 contexts / 1,770 sentences; ZH 3,442 / 894 / 1,786; JA 638 / 382 / 763. One independent bounded run passes 1,135 tests, zero failures and two original explicit ignores in 70 unfiltered groups (complete library plus 69 selected integration targets); the 11 new cases are included once. Strict all-target/all-feature Clippy with warnings denied passes. Production algorithms, model protocols, 25 packs/SDK and version 0.9.6/46 are unchanged. This is finite text, not item sensing or accessory advice. No new full-repository, Doc-tests, native/UI, real-model, installation, performance or remote-CI acceptance. The batch is uncommitted and absent from the published 0.9.6 assets.

Baseline is the actual dirty 986-file archive `/tmp/suzaku-personal-items.pja9HY/baseline.tar`, SHA256 `321f88ba4de5054e2ee805b0dd7952c75755a11842e593d0ab0ed049421bfbd1`, including the previous living-room batch, not a clean published source. The independent eleven-case before-data run reports three passes / seven missing-data failures and one historical-context-guard failure (actual exit101). The first after-data run reports ten passes and one genuine short-prefix pagination failure: for `yao'da`, the old `要大` remains index0 and the second new belt author is index6 on page two (the first author is index5). Only this new oracle was corrected to assert those exact positions and actually commit both authors; the old suites, production ranking and six-item page budget were not relaxed or changed. Both earlier failed logs remain evidence. A separate fixed eleven-case after run passes; its result is not added to the final bounded total.

The existing test-only living-room reading inverse now accepts the post-append state only with at least891 contexts and the exact three historical records at `[888..891]`, including all original author text and order. The before-state remains exactly3441 readings /888 contexts; its244343-byte old prefix hash `307358b0e40ad39b99af2f8d610cc08640bfa515afce48cd6fe9b75315d459a3`, unique new reading tail, flags and old raw-resource hashes are unchanged. New tests reject valid-JSON mutations of historical contents and author order, and positively verify that later context-tail bytes remain untouched. This is a bounded historical-window guard, not a whole-resource exemption.

Final fixture SHA256 `5f0be0db9f64b1eeabbc98e43282ca36c01381c2fc4a5f70f0f25f79ae1c8257`; reading helper `22526aa969a88f53db8f5f1cd789955c1c7d2eb723a181e29037bfc13c8e5b84`; existing shared helper remains `db7e48b0f76785c7b945fcd4f1d36b0486628b50f1ea5d985ecc553656abc51b`. The persistent final English layer `daily_essentials_dialogue` is layer63, below the unchanged single-source64 limit; future small themes may append specific contexts to this layer rather than consume a new layer each time. This batch reuses the old6213 forms and preserves their first-seen ranks and old data/source order. That does not promise invariant numeric ranks for later optional-pack-only forms or every short-root pool/page. Unknown/raw input, explicit selection/commit/undo, continued adoption/reseed, horizontal whitespace, line boundaries, long prefixes and private8/8/9-pack coexistence remain explicit test boundaries. Synthetic missing/disabled/pending/typed-failure/empty providers are not real-model results.

The independent single bounded process actually exits zero, invocation `c53659ddffc34d0ab5e16b304c689549`, log SHA256 `fb4d0c5aca95ddffbca55fae4a9fb74ed590c7138680ec55de6afa9d110cc8a6`. It contains the complete library and69 selected integration targets, 70 unique unfiltered groups /1135 passes /zero failures /two original ignores; all11 new cases occur once. The old reports supply only exact test-name/order/status/ignore rosters, never current passes. No first-after, focused rerun or private-child summary is added to1135. Strict Clippy actually exits zero (56.54s main process); log SHA256 `7e9cb8897fb9352e3664ea8f84d3de6a156e5f21dd044ab5f78e99ea05564b29`. Only evidenceE-daily-personal-items, three language test indices and fourF16–F19 references are added; all140 old evidence objects,49 implementations,79 cells/scores, graph routes and the complete historical snapshot note/head/date remain. Current source digest is refreshed without changing maturity. Evidence stays under `/tmp/suzaku-personal-items.pja9HY/`. No commit/push/version bump, personal service/configuration, installation, cancelled automation, full-repository/Doc-tests/UI/native/real-model/performance or remote-CI claim belongs to this follow-up. Earlier published and development records are preserved verbatim.

## Daily living-room small items — 2026 10 24

**Uncommitted follow-up — living-room small items (2026-10-24).** Adds one Chinese Word reading (`yao'kong'qi → 遥控器`) and nine contexts / 18 authored sentences across EN/ZH/JA. English reuses all 6,213 forms: 62 layers / 897 contexts / 1,758 sentences; Chinese 3,442 readings / 891 contexts / 1,780 sentences; Japanese 638 readings / 379 contexts / 757 continuations. One independent bounded run passes 1,093 tests, zero failures and two original explicit ignores in 66 unfiltered groups (complete library plus 65 selected integration targets). The 12 new cases are included once; strict all-target/all-feature Clippy with warnings denied passes. Old data, historical windows/hashes, production algorithms, model protocols, 25 packs/SDK and version 0.9.6/46 remain unchanged except the explicit data append and current test-total maintenance. This is finite text, not item sensing or device/battery advice. No new full-repository, Doc-tests, native/UI, real-model, installation, performance or remote-CI acceptance. The batch is not in the published 0.9.6 assets.

Baseline: clean published `c5604aa`, actual 984-file archive `/tmp/suzaku-living-room.v0ArkH/baseline.tar`, SHA256 `07935cc9387ada0849d7e971c31e3a51ed7546b5f33ce028d47397282a6ffcca`. The fixed twelve-case fixture first reports four passes / eight missing-data failures (actual exit101); after only appending the reviewed data and maintaining current totals, all twelve unchanged cases pass on the first after-data run. The new test-only reading inverse binds the complete original 3441-reading raw prefix (244343 bytes) to SHA256 `307358b0e40ad39b99af2f8d610cc08640bfa515afce48cd6fe9b75315d459a3`, requires the unique exact new tail tuple, and rejects eight malformed/missing/duplicate/misplaced variants. The old washroom/pocket/table raw hashes remain unchanged; their offsets stay 879/367, 882/370 and 885/373, each width three. The new suite uses offsets888/376. Only the new outer catalog inverse is added; the old chain is exact.

The fixture is frozen at `6e3b281981d7f07401decfb577c267298093d88247d8d6cad7b0d0f3dff0b34f`; the new reading helper at `498422016daf629621eb10814fcfe76a58ad8009c0e25df244c4355c519520ac`; the existing shared dialogue helper remains `db7e48b0f76785c7b945fcd4f1d36b0486628b50f1ea5d985ecc553656abc51b`. Coverage includes full/partial/case/tone and fixed Kana oracles, six horizontal gaps, seven line boundaries, literal rescue, adoption/reseed, long prefixes, single commit/undo, old tissue authors, and private8/8/9-pack coexistence. Raw `megan`/`komon` still map to めがん/こもん, not corrected complete readings. Synthetic disabled/pending/five typed failure/empty providers preserve the entire local pool; these are not real-LLM results.

The independent bounded main process actually exits zero (invocation `83b326d775c248b19d05579269ed13f4`); its log SHA256 is `2fb4fe30907474078af25b35a63bb0752f731383a5f34e262c6918c489627b7c`. All65 prior selected target/test-name/order/status/ignore rosters (including the library) are checked against old receipts solely as rosters, not borrowed passes; the new12 are counted once. First-after and private-child summaries are not added to the1093. The first result-auditor attempt incorrectly stripped the comma prefix from old ignore explanations and was rejected; the original failure is retained. Only the audit parser representation was corrected, preserving exact old names/statuses/ignore details and all current log/test bytes. A later hardening run also retained a Python match-slice IndexError; it was corrected to two explicit timestamp groups without changing evidence or tolerances. The final auditor checks unique raw property keys, the exact execution record/unit/command/output and re-reads its raw evidence. No separate ExecMainPID property was captured before the QA unit was stopped; the positive PID is bound to its single completed ExecStart record and the original owning wait actually exits zero. The old source inventory is fully accounted for: 978 non-document old files =931 byte/mode-identical +47 exact modified files (43 current-total paths/136 numeric operands, three JSON appends and one catalog outer wrapper; three old suites additionally receive only the strict test projection). The English6213 first-seen ranks, all old CJK reading fields/flags/order and prior context/author bytes remain. This does not claim every short-root generated pool or page is unchanged. Runtime production prefixes, 25 packs plus README, SDK3, dependencies and five version authorities are unchanged.

Strict Clippy actually exits zero (58.95s); log SHA256 `d32c86ea86230f8973a67967bb039bedd2972b6365c034570efc3c919c7b130f`. Only new evidenceE-daily-living-room, fourF16–F19 references and three language test indices are added to the tensor; all139 old evidence objects,49 implementations,79 cells/scores and graph routes remain. Evidence stays task-local in `/tmp/suzaku-living-room.v0ArkH/`. No commit, push, version bump, installation, personal service/configuration or cancelled-automation change belongs to this follow-up. Earlier records retain their historical scope.

## Daily thermos and table-item locations — 2026 10 24

**Uncommitted follow-up — thermos and table-item locations (2026-10-24).** Adds nine contexts and 18 authored sentences across EN/ZH/JA, with no new word forms/readings. Totals: EN 6,213 / 894 / 1,752 (61 layers); ZH 3,441 / 888 / 1,774; JA 638 / 376 / 751. One independent bounded run passes 1021 tests, zero failures and two original ignores, in 60 unfiltered groups (complete library plus 59 integration targets). Strict all-target/all-feature Clippy passes with warnings denied (1m 07s). New tests share a test-only helper; old suites are not migrated. Production algorithms, candidate budgets, models/protocols, 25 packs/SDK and versions stay unchanged. These are finite location expressions, not item sensing/control. Not full-repository, native, UI, real-model, installation, performance or CI acceptance. Earlier records remain historical.

Baseline: actual 981-file dirty archive `/tmp/suzaku-table-items.kDxYBv/baseline.tar`, SHA256 `0f19fb8a08233892f23d4806f344fbf70cc4128493fb9ce678f90683156a6ea0`. English adds the `daily_table_items` layer; Chinese adds pairs for 保温杯/餐具/筷子, Japanese for 水筒/湯飲み/小皿. Existing `suitou` reading and raw `suito` remain distinct.

Tests-first actual result: 3 pass / 7 missing cases before data, then all ten unchanged cases pass on the first appended-data run. Complete/partial/case/Kana/tone, six horizontal gaps, explicit adoption, long English prefixes, seven line boundaries, opaque tokens and single commit/undo are checked. Private child processes use 8 EN/8 ZH/9 JA packs. Pending/disabled and five typed synthetic provider failures plus empty output preserve the entire local pool; synthetic providers are not real-model acceptance. New source freezes:

- `tests/daily_table_items_dialogue.rs`: `1ea2baeea5b5ae6401860aa1aef8eaab8eb13a5a6554d6477fcbccd606a3a3db`.
- `tests/support/daily_dialogue.rs`: `db7e48b0f76785c7b945fcd4f1d36b0486628b50f1ea5d985ecc553656abc51b`.

Current one-shot bounded service actually exited zero; log SHA256 `91c2d7dc27a3fdfcf69774d7fba9959437c6ea21a8b69123ebe23e0b24b49fad`. Old logs supply only test-name/order/status/ignore roster references, never current passes. All selected prior cases remain present; child/focused summaries are not added to the totals. All 975 old non-document files are accounted for: 933 identical, 38 current-counter maintenance files (103 operands), three exact resource-tail inverses and one catalog outer-wrapper inverse. The one separate pocket historical-window change freezes offsets 882/370, width three; its literal data, raw hashes, candidate/commit checks and all washroom windows remain unchanged. Only the new suite uses `tests/support/daily_dialogue.rs`; no old suite is refactored. Evidence remains in `/tmp/suzaku-table-items.kDxYBv/`. No commit, push, personal installation, IME-service, configuration or cancelled-automation changes.

## Daily pocket items and receipts — 2026 10 24

**Uncommitted follow-up — wallet, coins and receipt locations (2026-10-24).** Adds nine contexts and 18 authored sentences across English, Chinese and Japanese without new word forms/readings. Totals: EN 6,213 / 891 / 1,746 (60 layers); ZH 3,441 / 885 / 1,768; JA 638 / 373 / 745. The independent bounded run passes 983 tests, zero failures and two original ignores, across 55 unfiltered groups (complete library plus 54 integration targets). Strict all-target/all-feature Clippy passes with warnings denied (1m 06s). This is finite find-item text, not payment processing or financial advice. Production algorithms, model protocols, candidate budgets and 25 packs/SDK stay unchanged. No new full-repository, Doc-tests, native, real-model, installation or CI acceptance. Earlier snapshots below remain historical.

The actual dirty baseline contains 980 files, including the completed washroom batch, not clean HEAD. Archive: `/tmp/suzaku-pocket-items.kvXjoD/baseline.tar`, SHA256 `ead110d8453cb5a71c58a223a25516035ba5e06aa111e91a43ccb194f42f85f4`. No new English form or CJK reading is registered. The English layer `daily_pocket_items` covers wallet/jacket/backpack, coins/pouch/drawer and receipts/folder/basket. Chinese adds pairs for 钱包 / 零钱包 / 卡包; Japanese adds pairs for 財布 / 小銭 / 鞄. These are finite location expressions, not financial, payment, inventory-sensing or item-control capabilities.

The new fixture is frozen at SHA256 `63d1276f3791eac0ea7eb280e9f36ed03399672e07af6f0728796dd473a6367e`. The real before run reports three passes / seven missing cases; the first data-after run passes all ten unchanged tests. Complete/partial/case/Kana/tone, six horizontal gaps, adopted reseeds, long English prefixes, seven line boundaries, opaque tokens and exact single commit/undo are checked. Raw `kozen` remains raw, not an implicit correction to `kozeni`. Separate private processes use eight English, eight Chinese and nine Japanese packs. Five typed synthetic provider failures plus empty output preserve the complete local pool; this is not real-model validation.

The independent one-shot QA service invocation `338eaa5478fb41c59366c42ce914fb55` actually exits zero. Its `targeted.log` SHA256 is `542c153c78c6c578bb60f161ef77a944a41dbc8c64c7fc6705b2f16e4ae7271b`. The 55 unique groups contain 983 passes, zero failures, two original ignores and zero filters; the ten new cases are counted once. All 54 selected old target/test-name/order/status/ignore rosters match. Prior bounded 929 and full 2705 results supply only old-roster references, not current passes, and child summaries are not added.

Source preservation accounts for all 974 old non-document files: 933 byte/mode-identical, 37 current-count maintenance files with 98 exact operands, three raw append inverses and one new outer catalog inverse. The old washroom fixture has one separately reviewed boundary repair: its historical author windows are fixed at Chinese offset 879 / Japanese offset 367, width three; they do not follow the new current totals. Existing author literals, raw hashes, inputs and candidate/commit assertions stay intact. Production logic, all 6213 old English first-seen ranks, all CJK reading flags/order, replay helpers, 25 pack sources, SDK and dependency/version authorities remain. The six document updates add only this evidence and indices, preserving all old scoring/routes/history. Evidence remains in `/tmp/suzaku-pocket-items.kvXjoD/`. No commit, push, installation, personal service or cancelled-automation changes are made.

## Daily washroom item locations — 2026 10 24

**Uncommitted follow-up — washroom item locations (2026-10-24).** Adds nine contexts and 18 authored sentences across English, Chinese and Japanese, reusing existing words/readings. Totals: EN 6,213 forms / 888 contexts / 1,740 sentences (59 layers); ZH 3,441 / 882 / 1,762; JA 638 / 370 / 739. The independent bounded run passes 929 tests, with zero failures and two original ignores, across 48 unfiltered groups (complete library plus 47 integration targets). Strict all-target/all-feature Clippy passes with warnings denied (18.67s). This is not a new full-repository, Doc-tests, physical-keyboard, real-model or installation acceptance. No production algorithm, model protocol, pack/SDK byte or version changes. Earlier snapshots below remain historical.

Start from the actual 979-file dirty snapshot (including the entryway work), not clean HEAD: `/tmp/suzaku-washroom.XDkWrJ/baseline.tar`, SHA256 `924f17d273203d4c33e44c38a1e7476b4bc0c58cffd3001034a188533c0b286b`. No new English form or CJK reading is registered. English adds the specific shampoo, toothpaste and clean-towel contexts; Chinese adds authored pairs for 毛巾 / 沐浴露 / 洗漱包, and Japanese for 歯ブラシ / 石鹸 / タオル. All old English first-seen ranks and CJK reading fields/flags/order remain exact.

The frozen first fixture genuinely reports 3 passes / 7 missing cases before data; the first data-after run reports 8 passes / 2 failures, both retained. One failure was a new helper demanding a raw candidate for an empty draft; the other assumed both new 毛巾 authors must be on page one under optional-pack short-root competition. Only the new fixture changes: full readings still require both authors on page one, short partials require real reachability and exact commits, and the old primary plus author indexes 5/6 are locked. Fixed independent Japanese Kana constants and six horizontal-gap controls strengthen the new fixture. The first strict Clippy run then flags only the new fixture constant type complexity. Two equivalent type aliases fix that lint without an allow attribute; exact inverse restores the entire pre-alias fixture, and all ten new tests pass again, separately from the 929-test bounded run. No old candidate weight, capacity, assertion or golden hash is weakened.

The one-shot QA service `830a9ef0322a4aa8ba91f1481e91e39c` actually exits 0; targeted log SHA256 `5d71c4a84195f74656eff272bc624722e4726ee881a7c0501273d2973a4394f0`. Its 48 unique groups contain 929 passes / zero failures / two original ignores / zero filters; all 47 selected prior target/test-name/order/status/ignore rosters match. The ten new cases are included once, not added again from private child processes or focused retries. Private pack scenarios use separate processes and temporary stores with eight English, eight Chinese and nine Japanese packs, without touching personal data. Synthetic missing/unavailable/timeout/503/invalid/empty-model tests do not constitute real-model validation.

Source preservation accounts for all 973 old non-document files: 933 byte/mode-identical files, 36 current-counter-only paths (93 exact operands), three raw resource append inverses, and one new outer catalog inverse. The six documents only add this evidence and indices; old evidence, maturity scores and routes stay intact. Evidence and real failed runs remain in `/tmp/suzaku-washroom.XDkWrJ/`. Full-repository/native/manual UI/model/performance/install/CI acceptance is not newly claimed.

<!-- entryway-validation-closeout:start -->

**Validation closeout — 2026-10-24 (uncommitted).** The fixed compatibility matrix passes **805 tests / zero failures / two original ignores**, across 20 unfiltered groups. All 44 new checks are included once. Chinese recovery excludes already-reachable authors and unsupported readings; Japanese nasal-parent preservation also handles literal Kana forms, only at the default twelve-row capacity. The earlier 22-failure complete run and exit-143 interruption remain recorded, not acceptance. The independent complete run passes 2,705 tests, zero failures and 32 original ignores, across 291 unique unfiltered groups including Doc-tests. Strict all-target/all-feature Clippy passes with warnings denied (55.99s). No version, commit, push, personal installation or automation change. The preparation snapshots below retain their earlier validation scope.

Compatibility evidence is kept in `/tmp/suzaku-entryway.UZPFK3/`. The final focused log is `compatibility-focused-final.log` (SHA256 `94fbc83fc072f9373878514ef2eb951d937a3c61e9f52beb4679bec3df21b70a`); the owning session 97606 actually returned exit 0. The failed complete `service-full.log` has 289 top-level groups, 2674 passes / 22 failures / 32 ignores / zero filters; two captured child summaries are excluded. No old golden hash, old care/carry/shopping/family assertion or original six entryway/A/B fixture is weakened. The `kutsu` replay inverse validates all current fields and its two new dictionary sources before restoring the independently recorded old frame. The first Japanese guard unit contained an invalid schema fixture; it now explicitly tests schema rejection, rather than unwrapping that invalid input. The original failed logs remain. This is not physical keyboard, human UI, real-model, installation or performance acceptance.

The final independent `accepted-full.log` has SHA256 `f42c8fc3ff984e4ee79ba89427328f8a1dcdf536eb9a872ffaebac9a53cce486`. The one-shot QA service invocation `702e6f37ea044f74bf9b692268b848cd` actually exited 0; its completed-state receipt and full audit preserve all 279 prior target rosters, 32 ignore identities/details and 63 added cases (19 accessories plus 44 entryway/compatibility), each counted once. Full audit SHA256: `7fcf62b2e611dc79fb6a47cee0d6539b49a96190b9c55bf272cc1de93098468d`. The QA service was removed only after evidence capture. Source preservation reconstructs three reviewed production-file deltas and one test-only replay delta; 901 other old non-document files remain byte-exact, with 55 counter-only files, three raw JSON appends and one catalog inverse accounting for all 964 old non-document files. No old golden hash, decoder choice, model protocol, pack/SDK byte or version was changed.

<!-- entryway-validation-closeout:end -->

## Daily entryway and leaving home — 2026 10 23

This follow-up starts from the actual970-file dirty snapshot containing accessories, not
clean HEAD. Source stays `de42d39a0b9b24799f45fd5424a10e5859b37532`/0.9.5/build45.
The before archive is `/tmp/suzaku-entryway.UZPFK3/baseline.tar`, SHA256
`72eeb19275a279c0db88504cc2c4e40acfbc5014e9dad5f8f369a9b22cffe700`.

- Add six builtin English forms (`shoe`, `shoelace`, `shoelaces`, `entryway`, `keycard`,
  `hook`) in the58th layer, with six contexts/twelve authors. The optional shopping pack's
  `shoelaces` and travel pack's `keycard` already exist globally; do not count their first
  builtin occurrences as new to the whole catalog. Reuse old shoes/umbrella/carry vocabulary.
- Add nine Chinese Word readings, six contexts/twelve authors. Reuse old 鞋柜/门垫/鞋带/
  钥匙扣/雨伞 rather than duplicating their entries. Keep the historical xi spelling in
  “鞋带系好了” while authoring the new “鞋带我再系一下” phrase with ji. This does not add
  contextual polyphone inference. Add five Japanese written Words, 靴箱/傘立て/靴べら/
  定期入れ/玄関マット, plus six contexts/twelve authors. 定期入れ is a new written synonym
  of existing パスケース, not a new meaning; `teikiire` keeps adjacent vowels. 鍵の置き場所
  composes existing 鍵/置き場所 and receives no new dictionary reading. Optional 玄関 and
  builtin 靴ひも/折り畳み傘 remain intact. Combined totals: EN6213/885/1734 (58layers),
  ZH3441/879/1756, JA638/367/733; delta six English forms/14 CJK readings/18 contexts/36 authors.
  These are finite find-item expressions, not locks, weather, personal-location services or
  actual household actions. Model contracts, decoder, capacities and25 packs/SDK remain fixed.
- Tests first: the actual before driver exits101, with each language2pass/4missing and the
  private sixteen-pack case0pass/1missing after old controls pass. The first data-after run
  has15passes/four failures; the four original data fixtures and authored wording stay frozen.
  Preserve the logs under `/tmp/suzaku-entryway.UZPFK3/`; no missing expression is evaded
  by changing its wording, widening a limit or weakening a frozen assertion.
- Two actual Chinese issues are repaired separately. A verifies an already known Word's
  complete aligned Pinyin syllable as the source of an adopted author's Han prefix (DAI→袋
  from its actual dictionary Word), then reserves that exact author's identity when ordinary
  homophone sentence rows compete. It is not arbitrary homophone substitution, open-ended
  prediction or contextual polyphone inference. B preserves a verified whole Word's own
  pair when terminal ng is missing exactly g: the unique Word source, Han/syllable alignment
  and original finished-path provenance must agree. A's real before case is1pass/3fail;
  B's is3pass/3fail. The first repair-focused invocation still fails B because two original
  Sentence paths had been hidden by presentation sorting; the final rule checks exactly
  those decoder witnesses rather than inferring adjacency from the sorted page. Retain
  these red runs. Existing anchors, relative Word order, scores, literal rescue, budgets and
  unrelated ambiguity contracts are preserved; the intended narrow author reachability and
  page placement change. No decoder paths or source authors are rewritten.
- Focused acceptance finishes with actual owning-driver exit0:647passes/zero failures/two
  original ignores, seven unfiltered groups comprising the library and six integration
  targets. All35 new checks (19 data,10 A/B integration and six cfg tests) are counted once,
  not added again as before/probe/child results. Source preservation separately passes:
  all964 old non-document paths are restored byte-for-byte or match their exact approved
  maintenance/runtime patches, and six new fixtures remain frozen. This is not yet the
  independent final full/strict-Clippy result, nor new native/UI/model/install/performance QA.
- **Final acceptance pending:** a fresh complete run and strict Clippy are still in progress.
  Their actual exits, scope and result inventories must be recorded before claiming completion;
  do not borrow the previous2642/full or735/bounded results below. This work remains
  uncommitted at0.9.5/45, outside published packages, without push, CI, personal installation,
  input-method service changes or restoration of cancelled automation.

The accessory section below retains the preceding snapshot's totals and validation receipts.

## Daily desk accessories and cable storage — 2026 10 23

This finite vocabulary follow-up starts from the actual966-file dirty snapshot containing
the completed recycling work, not clean HEAD or a daily installation. Source head remains
`de42d39a0b9b24799f45fd5424a10e5859b37532`, version0.9.5/build45. The before archive is
`/tmp/suzaku-accessories.7PnFRc/baseline.tar`, SHA256
`d9a733bc14fc60d69d71f7ce9da2ac6aa4891afcf48ddb5a9111e93cc547f76d`.

- Add six builtin English forms (`connector`, `connectors`, `cord`, `cords`, `pouch`,
  `pouches`) in the57th layer, `daily_accessories`, with six contexts/twelve authors.
  Existing `charger`, `charging`, `cable`, `adapter`, `earbuds` and `case` forms are reused,
  not counted again. Dialogues cover where a spare cable, adapter, pouch or case was left,
  rather than using hardware or changing electrical settings.
- Add10 Chinese Word readings: six phrases (“插线板先放这边／延长线收在哪了／转接头帮我留着／
  电源线别拿混了／耳机盒放在桌边／这些线先分开放”) and four nouns (“插线板／延长线／
  电源线／理线夹”), with six contexts/twelve authors. Older 充电器/转接头/耳机盒 are reused;
  the question retains its authored `？` boundary, not a comma substituted for testing.
- Add five Japanese nouns, 延長コード/変換アダプター/ケーブル/イヤホンケース/電源タップ,
  with five unique contexts, plus the composed sixth context 充電器の置き場所. The existing
  充電器 and 置き場所 Words are reused; no reading is added for that entire composed span.
  It remains a composed Sentence for whole-reading conversion, not a sixth dictionary Word.
  Near-complete suffix completion can retain its existing Word classification without changing
  dictionary membership. Preserve explicit long marks and the `n`+vowel boundary:
  `henkan'adaputa-` or horizontal-separated `henkan adaputa-` spells へんかんあだぷたー;
  bare `henkanadaputa-` and guessed `nn` spellings do not become invented aliases.
- Combined addition: six English forms,15 CJK Word readings,18 contexts and36 authored
  sentences. Current totals are EN6207/879/1722 (57layers), ZH3432/873/1744 and JA633/361/721.
  Old raw data, flags/order and source authors remain preserved, not every bounded short-root
  pool/score. Runtime/model algorithms, candidate/source/pack budgets,25 packs/SDK and version
  stay unchanged. These are location/packing expressions, not electrical operations, connection
  safety guidance, hardware compatibility promises or a live device service.
- The four before-data targets are archived in `/tmp/suzaku-accessories.7PnFRc/tests-before.tar`,
  SHA256 `e4681336c6422d56b46c5451cc1fd55d621aed4a7e29d550a98ef83b5d4b88e6`.
  The actual owning before driver exits101: each language has2passes/4missing, with old controls
  passing first in private0/9 Japanese-pack processes; the sixteen-pack target has0pass/1missing
  after its old English controls pass. Retain `/tmp/suzaku-accessories.7PnFRc/before.log`,
  SHA256 `de221ab8e144e25af174df65b05a1a95f5c06cda8fd79d5135c2d56d7f8a0cfc`.
- The first after-data invocation exits101 with18passes/one failure: only the new English
  completion test's `connec` expectation is wrong. Five older matching Words already occupy
  the existing bounded slots; this is not loss of dictionary data or a reason to increase the
  budget, reorder old entries or change the completion algorithm. Only two tuples in the new
  English fixture narrow that explicit probe to `connecto`. The original archived fixture and
  red `/tmp/suzaku-accessories.7PnFRc/after-first.log` stay intact, SHA256
  `53672bd59838a978ca24c7fe6aaf63904606c94bf2b3efc95fad9435cf098ae8`.
  The Chinese/Japanese/private-pack specifications remain unchanged; this first invocation
  must not be relabeled an all-green run or combined with later partial reruns into one pass.
- **Bounded local regression passed:** one new locked/offline/all-feature/no-fail-fast
  invocation, with single-threaded tests, finishes with actual owning-driver exit0. Its exact
  command array and terminal receipt are in `/tmp/suzaku-accessories.7PnFRc/targeted-exit.json`;
  log `/tmp/suzaku-accessories.7PnFRc/targeted-final.log`, SHA256
  `b10712ce861754c8c2c96bea62b9547fc1ed5be5fa946a0d7200321128cef4d2`, contains23 unique
  top-level result groups,735passes/zero failures/three original explicit ignores/zero filtered.
  Scope is the complete library (612passes/two original ignores) plus22 specified integration
  targets: the four accessory and four recycling fixtures, three daily-device suites,
  `lexicon_resources`, `japanese_internet_catalog`, `family_pack_japanese`, the two optimization
  equivalence suites/eight golden tests, `fallback_vocabulary`, three Chinese compound/provenance
  suites and the English/Chinese family-pack suites. All19 new checks are counted once;
  before, first-after, child and old full-run counts are not added. This is not Doc-tests,
  other binaries or complete-workspace acceptance. A separate strict targeted-log audit also
  exits0: all19 selected old group rosters/names/order/status/ignore reasons match the exact
  prior log, and both unchanged four-case golden suites pass. Its final root report is
  `/tmp/suzaku-accessories.7PnFRc/root-targeted-final-audit-report.json`; parser self-tests
  are not added to the735 executed product tests.
- Strict locked/offline/all-target/all-feature Clippy with `-D warnings` finishes with actual
  driver exit0 in58.85s. Its log is `/tmp/suzaku-accessories.7PnFRc/clippy.log`, SHA256
  `f84d2543eacd15dd7af1456a402b315d50c19d21079d1421f87c3e8fabc78a23`.
  New formatting,83 Python guards (29 tensor/11 shipping/25 partition/18 CI-graph),250 audit
  links, tensor and source-preservation checks also finish with actual exit0. Source digest:
  `6c4b0af1c2345086faa4e441d6212e9e8476f7120810ff03472e50900928fa4e`.
  Preservation explicitly accounts for54 old maintenance paths/135 exact operands, three
  data appends and the catalog inverse (58 changed old code/data paths), with902 other old
  paths byte-identical. Four new fixtures retain their recorded specifications except the
  two precise new-English probe tuples whose inverse restores the before archive. All five
  metadata files,25 package JSONs/README, three SDK files, the old recycling replay helper and
  both golden files remain byte-identical; no budget, runtime algorithm, old rank or golden
  is adjusted to erase the failed broad-root expectation. Documentation is accounted for
  separately, not included in unchanged-code counts.
  This batch deliberately does not rerun or claim the previous complete2642-test regression;
  the previous full/Clippy/static results below retain their prior snapshot scope. These new
  bounded receipts do not imply full-repository, UI/native-keyboard, real-model, installation
  or performance acceptance. No commit, push, CI query, personal service change, installation
  or restoration of the cancelled automation is part of this work. It remains uncommitted
  at0.9.5/45 and is not in the published release packages.

The recycling section below is the preceding snapshot, with its own preserved totals and receipts.

## Daily recycling and household coordination — 2026 10 23

This finite data-only batch starts from published source
`de42d39a0b9b24799f45fd5424a10e5859b37532`/0.9.5/build45, not a new release or installation.
The before archive is `/tmp/suzaku-recycling.kvhmf4/baseline.tar`, with961 regular files,
SHA256 `f71f93ceb4193762888fcfe37d89f584eda343360f574c31b03ab194c1ad6970`.

- Add eight builtin English forms (`cardboard`, `carton`, `cartons`, `bins`, `liner`,
  `liners`, `cans`, `bags`) in the56th ordered layer, `daily_recycling`, with six contexts
  and12 authored sentences. `bins` was already in the optional family pack: this is its
  first builtin occurrence, not a claim that it is new to the whole enabled catalog.
- Add12 Chinese Word readings, with six everyday collaboration contexts and12 authors.
  Examples include “纸箱先压平／空瓶放在这边／这些包装先别扔／袋口先系好／回收日是哪天／
  这袋垃圾我来提”. The question keeps its authored `？` boundary; it is not silently changed
  to a comma to fit a test. This is input expression coverage, not verified collection dates.
- Add six Japanese Word readings: 収集日, 回収箱, 段ボール, ペットボトル, 生ごみ and 粗大ごみ;
  each has two authored sentences under its own unique context. Exact Romaji and explicit
  near-complete partials are tested, with `danbo-ru` preserving the existing explicit long
  mark. Older ごみ出し/分別/資源ごみ and the optional family's ごみ箱 remain unchanged;
  short `shuu` roots may still compete with older Words. This is not a morphology expansion.
- Combined addition: eight English forms,18 CJK Word readings,18 contexts and36 authored
  sentences. Current totals are EN6201/873/1710 (56layers), ZH3422/867/1732 and JA628/355/709.
  Preserve earlier ranks, reading flags/order, source authors and the25 recommended packs/SDK;
  runtime/model algorithms, candidate/source/pack budgets and version0.9.5/build45 stay fixed.
  Finite input expressions do not provide municipal sorting rules, live collection services,
  device actions or a blanket guarantee that all bounded short-prefix pools/scores stay equal.
- Four tests-first targets are frozen: [English](../../../../tests/daily_english/daily_recycling_english.rs)
  `e469f0c5…`, [Chinese](../../../../tests/daily_chinese/daily_recycling_chinese.rs)`8a0316a0…`,
  [Japanese](../../../../tests/daily_recycling_japanese.rs)`40a459db…` and
  [private sixteen-pack](../../../../tests/daily_recycling_packs.rs)`152eaae4…`.
  The actual before invocation finishes with tool exit101: each language has2pass/4missing;
  the private sixteen-pack target has0pass/1missing after its old controls pass. The retained
  `/tmp/suzaku-recycling.kvhmf4/before.log` SHA256 is
  `2088602633c96a190fb7540ffc798df581b0e2d560e29e301cebdf49fb318a5c`.
  The frozen tests remain unchanged; results are real before-data gaps, not mocked proposals.
- The first focused invocation has12 groups,65passes and one failure, actual tool exit101.
  All19 new tests pass in that run, but `lexicon_resources` also exposes a stale current Japanese
  author total: actual709 versus the old697 operand. Only that current count is synchronized to709;
  no old prefix hash, assertion strength, slot, budget, algorithm or frozen specification changes.
  Keep the red `/tmp/suzaku-recycling.kvhmf4/after-focused.log`, SHA256
  `e4d317464c0c5069253d7c43b808b5da45cd918f0fbe4a5f0c3633462c940213`;
  do not report the first focused run as all green or combine partial invocations into one pass.
- The first independent complete run traverses279 groups with2640passes/two failures/32 original
  ignores/zero filtered and ends with actual driver exit101, not acceptance. Two historical
  English optimization replay tests fail because the final
  known token of `one\nline` can now receive the added `liner`/`liners` Word completions.
  No context is joined across the newline and no old row is displaced: the original three
  Words retain scores100/92/90, followed by the two added local Words at88/86. Preserve
  `/tmp/suzaku-recycling.kvhmf4/full.log`, SHA256
  `d15fa0877caae04f3004bfc12e547eec4f70acf7936a5136b3c5bc9eb51e4529`.
  A separate direct probe linked against the actual current compiled library exits0 and
  measures all five complete tuples, with log `/tmp/suzaku-recycling.kvhmf4/probe-actual.log`,
  SHA256 `edbac2e64fa7b0fdd1f81be07f26c09aa1ef0cc25a2849f7e57c104b43d737a6`.
  Only the test-side [recycling replay projection](../../../../tests/support/daily_recycling_replay.rs)
  handles the exact English/no-packs/`one\nline` case: it asserts all five rows' text, label,
  kind, source and score bits before removing only the last two added Words. All other cases
  pass through unchanged. The old golden/corpus and runtime behavior remain unchanged; this
  precise vocabulary-delta projection is not a claim that every bounded old pool stays equal.
- **Final independent local acceptance passed:** a fresh locked/offline/all-feature complete
  invocation (`cargo test --locked --offline --all-features --no-fail-fast -- --test-threads=1`)
  finishes with actual owning-driver exit0. Log `/tmp/suzaku-recycling.kvhmf4/final-full.log`,
  SHA256 `459c752fdd9af6906301f3cfd7a61eccc82605ad717784cceb67b1660f4f6707`, has279 unique
  top-level groups including Doc-tests,2642passes/zero failures/32 original explicit ignores/
  zero filtered. The strict full-log audit separately exits0 and verifies all275 prior target
  rosters, test-name order/status and ignore details unchanged. All19 new tests are included
  once; focused runs, probes, child results and the earlier2640/2 run are not added to this total.
  The actual exit receipt and full audit are retained beside the log, rather than inferred
  from selected green lines or combined partial invocations.
- New locked/offline/all-target/all-feature Clippy with `-D warnings` finishes with actual
  driver exit0 (`/tmp/suzaku-recycling.kvhmf4/clippy.log`,1m01s). Formatting and the83 Python
  guards (29 tensor,11 shipping,25 partition and18 CI-graph),250 source-audit links, tensor
  schema/digest and code-preservation audits also finish with actual exit0. This batch's source
  digest is `8c56bb9867757b9d2973d708a155a1a72fe34284c623c6e3b1a4c4dce64572ac`.
  The code-preservation audit accounts for58 changed old code/data paths:52 exact current-total
  maintenance changes, three JSON appends, the catalog inverse and two replay callers. The four
  new fixtures remain frozen and the one replay helper asserts the exact five-tuple delta;
  897 other old paths are byte-identical. All five version metadata files,25 package JSONs plus
  their README and the three SDK files stay unchanged. Documentation is accounted for separately,
  not folded into the immutable-code count. Old raw prefixes, flags/order, author sequences and
  corpus/goldens remain preserved without claiming all short-root pools are identical.
  These are new-batch local receipts, not the older2623/full,19 isolated UI or1m03s Clippy records
  below. They do not add UI/native-keyboard, real-model, installation or performance acceptance.
  Version0.9.5/build45 is unchanged and this batch is still uncommitted, outside the published
  packages. No commit, push, CI query, personal service change, installation or restoration of
  the cancelled automation is performed by this vocabulary work.

## 0.9.5 source preparation — 2026 10 23

This version prepares the kitchen and bedding data-only batches after source baseline
`d2b0a1a458a47054a94a2eb55afa23971da69a5e`/0.9.4, not a claim of published0.9.4 packages.
Compared with that baseline, add14 builtin English forms,20 Chinese/eight Japanese Word
readings,30 contexts and60 authored sentences. Current totals are EN6193/867/1698 (55layers),
ZH3410/861/1720 and JA622/349/697. Earlier ranks, data order/flags,25 packs/SDK, runtime/model
logic and budgets remain unchanged. Candidate pools can change under the same bounded rules;
source-author preservation is not blanket short-root reachability or score equality.

- Version0.9.5/build45 metadata synchronization is preparation, not runtime/vocabulary repair
  or installation. Preserve the prior kitchen/bedding tests, raw data, histories and133 evidence
  objects,49 implementation slices,79 cells/scores/routes; the snapshot note adds only a new
  preparation prefix and preserves its complete previous suffix.
- The actual pre-version archive is `/tmp/suzaku-release-0.9.5.hrSqXP/before-version.tar`,
  SHA256 `8c8e2be2a00f57f8c75f9d2feb81cdb76d225c4d26908584d61a2c8d69f78fa9`, with961 regular
  files. It already contains the pending release note and five prose/diagram preparation
  summaries, before metadata synchronization. The seven allowed documentation paths are
  `README.md`, `DEVELOPMENT.md`, `data/lexicons/README.md`, `docs/functional-network.md`,
  `docs/functional-network.mmd`, `docs/functional-tensor.json` and `docs/releases/0.9.5.md`.
  Five separate metadata files may change only their eight version operands;954 non-document
  paths therefore include those five metadata files, not954 claimed immutable files. Final
  preservation must account for those exceptions explicitly and retain dependencies, runtime,
  vocabulary, tests and all historical evidence rather than infer them from file counts.
- **Independent versioned full acceptance passed:** the locked/offline/all-feature invocation
  finishes with actual tool exit0:275 unique groups including Doc-tests,2623passed/zero failures/
  32 original ignores/zero filtered. The log is
  `/tmp/suzaku-release-0.9.5.hrSqXP/final-full.log`, SHA256
  `db479ff88ec6d36e04690515c4c653538b075b128c76357e6893e232a1a2ad09`.
  Its actual terminal exit receipt and `audit-release-full` independently confirm all275 old
  test-name order/status rosters and32 ignore identities. This new run is not the prior equal-count
  bedding run relabeled, nor a sum of focused/probe/child or historical results. The83 Python
  guards,250 audit links and release-preservation checks also pass. New strict locked/offline/
  all-target/all-feature Clippy with `-D warnings` finishes with actual tool exit0
  (`/tmp/suzaku-release-0.9.5.hrSqXP/clippy.log`,1m03s). Final pre-commit formatting and
  preservation checks are separate from the exact-commit remote acceptance below. Earlier Clippy52.51s,
  419-vector and dirty0.9.4/44 receipts retain their original scope, not new acceptance.
- **Fresh versioned UI acceptance passed:** `ui-gates.log` finishes with actual tool exit0,
  SHA256 `f161cc1f82467e8ff273b432fa377c8bf79c116151f7be6a84b57a25985a28ef`.
  Its exit receipt and `audit-versioned-ui` verify19 exact gates:18 individually selected panel
  cases (each1pass/270 explicitly filtered cases) and one launch case (1pass/zero filtered).
  Unselected cases are not passes or ignores; these19 are separate from the complete2623.
  The first temporary wrapper requested an uninstalled `1.95.0` rustup alias, triggering
  repeated setup downloads with zero test results. Root interrupts only its own scope with
  SIGINT/exit130 and retains `ui-first-version-alias.log` plus the original wrapper. Only the
  temporary environment alias changes to installed `stable-x86_64-unknown-linux-gnu`; the
  actual compiler remains rustc1.95.0. Repository runner/assertions, its90s gate deadlines,
  private isolation and the user's default toolchain/IBus remain unchanged. This setup attempt
  is not a product-test failure or a partial test run combined with the fresh19 gates.
- The user authorizes commit/push and Linux publication only after the exact new commit passes
  all required CI jobs and its accepted four-file artifact passes independent checksums,
  complete inventories, source/version/target manifests and clean-container install/upgrade/
  removal validation. Pin an immutable annotated tag only after acceptance; use a draft,
  upload the four accepted0.9.5 files, re-download/compare actual bytes, then Alpha prerelease
  rather than latest stable. Baseline is Ubuntu24.04 amd64/glibc2.39. No old/local/unaccepted
  artifact can substitute, and no personal installation or cancelled automation is restarted.

See [0.9.5 release scope and gates](../../../releases/0.9.5.md). All batch sections below preserve
their development-time statuses and receipts rather than claiming new versioned acceptance.

## Daily bedding and bedtime preparation — 2026 10 23

This data-only batch starts from the actual956-file dirty snapshot containing the completed
kitchen work, not clean HEAD or a personal installation. The unchanged source head is
`d2b0a1a458a47054a94a2eb55afa23971da69a5e`, version0.9.4/build44. Before archive:
`/tmp/suzaku-bedding-vocabulary.c06dD2/before-source.tar`, SHA256
`9c6959fa3cfa79d163e674f65f1d0c39b08121599b875c48c1575dee0fd753f2`.

- Add six builtin English forms (`sheet`, `sheets`, `pillows`, `bedside`, `slippers`, `pajamas`)
  in the55th ordered layer, `daily_bedding`, with four contexts/eight authored sentences.
- Add eight Chinese Word readings: four phrases (“枕头放在床头／被子先叠起来／床单换好了吗／
  睡前把床铺好”) and four independent nouns (“枕头／被子／毯子／床垫”), with four contexts/eight
  authors. Existing 床单/被套/枕套 and the family pack's 床单收纳 are not counted again. The
  question uses its actual `？` boundary before the known 我/`wo` tail; do not silently replace
  it with a comma. 铺好 uses the verb `pu1`, not a new character or tone-ranking policy.
  Neighboring `bei z`/`chuang d`/`zhen t`/`tan` choices are not promised identical just because
  the old full entries and source authors remain intact.
- Add three Japanese readings for シーツ, 毛布 and パジャマ; reuse the existing 目覚まし Word.
  Four contexts/eight authors cover everyday changing, folding and locating bedding or clothes.
  `shi-tsu` keeps the existing explicit-long-mark convention; the finite aliases and partials
  are not a complete morphology or arbitrary Katakana reverse-lookup contract.
- Combined addition: six English forms,11 CJK Word readings,12 contexts and24 authored
  sentences. Current totals are EN6193/867/1698 (55layers), ZH3410/861/1720 and JA622/349/697.
  Old ranks, reading flags/order and source authors,25 recommended packs/SDK, model protocol,
  runtime conversion/ranking logic, source/pack/candidate budgets and version remain unchanged.
  This is finite input fallback, not medical advice, sleep-effect claims, alarm scheduling or
  household-device control. No commit, CI query, installation or cancelled-release restart.
- Four tests-first targets are frozen: [English](../../../../tests/daily_english/daily_bedding_english.rs)`9efaae46…`,
  [Chinese](../../../../tests/daily_chinese/daily_bedding_chinese.rs)`49ead3b2…`,
  [Japanese](../../../../tests/daily_bedding_japanese.rs)`74f3154a…` and
  [private sixteen-pack](../../../../tests/daily_bedding_packs.rs)`dbd2f5be…`.
  Actual saved-before runs record EN2pass/4missing, ZH2pass/4missing and JA2pass/4missing,
  plus private-pack0pass/1missing after `BEDDING_OLD_CONTROLS_OK:16` passes. Sixteen is the
  installed-package count, not the number of old controls. This batch has no child-filter
  correction; the kitchen harness failure remains solely in its original historical section.
  The audit directory retains each `*-before.log`, frozen copy and proposal data. The
  compiled-before library is7edc691a…, not an injected mock or an older plants baseline.
- Actual `focused-after.log` finishes with tool exit0: eight groups/46passes/zero failures,
  ignores or filters (new19, old golden8, catalog4, resource15). Its compiled-after library is
  copied only after Cargo finishes and double-hash checked as1b08f770…. All four frozen specs
  remain unchanged. The independent `final-full.log` then finishes with actual tool exit0:
  **275 unique groups including Doc-tests /2623passes /zero failures /32 original ignores /
  zero filtered**. Its SHA256 is
  `2bf69b6c5cd9b22ca927cdea99beb526efd1281ea0bbbfa9637bfa6d6d7e2d21`.
  The terminal receipt and `final-full-audit-report.json` confirm all271 previous groups'
  test-name order/status and32 ignore identities. New19 are included once, not added again
  with focused46, child output,419 replay vectors or other probes.
- Freshly compiled actual probes link saved-before7edc… and after1b08… without mock injection:
  fixed419 historical vectors (328 builtin/91 nine-Japanese-pack) have identical complete
  tuples and raw JSONL bytes. Each zero-/nine-pack Japanese catalog verifies20 full/specific
  partial author pairs on page one,15 protected `ま` pools unchanged, and the four declared
  partials' authors at3/4 for explicit6/9/12 limits. This is finite coverage, not arbitrary
  prefix stability: per catalog,42 of82 neighboring pools are exact and40 change. The only
  old text leaving these samples is the `mou` twelve-row generated tail Word, builtinも受付
  or nine-packも受け取り; the original source Words/authors are not removed. Details are in
  `actual-japanese-audit-report.json` (SHA256
  `fff26d58ef311c2225c1ad7e3ecfbc71bc119da173e618f419cf86efda02fdd4`).
- `preserve-source-report.json` independently restores50 exact whole-file maintenance changes,
  three raw appends and the new catalog wrapper/route to the956-file baseline;896 other old
  files keep exact bytes, modes and types. The25 packs/SDK, five version surfaces and four
  new frozen specs remain unchanged; no extra file is added/deleted. The temporary source
  auditor's initial incorrect macOS path lookup is retained and corrected to the two actual
  `src/macos` plist paths, not treated as a product defect or resolved by changing a guard.
  All83 Python checks (29+11+25+18),250 audit links, source-schema, formatting and diff checks
  pass. `audit-bedding-docs.py` separately preserves all kitchen/older prose,132 old evidence
  objects,49 implementations,79 cell scores/limits, axes/routes and the complete old-note suffix.
- **Final strict Clippy passes** with actual tool exit0 for this fixed source
  (`--locked --offline --all-targets --all-features -- -D warnings`, `final-clippy.log`,52.51s).
  The complete-run audit report SHA256 is
  `dd570acc35e153e5b394e0c86314e4c3ac3da5085cdeebff9e808e516385f74a`.
  Final independent formatting,83 Python guards,250 audit links, source-preservation and
  tensor/source-schema checks also pass. No new UI, native keyboard, real-model, installation
  or performance-timing acceptance is claimed. Kitchen2604/271/50.42s,
  versioned2585/UI19 and older timings remain historical; they do not supply this batch's result.
  Version0.9.4/44, the personal installation and the cancelled publication automation stay unchanged.

## Daily kitchen preparation, tableware and clearing up — 2026 10 23

This finite data-only batch starts from clean `d2b0a1a458a47054a94a2eb55afa23971da69a5e`,
0.9.4/build44, not a personal installation. The actual952-file before archive is
`/tmp/suzaku-kitchen-vocabulary.9ihquk/before-source.tar`, SHA256
`5a6e641d01a62696e993db367994372e910302fe85f5ea28968d770ef2926eb2`.

- Add eight builtin English forms (`bowls`, `spoons`, `forks`, `apron`, `cutting`, `rack`,
  `tray`, `lids`) in `daily_kitchen`, with six contexts/twelve sentences. `bowls` and `spoons`
  already exist in the optional cooking pack: new to builtin does not mean new to every
  catalog. The other six forms are absent from builtin plus its eight recommended packs.
- Add12 Chinese Word readings, six contexts/twelve authors: six practical phrases such as
  “我先把菜洗好／切好的菜放这边／吃完我来收桌子” and six independent nouns
  “菜板／锅铲／盘子／碟子／饭碗／筷架”. Existing washing-up/mealtime Words and pairs are
  controls, not new coverage. No isolated character mapping is added. `kuai ji` may gain
  筷架 beside 快捷键; protect old selectable entries without asserting arbitrary prefix-pool
  size, score or order equality.
- Add five Japanese readings for スプーン, フライ返し, 穴あきお玉, エプロン and 水切りかご;
  reuse the existing 箸 Word and add six contexts/twelve authors. `supu-n` uses the converter's
  explicit long mark; `supuun` is not a new alias. Mock proposal feasibility is not after-data
  acceptance. Default-twelve page-one tests do not expand the existing explicit-six `hash`
  boundary, which retains one author and raw input.
- Combined addition: eight English forms,17 CJK readings,18 contexts and36 authored sentences;
  current totals after all three resource appends are
  EN6187/863/1690 (54layers), ZH3402/857/1712, JA619/345/689. Old entry flags/order, English
  ranks,25 recommended packs/SDK, model protocol, conversion/ranking logic and all budgets stay
  fixed. These are everyday input expressions, not recipes, health advice, appliance control
  or an open-ended model substitute. No commit, CI query, installation, version change or
  restart of the cancelled publication automation is authorized by this vocabulary work.
- Freeze the new [English](../../../../tests/daily_english/daily_kitchen_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_kitchen_chinese.rs), [Japanese](../../../../tests/daily_kitchen_japanese.rs) and
  [private sixteen-pack](../../../../tests/daily_kitchen_packs.rs) targets before data. Actual saved-before
  library runs record EN1pass/5missing (`english-before.log`), ZH2pass/4missing
  (`chinese-before.log`) and JA2pass/4missing (`japanese-before.log`). The private-pack harness
  first selects a stale child-test name; its `running 1 test` guard catches the empty run.
  Keep `frozen-packs-first-wrong-filter.rs` (`a47ae037…`) and
  `packs-before-first-wrong-filter.log`; correct only that filter name, freeze `125e9943…`,
  then run the actual child. Its old controls in the sixteen-pack catalog pass
  (`KITCHEN_OLD_CONTROLS_OK:16`) before the expected new-Word failure (`packs-before.log`,0/1).
  Sixteen is the installed-package count, not a count of old controls.
- The language fixtures are frozen as EN`bc4a381f…`, ZH`4fcabb8c…`, JA`3f4afb2c…`.
  Preserve the full before logs, fixtures and raw inverses in the same audit directory. New
  complete/near-complete forms, adopted known tails, raw commit/undo, horizontal gaps, protected
  tokens, seven line boundaries and pending/missing/error/timeout/empty model pools are finite
  assertions, not a promise of every shorter prefix or real-model quality.
- Actual `focused-after.log` finishes with tool exit0: eight top-level groups,46passes,
  zero failures/ignores/filters (new19, old golden8, catalog4 and resource15 checks). All four
  new fixtures retain their frozen bytes. The independent `final-full.log` then finishes with
  tool exit0: **271 unique groups including Doc-tests /2604passes /zero failures /32 original
  ignores /zero filtered**. Its SHA256 is
  `494fd83077b5a6af2b94a303bf1bfd24136de2144993da2ff7599127184ef5f2`.
  The exit receipt and independent `audit-final-full` confirm all267 old groups' test names,
  order/status and ignore identities. New19 are included once, not added again with focused46,
  captured children,419 replay vectors or other probes.
- Fresh probes link the real saved-before0547… and compiled-after7edc… libraries, without mock
  injection: all419 fixed vectors (328 builtin and91 nine-Japanese-pack) retain complete
  candidate tuples and raw JSONL bytes. The separate actual Japanese audit verifies30 full or
  specifically near-complete page-one author pairs per zero-/nine-pack catalog and15 protected
  `ま` pools; explicit-six `hash` keeps `[4,None]`, the other five declared partials `[3,4]`.
  These are finite checks, not blanket prefix stability. In the nine-pack short `fur` pool,
  フライパン stays selectable but its two older authored candidates leave the pool after new
  vocabulary. That pool has11 rows, so this is not final twelve-row truncation or deletion of
  source authors. See `actual-japanese-audit-report.json` for full neighboring tuples and scope.
- Preservation verifies48 exact whole-file maintenance inverses (18 shared/30 English), the
  catalog's appended inverse wrapper/route, all three raw resource appends and894 other old
  files byte-for-byte. `audit-kitchen-docs.py` separately restores five prose/diagram files
  exactly and checks131 old evidence objects,49 implementation slices,79 cell scores/limits,
  all axes/routes and the complete previous snapshot-note suffix. Source-schema and250 audit
  links pass. Strict locked/offline/all-target/all-feature Clippy with `-D warnings` finishes
  with actual tool exit0 (`final-clippy.log`,50.42s). The independent full audit is retained as
  `final-full-audit-report.json`, SHA256
  `2ce001c21c4f7c735ba2a981fe55277200ef1f166baf294d83d0bcbffe02d0c5`.
  No new UI, native-keyboard, real-model, installation or performance-timing acceptance is
  claimed. The32 ignored identities are the unchanged original set, not an enlarged skip list.
  The older versioned2585, UI19, Clippy51.90s and timings remain historical, not this batch's
  acceptance. No installation, commit or cancelled release automation is performed.

## 0.9.4 source preparation — 2026 10 20

This candidate includes the five dressing, room-comfort, stationery, reading and plants batches
after released `6edfa3e` / 0.9.3. Compared with that release: **28 English forms, 60 Chinese
and 22 Japanese Word readings, 90 contexts and 180 trilingual authored sentences**. Current
totals are EN6,179/857/1,678 (53 layers), ZH3,390/851/1,700 and JA614/339/677.
The narrow Japanese nasal-progress/short-parent repairs and the per-source versus merged-catalog
layer correction are included; default candidates, model contracts,25 packs and SDK are not expanded.

- Freeze the actual prepared working tree before changing versions, not clean HEAD:
  `/tmp/suzaku-release-0.9.4.JQ2f91/before-version.tar`, SHA256
  `9002c03d4db2f099d5dc72a26e28566368b8c0f8f2e98c243b05cc6b47570b5f`.
  Five metadata files synchronize application version0.9.4/build44. Dependency versions,
  vocabulary, tests, prior evidence and runtime code must remain byte-identical to this snapshot.
- **Versioned local acceptance passed; remote acceptance pending:** the independent complete
  locked/offline/all-feature run finishes with tool exit0: **2585pass /zero failures /32 original
  ignores /267 unique groups including Doc-tests /zero filtered**. Its log is
  `/tmp/suzaku-release-0.9.4.JQ2f91/full-regression.log`, SHA256
  `33ea888ce546a622936f0b548233280a578fe5e67bcfa8182c9b050f8b505725`.
  Resumed on2026-10-23, the original process exit and all267 test-name/status rosters plus32 ignore
  identities were independently confirmed, not restarted or inferred from a partial tail.
  Separate strict all-target/all-feature Clippy with `-D warnings` passes with tool exit0/51.90s;
  all19 exact private Xvfb/D-Bus/XDG UI gates pass with tool exit0. Formatting,83 Python guards,
  250 audit links, five version surfaces and source-schema checks pass. Preservation verifies
  all951 prior file types/modes, five metadata files/eight exact operands,939 other immutable
  files and all257 Rust fixtures unchanged; only seven documentation paths and one new release
  note are allowed. The preceding plants2585/32 and Clippy51.34s remain pre-version history.
  No focused, UI, child or earlier-run results are added to the complete2585 total.
- User authorizes committing/pushing this version and automatically publishing Linux assets only
  after this exact commit passes all eight required CI jobs and its accepted four-file artifact
  passes independent validation. No local result or older run can replace that gate. Use a pinned
  annotated tag, draft-first upload and downloaded-byte verification, then Alpha prerelease/not latest.
  Until those steps finish, 0.9.4 is not a published download or installation receipt.
  The personal installation, input-method services and configuration are unchanged.

See [0.9.4 release scope and acceptance gates](../../../releases/0.9.4.md).
All batch sections below retain their original development-time statuses and evidence.

## Daily plants and balcony dialogue — 2026 10 20

The initial finite data-only append follows the actual dirty reading snapshot, not clean HEAD
or an installation; a subsequent narrowly bounded Japanese retention repair is recorded below.
Baseline archive `/tmp/suzaku-plant-vocabulary.eGfXnF/before-source.tar` contains
946 regular files, SHA256 `ef8eb346e21755292bb2d1c34b4522ae673183d597bc65431872b1bfca944435`.
Version/build remains **0.9.3/43**; published0.9.3 assets and the personal installation are unchanged.

- English adds **eight builtin forms** (plant/soil/leaf/flower/flowers/pots/watering/watered),
  plus `daily_plants` with six contexts/twelve authored sentences. Existing plants/leaves/pot,
  garden/balcony/sunlight and the earlier `could you water` authors are not new discoveries.
  Chinese adds **12 Word readings**: 这盆花先放窗边、花盆底下有点水、这片叶子掉下来了、
  帮我拿一下喷壶、阳台的花我来浇、先别挪这个花盆, each with two authors, plus 植物、花盆、盆栽、
  叶子、喷壶、窗台. Japanese adds **five Word readings** (植木鉢/葉っぱ/水やり/じょうろ/窓辺),
  reusing existing 植物 for six contexts/twelve authors. Combined growth: **eight English forms,
  17 CJK readings,18 contexts,36 authored sentences**. Totals: **EN6,179/857/1,678 (53layers)**,
  **ZH3,390/851/1,700**, **JA614/339/677**.
- Existing 浇水/给花浇水 and their authored pairs, 阳台/托盘/晒太阳/晾在阳台上 remain prior coverage,
  not duplicate readings. All old English first-seen ranks, reading flags/order and authored source
  records remain. This does not promise identical short-root candidate pools, primary rows or weights:
  new compound Words still compete under the existing bounded completion rules.
  The data append itself changes no decoder/ranking/model/host/schema. The later candidate repair
  is limited as described below; no third-party corpus,25 pack JSON/SDK change, new pack/work/
  candidate budget or runtime route is introduced. The authored examples are everyday
  observations and requests, not plant-care science, recommendations, diagnosis, sensors or water controls.
- Freeze [English](../../../../tests/daily_english/daily_plants_english.rs), [Chinese](../../../../tests/daily_chinese/daily_plants_chinese.rs),
  [Japanese, including isolated nine-pack checks](../../../../tests/daily_plants_japanese.rs) and
  [English/Chinese private packs](../../../../tests/daily_plants_packs.rs) before the append.
  Actual saved-before logs record **EN1pass/5missing, ZH2pass/4missing, JA2pass/4missing,
  packs0pass/1missing**. The private sixteen-pack catalog emits its old-controls success marker
  before failing the new-content assertion; sixteen is the number of installed packs, not controls.
  These are four targets with **19 checks**, not separate counts for Japanese child catalogs or
  captured private-pack subprocess output. Proposal probes do not substitute for those real runs.
- The Chinese fixture fixes all3,378 old readings/flags,845 contexts/1,688 authors and raw bytes,
  then tests the exact twelve-Word/six-context append, full/spaced/joined/case/tone-tolerant forms,
  six declared near-completions, both authors in the default first page, literal input,
  horizontal gaps, long Unicode prefixes, adoption of comma+wo/我, reseeding, one commit/undo,
  seven line boundaries and complete local pools under synthetic missing/error/timeout/empty providers.
  Japanese canonical text retains existing raw handling; explicitly smaller pools retain prior
  pagination rather than introducing a universal dual-author guarantee. No arbitrary-prefix,
  general-language, new UI/native/model-performance or installation acceptance is implied.
- The first actual eight-target `after-focused.log` finishes with tool exit0 and **46pass /zero failures**:
  all19 new checks, both unchanged four-golden targets (8), catalog4 and lexicon-resources15.
  All four new fixtures keep their original frozen bytes; no new oracle correction is needed.
  Earlier replay reported419/419 complete old tuples with both comparisons exit0. Its use as
  current repair acceptance is withdrawn: library copying raced compilation and captured a stale
  library. Early probe output is diagnostic, not final-source proof; repeat only after the final
  focused run and a hash-matched library capture. No new reading projection or old golden rewrite
  is introduced. Default twelve-row Japanese cases keep both authors on page one; at an
  explicit six rows, `uekibach` in both catalogs and `madob` with nine packs retain only the
  first author under prior pagination boundaries, not a new capacity or algorithm repair.
  The separate adjacent sample is **16/42 exact,26 changed** (16EN/13ZH/13JA inputs). No old
  English/Chinese text disappears in that sample, but kinds, primaries and scores can change.
  Japanese `ueki` loses three low-tail generated Words (上共有/上休日/上金曜) from its twelve-row
  pool; 上昨日/上休憩 move to page two and 上希望 changes89→54.5. `uekibachi` replaces the old
  decomposed 上きばち primary with the new exact 植木鉢. The old `mizu`/`mado` authored sentences
  remain with scores lower by0.5 and unchanged first-page positions. Source records remain intact;
  this is not blanket old-candidate/score/page preservation. `compare-replays.py`,
  `replay-comparison.json` and `replay-audit.txt` in the task directory retain the finite before/after
  diagnostics. They do not establish unchanged final-repair pools; final isolated builtin/nine-pack
  replay must bind to the completed build, not a mock proposal or a raced library copy.
- Separate strict `cargo clippy --locked --offline --all-targets --all-features -- -D warnings`
  finishes with tool exit0 in **50.26s** (`clippy.log`); all four original new-test freezes remain
  unchanged. This initial data-only snapshot's source digest is
  `d47ad941e740048af63208277b149c944c7de1c61f5c54ad8c9f2ccbb3c814c5`, not acceptance of a later repair.
  Formatting returns tool exit0;83 Python guards (29tensor+11shipping+25partition+18CIgraph),
  250 audit links, diff and source-schema checks pass. Independent preservation checks the actual
  946-file snapshot:50 exact inverse paths,890 byte-identical files, six documentation exceptions
  and four unchanged new-test freezes.
- **Initial data-only complete run — failed:** tool exit101:
  **266 top-level groups /2578pass /2fail /32 original ignores /zero filtered**. Preserve
  `first-full-data-only-failed.log`, SHA256
  `b06f777fb6c7d485ec7f07fdd4a0a2a4402817350d7ba033af2d751deae44b44`.
  The family child0/1 is captured by its parent and is not an extra failure count.
  One failure is the `daily_messaging_compatibility` Japanese `mad` full-pool hash guard.
  Its after pool has ten rows, adding 窓辺 and two authored sentences; the old 窓口 pair remains
  at first-page indices4/5 with scores lower by0.5. The new strict ten-row `mad` guard verifies
  the full enrichment before removing just three new rows and restoring two old scores for the
  unchanged historical hash; its first focused check passes. No old hash, renraku handling or
  runtime rule is rewritten for that expected data expansion. Retain the original failure.
  The second, `family_pack_japanese`, actually uses family+rail
  packs and seed `ま`; a separate family-only control also reproduces it. The earlier shorthand
  “family-only” was not the fixture's exact catalog. It loses the old selectable second-page
  basic Word 窓 from its twelve-row pool
  after adding 窓辺. That is a genuine reachability defect requiring a runtime repair, not an
  acceptable data-only hash projection; the old family assertion remains unchanged.
- **Narrow repair — current source:** the new
  [spare-parent target](../../../../tests/japanese_spare_parent_words.rs) three checks are frozen c866…:
  actual old-before3pass/0fail versus data-only2pass/1fail. A generic runtime repair and two
  synthetic checks have been implemented. Only the
  last Local/Word produced by the current Japanese spare-fill pass, at index6 or later, may yield
  only when `limit == PAGE_SIZE * 2` and that default twelve-row pool is full. Limits0–11 and
  above12 follow the old behavior. The replacement is one unique two-Kana parent whose reading
  and written form are both
  real prefixes of that existing compound. Only that row's text/label changes; every earlier row,
  primary, page-one choice, raw anchor and the slot's kind/source/score stay fixed. This is not
  a hard-coded `ま`/窓 exception or a wider quota. Two synthetic source-helper checks independently
  pass2/2 with612 other tests explicitly filtered, not a complete library run. The old messaging
  guard instead adds one strict `mad` ten-row inverse, preserving its old hash, renraku handling
  and all other bytes. At that stage both runtime leaves, source digest, strict lint and complete
  regression required fresh acceptance; the final narrow-source checks are recorded below.
  The initial d47/50.26s remains historical, not that later result.
- **First wide-limit repair — failed:** `first-wide-limit-failed.log` records **53pass/1fail**:
  the old family and `mad` cases pass,
  but the unchanged c866… limit-nine negative unexpectedly replaces 窓口 with 窓. Keep that failure;
  the guard is now narrowed to exactly the default twelve-row limit instead of changing that
  frozen smaller-quota assertion.
- **Final narrow-source validation:** the independent corrected focused run finishes with tool
  exit0, **11 groups /54pass /zero failures, ignores or filters**. Separate strict all-target/
  all-feature Clippy with `-D warnings` finishes with tool exit0 in **51.34s**. Current source
  digest is `924b3682c5aded8321dbe3d27c4551b242771b1bdaff9b061c5c5aca1b91859f`.
  After the corrected focused Cargo run completed, the saved library was captured and hash-matched as
  `7812db868b4fda678a0509f6ed777f20f426e95844775688998de6da2cd9ec30`.
  One frozen probe source is freshly linked to both actual before and final libraries;
  `final-replay-audit-report.json` verifies the newly generated328/91 streams against each other
  and the original before files, with every comparison exit0:419/419 complete old pools match.
  The stale f83e… copy and earlier replay are not counted as final evidence.
  Independent family/family+rail probes each compare75 rows, with73 identical to data-only:
  only `ま` at default12, offline and engine, replaces final 窓辺 with the old 窓; the earlier
  eleven rows and other tested spellings/limits remain identical. Final plants builtin/nine-pack
  probes each retain all67 data-only rows, including six partials/default12 dual authors and
  the old explicit-six boundaries (`final-narrow-probe-report.json`). Separate explicit offline
  limits13/18/24/256 retain all40 tested tuples/JSONL bytes (`large-quota-audit-report.json`):
  the internal offline API already allows larger lists, not a newly imposed universal twelve-row cap.
  These probes are not extra tests. Final formatting/diff,83 Python guards (29+11+25+18),250 audit
  links and source-schema checks pass; the separate native-core source/dispatch guard passes9
  and is not added to83 or counted as real native-input acceptance.
- **Final complete acceptance — passed:** the independent fixed-source `full-fixed-regression.log`
  finishes with tool exit0: **267 unique groups including Doc-tests /2585pass /zero failures
  /32 original explicit ignores /zero filtered**, SHA256
  `d14530143887a36268c6ac4a71fe8038e1467fbc5d9e8b9050ed24661580141c`.
  Strict independent audit matches every old262 group/test/status roster and all32 ignore identities
  (`full-results-report.json`). New22 integration checks plus two source checks are included once;
  do not add focused54, helper subset2, captured children or either failed run. Both old failed
  targets, parent3, terminal-n7, release-tail8 and both four-golden targets pass. Post-full library
  SHA still matches saved7812db… exactly. Final hash-bound adjacent42 also matches data-only42/42;
  the disclosed16/42 exact/26 changes versus original before remain. The fixed419 corpus does not
  cover family `ま` or messaging `mad`, so their separate guards/probes are not replaced by419.
  Final preservation reports53 exact inverses,887 other files byte-identical, six documentation
  exceptions and five unchanged frozen targets. This is not new UI/native/real-model, latency or
  installation acceptance.
  Do not borrow reading2561/50.58s,
  earlier UI/native/model checks or warm timings. Only add `E-daily-plants`, five references on
  existing F16–F20 and seven implementation test-index entries (EN2/ZH2/JA2/mix1). All130 old evidence objects,
  the entire old snapshot-note suffix, maturity scores, axes, limits and runtime routes stay fixed.

## Daily reading, pages and bookmarks — 2026 10 20

This finite data-only append follows the actual dirty stationery snapshot, not clean HEAD or
an installation. Baseline archive `/tmp/suzaku-reading-vocabulary.DDsjWp/before-source.tar`
contains941 regular files, SHA256 `3c9d8b5c69059d3affcc0739d82c15765bcdb9dac1c9a9fc6ca0f99c7e064be5`.
Version/build remains **0.9.3/43**; published0.9.3 assets and the personal installation are unchanged.

- English adds **four forms** (bookmark/pages/paperback/hardcover) and a `daily_reading` layer
  with six contexts/twelve authored sentences. `bookmark` already exists in `en-internet` and is
  new only to builtin; pages/paperback/hardcover are new across builtin plus eight English packs,
  while builtin bookmarked/bookmarking/bookmarks predate this batch. Chinese adds **12 Word readings**: six phrases
  我读到这一页了、书签夹在这页、这页还没看完、先翻到下一页、这段我再读一遍、这本书先别收起来,
  each with two authors, plus 书签、书页、翻页、章节、读书、看书. Japanese adds **four readings**
  栞、表紙、本棚、読みかけ and six contexts/twelve authors, reusing the existing 既読/未読 Words.
  Combined growth: **four English forms,16 CJK readings,18 contexts,36 authored sentences**.
  Totals: **EN6,171/851/1,666 (52layers)**, **ZH3,378/845/1,688**, **JA609/333/665**.
- Existing 阅读/目录/页码/书、借书/还书/借书证 and 归还/续借图书 authors, browser 书签栏,
  and optional study-pack expressions are prior coverage, not discoveries of this batch.
  Explicit dictionary Words do not mean the same characters were previously impossible to enter.
  All old reading flags/order and English first-seen ranks remain; bounded completion competition
  can change short-root choices. No decoder, ranking, model protocol, data schema,25 pack JSONs/SDK,
  installed-pack/work/candidate budget or runtime route changes. These suggestions do not retrieve
  book text, save a bookmark, track reading progress or operate files.
- Freeze [English](../../../../tests/daily_english/daily_reading_english.rs), [Chinese](../../../../tests/daily_chinese/daily_reading_chinese.rs),
  [Japanese, including isolated nine-pack checks](../../../../tests/daily_reading_japanese.rs) and
  [English/Chinese private packs](../../../../tests/daily_reading_packs.rs) before the append.
  Saved-before runs record **EN1pass/5missing, ZH2pass/4missing, JA2pass/4missing,
  packs0pass/1missing**;
  old controls in the sixteen-pack catalog pass before its new-content marker. The initial pack-test
  preflight had a Rust borrowed-value move error; preserve its compile log and correct only
  iteration to `.iter().cloned()` before freezing61aea… and running the actual before test.
  A compile preflight is not a runtime result. Preserve the initial Japanese e8e67… fixture and
  its real2pass/4missing log: `hondan` converts to ほんだん, not the alias ほんだな, but can already
  offer 本棚 through normal prefix completion. Change only that new no-author negative to
  `hondax`, and explicitly protect `hondan` conversion and ordinary completion as positive controls.
  The final f75e1fe5… fixture again records actual before2/4; its six after checks are included
  in the focused result below. Mock proposal probes are feasibility evidence, not runtime passes.
- The Chinese fixture preserves all3,366 old readings/flags,839 contexts/1,676 authors and raw JSON
  bytes; it exercises twelve full Words, four spelling forms plus tolerant tone digits, six bounded
  near-completions, dual authors, exact raw submission, adoption/reseed/undo, horizontal gaps,
  long Unicode prefixes, seven line boundaries and entire pools during synthetic model failure.
  This is not arbitrary short-prefix coverage or tone-aware ranking. Raw appends and count-only
  maintenance are reversible; the catalog prepends this batch's exact inverse to the unchanged
  earlier projection chain. Do not refresh old goldens to conceal data-driven differences.
- The actual six-target focused run passes **38 checks /zero failures**, including all19 checks
  in the four new targets once. Saved-library replay retains **412/419 complete old pools**
  (321/328 builtin and91/91 nine-pack Japanese); seven Chinese short-root “这本…” pools are
  enriched by the new 这本书先别收起来 Word and its two authored sentences. This is not419/419
  identity. Before any new projection, the two unchanged old four-golden targets record
  **6pass/2fail** after data, while both saved-before targets pass4/4. Preserve that failure log
  (`old-replay-after-before-projection.log`). The frozen cca9… test-side historical projection
  asserts the seven complete new pools first, then inverts only their explicit changes; its
  five-field before45/after56 row sets are fixed. Both old targets independently pass **8/8**
  with tool exit0 (`old-replay-after-exact-projection.log`). The old goldens/corpus/projection
  chain and runtime/data/budgets remain unchanged; the earlier6/2 failure is not erased.
  The unchanged upstream take4 replaces old ambiguous branches, not a final twelve-slot overflow:
  这备份, 这本地模型, 这本设置 and 这本水果 lose six Word occurrences in these samples, and two seeds
  lose four prefix-assembled 这本地模型 sentence rows. Retained 输入法 pairs have scores lower
  by1.5, moving four old first-page rows to page two; both `zhe ben` spellings each lose one old
  first-page sentence. Original author
  source records remain untouched; this does not guarantee all old generated choices stay reachable.
  Primaries also change for `zhe be`, `zhe ben s` and `zhe ben sh`; these are not merely tail appends.
  `reading-replay-projection-report.json` and `reading-replay-audit.txt` retain all seven pools
  and the original reading/context provenance in the task directory.
  Adjacent probes retain **24/34 complete pools** (EN12/ZH11/JA11), with ten actual enrichments;
  a separate five English leisure/notebook controls remain5/5 identical. These probes add no passes.
  Neither replay failures/retries, the independent8/8 nor focused38 are added to the eventual
  complete-run total.
- The fixed-source independent complete all-features `full-regression.log` finishes with tool exit0:
  **2561pass /zero failures /32 original explicit ignores**, **262 unique top-level groups including
  Doc-tests**, zero filtered. All19 checks in the four new targets are already included once;
  do not add focused38, the independent golden8, before runs or captured child results again.
  The independent log audit matches all258 old group/test/status rosters and all32 ignore identities
  against stationery, not merely their counts (`full-results-report.json`). Formatting,83 Python
  guards,250 audit links, source-digest/schema checks and post-full preservation have passed for
  this snapshot. Separate strict `cargo clippy --locked --offline --all-targets --all-features -- -D warnings`
  finishes with tool exit0 in **50.58s** (`clippy.log`); `cargo fmt` also returns tool exit0.
  HEAD remains6edfa3e; source digest is `edb7e4fccdd251a0b7443e685b412eb2ee9e7220d5fbabeaeac8d2b50b820a51`.
  These are not new UI/native/real-model/installation or latency acceptance; do not borrow
  stationery49.91s, room2518, earlier UI/model checks or warm timings for this batch.
  Add only `E-daily-reading`, four references on existing F16–F19 and six language test-index
  entries; all129 old evidence objects, maturity scores, limits and graph routes remain unchanged.
  The five unique test files are four targets and the shared
  [exact replay projection](../../../../tests/support/daily_reading_replay.rs), not five new test targets.

## Daily stationery and writing — 2026 10 20

This finite data-only append follows the actual dirty room-comfort snapshot, not clean HEAD or
an installation. Baseline archive `/tmp/suzaku-stationery-vocabulary.oJWaWb/before-source.tar`
contains936 regular files, SHA256 `c3e3377fbb51df1a65ac0cb7db7c546c16049b50cc26e26684f4aee7c48cc1f9`.
Version/build stays **0.9.3/43**; the published0.9.3 assets and personal installation are unchanged.

- English appends `daily_stationery`: **eight forms** (pen/pens/pencil/pencils/eraser/ruler/sticky/ink),
  six next-word contexts and twelve authored sentences. Chinese appends **12 Word readings**:
  铅笔有点钝了、这个字写错了、帮我画一条线、先拿张草稿纸、笔帽记得盖好、这几张纸订一下,
  each with two authored sentences, plus 铅笔、尺子、胶带、便签、草稿纸、圆珠笔. Japanese appends
  **four Word readings** (付箋、定規、筆箱、ホチキス), reusing existing 鉛筆/消しゴム for six
  contexts/twelve continuations. Total growth: **eight English forms,16 CJK readings,18 contexts,
  36 trilingual authored sentences**. Totals: **EN6,167/845/1,654 (51layers)**,
  **ZH3,366/839/1,676**, **JA605/327/653** (forms/readings, contexts, sentences).
- Existing 笔帽/橡皮/签字笔/订书机/便利贴/纸张/封箱胶带 and 借支笔 authors were already present;
  existing Japanese pencil/eraser readings are not duplicated. Old6,159 English first-seen ranks,
  reading flags/order and earlier authors remain. New explicit Words are not proof that these
  characters could not previously be entered, or that every short-prefix candidate pool stays identical.
  This batch changes no decoder/ranking/model/host behavior, data schema,25 pack JSONs/SDK,
  installed-pack/work/candidate budgets, or runtime routes. It does not recognize handwriting,
  write notes, edit files or operate stationery.
- Freeze [English](../../../../tests/daily_english/daily_stationery_english.rs), [Chinese](../../../../tests/daily_chinese/daily_stationery_chinese.rs),
  [Japanese](../../../../tests/daily_stationery_japanese.rs), [old-entry compatibility](../../../../tests/daily_compatibility/daily_stationery_compatibility.rs)
  and [private pack collections](../../../../tests/daily_stationery_packs.rs) before the append.
  Real before: **EN1pass/5missing, ZH2pass/4missing, JA2pass/4missing, compatibility4/4pass,
  packs0pass/2missing**. Pack old controls are checked before the new-content marker fails.
  The initial English9cc… fixture used `beside`, present only in an optional pack, as if it were
  builtin. Preserve that fixture and before log; approve only the synonymous `next to` data/fixture
  correction, freeze faf1… and rerun actual before with the same1pass/5missing. Do not call this
  a decoder failure or use pack-enabled vocabulary to assert builtin membership.
- First actual five-target after run: **23pass/1fail**, retained rather than reported as first-run
  all-green. The English adoption oracle incorrectly assumes a space after full tail `out`, while
  the fixed authored data continues `out, so…`. Correct only the new fixture's per-row following
  separator (row2 `", "`, other rows `" "`), and compare the exact full tail plus that separator.
  Partial`ou`/full`out`, the entire comma-containing author, adoption, commit and undo remain
  required. Preserve faf1… and `after-focused` failure evidence; freeze the punctuation-corrected
  fixture `2e6e976ca4fe83e8bd248851ded2c329cbaab050ba6cec980fddd724176d06a3`, rerun the
  saved-before library and obtain the same1pass/5missing. Data and old assertions do not change;
  the other23 after checks pass with their existing frozen specifications. This is a test-oracle
  precondition correction, not a product candidate or punctuation fix.
- The punctuation-corrected English target independently passes **6/6**,0ignored/0filtered,
  exit0 against the saved after library (`english-after-punctuation-final.log`); the same frozen
  target still produces1pass/5missing and exit101 against before. This is not a new single-command
  24/24 focused result and is not combined with the preserved23/1 run into a full result.
  Actual fixed replay samples keep **419/419 complete old pools identical** (328builtin+91nine-JA);
  the58 adjacent samples have **31exact and27 vocabulary enrichments**. This does not imply
  preservation of every short-root generated branch or score; the bounded replacements are explicit below.
- Known adjacent replacements are explicit: at `zhe ji`, the new fourth whole-word completion
  displaces old generated Word 这继续 and its two prefix-assembled Sentences (75.5/75). At
  `xian na`, it displaces old Word 先闹钟 and its two prefix-assembled Sentences (79/78.5), the
  first previously at first-page index5. The authored source records were not deleted or edited;
  the unchanged decoder take4 now selects a new dictionary completion upstream, not a final
  twelve-slot truncation, so that old branch no longer generates its previous rows. Not all old
  generated sentences, old first-page choices or low Word alternatives remain reachable.
  Do not change old assertions or the algorithm
  to conceal these data-driven differences; any actual old fixed assertion failure requires investigation.
  Separately, saved-library probes keep six full pools6/6 tuple-identical: `ji xu`, `nao zhong`,
  `继续`, `闹钟`, `zhe ji xu`, `xian nao zhong` (`legacy-author-before/after.jsonl`). The normal
  继续 authors remain first-page4/5, 闹钟1/2, and canonical text authors1/2; these preserved data/full
  entries do not make the two displaced short-root combinations reachable again. Probes add no test passes.
- The Chinese suite freezes all3,354 old readings/flags,833 contexts/1,664 authors and exact old raw
  bytes, then tests full/spaced/joined/case/tone forms, six finite near-completions, Word/dual-author
  reachability, raw text, horizontal gaps, long Unicode context, adoption/reseed/commit/undo,
  seven line boundaries and complete pools during synthetic missing/error/timeout/empty prediction.
  These are bounded examples, not arbitrary-prefix or general-language acceptance.
  Raw appends are reversible; count-only maintenance preserves all old windows/goldens and the
  catalog projects this exact append before the unchanged room and older raw-byte inverses.
- After fixing the final five new targets, the independent complete all-features
  `full-regression.log` finishes with tool exit0: **2542pass /0fail /32 existing explicit ignores**,
  **258 unique top-level groups including Doc-tests**, zero filtered. All24 new tests are already
  included, once; this is not the earlier23/1 plus corrected English6 or captured child output.
  It follows the final2e6e… English specification and the unchanged other four frozen fixtures.
  The preceding room2518/253 result remains a separate historical run, not part of this total.
  Independent log audit also matches all253 old groups and every named old test/status against
  that prior run; the identities of all32 old ignores stay unchanged, not merely their count.
  Separate strict `cargo clippy --locked --offline --all-targets --all-features -- -D warnings`
  finishes with tool exit0 in **49.91s** (`clippy.log`); final `cargo fmt` also returns tool exit0.
  Current source digest/schema,83 Python guards
  (29tensor+11shipping+25partition+18CIgraph),250 audit links and diff checks have passed.
  Do not borrow the room2518/32, prior UI19, warm timings or
  published-source checks. Detailed before/freeze/raw-maintenance evidence stays in the task
  directory above; no new UI/native/real-model/performance/release/installation claim.
  Add only `E-daily-stationery`, references on existing F16–F19 and nine test-index entries on
  the three language implementations. All128 old evidence objects, maturity scores and graph routes stay fixed.

## Daily room comfort and terminal-nasal completion — 2026 10 20

This uncommitted batch follows the actual dirty dressing snapshot, not clean HEAD or a released
installation. Version/build stays **0.9.3/43**; published0.9.3 and its accepted assets are unchanged.
The task archive is `/tmp/suzaku-room-vocabulary.c9qj2R/before-source.tar`, **928 regular files**,
SHA256 `ab91737d6bc77c97b9457f9605b9c28bfbfd367fe3dab1094347fa60363943cd`.

- Append `daily_room_comfort`: **eight English forms**, six next-word contexts and twelve authored
  sentences. New forms are curtains/lamp/lamps/fan/fans/sunlight/lighting/stuffy; old6,151 forms and
  their first-occurrence ranks remain. Contexts cover curtains, glare, room air, warmth/coolness,
  available light and lighting near a chair.
- Append **12 Chinese Word readings**, six contexts/twelve sentences: 房间有点闷、开窗通通风、
  把窗帘拉开、灯光有点刺眼、风扇调小一点、空调温度调高一点, plus 光线、通风、台灯、风扇、
  空调、温度. The compound uses tiao for 调; no isolated 把/里/那 or decoder rule is added.
  Existing 房间/窗帘/窗户, 窗户关不上, 屏幕太亮了, 有点冷/有点热 and their authors remain controls:
  the ability to type opening/closing windows or adjusting brightness is not newly invented here.
- Append **five Japanese Word readings**: 照明、カーテン、風通し、室温、エアコン; reuse existing 換気扇
  for six contexts/twelve continuations. Full and explicitly bounded partial spellings use existing
  Romaji/Kana conversion; canonical text remains raw when it already equals the input.
- Current totals: **EN6,159 forms /839 contexts /1,642 sentences (50layers)**;
  **ZH3,354 readings /833 contexts /1,664 sentences**; **JA601 /321 /641**.
  Combined growth is **eight English forms,17 CJK Word readings,18 contexts,36 authored sentences**.
  These are finite input expressions, not ventilation/temperature advice, environmental sensing,
  lighting/HVAC/window controls or automatic messages. Data/schema,25recommended packs/SDK,
  16-installed-pack limit, model protocol and existing6/12/256 budgets are unchanged.
- Freeze five new fixtures before data: [English](../../../../tests/daily_english/daily_room_comfort_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_room_comfort_chinese.rs), [Japanese](../../../../tests/daily_japanese/daily_room_comfort_japanese.rs),
  [old-entry compatibility](../../../../tests/daily_compatibility/daily_room_comfort_compatibility.rs) and
  [private nine-JA/sixteen-EN+ZH packs](../../../../tests/daily_room_comfort_packs.rs).
  Actual before results: EN1pass/5missing, ZH2pass/4missing, JA2pass/4missing;
  compatibility4/4pass, packs0/2missing. First data-after run has **23pass/1fail**, not all green.
  Preserve `after-first-slot-failed.log`: `kankise` converts to 換気せ and offers 換気扇, but the
  second author is index8. Do not alter the frozen Word/author/page-one/commit/undo assertions.
- The independent terminal-nasal proof starts with frozen [three integration
  tests](../../../../tests/japanese_nasal_completion_slots.rs) at0pass/3fail and three mix units at1pass/2fail.
  The first broader proof fixes `kankise` and also moves old private-nine-JA `seirike` → 整理券
  authors onto page one. `after-repair-focused.log` passes24 room tests, then stops at the old
  private golden; the whole command is not all-green. The provisional 整理券 positive test has
  its own0/1 red and1/0 green, but that test and its order inverse are later withdrawn from the
  repository. Preserve all broad-proof source, fixture and logs under the task directory above;
  its417/419 replay result is experimental history, not the final narrow result.
- The first independent complete run is retained as `full-broad-nasal-failed.log`:
  **2509pass /2fail /32existing explicit ignores**, **252 unique top-level groups**.
  One old transit test deliberately keeps the second `joushake` → 乗車券 author on page two;
  the broader proof incorrectly brings it forward. The second failure is the unchanged offline-pack
  transaction test: builtin English now has50 layers, and merged catalogs incorrectly reuse the
  single-source64-layer ceiling, rejecting valid installed packs. Never relax either old assertion.
  That run includes the withdrawn one-case positive test and is not the final target set.
- Narrow the nasal proof to a known stem which already has its own two distinct, strict authored
  continuations. Keep the existing whole-reading/actual-conversion/unique-missing-final-ん proof,
  Local Word/dual Sentence verification and competitive model/preference policy; older root,
  progress and vowel helpers remain separate. The four frozen [stem-boundary
  tests](../../../../tests/japanese_nasal_stem_boundaries.rs) record data-only2pass/2fail and broader-proof
  2pass/2fail before the narrow repair. Old `joushake` and `seirike` twelve-row pools and six-slot
  behavior now remain exact; existing-family 予定 (builtin/packs), 星座/作業 (packs) only replace
  an unknown Katakana row by their second author at77.5 when limit6. Every tuple at limits0–5
  and7–12 stays identical. Keep the first private-test nonce collision and the test-envelope-only
  correction; it is not a product failure or a changed candidate oracle.
- The [four frozen layer-budget tests](../../../../tests/offline_pack_layer_budgets.rs) link against the saved
  data-only library and record1pass/3fail, then pass4/4 after the narrow merge repair. Keep standalone
  source64, per-pack8 layers,2048 units/pack,4096 units/language and16 installed packs unchanged.
  Only the validated runtime aggregate uses the proved **64 +16×8 =192** layer upper bound,
  not an arbitrary larger source limit. Direct Catalog callers also stop at16 entries, counting
  disabled or invalid entries. Prefix/order/metadata, context conflicts and registry transactionality
  remain protected; no public protocol, schema or pack quota expands.
- Final narrow replay samples are **418/419 complete pools identical** to the actual before library
  (builtin327/328, private-nine-JA91/91); the only extra row is 室温 backfill. Narrow and data-only
  match419/419. Separately, **21/38 adjacent pools** match before, with17 actual vocabulary
  enrichments; narrow and data-only match38/38. In Chinese `fang jian`, 房间有点闷 and its two
  authors enter the pool; unchanged take4 displaces old ambiguous Word 放键盘, and old insertion
  weights lower 放健康/放建议/放检查 by2 each. 房间 stays100 and raw stays55. Old resource bytes,
  English ranks and authored data remain, but not every old Word stays reachable or keeps its score.
  These are sampled identity results, not a timing test or an all-input equivalence claim.
- `narrow-repair-focused.log` independently passes **93 tests /0fail /0ignore /0filtered** across
  15 targets, including the new pack4, room24, nasal3 and boundary4, old transit9/offline-packs19,
  two four-golden targets and resource/catalog controls. Do not add it to the final full result.
  Root deliberately stops `full-preflight-interrupted.log` during compilation; it has no test-result
  groups and contributes neither passes nor test failures. Final independent
  `cargo test --locked --offline --all-features --no-fail-fast -- --test-threads=1` completes
  `full-narrow-regression.log` with tool exit0: **2518pass /0fail /32 existing explicit ignores**,
  **253 unique top-level groups including Doc-tests**, zero filtered. All38 new checks are already
  included: room24 + nasal3 + stem-boundary4 + layer-budget4 + cfg3; eight new integration targets
  were fixed before the run. Both formerly failing old tests, full terminal-n7, release-tail8 and
  the two old four-vector golden targets pass unchanged. This is a fresh complete run, not the
  earlier broad2509/2 run plus selective repairs; focused93, red/green, withdrawn positive and
  captured-child output are never added. Separate strict
  `cargo clippy --locked --offline --all-targets --all-features -- -D warnings` completes with
  tool exit0 in **49.21s**, no warnings/errors; `final-clippy.log` is the evidence.
  Final formatting and diff checks also exit0. The83 Python guards (29tensor+11shipping+
  25partition+18CIgraph),250 audit links and current source digest pass independently.
- Current-count maintenance updates only current aggregate operands. All oldprefix/slices/flags,
  historical hashes and behavior assertions stay fixed. The new catalog room inverse checks exact
  appended tuples and restores dressing raw bytes before every old projection. The independent
  `/tmp/suzaku-room-vocabulary.c9qj2R/maintenance-inverse.py` confirms14 count-maintenance files,
  40 exact operands and the entire catalog inverse against the archived baseline; this limited
  check is supplemented by the full928-file audit:50 exact inverses,872 other byte-identical
  regular files and6 approved documentation paths, with all old file types/modes unchanged.
  Eight new fixtures are frozen. All25 pack JSONs, SDK3, versions, model/host/UI code and older
  candidate assertions/goldens remain protected outside the explicit repair leaves.
- Reuse F16–F20 plus the affected lexicon/pack validation and transaction cells with one room
  evidence object; do not change the127 historical evidence objects, maturity scores, limits or
  runtime routes. The83 static Python guards and250 audit links have passed; final source digest
  is maintained separately. Do not borrow the dressing2480, published
  source2456/UI19 or historical warm timings as acceptance of this batch. No commit/push, version
  bump, installation, service/configuration, native/UI/real-model or new timing run is included.

## Daily dressing, fit and accessories — 2026 10 20

This uncommitted data-only batch follows exact source `6edfa3e65b7542644e98543cfd3177f0348ff55b`.
Version/build remains **0.9.3/43**. It does not replace that pinned release-acceptance source,
its CI/artifacts, or the personal installation; no commit/push or input-service/config changes.

- Append `daily_dressing`: six English next-word contexts and twelve authored sentences,
  using existing words. All **6,151 first-occurrence forms/ranks** and the old48 layers remain.
  Branches cover shirt fit, sleeve length, jacket zipper, belt/scarf, glasses case/bag and changing clothes.
- Append **12 Chinese Word readings**, six contexts and twelve sentences: 拉链卡住了、纽扣掉了、
  袖子有点短、鞋带又松了、裤腰有点紧、领口有点大 plus six independent clothing nouns.
  Existing 拉链/纽扣/鞋带/口袋/试穿/尺码 and old clothing continuations are not new discoveries.
- Append **four Japanese Word readings** (ファスナー、ボタン、靴ひも、きつい), reusing 袖/ポケット
  for six contexts/twelve continuations. Romaji, case, Kana, supported aliases and bounded partials
  use existing decoder rules; no arbitrary Katakana-to-Kanji lookup or new transliteration promise.
- Current totals: **EN6,151 forms /833 contexts /1,630 sentences (49layers)**;
  **ZH3,342 readings /827 contexts /1,652 sentences**; **JA596 /315 /629**.
  Combined growth: **16 CJK Word readings /18 contexts /36 trilingual authored sentences**, zero English forms.
  Data remains model/host independent, with no new protocol/schema, ranking rule, larger6/12/256 budget,
  recommended-pack data, SDK or16-installed-pack limit. These are finite input examples, not fitting advice
  or automated actions on clothing/objects.
- Before changing data, freeze the three language suites and an independent old-pool compatibility suite.
  Actual before: EN1pass/5missing, ZH2pass/4missing, JA2pass/4missing; compatibility4/4pass.
  A separately frozen private9-JA/16-EN+ZH pack fixture has before0/2missing.
  First data-after run: **23pass/1fail** across the five targets. The root-authored pack oracle incorrectly
  demanded Word for canonical Japanese `seed == text`: existing classification preserves that exact text
  as Literal (100), with the two author continuations, and suppresses a duplicate Word.
  Correct only this identity-spelling oracle to accept the real raw kind; keep every spelling, both
  continuations, first-page/12-row reachability, exact commit/undo and all other Word assertions.
  Original failed fixture/log remain in `/tmp/suzaku-dressing-vocabulary.55blYA/`;
  no production change or relaxed capacity/deadline. All three language fixtures and compatibility are
  byte-identical to their frozen copies. Final focused rerun: **24pass/0fail/0ignore**, five unique
  unfiltered result groups; parent-invoked child cases are not additional test counts.
- Independently link unchanged replay code against saved actual before and new libraries:
  **419/419 complete pools identical** (328builtin:EN130/ZH107/JA91;91private-nine-JA).
  A separate24-pool clothing-adjacent sample has **21exact**, not24: `la lian` and `niu kou`
  append the new phrase Word and two authors while retaining old Word/raw; `kutsu` adds 靴ひも/dual
  authors and retains old rows/order. Old 靴 sentences remain first-page at indices4/5, each0.5 lower
  under the existing insertion-index weights. No old golden/corpus is refreshed to conceal differences.
  This is candidate-identity coverage, not a new performance measurement.
- Source baseline archive SHA256: `8c9383fe37ed36cbcccb9b6bcf6c05aec782d7cebb2648c94875ed1517c592b2`.
  Three resource inverses must recover exact baseline bytes; count-only maintenance in existing fixtures
  and a new exact dressing inverse before the catalog's older hygiene inverse preserve historical hashes.
  Maturity scores and runtime graph routes stay unchanged. No new UI/native/model/installation acceptance
  is implied by focused tests or earlier0.9.3 source-preparation results.
- First complete all-features run: **2479pass/1fail/32existing explicit ignores**, **245 unique top-level
  groups including Doc-tests**, zero filtered. Only `chinese_compound_boundaries` fails: its private pack
  still expects3,331 readings (old3,330+1), whereas new3,342+1=3,343. Preserve the complete failure as
  `full-first-count-failed.log`; synchronize only this exact total operand, leaving every quotation,
  number, token, line-boundary, raw commit/undo and twelve-row assertion unchanged. That is the58th
  exact current-count literal maintenance across20 paths, not a production fix or relaxed oracle.
  Do not add the captured child failure twice or combine separate runs into an all-green full result.
- Independent preservation audit against all923 baseline tracked paths: **893 other paths byte/mode
  identical**, including25pack JSONs, their README, SDK3, versions/lockfile, model/host/UI production and
  both old replay corpora. Only3 raw resources,20 exact count-maintenance paths, the catalog's new
  dressing inverse and6 documentation/index paths differ. All58 numeric replacements reverse exactly;
  deleting only the new catalog helper/routing restores its entire old file and all60 historical SHA
  constants. Four new frozen language/compat fixtures are unchanged; the pack fixture differs only in
  the documented canonical-Japanese classification oracle. Runtime graph body and all126 old tensor
  evidence objects, scores, limits and axes remain; add only dressing evidence, four F16–F19 references
  and nine test-index entries across the existing three language implementations.
- Final independent complete rerun of `cargo test --locked --offline --all-features --no-fail-fast
  -- --test-threads=1`: **2480passed /0failed /32existing explicit ignores**, **245 unique top-level
  result groups including Doc-tests**, zero filtered. All24 new tests are included, not added again;
  two old four-vector golden targets, full Japanese terminal-n7 and release-tail8 all pass unchanged.
  Compare each top-level result group to the first run: the only difference is the compound-boundary
  parent changing0pass/1fail→1pass/0fail. Captured subprocess results are never counted again.
  Both runs complete independently; the final exit code is0. Logs: `full-final.log` versus preserved
  `full-first-count-failed.log` in the task directory above. Earlier2456/UI19 and separate focused24
  runs are not additional passes or installed/native/UI/real-model acceptance of this snapshot.
- Final strict `cargo clippy --locked --offline --all-targets --all-features -- -D warnings` exits0
  in 46.05s; format/diff checks, **83 Python guards** (29tensor+11pack+25ASTpartition+18CIgraph),
  250 source audit links, current source digest and the exact preservation audit pass independently.
  Run one build at a time in a private user scope with MemoryHigh2G/MemoryMax4G/SwapMax0 and one Cargo
  job, offline. No new timing benchmark, UI/native/real-model session, install, service or config changes.

## Release requirement starting with 0.8.0

Version releases starting with **0.8.0** must include downloadable Linux packages in the
corresponding GitHub Release, not only source tags or expiring CI artifacts. Initially target
the validated Ubuntu 24.04 / amd64 baseline: attach the `.deb`, binary `.tar.gz` and matching
SHA-256 checksum files, with installation/upgrade instructions and known limitations.
Build from the exact, clean tagged source; require the same commit's CI, package-content
checks and clean-container installation checks to pass before publication. Other platforms
are added only after their own acceptance, not implied by the shared version number.
This is a release requirement, not a claim that automatic publication is implemented or
that existing 0.7.x tags already have assets. See [Linux packaging](../../../linux-packaging-data.md).

### 0.9.3 release preparation — 2026 10 18

- Synchronize Cargo/lockfile, Android and both macOS manifests to **0.9.3 / build43**;
  dependencies, runtime/package formats, 25 optional pack JSONs and SDK remain unchanged.
- Relative to released `4108bc0`, the five route/call/storage/restock/hygiene batches add
  **8 English forms /32 contexts /64 sentences**, **86 Chinese Word readings /32 contexts
  /64 sentences**, and **36 Japanese Word readings /30 contexts /60 continuations**.
  Total growth is122 CJK readings,8 English forms and188 authored sentences; the hygiene
  subset alone is14 CJK readings and36 sentences, not the whole version's growth.
- Carry the immutable-catalog query indexes and the two verified Japanese sentence-slot
  repairs without raising maturity scores or reusing historical timing as final-build proof.
  Existing short-prefix enrichment and twelve-slot tail replacement differences stay documented.
- A review-time model/preference diagnostic manually applied a twelve-row merge limit before
  personalization and failed its proposed double-sentence oracle. Accurate callsite review shows
  the actual engine passes `usize::MAX` to merge, personalizes once, then performs the final
  limit; each worker result is consumed once and other updates rebuild fresh local candidates.
  Preserve this diagnostic and correct its unsupported pipeline assumption; do not change
  production/protocols to satisfy a path the engine does not use. Add actual pipeline coverage.
- User authorizes commit/push and Linux Alpha prerelease publication only after this exact new
  commit's required remote gates and its own accepted four assets pass independent verification.
  New full versioned results are recorded below, not replaced by the preceding scoped1872
  results or old0.9.2 full/UI runs. No personal installation or services
  are modified. Logs are retained in `/tmp/suzaku-release-0.9.3.TEoIpS/`.
- The first versioned full regression stopped at the original
  `input_edge_audit_english::authored_smart_contractions_have_words_as_well_as_sentences`:
  the generic trailing-space `please check whether ` pool placed the private-pack
  `y’all` sentence at index8, outside the six-row first page. This is a real new
  vocabulary collision, not an apostrophe-recognition defect. Preserve the complete
  failed run as `full-rust-first-failed.log` and the three `before-if-*` source copies.
  Revise only the new, unreleased hygiene context and its two sentences from
  `please check whether we need` to synonymous `please check if we need`; synchronize
  exact authored constants in the two new hygiene fixtures without removing any of
  their six contexts/twelve branches or changing assertions. The old edge fixture,
  all old layers/ranks, production policy, six/twelve slots and time limits stay
  unchanged. All ten replacements can be reversed to the frozen byte copies.
  The focused repair run passes13 checks (six hygiene English, two private-pack,
  five original English edge); the new complete all-features run is independent.
- That independent run subsequently found the catalog's newly added exact hygiene
  tuple still used `whether`. Preserve this second full-run failure separately;
  synchronize its three expected strings to `if`, with a fourth `before-if-*`
  copy. All historical source SHA values, inverse helpers, assertions and limits
  remain byte-identical. The complete repair is thirteen literal replacements in
  four files, not a refreshed historical golden. Run the full versioned suite
  again after this final fixture synchronization; do not combine partial runs
  into a zero-failure full-run claim.
- Final preparation checks, completed2026-10-20: **2456 passed /0 failed /32 existing
  explicit ignores**, **240 unique top-level result groups**, all zero-filtered and
  including Doc-tests. `cargo test --locked --offline --all-features --no-fail-fast
  -- --test-threads=1` runs the complete source snapshot; full terminal-n7,
  release-tail8 and both old four-vector golden suites pass. The two new
  synthetic-model/RAM-preference pipeline units are included, not added again; the thirteen
  focused repair checks and parent-invoked children are not additional totals.
- Separately run `bash scripts/test-linux-ci.sh ui`: **19/19 pass**, eighteen exact
  opt-in panel cases and one single-instance launch case, on private Xvfb/D-Bus/XDG.
  Its intentional exact-name selection is not a zero-filter full-run claim.
  Strict all-target/all-feature Clippy passes with `-D warnings` (49.76s), alongside
  format,83 independent Python guards,250 source audit links and five-version consistency.
- Relative to the560-file release-preparation snapshot,543 other files are byte-identical;
  only five version files, seven documents, the two cfg-only pipeline unit additions and
  four exact if-repair files differ. Of229 Rust test files,226 are byte-identical:
  two new hygiene fixtures and the catalog's newly added hygiene tuple have thirteen
  reversible string replacements together with English data. All historic catalog
  hashes/inverses and old assertions remain. All126 previous tensor evidence objects,
  cells and maturity scores are unchanged. The25 pack JSONs and SDK3 files match4108bc0.
  Keep `full-rust-first-failed.log`, `full-rust-second-failed.log`, final`full-rust.log`,
  `full-summary.json`, `ui.log`, `clippy.log`, the four before-if copies and
  `preservation.py`/report under the audit directory. These are local source checks,
  not real-model/native-keyboard/package-installation or final-build latency receipts.
  Required remote acceptance and publication remain pending for the new commit.

### Unreleased basic washcare/paper vocabulary and Japanese vowel-completion slots — 2026 10 18

- Append only a `daily_hygiene` English layer: **8 new indexed forms, 6 contexts,
  12 sentences**. Add the previously absent basic forms (`paper`, `soap`,
  `shampoo`, `toothpaste`, `tissue`, `tissues`, `conditioner`, `mouthwash`).
  Preserve all previous 47 layers, phrase endings and the first 6,143
  occurrence ranks. Total **6,151 / 827 / 1,618 across 48 layers**.
- Chinese adds **8 Word readings / 6 contexts / 12 sentences**, total
  **3,330 / 821 / 1,640**. Four old Words (香皂/洗发水/牙膏/牙刷) gain contexts,
  not duplicate readings; old 纸巾 authors stay unchanged. New independent 纸张
  does not imply its text never occurred inside an earlier sentence.
- Japanese adds **6 Word readings / 6 contexts / 12 sentences**, total
  **592 / 309 / 617**: シャンプー, リンス, ハンドソープ, ヘアブラシ,
  ソープケース and 洗顔料. The first five are canonical Katakana; センガンリョウ
  remains raw, not a new Katakana-to-Kanji alias. Defer コンディショナー and
  ボディソープ rather than fabricate `di` readings or change the converter.
- Five new fixture files and three mixer units are frozen. Actual pre-data
  runs: EN1/5, ZH2/4, JA2/4 pass/fail, plus two private-pack missing-data failures.
  The first after-data run passes19/fails1: `senganryo` gives 洗顔料 as Word90.5,
  but the second author is index8. Preserve that failure and all original
  assertions. New slot integrations pass0/fail3 and mixer units pass1/fail2 before
  wiring the new policy; do not relabel them all-green or relax pagination.
- A separate implementation repair recognizes only a **unique offset-zero
  whole Word reading missing one proven final long vowel**, strictly extending
  the known converted Word stem. Reuse existing vowel columns/Kana aliases;
  verify exact old conversion, first Word completion, distinct strict authors,
  and actual Local Word plus two Local/Sentence rows. No unknown/line/pending
  ASCII/over256 promotion. Only at >=6 reuse the existing raw-reserved sentence
  quota; preserve primary100, types/sources, Word scores/order, model/preference
  competition and all 0..12 limits. Do not change old root-correction or
  authored-progress helper bodies. Existing 時間帯/乗車券/保存先 partial policies
  remain separately tested; this is not a washing-item hardcode.
- Before archive **b099a2e0556a54415894f1aa3583d5bd0accd50b11bb074c6beb698f98025319**
  contains 555 regular files and224 prior Rust test files, including earlier
  dirty vocabulary/performance/slot work; it is not clean HEAD or an installed
  baseline. Three raw JSON appends, 36 current-count/historical-epoch maintenance
  paths, two implementation leaves and the new exact catalog projection invert
  to those bytes. Keep all old golden hashes and old behavior assertions. Old
  English `<6144` test-only current totals become exact6151 (not a raised runtime
  capacity); old rank loops still traverse all current forms. New tests freeze
  all6143 prior ranks. **507 other protected files** are byte-identical, including
  25 optional pack JSONs/SDK, model/UI/host, versions and benchmark source.
- The old419 corpus (EN130/ZH107/JA91/nine-packJA91) is byte-identical across
  the actual before, data-only and final repaired release replays. The final
  JSONL captures contain328 builtin rows and91 private-nine-pack rows, compared
  directly with the saved before captures. Do not infer that all short-prefix pools
  are unchanged: 洗顔料 enriches 洗顔, and the new vowel policy intentionally
  changes proven partial sentence placement. Six frozen 0..12/metadata/local
  provenance/model/preference tests cover the policy; private9JA and16EN+ZH
  stores do not read personal registries or drive native keys.
- A separate20-seed before/after probe changes only the three sampled spellings
  of `senganryo`; the other17 complete pools are byte-equal, including six old
  partial-policy negatives and five other long-vowel probes. This is a sample,
  not an all-input equivalence claim. The initial expanded command exposed six
  stale815-context counters; preserve its partial failure log, stop that owned
  run and update only current totals to821/1640, then rerun the complete command
  below. The earlier resource test's stale605-sentence count is also recorded;
  historical prefix hashes and candidate expectations are never refreshed.
- Final expanded rerun: **1,872 passed / zero failed / five pre-existing explicit
  ignores**, **188 unique top-level result groups**: library605 plus1,267 across
  187 integration targets, all zero-filtered. Includes all new26 exactly once,
  full Japanese terminal-n7 and release-tail8, both old four-golden suites,
  old cleaning10 and unchanged historical catalog chains. The five ignores are
  two opt-in model diagnostics and three parent-invoked pack child entries;
  child bodies, focused runs and red runs are not double-counted.
- Final strict all-feature/all-target Clippy passes with warnings denied
  (52.14s). All83 independent Python guards (29 tensor,25 partitions,11 shipping,
  18 CI graph),250 packaged source-audit links, formatting, tensor source digest
  and exact preservation checks pass. All125 prior tensor evidence objects,
  scores/limits and both embedded diagrams remain exact; only the intended
  F16/F17/F18/F19/F20 cells gain hygiene evidence. Snapshot.note now summarizes
  the current batch; historical records remain in their unchanged evidence objects.
- Receipts: `/tmp/suzaku-personal-care.ljNgZB/`. This is finite local wording,
  not inventory tracking, product/health advice, general language coverage or
  model generation. Remain0.9.2/build42, uncommitted/unpublished/uninstalled;
  do not touch personal services/preferences or substitute these files for the
  exact released4108bc0 assets. No native/UI, real-model or new timing claim.

### Unreleased Japanese authored-progress sentence slots — 2026 10 18

Repair the preceding performance-only run's real failure, without deleting the newer call Word or
weakening the old first-page assertion. `汚れ ga` previously pinned the conversion `汚れが` as a
Sentence and deducted it from the two sentence slots. Four Word alternatives then pushed the second
authored continuation to index 6. The repair treats a verified conversion anchor as progress, not as
one of the authored suggestions; its text, label, Local/Sentence metadata and score 100 stay intact.

- A Japanese-only helper requires a known Word context strictly before the complete converted
  progress, at least two distinct first authored choices that both strictly extend the whole progress,
  and exact equality with the existing seed-derived conversion. The same two Local/Sentence rows must
  actually exist in the pool. Unknown prefixes, line boundaries, pending ASCII, single compatible
  branches and over-256-scalar drafts do not acquire a pair. Existing Chinese immediate-word and
  Japanese root-correction policies are unchanged; no new model/data contract or input cache.
- Reuse the existing two-sentence quota after the typing anchor, rather than hard-pinning local
  sentences. Model sentences and preference weights still compete for those slots. Default twelve
  choices retain all four old Words in original relative order and at original scores.
- With exactly six requested choices, reserve the literal before filling surplus Word slots:
  primary + two Words + two continuations + raw text fit. Otherwise the old final literal rescue
  could replace the second continuation again. Capacities below six keep their old policy; all
  explicit limits 0–12 remain bounded, and do not promise four Words at insufficient capacities.

Before/after proof is saved under `/tmp/suzaku-sentence-slots.oEJ07A/`:

- The actual dirty source snapshot has **554 regular files / 223 old Rust test files**, archive SHA
  `105036ba8da6d74bf5b70e7f822e6feb0e82e3687799d75fa3446d8911277639`; not clean HEAD or installed IME.
- Freeze [five new integration tests](../../../../tests/japanese_progress_sentence_slots.rs), SHA
  `c18868479986d7641e645cc856b19c66f87b9be9de1c81546d51a7a378cf080b`, and three mixer unit checks.
  Before the production patch: unchanged old cleaning target **9 pass / 1 fail**, new integrations
  **1 pass / 4 fail**, new units **1 pass / 2 fail**. Negative guards already pass. All failures are
  retained; neither assertion nor fixture changes after the freeze.
- First after stage: all three units and four integration targets **23** checks pass (**26** total),
  including the unchanged old ten cleaning tests and both old four-golden replay suites. Written,
  Romaji/case and Hiragana inputs, adoption/reseed, precise once-only commit/undo, 0–12 capacities,
  private nine-pack startup, model competition/corroboration and preferences are covered.
- The independent exact inverse audit restores both old production sources and unit bodies;
  **546 other protected files** stay byte-identical, including all **223** old Rust test files,
  three JSON dictionaries, 25 packs/SDK, prior performance indexes, model/UI and version/benchmark
  files. New tests remain byte-identical to their before-red freezes. Six docs are explicit exceptions.

Final same-scope rerun plus the new fixture: **1,846 passed / zero failures / five existing explicit
ignores**, **183 unique top-level result groups** (full library **602** passing plus **182 integration
targets / 1,244** passing). All selected targets run without filters. Old cleaning **10/10**, complete
Japanese terminal-n **7/7** and release-tail **8/8** pass. The five ignores are two opt-in library
model diagnostics and family/internet/shopping English snapshot-child entries called by their parents.
The eight new tests are included; do not add the focused 26, before-red tests or child summaries.
Strict all-feature/all-target Clippy passes in **47.44s**, along with formatting, **83 independent
Python checks** (29 tensor, 25 vocabulary partitions, 11 shipping, 18 CI graph), **250 source audit
links** and the exact source/fixture preservation audit. Use system Python 3.14. The old two replay
files and all four fingerprints in each remain unchanged; both suites pass in this rerun.
An initial documentation-only guard caught the new Mermaid comment placed after the graph; moving
it to the header restores the original route bytes and the unchanged 29 guards pass. Independent
review also caught the new evidence reference attached to F16 instead of F19 by an ambiguous patch
hunk; only that new reference was moved. Final attachments are F19/F20, with all 124 old evidence
objects, scores, limits, functions and routes intact. Both failures remain in the audit history;
no guard or runtime assertion was weakened. The previous 1837/1/5 run is not used as this result.
No full-repository/native/UI/live-model/install acceptance is claimed.
Previous timing percentages are historical and have not been remeasured for this ranking repair.
Version/build, dictionary totals, all maturity scores and published assets stay unchanged.
No commit, push, installation or personal IME service/configuration changes.

### Historical performance-only pass: immutable-catalog candidate indexes — 2026 10 18

The failure below was left unresolved in that pass and is repaired by the subsequent slot follow-up
above; the original failed result and timing scope are retained, not rewritten as a successful run.

This pass changes only three query leaves, not vocabulary, conversion rules, sorting, candidate
budgets, model contracts or native delivery. Startup catalog indexes contain no typed text:

- English borrows the existing canonical context table into final-segment buckets, then runs the
  original suffix predicate and strongest-match selection in original order. Current 821 contexts
  form 271 buckets; the largest (`the`) contains 148. Each context contributes one reference.
- Chinese indexes each nonempty continuation's first Unicode character. A query examines only the
  existing 256-scalar window, gathers possible context positions and restores their authored order
  before the unchanged occurrence/best-key/token/suffix logic. It retains at most 256 query characters
  and at most the catalog's context count in temporary positions; no offset memo or input cache.
- Japanese precomputes only Word canonical text and existing Katakana reading aliases, with distinct
  descending byte lengths. Lookup uses borrowed UTF-8 prefix slices and exact membership. It does not
  add Hiragana aliases, Sentence-only forms or a phonetic longest-match index; existing greedy and
  strict-longer/tie behavior stays unchanged. Cached forms are bounded by twice the Word count;
  string payload is bounded by the catalog's Word text plus reading bytes, excluding hash/allocation
  overhead. Extra resident memory and first-use index construction are not claimed free.

Actual baseline and equivalence:

- Before is the dirty restock workspace, not clean `4108bc0`, an old release binary or installed IME.
  `/tmp/suzaku-performance-pass.yVffEC/before-source.tar` has **553 regular files / 222 prior Rust
  test files**, SHA256 `d3607064267470bee3f2af21fd435a366c1d7fecaf8bea36dc2cc342f656ea75`.
  Both releases are built offline/all-features with the same lockfile and one Cargo job under
  MemoryHigh=2G, MemoryMax=4G, MemorySwapMax=0. Before build 27.89s; after 30.07s—not input timings.
- Saved before executable SHA `55366ed7a8680fadd32bd6a995f8ea8a410cf9ebacb509fa7633827227b4c3fa`,
  before library `ec4d4319ba5b880dfc72fb540cf241aaa7b5223c2078696ec6f5a4f26e4ebaa8`;
  after executable `f0fdaeaa700c5fcc70050c391775bb495917628bdbca50488126b15fb6bbc729`.
- Freeze [four raw replay tests](../../../../tests/input_catalog_index_equivalence.rs) before implementation,
  SHA `40fe5dd45d615e70ea72d5135d046134fb236fbc9dc06c2c510cb455d062ffb7`, and first link/run them
  against the saved before release library: all four pass. An unused import in the first draft
  was removed before implementation; only that import differs from the saved original draft.
  Actual before/after release exports are identical in every text/label/kind/source/score bit/order:
  **EN130 / ZH107 / JA91 / private nine-pack JA91 = 419 vectors**, with no projection or new exceptions.
  The older [performance corpus and projection chain](../../../../tests/input_hotpath_equivalence.rs) stay byte-exact.
- Add **11 unit checks** (EN4/ZH4/JA3) against the original linear algorithms, covering active catalog,
  synthetic homophones/source kinds, original ties, Unicode/line/spacing/token boundaries, bounded
  index sizes, borrowed references and repeated-query non-growth. First focused stage: English42,
  Chinese4, Japanese3 plus eight integrations40 = **89 passes**, with explicit unit filters; do not
  count these or subprocess output again in the later broader run.

Measured scope: the unchanged [benchmark](../../../../examples/input_hotpath_bench.rs) warms caches and measures
`Engine.seed` candidate computation only, with 30 iterations per seed. Five before/after process pairs
alternate AB/BA on CPU15 (the same allowed CPU for both); builtin runs EN/ZH/JA, separate processes load
all nine Japanese packs in an owned temporary store. Every timed run checks the same raw fingerprint.
No native key events, personal store, model calls, UI/cold-start measurement or global CPU setting change.

| Warm mode | Before mean, μs | After mean, μs | Mean change |
| --- | ---: | ---: | ---: |
| English | 29.6476 | 23.7196 | -19.99% |
| Chinese | 178.9746 | 31.3080 | -82.51% |
| Japanese | 121.7154 | 86.7718 | -28.71% |
| Japanese, nine packs | 176.8858 | 105.9666 | -40.09% |

These are means across five equal-sized runs, not a universal latency guarantee. English pair changes
range **-4.86% to -39.49%** (median -14.40%); its 20% aggregate is sensitive to background/frequency noise.
All five pairs improve in every mode. Full per-pair means and p95 values remain in
`/tmp/suzaku-performance-pass.yVffEC/paired-measurements.jsonl`; initial unpaired timing is not pooled.
This narrow result cannot be extended to every legal/custom pack, worst-case text, cold startup,
GPU/GTK/IBus responsiveness, translation, local/cloud inference or other platforms.

Final current scoped regression: **1,837 passed / 1 failed / 5 existing explicit ignores**, across
**182 unique top-level result groups** (full library **599** passing plus **181 integration targets /
1,238** passing). All selected targets run without filters. Complete Japanese terminal-n **7/7** and
release-tail **8/8** pass. The process exits **101**, not success: the one pre-existing failure
is documented below and remains unfixed. The two library ignores are opt-in model diagnostics;
family/internet/shopping English each retain one snapshot-child entry invoked by its owning parent.
Do not add child summaries, the focused 89, before-linked four or standalone failure reproductions.
Strict all-target/all-feature Clippy passes in **51.31s**; formatting, **83** independent Python
guards (29 tensor + 25 vocabulary partitions + 11 shipping + 18 CI graph) and **250 source audit links**
pass using system Python 3.14. These are not remote CI/package-installation acceptance.
The exact inverse audit passes for all three changed language sources, preserving old leaf logic
and unit bodies. All **544 other protected snapshot files** stay byte-identical, including **222**
old Rust tests, all three JSON resources, 25 packs/SDK, benchmark, Cargo/platform versions and model/UI
files. The six documentation updates are explicit exceptions; the new frozen raw replay stays exact.
Full logs, observed FAILED summary, byte receipts and strict lint are in
`/tmp/suzaku-performance-pass.yVffEC/`. This is not a full-repository/native/UI/model/install run,
and does not borrow earlier 1027/2313/UI19. Version/build remains **0.9.2/42**, with the same
EN6143/821/1606, ZH3322/815/1628 and JA586/303/605 data, 25 packs/SDK and sixteen-pack cap.
No commit/push/tag/package publication, personal installation or IME service/configuration change.

The broader run exposed an existing dirty-vocabulary failure in
`daily_cleaning_japanese::cleaning_adopted_context_particles_and_restoration_never_commit_early`.
For `汚れ ga`, `汚れがきれいに落ちました。` is index 6 rather than within the required six-item
first page. Independently compile the **unchanged old test file** against the saved before release
library and run that exact test: it also exits 101, with the same complete nine candidates and scores
as the optimized release. Before/after evidence is retained as `before-cleaning-exact.log` and
`after-cleaning-exact.log` in the audit directory. This case was not in the frozen 419-seed corpus.
The added call-layer Word `汚れ画面が止まっています` occupies index 4, shifting an older authored
sentence onto page two. This is a real pre-existing page-placement issue, not a performance-index
regression or proof of generally safe vocabulary expansion. It remains **unfixed** in this narrowly
equivalent performance pass: do not change ranking or weaken the old first-page assertion to hide it,
and do not describe the broader regression as green.

### Unreleased household-restocking fallback — 2026 10 18

- Append EN **6 contexts / 12 sentences**, ZH **18 Word readings / 6 contexts / 12 sentences**,
  JA **6 Word readings / 6 contexts / 12 continuations**: **24 readings and 36 authored sentences**.
  Current totals: EN **6143/821/1606 (47 layers)**, ZH **3322/815/1628**, JA **586/303/605**.
  This covers remaining supplies, refills, spare items, shopping notes and using open packages first;
  it does not measure stock, purchase anything or complete the household vocabulary.
  English `paper`, `soap`, `shampoo`, `toothpaste`, `tissue` and `tissues` still lack indexed forms;
  literal input works, but this batch must not claim their English word-completion gap is filled.
- The actual before-image includes the dirty route+call+storage batches, not published `4108bc0`:
  `/tmp/suzaku-restock-vocabulary.q9BMI0/before-source.tar`, SHA256
  `dd4ca4ab657abe9862db764164c2a1fa8684de820120d45f484a46e3e79971fc`,
  265 regular files / 217 prior Rust test files. New fixtures were fixed before data:
  EN `0843e1a8f84a44b70eb7afb5d731e68d2effa3f7e1f43c85a1a426cd654950f1`,
  ZH `1ccf24ea2a436323e46ae9ece316a8ae3f7600cc0d5bb53a2532134676c090a9`,
  JA `f982e570b5818c5f552e4f9fb542ce2bfa8a9b81f87a3916571e5c373e40634e`,
  compatibility `c36025edf784c85fcba10b80a56a758b2b26fc31c3a3eaa14d5832c2920613da`,
  nine-pack `0f22cf3e72669d24a451e396e3662f27ecf216495668120d72574c5a13531358`.
  Actual before: languages **1 pass/5 content failures, 1/5, 2/4**; compatibility **3 passes**;
  private nine-pack **1 old pass / 1 missing-content failure**.
- First after-data run passes all **23 new frozen tests unchanged**, all 23 preceding storage tests,
  four historical hot-path tests, catalog four and resources fifteen: **69 checks / 13 groups**.
  All 24 sampled old candidate vectors retain every field, score bit and order. The hot-path test
  file, four goldens, corpus and its prior projections remain byte-exact; no new exception is added.
  A fresh replay compiled from the unchanged benchmark source against the new library exports
  all **419 raw vectors** (builtin EN130/ZH107/JA91 plus private nine-pack JA91): every row is
  exactly equal to the actual storage-before vector exports, before any historical projection.
- Separate boundary sampling is not an unchanged-pool claim: new `yobi` becomes 予備; unfinished
  `yobidash` now starts with 予備だsh under the pre-existing greedy conversion. The old 呼び出し Word
  remains at index 2 (score 91 → 90.5), on the first page and exactly committable; full `yobidashi`
  keeps its complete old pool. The old partial Kana/Katakana rows also move and change score
  when the new primary appears; this is not a claim of ideal or unchanged unfinished-reading display.
  ティッシュ uses existing `thi` and gemination rules (`thisshu`),
  not a new `tisshu` alias. Its Katakana spelling and トイレットペーパー are canonical written
  Literals with author continuations; the other four Katakana spellings only promise raw preservation.
- Exact inverse restores three raw resources, seventeen count-only maintenance files and the
  catalog test. All 238 other snapshot files, old behavior assertions, 6143 English index forms/order,
  25 optional packs/SDK, sixteen-pack cap, algorithms, budgets and model protocol remain intact.
  Final scoped regression: **1027 passes / zero failures / 2 pre-existing opt-in model ignores**,
  **66 unique result groups**: library 588 plus 439 across 65 integration targets. Main 64 targets
  run unfiltered; separate `builtin_` terminal-n runs three cases and explicitly filters four
  non-builtin cases. This is not full-repository, full nine-pack terminal-n, release-tail, native
  keyboard, UI, installation or real-model acceptance. Focused repeats/child output are not added,
  and earlier 1004/981/2313 or UI19 results do not substitute for this run.
  Strict offline all-features/all-target Clippy with warnings denied passes (**1m 19s**), not a
  latency measurement. All 83 distinct system-Python static guards and
  250 source-tree audit links pass, along with formatting and tensor schema/digest.
- Version/build remains **0.9.2/42**. No commit, push, package publication, personal installation
  or IME service/configuration change. These four uncommitted batches are not in the released assets.

### Unreleased storage fallback — 2026 10 18

- Append EN **6 contexts / 12 sentences**, ZH **18 Word readings / 6 contexts / 12 sentences**,
  JA **6 Word readings / 6 contexts / 12 continuations**: **24 readings and 36 authored sentences**.
  Current totals: EN **6143/815/1594 (46 layers)**, ZH **3304/809/1616**, JA **580/297/593**.
  This supplies making room, full boxes, keeping frequently used things nearby, separating items,
  labels and returning items. It does not move items or add a general Japanese morphology engine.
- The actual before-image is the dirty route+call workspace, not clean or installed `4108bc0`:
  `/tmp/suzaku-storage-vocabulary.weLaBo/before-source.tar`, SHA256
  `9df2e8bf7bcdb2782ed02403bb24357da2d48cd0b37b1cda02d182435c293e49`,
  260 regular files / 212 prior Rust test files. Five new fixtures were fixed before data:
  EN `c736effc2d3d524b22cd0f85e04f83dbb29a6a6f7be9bdb610e4b341cd43fa9d`,
  ZH `9371da91bfaf031e91e4333dedd28825be3406d0035770423af6f09f6f0327f8`,
  JA `888e87bb96ac6f632abacb8bef7a42170e1af0592d5e0ace3f83def6df45cb59`,
  compatibility `5edc3031afc58ef5cd4615c53d2f930d7381542a2beac2465d5c05f0509550ff`,
  nine-pack `72b23909bde794128e6db0bf0d3c2f833825c4b44dd0094038fe9e8c094859a9`.
  Actual before: languages **1 pass/5 content failures, 1/5, 2/4**, compatibility **3 passes**,
  private nine-pack **1 old pass / 1 missing-content failure**. No model, native keys or personal stores.
- First after-data run passes all **18 language tests and both nine-pack tests unchanged**.
  Keep the three real failures in `after-focused-first.log`: one new compatibility oracle and
  two historical performance fingerprints. Of 24 sampled vectors, 23 are byte-exact; `shou na`
  gains 收纳袋/收纳箱, keeps every old choice, and its two old sentence scores change by -1
  under the existing position formula. The compatibility fixture first asserts all eight current
  tuples, then precisely removes the new Words/restores those two scores before checking the
  original hash. It does not refresh the hash or claim every current vector is unchanged.
- Of the separate 419 hot-path vectors, 417 are raw-equal. Only `nihongo w` changes in each
  Japanese mode: builtin gains 日本語分けて置きます at index 11; the nine-pack pool replaces
  日本語ウェブページ at that final slot. Earlier eleven candidates and first-page metadata stay exact.
  Complete new tuples are asserted before strict mode-specific inversion; historical corpus,
  four goldens and both prior projections remain unchanged. This does not claim the evicted
  tail remains available in the current twelve slots or measure latency.
- Final scoped regression: **1004 passes / zero failures / 2 pre-existing opt-in model ignores**,
  **61 unique result groups**: library 588 plus 416 across 60 integration targets. Main 59 targets
  run unfiltered; separate `builtin_` terminal-n runs three cases and explicitly filters four
  non-builtin cases. This is not a full-repository, full nine-pack terminal-n, release-tail,
  native keyboard, UI, installation or real-model acceptance. Focused repeats and children are not added.
- Exact inverse audit restores all three old raw JSON files, sixteen count-only maintenance files
  and both catalog/performance tests; 233 other snapshot files remain byte-exact. Original 24
  compatibility hashes remain fixed, with only the reviewed one-pool inverse added (current file
  SHA `92c2815a6be9194c190d82e9f193b1d3254f6b25f21ee3f7b379b3376777b6db`).
  Performance file SHA is `d3442b442410e91d85c333ceb1c525d175acd0fcbed3d2ab5e8c71056b0f7831`.
  No original behavior assertion or golden is weakened, refreshed or skipped.
- All **83 distinct Python guards** pass with `/usr/bin/python3` (3.14.4), along with **250
  source-tree audit links**, formatting and tensor schema/digest. Preserve the initial Python 3.10.22
  partition-guard failure: seven AST-shape assertions differ because `ast.dump` renders empty fields
  differently. The same guard/source/runner are byte-identical to HEAD; the system interpreter passes
  all 25 cases without changing code or goldens. Evidence: `/tmp/suzaku-python-shapes.bpdSTc/`;
  the before archives did not include those scripts. Repeated interpreter runs are not extra tests.
  Strict offline all-features/all-target Clippy with warnings denied passes (**2m 00s**);
  its elapsed time is not an input-latency or performance measurement.
  No new commit/push/version/install or personal IME operation; 25 optional packs/SDK, sixteen-pack
  limit, 6143 English forms/order, model protocol, algorithms and candidate budgets stay unchanged.

### Unreleased call-recovery fallback — 2026 10 18

- The actual before-image is the **dirty, uncommitted route batch**, not clean `4108bc0`:
  `/tmp/suzaku-call-vocabulary.YEN3aA/before-source.tar`, SHA256
  `b38820fbc6362d010365e9fa4213a4814f03ace3edf5000722598f57f58b8f3b`,
  255 regular files / 207 prior Rust test files. Do not substitute an old published package.
- Append EN **6 contexts / 12 sentences**, ZH **18 Word readings / 6 contexts / 12 sentences**,
  JA **6 Word readings / 6 contexts / 12 continuations**: **24 readings and 36 authored sentences**.
  Current totals: EN **6143/809/1582 (45 layers)**, ZH **3286/803/1604**, JA **574/291/581**.
  All 6,143 English indexed forms and their first-occurrence order stay exact. Existing hearing,
  mute/disconnection/redial examples are not new capabilities; this batch supplies more precise
  frozen-video, audio/video-delay, headphones and rejoin wording. It does not control calls,
  devices, permissions, audio or cameras, and is not a general Japanese morphology extension.
- Fix tests before data: EN SHA `249af9a3d3c75ef4ac11642e909ba00164672820e97deb8a94b034f2b63b8b77`,
  ZH `cf96de4a5f96bec712afe9f9326a69d44d470a509bfc25f8a226aab2b18141fb`,
  JA `11b0d633770c90815a42c8bb285630eec41e3800fd940bc072b6ef4ad2efa3c4`,
  compatibility `3aa69af2a6ab01f11ec1cea934dbd6be8b88be556826767a8b74e06bcbe5236c`,
  initial nine-pack `e5e247b1eb064ae525b9cfc63e94aa44f5787a6add3cc5304e40ec7a15d8cb1b`.
  Actual `before.log`: language **1 pass/5 missing-content failures, 1/5, 2/4**;
  compatibility **3 passes**, private nine-pack **1 old pass / 1 new-content failure**.
  The 24 actual complete prior vectors include EN8/ZH8/JA8 and every metadata field/score bit/order.
- First after-data run passes all **18 language + 3 compatibility** checks unchanged, and the
  preceding route's 23 cases, catalog four and resource fifteen. Preserve the three failures
  in `after-focused-first.log`: two Japanese performance fingerprints and one new pack oracle.
  The latter incorrectly expected inserted reading-space in a Japanese authored payload;
  existing `composition_kana` removes horizontal separators, as the builtin test already expects.
  Correct only that new oracle to the canonical author and **add exact Literal space submission**.
  Retain the original fixture as `frozen-packs-original.rs`; revised frozen SHA is
  `9c9e1ebdd2b33243bbf8e3175d6a1541231be4d37b0b48b7a94b26e884366962`.
  The other four fixtures remain byte-for-byte fixed. No production normalization change is made.
- Actual 419-vector comparison against the route before-image changes only `jyunbi g` / `jyunbi ga`
  in builtin/nine-pack modes (**four vectors**); the other **415 are exact**. New
  `準備画面が止まっています` enters a bounded tail: `g` displaces the builtin `準備具体例`
  or pack `準備画面` last slot; builtin `ga` adds one Word and lowers one old sentence 0.5;
  pack `ga` moves old tail words down and evicts `準備学習計画`. First-page text/order is unchanged,
  but do **not** claim all old tails remain in the current twelve slots. The reviewed test-only
  inverse hard-asserts every new row/field for these two exact seeds and an explicit pack-mode
  flag, restores only recorded rows/score bits, then calls the unchanged route inverse.
  Independent replay recovers every old vector and the **four original goldens**; no corpus
  refresh, blanket filter, rank/weight formula, search order or 6/12/4/256 budget change is used.
- `check-preservation.py` proves three raw inverses, fifteen current-count-only full-file inverses,
  one catalog helper/routing inverse and the exact performance-test inverse. All old assertions,
  corpus/goldens and the previous route helper recover byte-for-byte; **229 other snapshot files**,
  25 packs/SDK, five version files and locked release notes remain exact. The revised new pack
  oracle also inverses exactly to the retained initial fixture; no unrelated assertion is removed.
- The entire scoped command after these test-only repairs passes **981 / zero failures /
  two opt-in model ignores**, **56 unique result groups**: **588 library passes plus 393 passes
  across 55 integration targets**. Main 54 integration targets are unfiltered; terminal-n separately
  runs `builtin_` (three pass, four non-builtin cases explicitly filtered, not ignored or accepted).
  Evidence: `related-regression.log`, `terminal-n-builtin.log`, `related-summary.json`.
  The new call cases contribute all **23 passes** within this run, including the revised pack oracle;
  do not add the first focused run, child processes, the prior route's 1,440, old full 2,313 or UI19.
  Full nine-pack terminal-n/release-tail, all historical topic suites, real models, native desktop
  and installation are outside this scoped acceptance. All original timeouts/assertions remain.
- Source guards pass **83 distinct Python tests**: tensor29, vocabulary partition25, shipping11,
  CI graph18; tensor29 also passes under system Python with C locale/UTF-8 mode disabled, not
  another 29 unique tests. All 250 **source-tree** audit links resolve; this is not package validation.
  Tensor digest and formatting/diff checks pass. Strict all-features/all-targets Clippy with
  warnings denied passes in **50.42 seconds**. Heavy checks run offline, serially, with one Cargo
  job and MemoryHigh=2 GiB / MemoryMax=4 GiB / MemorySwapMax=0. Independent read-only review
  verifies all 419 exact inverse vectors, the four old fingerprints and preservation receipts.
  Version/build stays **0.9.2/42**; no commit/push/install or personal input-service/configuration
  changes. The separate release task stays locked to `4108bc0` and its exact accepted assets.

### Unreleased route-coordination fallback — 2026 10 18

- Start from clean `4108bc0deb8d08d9c421cfbd9c47cd8ed45e3883`. The actual before-image is
  `/tmp/suzaku-route-vocabulary.hiFktR/before-source.tar`, SHA256
  `873c319adfc579b888d93e22b6eb3025bdda16b61c6d86b522d5f6ffb377dece`:
  250 regular source members, including 202 prior Rust test files and all 25 packs/SDK.
  This is not a later dirty snapshot, an installed package or a replacement release commit.
- Append only authored data: EN **8 contexts / 16 sentences**, ZH **24 Word readings /
  8 contexts / 16 sentences**, JA **12 Word readings / 6 contexts / 12 continuations**;
  **36 CJK readings and 44 trilingual sentences**. New totals: EN **6143/803/1570 (44 layers)**,
  ZH **3268/797/1592**, JA **568/285/569**. All 6,143 English indexed forms retain their
  first-occurrence order. Common almost-there, lateness, meeting-time and wrong-road expressions
  already existed; this batch adds explicit journey-status, other-exit and route-change wording,
  not GPS, location detection, navigation, live transport information or sending messages.
- Fix five fixtures before data: English SHA `fd0a95ecc62073972d92a42ef002788dad4ec5551b20f8fe267a14886c885d65`,
  Chinese `6fef8754b7d5a31329d4cb9cfd9207f03c95946467f90413bce32ae712b745df`,
  Japanese `1fb168dea5bf12dbeb3c284cc35bd14f5c9d7ee0baa38c432328c882f13b6305`,
  compatibility `5341b755e52e785a1949b869c0b9125c3fe65c25254865b6670a02964b36002e`,
  nine-pack `3faadfb7471bf0fef81dadc9eb9d3e6ed6bef8d43058ef45f3e7ea97996cdeba`.
  Actual before-data language runs are **1 pass/5 gaps, 1/5, 2/4**; private nine-pack
  **1 old-control pass/1 new-content gap**; compatibility **3 passes**. Its 25 actual complete
  old vectors include EN9/ZH8/JA8, with text/labels/kind/source/score bits/order.
- The first after-data run passes **all 23 new checks unchanged**, zero failures, and all
  25 old vectors remain exact. Keep prior author pairs and deliberate word/sentence/raw commits;
  validate specific unfinished readings, case/apostrophes, horizontal spacing, long Unicode
  prefixes, host-like adoption/reseeding, once-only commits/undo, protected tokens/unknown input,
  seven line boundaries and synthetic unavailable/timeout/empty providers. Japanese new choices
  coexist within twelve slots alongside nine private packs; no blanket page-one promise.
  Chinese 下车/等 lack standalone readings, so their written-Han progress is tested separately
  rather than pretending those missing Pinyin tails convert. No real model/native-keyboard claim.
- `check-preservation.py` proves exact raw resource inverses to `32a45d06/3f09409d/f827bc88`,
  fourteen count-only full-file inverses, one catalog helper/routing inverse and the reviewed
  vector projection below. All original corpus/goldens/assertions are recovered exactly;
  230 other snapshot files, five frozen new tests, 25 packs/SDK and five version files remain
  exact. The performance benchmark, outside that archive, is separately compared with exact
  `4108bc0`. Only current totals and test-only history projections are maintained, not decoder,
  ranking, normalization, 6/12/4/256 budgets, provider contracts, persistence or the 16-pack cap.
- Preserve the first expanded run's two Japanese fingerprint failures in
  `related-regression-first.log`. Actual before/after JSONL comparison finds only **two of 419**
  vectors changed: builtin/nine-pack `nihongo wo be` gains Word `日本語を別ルート` at index 7,
  score 89. The existing position formula lowers two old sentences by 0.5 each; the second
  sentence and literal move one slot later. No candidate is removed and page-one text/order
  stays fixed. The other 417 vectors are exact without projection. Do not claim all old pools
  or scores are unchanged. `input_hotpath_equivalence` now hard-asserts the complete new ten-row
  vector (text/label/kind/source/score bits/order) for this exact seed only, then inverses that
  one Word/two scores before comparing the **four original goldens** and unchanged 419-sample
  corpus. Independent `check-vector-delta.py` restores all actual old vectors exactly; no
  golden refresh, blanket Word filtering or production ranking change is used.
- Rerun the whole scoped command after that test-only repair, rather than replacing the failed
  rows in a combined result: **1,440 passes, zero failures, three explicit ignores, 119 unique
  result groups** (`related-regression.log`, `terminal-n-builtin.log`, `related-summary.json`).
  This includes **588 library passes and 852 integration passes across 118 integration targets**.
  Main 117 integration targets are unfiltered; `japanese_terminal_n_progress` separately runs
  only `builtin_` (three pass, four non-builtin cases filtered, not ignored or accepted).
  The ignores are two opt-in model diagnostics and the shopping-English parent's child entry;
  do not add child executions, the first focused 23, old 2,313/19 UI or previous 1,417 again.
  Full nine-pack terminal-n/release-tail, native desktop, real models and installation are
  outside this scoped run; this is not a full-repository or exact-commit remote acceptance.
- Source guards pass **83 distinct Python tests** (tensor 29, vocabulary partition 25, shipping
  11, CI graph 18), plus 250 source-tree audit links, tensor digest, formatting and diff checks.
  Tensor's 29 also pass under system Python with C locale/UTF-8 mode disabled; this interpreter
  repeat is not another 29 unique tests. Source links are not packaged-asset validation.
  Strict all-features/all-targets Clippy with warnings denied passes in **44.52 seconds**.
  Heavy checks run offline, serially, with one Cargo job and MemoryHigh=2 GiB/MemoryMax=4 GiB/
  MemorySwapMax=0. Independent read-only reviews verify the authored content, frozen tests and
  exact one-seed inverse; no decoder, model, host or user-data code is changed.
  Version/build remains **0.9.2/42**; no commit, push, install or personal input-service/configuration
  change is made. The separate 0.9.2 publication follow-up remains pinned to `4108bc0`.

### 0.9.2 release preparation — 2026 10 16

- Synchronize Cargo/lockfile, Android and both macOS bundle manifests to **0.9.2 / build 42**.
  Other dependency versions, CI gates, 25 optional packs and their SDK remain unchanged.
- Relative to released `da7dc6d`, add **22 English contexts / 44 sentences**, **66 Chinese Word
  readings / 22 contexts / 44 sentences**, and **34 Japanese Word readings / 17 contexts /
  34 continuations**. Totals: EN **6143/795/1554 (43 layers)**, ZH **3244/789/1576**,
  JA **556/279/557**. Earlier content/order and all English indexed forms are preserved.
- Carry the two measured hot-path changes and the rejected Chinese experiment's negative evidence
  forward unchanged. Historical records below retain their own scope; the earlier scoped 1,417
  checks are not a complete version acceptance. Final local full regression is recorded here
  only after it finishes; remote CI and accepted-package verification remain separate gates.
- User authorized commit/push and automatic Linux Alpha prerelease publication only after this
  exact new commit passes every required remote gate and its own accepted assets are verified.
  Do not substitute the successful 0.9.1 run, an old package or local results. No personal
  installation, input service or configuration is changed by release preparation.

### 0.9.2 final local acceptance — 2026 10 18

- Complete `cargo test --locked --offline --all-features -- --test-threads=1` succeeds:
  **2,313 passed / zero failed / 32 explicit ignores**, **213 unique result groups**,
  zero filtered cases. This is a new complete run, not the prior scoped 1,417 or released
  0.9.1's 2,237. The library contributes 588 passes and two opt-in model ignores.
  Full `japanese_terminal_n_progress` passes all seven cases (257.09 seconds), including
  all nine-pack cases previously omitted from scoped acceptance; `release_japanese_tail`
  passes all eight cases (68.04 seconds). Child-process repetitions are not added again.
- Separately, `scripts/test-linux-ci.sh ui` passes **19/19** required cases: 18 exact
  opt-in panel tests and the single-instance executable launch gate. Each runs against private
  Xvfb/D-Bus/XDG paths; original assertions, test-name checks and per-case deadlines remain.
  These 19 were explicitly ignored in ordinary Cargo and are reported separately, not as
  extra ordinary-suite passes. Three other ignored entries are immutable snapshot child
  entry points invoked by their parent tests. Ten remaining opt-in native/data/settings/model
  entries are not accepted by this local run; their relevant remote gates remain mandatory.
- Strict `cargo clippy --locked --offline --all-features --all-targets -- -D warnings`
  passes in **43.48 seconds**; formatting and diff checks pass. Rust is 1.95.0 on Linux
  7.0.0-38-generic. Heavy checks run serially with one Cargo job, MemoryHigh=2 GiB,
  MemoryMax=4 GiB and MemorySwapMax=0. Xvfb's retained MESA/DRI3 informational messages
  do not prevent any required UI case from passing; no desktop configuration is changed.
- Source-only checks pass: 29 tensor tests, 25 vocabulary-partition tests through the AST
  wrapper, 11 offline-pack shipping tests, 18 CI release-graph tests, 250 audit-document links,
  tensor digest and five-file version consistency. Recovery-time review confirms the same
  three resources, production sources, 201 prior Rust tests, 25 packs/README and SDK bytes;
  Cargo.lock differs only in the project's own version. These are not downloaded-package checks.
- Logs and machine-readable 213-group results are retained in
  `/tmp/suzaku-release-0.9.2.WEHW51/`; historical performance measurements remain separately
  in `/tmp/suzaku-input-performance.RlbOfT/`. The final source digest is
  `7323d4de2864afb9a01006df302f367be8f395818886bd8d921197fab958fa2e`.
  No local result certifies physical keys in the user's applications, a real model, another
  native platform, an installed upgrade or release publication. Exact-commit remote CI and
  accepted-package validation still gate tagging and publication.

### Historical measured local-input hot-path work — 2026 10 16

- Start from `/tmp/suzaku-input-performance.RlbOfT/before-source.tar`, which
  captures the dirty workspace including all three vocabulary follow-ups,
  not clean HEAD, a published package or a new version. Keep vocabulary bytes,
  public model contracts, candidate weights/order, quotas and source provenance
  unchanged. Version/build remains **0.9.1/41**; no commit, push, release,
  installation, personal configuration or input-service operation is performed.
- Retain two narrow leaf optimizations. English computes the current word
  prefix/canonical form once while rendering authored remainders and stops
  immediately after its sixth **unique** output; duplicate remainders do not
  consume a slot. It still performs the existing ordered sentence lookup.
  Japanese replaces repeated linear Word-membership scans and repeated
  Hiragana-to-Katakana allocations with one immutable startup-snapshot index
  of the same Word text, reading and Katakana forms. Set iteration never
  supplies candidate order. Sentence-only entries do not become Words merely
  because they are in the resource; existing aliases shared with a Word retain
  their original classification. This index has a one-time owned-storage cost
  of at most three forms per Word, rather than zero memory overhead.
- Investigate, measure and **withdraw** a third change: Chinese per-decode
  memoization of entry matches at the same normalized byte offset. The
  prototype retained all Exact matches, the original first four Prefix
  matches, consumed byte offsets, 24-wide beam, 64 completions and 5/4 output
  windows. Its reference/evaluation-count tests pass in the experimental
  phase, but semantics-preserving tests alone do not establish a useful
  performance gain. It also adds a bounded temporary offset table and
  per-offset matched-entry vectors to each phonetic decode, albeit released
  at the end of that call and allocated lazily rather than for pure Han input.
  Allocation counts or peak RSS were not measured, so no quantified memory
  saving or regression is claimed.
- The first five alternating release-process pairs, preserved in
  `rejected-memo-comparison.json` and `with-memo-rounds/`, show only nominal
  Chinese mean **140.479 → 137.564 microseconds (-2.08%)** and p95
  **233.154 → 230.097 microseconds (-1.31%)**. This small difference is not
  enough to exclude local timing noise or justify the additional temporary
  storage and complexity. Restore `src/languages/chinese.rs` with an exact
  patch inverse, including removal of the three experimental tests/helpers,
  to the dirty before-image rather than HEAD. `cmp` exits zero and both file
  and archived member have SHA256
  `14bd1536b3323516e87c286c665caa1c4aea0c6added277ebc85da2ec7019172`.
  The existing **3,244** reading assertion and all older source remain intact.
  Preserve phase logs and the rejected benchmark, not the rejected cache.
- In that exploratory with-memo phase, nominal English mean reduction is
  **30.84%**, Japanese builtin **55.44%**, and Japanese with nine packs
  **56.76%**. These are explicitly intermediate measurements, not the final
  retained-build results. Rebuild and replay the final build without the
  Chinese memo separately; keep this rejected-phase report rather than
  replacing it with the newer result. Do not reuse the experimental three
  extra Chinese units or an earlier vocabulary batch's count as final passes.
- Final retained-build results in `comparison.json`, from five new alternating
  release-process pairs on this **Linux 7.0.0-38-generic / Ryzen 7735H** machine:
  English mean **32.780 → 21.710 microseconds (-33.77%)**, p95
  **89.958 → 34.605 (-61.53%)**; Japanese builtin mean
  **223.810 → 102.815 (-54.06%)**, p95 **449.017 → 270.555 (-39.75%)**;
  Japanese with nine packs mean **326.877 → 138.413 (-57.66%)**, p95
  **695.868 → 346.937 (-50.14%)**. These are warm local replay measurements,
  not a universal speedup or a CI timing threshold.
  Chinese, whose source is restored byte-for-byte, is an explicit negative
  control: mean **151.248 → 156.844 microseconds (+3.70% elapsed time)** and
  p95 **254.374 → 266.698 (+4.84%)**. It is observed slightly slower in this
  replay; run-to-run variation is possible, but neither equal performance nor
  Chinese acceleration is established. Unchanged candidate results do not
  imply unchanged execution time. Final post-withdrawal regression and
  preservation pass as recorded below; strict Clippy also passes.
- [The replay example](../../../../examples/input_hotpath_bench.rs) uses public synthetic
  draft prefixes and `XRTabletImeEngine::seed`, not personal history or native
  keys. Reproduce one builtin process with
  `cargo run --locked --release --all-features --example input_hotpath_bench`;
  use `cargo run --locked --release --all-features --example input_hotpath_bench -- --ja-packs`
  for a separate process with nine Japanese packs. Add `-- --vectors` to the
  builtin command or append `--vectors` after `--ja-packs` to output the public
  synthetic vector subsets (328 builtin plus 91 pack vectors, 419 together),
  without native input, personal stores or model requests.
  Each default timed invocation performs two untimed corpus warmups before
  timing 30 corpus replays; five paired runs are an external repetition that
  alternates before/after process order, not five automatic program runs.
  The comparison takes the median
  of per-run mean/p50/p95 summaries, not a confidence interval or a pooled
  statistical-significance result. Builtin English has 130 inputs, Chinese
  107 and Japanese 91; a separate task-owned store loads the same nine Japanese
  packs for another 91 inputs. Across five runs of 30 loops, each build has
  **19,500 English / 16,050 Chinese / 13,650 Japanese builtin / 13,650
  nine-pack Japanese timed samples**. Pack installation and index construction
  are outside the warm timing loop; this does not measure startup latency.
- Freeze [four end-to-end equivalence tests](../../../../tests/input_hotpath_equivalence.rs)
  against the actual saved before-release behavior, SHA256
  `8531802abcde493d889804c1103189ab8f08e89024ea4a966816e5646633ec8d`.
  They were genuinely linked against the saved before-release library and
  pass **4/4** against that baseline, protecting **419 actual complete vectors**
  including text, label, kind, source, score bits and order. In the final
  retained build, both builtin and nine-pack JSONL vector files compare
  **byte-for-byte equal** to their saved before files, and all four replay
  fingerprints match; this is not hash equality alone. English tests
  additionally compare against the original
  rendering loop and count the sixth unique-output stopping point; Japanese
  tests compare indexed membership against the original linear predicate,
  including Word/Sentence aliases and negative Unicode probes.
- Final no-memo regression exits zero: `summary.json` records **1,417 passes /
  zero failures / three existing explicit ignores** in **114 unique result
  groups**. These are **113 integration targets / 829 passes**, plus the
  complete library **588 passes / two ignores** (59.72 seconds). The main
  command runs 112 integration targets without filters; separately, the
  terminal-n `builtin_` selection passes three tests and explicitly filters
  four other cases. Those four are not ignored, accepted or claimed as run;
  neither the full nine-pack terminal-n matrix nor `release_japanese_tail`
  is rerun. The two library ignores are opt-in real-model diagnostics; the
  integration ignore is the English shopping-pack child-only entry point,
  which its parent test actually invokes. The four final equivalence tests,
  two new English units and three new Japanese units are already included.
  Do not add the four before-library checks, the experimental with-memo 88-unit
  run or child-process output again to these totals.
- Final preservation checks pass against the **254-path dirty snapshot**.
  The retained English/Japanese edits and new unit helpers inverse-restore
  their entire original source files; Chinese is byte-identical without an
  inverse. All **201 old test files, including the fourteen earlier vocabulary
  fixtures**, retain their exact input/assertion/golden bytes. The other
  **246 unchanged paths**, **25 JSON packs / three SDK files**, and
  **Cargo.toml / Cargo.lock** meet their fixed before-image checks; these
  overlapping audit categories are not added test counts.
  Three platform-version files were deliberately absent from this selected
  snapshot: `android/app/build.gradle.kts`,
  `src/macos/SuzakuInputMethod-Info.plist` and
  `src/macos/SuzakuPanel-Info.plist`. They separately match fixed commit
  `da7dc6d0f2a265c37b365e994b58cf9183182a84`, not a fictitious archived copy.
  Static checks pass: 29 tensor guards under each of the system and
  Python 3.12/C-locale interpreters, 25 partition guards, eleven shipping
  guards, 250 packaged audit-link checks, formatting and diff whitespace.
  Strict Clippy with `--all-targets --all-features -D warnings` exits zero in
  **43.51 seconds**. This final acceptance retains the measured Chinese
  negative control and all scope limitations; it is not new native, real-model,
  installed-package or release acceptance.
- This is local warm engine work only. It does not establish UI repaint,
  native-keyboard/IBus, application compatibility, startup, real-model latency
  or model-quality improvements. No cross-draft typed-text cache, broader
  decoder search, new candidate capacity or new vocabulary is retained in
  this performance batch. The older sections below retain their complete
  historical content and acceptance scope.

### Unreleased aftercare messages, purchase evidence and packaging — 2026 10 16

- Append to the dirty workspace already containing messaging and appointments,
  not clean HEAD or a new release. English adds **6 contexts / 12 sentences**,
  with unchanged **6,143 indexed forms** and **43 ordered layers**; Chinese adds
  **18 Word readings / 6 contexts / 12 sentences**; Japanese adds **10 Word
  readings / 5 contexts / 10 continuations**. This is **28 CJK readings and
  34 authored sentences**. Latest totals are EN **6,143 / 795 / 1,554**, ZH
  **3,244 / 789 / 1,576**, JA **556 / 279 / 557**. The two earlier batch
  sections below retain their batch-time totals and acceptance records.
- Examples include `i still have the receipt`, `bao'zhuang -> 包装`,
  `gou mai ping zheng zen me ti gon -> 购买凭证怎么提供`, and
  `hoshousho -> 保証書`. 包装 intentionally gains a complete Word; do not
  freeze its former prefix-only vector as though this were not enrichment.
  Related purchase evidence, packaging, return-address and progress requests
  are finite authored utterances, not store policies, warranty/refund
  entitlement, transactions or live progress queries. Existing 退货/退款申请/
  换货/小票还在 and Japanese 領収書/返品/交換/故障/修理 were already covered;
  previously composable Sentence text must not be called new conversion logic.
  No standalone 里/那/把 mapping or broader Japanese morphology is added.
  `henkin` previously only had a Kana fallback; it now gains the independent
  common Word 返金, without an authored context of its own. This intentional
  enrichment is distinct from the protected old return/receipt choices.
- Freeze [English](../../../../tests/daily_english/daily_aftercare_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_aftercare_chinese.rs),
  [Japanese](../../../../tests/daily_japanese/daily_aftercare_japanese.rs),
  [compatibility](../../../../tests/daily_compatibility/daily_aftercare_compatibility.rs) and
  [nine-pack](../../../../tests/daily_aftercare_packs.rs) fixtures before the data append.
  Their respective SHA256 values are:
  `20089c1f78964560a4d031d1e1da29bd1ba01b2b2ea1cf8c1f3099c0a501c898`,
  `865927fb2b0e8cab2ef3ceb92d83883fffc7bf9790aafb8114976a18fdaf0f51`,
  `abb055b2d7c4250157dfd20406665f806f2af9e8103d99c0d12d0df630377c42`,
  `70e53169d7ad9f185146973daeb75064a1a81c11c55248c944c9403b75732576`,
  `f3dac88d26a90af134abce3b549fc74603d61ea4b8a7c09de4925a4e973ca26b`.
- Real before-data language runs give EN **1 pass / 5 gaps**, ZH **1 old-return
  and boundary pass / 5 gaps**, JA **2 passes / 4 gaps**. Keep
  `english-before.log`, `chinese-before.log`, `japanese-before.log` and all
  frozen files under `/tmp/suzaku-aftercare-vocabulary.IoYVld/`.
  The first compatibility invocation mistakenly omitted features and did not compile;
  retain `compatibility-before.log` as failed diagnostic evidence, not a data
  regression. Rerunning with the project's all-feature configuration passes
  **3/3** in `compatibility-before-gpu.log`; no source fix or hidden failed
  invocation is claimed.
  It fixes **18 complete baseline vectors** (9 EN / 5 ZH / 4 JA), plus old
  return/refund/exchange Word and authored-page assertions. The new package
  target has **one old-control/boundary pass / one new-content gap failure**
  in `packs-before.log`; do not count its child result again.
- Fixed requirements cover complete and specifically near-complete spellings,
  six horizontal gaps, short/long safe Unicode prefixes, exact raw text,
  editable selection/reseed, known Han/Pinyin tails, once-only commit/undo,
  protected tokens, unknown input and seven line boundaries. Synthetic
  unavailable/timeout/empty providers must retain the entire local pool.
  Private package workflows use all nine existing Japanese packs in fresh
  processes and task-owned stores, not the user's installation. These are
  engine requirements, not physical-keyboard, native-panel or real-model
  acceptance. No prior batch's counts substitute for this round's scoped
  acceptance.
- Initial after-data focused acceptance: **18 integration targets / 97 passes /
  zero failures**, including all **23 new checks** (18 language / 3 compatibility /
  2 pack workflows). All five frozen fixtures remain unchanged. The eighteen
  sampled complete old vectors retain exact fingerprints, and old return/
  exchange authored pairs remain on page one. Resource/catalog history
  projections pass. Preservation checks pass for the 251-path before-image,
  fourteen inverse-restored paths, 228 other paths, nine previous fixtures and
  five new frozen fixtures; these overlapping categories are not additive test
  counts. Formatting and whitespace pass; 29 tensor guards pass under each of
  the system interpreter and Python 3.12/C-locale interpreter, alongside
  25 partition guards, eleven shipping guards and 250 packaged audit-link
  checks. Focused repeats
  are included once, not added again to the final totals below.
- Final related-integration/library acceptance: **1,408 passes / zero failures /
  three existing explicit ignores**, in **113 unique result groups**:
  **112 integration targets / 825 passes** plus the complete library
  **583 passes / two ignores** (58.18 seconds). The original command exits zero.
  The main invocation runs 111 integration targets without filters; the
  separate terminal-n `builtin_` run passes three tests and deliberately
  filters four other cases. Those four are not ignored, accepted or claimed
  as rerun; the expensive nine-pack terminal-n matrix and
  `release_japanese_tail` target are not rerun. The integration ignore is the
  English shopping-pack child-only entry point, which its parent test actually
  invokes; it is not an unexecuted workflow or an additional pass. The two
  library ignores remain opt-in real-model diagnostics.
  Compared with the previous batch's 102 integration targets, this scope adds
  ten: five new aftercare targets, both English/Chinese parcel targets,
  both English/Chinese shopping-pack targets and `fallback_vocabulary`.
  The initial 97 focused passes and child output are included only once, not
  added again. `summary.json` records the exact 113-group inventory. This is
  scoped engine acceptance, not full-repository, native-input, physical-keyboard,
  real-model, installation or release/remote-CI acceptance.
- Strict all-target/all-feature Clippy with warnings denied exits zero in
  **42.67 seconds**. Final formatting, diff whitespace and byte-preservation
  checks pass: the 251-path snapshot, fourteen inverse-restored paths,
  228 other paths, nine prior fixtures and five new frozen fixtures all retain
  their required bytes. These are overlapping audit categories, not added
  Rust test counts. Static guard counts are recorded above; no failed
  before-data invocation or prior-batch history is removed or reclassified.
- The task's `before-source.tar` deliberately includes both dirty earlier
  batches. Old resource bytes/order/flags are preserved by exact inverse
  append removal before entering the unchanged historical projection chain.
  In particular, removing the two new Chinese blocks restores raw SHA256
  `83c673262924d5e13b67b1d7f2a4770e056b61bd3a7e63eb4cdc9beef80c7f00`;
  the appended Chinese resource is
  `3f09409d89c99b773c5ff8fb746aa5efd7e0bc5942cb9e6e62db5c43923da988`.
  The eighteen Chinese readings and six contexts match the frozen fixture,
  are default Word/no forced separators with canonical apostrophes, and have
  no text, compact-reading, context or sentence collisions against the
  original builtin plus eight Chinese packs. The earlier messaging `renraku`
  reviewed delta and both failures remain historical evidence, not refreshed
  goldens. No language algorithm, ranking formula, capacity, model contract,
  recommended pack/SDK or version file changes. The catalog remains **25 packs
  (8 EN / 8 ZH / 9 JA)** with **16 installed packs including disabled**.
  Version/build remains **0.9.1/41**; no commit, push, release, installation,
  personal configuration or input-service change is made.

### Unreleased appointments, walk-ins and queue fallback — 2026 10 16

- Build on the still-uncommitted messaging workspace, not a clean HEAD or a new
  release. Append English **8 contexts / 16 sentences**, with unchanged 6,143
  indexed forms; Chinese **24 Word readings / 8 contexts / 16 sentences**;
  Japanese **12 Word readings / 6 contexts / 12 continuations**: **36 CJK
  readings / 44 authored sentences**. Current totals are EN **6,143 / 789 /
  1,542**, with **42 layers**; ZH **3,226 / 783 / 1,564**; JA **546 / 274 / 547**.
  These are record counts, not quality scores, live opening times or a booking
  feature. No personal appointment, medical advice or external service is used.
- Explicit records include `do i need to book ahead`, `qu'hao -> 取号` and
  `yoyakuhenkou -> 予約変更`, with near-complete inputs and authored contexts.
  Replace only the proposed related phrase 预计等待时间 with the independently
  missing 取号; retain 取号机 and the other 23 Chinese readings / sixteen
  sentences. Before-data sampling has 去好 as the primary for `qu hao`, not
  取号. Existing 预约/预约时间/营业时间/排队等候/叫号 and related package words
  were already covered. Some longer text could already compose as Sentence;
  new explicit Word classification and own-context continuations must not be
  described as the first ability to enter those characters or new segmentation.
- Freeze six tests each in [English](../../../../tests/daily_english/daily_appointments_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_appointments_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_appointments_japanese.rs). Unchanged SHA256 values:
  `88f75b56182661b0ed443b7801cd96156ff39ab4c29ae3a4bf0063cce4ab14fd`,
  `938cce647e03ab29e20c2a55d985f71eebfadbcf1406eb5a42bfdfbf858e4deb`,
  `46ff636ae16daadcb2334936796ed535f98a1653e0e202bb28c3e7211fa49edf`.
  Real before-data runs give EN **1 pass / 5 data gaps**, ZH **1 old-appointment
  and boundary pass / 5 data gaps**, JA **2 passes / 4 data gaps**. Preserve
  the combined EN/JA `english-japanese-before.log`, ZH `chinese-before.log`
  and frozen files under `/tmp/suzaku-service-vocabulary.3cG9EV/`; there are
  no separate EN and JA before logs for this batch. Data is now appended.
- The new [compatibility target](../../../../tests/daily_compatibility/daily_appointments_compatibility.rs)
  passes **3/3 before data**, preserving **17 sampled complete vectors** from
  the actual current baseline (9 EN / 4 ZH / 4 JA, including messaging).
  Separately require old 预约 primary/Word order and both old appointment
  sentences on page one, the old repair pair within two pages, 营业时间 authors
  on page one, and old Japanese 予約/受付/受付番号 Word anchors. Related pools
  may gain useful choices; do not replace complete old goldens to hide losses
  or promise identical scores for every enriched entry point. In the focused
  after-data run all 17 complete vectors retain their original fingerprints,
  and the old Word, authored-page and raw/protected-input assertions pass.
  The earlier messaging `renraku` delta and its retained failures are unchanged
  historical evidence below.
- Add [two nine-Japanese-pack workflows](../../../../tests/daily_appointments_packs.rs)
  in fresh processes and task-owned stores. They define complete/partial
  appointment-choice reachability, old reservation/reception roots and travel
  authors, exact commits and protected boundaries beside all nine original
  Japanese packs. The before-data run has **one old-control/boundary pass and
  one new-content gap failure** in `packs-before.log`; count each owning test
  once, not its child output. Both unchanged tests pass after the data append.
  They do not alter shipped packages, the 16-pack limit or actual installation.
- The baseline `before-source.tar` in the same audit directory deliberately
  captures the dirty workspace containing messaging, not HEAD's original
  bytes. Inverse append removal restores EN raw SHA256
  `873ed5d19d8ea7074fc145850f1826ea3982d8b3bc1255c4d6fa6933bbd0a5fd`,
  ZH `46f2f6845b4a1f31c8d3fb0bbb4cbd8168b87776e9e41e258db55a56c4a78f86`,
  JA `b03caa4651c054067eeca896b9f09746cd5d1c9d905a7d48a18c4b715ee25736`
  before entering the unchanged older projection chain. Keep old resource
  bytes/order/flags and behavior assertions; count guards only track totals.
- Language algorithms, ranking formulas, model-independent prediction
  contracts, 25 recommended packs (8 EN / 8 ZH / 9 JA), SDK and installed-pack
  limit 16 remain unchanged. Version/build is still **0.9.1/41**; both data
  batches are uncommitted, with no push, release, personal configuration,
  input-service or installed-package change. Complete/specific partials,
  horizontal spacing, safe-prefix scopes, editable adoption/reseed, literal
  once-only commit/undo and synthetic unavailable/timeout/empty fallbacks are
  test requirements, not real-model, physical-keyboard or IBus/panel acceptance.
- Initial after-data focused acceptance: `after-focused.log` records **13
  integration targets / 74 passes / zero failures**. All **five new frozen
  fixtures remain unchanged**: 18 language tests, three compatibility tests
  and two private nine-pack tests, **23 new passes** in total. The four prior
  messaging targets also pass in this invocation. These are included within
  the 74 passes, not extra counts; subprocess results are not added again.
  These focused repetitions are not added to the broader totals below.
- Final scoped acceptance: **1,348 Rust passes / zero failures / two existing
  opt-in model diagnostics ignored**, in **103 unique result groups**:
  **102 integration targets / 765 passes** and the complete library **583
  passes / two ignores** (55.97 seconds). The broad invocation runs 101
  integration targets without filters; a separate `builtin_` terminal-n run
  passes three tests and deliberately filters its four other cases. Those
  four are not ignored, newly accepted or claimed as rerun. In particular,
  this batch does not rerun the expensive nine-pack terminal-n matrix or
  `release_japanese_tail` target; their earlier results are historical only.
  The five new targets and all focused targets are included once in this
  final inventory, not counted again. The audit's `summarize.py` verifies the
  exact target set and last top-level outcomes without double-counting child
  output. Logs are `related-regression.log` and `terminal-n-builtin.log`.
- Strict all-target/all-feature Clippy with warnings denied passes in **48.45
  seconds**. Formatting, whitespace, 29 tensor guards under each of the normal
  and Python 3.12/C-locale interpreters, 25 vocabulary-partition guards,
  11 shipping guards and 250 packaged audit links pass. Exact preservation
  auditing initially catches unintended indentation on three maintained
  counter lines; restore the original eight/twelve-space indentation, not a
  relaxed inverse rule. Final auditing restores all three raw resource hashes
  and 14 maintained source/test paths to the fixed dirty before-image; another
  223 snapshot paths, the prior four messaging fixtures, all five new frozen
  fixtures, 25 packs/SDK and five version files remain byte-identical.
  All 79 maturity cell scores, 69 functions, ten architectures and criteria
  remain unchanged. Builds/tests run serially offline with 2 GiB high / 4 GiB
  maximum memory and no swap. This scoped acceptance does not reuse the prior
  1,729/2,237 totals, claim a full-repository/native/physical-keyboard/real-model
  run, or accept a new release or remote CI. No commit, push or installation.

### Unreleased everyday messaging and arrangement fallback — 2026 10 16

- Start from the published **0.9.1 / build 41** vocabulary. Append authored
  missed-message, later-reply, arrangement-confirmation and feedback examples:
  English **8 next-word contexts / 16 sentences**, with no new indexed forms;
  Chinese **24 Word readings / 8 contexts / 16 sentences**; Japanese **12 Word
  readings / 6 contexts / 12 continuations**. This is **36 CJK readings and 44
  trilingual sentences**, not a new conversion algorithm or model capability.
  Current totals: EN **6,143 forms / 781 contexts / 1,526 sentences**, with
  **41 ordered layers**; ZH **3,202 readings / 775 contexts / 1,548 sentences**;
  JA **534 readings / 268 contexts / 535 continuation records**.
- Examples: `i only just saw your messag` completes the message branch;
  `gang kan dao ni de xiao x` completes 刚看到你的消息 with its authored pair;
  `messe-ji` offers メッセージ and its authored continuations.
  Word adoption/reseeding remains editable before exact submission. These are
  finite fallback examples, not message delivery, personal-history inference,
  a complete dictionary or real-model quality acceptance. No new independent
  Chinese character mapping, including 里/那, is added.
- Freeze six tests each in [English](../../../../tests/daily_english/daily_messaging_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_messaging_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_messaging_japanese.rs) before appending data. SHA256:
  `75dab625bff760b15a37a7f0fc9f7bd875c2deb8de9028ee3364797c498a114a`,
  `95fdf00c55e6c6743c7ceb3ab899a56773d09379bf68ad0ffa81acb510bcdfbc`,
  `f702befea8b205302c06b23e9c3ac863add476d75d91da67064d3ad7f596801d`.
  Before-data runs give EN **1 compatibility pass / 5 gaps**, ZH **1 pass /
  5 gaps**, JA **2 passes / 4 gaps**; all three unchanged fixtures give **18
  passes** after the append. Preserve the before and after logs under
  `/tmp/suzaku-message-vocabulary.03kIAi/`, including `english-before.log`,
  `chinese-before.log`, `japanese-before.log` and the focused after-data runs.
- Separately freeze [39 old complete vectors](../../../../tests/daily_compatibility/daily_messaging_compatibility.rs):
  11 English, 16 Chinese and 12 Japanese. The first after-data run rejects
  `renraku` full-vector equality because the useful new Word 連絡漏れ enters
  index 6, the second page; retain that failed run and the initial frozen
  compatibility file. A second run that removes only the new Word still fails:
  the existing mixed-index formula lowers four old authored sentences by 0.5.
  Preserve `after-focused.log` and `after-focused-reviewed.log`, not just the
  eventual passing run. Review only this exact delta in the new compatibility
  test: require length **10**, exact text/label **連絡漏れ**, kind **Word**,
  source **Local**, score bits exactly **90.0**, and position **PAGE_SIZE = 6**.
  After removing precisely that unique row, require the four old authored
  Sentences at indexes **4/5/6/7** to have actual score bits **77.5/77/76.5/76**.
  Add exactly 0.5 to only those rows for the inverse comparison; the old
  fingerprint **0xbb39602e6bdd4216** must then match. Old text, labels, kinds,
  sources and order remain, including first-page text/order, not unchanged
  scores for these four Sentences. The other **38 vectors remain identical**.
  The reviewed compatibility target then passes **3/3** in
  `compatibility-reviewed-weights.log`. No old golden is refreshed; do not
  describe all four new fixtures as unchanged or generalize this exception.
- Cover full/specific-partial spellings, case/apostrophes and horizontal spaces,
  explicit once-only commit/undo, adoption/reseed, exact literal drafts,
  protected/unknown tokens and seven line boundaries. Synthetic unavailable,
  timeout and empty providers preserve complete local pools before/after polling.
  Long-prefix checks retain each language's existing supported/unsupported scope;
  they are not physical-keyboard, IBus/panel or real-provider acceptance.
- Preserve all prior resource bytes/order/flags. The catalog's new inverse layer
  removes only this append and restores the released 0.9.1 raw data before
  entering the unchanged older projection chain. Existing count guards only
  maintain current totals; old behavior assertions and capacities are retained.
  No production conversion/ranking change accompanies the data; language source
  changes only maintain test counts. The model-independent protocol, **25 packs
  (8 EN / 8 ZH / 9 JA)**, SDK and **16 installed-pack limit**, including disabled
  packs, remain unchanged. Version/build stays **0.9.1/41**; no commit, push,
  release, installation, personal configuration or input-service change.
- The expanded regression also catches one stale current-total guard in
  `chinese_compound_boundaries`: the isolated one-reading pack gives **3,203**
  active readings after this append, not the old **3,179**. Preserve that failed
  parent/child output in `related-regression.log`; change only that total.
  The same 21 input boundaries, all payload assertions and original test limits
  remain unchanged. The exact inverse audit includes this metadata edit.
- Final scoped acceptance: **1,729 Rust tests pass / 0 remaining failures / 5
  existing explicit ignores**, across **156 unique result groups**. These are
  **155 integration targets / 1,146 passes** and the complete library **583
  passes / 2 opt-in diagnostics ignored** (56.85 seconds); the other three
  ignores are subprocess-only English pack snapshot entry points exercised by
  their owning parent tests. The broad invocation covered 154 integration
  targets and retained its stale-total failure; the exact repaired boundary
  target and the separate 15-test resource suite then pass. Replace that one
  failed target result, do not count its child output or focused repeats twice.
  `summarize.py` in the audit directory checks the exact target inventory and
  every final top-level result. This is not one all-green monolithic invocation
  or a full-repository/native acceptance claim.
- Strict all-target, all-feature Clippy with warnings denied passes in **41.75
  seconds**. Formatting, whitespace, 29 tensor guards under each of the normal
  and Python 3.12/C-locale interpreters, 25 vocabulary-partition guards, 11 pack
  shipping guards and 250 packaged audit links pass. Exact inverse checks restore
  all three released raw JSON hashes and 14 maintained source/test paths;
  the three language fixtures retain their original bytes. The reviewed
  compatibility file is `e624bda30aa7f855935e0537123c785ca35014619fe80552969e099c7b1b0dda`;
  reversing only its documented addition/weight assertions, import and test name
  restores original frozen `6477a22ad63da5a5ef5f32ab56d5d636570a84f7fc915f457cb3d4e1199d8712`.
  Builds and tests are serialized offline with 2 GiB high / 4 GiB maximum memory
  and no swap. All 79 tensor cell scores, 69 functions and ten architecture domains
  remain unchanged. No personal installation, actual keyboard, real-model,
  remote CI or new package/release acceptance is implied.

### 0.9.1 source candidate — 2026 10 15

- Cargo version **0.9.1**, synchronized Android/macOS build **41**. Include the
  daily belongings/borrowing and independent Chinese 借/还/给/书/拿/放/带/用/
  过/完/回/找/到/家/这/本 readings, without adding builtin 里/那 or template
  sentences for character composition. Compared with the 0.9.0 source record,
  include sharing as well: **88 Chinese / 36 Japanese readings and 132 authored
  sentences/continuations**; EN indexed forms remain 6,143. Current EN/ZH/JA
  totals are **6143/773/1510**, **3178/767/1532**, **522/262/523**.
- Include narrowly scoped candidate-mixer/source fixes for partial-word
  sentence slots, displaced root Prefix contexts and visible compound Prefix
  Words extending real finished branches. Preserve source data and prior
  regression evidence; all formulas, final limits and model contracts remain.
  Versioned acceptance results are appended after execution, not inferred from
  the historical per-batch results. No personal install or service changes.
- The first full versioned Rust run found a real compatibility regression in
  the unchanged study-pack partial-reading test: `きょうかし` still generated
  both 教科書 sentences, but borrowing Word additions pushed the second to
  position 7. Preserve that failure and every old first-/later-page assertion.
  Only a unique strict whole-reading Word that corrects the greedy first word
  (not merely extending it) may share the extra sentence-slot policy, with
  its own two authored sentences already in the actual pool. Incomplete ASCII
  probes and competing whole-reading Words do not qualify. Existing
  `kyouyu`, `ほぞんさ` and transit later-page rules remain unchanged.
  No search, Word order, weight formula, four-sentence generation cap,
  six-slot page, twelve-candidate limit or model protocol is increased.
  The frozen new study regression `b2a5ba8c…` first fails on that exact
  second-sentence page assertion, then passes unchanged for Kana, Romaji,
  uppercase and horizontal-space input, preserving Word order/weights,
  literal commits and model competition. Its initial missing `kind` field
  was a new-test compilation error, corrected before the final red fixture.
  All **41 tests across five affected Japanese targets** pass. This scoped
  rerun is not added again to the final full-version counts below.
- Final versioned local acceptance: **2,237 Rust tests pass / 0 fail / 32
  explicitly ignored**, across **198 result groups**, using the unchanged
  complete all-features suite and serial test execution. Strict all-target,
  all-feature Clippy passes with warnings denied (**41.33 seconds**). The
  private Xvfb/DBus UI gate passes **19/19** (18 panel cases plus the executable
  single-instance launch gate); multilingual glyph rendering reports no missing
  glyphs. The executable reports `suzaku-map 0.9.1`. Earlier full-run and fixture
  failures above remain recorded; focused repeats are not double-counted.
  Version/build/resource totals, formatting, tensor guards, CI graph, vocabulary
  partition, shipping, 250 packaged document links and inverse-byte preservation
  checks pass. Builds/tests run serially with 2 GiB high / 4 GiB maximum memory,
  no swap and no OOM. This is local source/private-UI acceptance, not a new
  personal installation, physical-keyboard/model-quality claim or substitute
  for this exact clean commit's remote native/container/package gates.
- The 0.9.0 source commit `04ddfcc` remains unaccepted: its CI run
  `38385254322` failed the native core deadline. Parent `ef0e920` later passed
  run `38709250004`, but that success does not accept this new version. Await
  this exact clean commit's complete CI, accepted artifacts, manifests,
  checksums and container install/upgrade/removal gates before publishing any
  annotation tag or downloadable Linux Alpha prerelease. Do not reuse old
  artifacts or relabel the 0.9.0 failure.

### Unreleased Chinese compound-branch continuation sources — 2026 10 15

- Follow the previous bare-homophone repair into composite inputs, using only
  an isolated optional `na -> 那` pack. With the pack enabled, `na guo lai`
  still displayed the old Word 拿国来得及吗, but lost its two already authored
  continuations before final pagination. Keep the original before/after probe
  and twelve-choice baseline. Do not dismiss source loss as ordinary list
  truncation or add builtin 那 before resolving broader compatibility.
- Add private `DecodedPinyin.finished_count`, captured after finished-path
  deduplication/take-five and before Prefix completions. Preserve the public
  vector API, search body, ordering, beam/completion limits and literal-tail
  recovery; attaching a frozen prefix preserves the count. A Sentence-kind
  Prefix is not a finished path, so kind and display position alone are not
  accepted as provenance.
- Recover only an already visible Word beyond the old five-source window,
  when the primary is a dictionary Word and an actual secondary finished
  Sentence is its strict textual prefix. Reuse existing authored-tail matching
  and suffix preservation, append after all prior mixed results and deduplicate.
  No primary-Word anchor, substring-only match, missing/early/extra decode path
  or inferred reading. There are still at most four visible Prefix completions;
  source availability expands narrowly, not the final six/twelve slots or
  model/native budgets. No data, outer mixer, normalizer or protocol change.
- New fixture initially had a compile-only error comparing Lexicon without
  PartialEq; retain it and compare serialized values instead. An initial
  six-test run then gave **three passes/three failures**: two source gaps and
  a separate long `na ben shu gei ni` alternative absent from the full twelve
  slots. That long unadopted branch remains unresolved. Preserve the failure,
  narrow the direct-composition promise to three smaller cases, and explicitly
  test selecting 那 / 那本书 then reseeding and continuing 给你. This is a
  different supported engine workflow, not a fix for the long full-Pinyin
  branch, real key events or an IBus/panel adoption acceptance.
- Before production edits, re-freeze the six-test scoped fixture at SHA256
  `3d153439b8ee0948130db231377817d1bb993b7f14bd2394c8ece746c69526b9`:
  **four compatibility passes/two source-gap failures**, then **six unchanged
  passes** after the repair. Enabled/disabled fresh processes use only owned
  temporary stores. All five old Words, six old authored Sentences and the
  literal for `na guo lai` remain selectable/committable within twelve slots
  across contiguous/separated/apostrophe/uppercase/tone spellings; preserve
  primary100 and relative old Word order, not their old scores/page positions
  after adding an optional homophone. New 那 branches are not all promised
  visible in a full pool. Thirteen unchanged disabled vectors and all thirty
  prior reference vectors remain. Cover 那本书/我要那本书/我那, selected-Han
  horizontal-gap preservation, short/long Unicode prefixes, explicit once-only
  commit/undo, raw text, quotes/numbers/wrong splits/tokens/seven line boundaries
  and unavailable/timeout/empty synthetic providers before and after polling.
- Three new unit tests cover real finished provenance versus Sentence Prefix,
  wrong kinds, primary/substrings/equal/early exclusions, and boundary-prefix
  recovery/empty/overlong metadata. Focused validation: new six, prior seven
  source tests, prior nine reference tests, all five old/new displaced helper
  tests and the metadata unit pass. Repeated focused runs are not added to the
  later scoped acceptance total.
- A reversible source projection restores the exact pre-fix file, including
  the old search body, wrapper semantics, assertions and bare-source repair.
  Three language data files, outer mixer, old twelve character/daily fixtures,
  prior source fixture, 25 packs/SDK and their limits remain unchanged. Chinese
  stays **3,178 readings / 767 contexts / 1,532 authored sentences**; EN/JA,
  version/build **0.9.0/40**, personal installation and release follow-up stay
  unchanged. Builtin 那, the separate 里/lian segmentation risk and broader
  multi-branch capacity work remain deferred. No maturity-score increase or
  full-repository/native/physical-keyboard/real-model/remote-CI claim.
- Review found the original boundary checks exercised bare `na`, not compound
  tails. Add a separate one-test fixture without changing the frozen six:
  SHA256 `5e39895df5dd90d314f6dde0d035570d2554d879746e64505ce5efe6fd7981ea`.
  In a fresh enabled-pack process, 21 compound quote/numeric/token/line inputs
  keep literal byte-exact once-only commits and undo, without borrowing the
  six bare compound sentences. Require a unique completion marker to reject
  accidental zero-test child runs. This test passes in 0.04 seconds; it does
  not promise every converted alternative preserves every symbol or that all
  URLs are categorically unconvertible.
- Final scoped acceptance: **1,052 passes / zero failures / two existing
  opt-in model diagnostic ignores**, in 63 top-level result groups. The main
  run covers 61 affected integration targets/468 passes and the full library/
  583 passes with two ignores (58.78 seconds). The review-added independent
  boundary target adds one pass after that run; together these are 62 affected
  integration targets, not a claim that the added test ran in the earlier
  invocation. Focused six/seven/nine/helper repeats are not double-counted.
  Strict all-target Clippy, including the added boundary target, passes in
  1m 06s. Formatting/diff, source/resource/fixture preservation, 29 tensor
  guards under each of two Python/locale configurations, 11 shipping guards
  and 250 packaged audit links pass. Independent read-only reviews found no
  blocking implementation/test issue and prompted the extra boundary test;
  all deferred risks above remain open.

### Unreleased Chinese displaced continuation sources — 2026 10 15

- Repair an existing source-selection gap before adding more homophones. For
  a complete, single authored reading with at least two distinct exact Words,
  recover only Words among the original first four root Prefix choices that
  are actually visible beyond the decoder's old first-five source window.
  Use each whole Word's own existing authored context, append after all old
  mixed output, and deduplicate. Do not borrow the fifth mixed extra, later
  finished paths, inferred compact multi-syllable readings or arbitrary words.
- Existing bare `ta / hao / you` now recover the two authored sentences for
  `太好了 / 好久不见 / 优先级`. Their old primary, seven Word choices' relative
  order/labels/source/score bits and literal remain. The added Sentence pair
  intentionally uses normal first-page sentence slots; affected complete
  vectors and page positions are not claimed unchanged. Final 6/12 page/list,
  beam and completion limits remain, but the bounded source set expands as
  described. No decoder, normalizer, candidate-mixer or model protocol change.
- Freeze seven engine tests at SHA256
  `6b435ad0f573c7bc855ad5c82b0b6fbc7839b6b8ce658af7e3fca5acde1f7c8b`:
  actual before **three compatibility passes/four source-gap failures**, then
  **seven unchanged passes** after the production fix. Thirteen independently
  sampled old full vectors, plus all thirty prior reference vectors, remain
  protected. Test case/tone and trailing horizontal spacing, Word adoption and
  reseeding, explicit once-only commit/undo, raw input, protected tokens,
  quotes/numbers/seven line boundaries and unavailable/timeout/empty synthetic
  models. These do not certify physical keyboards or real providers.
- A private optional `na -> 那` test pack, enabled/disabled in fresh processes,
  proves the original 闹钟 Word's two authored sentences stay reachable after
  an added homophone. No personal store, service or installation is used.
  Builtin 那 is still deferred pending composite-input compatibility; this is
  not full 那 support. The separate 里/`lian -> 里安` segmentation risk remains
  unresolved, without changing old snapshots or introducing a syllable rule.
- Three new helper tests cover distinct exact texts, visible Word provenance,
  original four-Prefix budget, exclusions and stable mixed-output prefixes.
  Initial helper run was **two passes/one new-test assertion failure**: the
  test incorrectly treated engine-deduplicated output as raw mixed output.
  Preserve that diagnostic; correct only the new assertion to the actual old
  five-Word prefix, without changing production or the frozen seven-test suite.
  All three helper tests then pass. Broader scoped acceptance is recorded below,
  separately from these focused results.
- Chinese remains **3,178 readings / 767 contexts / 1,532 authored sentences**;
  all three data files, six older character fixtures, six daily fixtures,
  old behavior assertions, 25 optional packs and SDK stay byte-identical to the
  pre-fix workspace. Version/build **0.9.0/40**, release follow-up and personal
  installation stay unchanged. No new node or maturity-score increase.
- Scoped engine acceptance: **1,042 passes / zero failures / two existing
  opt-in model diagnostic ignores**, in 61 top-level result groups. All 60
  affected Chinese/shared-resource/nine-cohort pack/fallback/input-edge/
  long-draft/prediction/preference integration targets give 462 passes; the
  full library gives 580 passes and two ignores in 55.44 seconds. The new
  seven engine and three helper tests are included once, not added again.
  Strict Clippy then found only a complex tuple type in the new fixture.
  Preserve that failure and replace the declaration with a `SourceCase` type
  alias; no input, assertion, expected vector or production byte changes.
  Removing only this declaration refactor restores the exact frozen fixture
  SHA above; final file SHA is
  `92a957098500685c792fa6253133e910ae4ec9c1c45d537789685791ff4e6fd9`.
  Post-alias the same seven tests pass again (not double-counted), and strict
  all-target Clippy passes in 28.79 seconds. Formatting/diff checks and raw
  preservation checks pass; 29 tensor guards under each of two Python/locale
  configurations, 11 shipping guards and 250 packaged audit links also pass.
  Two independent read-only reviews found no blocking implementation or
  test-provenance issue; documentation review retained the deferred risks.
  Scoped Rust results do not substitute for full-repository, native,
  real-model, cross-platform or exact-commit CI acceptance.

### Unreleased basic Chinese reference/classifier readings — 2026 10 15

- Final scope is just `zhe -> 这` and `ben -> 本`, two independent Word
  mappings. Chinese becomes **3,178 readings / 767 contexts / 1,532 authored
  sentences**. No new contexts or canned phrases. Known readings compose
  `这本书 / 我用这 / 我拿这本书 / 这本书给你 / 我有这本书` as Sentence spans.
  `这个 / 这边 / 那边 / 在哪里 / 本周 / 本地 / 本地模型` are existing Words
  and remain compatibility controls, not new claims.
- The planned `li -> 里` / `zhe -> 这` / `na -> 那` scope was not accepted.
  Read-only source review found that a second `na` Exact would move the old
  闹钟 completion outside the five-path authored-continuation source window;
  defer 那 rather than lose its two old sentences. The reduced 里/这 experiment
  used frozen fixture `221557dc...`: pre-data two passes/seven gaps, then
  **eight passes/one real regression**. Existing `an -> 安` made bare `lian`
  become `里安` Sentence primary instead of the exact prior 联想 candidate
  vector. Keep that failure and the separate failing boundary-unit experiment.
  A general syllable-prefix restriction would also change existing `xian /
  nian / qian` splits and require explicit-tone/pack compatibility work; it was
  **not implemented**. Restore exact pre-data resource SHA
  `a829f6ae589bc865225513e4dc5c5ede957bbb39307e7a9432973f13b254ead0`
  and the original decoder before choosing the two final mappings. 里 and 那
  remain unresolved follow-up work; neither bug is reported as fixed. The
  experimental unit is not left failing or ignored in the shipped source;
  its original code/log remains with the task evidence. The final old-vector
  guard still detects that 里 regression, without updating its golden value.
- Independently sample 本-related inputs and old ambiguity vectors before data,
  then freeze nine final tests at SHA256
  `883952a3afd704129d6ebbcae57f60ac220e9f6dcb8f7aa5dd5752c098605c6a`.
  Final pre-data **two compatibility passes/seven content gaps**; append only
  这/本 and maintain totals: **nine passes unchanged**. Thirty complete old
  candidate-vector fingerprints include `lian / xian / nian / qian / na /
  na guo lai`, shorter prefixes, prior six characters and sensitive pagination.
  Original 闹钟 and 本地模型 sentence pairs, complete homophones, decoder-four
  word order and separately weighted old extras stay selectable. Bare exact
  这/本 intentionally precede broad completions; do not promise unchanged
  score/page/primary for those bare or newly completable partial inputs.
- Cover selection/reseeding of 这/本 and 这本书 followed by known readings,
  exact horizontal gaps and Unicode frozen prefixes, mixed `这ben shu /
  我拿zhe ben shu / 本shu`, once-only commit/undo, raw input, case/tone,
  quotes/numbers, wrong splits, protected tokens/seven line boundaries and
  unavailable/timeout/empty synthetic models. These are engine-level tests,
  not physical-keyboard or real-provider acceptance.
- Prepend a raw projection restoring the exact pre-data SHA above; all old
  hashes/windows/assertions remain. Five older character fixtures update only
  their current total `3176 -> 3178` (current SHA prefixes `e4623656...`,
  `55a090d7...`, `e5de6786...`, `d49159ec...`, `396bc3d9...`). Add two flows to
  the same nine 16-pack cohorts without changing old cases or quotas. Prior
  reading/flag/context bytes, EN/JA resources, six daily fixtures, 25 packs/SDK,
  production algorithms, weights, budgets and model/host protocols remain.
  Chinese production source only maintains a unit-test total. Version/build
  **0.9.0/40**, personal installation and release follow-up stay unchanged.
  Local scoped validation does not substitute for full-repository, native,
  real-model, cross-platform or exact-commit CI acceptance.
- Final scoped acceptance: **1,032 passes / zero failures / two existing opt-in
  model diagnostic ignores**, in 60 top-level result groups. All 59 affected
  Chinese/shared-resource/nine-cohort pack/fallback/input-edge/long-draft/
  prediction/preference integration targets give 455 passes; the full library
  gives 577 passes and two ignores in 66.59 seconds. The nine final reference
  tests are included once. The rejected 里 experiment and boundary-unit red
  result are not counted as acceptance. Independent implementation/documentation
  reviews confirm preservation and accurately deferred risks. Strict all-target
  Clippy passes in 42.37 seconds. Formatting/diff and byte-preservation checks,
  29 tensor guards under each of two Python/locale configurations, 11 shipping
  guards and 250 packaged audit links pass.

### Unreleased basic Chinese arrival/home readings — 2026 10 15

- Append just two independent Word mappings, `dao -> 到` and `jia -> 家`, after
  the result-character window. Chinese becomes **3,176 readings / 767 contexts /
  1,532 authored sentences**, without new contexts or canned phrases. Known
  readings now compose `找到 / 我找到 / 我找到书了 / 拿到书 / 我的家 / 你的家`
  as Sentence conversions. Preserve existing `拿倒水` beside new `拿到书`.
  `到家 / 回家 / 到了 / 我家 / 家人` were already dictionary Words; `找到了 /
  带到家 / 回到家 / 我到家了 / 我回家` already had composite paths. They are
  compatibility controls, not newly claimed abilities. Missing `里 / 这里`
  readings still constrain arbitrary composition; this is not a full dictionary,
  tone disambiguation or semantic repair.
- Sample the actual pre-data engine and freeze nine tests at SHA256
  `b9b55f2a8f307682df527ae5062a49199854d62d8d297c377c7b67a652642651`.
  Before data: **two compatibility passes / seven content-gap failures**.
  Append only two rows and maintain current totals: **nine passes unchanged**.
  Sixteen real complete candidate-vector fingerprints protect shorter prefixes,
  prior four characters, `hai mei zhao da`, `到家hou` and earlier ambiguous
  inputs, including text/label/role/source/score bits/order. Bare exact 到/家
  intentionally precede old broad completions. Preserve decoder-four relative
  order plus the separately weighted fifth mixed word; all old choices remain
  selectable, without freezing their old bare-prefix score/page. Full compounds
  and original sensitive Word/sentence pairs remain selectable and committable.
- Test adoption/reseeding of 到/家 followed by known readings: contiguous
  `到家 / 家人` are existing Words, while literal internal horizontal gaps
  produce Sentence spans and remain exact. Mixed `拿dao / 回到jia / 到jia`
  reaches the correct Sentence/Word role; the latter reuses 到家's existing two
  authored continuations. Cover Unicode frozen prefixes, once-only commit/undo,
  raw input, uppercase/tone spelling, quotes/numbers, wrong splits, protected
  tokens/seven line boundaries and unavailable/timeout/empty synthetic models.
  Selection/reseeding does not claim actual physical-keyboard or provider QA.
- Prepend a raw preservation projection restoring exact pre-data Chinese SHA
  `927b8940451a0e2d585ed35b8acd3634c8ea21d3e7162d0e06c79a4340c28ea4`.
  Keep all prior projection hashes, append windows, reading/flag/context bytes
  and behavioral assertions. Four older character fixtures maintain only their
  current total `3174 -> 3176` (current SHA prefixes `d4f82378...`, `a8136e13...`,
  `d02c25bd...`, `0510d1d0...`). Add two flows to the same nine 16-pack cohorts
  without changing old cases or quotas. EN/JA resources, six daily fixtures,
  25 packs/SDK, production algorithms, weights, budgets and model/host protocols
  stay unchanged; Chinese production source only updates a unit-test total.
  Version/build **0.9.0/40**, personal installation and release follow-up remain
  untouched. Scoped validation below does not substitute for full-repository,
  native input, real-model, cross-platform or exact-commit CI acceptance.
- Scoped acceptance: **1,023 passes / zero failures / two existing opt-in model
  diagnostic ignores**, in 59 top-level result groups. All 58 affected Chinese,
  shared-resource/nine-cohort pack/fallback/input-edge/long-draft/prediction/
  preference integration targets give 446 passes; the full library gives
  577 passes and two ignores in 57.54 seconds. The nine new tests are included,
  not counted again. Independent read-only implementation and documentation
  reviews confirm raw preservation, candidate roles and bounded claims.
  Strict all-target Clippy passes in 46.92 seconds. Formatting/diff checks,
  byte-preservation checks, 29 tensor guards under each of two Python/locale
  configurations, 11 shipping guards and 250 packaged audit links pass.

### Unreleased basic Chinese result/return/find readings — 2026 10 15

- Append `guo -> 过`, `wan -> 完`, `hui -> 回`, `zhao -> 找`: three missing
  independent readings and one homophone, all Word records. Chinese becomes
  **3,174 readings / 767 contexts / 1,532 authored sentences**. No new contexts
  or canned phrases. Known readings compose `用完 / 我用完 / 我回去 / 我找书 /
  回来 / 回去 / 我用过 / 放过去` as Sentence conversions. `guo` retains its
  original `国` primary even with tone digits; `过` is deliberately selectable,
  not a semantic or tone-based replacement. Full `na guo lai` remains the
  existing `拿过来` Word primary; mixed `拿guo lai` keeps `拿国来` Sentence
  primary and additionally offers that existing Word.
- Sample actual pre-data runtime and freeze nine new tests. Initial fixture
  SHA `3a81d136c60468ecbf6f2b7871d8d6efd6536d0e3ab0b3d4c91ea6b24514edf8`
  gave two compatibility passes/seven gaps before data, then eight passes/one
  failure: its spaced `用完 还给你` expectation wrongly assumed a whole Word
  and continuous whole-phrase authored context. Restore exact pre-data Chinese
  SHA `5e5bf32538490c988b7116bf3dfafcf0c4e63228ea2a235e95c96d13db72949f`
  and independently sample no gap, space, Tab and ideographic space. The old
  engine already classified the spaced result as Sentence, with its original
  tail suggestions rather than that whole-phrase pair. Correct only the new
  fixture to those observed roles; retain both failure and diagnostic logs.
  Re-freeze SHA `4b7217019cafc0add8e3da73a95640ab7e81e11fe68d204714461b05f5f4309f`:
  pre-data **two compatibility passes/seven content gaps**, then append just
  four rows: **nine passes unchanged**. The diagnostic is not acceptance.
- Twelve pre-data full vectors preserve short prefixes and `wo jie ni /
  shi yong / haimeishu / huan ge`: text, label, role, source, score bits and
  position. Existing decoder-four words keep relative order; separately
  weighted mixed extras and all five old broad choices stay selectable, not
  necessarily on their old page or score. Full compounds/homophones retain
  primary choices; `还没找到` and its two authored sentences remain first-page
  choices alongside new decoded `还没找大`. Missing `到` / `家` independent
  readings still limit arbitrary composition; this is not a complete dictionary.
- Test selection/reseeding after conversion, exact horizontal gaps and Unicode
  frozen prefixes, mixed `我还没zhao到`, once-only commit/undo, literal fallback,
  case/tone compatibility, quotes/digits, bad splits, protected tokens, seven
  line boundaries and unavailable/timeout/empty synthetic models. No physical
  keyboard or real-provider claim. Add four flows to the same nine 16-pack
  cohorts without changing their original cases or quotas. Prepend a new raw
  projection restoring the exact pre-data SHA; all old projections stay intact.
- Preserve prior reading/context bytes, EN/JA resources, six daily fixtures,
  25 packs/SDK and production algorithms. Only current-total assertions in the
  Chinese unit/resource tests and three older character fixtures change
  `3170 -> 3174`; their fixed append windows and behavioral expectations do not.
  Those three fixture SHAs now start `d8150e26...`, `dbcbc2cf...`, `c8d1728d...`.
  Version/build **0.9.0/40**, personal installation, model/host protocols,
  budgets, weights and release follow-up stay unchanged. No local result substitutes for
  full-repository, native keyboard, cross-platform or exact-commit CI acceptance.
- Scoped acceptance: **1,014 passes / zero failures / two existing opt-in
  model diagnostic ignores**, in 58 top-level result groups. All 57 affected
  Chinese/shared-resource/nine-cohort pack/fallback/input-edge/long-draft/
  prediction/preference integration targets give 437 passes; the full library
  gives 577 passes and two ignores in 55.99 seconds. The nine new tests are
  included, not counted twice. Two independent read-only reviews confirm data
  preservation, corrected spacing expectations and bounded capability claims.
  Strict all-target Clippy passes in 41.46 seconds. Formatting/diff checks,
  byte-preservation checks, 29 tensor guards under each of two Python/locale
  configurations, 11 shipping guards and 250 packaged audit links pass.

### Unreleased basic Chinese everyday-action readings — 2026 10 15

- Append four independent Word mappings: `na -> 拿`, `fang -> 放`, `dai -> 带`,
  `yong -> 用`. Chinese becomes **3,170 readings / 767 contexts / 1,532 authored
  sentences**, without new contexts or canned phrases. Known readings can compose
  `我拿书 / 我放书 / 我带书 / 我用书`, `拿给你` and `用一下` as Sentence conversions.
  Adopt an action then continue known readings, preserve horizontal gaps and
  Unicode frozen prefixes, and reach existing Word/context pairs from mixed
  `我明天dai lai huan ni` and `先fang我这里保管`.
- Sample real engine output before data, then freeze nine independent tests at
  SHA256 `8f0267a3a3ae68c2e11446868365d95b9d9a2a1b057c155780fcf884797260fa`.
  Pre-data: **two compatibility passes / seven content-gap failures**. Append
  only the four rows and current-total maintenance: **all nine pass unchanged**.
  Ten original full candidate-vector fingerprints protect shorter prefixes and
  the prior `huan ge` / `haimeishu` behavior, including text/label/kind/source/
  score bits/position. Full homophones stay primary; old broad decoder-four
  words retain relative order and all five prior choices remain selectable.
  The separately weighted fifth mixed word is not confused with decoder order.
- Exact bare actions intentionally precede old broad completions. Preserve
  `我防水` alongside new `我放书`, and `用一下就还` alongside new `用一下`;
  sensitive partials retain words, authored sentences and exact original text
  within the existing 12 choices, not necessarily their old score/page/primary.
  Complete `那边 / 哪个更好 / 哪天方便 / 放心 / 方案 / 代码` and the four
  `shi yong` homophones keep their original primary/order expectations. This is
  not tone disambiguation, a mapping of `na` to 哪/那, or arbitrary Pinyin:
  missing independent readings still constrain composition; `拿guo lai` is not
  promised to become 拿过来. Engine selection/reseeding is not physical-key QA.
- Check exact word/sentence/literal roles, once-only commit/undo, uppercase/tone
  compatibility, seven horizontal endings, quotes/numeric punctuation, wrong
  splits, protected tokens/seven line boundaries and unavailable/timeout/empty
  synthetic providers. Add four flows to the original nine 16-pack cohorts,
  retaining their existing cases and quotas. An exact raw projection restores
  pre-data Chinese SHA `96852c00402fc799dda6d273c2b1bb26443d75899ee7177edc55b661c6fd5836`.
  Every previous reading/flag/context byte, English/Japanese resource, six daily
  fixtures, 25 packs and SDK remains. The two older character fixtures only
  maintain the current total `3166 -> 3170`, not their behavioral assertions or
  fixed append windows (current SHAs `6bb6646e...` and `a00ec3f4...`). Chinese
  production code only updates its unit-test total; the previous mixer and
  provenance/pagination implementation is byte-identical to the turn baseline.
  No weights, budgets, model/host protocols, preferences, version/build
  **0.9.0/40**, personal installation or release-follow-up changes.
- Final scoped acceptance: **1,005 passes / zero failures / two existing
  opt-in diagnostic ignores**, in 57 top-level result groups. All 56 affected
  Chinese/shared-resource/nine-cohort pack/fallback/input-edge/long-draft/
  prediction/preference integration targets give 428 passes; the full library
  gives 577 passes and two model-diagnostic ignores in 55.51 seconds. The nine
  new tests are included, not counted twice from red/green runs. Strict all-target
  Clippy passes in 39.49 seconds. Formatting, exact-byte preservation, 29 tensor
  guards in each of two interpreters, 11 pack-shipping guards and 250 packaged
  links pass. Logs are in `/tmp/suzaku-basic-actions.BhebGL/`. This is not all
  workspace integration/binary targets, native GUI/physical keyboard, real-model,
  cross-platform, latency or remote CI/package acceptance; earlier 996/484/524/
  1,055 totals are not reused. No commit, push, installation or service change.

### Unreleased basic Chinese giving/book readings — 2026 10 15

- Append only `gei -> 给` and `shu -> 书` as Word readings. Chinese now has
  **3,166 readings / 767 contexts / 1,532 authored sentences**; no authored
  context or sentence is added. Reuse known readings for `给你`, `给我书` and
  `我给你书`, adopt `书` then continue `gei ni`, and adopt `借` then `shu` to
  obtain the existing Word `借书`. Mixed `用完还gei ni` can reach the existing
  Word and authored continuations. Preserve Han spacing, raw text, case/tone
  compatibility, protected tokens, numeric punctuation and seven line boundaries.
  This is finite composition, not semantic generation or tone disambiguation.
- Exact `gei/shu` intentionally precede old broad completions; all previous
  broad words remain selectable within 12, with the original decoder words in
  their relative order. Do not promise unchanged mixed-extra positions or scores.
  Complete compounds and `结束` before `借书`, `hai/jie/huan`, six real before-data
  candidate-vector fingerprints and `huange/huan ge -> 换个说法` stay protected.
  Defer `ge -> 个`: it would introduce finished `还个` ahead of that old partial.
  `书ji -> 书籍` and arbitrary giving tails are not promised by these two rows.
- Record the initial test-label mistake rather than hiding a failed run:
  the first fixture SHA `89a0fcd6366839ac42669bafe415f8c4b89d500c8c9d766cd4e42c7ad4920208`
  passes eight and fails one after data. It incorrectly identifies `蔬菜` as the
  fourth decoder word, whereas both pre-data output and source identify `水果`
  there and `蔬菜` as a separately weighted extra. Correct only that new tuple,
  retaining all five old words and the relative-order assertion; independent
  review confirms the correction. Restore exact pre-data resource SHA
  `49fd40d87d1fff86290249d47b883106178da9a4a8b1630f76a174ab33c2dd14`,
  re-freeze SHA `bccc744c11aec6fa71cc2ea527091b3fb24358a91db5d96e72d64f1bca36fd2a`,
  and rerun: **two compatibility passes / seven missing-content failures** before
  the append, **all nine pass unchanged** after it. Initial and corrected logs
  are retained separately in `/tmp/suzaku-basic-giving.EFG66M/`.
- Expanded validation then finds a real compatibility failure: **418 passes /
  one failure** in 55 integration targets. `haimeishu` now has primary converted
  Sentence `还没书`, followed by whole Word `还没睡`; the former consumes a
  sentence slot and evicts the latter's second authored continuation from page
  one. Preserve this run as `regression-before-fix.log` and all old assertions.
  Do not globally exempt every Sentence anchor: the older ambiguous
  `chumenqianshoushiyixi` page must retain four words and its second sentence on
  page two. Add one library regression first (one failure before implementation),
  then use original decoder provenance: only a first Sentence immediately
  followed by a whole dictionary Word with its own authored pair qualifies,
  and the two converted texts must differ only in their final Unicode scalar.
  When both sentences remain available, reserve their two suggestion slots
  independently of the conversion anchor. Offline, model merging and preference
  balancing share this seed-based rule; a previously reordered page cannot
  establish provenance. Decoder order, weights, anchors, six-per-page/twelve-total
  limits and exact raw choice remain unchanged. The new four-spelling regression
  also covers empty-model merging, preference rebalance and limits 0..12.
  It passes after the fix, along with 35 existing/new focused tests, including
  the original routine and ambiguous-page controls. Broader results below are
  separate from these focused runs.
- Independent review also identifies the long-draft second-balancing path:
  an initial tail page may be correct, then full-seed preference sorting loses
  its provenance. Add a real Unicode long-draft regression first (one failure),
  then reuse the existing safe local-tail boundary and compare the exact frozen
  prefix plus lossless padded word/continuation. Both 40-repeat prefixes, with
  and without final spaces, retain their page through empty merging and positive
  preference sorting; the same new test passes without edits. Do not raise the
  independent 256-character model-request limit. A partially executed broader
  run is intentionally stopped before this repair and saved separately; it is
  not acceptance. A third unit covers a valid nonempty model and a sentence
  preference: these slots still compete by weight, not a permanent pin of the
  two local authored texts. Small limits must prioritize the literal and cannot
  promise a whole pair. No measured latency claim is made for this extra bounded
  provenance check.
- The subsequent expanded run exposes two old carry tests that intentionally
  put the second sentence on page two: `口袋检查以西` and `口袋检查一下` meet
  the initial immediate-word criterion but differ in two final characters.
  Preserve `partial-before-carry-guard.log` and tighten the structural rule to
  the final-scalar conflict above (`还没书 / 还没睡`), rather than changing
  any old carry/time/shopping/care pagination assertion. Both interrupted broader
  runs are diagnostic evidence, never accepted totals. Final acceptance reruns
  all 55 affected Chinese/shared/input-boundary targets and the complete library;
  it is not a claim that all 134 broad integration targets completed.
- Older resource bytes, contexts, six belongings/borrowing fixtures, English/
  Japanese data, 25 packs and SDK stay unchanged. The previous lending fixture
  only changes its current count `3164 -> 3166`; every old behavioral assertion
  and fixed window remains. Its SHA changes from `cad6a0fe...` to `fb90a919...`,
  so it is not claimed byte-identical. Add a raw projection before all historical
  projections and two new flows to the original nine 16-pack cohorts. Production
  language code adds the provenance query and updates its unit total; the mixer
  changes only conditional page reservation as above. No decoder/rank formula,
  capacity, provider/host protocol, personal data, version/build **0.9.0/40**,
  installation or release-follow-up changes.
- Final scoped acceptance: **996 passes / zero failures / two existing opt-in
  diagnostic ignores**, in 56 top-level result groups. All 55 affected Chinese/
  shared-resource/nine-cohort pack/fallback/input-edge/long-draft/prediction/
  preference integration targets give 419 passes; the complete library gives
  577 passes and two ignores in 56.48 seconds. The ignores remain
  `model::live::diagnose_synthetic_translation_holdouts` and
  `model::live::profile_synthetic_candidate_request`, both requiring explicit
  local QA opt-in. The nine new fixture cases and three library regressions are
  included, not counted again from focused runs. Strict all-target Clippy passes
  in 40.80 seconds; formatting, byte preservation, 29 tensor guards in each of
  two interpreters, 11 shipping guards and 250 packaged links pass. Final logs
  are `accepted-integration.log`, `accepted-library.log`, `accepted-clippy.log`
  and `static.log` in `/tmp/suzaku-basic-giving.EFG66M/`. This is not every
  workspace integration/binary target, native GUI, physical keyboard, real-model,
  cross-platform, latency or remote CI/package acceptance. Earlier batch totals
  and interrupted broad runs are not reused. No commit, push or installation.

### Unreleased basic Chinese lending-character readings — 2026 10 15

- Resolve the borrowing round's recorded gap with exactly two appended Word
  readings: `jie -> 借`, `huan -> 还`. Keep `hai -> 还` intact. Chinese now has
  **3,164 readings / 767 contexts / 1,532 authored sentences**; no context or
  canned sentence is added. English/Japanese resources, 25 packs and SDK are
  unchanged. New exact readings intentionally precede their former broad-prefix
  completions; old words remain selectable within 12 candidates. This uses the
  original decoder/ranking policy, not a new scoring rule or larger budget.
- Before adding data, inspect real engine output (`before-probe.log`) and fix
  nine full-vector fingerprints for `j/ji/hu/hua/ha/hai/HAI/hai2/hai  `, including
  text, label, role, source and score bits. Freeze nine independent tests,
  SHA256 `cad6a0fe8b97b2ea15f23b2a5c496988824b64a8739d939ef4ccd66e258a6a49`.
  Pre-data execution gives **two compatibility passes / seven content-gap
  failures**, then all nine pass unchanged after only the two data rows and
  current-total updates. The original diagnostic is not counted as acceptance.
- Keep `jie'shu -> 结束` before `借书`, full compounds and the old alias intact.
  Existing `wo jie ni -> 我接你` remains primary; `我借你` becomes an additional
  decoded span. Demonstrate `jie huan -> 借还`, `wo huan ni -> 我还你`, adoption
  followed by known readings, mixed Han/Pinyin, long frozen prefixes, exact raw
  input, once-only commit/undo and unavailable/timeout/empty-model fallback.
  Preserve literal Han spacing, closing quotes, numeric punctuation, protected
  tokens and line boundaries. Tone digits retain existing normalization only:
  `jie4shu1` is not promised to disambiguate `借书` over `结束`. This does not add
  all missing characters or unrestricted Pinyin/semantic generation.
- A new exact raw projection restores the previous Chinese source SHA256
  `5856488e8461b851560e0c75cf815d536c5cbff3dd277dcd7bc2d0d00a25b1c9`;
  every older projection/fingerprint and the prior two uncommitted batches stay
  intact. Add two bare-character and two decoded-span checks to the original
  nine 16-pack cohorts without changing any older assertion or quota. Production
  code only updates one unit-test current total. No provider, host, preference
  file, version/build **0.9.0/40**, installation or release-follow-up changes.
- This batch's scoped run has **484 passes / zero failures / zero ignores** in
  55 top-level result groups: 54 integration targets give 410 passes (Chinese
  core/daily/theme packs, resources, shared nine-cohort pack compatibility,
  fallback, input edges, long drafts, prediction preservation and preference
  learning), followed by 74 language-library units (502 unrelated units filtered).
  The nine new tests are included, not counted twice. Strict all-target Clippy
  passes in 39.91 seconds. Formatting, exact-byte preservation, 29 tensor guards
  under each of two interpreters, 11 pack-shipping guards and 250 packaged links
  pass. Evidence is in `/tmp/suzaku-borrow-return-chars.U7BmoU/`; this is not a
  full-workspace, native GUI/keyboard, real-model, cross-platform or remote CI/
  package acceptance. Preceding 524/1,055 results are not reused. No commit,
  push, install or service change.

### Unreleased everyday borrowing, return and safekeeping vocabulary — 2026 10 15

- Extend the uncommitted belongings snapshot, not an earlier clean source or
  installed dictionary. Add EN eight contexts / 16 sentences, ZH 24 readings /
  eight contexts / 16 sentences, JA 12 readings / six contexts / 12 sentences.
  Current totals become EN **6,143 forms / 773 contexts / 1,510 sentences**,
  ZH **3,162 readings / 767 contexts / 1,532 sentences**, JA **522 readings /
  262 contexts / 523 sentences**. Fill borrowing for a couple of days, bringing
  items back, return locations/deadlines and temporary safekeeping; do not
  replace existing borrow/return phrases or add contexts to ambiguous old words.
- Freeze six tests per language before data: EN SHA256
  `783df945c8b5fbf8fb8a873833377ae1f724ef2b8d694a1d72c6927af5bd9691`, ZH
  `c6f7a8bb1a122790ebaac07c5790da1e1b4351b76b7ad2f06429667fdd9d33d4`, JA
  `33d65d8f18e24ba1ff401cde32b882818a50ca7f16fa461956dd0a51aeb234d6`.
  The pre-data run records **four old-choice/boundary passes and 14 missing-content
  failures**. Preserve those expectations, full/specific-partial spelling, case,
  Kana/nasal rules, exact raw drafts, horizontal whitespace, word adoption and
  continued editing/reseeding, explicit once-only commit/undo and synthetic
  unavailable/timeout/empty-model fallback. EN/JA assert first-page words and
  sentences; ZH asserts first-page words and sentence reachability within 12.
- Strip only the new raw windows to restore the previous resource hashes:
  EN `a82974d60229dcee5751bf7400e7054349412fad9b119895e818690c1360cfee`,
  ZH `4bc27922b35d1df2aae11cc693e116588428e6e408e3669f2df78ba9fb3e14fc`,
  JA `b177c38d3e7afc78b0059b9397436ece66bf8f22d2c9864fb087837819069ac5`.
  All older raw projections/fingerprints and belongings fixtures stay intact.
  Compare new readings/contexts/sentences with all existing built-ins and the
  corresponding optional packs. Add two examples per language to the same nine
  16-pack cohorts; all 25 optional packs and SDK bytes, quotas and scores remain.
  Production language code changes only three unit-test current totals. Keep
  model/host protocols, version/build **0.9.0/40**, installation and release state.
- Scoped validation passes **524 tests / zero failures / zero ignored**, across
  65 top-level result groups: 64 affected language/day-to-day/pack/resource,
  fallback, input-edge, long-draft, preservation and preference targets give
  450 passes; language-filtered library units give 74 (502 unrelated units
  filtered). Keep nested child results out of that count. All eighteen frozen
  new tests pass unchanged, all seven terminal-n tests pass in 244.79 seconds,
  and the nine original 16-pack cohorts pass with six new examples.
- Strict all-feature/all-target Clippy passes in 38.67 seconds; formatting,
  raw/production/frozen-test preservation and diff checks pass. Inventory guards
  give 29 passes on each of the system interpreter and Python 3.12/ASCII defaults;
  eleven shipping guards pass and 250 packaged audit links resolve. Runs remain
  serial/offline, one Cargo job, 4 GiB maximum and no swap. This is targeted engine
  acceptance, not a new full-repository, native/GUI, physical-keyboard, real-model,
  cross-platform, performance or remote CI/package result.
  Evidence: `/tmp/suzaku-daily-borrowing.QtSMBl/` (`red.log`, `focused.log`,
  `language-units.log`, `clippy.log`, `static.log` and exact prior snapshots).
  No install, commit, push or CI/release monitor change.
- Read-only follow-up identifies missing exact single-character readings
  `jie -> 借` and `huan -> 还`; only `hai -> 还` exists. Their current standalone
  seeds use prefix word completions instead. These mappings are not added here:
  first freeze prior choices, homophones and compound/progress boundaries in a
  separate targeted round, since exact entries can change primary selection.

### Unreleased everyday belongings and retrieval vocabulary — 2026 10 15

- Append authored finding, ownership, safekeeping and collection expressions to
  source `ef0e920c9b11f45085d44e1b23c7d7da5a44731a`. English adds eight contexts /
  16 sentences with no new index forms; Chinese adds 24 readings / eight contexts /
  16 sentences; Japanese adds 12 readings / six contexts / 12 continuations.
  Totals: EN **6,143 forms / 765 contexts / 1,494 sentences**, ZH **3,138 readings /
  759 contexts / 1,516 sentences**, JA **510 readings / 256 contexts / 511 sentences**.
  Natural examples include `i found your wallet`, `你看到我的钱包了吗` and `持ち主`.
  Existing lost-property expressions remain; the Japanese batch adds specific
  compounds without attaching new sentences to old ambiguous short words.
- Freeze six tests per language before appending data: English SHA256
  `d663be32e1606d5db1c75079dfd7bf3455bc55522e306b80539f1e38e6450d3b`, Chinese
  `88d8ec881d6ed2c93ff0e83291aeb05a937a5d93d1326369557604d197cc16db`, Japanese
  `67b78034bcf7282b87e3a5e014e37540c607fcbb2be9e99e0dbf468b33a68009`.
  The complete pre-data run records **four boundary/old-choice passes and 14
  missing-content failures**; no expectation is changed after that run.
  Checks cover complete/specific partial input, case/Kana/apostrophes, first-page
  words in all three languages and sentences in EN/JA, selectable ZH sentences
  within the original 12-candidate bound, exact raw input, spacing, adoption/reseeding,
  explicit one-time commits/undo, protected/unknown/line boundaries, prior short
  choices, and synthetic unavailable/timeout/empty-model results.
- Remove only the exact appended raw windows to recover the prior three resource
  files byte-for-byte. Preserve all prior content, order and flags; all 25 optional
  packs and SDK bytes stay unchanged. New authored content is checked for exact
  duplicates against the existing built-ins and corresponding language packs.
  Add two cases per language to the original nine 16-pack compatibility cohorts;
  retain all older fixtures, raw projections and historical SHA fingerprints.
  Synchronize current-total assertions only; production language algorithms,
  budgets, scores, host/model protocol and version/build **0.9.0/40** are unchanged.
- Scoped validation passes **1,055 tests / zero failures / three existing
  subprocess-only harness ignores**, across 136 top-level result groups: 123
  language/day-to-day/resource/pack targets give 878 passes, twelve fallback,
  input-edge, long-draft, model-preservation and preference targets give 103,
  and the language-filtered library run gives 74 (502 unrelated units filtered).
  Counts use only each target's final result, not nested child summaries. The
  fixed eighteen new tests pass unchanged; old terminal-n coverage passes all
  seven tests in 251.52 seconds and nine fixed 16-pack cohorts pass with the six
  new examples. Do not equate these authored engine checks with physical input.
- Strict all-feature/all-target Clippy passes in 38.79 seconds. Formatting,
  exact resource/production/test preservation, inventory guards (29 each on
  the system interpreter and Python 3.12 with ASCII defaults), eleven package
  shipping guards and 250 audit links pass. No full-repository Rust, native/GUI,
  performance or remote CI acceptance is claimed for this batch. Runs remain
  serial/offline with one Cargo job, 4 GiB maximum memory and no swap.
  Evidence directory: `/tmp/suzaku-daily-belongings.sNaVC9/` (`red.log`,
  `workflows.log`, `language-units.log`, `boundaries.log`, `clippy.log`, `static.log`).
  This batch does not install, commit, push,
  monitor CI, change the paused release follow-up or certify physical keyboard,
  live-model, desktop-positioning, cross-platform or package acceptance.

### Unreleased native core session budget repair — 2026 10 15

- Preserve the exact 0.9.0 failure: commit `04ddfcc8a8724ccd7d7a389167aa0f0a2fc25405`,
  [CI run 38385254322](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38385254322),
  job `115255326329`, step 24 (native IBus composition/candidate synchronization)
  exits 124. The core private session starts at 11:06:28.890 UTC; password probe
  cleanup passes at 11:08:27.204; the 120-second outer limit fires at 11:08:28.907.
  Recovery has only 1.70 seconds left, less than its unchanged 4.05 seconds of
  required stability windows even before host restarts. This is accumulated
  suite load, not evidence of a password cleanup deadlock. The all-gates join
  correctly rejects it; package/application success is not release acceptance.
  Remote evidence remains under `/tmp/suzaku-0.9.0-ci-failure.1xc8F2/`.
- Default native gates now require four sequential, fresh private sessions:
  `core-lifecycle`, `core-composition`, `recovery`, `fallback`. Retain each
  **120-second** deadline, three-second kill grace, all local waits/assertions,
  immutable data, and inline-preedit inheritance. Build once, fail immediately
  on any failed session, and print complete success only after all four pass.
  The first part keeps the original 24 bus-level checks in order; the second
  keeps the entire context-a/context-b input, model, Tone, host-restart and probe
  chain together. Recovery reuses its existing focused password/N44 entry;
  all 53 fallback cases still exercise both HTTP-503 and timeout replies.
  Existing focused requests remain diagnostics, not complete-gate acceptance.
  `SUZAKU_NATIVE_CORE_PART=lifecycle|composition` requires explicit CORE_ONLY;
  empty/unknown/conflicting requests fail before builds, servers or a bus.
- Before routing changes, freeze eight independent source/dispatch tests:
  bounded red execution reports 14 failed assertions/subtests and one missing
  selector error across eight tests (`partition-red-bounded.log`), then all
  eight pass. The original fixture SHA is
  `79f48467d0ef49a9610bbc542e6b4dc5631fcd8599163917eb4496cb890d3c77`,
  runner SHA `521c5da0c7cc6a586e64fdb7fd57312a1d534363a3b9ccce376fbc57b748adbb`.
  Exact source projections remove only the new routing/read adapters and restore
  these bytes and every historical hash. All 88 old functions/classes are unchanged.
  The new guard tests actual, unprojected dispatch, fresh paths, both transports,
  all focused modes, failure propagation and mutation rejection. A new child test
  in the existing model-fixture gate makes CI execute it without changing YAML.
- Independent review identifies a missing-child-test loophole in the new
  projection: a ninth negative test first fails (`ci-entry-red.log`, eight pass /
  one fail), then requiring the exact CI entry closes it. A sixth historical
  custom-long guard initially rejects the changed runner; add only its exact
  historical read adapter, retaining its old hash and physical assertions.
  No original expectation is weakened. The initial new-test hash `1f9d60bc…`
  changes to `0c85a582…` only to bound failure output instead of dumping the
  whole fixture, then adds the new negative test and sixth guard fingerprint.
  Python 3.12 then exposes a native `ast.dump` format mismatch (eight pass /
  one fail, `python312-red.log`). Reuse the existing `stable_ast_dump` formatter;
  keep the original fallback fingerprint, assertions and AST unchanged. Both
  Python 3.12 and the system interpreter pass all nine tests afterward. This
  replaces intermediate guard hash `ab5e8f5e…`; final nine-test guard SHA256:
  `5d940fac22283bfba1ed8643ec933f4bfda217d5eb14a654720bf2f34d454185`.
- Both complete private IBus gates pass with exit zero (`native-normal.log`,
  `native-inline.log`): eight successful sessions, and **106 controlled HTTP
  failure/deadline workflows per transport**. N44 completes in 4.782 / 4.779
  seconds; fallback completes in 50.489 / 50.512 seconds. These are individual
  workflow timings, not whole-session durations. Original private portal
  warnings remain visible; they do not turn a failed check into success.
  Runs are serial/offline, one Cargo job, 4 GiB maximum and no swap.
- The final source-only checks, Bash syntax and ShellCheck are recorded in
  `/tmp/suzaku-native-core-budget.AZo2sz/`. The initially missing ShellCheck is
  downloaded only into this temporary directory from the configured Ubuntu
  repository, version 0.11.0-2; the package SHA256 matches the local APT index
  (`06990eaf21b5dfa3d855e492f7ca2d6fcacf63b490a73a545850c50cf7af2bce`).
  It is extracted without system installation; the modified runner passes.
  Thirteen source-only suites pass (204 parent tests; nested child output is
  not added again), including the unchanged YAML all-gates graph, six historical
  projection adapters, probe teardown and native diagnostics. Preserve the first
  custom-long failure in `source-validation.log`; its repaired check and all
  suites pass in `source-validation-final.log`. All six adapted historical
  suites also pass under Python 3.12, as does the standalone nine-test guard
  (`source-python312-final.log`). Inventory guards pass 29 tests each under
  the system interpreter and Python 3.12/ASCII defaults; 250 local audit links
  resolve. The source snapshot includes the actual partition/old-guard readers,
  without changing topology or maturity scores. These are not remote acceptance.
- Keep the preceding uncommitted sharing vocabulary and production changes
  exactly intact. This repair changes test orchestration/guards, not the input
  implementation or corpus; no new full Rust result is claimed. No commit,
  push, CI rerun, tag, release, personal installation or input-service change.
  The old release monitor remains paused; publication requires a new exact
  source commit's remote CI and accepted-package verification.

### Unreleased everyday file and photo sharing vocabulary — 2026 10 13

- Extend immediate, model-independent fallback after source commit `04ddfcc`:
  English adds eight contexts / sixteen sentences; Chinese adds 24 readings /
  eight contexts / sixteen sentences; Japanese adds twelve readings / six
  contexts / twelve continuations. Cover sending original photos, missing or
  resent attachments, file names, shared documents, access and image details.
  New totals: English 6,143 indexed forms / 757 contexts / 1,478 sentences;
  Chinese 3,114 readings / 751 contexts / 1,500 sentences; Japanese 498 readings /
  250 contexts / 499 continuations. The vocabulary remains authored fallback.
- Freeze six workflow tests per language before changing resources:
  `daily_sharing_english` SHA256
  `a17c9ea743d03b8574d319200e373d21ea6e70a8fe342d29513fd4b321004ade`,
  Chinese `5fbe49eab9730a0a2f3e04addd26460055b866d3a1928979cdf63b9ad6a074d7`,
  Japanese `7e63efd3f1401b65f51827b6673423dd169ec6f87e16859efb41d8155399e5fc`.
  Red execution completes three targets: three boundary passes and fifteen
  missing-entry/context/window failures. Keep `red.log` and the exact original
  resources under `/tmp/suzaku-daily-sharing.O83xtA/`.
- Cover complete and fixed partial inputs, Word/Sentence/raw choices,
  case/apostrophe/horizontal-space preservation, adoption and authored-tail
  reseeding/restoration, exact once-only submission/undo, protected tokens/line
  boundaries, and unavailable/timeout/empty synthetic providers. These are
  isolated core workflows, not native key dispatch or real-model evaluation.
  Japanese long compounds preserve old base words; ファイル名/添付ファイル/
  共有リンク/再送信 receive Word entries only. Six specific contexts include
  解像度 instead of introducing extra competing ファイル continuations.
- Peel only the exact new raw append ranges and compare every prior resource
  byte. Retain all old English layers/index positions, 3,090 Chinese readings /
  743 contexts / 1,484 sentences and 486 Japanese readings / 244 contexts /
  487 continuations, including flags/order. All 25 optional packs and SDK stay
  unchanged. English/Japanese production stays unchanged; three current-total
  library test assertions and current resource/family totals are synchronized.
  Historical tests, projected SHA values and the existing multi-stage resource
  projections remain intact behind one precise new sharing projection.
- Append two examples per language to the original nine sixteen-pack quality
  cohorts, retaining all old cases and budgets. The first full regression
  completes 182 top-level result groups: **2,113 passed / eight failed / 32
  explicitly ignored** (`full-regression.log`). All eighteen new sharing tests
  pass. Seven old Chinese tests expose the same short `zheg` first-page
  regression; one resource test exposes an overlooked current-total assertion
  (487 Japanese continuations, now 499), not a changed historical fingerprint.
- The decoder still emits the same four Word conversions at weights 100/92/90/88.
  Its fifth extra mixed Prefix completion, `这个版本是最新的`, gets weight 89
  and displaces `这个` from page one. Freeze two independent priority tests
  before repair (`chinese_prefix_priority`, SHA256
  `77e8c5b901a03edf0d9815844244e6eec29fead9b6ecd9663e6bf019e7ebc272`):
  one red failure / one pass in `priority-red.log`. After all authored queries
  and deduplication, stably defer only extra Word completions which strictly
  extend a decoder conversion that is itself a dictionary word. Compare the
  original text, not trimmed/normalized prefixes. Preserve decoder order,
  same-text Word/Sentence deduplication, homophones, exact/specific readings,
  query sources, all existing limits and the outer scoring formula; the extra
  long Word's relative weight is deliberately lowered but it remains selectable.
  No vocabulary-specific exception or separator requirement is introduced.
- The twelve-target repaired focused run passes **98 tests / zero failures**
  (`focused-fixed.log`), covering both new priority tests, sharing, all seven
  previously failing Chinese suites, partial continuation/probe and resource
  preservation. Independent read-only review confirms the post-author placement
  preserves categories, query sources and untrimmed boundaries. No claim is made
  that every short word has higher weight in all ambiguous inputs.
- The repaired complete locked all-feature Rust regression passes **2,123 tests /
  zero failures / 32 explicitly ignored**, across 183 top-level result groups
  (`full-regression-fixed.log`). Count each Cargo target's final result, not
  nested subprocess output. The unchanged terminal-n suite passes seven tests
  in 238.28 seconds, and the nine-cohort pack quality test passes in 56.33 seconds.
  Execution remains serial/offline, one Cargo job, a 4 GiB maximum and no swap;
  assertions and deadlines are not relaxed. The 32 existing opt-in/subprocess
  tests retain their original meanings; native/UI and real-model gates have not
  been newly run for this batch.
- Strict locked all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 37.93 seconds); formatting and whitespace checks pass.
- Resource-byte preservation and all four frozen fixture hashes pass; tensor
  schema guards pass 29 tests each under the system Python and Python 3.12 with
  ASCII defaults, shipping guards pass eleven tests, and 250 local audit links
  resolve. The sparse source fingerprint includes the new priority test, with
  existing maturity scores unchanged. This dirty workspace cannot use the
  0.9.0 release commit's CI or packages as acceptance.
  No version, commit, push, installation or release-monitor changes are made.

### 0.9.0 source candidate — 2026 10 13

- Prepare the accumulated model and offline-pack module cleanup plus everyday
  fallback additions as 0.9.0. The canonical model adapter is `model`; the old
  `languages::model` facade and LLaMA aliases remain compatible. Pack format,
  catalog, store and runtime responsibilities are private modules behind the
  same public API. Input/model protocols, dependency and pack versions stay
  unchanged.
- Compared with the 0.8.9 source baseline, English adds eight contexts / sixteen
  sentences; Chinese adds 24 readings / eight contexts / sixteen sentences;
  Japanese adds 84 readings / 42 contexts / 84 continuations. Current totals
  are English 6,143 indexed forms / 749 contexts / 1,462 sentences, Chinese
  3,090 readings / 743 contexts / 1,484 sentences, Japanese 486 readings /
  244 contexts / 487 continuations. Preserve all 25 optional data packages.
  The Japanese backfill and sentence-query repairs retain primary Word rows,
  explicit literal input and bounded pages; their red/green evidence follows.
- Synchronize Cargo, Android and both macOS manifests to 0.9.0, build number
  40. Keep historical 0.8.x release notes intact. At preparation time the most
  recent downloadable Linux release is 0.8.7; 0.8.8 and 0.8.9 source work is
  inherited, including default-on, clearable preference persistence.
- Versioned validation evidence is retained in
  `/tmp/suzaku-release-0.9.0.u0vO74/`. The complete locked all-feature Rust
  regression passes **2,103 tests / zero failures / 32 explicitly ignored**
  across 179 top-level result groups (`full-regression.log`), including the
  library, all binaries, integration targets and doc tests. Nested private
  subprocess output is counted only through each parent target's final result.
  The terminal-n target takes 213.80 seconds; assertions/deadlines are unchanged.
  The built tool reports `suzaku-map 0.9.0`. Execution is serial, offline, one
  Cargo job with a 4 GiB maximum / no-swap scope. The 32 opt-in/subprocess tests
  retain their original meanings; separate native gates remain necessary.
- Strict locked all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 37.33 seconds). The complete separate private-display UI gate
  passes **19 tests / zero failures** against the versioned build (`ui-gate.log`),
  covering geometry, candidate gestures, custom shortcuts, settings, model and
  translation boundaries, native synchronization, text rendering and startup
  handoff. It uses isolated displays/configuration and synthetic input/providers;
  it does not qualify the user's physical keyboard or daily installation.
- Both Python environments pass 29 tensor guards; the source digest is
  `29c6e15a754b7463e591a2bfcc2107e985f2298bdacc767de97bf58fdc80d556`.
  Eighteen CI graph guards, 25 unchanged vocabulary-partition guards, eleven
  package-shipping guards, 250 source-tree audit links and formatting/patch
  whitespace checks pass. Independent release review finds no API, module
  inventory or candidate-boundary blocker. Remote acceptance and the four
  downloadable package assets must come from this new exact clean commit.
  Retain the Linux Alpha prerelease status and Ubuntu 24.04 / amd64 boundary.

### Unreleased Japanese cleaning vocabulary — 2026 10 13

- Extend the model-independent Japanese fallback with 24 readings, twelve
  contexts and 24 original continuations about household cleaning and waste
  sorting. The new totals are 486 readings / 244 contexts / 487 continuations.
  These are authored input expressions, not location-specific collection rules
  or a household service. No model, protocol, conversion, capacity or personal
  data change. A sentence-priority regression exposed by the append requires
  the separately scoped repair below; this is not a data-only change overall.
- Preserve natural Kana spellings for ほこり and ほうき. Their full Romaji
  input offers a Word; identical Kana input retains one selectable Literal
  rather than duplicating the same payload with a second kind. Keep canonical
  ぞうきん, みずぶき and すぽんじ spellings under the existing converter.
- Before data changes, freeze the ten-test `daily_cleaning_japanese` regression
  (SHA256 `935ddc3d845bd4abc6619fbf4fd0db0a82332b516b2510c8928d6040d8baeb40`)
  and the exact prior Japanese source in `/tmp/suzaku-japanese-home.Ze6Ew8/`.
  `red.log` records four preservation/mapping/boundary passes and six failures
  for missing new entries/windows: `soujiki` returns only そうじき/ソウジキ
  and the raw spelling, not a 掃除機 Word. Preserve the frozen expected text,
  partial readings, old FNV fingerprints, boundaries and time limits.
  Keep all old 462 readings / 232 contexts / 463 sentences and their bytes, both other
  language resources, all 25 optional packs, the preceding weather/backfill
  tests unchanged. Retain `japanese-before-fix.rs` as the exact pre-repair source.
- Add 掃除機, 分別 and 換気 cases to the same nine explicit sixteen-pack
  coexistence cohorts. Update only current totals in the resource/family
  fixtures; add one precise cleaning projection in front of the unchanged
  weather/errands/devices chain and original historical SHA assertions.
- The first broad run (`regression.log`) completes 52 top-level groups with
  987 passes / one failure / two ignored. It exposes a real regression in the
  unchanged family workflow: `souj` still offers both Word choices, but new 掃除機 continuations
  push the two older 掃除 continuations off page one. Preserve that failure;
  do not remove words/sentences, weaken the page assertion or raise limits.
- Add a separate nine-pack coexistence suite after auditing a coverage gap:
  old 掃除/ごみ箱/ブラウザー had only smaller-cohort full-input coverage.
  Freeze three tests in `tests/japanese_cleaning_coexistence.rs` at SHA256
  `7a2f539e192c370c6ed64cb192f5a0a2fa88928963105b12846f82b85adaab2d` before
  the production repair. Include old/new full readings and natural Kana,
  all four primary rows/weights for pending `souj`, old first-page sentences,
  new reachable sentences, case/horizontal-space variants, exact submission
  and one undo. This does not alter the original ten-test cleaning fixture.
  `coexistence-red.log` records two full-reading passes and one page-priority
  failure before the repair: the old 掃除 sentence is seventh rather than on
  the six-row first page. Keep this original fixture in
  `coexistence-before-correction.rs`; its one classification correction is
  documented below. The ten-test cleaning fixture retains its original hash.
- The first repair's full run (`regression-fixed.log`) finishes 53 groups with
  989 passes / two failures / two ignored. It fixes the original family case
  but exposes over-broad priority: `bas` moves バス sentences before the old
  場所 sentences. The unchanged `daily_transit_japanese` rejects that regression.
  Preserve the first repair source as `japanese-first-repair.rs`; do not
  weaken that old test. The other failure is in the new coexistence fixture:
  bare `そうj` is already a same-text Literal, not Unspecified. The unchanged
  `candidate_mix::classify` rule checks `text == seed` first; dedup keeps the
  first row and its score. Correct only that expected kind for the exact bare
  seed, not whitespace variants. All primary text/order/score, sentence-page,
  capacity and commit assertions stay strict. Corrected fixture SHA256:
  `f5b4d3cf981f237847995d996140c3761fc992be7a16fd6e752e8b73193bc08a`.
- Restrict the final repair to adjacent sentence queries in the same reading
  branch. Compare at most five existing final-vowel probes to complete
  dictionary readings. A finished Word query can move past an adjacent strict
  reading extension only; an unrelated reading or same-reading homophone stops
  it. Thus 掃除 can pass 掃除機, but バス cannot pass 場所. Cache readings in one
  vocabulary scan instead of rescanning for every adjacent comparison. Keep
  the converted query first and authored-tail probes last. Preserve an already
  completed previous query even if a plugin gives its written word a second,
  longer reading alias. The focused run passes all 24 tests across cleaning,
  transit, family and nine-pack coexistence (`focused-repair.log`); the final
  broader run also includes this extra alias protection.
  Do not synthesize Kanji or pick one homophone via conversion; preserve Word
  order/weights, four-sentence/twelve-candidate limits, raw spelling, backfill
  and complete Kana/n behavior. Sentence relative priority intentionally changes;
  this is not a claim that every old sentence weight is unchanged.
- Final regression (`regression-final.log`) passes 991 tests / zero failures /
  two ignored across 53 top-level result groups: all 45 Japanese integration
  targets, the library and seven shared targets (`lexicon_resources`,
  `offline_pack_quality`, `ime_prediction`, `prediction_preservation`,
  `prediction_edit_conflicts`, `ime_engine_core`, `commit_history`). This
  includes all original family/transit expectations, the corrected three-test
  coexistence fixture and the original ten-test cleaning fixture. The seven
  terminal-n tests finish in 213.13 seconds without a timeout change. The two
  existing opt-in local model diagnostics stay ignored. Run serially/offline
  with one Cargo job and a 4 GiB maximum / no-swap user scope. These totals
  count top-level results, not duplicated private-child output.
- Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 36.59 seconds), under the same serial/offline memory limit.
  Formatting, patch whitespace, byte-preservation/resource checks, 29 tensor
  guards under both system Python and Python 3.12 with `LC_ALL=C PYTHONUTF8=0`,
  eleven source-shipping guards and 250 source-tree audit links pass. The final
  tensor source digest is
  `7658fe2bba4271c7c6984089b34ed93c56090c8776553f875a3211d5ca40686c`.
  This is scoped source validation, not a full-repository/native installation,
  real-model or exact-commit CI acceptance. No installation, input service,
  version, commit, push or publication changes.

### Unreleased Japanese weather vocabulary — 2026 10 13

- Append 24 readings, 12 contexts and 24 authored continuations for weather,
  going-out preparation and storing/carrying personal items. Japanese now has
  462 readings / 232 contexts / 463 continuations. The vocabulary remains
  model-independent data: no forecast/location service, personal history or
  new normalization/capacity rule. The first broad run exposed a candidate
  regression; the separately scoped backfill repair is recorded below.
- Freeze `tests/daily_weather_japanese.rs` before adding data (SHA256
  `39fc65896e1eb324765283eee8e5488341ecdfa8dd23f0d6a81bc92c2bc3425d`).
  Initial execution passes four old-content/mapping/boundary checks and fails
  six missing-entry/window checks: `tenkiyohou` gives the old mixed
  `天気よほう`, not a `天気予報` Word. Preserve the exact baseline and `red.log`
  in `/tmp/suzaku-japanese-weather.Qmu5TM/`. All expected new wording, partial
  seeds, ranks and timeouts are fixed before the append.
- Cover 24 full Romaji/uppercase/Kana inputs, twelve chosen near-complete
  prefixes with both sentences, six horizontal separators, selected-context
  cumulative reseeding and particle continuation/restoration, exact once-only
  commit and undo, literal URL/newline/unknown boundaries, and all twelve
  contexts with five typed errors plus empty prediction results. Preserve old
  天気/傘/上着/持ち物 and 漢字/感じ choices. Test `kion/kionn`, `hokan/hokann`,
  `poketto` and `reinko-to` with existing rules; `reinkooto` still becomes
  `れいんこおと`, not a silently added alias. No arbitrary short-prefix,
  morphological, physical-keyboard or live-model guarantee is inferred.
- Keep every prior Japanese byte (438 readings / 220 contexts / 439 sentences),
  both other-language resources, all 25 optional packs, and the earlier devices
  and errands regression files unchanged. Add three cases to the same nine
  sixteen-pack coexistence cohorts. Synchronize only current totals in the
  resource/family fixtures; the catalog guard strips the exact weather append
  before the unchanged errands/devices projections and original SHA assertions.
- The first broad run (`regression.log`) finishes 50 top-level groups with
  972 passes / one failure / two ignored. Preserve the genuine failure in
  `japanese_romaji_progress`: with nine Japanese packs enabled, new 湿度 takes
  a spare slot for `引用 shit`, displacing the previously reachable
  `引用下ごしらえ` within the unchanged twelve-candidate limit. The ten new
  weather tests pass; this is not a reason to waive the old regression.
- Freeze five independent tests in `tests/japanese_authored_backfill.rs`
  (SHA256 `09e75156a534e93206a138e5f0c905d38d349bfcda80d743def86444d9de9d3f`)
  before repairing code. `backfill-red.log` records three passes and two
  missing-word failures. Pin the eight existing primary/conversion/sentence/raw
  rows and weights, two distinct authored contexts, case/horizontal separators,
  spare-word selection/once-only commit/undo, limits 1–12, all seven line
  boundaries/unknown prefixes and the full new 湿度 reading.
- Narrow the repair to Japanese spare-slot backfill with an unconverted ASCII
  syllable at the end. At each existing split depth, resolve at most five
  vowel probes against the whole authored context once; stably try matching
  readings before other readings. No matching probe means the old single
  dictionary pass. Preserve the primary four, completed Kana and terminal-n
  ordering, exact-short-word protection, deeper-split guards, sentence/literal
  weights and twelve-candidate cap. Do not special-case any word or pack,
  delete 湿度, expand budgets or alter existing behavior assertions/hashes.
- The fixed run (`regression-fixed.log`) passes **978 tests / zero failures /
  two ignored across 51 top-level groups**: all 43 Japanese integration targets,
  the shared library and seven input/resource/pack targets. The old failing
  romaji-progress target passes all four tests unchanged; the five new backfill
  tests and ten weather tests pass on their frozen hashes. Terminal-n nine-pack
  regression passes in 202.87 s, without relaxing its assertions or deadlines.
  This is scoped regression, not the previous batch's 2,075-test full suite.
- Strict locked all-feature/all-target Clippy passes without warnings in
  35.78 s (`clippy.log`). Formatting, patch whitespace, all 29 tensor guards
  (both system Python and Python 3.12 with `LC_ALL=C PYTHONUTF8=0`), eleven
  shipping guards and 250 packaged audit links pass. The final tensor source
  digest is `280dd9eb53fb7cb95ce03e0a69a5abc262a2d7dba3497c3aaad3ac3c3bedba46`;
  source `src/languages/japanese.rs` is frozen at SHA256
  `c506fc537eb469ded7c00ba3bb2ecbd4b78508631be5b2d06150c2a16a286e33`.
  Independent prefix/byte checks preserve the entire earlier Japanese source,
  both other-language resources, all 25 packs and four devices/errands tests.
  Builds/tests run serially and offline with one job and task-only MemoryHigh
  2 GiB / MemoryMax 4 GiB / MemorySwapMax 0. No installation, service, personal
  settings, version, commit, push, tag or publication changes; no physical-key,
  real-model, cross-platform native or exact-commit CI acceptance is claimed.

### Unreleased Japanese errands vocabulary — 2026 10 13

- Close a bounded Japanese gap behind the earlier English/Chinese visit and
  parcel batches: append 24 readings, 12 contexts and 24 authored continuations
  for visits, reception/counter errands and posting/receiving parcels. The new
  Japanese totals are 438 readings / 220 contexts / 439 continuations. No
  model, decoder, ranking, candidate/pack limit or production-code changes.
  Keep the existing `kodutsumi → こづつみ → 小包` spelling; `kozutsumi` still
  becomes `こずつみ`, not a silently introduced dictionary alias.
- Freeze `tests/daily_errands_japanese.rs` before resource edits: SHA256
  `dd53cc4e9235e2c6e4e773cb9ee695fc89fe97d17f0155f9aea4c30c8d11feb7`.
  The initial run passes four preservation/mapping/boundary tests and fails
  six missing-new-word/append-window tests. Preserve `red.log` and the exact
  pre-batch resource in `/tmp/suzaku-japanese-errands.sW0soT/`. All new expected
  text, partial seeds, ranks, timeouts and exact commit/undo assertions remain
  fixed; do not derive expectations from candidate output.
- Cover all 24 complete readings in Romaji, uppercase and Kana; both authored
  sentences in all 12 contexts; twelve chosen partials; six horizontal-space
  forms; selection plus core cumulative reseeding/particle continuation and
  restoration; literal URL/newline/unknown boundaries; old 受付/受け取り/不在/
  向かい and 漢字/感じ priority; and twelve contexts with five synthetic typed
  failure/empty-result paths. These are core tests, not native key or window
  focus acceptance. Ambiguous partials may use later candidate pages.
- Preserve every byte of the prior Japanese 414-reading / 208-context / 415-
  sentence resource prefix, both English/Chinese resources, all 25 optional
  packs, and all three daily_devices regression files. The new batch overlaps
  none of the nine Japanese optional packs' readings/words/contexts. Append
  来客/窓口/再配達 to all nine sixteen-pack shared quality cohorts without
  replacing earlier fixtures. Synchronize only current-total literals in the
  resource and family tests. The internet catalog guard first strips this
  precise new append, then runs the unchanged daily_devices projection and
  unchanged historical builtin/pack SHA assertions.
- Targeted execution passes **40 tests / 0 failures / 0 ignored** across six
  targets: new errands 10, prior devices JA 8, resources 15, family JA 2,
  Japanese internet catalog 4 and all nine pack-quality cohorts under one
  parent test. The subsequent complete all-feature execution passes **2,075
  tests / 0 failures / 32 ignored across 175 top-level result groups**; preserve
  `targeted.log` and `full-regression.log` in the evidence directory. In
  particular, the existing nine-pack terminal-n regression completes without
  changed assertions/timeouts (193.64 seconds this run). Execution remains
  serial, offline, one build job and a 4 GiB memory cap.
- Formatting initially requests only two new helper/tuple layout changes;
  apply rustfmt without changing assertions or the frozen new-test hash.
  The final resource projection still reconstructs the full pre-batch Japanese
  source byte-for-byte and verifies both other languages, all 25 packs and the
  three prior device tests unchanged. Refresh the tensor's source digest without
  increasing maturity ratings. Strict all-feature/all-target Clippy with
  `-D warnings`, formatting and diff checks pass. The tensor validates with its
  refreshed digest; all 29 tensor guards pass under both system Python and
  Python 3.12 with C locale / UTF-8 mode disabled, as do 11 package-shipping
  guards and 250 packaged audit links. Keep `clippy.log` alongside the run logs.
- No install, user history/configuration, input-method service, version, commit,
  push, tag or release changes; an existing installation still requires
  rebuilding/upgrading. The 32 explicit tests remain outside this ordinary run;
  this is not physical-keyboard, live-model or remote CI/package acceptance.

### Unreleased daily device vocabulary — 2026 10 13

- Return to the model-independent authored fallback data after the architecture
  cleanup. Append `daily_devices` with eight English contexts / sixteen sentences,
  twenty-four Chinese readings / eight contexts / sixteen continuations, and
  twelve Japanese readings / six contexts / twelve continuations. Cover battery
  status, borrowing chargers/cables, headphones, volume, brightness and everyday
  device placement, not device inspection/control or repair instructions.
  No model, settings, protocol, decoder, ranking or capacity rule changes.
- Freeze the 22 new tests before adding resources. English initially passes one
  protected-input check and fails six missing-layer/candidate checks; Chinese
  passes two old-data/boundary checks and fails five additions; Japanese passes
  three preservation/boundary checks and fails five additions. Evidence is in
  `/tmp/suzaku-daily-devices.BfV6ty/`. After appending, all three frozen test files
  retain their exact hashes, including after formatting. Do not rewrite expected
  wording/ranks to match generated output. Supplement independent expected
  vocabulary with complete pre-batch data fingerprints and explicit append windows.
- New cases cover complete and chosen partial spelling, words and sentences,
  literal input, case/horizontal spaces, core adoption/reseeding and continued
  editing, exact one-time commit/undo, and synthetic typed/empty model failures.
  Chinese also retains a long frozen prefix around continued Pinyin; Japanese
  retains `juuden → 充電`, its old continuations and homophone order. Some partial
  Japanese readings may be on a later page. These engine checks are not physical
  keys, native adoption events or unrestricted language understanding.
- Structural comparison against the clean resource baseline at `c7e1b3f`
  preserves the entire old English 36-layer prefix and phrase endings, all
  Chinese 3,066 readings / 735 contexts and Japanese 402 readings / 202 contexts,
  including their flags and order. All 25 optional package files remain
  byte-identical. English keeps all 6,143 unique terms and first index positions,
  below the unchanged 6,144 gate. New totals: EN 749 contexts / 1,462 sentences;
  ZH 3,090 readings / 743 contexts / 1,484 continuations; JA 414 readings /
  208 contexts / 415 continuations. Update exact current totals, never old hashes.
- Append two authored examples per language to the shared quality fixture;
  every older assertion still runs in all nine sixteen-pack cohorts. Targeted
  execution passes **38 tests**: English 7, Chinese 7, Japanese 8, resources 15
  and the shared nine-cohort parent 1. The first full regression exposes two
  stale unit-test counts (Chinese 3,066 versus 3,090 and English 741 versus 749).
  Synchronize only their three current-count literals, including the English
  sentence count; preserve the full reachability, uniqueness and padding checks.
  The same run finds the Japanese family fixture's old 402/202 totals and the
  Japanese internet catalog's whole-builtin file hashes. Update only the family
  current counts. Keep all three historical builtin hashes and every old pack
  hash/order assertion: a narrow, unique-marker raw-text projection removes only
  this exact new append and checks both current and historical window sizes.
  Independent fixed tests verify the added content. Do not replace historical
  hashes with current-file hashes. The temporary projection diagnostic initially
  counted only multiline tuples; recognize rustfmt's compact tuple as well, then
  verify the shared fixture's complete original body byte-for-byte.
- Preserve `full-regression.log`: the first full execution reports **2,061
  passed / 4 failed / 32 ignored across 174 top-level result groups**. Its four
  failures are exactly the two unit counts, family count and historical builtin
  fingerprint guard above; nested fixture results printed in failure messages
  are not separate top-level targets. After those test-only metadata updates,
  `final-regression.log` reports **618 passed / 0 failed / 2 ignored across eight
  groups**: library 574 (+2 ignored), EN 7, ZH 7, JA 8, family JA 2, Japanese
  internet catalog 4, lexicon resources 15 and nine-cohort pack quality 1.
  This is the rebuilt affected-target regression, not a second full 174-target
  execution. Builds run serially, offline, with one job and a 4 GiB memory cap.
- Final static checks pass: strict all-feature/all-target Clippy (`-D warnings`),
  formatting and diff whitespace checks, 29 tensor guards under both system
  Python and Python 3.12 with C locale / UTF-8 mode disabled, 11 package-shipping
  guards, 250 packaged audit links, the three frozen test-file hashes, and the
  independent complete old-resource/25-pack projection. Refresh the tensor
  source fingerprint without raising maturity scores. These checks do not
  replace the absent native installation or remote CI acceptance for this batch.
- This remains uncommitted development data, separate from previous CI/release
  evidence. No installation, user input history/configuration, input-method
  service, package version, tag, push or publication is changed. Embedded data
  requires rebuilding/upgrading; existing installations do not update implicitly.

### Unreleased legacy model adapter boundary — 2026 10 13

- Isolate the existing `LlmCompletionProvider` implementation and both English
  plugin factories in private `src/model/legacy.rs`, retaining the public
  factory re-exports and all old model paths. Core configuration/generation,
  discovery and transport now name `PredictionError` / `PredictionCancellation`
  directly; HTTP translation uses the same canonical error. The old names are
  re-exports of those exact types, not conversions to a new error/cancel model.
  Preserve every function body, check order, timeout, request and candidate
  rule apart from those name changes. No visibility is widened.
- Compare against the eight-file working snapshot immediately before this
  follow-up, not HEAD or the earlier directory layout: all 19 projection
  checks pass. The old trait and factories move verbatim; six old test regions
  differ only by explicit legacy imports; `test_server.rs` and the five-test
  compatibility integration remain byte-identical. The original 81 test
  attributes and two live ignores across those eight files are retained.
  Rustfmt normalization accounts only for line wrapping after longer type names.
- Add three owned-loopback compatibility tests. Both HTTP protocols preserve
  payloads, complete candidates, kinds, rank scores, checked errors and the old
  unchecked empty fallback. Keep the important differences: only `predict`
  validates the versioned request and applies per-call limits; legacy validates
  configuration before cancellation, while `predict` checks cancellation first.
  Bidirectional Ollama cancellation/recovery proves actual socket closure and
  reuse of the inventory across the two entry points, without rediscovery.
  Accept/read/write/channel waits are bounded; no user settings or real model
  is contacted. Existing independent budget-matrix tests remain unchanged.
- Two additional architecture guards constrain the four current production
  prefixes to canonical protocol types and the old trait/factories to their
  private owner. These are source-shape checks for the current inline-test
  layout, not a generic Rust dependency parser. Register both new files in the
  tensor, retain IDs/scores and historical evidence, and document the remaining
  indirect language strategy and translation-contract dependencies. This is
  not yet an independent crate or a completely language-free protocol layer.
- Evidence is in `/tmp/suzaku-model-legacy.cY9BJb/`. Targeted model execution
  passes **77 tests, zero failures, two live diagnostics ignored**. The final
  library/all-binaries/nine-integration regression passes **919 tests, zero
  failures, 25 explicitly ignored**, across 20 groups, including all three new
  tests and all five compatibility tests. Serial offline builds use one job
  and a 4 GiB memory cap. Strict all-features/all-targets Clippy, formatting,
  29 tensor tests (also Python 3.12 with C locale/UTF-8 mode off), fingerprint
  validation and 250 audit links checked against the source tree pass.
  The first guard invocation preceded the parallel addition of its declared
  test file and correctly rejected that incomplete inventory; the first link
  check omitted its required document-root argument. Both invocation issues
  were corrected without changing product logic or weakening assertions.
- Earlier 2,035/916 passing results retain their earlier scopes; this is not
  another full vocabulary run, package build/install, native desktop, physical
  keyboard, real-model or remote CI acceptance. No personal installation,
  service, configuration, release automation, commit, tag or push is changed.

### Unreleased model adapter module ownership — 2026 10 13

- Continue the architecture cleanup without changing candidate, transport or
  model behavior. Move the adapter implementation and its six child modules
  from `src/languages/model.rs` / `src/languages/model/` to `src/model.rs` /
  `src/model/`. The old public `languages::model` path re-exports the canonical
  module; `languages::llama` retains the same public aliases and helpers.
  Host, settings, panel and CLI now import `model` directly. Keep the crate,
  Cargo features, dependencies, settings format and all input/model protocols.
- Seven source projections against HEAD match byte-for-byte after normalizing
  the sole internal import change: the translation unit tests must obtain the
  private `test_server` through their actual parent, not the compatibility
  facade. No visibility is widened. All 76 original model tests, including the
  same two opt-in live diagnostics, remain compiled once under `model::`.
  Update the current contribution guide's live filter and historical code-link
  targets, not earlier results or historical commands. `languages::llm`, the
  translation contract and English policies remain real dependencies; this is
  not an independently buildable crate or complete removal of language coupling.
- Add five pure-memory compatibility tests for identical canonical/legacy
  types, mutable/shared configuration references, provider aliases and all
  three traits, runtime types/function signatures, constants and shared
  cancellation state. Function pointers are bound but discovery, prediction,
  translation and warmup are never called by those tests; no user configuration
  is read. Two extra architecture guards require the old facade to contain only
  its re-export, reject a second old implementation tree, and track all moved
  sources plus the compatibility test in the fingerprint. Tensor IDs, cells,
  maturity scores and historical acceptance boundaries are unchanged.
- Evidence is retained in `/tmp/suzaku-model-boundaries.WlfMky/`. The compiled
  library inventory lists exactly 76 canonical model tests. Serial, offline,
  memory-capped all-features execution of the library, all binaries and nine
  relevant integration suites passes **916 tests, zero failures, 25 explicitly
  ignored**, across 20 result groups. This includes **74 passing model tests**
  (two live diagnostics ignored) and **5/5 new compatibility tests**. The first
  result-summary diagnostic also counted two CLI tests named `model::`; restricting
  that summary to the library fixes the diagnostic, without changing any tests.
  Strict all-features/all-targets Clippy, formatting, 27 tensor tests (including
  Python 3.12), source-fingerprint validation and 250 packaged audit links pass.
- The earlier 2,035-test full run belongs to the preceding pack split; this
  follow-up does not claim another full vocabulary-suite run. No physical input,
  native desktop session, live model, installation, CI or release acceptance is
  implied. No personal service/configuration, package release, tag or commit is
  changed by this work.

### Unreleased architecture boundaries — 2026 10 13

- After source commit `c7e1b3f42ca5177d0e4da2edc91f410a053bbef4`, split
  `lexicon::packs` into private `format`, `catalog`, `store` and `runtime`
  modules. The public facade retains all old types, methods, constants and
  function paths. `recommended()` and its exact 25-pack order stay in the
  facade; resource bytes, serde attributes, errors, budgets, transactional
  locking/writes and startup freezing are unchanged. Only `Catalog.lexicons`
  and `Catalog::from_entries` gain parent-private visibility for the sibling
  store. Independent nine-part source projections match HEAD after accounting
  for module wiring and those two visibility changes. An initial comparison
  script incorrectly stripped the moved read-method block's leading spaces;
  correcting that diagnostic, not the production code, resolves its assertion.
- Add a fresh-process public-API boundary test: inspect and round-trip all
  recommended data, compare deterministic catalogs, and read an explicit
  temporary store before successful explicit initialization. Observing
  `runtime()` first would itself freeze the catalog, so the test does not do
  that. It verifies no inspection writes and stable registry bytes, not the
  absence of every system-level read. The child uses isolated home/XDG paths,
  no desktop bus/display or inherited Suzaku configuration, and an exact
  success marker prevents a zero-matched-test exit from counting as acceptance.
- Refresh the existing architecture index to 10 domains, 69 functions,
  49 implementation slices, 79 cells and 316 COO coordinates; current package
  inventory is 25 (EN 8 / ZH 8 / JA 9), not the historical 14-package native
  acceptance or the unchanged 16 installed-slot limit. Document actual module
  responsibilities, distinct host/panel draft ownership, prediction versus
  translation protocols and Linux preference-file lifecycle. Keep conceptual
  notes and historical evidence distinct from current implementation. Scores
  and feature IDs do not change. Model adapter placement, engine/presentation
  coupling and GPU/headless feature boundaries remain explicit follow-ups.
- Add four repository consistency checks to the existing functional-tensor
  suite: current counts, identical runtime-route diagrams, private pack sources
  registered in the source fingerprint, and package counts from manifests.
  The first run reports five intended missing inventory registrations plus
  one new guard mistake that counted the separate ACK timeline as a second
  runtime map. Register the moved files/test and select the existing TB route;
  do not delete or weaken the separate LR timeline. All 25 tensor tests then
  pass, also under Python 3.12 with UTF-8 mode disabled and the C locale;
  repository text reads explicitly use UTF-8. Offline-package shipping (11),
  CI release graph (18) and the curated
  packaged-audit link check (250 links) also pass.
- Local evidence is retained in `/tmp/suzaku-architecture.cCcpWB/`.
  Seven targeted Rust suites pass **46 tests**. The full all-features regression
  passes **2,035 tests, zero failures, 32 explicitly ignored**, across 170 result
  groups. Its compilation preceded the added child-environment isolation and
  unique marker; the final hardened boundary test is separately recompiled
  and passes **1/1** afterward. Production Rust remains unchanged between
  those runs. Strict all-features/all-targets Clippy (`-D warnings`), tensor
  source-fingerprint validation and formatting pass.
  Builds/tests run serially with one build job, offline dependencies and a
  4 GiB memory ceiling; no installation, input-method service, personal data,
  physical input, model connection, release automation or CI gate is changed.
  These local checks do not qualify native Wayland, physical keyboards,
  cross-platform native behavior or exact-commit package publication.

### Unreleased complete vocabulary gate session sizing — 2026 10 13

- The exact 0.8.9 source candidate `d4196c753176b710cfbedde4bb520a1725410c43`
  fails the [Linux application workflows job](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38348392943/job/115134985334)
  in “Test expanded bilingual vocabulary in real GTK input”. At
  `2026-10-13T04:56:37Z` the complete gate starts; its first private session
  passes 46 authored cases, last `en 'can you hear me cl'` at `05:00:34Z`,
  then exits **124** at `05:00:37Z`, the unchanged 240-second session limit.
  This step reports no candidate assertion or traceback. The original first
  partition contains 56 cases and six additional progress/paging workflows;
  observed case duration, approximately five seconds, exceeds that budget.
  Preserve the failed result; successful package/other jobs cannot replace it.
  The automatic release follow-up is paused; no tag or Release is published.
  The run subsequently completes: all other independent jobs succeed, while
  [the final collector](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38348392943/job/115141641489)
  correctly rejects the failed application gate. Later steps within that failed
  application job remain unaccepted, not implied to pass by the other jobs.
- Split the complete builtin gate into six sequential private display/bus/config
  sessions, with 28/28/28/28/28/27 original tuples, each still covering EN/ZH/JA.
  The first part alone retains three Chinese progress, two Japanese progress
  and one later-page selection workflow: **34+28+28+28+28+27 = 173** total.
  Preserve the exact 167 builtin and 74 pack tuple fingerprints, the three
  physical case/progress loops, paging assertions, pack preparation and
  **240-second** deadline. The separate all-14-pack gate remains two parts,
  37/37 tuples plus five progress workflows; no CI job limit is changed.
- Add checks for exact six-way slices, all extras running exactly once, valid
  focused scopes and invalid-scope rejection before build. For both explicit
  `all` and the unset default, inject failure 42 and timeout 124 at each of the
  six parts: dispatch must stop immediately, preserve the exit code and never
  report complete success. Against the old scripts, the 25-test guard reports
  20 failures; with the partition-only fix, all 25 pass. This is source-only
  red/green evidence, not physical-input or remote acceptance.
- Evidence is retained under `/tmp/suzaku-ci-089-vocabulary.vm2Pro/`:
  `linux-apps-remote.log`, `partition-guard-red.log`, `partition-guard-green.log`
  and `final-gate-remote.log`. The complete isolated rerun
  `vocabulary-all-six-parts.log` passes all **173 workflows** across all six
  parts and exits zero, in approximately **11 minutes 29 seconds** including
  the cached build and session setup. Every part retains its 240-second limit;
  no retries, skipped cases or changed physical assertions. Runs are serial,
  offline and single-build-job with a 2 GiB high / 4 GiB maximum / zero-swap
  task scope. Synthetic diagnostics and editor files are preserved.
- All five AST guards pass **88 checks**; the wrapper, CI graph and tensor-tool
  tests pass another **13 / 18 / 21**, respectively. Both Python 3.12 and 3.14
  execute those same checks successfully, including the 25 partition tests.
  Bash syntax, Rust formatting, diff checks, all 250 source-tree audit links
  and the updated 69-function/79-cell source digest also pass; scores do not
  increase. Local ShellCheck remains unavailable. No local result replaces
  new exact-commit remote CI acceptance or confirms the entire 40-minute
  application-job budget. No production input code, vocabulary, daily
  installation, input service or personal configuration is changed. These
  validation runs did not commit or push; the failed candidate remains unpublished.

### 0.8.9 source release validation — 2026 10 13

- Synchronize Cargo/root lockfile, Android and both macOS bundles to 0.8.9;
  platform build numbers become 39. No dependency or optional-pack version changes.
  Release notes separate the unpublished 0.8.8 source baseline from the last
  downloadable 0.8.7 release and retain Linux Alpha limitations.
- On the versioned source, the complete locked all-feature Rust regression passes
  **2,034 tests**, with zero failures and **32 explicitly ignored** opt-in or
  subprocess fixtures in that invocation. The separate complete private UI gate
  passes **19 tests**, including candidate gestures (8.15 s), suspended adoption
  history, settings, multilingual rendering and single-instance startup.
  Strict all-feature/all-target Clippy passes without warnings (35.59 s).
  Logs are under `/tmp/suzaku-release-0.8.9.NHgMqa/`: `full-regression.log`,
  `ui-gate.log` and `clippy.log`. Builds/native checks remain serial, offline,
  single-job, with a 2 GiB high / 4 GiB maximum / zero-swap task scope.
- Formatting, diff checks, version consistency, 11 pack-shipping tests, 18 CI
  graph tests, 21 tensor-tool tests and the 69-function/79-cell source digest pass.
  Selected observation/fixture/source guards add 133 tests (`source-guards.log`)
  and five historical AST guards add 85 (`ast-guards.log`). A link-check call
  initially omitted its required root argument and exited with usage; the correct
  source-tree invocation checks 250 links successfully, not extracted packages.
  Local ShellCheck is unavailable and remains a required remote Linux step.
  Checksum-pinned Gitleaks 8.30.1 finds no leaks in fetched history or staged changes.
- These local results are not remote release acceptance. The exact pushed commit
  still requires every CI gate and its own accepted artifact, with four verified
  assets, before tagging/publishing. No daily installation, desktop input service
  or user configuration is changed by release preparation.

### Unreleased held Back gesture identity — 2026 10 13

- Reproduce a stale pointer gesture in the standalone editor: adopt `hello`,
  hold Back, adopt `hello world` through the completion helper, redraw,
  then release the old Back press. Its unchanged button geometry previously
  authorized undoing the newly appended edit. A held Back now captures the
  in-memory history revision, draft and language; validate all three before
  release, including after repaint. Entering a native view cancels that local
  Back press without clearing the saved standalone history.
- `CompletionHistory` increments its instance revision once for a successful
  apply/undo or nonempty clear, including mismatched-source undo cleanup.
  Empty clear/undo and rejected/no-op adoption do not increment it. This also
  rejects undo/reapply and clear/reapply cycles with identical final text and
  labels, and works when the 32-entry bound evicts an old edit. No persistence,
  vocabulary, model, history-capacity or keyboard-undo policy changes; no new
  dirty-scene Back hit fallback is added.
- Preserve the existing candidate-gesture test and append fourteen English
  mouse/touch subcases. They exercise word-chip/numeric append, undo/reapply,
  real Backspace cleanup/reapply, native roundtrip, unchanged refresh and
  no-op/invalid choices. The scene is actually presented again without a new
  press; the original location must still hit Back and the saved press instant
  must remain within the unextended baseline tap deadline before release.
  Fresh presses still undo the current edit and duplicate releases stay inert.
  The added cases call production edit helpers directly rather than injecting
  physical keyboard events; numeric adoption shares the panel key handler's path.
  Two unit tests cover revision mutation/no-op behavior and bounded eviction.
- `/tmp/suzaku-held-rewind.IZihF9/native-red.log` preserves the reproduced
  `hello world` to `hello` unintended undo (6.67 s test run). `native-fixed.log`
  passes the complete candidate-gesture test with the added cases in 8.11 s.
  The tests use the existing chrome baseline (also stricter than the touch
  allowance), without resetting timestamps or raising any deadline.
  All runs use a private display/bus/config/socket and keep existing DRI3
  diagnostics visible. These are synthetic gestures, not physical mouse/touch
  device, installed IBus or native Wayland acceptance.
- Final validation retains the same source/test hashes: `regression.log`
  passes 859 ordinary tests across eight targets (24 opt-in tests ignored in
  that invocation), and `ui-gate.log` passes all 19 tests in the complete
  existing UI gate, including the extended candidate test (8.24 s). Its fourteen
  subcases and the separate focused execution are not extra suite test counts.
  Strict all-feature/all-target Clippy passes in 38.12 s (`clippy.log`).
  Formatting/diff checks, all 21 tensor-tool tests and 69-function/79-cell tensor
  validation pass. Hashes preserve all 25 optional packs and three builtin
  lexicon JSON resources. Compilation/native checks run serially with one
  offline build job and a 2 GiB high / 4 GiB maximum / zero-swap task scope.
  No installation, commit, push or remote CI/release acceptance is performed.

### Unreleased suspended standalone adoption-history boundary — 2026 10 13

- Reproduce and fix the native/local configuration-transition gap identified
  below. While a native view owned the chrome, `apply_native_settings` changed
  the standalone engine's language but the manual-edit helper skipped clearing
  its adoption history. Restoring the exact saved text then resurrected an old
  language's reversible edit. Clear this standalone history directly inside the
  existing acknowledged-configuration-change block. Keep the manual-edit native
  guard and native enter/leave behavior unchanged.
- Preserve the existing local invalidation policy for language/model/provider
  configuration changes, including temperature and timeout; do not confuse this
  edit history with the separate committed prediction context. Identical settings,
  shortcut-only changes, ordinary view roundtrips, native manual synchronization
  and host-frame language changes alone retain the independent local history.
  Saved text, caret and drawer state survive; no native operation is emitted.
- Append a helper to the existing private-display provider-context regression,
  preserving every previous assertion. Sixty subcases cover default EN/ZH/JA
  word adoption, both `apply_native_settings` entry branches and ten transition
  conditions. The language-away-and-back case cannot resurrect old edits.
  These branches are called directly: this is not a complete asynchronous
  settings-write/ACK workflow. Empty native queues remain empty; nonempty queue
  lifecycles and physical keyboard behavior are not newly qualified.
- `/tmp/suzaku-history-transition.6WfkmL/native-red.log` preserves the failure:
  the first five preservation controls pass, then acknowledged EN-to-JA change
  restores one history item instead of zero. `native-fixed.log` passes the
  complete provider-context test and all sixty new subcases in 1.84 s.
  Model generation stays disabled, the host sender is an in-memory channel,
  and the private socket must not exist. Xvfb's DRI3 warnings remain visible;
  no personal configuration, installed service or external application is used.
- Final verification on frozen production/test hashes: `regression.log` passes
  857 ordinary tests across eight targets (24 opt-in tests ignored there), and
  the complete existing `test-linux-ci.sh ui` gate passes all 19 isolated tests
  (`ui-gate.log`). Its provider-context test includes the sixty new subcases;
  do not count either the subcases or the focused rerun as extra independent
  suite tests. All-feature/all-target strict Clippy passes in 4.63 s
  (`clippy.log`); formatting, diff checks, all 21 tensor-tool tests and the
  69-function/79-cell tensor validation pass. Hash checks retain all 25 optional
  pack and three builtin JSON resources unchanged. Compilation/native checks
  run serially with one offline build job and 2 GiB high / 4 GiB maximum / zero
  swap task limits. No install, commit, push or remote CI/release acceptance.

### Unreleased standalone number-choice adoption history — 2026 10 13

- Fix the standalone-panel gap identified in the preceding source review:
  `continue_sentence_candidate` used the manual draft-replacement helper,
  clearing completion history after a number choice. Reuse the existing bounded
  `CompletionHistory` edit path instead, with exact before/after payloads and the
  engine's candidate-source draft as `seed_before`. The current UI draft must
  still match that source. Invalid indices, stale source drafts and unchanged
  payloads are no-ops that do not clear history or refresh/cancel derived work.
- Default standalone English, Chinese and Japanese conversions now expose the
  existing Back control after adoption, even when a CJK view has no English word
  chips. Consecutive adoptions can be undone separately. Existing word-chip
  behavior, 32-edit history capacity, literal/manual Space behavior, normal
  text/delete/settings cleanup, explicit mouse-click commits and the native
  host-owned `Adopt` route are unchanged. No vocabulary or model policy changes.
- Append one helper to the existing isolated candidate-gesture test, preserving
  every old assertion. First check the real default standalone engine's three
  language word conversions. Then temporarily supply a real mixed-candidate
  engine for fixed typed word/sentence chains and direct-sentence adoption;
  restore the original engine/language/chrome afterwards. This fixture does not
  turn on authored sentence mixing in the production standalone panel.
  Actual presented Back targets are hit through existing mouse/touch handlers
  in collapsed/expanded representative layouts; duplicate release, exhausted
  history, no-op choices, invalid slots, stale draft, manual edits, ordinary
  Space and normal local-language cleanup all have explicit assertions.
- `/tmp/suzaku-panel-adoption.yeDtxP/native-red.log` retains the expected
  default English failure (history length zero instead of one).
  `native-fixed.log` retains a later new-fixture failure: the English known
  word `hello` is correctly typed as `Word`, not `Literal`, after deduplication.
  Correct only the new no-op lookup to use the exact unchanged payload regardless
  of kind; preserve its full snapshot/history assertions and all old checks.
  `native-verified.log` then passes the complete candidate-gesture test in 7.42 s,
  including old async replacement, held gestures and acknowledged/failed synthetic
  Unix-socket commit delivery. Xvfb's existing DRI3 warnings remain visible.
  This is a private display/bus/config/socket test, not physical keyboard,
  daily-installation or native Wayland acceptance.
- An initial broader-check invocation named the nonexistent
  `ime_panel_controls` target and ran no tests; `regression.log` preserves that
  command error. Its replacement uses only enumerated repository targets.
  The temporary focused runner passes Bash syntax validation; ShellCheck is
  unavailable locally, and was not installed or reported as passing.
- Final verification against the same source/test hashes:
  `regression-verified.log` passes 857 ordinary tests across eight targets
  (24 opt-in tests ignored in that invocation); the complete existing
  `scripts/test-linux-ci.sh ui` gate passes all 19 isolated tests in
  `ui-gate.log`, including the candidate-gesture test above. Do not count that
  focused test twice. Strict all-feature/all-target Clippy with `-D warnings`
  passes in 5.43 s (`clippy.log`). Compilation and native checks run serially
  with one build job, offline dependencies and a task-owned 2 GiB high / 4 GiB
  maximum memory scope with no swap. Formatting/diff checks and all 21 tensor
  tool tests pass; the tensor validates 69 functions and 79 cells. Hash checks
  confirm all 25 optional-pack and three builtin-lexicon JSON files unchanged
  during this fix. This is not remote CI, a full IBus gate or installation
  acceptance; no daily service/configuration, commit, tag or push is changed.
- At this stage a separate source-review follow-up remained: acknowledged language changes
  while showing a native view can skip local-history clearing before restoring
  a saved standalone draft. This native/local transition needs its own isolated
  regression; this patch does not change that path or claim it validated.
  The subsequent suspended-history entry above records its separate reproduction
  and fix.

### Unreleased Japanese grammatical tails before punctuation — 2026 10 13

- Fix a reproduced conversion regression when closing an existing authored
  grammatical fragment: `完了shita!` changed from `完了した` to `完了下!`,
  and the study-pack `引用shita?` similarly became `引用下?`. Preserve the
  matched grammatical spelling before explicit terminal prose marks and closing
  quotes/brackets, including `日本語を勉強shitai。`. This protects existing
  finite authored prefixes, not arbitrary Japanese conjugations.
- Keep the original whole-tail match first. Only if it fails, compare again
  without an explicit trailing punctuation whitelist. The converted output
  retains every mark; sentence suggestions still use the full punctuated query,
  so `完了した!` does not resurrect `完了したら連絡してください。` by
  silently discarding `!`. Unknown text, opening delimiters, code operators,
  line boundaries and unfinished syllables cannot be skipped by this comparison.
  Existing Katakana aliases keep their written form. Independent `下`,
  `入口の下`, `下書き` and `下ごしらえ` remain normal noun conversions.
- Add two helper unit tests and seven independent engine tests in
  `tests/japanese_punctuation_progress.rs`. Fresh builtin and nine-Japanese-pack
  snapshots cover punctuation insertion/deletion, ASCII/fullwidth marks, closing
  quotes, exact primary scores, literal drafts, exact commit/duplicate refusal/
  undo, unknown prefixes, protected text and all seven line-boundary forms.
  These are editable engine seed updates, not physical keys or installed UI.
- Preserve `/tmp/suzaku-ja-punctuation.LIsGoS/unit-red.log` (one pass, one
  expected failure) and `integration-red.log` (three pass, four expected
  failures). The failures show the actual `完了下!` and `引用下?` regressions;
  no old assertion, vocabulary data, ranking fixture, budget or deadline changes.
  The frozen-source focused check (`focused.log`) passes 600 tests: 569 library
  tests and 31 across the new punctuation, existing completion-boundary,
  sentence-progress and adopted-alias targets. Two existing model diagnostics
  remain ignored. Tensor (21), source-shipping (11) and vocabulary-partition
  (22) guard tests pass; all 25 optional pack and three builtin JSON hashes
  match the pre-change snapshot.
  The remaining 40 explicit integration targets (`regression.log`) pass another
  303 tests without overlapping the four focused targets: **903 passed, two
  ignored** across the library and 44 integration targets in total. This includes
  every Japanese-named Rust suite, English/Chinese completion quality, resource
  contracts, pack input edges and all nine shared pack compatibility cohorts.
  The implementation and new test hashes stay fixed across both runs. Builds and
  tests are serial, offline and scoped to the existing 2 GiB high / 4 GiB maximum /
  zero-swap limits. No install, native/physical input, remote CI, commit or push
  is performed, and maturity scores are unchanged.
  Strict all-feature/all-target Clippy with warnings denied passes in 41.82 s
  (`clippy.log`); formatting, whitespace and final tensor-digest checks pass.
- Source review also found a separate standalone-panel adoption-history gap:
  `continue_sentence_candidate` calls `replace_continuing_draft`, which clears
  history, so `rewind_next_token` has no adopted edit to restore. This is not
  an IBus-host finding. Follow up with an isolated native-panel regression in
  `candidates_native_test::check_editable_keyboard_choices`; no panel code or
  personal input service is changed by this punctuation fix.

### Unreleased Japanese reading-boundary and terminal-n continuity — 2026 10 13

- Fix a boundary hole in the preceding pending-syllable change: separate
  unfinished `s h` tokens were concatenated in the converted view and then
  incorrectly probed as `sh`. `引用s h` could offer the authored `引用した…`
  sentence, only to lose it at `引用s hi`. Bound the query's pending letters
  by the raw final ASCII run as well as the converted run, retaining any earlier
  unfinished letters. Complete tokens (`引用 shi t`), word separators and
  trailing horizontal space still work. Main conversion and literal payloads
  do not change; line boundaries never disappear from the full-prefix match.
- A raw single `n`/`N` may now query an authored `na`/`ni`/`no` continuation
  while keeping the existing primary `ん` unchanged. This covers `準備中n`,
  lodging-pack `ホテルn` and study-pack `引用n`, including vowel entry and
  deletion back to `n`. Explicit `nn`, `xn`, `n'`/`n’`, typed Kana, line breaks
  and already converted dictionary endings are not reversed. A known written
  suffix ending in Hiragana `ん` (`すみません`, `分かりません`,
  `申し訳ありません`) stays whole too, including after an adopted prefix.
- Add four `japanese_romaji_token_boundaries` and seven
  `japanese_terminal_n_progress` integration tests plus two bounded-helper unit
  tests. Fresh builtin and nine-Japanese-pack snapshots cover raw/written forms,
  uppercase, horizontal separators, edit/backtrack sequences, exact primary
  text and scores, literal preservation, explicit-nasal spelling, protected
  prefixes, lines and long drafts, and exact commit/duplicate refusal/undo.
  These are engine seed updates, not physical Backspace or desktop acceptance.
  Preserve all older expected values; the helper's earlier unit tests receive
  their original input as the additional raw-seed argument.
- Preserve `/tmp/suzaku-ja-boundaries.pNXBD0/red.log`: 5 pass, 6 expected
  failures before implementation (four separator/edit cases and two pending-n
  cases). The first focused run (`first.log`) passes all 35 tests unchanged.
  Independent review then identified unnecessary probes inside already-complete
  nasal-ending words; the existing whole-prefix match rejected those queries,
  so no incorrect visible sentence was established for that subcase.
  `complete-word-red.log` records the failing helper contract at `sumimasen`;
  the added dictionary-suffix guard avoids generating those queries at all.
  No prior failure is erased, and no old assertion, budget or deadline is relaxed.
- Final frozen-source regression (`regression.log` in the same temporary
  directory) passes 894 tests across the all-features library and 43 explicit
  integration targets; two existing model diagnostics remain ignored. This
  covers the new tests, all Japanese daily/theme workflows, catalog compatibility,
  offline-pack quality and resource contracts, protected input, and Chinese and
  English completion quality. Compilation and tests run serially in the existing
  2 GiB high / 4 GiB maximum / zero-swap task scope, with offline dependencies.
  All-target, all-features Clippy with warnings denied also passes (35.65 s,
  `clippy.log`). The tensor (21), pack-shipping (11) and vocabulary-partition
  (22) guard tests pass, along with tensor/digest validation, formatting and
  whitespace checks. All 25 pack JSON and three builtin JSON hashes remain
  unchanged; the frozen implementation/test hashes also match after validation.
  No install, physical-key/native test, commit, push or remote CI run is performed.
- All vocabulary JSON remains unchanged, with the same 25 optional packs and
  installation capacities. Queries remain model-independent, finite authored
  fallback, capped at five final-vowel probes and the existing 256-character,
  four-sentence and twelve-candidate bounds. Primary text and old weights are
  unchanged; added sentence choices may move lower-priority words under the
  existing page balance. No arbitrary Kanji inference or full Japanese
  morphological/long-sentence coverage is claimed.

### Unreleased Japanese spelling and pending-syllable continuity — 2026 10 13

- Add the explicit Romaji alias `thi -> てぃ`. The existing lodging entry
  `アメニティ` now accepts `amenithi` and the partial `amenith`, including
  uppercase and horizontal reading separators. Keep `ti -> ち`, `di -> ぢ`,
  `tu -> つ`, `du -> づ` and the existing `texi`/`teli` spellings unchanged;
  `ameniti` is not silently corrected. No pack data or model protocol changed.
- Keep matching authored sentences reachable while typing the last incomplete
  syllable: for example `引用 s -> sh -> shi -> shit -> shita`. Use the existing
  converted prefix and at most five final-vowel probes on a one-to-three-letter
  pending syllable, without re-segmenting the draft or inferring new Kanji.
  Append these queries after existing word/full-conversion queries, within the
  same four-sentence, twelve-candidate and 256-character limits. Primary text,
  kinds and weights stay intact; additional sentence choices can move lower
  word choices under the existing page-balancing rules. Not every sentence is
  promised on the first page. A terminal `n` already converted to `ん` remains
  unchanged, and arbitrary sentence readings/morphology are still unsupported.
- Add independent `japanese_romaji_aliases` and `japanese_romaji_progress`
  regressions: pack absent/disabled, lodging alone and nine Japanese packs,
  complete/partial/uppercase/separated spelling, adopted-word continuation,
  literal protection, exact commit/duplicate refusal/undo, and preservation of
  genuine `下書き`/`下ごしらえ` word choices. Two small unit tests pin the bounded
  probe behavior and retain unknown prefixes, line boundaries and written aliases.
  These use private engine snapshots and editable seed updates, not physical
  keyboard events or a desktop installation.
- Preserve `/tmp/suzaku-ja-romaji.6Qeeuk/red.log`: before implementation,
  5 tests passed and 6 failed as expected (missing alias/author-sentence progress).
  The first integrated check (`first.log`) passed 41 tests and failed one new
  assertion: `contains("引用下")` incorrectly rejected the pre-existing complete
  words `引用下書き` and `引用下ごしらえ`, although the target sentence had returned.
  Correct only that new assertion to forbid the exact noun substitution `引用下`,
  and explicitly require both longer words to remain selectable/committable.
  No old assertion, rank fixture, deadline or limit was changed.
- Final resource-capped, offline, single-build-job checks pass **881 tests**:
  565 library tests plus 316 across 41 explicit integration targets, with two
  pre-existing opt-in live-model diagnostics ignored. Coverage includes every
  Japanese-named Rust integration target, English/Chinese core completion,
  resource validation, pack input edges and all nine shared compatibility cohorts.
  The initial shell-built target list was expanded by the scope runner, so
  `regression.log` is credited only to the library; `integration.log` separately
  records all 41 targets passed by explicit name. Source/test hashes stayed
  fixed throughout; all 25 pack JSON files and three builtin lexicons match
  the pre-change hashes. Tensor (21), source shipping (11) and vocabulary
  partition (22) checks pass, with maturity scores unchanged. No native/physical
  input test, installation, package build, remote CI, commit or push was performed.
- Strict all-feature/all-target Clippy (`-D warnings`) also passes in 41.66 seconds
  (`clippy.log`), followed by formatting, tensor-digest and whitespace checks.

### Unreleased Japanese study, cooking and night-sky packs — 2026 10 13

- Add independent optional MIT v1.0.0 data collections
  `org.suzaku.ja.study`, `org.suzaku.ja.cooking` and `org.suzaku.ja.outdoors`.
  Each has 32 readings, 12 continuation contexts and 24 original sentences:
  96 readings and 72 sentences total. Study covers preparation/review,
  textbooks, reading, writing and citations; cooking covers utensils,
  ingredients and preparation; outdoors is specifically night-sky conversation
  and observing equipment, not a general outdoor dictionary or live forecast.
  No private notes, third-party corpus, professional advice or external
  operations are included. Existing Romaji/Kana rules and model interfaces
  are unchanged; these collections remain a finite offline fallback.
- The available catalog now has twenty-five packs (EN 8/ZH 8/JA 9).
  Japanese now covers the same eight broad themes plus its separate rail
  collection; this does not claim equal vocabulary size, morphology or input
  quality across languages. Each new pack uses 68 indexing units; all nine
  Japanese packs total 592, with EN/ZH unchanged at 2,976/622. Preserve the
  previous twenty-two JSON sources, their catalog positions and three builtin
  lexicons byte-for-byte. All installation, language, layer, byte, draft and
  candidate/page limits remain unchanged, including sixteen installed records
  with disabled records still occupying slots.
- Retain six existing compatibility cohorts and every shared quality
  assertion. Add three more, each the original fourteen plus Japanese internet
  and one new theme. Nine separate sixteen-pack cohorts jointly cover the
  catalog; no fixture installs twenty-five at once. A new independent catalog
  suite pins old source hashes, checks exact cohort membership and rejects a
  seventeenth installation without altering registry bytes. Browsing remains
  read-only; `home` distinguishes Japanese family from cooking, just as
  `travel` distinguishes rail from lodging. The source shipping lists and
  navigable README include all twenty-five, without automatic installation.
- Three new suites each use a fixed nine-Japanese-pack registry, covering
  complete supported Romaji (lower/upper case), Kana and written forms,
  word and both authored sentence candidates, selected partials and reading
  separators, all twelve adopted contexts followed by known tails, original
  text protection and exact commit/duplicate-refusal/undo. Absence and
  disabling use fresh snapshots; three representative contexts per pack cover
  four typed provider errors and empty results. URL/code, line boundaries and
  over-256-character drafts preserve literal text rather than inventing a
  continuation. Nine-pack coexistence checks full forms and older controls,
  not every incomplete spelling or failure-mode combination.
- Independent expectations preceded data: the new catalog check records
  1 pass (old hashes) and 3 expected missing-package failures in
  `/tmp/suzaku-ja-learning.Juxaug/catalog-red.log`; the three new language
  targets each record 9 expected missing-package failures in `words-red.log`.
  Preserve these receipts separately from the subsequent integrated runs.
- The first integrated check (`first.log`) passes all **32 tests**: the 27
  new language tests, four catalog checks and the shared quality target across
  nine cohorts. No candidate, data, assertion or deadline adjustment was
  needed after adding the three resources. The three new JSON files total
  13,350 bytes; no model files or executable extensions are bundled.
- Final receipt: `regression.log` passes **729 tests across 27 selected
  lib/integration targets**, with five existing ignores (two opt-in model
  diagnostics and three subprocess-only entry points exercised by parents).
  Strict `cargo clippy --all-features --all-targets -- -D warnings` passes in
  35.96 s (`clippy.log`). Compilation and tests use one build job in a serial
  4 GiB user scope, with no swap. Static shipping/partition/tensor suites pass
  11/22/21 tests; 250 packaged documentation links resolve. Formatting, shell
  syntax and diff checks pass. Previous-source and final-added-file SHA-256
  receipts are retained in the same task directory and verify unchanged
  files throughout validation. Functional tensor remains 69 functions and
  79 cells, with no maturity-score increase.
- No installation, personal services/configuration, commit, push, release or
  archive build is performed. The native/GTK pack fixtures still cover the
  historical fourteen. Source checks do not establish physical-keyboard,
  real-model, clean-package-installation or remote-CI acceptance. Functional
  tensor evidence is extended without changing its maturity scores.

### Unreleased Japanese shopping, lodging and work packs — 2026 10 12

- Add three original MIT, optional v1.0.0 data collections:
  `org.suzaku.ja.shopping`, `org.suzaku.ja.travel` and `org.suzaku.ja.work`.
  Each contains 32 readings, 12 continuation contexts and 24 sentences: 96
  readings and 72 sentences in total. Shopping covers fitting rooms, sizes,
  colours, receipts, wrapping and ordering; lodging covers hotels, reception,
  check-in/out, luggage and facilities; work covers meetings, documents,
  progress, approvals and handover. No purchases, bookings, accounts or work
  systems are accessed. Japanese study, cooking and astronomy remain absent.
- The available catalog grows from nineteen to twenty-two (EN 8/ZH 8/JA 6).
  Each new pack uses 68 indexing units; Japanese collections total 388,
  English/Chinese remain 2,976/622. The sixteen installed-record cap (including
  disabled entries), all byte/layer/language budgets, candidate/page limits
  and algorithms are unchanged. Existing nineteen JSON files and all three
  builtin resources retain their exact bytes; original catalog order is fixed.
  Ship the new JSON through the source package lists, update topic navigation
  and explicitly distinguish Japanese rail from lodging under `travel`.
- Keep the previous three sixteen-pack compatibility batches. Add three more,
  each with the original fourteen plus Japanese internet and one new theme;
  each executes the complete shared quality assertions. Their union
  covers twenty-two, never a twenty-two-pack registry. Independently assert
  memberships, capacity refusal and unchanged registry bytes. Three new
  Japanese suites separately exercise the fixed six Japanese packs together;
  old internet/family cohorts remain intact. Read-only catalog checks cover
  language/topic filters, details and the two Japanese travel collections.
- Fixed independent new expectations were run before adding the resources:
  `/tmp/suzaku-ja-themes.Gr1leL/red.log` records 1 pass (old source hashes) and
  30 expected missing-pack/catalog failures. The first integrated run,
  `first.log`, records 30 passes and one new fixture failure: `ひきつぎし`
  preserves an existing segmented conversion, placing the second authored
  sentence at index 7, not on page one. Keep this failure as evidence; change
  only that new expectation to pin all twelve texts/types and verify the
  page-two payload, one exact commit, duplicate refusal and undo. All other
  full/partial first-page checks remain strict. `pagination.log` then records
  all 18 lodging/work tests passing, including extra written forms for all
  32 entries and work continuation progress for all 12 authored contexts.
- The first wider regression (`regression.log`) records 697 passing tests,
  one failing target and five existing ignores. It exposed a historical
  fixture assumption: the all-readings loop for study/cooking/lodging/work
  always used the Chinese engine. The new Japanese lodging cohort therefore
  failed on `ほてる` → ホテル. Route that loop by the pack's declared language;
  retain every old Chinese reading, spelling normalization, Word assertion
  and every selected Japanese entry. No product language/ranking code or
  limit changes. This corrects test dispatch, not a failed Japanese conversion.
- Final receipt: the corrected six-cohort quality target passes in
  `language-routing.log`; the subsequent complete selected regression in
  `regression-final.log` passes **698 tests across 23 lib/integration targets**,
  with five pre-existing ignores (two opt-in model diagnostics and three
  subprocess-only entry points exercised by their parent tests). Strict
  `cargo clippy --all-features --all-targets -- -D warnings` passes in 33.46 s
  (`clippy.log`). Builds/tests run serially with one build job and a user scope
  bounded at 4 GiB, with no swap. Static shipping/partition/tensor suites pass
  11/22/21 tests, 250 packaged documentation links resolve, shell syntax,
  formatting, diff checks and the old-resource hashes pass. Final added
  source/test hashes are retained in `final-additions.sha256` in the same
  task directory. Earlier failures are retained, not replaced by the final log.
- Coverage is finite: supported Romaji (case, long vowels, small kana and
  n-apostrophe), Hiragana, written words, selected incomplete readings, word
  and sentence payloads, adoption followed by known tails, absent/disabled
  snapshots, four typed provider errors and empty responses, protected URL/
  code/line boundaries, long-draft literals, exact submission and undo.
  The existing spelling `amenitexi` is used for アメニティ; ordinary `ameniti`
  still transliterates differently. Six-pack coexistence checks complete
  word/sentence workflows, not every partial or failure-mode combination.
  Index-based second-page selection is not a physical Page Down test.
- No personal installation, service/config change, commit, push, package build
  or release is performed. GTK/native fixtures remain the historical fourteen;
  source checks do not imply physical-keyboard, real-model or remote-CI
  acceptance. Functional-tensor evidence is updated without raising maturity.

### Unreleased Japanese internet pack — 2026 10 12

- Catch up the internet theme with optional `org.suzaku.ja.internet` version
  `1.0.0`, using the same `internet` / `digital` tags as English and Chinese.
  Add 48 readings, 20 continuation contexts and 40 authored sentences for
  browsing, search, bookmarks, file transfers, sign-in status, posting and media.
  Loanwords such as ブラウザー, ダウンロード and ファイル accompany 検索結果,
  保存先 and 公開範囲. This is finite offline fallback, independent of any model;
  it performs no network/account actions and reads no personal history.
- The catalog now offers nineteen packages (EN 8/ZH 8/JA 3). The new pack uses
  108 indexing units; all Japanese catalog packages total 184, while EN/ZH
  remain 2,976/622. The 16 installed-record limit (disabled entries included),
  2,048 single-pack, 4,096 per-language, byte/layer and candidate/page budgets
  are unchanged. Freeze the previous eighteen JSON files, their full catalog
  prefix and three builtin resources with independent SHA-256 expectations.
- Preserve the two existing sixteen-pack cohorts and all their old assertions.
  Add a third cohort: the original fourteen plus English/Japanese internet;
  all original fourteen are needed by the unchanged shared candidate checks.
  The entire `offline_pack_quality` body runs in a fresh process for each of
  these three cohorts. Their union covers nineteen, not simultaneous installation
  of nineteen. Keep the EN/ZH suites' historical eleven-pack membership by
  naming the two original Japanese IDs explicitly. The new Japanese suite
  separately loads all three Japanese packs plus EN/ZH internet (five total),
  preserving old reading prefixes, 漢字/感じ and 選択/洗濯 priority, 改札/家族/
  窓枠/洗濯物 workflows. New catalog checks reject each internet ID as a
  seventeenth package without changing the registry bytes or loaded order.
- Receipts: `/tmp/suzaku-japanese-internet.VDWKFw`. Fixed independent tests precede
  the new data/catalog: `catalog-red.log` has one pass/three missing-entry failures,
  and `japanese-red.log` has nine missing-entry failures. After registration,
  `japanese-first.log` has seventeen passes/one failure: `ほぞんさ` offers 保存先
  at index 1, its first sentence at 5 and its second at 7, with raw text at 8.
  The new test incorrectly assumed both sentences must always be on page one;
  the second is present on page two. Preserve the failure, both authored choices,
  the old balancing rules and six-slot pages; add a specific page-two selection,
  exact commit/duplicate suppression/undo contract rather than moving old ranks
  or removing the case. Other full/partial inputs retain their page-one assertions.
- Cover complete Romaji (including uppercase), Kana, long-vowel `-`, small-kana
  spellings, apostrophe disambiguation, selected incomplete readings and horizontal
  separators. Adopted-word tests reseed a draft and continue its known sentence,
  not physical keyboard injection. Three representative contexts survive four
  typed provider failures and empty replies; this is not real-provider/HTTP QA.
  Protected URL/email/code examples retain exact literal commits and forbid new
  authored sentences; generic Kana alternatives may still exist. Japanese drafts
  beyond 256 characters remain bounded; no new long-draft window, general
  morphology, arbitrary Katakana reverse lookup or prediction algorithm is added.
- Update portable navigation, Linux shipping/smoke lists and tensor evidence,
  without raising maturity scores. The GTK/native pack fixtures still cover the
  historical fourteen packages, not the new internet themes. No personal
  installation, service/configuration change, commit, push, release or version
  bump. All builds/tests are serial, one build job, inside task-owned 2 GiB high/
  4 GiB max/zero-swap scopes. Final validation results are recorded below.
- `japanese-pagination.log` passes all nine Japanese tests after the fixture
  correction. The `ほぞんさ` case now locks its twelve candidate texts in order,
  both sentence positions and exact second-page payload/type; the normal index/
  commit helpers still demand the first page. This selects a candidate through
  the engine API, not a real PageDown event or a rendered native page.
- The frozen final snapshot passes **667 Rust tests across nineteen targets**
  (`final-regression.log`), zero failures and five explicit top-level ignores:
  two library opt-ins and three parent-invoked snapshot entries. This includes
  the previous sixteen-target/652-test coverage, nine new Japanese workflows,
  four new catalog checks and two existing Japanese backfill regressions.
  The common quality parent's three child cohorts are not counted again.
  Eighteen prior package hashes and three builtin hashes match; new data/test
  checksums are recorded in `final-additions.sha256`.
- Strict all-feature/all-target Clippy passes (`clippy.log`, 32.85 seconds), as
  do eleven shipping checks, twenty-two frozen vocabulary-partition guards,
  twenty-one tensor tests, 250 packaged audit links, shell syntax and formatting/
  diff checks. The tensor digest is
  `dfe9c19f5cbbd4387b1a645e4c6fb12671b2f1eda130cc23cae78b3179b6b7d5`;
  all existing maturity scores are unchanged. No archive/container/native gate
  or remote CI result is claimed for this uncommitted development snapshot.

### Unreleased bilingual internet packs — 2026 10 12

- Append optional `internet` / `digital` collections, version `1.0.0`, for
  browser tabs, search, bookmarks, transfer progress, sign-in status and sharing.
  English has 64 explicit forms (including inflections, not 64 novel roots),
  20 contexts/40 next-word choices and 40 sentences; Chinese has 48 readings,
  20 contexts and 40 sentences. These authored expressions perform no network,
  account or file operations, read no personal history and remain model-independent.
- The available catalog grows from sixteen to eighteen (EN 8/ZH 8/JA 2).
  Installation stays limited to sixteen records, including disabled entries;
  no automatic removal, activation or capacity expansion. New packs use 552/108
  indexing units; language totals across the catalog are 2,976/622/76, each below
  the existing 4,096 budget. Single-pack 2,048 and byte/layer limits also stay fixed.
  All previous sixteen JSON files, their catalog prefix and the three builtin
  resources remain byte-identical to this turn's baseline.
- Replace tests' obsolete assumption that every catalog entry fits together with
  two explicit cohorts, retaining all prior candidate assertions: the historical
  sixteen, and the original fourteen plus the internet pair. The complete old
  `offline_pack_quality` assertion body runs once per cohort in fresh processes.
  New EN/ZH workflow tests each additionally install eight same-language packs,
  the other language's internet pack and two Japanese packs (eleven total), so
  shopping and internet coexistence is covered too. An independent catalog test
  checks the union of both sixteen-pack cohorts is exactly eighteen, all old
  SHA-256 values, and rejection of either new ID as a seventeenth installation
  without changing registry bytes or the loaded order. The original `2 + 0..14`
  capacity test, historical candidate order and all native fixtures stay unchanged.
- Independent fixed expectations precede catalog/data registration. Receipts are
  in `/tmp/suzaku-internet-packs.O8d8TA`: `red.log` records catalog one pass/three
  failures, Chinese nine failures, English three failures plus its parent-invoked
  child entry; failures identify the missing catalog entries. `internet-first.log`
  then passes all sixteen new top-level tests, with the child entry still explicitly
  ignored outside its owning parents. Follow-up review improves one new English
  sentence from `... device from yesterday?` to `... device after restarting?`
  and strengthens Chinese URL/email checks to require exactly the literal row,
  not merely absence of the authored sentence. Neither change relaxes an old test.
- Preserve `regression.log` (635 passes/one failure/four explicit ignores):
  `bundled_collections_match_sources_and_topic_filters_without_installing` catches
  that new English sentence edit made after compilation but while the test run
  was in progress. Its captured left/right values show `from yesterday?` in the
  embedded binary versus `after restarting?` in the source file. This is a local
  validation sequencing error, not an assertion to bypass or evidence of a
  runtime candidate defect. Freeze the edited resources, then rebuild and run
  the complete selected regression again; the exact file/content assertion stays.
- Workflows cover full/unfinished spellings, word/dual-sentence choices, case and
  spacing, long adopted drafts, continuation, exact explicit commit/duplicate
  suppression/undo, and isolated absent/disabled/enabled snapshots. English tests
  all forty branches against four typed failures and empty responses; Chinese
  tests two representative contexts against four typed failures. Synthetic
  providers and draft reseeding are not real-model quality, transport or keyboard
  acceptance. URL/email/code checks protect literals rather than parsing websites.
- Portable navigation, SDK guidance and both Linux shipping lists include the new
  data. GTK and native pack fixtures remain the historical fourteen-pack subset;
  their corruption checks and fixed guards are unchanged. Do not extrapolate
  isolated Rust results to new-pack native/GTK, physical keyboards, personal
  installation, archive/container acceptance or remote CI. No version bump,
  commit, push, release, personal registry, input service or settings changes.
  Validation remains serial with one build job and task-owned 2 GiB high/4 GiB
  max/zero-swap scope; final test receipts are recorded below.
- `final-regression.log`, rebuilt from the frozen final resources, passes **652
  Rust tests across sixteen targets**, with zero failures and five explicit
  top-level ignores (two library opt-ins and three parent-invoked snapshot
  entries). It includes library 563, new internet 16, old shopping 16, family 12,
  resource 15, registry-edge two, inventory seven, SDK one, common quality one
  and offline-pack nineteen. Both quality cohorts execute within the one parent
  test; nested checks are not counted again. The SDK wrapper includes ten Python
  tests, not ten additional Rust tests. Sixteen old pack and three builtin hashes
  match; `final-additions.sha256` freezes the new JSON and test files.
- Strict all-feature/all-target Clippy passes in `clippy.log` (38.43 seconds).
  Eleven shipping-list checks, twenty-two frozen vocabulary-partition guards,
  twenty-one tensor tests, 250 packaged audit links, shell syntax and formatting/
  diff checks pass. The tensor references the new data, tests and cohort helper,
  with digest `2fdc776989c546fd7691e46f121ba6c0fbb21d718ffd8b459d214c36e72fcf26`;
  all existing maturity scores stay unchanged. No archive/native/install gate
  or remote CI was run for this uncommitted snapshot.

### Unreleased bilingual shopping packs — 2026 10 12

- Append two optional `shopping` / `errands` collections, version `1.0.0`, for
  in-store choices, fitting, receipts and exchange questions. English provides
  48 explicit forms, 12 contexts/24 next-word choices and 24 sentences; Chinese
  provides 32 readings, 12 contexts and 24 sentences. Both are original authored
  data, not transactions, stock queries or promises about store policies.
- The catalog is now sixteen packs (EN 7/ZH 7/JA 2); no automatic activation.
  New units are 342/68, with enabled per-language totals 2,424/514/76. Preserve
  the existing 2,048 single-pack, 4,096 language and sixteen-installed-record
  budgets. Disabled packs still occupy an installation slot; users with custom
  packs choose collections rather than assuming every catalog entry must fit.
  All previous fourteen JSON files and three builtin resources are byte-identical
  to this turn's baseline, including earlier uncommitted vocabulary batches.
  A new fixed SHA-256/prefix test preserves every old pack and its catalog order.
- Update catalog/source/shipping lists, portable navigation, current total-count
  assertions and language/topic filters. Keep the original eleven-pack FNV
  checks and the `2 + 0..14` installation-limit test unchanged. The GTK and native
  fixtures remain their fixed historical fourteen-pack subset: native also adds
  a bad registry record, so blindly extending it to sixteen valid plus one bad
  would violate its existing bound. Document this scope without deleting the
  damaged-record assertion, changing frozen tuples/hashes or claiming new native
  coverage. A future native expansion needs separate all-valid/corrupt sessions.
- Evidence directory: `/tmp/suzaku-shopping-packs.nznwSu`. With the old catalog,
  new fixed expectations fail as intended: catalog one pass/three failures,
  English three failures plus its child-only ignore, Chinese eight failures
  (`catalog-red.log`, `english-red.log`, `chinese-red.log`). After registering
  both packages, all old pack/quality/family/inventory tests and new catalog tests
  pass. Chinese initially gives seven passes/one failure (`pack-regression.log`),
  exposing an incorrect new-test assumption that `jiu` can convert to 就.
  Existing data has neither that single-character reading nor 就好; its bounded
  prefix candidates remain 酒店/久等/纠错/就近. Sentences do not infer missing
  phonetic entries, and this is not evidence of a lost valid continuation.
- Correct only the new test contract: retain Han 就 progressing to the first
  authored sentence, use known `le`/了 for the second sentence, retain the
  再决定 path and add a separate `jiu` limitation/raw-preservation/old-order case.
  No dictionary or algorithm is changed to hide the failure. Record 就/就好 as
  a future generic-reading follow-up, not a completed shopping capability.
  English's three top-level tests pass in `english-focused.log`; the explicitly
  ignored child is exercised by parents. Tests cover authored word/dual-sentence
  choices, partial spellings, exact literal text, case/spacing, long adopted drafts,
  commit/duplicate suppression/undo, optional isolation and all-sixteen coexistence.
  Provider errors are synthetic; draft reseeding is not physical keyboard QA.
- Final distinct Rust results: **636 passes**, four explicit top-level ignores
  (two library opt-ins and two parent-invoked subprocess entries). This combines
  the unchanged passing old/catalog targets in `pack-regression.log`, three
  English passes in `english-focused.log`, and the corrected Chinese nine plus
  library 563/resource 15/registry-edge two/SDK one in `verified-regression.log`.
  The SDK wrapper includes ten Python cases, not ten additional Rust tests.
  Strict all-feature/all-target Clippy passes (`clippy.log`), as do 11 shipping,
  22 frozen vocabulary-partition and 21 tensor tests, 250 packaged audit links,
  shell syntax and formatting/diff checks. Fourteen old pack and three builtin
  checksums match; tensor paths/evidence/digest are refreshed without score changes.
- No commit, push, release, version bump, personal installation, input service
  or configuration change. Local compilation/tests use one build job in a
  task-owned 2 GiB high/4 GiB max/zero-swap scope. No new archive build, container
  install, GTK/native input run or remote CI acceptance is claimed.

### Unreleased offline-pack organization — 2026 10 12

- Keep all fourteen shipped JSON files byte-identical: six English, six Chinese
  and two Japanese. Preserve stable IDs, versions, catalog order and all original
  entries, including intentional builtin overlaps and homophones. Add a portable
  language/topic directory in `data/offline-packs/README.md`, distinguishing the
  narrow astronomy and Japanese rail collections from broader topic coverage.
- Add opt-in `pack catalog --details` and `pack inspect FILE`. Default catalog
  remains an ordered manifest array; details/inspect share `OfflinePack::stats`.
  Counts describe declared occurrences, separating word/sentence readings,
  next-word options, standalone/continuation sentences and phrase endings.
  Indexing units reuse the unchanged work-budget calculation, not unique words
  or a quality score. Inspection uses the existing bounded schema/decoder reader
  without reading a registry or initializing the active runtime; it is not a
  signature, license or installed-pack compatibility check.
- SDK collection parameters reject scalar strings/bytes rather than silently
  making one-character entries; nested next-word collections are covered too.
  Lists, tuples and generators preserve order, and a failed layer addition leaves
  the authoring document untouched. Rust remains the authoritative validator;
  the atomic no-clobber output path is unchanged. The SDK README documents source,
  tar and deb tool paths and collection-versus-variadic API usage.
- Both portable READMEs now have explicit packaging entries and tar/deb smoke
  assertions. Shipping checks compare every navigation file/ID/version/language/
  topic against its manifest and reject missing, duplicate or nonportable rows.
  This does not repair all legacy package documentation links: the older copied
  main README link to `data/lexicons/README.md` remains a separate follow-up.
- Evidence: `/tmp/suzaku-pack-organization.28bTnV`. The initial command omitted
  the Linux feature and failed compilation on existing GPU imports before tests
  (`inventory-red.log`); use the project's Linux configuration, not a claimed
  no-feature pass. Before implementation, inventory tests give two passes/five
  failures (`inventory-linux-red.log`). The first new parser incorrectly copied
  an unsized slice (`packs-regression.log`); retain its reference instead, without
  weakening assertions. Corrected eight-target regression passes **42 tests**,
  with one subprocess-only entry intentionally ignored at top level and invoked
  by its parent (`packs-corrected.log`). The SDK target runs ten nested Python
  cases, including validator delegation, unchanged output and temporary cleanup;
  existing SDK integration also invokes the real Rust validator.
- Library regression passes **563 tests**, two explicit ignores (`library.log`).
  The eleven shipping checks, shell syntax, fourteen original checksums and
  formatting/diff checks pass. Strict all-feature/all-target Clippy passes
  (`clippy.log`); the 21 tensor checks and 250 packaged audit links pass, with
  implementation/evidence paths refreshed and maturity scores unchanged.
  Tests are serialized with one build job in a
  task-owned 2 GiB high/4 GiB max/zero-swap scope. No personal registry, IME
  service, settings, installation, package version, commit, push or release is
  changed. No full package build/clean-container install, native input acceptance
  or remote CI was run; previous CI cannot accept these uncommitted changes.

### Unreleased laundry vocabulary and Japanese candidate backfill — 2026 10 12

- Add English `daily_laundry` (eight contexts/16 sentences, zero new index forms),
  Chinese 24 readings/eight contexts/16 sentences and Japanese 12 readings/six
  contexts/12 sentences. New totals: English 6,143 forms/741 contexts/1,446
  sentences; Chinese 3,066/735/1,468; Japanese 402/202/403. All previous resource
  fields and ordered prefixes, including the three uncommitted batches, remain
  unchanged. Fixed fingerprints retain English's 35 prior layers and every first
  index position, Chinese 3,042/727/1,452 and Japanese 390/196/391. Fourteen pack
  checksums match; data stays independent of host and model implementations.
- Independent tests precede appending data: English one pass/six failures,
  Chinese three/five, Japanese three/five; all-pack quality fails for missing
  洗濯物. Complete forms, explicit partials, two sentence branches, literal input,
  horizontal spacing/case, long drafts/adoption, exact and duplicate commit/undo
  and typed model failures are checked. These are finite authored samples with
  synthetic providers and core reseeding, not physical keyboard or model QA.
- Expanding coverage to the existing Japanese family-pack target exposes two
  baseline failures before laundry data: stale 366/184 current totals, and
  `ま` losing the old pack Word 窓 after the previous batch appended 窓枠. The
  latter is not a count-only failure: the active lexicon appends pack entries,
  but the four-word completion cutoff prevents later entries reaching the mixer
  despite unused second-page rows. A separate fixed `し` twelve-word test also
  fails with only four words. Keep all receipts in
  `/tmp/suzaku-laundry-vocabulary.GoOoKD`, including `family-baseline.log`,
  `red.log` and `paging-red.log`; do not reinterpret previous narrower success
  as acceptance of this previously untested family-pack path.
- The first attempted fix enlarges the primary word pool. Its actual failures
  remain in `focused.log`: one library <=4 contract, two new Japanese workflows
  and the old all-pack 準備gadeki sentence contract. Extra word indices reduce
  authored sentence weights and crowd out old continuations. Reject that design.
  The final fix keeps the original four-word pool and original balancing; only
  after balancing, append unique Word entries from a bounded twelve-word scan
  into unused rows, below every existing score. Keep the final IBus twelve-row
  and native byte limits, original literal, dictionary order and sentence scores.
  This adds a bounded scan when Japanese has free rows; no zero-cost or native
  latency claim is made. Model transport and preference behavior are untouched.
- `japanese_completion_backfill` fixes the old ten `し` choices and compares
  every Candidate field for limits ten/twelve; all four old sentence rows and
  weights remain identical. Limits one through ten admit no overflow; added
  進捗/写真 occupy the second page and commit/undo exactly once. Existing family
  homophone and paging assertions are unchanged; only exact current totals are
  updated. After the backfill correction, library, new English/Chinese, family,
  resource and all-pack targets pass; one new Japanese test still overpromises
  first-page visibility for both `sentakumon` sentences. Preserve this failure
  in `focused-backfill.log`, retain first-page full-form checks and give the two
  ambiguous sentaku partials dedicated bounded-page/commit checks. The second
  sentakumon sentence must be on page two. Corrected Japanese nine tests plus
  backfill two/family two/all-pack one pass in `focused-corrected.log`.
- Serial, single-job, task-local 2 GiB high/4 GiB max/zero-swap checks only; no
  personal IME service, configuration, version, commit, push, tag, release or
  installation change. The older `e416e86` CI does not validate this dirty tree.
  A separate review notes the historical 调试 entry uses `diao'shi`; leave that
  pre-existing resource unchanged for a dedicated reading-quality follow-up,
  without asserting that spelling is linguistically correct in new tests.
- Final expanded vocabulary/boundary regression passes **688 tests across 90
  integration targets**, zero failures or ignores, including all daily targets,
  the old Japanese family pack and new backfill tests. A further seven targets
  pass **71 tests** covering model merge/edit preservation, learned preference
  order, native payload budgets and Chinese/English family packs. The English
  family subprocess-only entry is explicitly ignored as a standalone test and
  is invoked by its owning parent. With the non-overlapping 563 library tests,
  15 resource contracts and all-pack quality, this is **1,338 distinct passing
  top-level Rust tests**, two existing library ignores plus that subprocess
  entry. `regression.log` and `mix-regression.log` preserve the final receipts.
  This is not a full native, installed or remote-CI acceptance claim.
- Strict all-feature/all-target Clippy passes with warnings denied; 21 tensor
  validator tests, six pack-shipping tests, the refreshed source digest,
  250 packaged audit links, formatting and diff checks pass. Independent
  cross-review found no remaining blocker within this scope. The final change
  preserves all prior resource prefixes and fourteen pack bytes; maturity
  scores are not increased from these synthetic/local checks.

### Unreleased household reports and repair appointments — 2026 10 12

- Append English `daily_repairs` with eight contexts/16 sentences and zero new
  index forms, Chinese with 24 readings/eight contexts/16 sentences, and Japanese
  with 12 readings/six contexts/12 sentences. Totals: English 6,143 indexed forms,
  733 contexts/1,430 sentences; Chinese 3,042 readings/727 contexts/1,452 sentences;
  Japanese 390 readings/196 contexts/391 sentences. Expressions describe household
  faults, request a visit or ask about progress, without giving repair instructions.
- Fixed expectations precede data additions. Initial receipts are English one
  pass/six failures, Chinese two passes/six failures, Japanese three passes/five
  failures; the all-fourteen-pack test also fails for missing new data. One Chinese
  failure is a new-test baseline mistake: `baoxiu` already ranks 保修 before 报修.
  Correct only that new expectation, require both choices and their original order,
  and verify the corrected negative-baseline test passes before appending Chinese
  data. No production ranking changes. Preserve all receipts and pre-batch JSON
  snapshots in `/tmp/suzaku-repairs-vocabulary.58RqJM`.
- Fingerprints lock the prior 34 English layers, 725 contexts/1,414 sentences and
  all 6,143 first index positions; Chinese 3,018 readings/719 contexts/1,436 sentences;
  Japanese 378 readings/190 contexts/379 sentences. Direct comparison also confirms
  every previous top-level field and ordered array prefix is unchanged, including
  both earlier uncommitted batches. The fourteen recommended pack checksums match.
- New fixed tests cover complete forms, explicit partials, both sentence branches,
  original input/case/spacing, bounded candidates, adopted/reseeded continuation,
  exact commit/undo and typed unavailable/missing/timeout/HTTP-error/empty-provider
  fallback. Chinese checks 24 complete readings and 22 specific partials; wide
  stems retain raw input and prior words rather than forcing every new match onto
  page one. Japanese checks 17 explicit partials plus a repeated complete reading;
  legacy homophones/grammar tails and the existing 256-character conservative
  boundary remain unchanged. Error-provider coverage is all 16 English branches,
  two Chinese examples and one Japanese example, not real-model or native input QA.
- The first post-data run passes **601 tests**: 562 library, 23 new regression
  cases, 15 resource contracts and the fourteen-pack quality target, with two
  explicitly ignored existing library checks. Read-only cross-review finds no
  data blocker; strengthen the Japanese helper to check the duplicate commit's
  empty result/unchanged committed text, and assert both fixed-array lengths so
  `zip` cannot silently lose coverage. No assertion or timeout is relaxed.
- Only vocabulary resources, tests/current-total assertions and these records
  change. Model/host/decoder behavior, capacities and personal installation stay
  untouched. All Rust checks run serially with one build job and a task-owned
  2 GiB high/4 GiB max/zero-swap memory limit. No version change, commit, push,
  package, installation or service/configuration change is included; the earlier
  `e416e86` CI result does not validate these uncommitted additions.
- Expanded regression passes **660 tests across 85 integration targets**, zero
  failures or ignored checks, including every daily-vocabulary target and the
  strengthened Japanese cases, reading/completion boundaries, long drafts and
  offline packs. With the non-overlapping library/resource/pack-quality targets,
  this is **1,238 distinct passing Rust tests** and two explicit library ignores;
  it is not the whole workspace/native/installed suite. Keep `focused.log` and
  `regression.log` alongside the original failures.
- Strict all-feature/all-target Clippy passes with warnings denied. The 21
  tensor-validator tests, six pack-shipping tests, refreshed source digest,
  250 packaged audit links, formatting and diff checks pass. Cross-review and
  direct comparisons preserve all old data/positions; feature maturity scores
  are not increased on the strength of this authored vocabulary batch.

### Unreleased parcel collection and delivery vocabulary — 2026 10 12

- Continue Chinese/English fallback after the visits batch, preserving that
  entire uncommitted baseline. Append English `daily_delivery` with eight
  contexts/16 sentences and no new index forms; Chinese adds 24 readings,
  eight contexts and 16 sentences. Totals are English 6,143 indexed forms,
  725 contexts/1,414 sentences and Chinese 3,018 readings/719 contexts/1,436
  sentences. Japanese remains 378/190/379; all fourteen pack files stay intact.
- Fixed independent expectations run before data: English one pass/six
  failures; Chinese three passes/five failures; the fourteen-pack combination
  fails on the absent new 快递到了 sentence. Preserve these receipts and the
  exact pre-batch JSON snapshots in `/tmp/suzaku-delivery-vocabulary.p1aRtO`.
  Old 33 English layers/717 contexts/1,398 sentences and all 6,143 first index
  positions, plus Chinese 2,994 readings/711 contexts/1,420 sentences and flags,
  have fixed fingerprints. No historical record is replaced to remove overlap.
- New tests cover full forms, specific partials, both sentence branches,
  raw/spacing/case preservation, adopted long drafts, explicit commit/undo and
  typed provider failures/empty results. Chinese `mianda` and `kuaidida` are
  deliberately broad: keep older words rather than promising every new word
  on those stems; the 24 complete forms and 22 explicit partials have separate
  checks. Appending an explicit reading can classify a former composed result
  as Word, without claiming identical candidate arrays for every prefix.
- No model/host/decoder behavior or capacity limit changes; only resource data,
  tests and current-total assertions change. No real tracking, address lookup,
  account data, collection code, personal input history or notification service
  is used. These finite authored examples are not open-ended model quality or
  native keyboard acceptance. All Rust compilation/tests remain serial with
  one build job and task-local 2 GiB high/4 GiB max/zero-swap memory limits.
- The earlier repair `e416e86` has passed all eight checks in
  [CI 38233712926](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38233712926).
  Its one-shot monitor is paused and no release was published. That historical
  result does not validate either subsequent uncommitted vocabulary batch.
  No version change, commit, push, installation or service/configuration change
  is included here.
- After the append, the first fixed-data run passes all **593 tests** across
  the library, the two new targets, resource contracts and fourteen-pack quality
  (two existing library checks explicitly ignored). The adjacent regression
  passes **248 tests across 31 targets**, zero failures/ignored checks, including
  visits, household, mealtime, care, reading/continuation boundaries, long drafts
  and pack behavior. This is **841 distinct passing Rust tests**, not a full
  native or whole-workspace suite; no new assertion or timeout adjustment was
  needed after adding the fixed data. Receipts remain in `focused.log` and
  `regression.log` beside the pre-data failures.
- Strict all-feature/all-target Clippy passes with warnings denied, alongside
  21 tensor-validator tests, six pack-shipping tests, the refreshed source digest,
  250 audit links, formatting and diff checks. Independent baseline comparison
  confirms both prior JSON prefixes are unchanged and Japanese/the fourteen
  recommended packs are byte-identical to the start of this batch. No new
  remote CI or installation acceptance is claimed.

### Unreleased visits and Japanese mealtime vocabulary — 2026 10 12

- Resume fallback vocabulary after `e416e86`; the CI monitor still checks that
  exact earlier repair, not these uncommitted additions. No version change,
  commit, push, tag, release or personal installation is part of this batch.
- Append English `daily_visits` (eight contexts/16 sentences, zero new indexed
  forms), Chinese visits (24 readings/eight contexts/16 sentences) and Japanese
  mealtime/tableware (12 readings/six contexts/12 sentences). Current totals:
  English 6,143 index entries/717 contexts/1,398 sentences; Chinese 2,994
  readings/711 contexts/1,420 sentences; Japanese 378/190/379. The three data
  resources remain independent of model and host implementations. All old
  content/order and English first index positions are fingerprinted; all fourteen
  recommended pack bytes, capacity limits and production language code remain
  unchanged (only two language modules' current-total test assertions update).
- Keep the pre-data failures in `/tmp/suzaku-visits-vocabulary.LGEJru`:
  English one pass/six failures, Chinese two/five, Japanese one/five. The Japanese
  baseline also catches a new-test mistake: partial `bango` has an unchanged
  kana first candidate, with 晩ご飯 before 番号 later on page one; correct that
  new expectation without changing production ranks. First post-data runs pass
  Japanese and the fourteen-pack combination, with one new-test contract error
  each in English/Chinese. English `win` is an existing word, so exact raw text
  may be a deduplicated Word rather than Literal; the corrected helper requires
  one exact, local raw-text candidate and preserves exact commit/undo checks.
  Chinese `qingji` has eight older matches before 请进: require all 24 full
  readings and 19 specific partials, separately preserve old choices and literal
  input for five broad stems. Do not enlarge capacity or displace old words to
  pretend every ambiguous short prefix can show a new completion.
- The corrected new cases pass 21 tests and the all-feature library passes 562
  tests with two explicitly ignored checks. The resource target catches one
  additional stale current-total assertion (367 Japanese continuations versus
  the new 379); update that current count, retaining its old 14-context hash
  and every other historical fingerprint. Preserve this failed target receipt
  rather than labeling the first broader run successful.
- New tests cover word/sentence reachability, raw/case/spacing preservation,
  adopted/reseeded continuation, line/protected-token boundaries, exact commit
  and undo, and typed provider failures/empty results. These are synthetic
  engine checks, not native keyboard, real HTTP/model, desktop installation or
  open-ended language-quality acceptance. Japanese's existing long-draft bound
  and grammar behavior are unchanged. All compilation/tests use serial,
  single-job, 2 GiB high/4 GiB max/zero-scope-swap limits.
- Final expanded regression passes **648 tests across 83 integration targets**,
  zero failures or ignored checks: every daily-vocabulary target plus reading,
  sentence/partial completion, protected-context, long-draft, fallback and pack
  regressions. Combined with the library this is **1,210 distinct passing Rust
  tests and two explicitly ignored library checks**, not a full-workspace/native
  suite. Strict all-feature/all-target Clippy passes with warnings denied.
  The 21 tensor-validator and six pack-shipping tests, updated source digest,
  250 audit links, formatting and diff checks also pass. Final receipts are
  `regression.log`, `clippy.log` and `tensor-tests.log` beside the retained
  earlier failures. There is no new remote CI or package/installation receipt
  for these uncommitted vocabulary changes.

### 0.8.8 preference restart readiness repair — 2026 10 12

- Repair commit `660950242a47ee1ad5019a34a81345ddc848f40a` passes the new
  settings-focus guard, but [CI 38229734734](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38229734734/job/114745985217)
  fails `preference_host` at the first restart: `Factory.CreateEngine` reaches
  its unchanged 2,000-ms D-Bus deadline before any learning, save or clear case.
  This is not the 120-second fixture timeout or evidence of lost preferences.
  Exact job/step and logs remain in `/tmp/suzaku-ci-6609502.OcLSJV`; no CI rerun
  or publication is performed and the automatic follow-up stays paused.
  The completed remote run passes Linux applications, packages/clean install,
  formatting, secrets and both desktop checks; the aggregate fails because the
  core regression failed. Those successful lanes do not authorize publication.
- The unchanged local nine-workflow baseline passes. Source inspection also
  rules out the proposed registration-before-socket ordering: production binds
  the companion socket only after factory/name/component registration succeeds.
  The remote trace does not identify why that particular creation call stalled.
  Do not label this follow-up as a proven fix to the remote root cause.
- A definite fixture gap remains: restart waits only for a socket pathname,
  unlike initial startup's responding-host checks. The new helper spends the
  **same single five-second startup budget** on binding plus an actual `W`
  response with a new, nonempty host identity and an empty, unfocused, public
  state. It then issues exactly one unchanged `CreateEngine` call. Missing/stale
  replies, private/draft state, child exits and real engine timeouts still fail;
  no retry, extra startup wait, relaxed assertion or global deadline increase.
- A separate diagnostic gap discarded per-host logs with the temporary test
  directory. Failed runs now report the phase, owned process state, text-free
  snapshot metadata and bounded tails of the three newest host logs before
  cleanup; startup stdout and stderr share each owned log. Cleanup/diagnostic
  errors cannot replace the primary exception. Logs never read the cache file
  or print draft/candidate text from companion frames.
- Deterministic tests execute the real readiness helper and the original shared
  wait loop without GI or a desktop. The old ordering produces 22 failing
  assertions across 14 tests (including subcases), retained alongside the
  baseline and fixed checks in `/tmp/suzaku-preference-restart.waF57d`.
  All 21 final readiness/diagnostic cases pass, including child death coincident
  with an acknowledgement, log bounds/privacy and preservation of primary
  exceptions. The fixed native target passes both Rust tests and all nine
  original preference workflows. AST comparison confirms their exact original
  case bodies and isolation/outer-runner functions remain unchanged.
  The guard is part of the existing Linux Rust test target; the shared IBus
  fixture, production code, injected fsync library and CI workflow are unchanged.
  Personal installation, services, settings and model/network behavior are not
  modified. Local results cannot replace new exact-commit remote acceptance.
- The final all-feature Rust run passes **1,796 tests**, zero failures and
  **30 explicitly ignored** opt-in tests across 134 result groups. Strict
  all-feature/all-target Clippy passes with warnings denied. The four targeted
  source guards (restart, settings focus, CI graph and tensor) pass 75 checks;
  refreshed tensor fingerprint, 250 audit links, formatting and diff checks
  pass. The native/full/Clippy runs are serial, one-build-job, memory-capped
  (2 GiB high, 4 GiB max, zero scope swap); logs remain beside the baseline.
  This does not establish a new package build, personal-desktop acceptance or
  the cause of the remote timeout. No commit, push or release is performed.

### 0.8.8 settings-focus fixture repair — 2026 10 12

- Remote run [38224763030](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38224763030)
  for `0d2236b2a637f1295445ecf1fcd2c99c45828caa` fails the application job's
  auto-layout settings-return stability check. The final host frame is unfocused
  and empty while X11 still owns the editor. The old assertion text incorrectly
  suggests that this alone proves a newly created draft; it does not. Preserve
  the remote receipt in `/tmp/suzaku-release-0.8.8.WCaoLg`; publication is paused.
- The unchanged local baseline passes 42 auto-layout workflows, so the exact
  remote failure is not locally reproduced. Deterministic event ordering does
  expose a fixture gap: an old focused snapshot can satisfy the return wait
  before delayed host focus events arrive. The first new guard has ten failures
  across eleven tests against the old code; retain it and subsequent receipts
  in `/tmp/suzaku-auto-focus.9wCnyI`.
- Settings now requires a fresh host/context/revision boundary and a different
  IBus input context before changing layout, then a fresh boundary after the
  final pre-restore snapshot and the exact original input context on return.
  The first repair incorrectly required the outbound host to stay unfocused;
  its native failure is retained. Global-engine IBus may instead focus a fallback
  context. Add a deterministic focused-fallback case and use input-context
  identity plus freshness, not that boolean assumption, for the handoff.
- Review adds two failing cases for an intermediate focused fallback and loss
  of the original input context during stability. A further failing case guards
  host replacement/private frames during settings, before recording a new
  return baseline. Both the initial late rejection and the corrected pre-restore
  rejection are recorded. The final guard passes all 15 cases, executing the
  real fixture functions with controlled event timing.
  Transient nonempty frames and GTK insertions remain failures even if later
  cleared; late focus loss still fails immediately. The original 4-second wait,
  150-ms stability interval and 240-second runner deadline are unchanged. A
  Linux Rust integration target runs this guard in the existing full-test gate;
  no CI command, gate, runner or production code is changed.
- A matrix command mistakenly uses `SUZAKU_GTK3_QA_SYNC_MODE=0`; the unchanged
  runner rejects it before starting a native workflow. Preserve that receipt
  separately and correct only the invocation to the documented `default` value.
- The final source passes both default and synchronous GTK/IBus transports for
  auto-layout (42 each), bottom-layout (39 each) and caret-following candidates
  (30 each): **222 native workflows across six isolated sessions**, including
  real card clicks, pagination, adoption/undo, touch keys and window movement.
  `accepted-*-sync*.log` identifies these final local receipts, not accepted
  release artifacts. All native/build runs are serial in task-owned 2 GiB
  high/4 GiB max, zero-scope-swap scopes with one Cargo build job.
- The new Rust integration target passes and executes the 15-case guard in the
  normal test path. Strict all-feature/all-target Clippy, 18 release-graph,
  13 X11-focus and 21 tensor-validator checks, the refreshed source digest,
  250 audit links, formatting and diff checks pass. All unrelated fixture AST
  bodies, the complete native runner and CI workflow remain byte-for-byte
  unchanged against the candidate. This is targeted validation, not a new full
  Rust-suite or packaging run; the earlier 1,794-test result remains historical.
- Local isolation checks do not qualify a new clean remote commit or establish
  the exact cause of the original remote ordering. No tag, release asset,
  personal installation or input-method service is changed by this repair.

### 0.8.8 release preparation — 2026 10 12

- Synchronize Cargo/package version to 0.8.8 and macOS/Android build number 38.
  Include the preference persistence/clear feedback work and household/mealtime
  fallback batches, with updated release, privacy and data-management guidance.
  `ring` 0.17.14 becomes a direct dependency without changing its locked version.
  No personal installation or input-method configuration changes.
- Retain release receipts in `/tmp/suzaku-release-0.8.8.WCaoLg`. The first versioned
  full all-feature Rust run stops in the library at two obsolete vocabulary-total
  assertions: 560 passed, two failed and two explicitly ignored. The added data
  already passed focused checks; update only the current Chinese reading and
  English context/sentence counts, retaining all uniqueness/reachability/rank
  assertions and historical fingerprints. The original failing log is preserved.
- After that explicit count repair, the complete versioned all-feature suite
  passes **1,794 tests**, zero failures and **30 explicitly ignored** opt-in checks
  across 133 result groups, including the nine-group private native preference
  gate. All 20 CI source/adapter suites pass 275 tests, with the tensor source
  check, six pack-shipping tests and 250 repository audit links also passing.
  Checksum-pinned Gitleaks 8.30.1 finds no leaks in the staged release or the
  existing 131-commit history. Local ShellCheck is unavailable and remains a
  required remote check. A mistaken `--help` invocation of the positional-only
  audit-link checker reports a missing directory; its correctly scoped repository
  check passes, without changing the checker or its assertions.
- Final strict all-feature/all-target Clippy passes with warnings denied, along
  with formatting and diff checks. Local compilation and tests remain serial
  under one-job, 2 GiB high/4 GiB max, zero-scope-swap limits; no native deadline
  or assertion is relaxed to obtain acceptance.
- Complete clean-commit CI, native/application gates, package-content checks and
  clean Ubuntu 24.04 installation/upgrade/removal remain publication prerequisites.
  Do not tag or upload an incomplete candidate as an accepted binary release.

### Post-0.8.7 everyday mealtime vocabulary — 2026 10 12

- Append `daily_mealtime`: eight English contexts/16 sentences, plus 24 Chinese
  readings/eight contexts/16 sentences for passing dishes, tableware, serving,
  meal progress and taking food away. English reuses all existing forms: 6,143
  index entries, now 709 contexts/1,382 sentences. Chinese totals are 2,970
  readings, 703 contexts and 1,404 sentences. Serving 盛 uses `cheng`, while
  remaining 剩 uses `sheng`. No food-storage advice or personal-history corpus.
- Preserve fixed pre-data failures in `/tmp/suzaku-mealtime-vocabulary.3plEqE`:
  Chinese has two passing/five failing tests; English one passing/six failing.
  The fourteen-pack combination separately exposes the absent rice sentence.
  After the data append, all seven new tests per language, 15 resource-contract
  checks and the complete fourteen-pack quality test pass on the first run.
  Cases cover complete/partial spellings, raw text, case/spacing, adopted long
  drafts, line/protected-token boundaries, exact commit/undo and synthetic model
  unavailability. Existing content/order and all English index positions are
  fingerprinted independently; current resource totals are updated explicitly.
- The twelve older household, daily-needs, completion, reading-boundary,
  protected-context, long-draft and offline-pack targets pass all 117 tests on
  their first run. Together with the 30 focused checks this is **147 passing
  tests across 16 targets**, zero failures or ignored tests, not a full-suite
  claim. Strict all-feature/all-target Clippy passes with warnings denied;
  formatting/diff checks, 21 tensor-validator tests and the refreshed tensor
  source digest also pass. Test and Clippy receipts stay beside the pre-data
  failures. Cargo checks run serially with one build job and a 4 GiB memory cap.
- Japanese, all recommended pack bytes, language/model/host implementation,
  capacity limits and previous acceptance thresholds are unchanged. New built-in
  entries still require a rebuild/reinstall. This round does not install, change
  personal input state, commit or push; engine reseeding and typed provider errors
  do not establish physical-key, GTK/Wayland, HTTP or actual model acceptance.

### Post-0.8.7 everyday household vocabulary — 2026 10 12

- Return to Chinese/English fallback vocabulary: append `daily_household` with
  eight English contexts and 16 sentences, plus 24 Chinese readings, eight
  contexts and 16 sentences. Cover dishes, wiping surfaces, rubbish, wet floors,
  putting things away and laundry. English reuses existing forms: 6,143 indexed
  forms, now 701 contexts/1,366 sentences; Chinese is now 2,946 readings,
  695 contexts/1,388 sentences. Japanese and all fourteen optional pack files
  remain unchanged. No model/host coupling, algorithm change or capacity increase.
- Author independent fixed tests before appending data. English RED is one pass
  and six failures, Chinese two passes and five failures; the all-pack quality
  test also reproduces missing `i can wash the dishes` on page one. Preserve
  these logs under `/tmp/suzaku-household-vocabulary.VIvWzo`. After the append,
  all seven new English and seven Chinese tests and the complete existing
  fourteen-pack combination quality test pass on the first run. New checks
  protect all previous index positions/content, explicit and unfinished spellings,
  literal text, case/spacing, adoption/continued drafts, one-time commit/undo,
  line/protected-token boundaries and synthetic missing/failed/empty predictions.
  The existing `yi'jia` first choice remains 衣架; appended 衣夹 is selectable.
- The first older regression run stops on two obsolete full-resource counts in
  the historical function-word tests. Scope their unchanged fingerprints to
  their original 2,922-reading/687-context window, and keep exact current totals
  in the resource-contract test. No old ranking/behavior assertion, fingerprint,
  model deadline or native fixture is relaxed. Re-run those tests together with
  the remaining vocabulary, family-pack and long-draft suites: all **191 tests
  pass across 19 targets**, with one existing process-child helper ignored by
  default. Together with the 15 new/combined checks this is **206 passing tests**,
  not a full-suite claim. Final receipts remain beside the original failures.
- Strict all-feature/all-target Clippy initially flags the new English fixture's
  nested tuple type; split its branch into a named type without changing data or
  assertions, then pass with warnings denied. Formatting/diff, 21 functional
  tensor tests, the refreshed source digest and six pack-shipping checks pass.
- Engine adoption uses explicit reseeding and synthetic provider failures, not
  physical key dispatch or actual HTTP/model quality. No personal history,
  installation, service, keymap or cache changed; no commit/push or release.
  Embedded data takes effect only after rebuilding/reinstalling. Tensor scores
  stay unchanged; this is not a new full-suite or native desktop acceptance.

### Post-0.8.7 preference tray feedback — 2026 10 12

- Fix two source-level UX gaps: a clear that completed after the client's timeout
  could leave a permanent generic operation error, and persistence labels/file
  diagnostics were missing translations. Keep an accepted host epoch/task receipt
  on failure, expose strictly validated clear status, and reconcile only that
  exact receipt on subsequent read-only refresh. Keep the original one-F/700ms
  operation budget and the legacy RAM-only API. Restart, supersession, missing
  acknowledgement and malformed completion never imply successful deletion.
- Separate clear feedback from unrelated activation/settings errors. Show clearing
  separately from saving, retain actionable failure detail, add remembered count
  and an explicit refresh action, and disable repeated clears while the host
  reports pending. New learning dismisses the old cleared-cache notice. Coalesce
  menu-open/explicit refreshes without blocking activation preparation or adding
  background polling. Add 31 resource keys across all eight UI languages,
  including all 18 preference-file diagnostics; translate owned error payloads
  before menu truncation, preserving access-key escaping.
- Focused verification passes 14 protocol, 19 tray and three localization tests;
  the final tray run also asserts diagnostic retention and removal. The unchanged
  nine-group private native persistence gate and strict all-target/all-feature
  Clippy pass. Formatting/diff and all 21 functional-tensor checks pass. Receipts:
  `/tmp/suzaku-preference-feedback.fa3Ewv`. This is a scoped follow-up, not a rerun
  of the preceding 1,758-test full suite. No personal cache/settings, installed
  binaries, services or desktop input state changed; no commit/push, packaging,
  remote CI, rendered-menu or physical-keyboard acceptance is implied. Retain
  the existing tensor scores and historical failures/results.

### Post-0.8.7 preference exit/recovery privacy — 2026 10 12

- Extend the new isolated native gate without changing its original eight
  workflows, input assertions, 120s private-session cap or the host's 700ms
  shutdown bound. First prove that SIGTERM while a real staging `fsync` is held
  flushes the latest coalesced choice if released during shutdown, including
  restored ranking. Then hold a second save past shutdown: the host truthfully
  warns that saving is unconfirmed and preserves the last published cache,
  but the first run reproduces **one abandoned sensitive temporary file after
  restart**. Keep `/tmp/suzaku-preference-lifecycle.Q41Srp/native-orphan-red.log`
  as a failed receipt; this is a real recovery/privacy defect, not a report-count
  failure, and it does not damage the published cache.
- Give preference staging its own `.suzaku-preferences-<pid>-<sequence>.tmp`
  namespace. Generic settings/backup staging names and publication behavior stay
  unchanged. On startup and explicit clear/reset, hold the exclusive preference
  lease, validate the whole bounded inventory, then remove only owned/private,
  single-link regular files with exact canonical names and sync the parent.
  Never parse/replay partial staging or sweep generic temporary files, recurse,
  follow links or remove unrelated files. Limit inventory to 128 entries and
  64 staged files; exceeding a limit or encountering unsafe staging reports an
  error before any deletion. Canceled clear/reset also leaves files intact.
- A timed-out bootstrap must keep its one worker's lease until that worker
  actually exits; the returned error now specifically describes restore timeout,
  rather than falsely reporting another writer. A test-only bootstrap barrier
  checks bounded return, continued exclusive ownership, no late cache handoff,
  eventual lease release and preservation of the published bytes. No production
  barrier, replacement-worker retry, longer deadline or input-side disk I/O is added.
- First focused verification passes **558 library tests**, two explicitly
  ignored, all **19 persistence** and **13 unchanged learning** tests, plus the
  now **nine-group** real native gate. Its timed-out shutdown restarts with zero
  abandoned preference staging, restores only the last published cache, and
  still clears through the existing acknowledged protocol. Four added storage
  tests cover namespace preservation/lease contention, canceled clear/corrupt
  reset, five unsafe staging types and both resource limits; another library
  test rejects invalid staging namespaces before file operations. No personal
  cache/settings, input source, keymap, daily installation or service is modified.
  Native menus, physical typing, actual model quality and non-Linux persistence
  are not implied.
- The first full all-feature run passes **1,758 tests**, zero failures and
  **30 explicitly ignored** checks across 129 result groups. Strict all-feature,
  all-target Clippy passes without warnings. Add an exact near-eight frequency
  assertion to the new pending-shutdown case, then independently pass all nine
  native groups again; this verifies the final coalesced snapshot, not just a
  nonempty file. Both original complete default and inline IBus gates pass their
  whole core and all 106 HTTP failure/timeout fallback cases per mode, keeping
  their original 120s private-session bounds. Nine original source guards,
  the unchanged prediction-test prefix, formatting/diff checks, all 21 tensor
  checks and 18 CI-graph checks pass. Receipts remain in the lifecycle directory
  above; verification is serial and memory-capped. No commit/push, package,
  installation, remote CI or release is part of this follow-up.

### Post-0.8.7 native preference persistence — 2026 10 12

- Follow the user's default-on/anytime-clear policy in the Linux source host,
  leaving other hosts memory-only. Bootstrap the validated cache on a worker
  before entering IBus, capped at 500ms, and refuse late replacement. Use the
  normal XDG state home or an explicit configuration's isolated sibling directory;
  never let a config override fall back to personal state. No installed program,
  personal cache, configuration, input source, keymap or service is changed.
- One lifetime worker owns the private file lease. Input callbacks only capture
  changed confirmed RAM state; coalesce to one latest save plus one priority
  clear, with at most one active operation. No input-session/queue mutex is held
  during parsing, writes or sync. Revalidate a staged save before publication;
  superseding mutations, clear or privacy discard its temporary file. Clear
  fences still reject all pre-clear revisions, including after newer input.
- Explicit global clear works even in a private context: capture only the
  emptied cache, never the private draft. A corrupt/oversized startup file remains
  unchanged on ordinary input; an explicit owned/private reset may delete that
  exact file under the exclusive lease and rebind the empty cache. Another
  writer, symlink or insecure file cannot be erased through that reset. Preserve
  existing external-conflict rejection and communicate failures truthfully.
- Reuse the unchanged C `F` branch without blocking it. Disk clear returns an
  accepted operation, not `ok:true`. Tray/client follows read-only `S` receipts
  bound to both a process-local epoch and operation number, on the original
  single 700ms budget, never repeating `F`. Only completed deletion + parent
  sync qualifies success; empty, mismatched, restarted, failed or incomplete
  replies and timeouts remain unconfirmed. A deletion begun in time may finish
  sync after a disconnected client. Preserve direct legacy RAM-only clear.
- Add truthful tray status/clear labels and a small `preferences status|clear`
  CLI using that same running-host protocol, never direct cache-file access.
  `SUZAKU_PREFERENCE_MODE=memory` is an explicit startup opt-out, not disk deletion.
  The original QA marker keeps its frozen RAM-learning fixture in RAM mode;
  `disk` can override it. A separate new default-policy fixture sets neither
  marker/mode and uses only owned temporary config/data/state/Compose paths.
- GLib main-context SIGTERM/SIGINT callbacks return through the native host's
  off-input-loop, bounded 700ms shutdown. Source-built real SIGTERM/restarts are
  exercised, but forced kills/OOM/hung filesystems cannot guarantee the latest
  unconfirmed save. No changes to C dispatch, shortcut, Compose, privacy or the
  original native fixtures, runners, slow-settings barrier or deadlines.
- Nine first-run worker regressions pass: held/coalesced saves, clear priority
  and no-resurrection, post-clear typing, privacy, expired/newer clear, bounded
  shutdown, corrupt/oversized explicit reset and foreign lease/link protection.
  Four client regressions cover receipt success, seven negative receipt shapes,
  RAM compatibility and one-budget timeout. A policy unit check protects the
  default and explicit overrides. All **556 library tests pass**, zero failures
  and two explicitly ignored checks, followed by the eight-group native test.
- The first native run passes its six actual workflow groups but fails the new
  Rust report-count assertion (expected seven). Preserve that failed receipt;
  fix only the new incorrect count and verify all six again. Add two independent
  ordinary-state/config separation and memory opt-out groups, then require all
  eight. Real stage/parent `fsync` barriers verify responsive input, discarded
  staged saves, unconfirmed 700ms CLI exit, eventual exact clear receipt and
  injected EIO fallback. The new gate runs in normal Linux all-feature Rust CI,
  not an ignored test; missing tools/dependencies or resource exits fail it.
  The old C/fixture assertions are unchanged and their nine source guards pass.
- Receipts are in `/tmp/suzaku-preference-host.iYvSJC`. Full Rust/native and
  strict Clippy validation run serially under task-owned memory caps. The first
  full all-feature run passes **1,752 tests**, zero failures and **30 explicitly
  ignored** checks across 129 result groups, including the new eight-group native
  gate. Strict Clippy first finds only `items_after_test_module` in the new worker;
  move the unchanged worker implementation before its tests, without an allow
  attribute or weaker warnings. Preserve the first failure; strict all-feature,
  all-target Clippy then passes with warnings denied. Full original native
  default/inline gates each then pass their entire original core plus all 106
  HTTP failure/timeout fallback cases, with the unchanged 120-second private
  session limits. After the module-only reorder the nine worker cases and all
  eight new real-file/native workflow groups also pass again. Formatting/diff,
  all 21 tensor checks, its updated source digest and all 18 CI-graph checks pass.
  The inventory now has 69 functions/79 cells, distinguishing the portable
  storage slice from Linux host integration; its original 77 cell scores stay
  unchanged. No remote CI, packages, installation or GUI visual result is inferred.
  These private-bus results do not qualify visual tray labels, installed-app
  upgrade, actual keyboard comfort, Wayland or model quality; no new version,
  commit, push, package or installation is part of this follow-up.

### Post-0.8.7 preference persistence foundation — 2026 10 12

- User policy is **default enabled, clear at any time**. This first stage adds
  a real storage/restore API, not automatic native-host persistence. The current
  host status and tray remain truthfully memory-only; no personal cache file,
  setting, installed program, input source or service is changed. Next wire a
  bounded background writer, startup/shutdown ownership and a durable clear
  acknowledgement into the host and settings/tray before enabling that default.
- Separate the portable versioned codec from the Linux file backend and the
  candidate lifecycle. The existing language/query/candidate namespace now uses
  a 32-byte OS-random HMAC-SHA256 key and a domain-separated, length-framed
  128-bit fingerprint. Keep independent process-local salts for pending-prefix
  and ownership guards. Use the already locked/cached `ring` 0.17.14 directly;
  no dependency version upgrade or download. If entropy is unavailable, local
  learning still works but export refuses to publish a predictable key.
- Format v1 contains the fingerprint key, fingerprints, effective frequency and
  saved wall time, **not typed text, drafts, pending adoptions or undo history**.
  This is not encryption or anonymization: someone who can read the key/file
  can guess common inputs. Treat it as sensitive local data and do not silently
  add it to backup/export. Bound parsing to 512 KiB and 2,048 entries; reject
  unknown versions/algorithms/fields, duplicate keys and invalid frequencies as
  a whole document. Preserve the 24-hour half-life, frequency cap 8 and bonus cap
  24. Account for stopped wall time, resume monotonic decay after restore and
  never increase counts when the wall clock moves backward.
- The Linux synchronous backend requires an explicit private absolute path,
  owned 0700 directory and owned, single-link private regular files; new files
  are 0600. Reject visible symlink ancestors/final symlinks, hardlinks, public
  permissions and FIFOs without blocking on them. Keep a nonblocking exclusive
  cooperating-writer lease. Stage/write/fsync/rename and sync the parent for a
  durable result, rejecting detected external edits rather than overwriting
  them. Corrupt/unknown files remain untouched so a host can fall back to RAM.
  This is not compare-and-swap against hostile same-user directory/file races.
  These blocking APIs must run off the input thread and shared-session mutex.
- RAM-only snapshots exclude unconfirmed choices; private-context export and
  restore are refused. Installing a restored cache requires an unused empty
  input context, so a late load cannot replace live learning, selection or
  adoption undo. Undo/clear advance a monotonic mutation revision; successful
  disk clear requires an empty snapshot, deletes and syncs the file, and rejects
  every pre-clear or same-revision queued save. A later genuine choice may save
  again. Clear success does not imply secure erasure of filesystem snapshots.
- First focused checks pass **27 tests** (14 new integration plus 13 existing
  learning regressions). The first full run passes **1,736**, zero failures and
  30 explicitly ignored checks. Subsequent review adds a RED regression proving
  an old cache's undo receipt could remove a restored entry with a matching key
  and revision. Add independent cache ownership to feedback receipts, preserving
  legitimate new undo chains. Keep the actual failing log rather than claiming
  the earlier full run validated this later guard. The first full post-guard run
  passes **1,737**, zero failures and 30 explicitly ignored checks across 128
  result groups, including all 15 new integration cases and the entropy test.
  Strict all-feature/all-target Clippy passes with warnings denied.
  Formatting/diff checks, all 21 tensor checks, all 18 CI-graph checks and the
  refreshed source fingerprint pass; the tensor adds F69 without raising its
  77 previous cells. The old provider fixture remains a byte-identical prefix.
  Receipts are in `/tmp/suzaku-preference-persistence.WZdNPS`; validation uses
  serial task-owned 2G/4G memory scopes, one build job and no scope swap.
- New cases cover real private files and two separate processes, stopped-time
  decay, malformed/oversized/conflicting files, foreign receipts/snapshots,
  clear/no-resurrection, cold engine ranking, live selection and private-field
  guards. They do not qualify native automatic save/clear UI, shutdown flush,
  slow-I/O cancellation, installation/upgrade, physical input, Wayland or model
  quality. Keep those host integration gates separate; no release, commit or
  push is included in this first stage. Existing native fixtures/assertions,
  deadlines and maturity scores are not weakened.

### Post-0.8.7 repeated engine controls — 2026 10 12

- The released baseline is clean commit
  `98ee5764e8ae494d5d4cc0c2af694e307645d011`. Its exact
  [CI 38161577941](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38161577941)
  passes all eight jobs, including all original 41 Linux regression/package
  steps and the mandatory final aggregate. Ubuntu 24.04 packages are downloaded,
  independently checked and uploaded as a draft; all four uploaded assets are
  downloaded again and byte/digest compared before publishing
  [v0.8.7](https://github.com/chiharu-kiryu/Suzaku-map/releases/tag/v0.8.7).
  The earlier failed/cancelled runs remain failures. Clean-container upgrade
  acceptance uses a synthetic predecessor, not a real historical migration.
- This subsequent, uncommitted source fix is **not part of those release assets**.
  No new version/tag, remote write, package build, installation, personal input
  source, desktop keymap or service change is included in this follow-up.
- First offline regressions reproduce four failures: equal language/alias
  controls reset a deliberate `hello` choice to `hel`, while equal signals
  retire the explicit-choice lock used by continuing Space. A second controlled
  provider run fails all three new tests: equal controls cancel a live request,
  discard Ready model rows/selection and remove accepted error feedback.
  Retain both first RED logs in `/tmp/suzaku-noop-controls.ZO2Fjg`.
- Equal canonical language and already-applied signal values now return the
  existing snapshot without rebuilding, resetting selection, clearing a
  diagnostic or restarting model work. The first signal application still
  calculates its startup confidence. Real language/signal changes retain their
  existing refresh behavior. A small dirty flag preserves lazy registration:
  replacing the active language implementation still refreshes on the next
  control/reseed, while registering an inactive plugin leaves the live choice
  intact. No settings-persistence rule, native dispatch, vocabulary, prediction
  protocol or deadline changes.
- Five offline tests cover 17 fixed short/long EN/ZH/JA word/sentence variants
  for each equal control (no over-budget Japanese conversion claim), plus
  first/changed signals and active/inactive plugin controls. Three appended
  provider tests cover EN/ZH × ordinary/IBus-mixed engine policy × Pending,
  Ready and current-error states (12 fixed cases), with the original request's
  uncancelled token, exact usable reply, full snapshots/pools/selection,
  one exact commit/undo and positive retry after a real edit. The entire old
  eleven-test provider fixture remains a byte-identical prefix. Its existing
  two/three-second limits are unchanged.
- The first repaired focused run passes all **19 tests**, including all eleven
  old prediction/edit regressions. The first full all-feature Rust run then
  passes **1,721 tests**, zero failures, with **30 explicitly ignored** opt-in
  checks across 127 result groups. Strict all-feature/all-target Clippy passes
  with warnings denied. Formatting/diff checks, all 21 tensor checks, its updated
  source fingerprint and all 18 CI-graph checks pass. Compilation/testing stay
  serial under task-owned 2G/4G high/max memory scopes with one build job and
  swap disabled for those scopes. The native runner, fixture, C adapter and
  five original AST guards remain unchanged. These results are not native
  keyboard/display, installed-app, HTTP transport, human comfort, Wayland or
  real-model-quality acceptance; maturity scores are not raised.

### 0.8.7 release preparation — 2026 10 12

- Synchronize Cargo/package version to 0.8.7 and macOS/Android build number 37;
  update current user-facing documentation and add release notes. Preserve
  historical 0.8.6 installation reports, fixture text and optional pack versions.
  No dependency update or personal installation change is part of this release.
- Collect the accumulated custom-shortcut, authored daily fallback, Chinese
  continuation and late-prediction repairs together with their regression
  fixtures. Detailed development entries below retain first failures and exact
  validation boundaries; source-only guards are not native or human acceptance.
- Release validation receipts are retained in
  `/tmp/suzaku-release-0.8.7.rIFkAV`. Compile/native/package checks run serially
  under task-owned resource limits. The first versioned full all-feature Rust
  run passes **1,713 tests**, zero failures and **30 explicitly ignored** native
  or live fixture checks across 126 result groups. Strict all-feature/all-target
  Clippy passes with warnings denied; formatting, diff checks, all nineteen
  source/adapter guard suites, tensor validation and 250 audit-report links pass.
  These source guards are not end-to-end native acceptance. Local ShellCheck is
  unavailable; the remote CI still requires it rather than treating it as passed.
- The checksum-pinned Gitleaks 8.30.1 directory scan initially reports a generic
  API-key match in a fixed regression AST SHA-256 constant. Preserve both first
  and diagnostic logs, verify the independently captured hash, and add a narrow
  `gitleaks:allow` comment to that exact hash line, without changing the value,
  coverage or assertions. An initial misplaced annotation did not resolve it;
  the corrected exact-line scan passes with no leaks. Do not use broad file or
  rule exclusions. The remote gate still scans the full committed history.
- The earlier 0.8.6 remote Linux run failed at its native session deadline and
  did not produce an approved Release. The new partitioned full gate preserves
  every original assertion and deadline. Publication of 0.8.7 still requires
  its own exact clean commit's CI, package-content and Ubuntu 24.04 installation
  checks; neither the earlier local runs nor host-built glibc 2.43 packages
  replace those gates. Publish Linux Alpha assets only after all gates pass.

### 0.8.7 CI format compatibility follow-up — 2026 10 12

- The first pushed release-preparation commit is
  `05515551c5b97b4af9c67400399f719c5634f963`. Its exact
  [CI 38154577312](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38154577312)
  fails the frozen native-model AST check before full Rust/native/packaging
  stages: two of nineteen checks produce different digests. Formatting, full
  history secret scanning and macOS/Windows compile checks pass; Linux fails,
  zero package artifacts exist and no tag or Release is published from that run.
  Keep the first failure and diagnostic logs in the release receipt directory.
- The same current source under the already available `/usr/bin/python3.12`
  reproduces the two exact CI digests on its first local run. Python 3.14's
  default AST dump omits empty list fields that 3.12 includes. This is a fixture
  fingerprint-format compatibility defect, not permission to refresh historical
  hashes, remove assertions or change any native/model deadline.
- Add a strictly allowlisted source-guard entry point with the independently
  frozen compact AST representation. Only the five guard basenames may run;
  restore `ast.dump` and arguments after execution, preserve target exceptions
  and exit codes, reject arbitrary scripts/options, retain required None and
  literal data, and never mutate the input AST. The five original guard files
  and their historical SHA assertions remain byte-for-byte unchanged, so the
  later guard projection chain also remains intact. No production/native code,
  global Python configuration, model behavior or keyboard semantics change.
- Before this source-only compatibility fix, the first versioned local full
  default and full inline native IBus gates both pass: each completes the entire
  original core plus all 106 HTTP-failure/timeout fallback subcases in separate
  fresh sessions with unchanged 120-second deadlines. These source-build
  private-bus checks do not install, change the daily input source or qualify
  human/physical-device/native Wayland or live-model quality acceptance.
- Validation of the compatibility follow-up and its exact clean-commit CI must
  finish independently before tagging or publishing Linux Alpha packages.
  Version remains 0.8.7 / build 37; dependency and optional pack versions remain
  unchanged. The tensor records source evidence without increasing maturity.
- Python 3.12.3 and 3.14.4 each pass the new thirteen format/scope checks plus
  all five original wrapped guard suites (19 + 13 + 13 + 18 + 22 = 85), for
  **196 total checks**. Five original whole-file SHA checks pass. Receipts are
  in `/tmp/suzaku-ast-guard-compat.vhVGkh`; retain the first thirteen-check 3.12
  result before interruption and the later error-propagation review/result.
  Do not count source checks as native input acceptance.
- The other source/adapter checks also run with the available local 3.12.
  Its GI signal-lifetime check fails at import because this machine's PyGObject
  extension is built for system Python 3.14, not the secondary 3.12 interpreter.
  Preserve that failure as an environment limitation; do not skip or patch the
  check. The unchanged signal-lifetime gate separately passes all six tests
  with its matching system Python 3.14. Remote Ubuntu 24.04 installs matching
  Python/GI dependencies and must pass the same mandatory gate independently.

### 0.8.7 bounded CI lanes — 2026 10 12

- The corrected format commit is
  `f0e2bc184a3f9d9fc65c3e0b3f79578099eea8be`. Its exact
  [CI 38157429301](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/38157429301)
  passes formatting, both desktop compile jobs, full-history secret scanning,
  and every Linux source, Rust, native, UI, GTK, physical-keyboard, lifecycle,
  Qt, settings and data gate (steps 6–42). The Linux job nevertheless ends
  cancelled: GitHub's original annotation explicitly reports the **40-minute
  overall job limit**. Release compilation starts at 17:33:59 UTC and is
  cancelled at 17:35:08; package construction, contents, clean installation and
  final upload are skipped. This is not a successful CI or release result.
  The artifact API returns zero artifacts. Keep the original cancellation log,
  annotations and final job audit in `/tmp/suzaku-release-0.8.7.rIFkAV`.
- Split the growing monolithic workflow into independent Ubuntu 24.04 lanes
  for source/Rust/native/UI, real-application/data workflows, and release
  construction/package-content/clean-installation gates. Each keeps the original
  40-minute job limit; all pre-existing commands, environment conditions,
  assertions, case sets and private-session deadlines remain intact. This is
  parallel orchestration on separate CI machines, not concurrent heavy checks
  on the user's memory-constrained desktop or a retry-until-green policy.
- Package handoff uses a clearly named **unaccepted staging** artifact from the
  same run and SHA, retained for one day. Only a final job requiring all three
  lanes, formatting, full-history secret scanning and both desktop matrix jobs
  may upload the original accepted `suzaku-linux-ARCH-SHA` artifact (14 days).
  A staging artifact, an earlier partially passing run or a source tag alone
  never authorizes publication. Keep the existing aggregate check display name
  for required-status compatibility; isolate cache-write keys by lane.
- Independent review finds an important required-check edge: a default-success
  dependency join would be skipped after upstream failure, which GitHub treats
  as not blocking even a required check ([official conditions reference](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-jobs-with-conditions)).
  The final job must therefore always report a result, with a mandatory first
  step rejecting any missing, failed, cancelled or skipped upstream result.
  All later checkout/download/binding/upload steps retain default-success
  behavior and are skipped after that failure. This is always **reporting**,
  never always **publishing**; freeze the exact ordering and fail-closed body.
- Add source-level graph regressions for preserved gate groups, unchanged
  limits, exact-SHA handoff, mandatory failure propagation and fail-closed final
  dependencies. These checks
  cannot qualify actual parallel CI, native input or package installation.
  The new exact clean commit must pass every lane and the final aggregate
  before tagging/publishing. Version remains 0.8.7 / build 37, with unchanged
  product code, Cargo dependencies, optional packs and personal installation.
- The local private custom-shortcut gate and all nineteen UI/instance checks
  also pass on the format-follow-up source. Their first results are retained
  in `custom-shortcuts-first.log` and `ui-first.log`; they do not replace the
  new exact-commit remote release gates or human daily-desktop acceptance.
- The revised graph guard first passes all **18 tests** on both Python 3.12.3
  and 3.14.4. Its actual frozen result predicate admits one all-success input
  and rejects 43 failed/cancelled/skipped/missing-result or invalid-ID cases
  with nonzero exits. Two independent source comparisons confirm all original
  gate/setup/global hashes, plus the binding body, are unchanged. Preserve
  `/tmp/suzaku-ci-release-graph.B24KYv` and its separate initial sixteen-test
  design logs; those earlier logs do not validate the corrected required-check
  behavior. No local heavy rebuild or installed-user-state change is needed
  for this CI-only change; complete remote execution remains mandatory.

### Unreleased — Late prediction errors and long-draft diagnostics 2026 10 11

- Follow the preceding late-reply audit into the shared error branch. Two
  independent read-only reviews find no new confirmed production defect:
  ordinary errors and caught provider panics use the same stopped/generation
  publication gate. Successful context undo already clears obsolete work and
  diagnostics; no-history undo intentionally preserves them. Selecting a local
  row after a completed failure retains model-health feedback, not a stale
  in-flight error. Do not change these semantics merely to remove a diagnostic.
- Append four tests / 28 fixed workflows to the existing engine module without
  changing its original seven tests / 28 workflows, helpers or deadlines.
  Exact first 508 lines / 21,016 bytes retain SHA
  `cd558a00d4281a00f5095e713614c24a8af4c83064b91bac1e8b2ec1879286b4`
  before and after formatting. The module now has 11 tests / 56 workflows.
  All provider waits remain three seconds and result waits two seconds.
- Sixteen late-error paths cover long edit/restore ABA, multibyte 256→257→256,
  cleared-field same-draft recreation and pending context undo, each in EN/ZH
  and plain/IBus-mixed engine modes. Release obsolete typed HttpStatus(429),
  then require a fresh request on the same single worker before checking exact
  whole frame/pool, Pending and no diagnostic. The fresh provider stays blocked
  during the negative check; its later exact Model/Sentence success cannot mask
  an incorrectly published error. ABA request inputs match completely.
- The other twelve paths positively accept current HttpStatus(404) before
  selecting the exact complete Local literal row. Successful history undo
  removes only committed context, clears the diagnostic and becomes Idle;
  no-history undo keeps the entire Unavailable/error/choice state unchanged.
  A subsequent deliberate reseed clears the old diagnostic and accepts a new
  complete prediction. Provider-none undo stays Disabled and preserves the
  complete selected pool through both undo outcomes, one exact commit,
  duplicate rejection and engine context/history clearing. This last fixture
  does not exercise disabling an already-in-flight provider.
- The first all-feature run passes all 92 tests across eight related suites:
  conflict 11, history 4, core 13, prediction 27, long completion 13, protocol
  16, preservation 5 and English spacing 3. No production repair, retry or
  assertion/deadline weakening is needed. Separately, first default and first
  inline-preedit native fallback gates each pass all 106 real loopback failure
  workflows: 20 English, 20 Chinese and 13 Japanese examples × HTTP 503/timeout.
  Pending/Unavailable keep immediate local words/sentences, numeric adoption,
  exact spelling undo, Space continuity and single exact commits. Update the
  contributing guide's outdated 16-example/32-workflow count; no cases changed.
  Each native gate retains its 120-second private-session deadline.
- Receipts are retained in `/tmp/suzaku-prediction-error-audit.3Eigl7` under
  serial task-owned 2 GiB high / 3 GiB max / zero-swap scopes. Whole-file SHA
  checks confirm engine/worker, native fixture/runner, C bridge/language and
  slow-fsync shim are unchanged. Record evidence without increasing maturity.
  These new 28 engine cases do not qualify provider-panic recovery, transport
  cancellation or native keystrokes; the separate fallback runs do not replace
  the complete native core/controlled-save/GTK/physical-input gates. No no-GPU
  build retry, live-model/Wayland acceptance, installation, desktop input,
  personal-settings write, commit, push or release.
  Strict all-feature/all-target Clippy, formatting and diff checks pass;
  tensor validation passes 21 checks with 68 functions / 77 cells unchanged,
  and all 250 audit-report links resolve. Update the source fingerprint and
  evidence only. Daily service remains active at PID 1549795 with Rime selected.

### Unreleased — Late prediction and committed-context undo 2026 10 11

- Audit delayed model replies during manual editing using a dedicated
  provider-neutral engine suite, not another shared native helper. Independent
  reviews identify a shared-engine bug: successful committed-history `undo()`
  changes the context captured by a pending prediction without invalidating
  its generation. This is not native/panel completion-adoption undo, which
  already replaces the seed and cancels predictions through its own history.
- The first all-feature regression run passes five tests and fails exactly the
  two context-undo tests: an observed in-flight cancellation token remains live,
  and an already-ready prediction retains Ready status after its context is
  removed. Preserve this red receipt; do not change test or provider deadlines.
  Fix only successful history undo by cancelling prediction after the history
  pop succeeds. No-history undo remains a strict no-op. Keep the entire live
  draft, candidate pool, source/kind, selected index and explicit-choice lock;
  do not rebuild/restart, clear displayed model choices or alter adoption undo.
- Add seven fixed tests / 28 EN/ZH × plain/IBus-mixed engine workflows: long
  byte-identical edit/restore ABA, selected-row cancellation then edit/unlock,
  multibyte 256→257→256 scalar-budget ABA, old-field context clear plus same
  draft recreation, pending context undo, no-history Pending undo, and ready
  selected-model context undo with exact once-only commit. The provider ignores
  cancellation deliberately. After releasing the old reply, receipt of the
  next request proves the same worker processed it before whole-snapshot and
  whole-candidate negative assertions. ABA inputs match exactly, so input
  rejection cannot mask generation bugs. Every live fresh response must add
  the exact Model/Sentence row; cancelled-status polling is not a drain oracle.
- The first post-fix all-feature run passes all 88 tests across eight suites:
  new conflict 7, commit history 4, engine core 13, prediction 27, long draft
  completion 13, protocol 16, preservation 5 and English spacing 3. Another 34
  host tests pass, including unchanged draft/history semantics.
  An additional no-GPU build fails before entering the new suite with 17
  existing unguarded GPU/winit import errors. This already-documented feature
  boundary remains unqualified; preserve its first failure separately, do not
  count it as a passing gate or broaden this undo fix into platform refactoring.
  The supported desktop validation uses `--all-features`. Receipts are retained in
  `/tmp/suzaku-prediction-edit-audit.WxFhuO`; builds stay serial in task-owned
  2 GiB high / 3 GiB max / zero-swap scopes. No deadline/assertion weakening,
  lexicon/native-fixture change, installation, desktop input, personal-setting
  write, commit, push or release. New engine cases do not qualify HTTP socket
  cancellation, physical keys, native display modes or real-model quality.
- Separately, the first existing private native core partition passes in both
  default and inline-preedit modes, including old socket-cancellation, length,
  row/page, long local/model completion, adoption/Compose undo, committed
  context, preference and focus/privacy/restart workflows. Do not confuse
  this with the complete core-plus-HTTP-failure gate or a rerun of controlled
  settings-save/GTK/physical-input tests. Whole-file SHA checks confirm the
  native runner, fixture, C bridge/language and slow-fsync shim are unchanged.
  Independent continuation/model-fixture guards pass 16/19 tests; tensor checks
  pass 21 and audit-report links resolve all 250 references. Update evidence
  and source fingerprint without increasing the 68-function/77-cell scores.
  Daily service remains active at PID 1549795, with Rime still selected.
  Strict all-feature/all-target Clippy, final formatting and diff checks pass.
  The unchanged CI all-feature test command discovers the new integration
  module automatically; no CI/runner rewrite or remote run was needed.

### Unreleased — Word-to-sentence editing during custom language saves 2026 10 11

- Continue the long-draft custom-language audit with one appended helper and
  one exact adjacent call in the controlled gate. Read-only production and
  independent fixture reviews find missing combination coverage, not a new
  confirmed defect. Leave all production C/Rust, lexicons, shared helpers,
  runner, isolation, one-second language deadline and old matrices unchanged.
  Exact append-only projection recovers the whole pre-edit native SHA
  `811d7c23545c35c9508477f44d186699de2b2b0806fc1df24dc1d20c09d84670`
  and the four pre-edit historical guards, without replacing old assertions.
- Add 16 fixed workflows: standard/home-row × EN→ZH / ZH→EN × successful/
  failed saves × held sentence/continued literal edit. Authored English uses
  `Earlier note. ` × 30 + `please sen` → `please send` →
  `please send me the details.`; Chinese uses `前文。` × 100 + `hui yi` →
  `会议` → `会议 什么时候开始？`. The explicitly owned long prefix comes
  from a revision-bound companion action, with actual native tail events
  drained individually. Candidates must match full text, Local source and
  Word/Sentence kind; use configured row bindings, not display labels.
- Start the real durable-write barrier before adopting the word. While the
  language save is blocked, adopt via A38, preserve held L46 through modifier
  release/repeats, release A38, type Space, adopt the entire sentence, use
  clamped row/page gestures, undo exactly to full word-plus-Space, then release
  A38 and re-adopt. Every stage requires the original context/language, visible
  pending hint, one worker, unchanged disk bytes and zero commits. Edited cases
  then type x and Alt+7; the entire two-key editing/verification step remains
  under the unchanged 250 ms bound, not just the individual key calls.
- Success keeps the latest entire sentence or edited draft, persists the
  target language, retires the old context/actions and discards old undo.
  Actual fsync EIO keeps original language/disk/context and the latest sentence
  undo: Backspace restores complete word-plus-Space, not the original raw
  reading. This is deliberately different from successful `sentence[:-1]`;
  never use the coincident `please sen`/`please send` single-delete result as
  the success/failure oracle. Edited cases in both branches delete only 7,
  then x, then the sentence's final scalar, without reviving old undo.
- Held adoption/language codes, changed keysyms and wrong releases remain
  inert across acknowledgement and clamped row/page boundaries. Wait for zero
  workers/no temporary files, release matching held keys, keep complete text
  through Space, explicitly select its exact local literal row, then Enter
  commits once and retires context; release/empty Enter cannot duplicate it.
  Cleanup preserves primary errors and fully restores private settings plus
  persisted JSON before reporting PASS.
- First default and first inline-preedit controlled gates each pass all old
  75 workflows plus the new 16; no native retry or production repair was needed.
  The new independent source-only guard passes 16 checks; historical boundary/
  custom-language/held/model-fixture/language/keypad/custom-long/keyboard-scope
  checks pass 15/13/18/19/13/13/11/5. All first full guard runs pass. Projection
  also freezes exact added support blocks, so unrelated new assertions cannot
  be silently stripped while preserving only an old hash.
  Strict all-feature/all-target Clippy, formatting and diff checks pass. Wire
  the independent source-only guard into the existing CI block and update
  evidence/source fingerprint without raising maturity scores. Receipts live
  in `/tmp/suzaku-custom-continuation-audit.QWrXFY`; heavy gates remain serial
  in task-owned 2 GiB high / 3 GiB max / zero-swap scopes. Daily service stays
  PID 1549795 with Rime selected. No installation, desktop input, personal
  settings change, commit, push or release.
  This turn does not rerun the full Rust/native/HTTP/physical GTK suites or
  qualify live-model/physical-keyboard/Wayland quality. Acknowledgement while
  stopped at the undone word-plus-Space, other binding choices and late model
  candidates during manual editing remain distinct follow-ups.

### Unreleased — Custom language ownership and Compose boundaries 2026 10 11

- Extend the preceding private long-draft audit, not the desktop installation.
  Independent lifecycle review finds an untested combination, not a confirmed
  production defect. Append one helper and one exact call after the existing
  controlled long-custom helper. Keep every old workflow, shared helper,
  deadline, runner and production C/Rust/lexicon byte unchanged. An independent
  guard precisely removes the addition to recover whole-native SHA
  `918bc1306587da6294de8f08e3f3b0afe77ca9be464c8659818578c5af6fa78c`
  and projects three historical guards back to their pre-edit hashes.
- Add 28 authored workflows: two shortcut profiles × both EN/ZH directions ×
  explicit FocusOut, direct transfer to another engine without prior FocusOut,
  password, PIN, private hint, pending Compose and completed Compose. Use the
  same complete six custom bindings and distinct long `hel`→`hello` /
  `hui yi`→`会议` undo oracles. A revision-bound owned prefix precedes drained
  actual native tail, adoption and Ctrl+Shift+L events; do not infer physical
  typing of the prefix or real-model quality from these fixtures.
- The actual fsync barrier retains one settings worker and P0 reports busy
  after cancellation. Original disk bytes and language stay unchanged.
  Focus/privacy boundaries retire the old context, clear its long draft and
  allow new public native letters with old held codes 38 and 46. After a
  direct transfer, late old-engine Reset, FocusOut, password ContentType and
  keys leave the new owner's complete fresh frame and both commit lists intact.
  Password/PIN keys return unhandled; private-hint local typing is handled but
  every snapshot stays redacted, then returning public retires that private
  context too. These are deliberately different assertions.
- Beginning Compose cancels the pending save without retiring the context.
  Pending Compose first releases both held codes, then checks physical
  modifiers and registered custom chords fall through with an unchanged whole
  frame. Two Backspaces first cancel the unfinished sequence, then restore the
  entire raw spelling. Completed `é` keeps the exact full draft; deleting the
  accent then the adopted word's last scalar cannot revive old undo. Do not
  assert the replaced default Ctrl+Shift+Space is inert during Compose: it is
  an ordinary system shortcut and follows the existing cancellation path.
- Both first default and first inline-preedit controlled gates pass their
  unchanged 47 workflows plus all new 28. After worker exit require zero
  workers, no temporary files, identical settled frame and unchanged disk;
  Space preserves full text and deliberate exact selection/Enter commits once
  to only the owning engine. PASS follows successful private settings/watcher
  restoration; primary errors remain primary. Receipts are in
  `/tmp/suzaku-custom-boundary-audit.HWFmex`.
- The independent source-only boundary guard passes 15 checks; historical
  custom-language/held/model-fixture/language/keypad/custom-long/keyboard-scope
  checks pass 13/18/19/13/13/11/5. All first complete runs pass, without native
  retries or production fixes. Strict all-feature/all-target Clippy, formatting
  and diff checks pass. Wire
  the independent source-only guard alongside existing checks and update
  evidence/fingerprint without raising maturity scores. Heavy native gates
  remain serial in task-owned 2 GiB high / 3 GiB max / zero-swap scopes. The
  daily service remains PID 1549795 with Rime selected; no installation,
  desktop keys, personal configuration changes, commit, push or release.
  This turn does not rerun the complete native/HTTP fallback, physical GTK or
  full Rust suites. Same-engine repeated FocusIn, pending successful-switch
  word-to-sentence editing, physical keyboard/Wayland ergonomics and real-model
  quality remain distinct follow-ups.

### Unreleased — Custom language saves on long drafts 2026 10 11

- Continue the preceding shortcut audit with two appended helpers and three
  exact adjacent calls in the native fixture. Independent review finds a
  missing regression matrix, not a confirmed production defect. No C/Rust,
  lexicon, worker, runner, isolation or deadline changes. The new source-only
  guard removes exactly these additions to recover the complete pre-edit
  native SHA `b101512a7dadccfa924ee7a7835d21be684f3904d2b8f9237dffebc8bf0f3dc8`.
  It also precisely projects the two adapted historical guards back to their
  pre-edit hashes; their old matrices and assertions remain frozen.
- Four normal workflows cover standard/home-row × EN→ZH / ZH→EN with all six
  custom bindings. Owned revision-bound long prefixes precede actual native
  tail keys and custom adoption/language events. Fixed `hel`→`hello` and
  `hui yi`→`会议` distinguish successful ordinary deletion from complete raw
  undo. Success preserves the entire draft, retires old undo/context actions,
  keeps held physical identities through inert page/row boundaries and allows
  immediate reuse after the matching release. Space continues the full draft;
  an explicit Enter submits it once, without an empty-Enter duplicate.
- Sixteen controlled workflows cover both profiles/directions × success,
  real fsync EIO, Reset cancellation and explicit full-draft commit cancellation.
  A real durable-write barrier checks bounded native response, worker count one,
  busy save-channel rejection and unchanged disk bytes. Failure retains the
  original language and full raw undo; success persists the language and clears
  old undo. Cancellation retires the context without a late language apply;
  new native typing works while the canceled worker still holds its permit.
  After release require worker count zero and no temporary settings file.
  Commit-cancellation checks two deliberate submissions: the original full
  draft at cancellation, then the independently edited new-context draft.
- The first default normal and controlled gates both pass. Tighten only the
  new commit-cancellation fixture to select the exact full draft before Enter,
  avoiding an assumption about the first candidate; do not alter ranking.
  Final default and inline-preedit normal gates each pass old 26+12+4 and new
  four cases. Final default and inline controlled gates each pass old 27+4
  and new sixteen cases. The full default non-fallback native core also passes,
  including recovery and both normal additions. This is not a rerun of the
  separate 106-case HTTP fallback gate or the complete native matrix.
- Root source-only checks pass custom-language/held/model-fixture/language/
  keypad/custom-long/keyboard-scope 13/18/19/13/13/11/5 respectively. Strict
  all-feature/all-target Clippy, formatting and diff checks pass. Add the new
  independent guard to the existing CI check block; this is local validation,
  not a claim that remote CI ran. Update linked evidence and the source
  fingerprint without raising any maturity score.
- Receipts remain in `/tmp/suzaku-custom-language-audit.fo2SnG`. Heavy gates
  run serially in task-owned 2 GiB high / 3 GiB max / zero-swap scopes; all
  native sessions use private buses and settings. No installation, commit,
  push, release, desktop input or personal configuration changes. Custom long
  drafts with Compose/privacy/focus cancellation, adoption/word-to-sentence
  editing during a successful pending switch, physical keyboard/Wayland
  ergonomics and real-model quality remain separate follow-ups. This turn
  does not rerun the full Rust or physical GTK suites.

### Unreleased — Long drafts with custom shortcuts 2026 10 11

- Read-only audits find a coverage gap, not a confirmed production defect:
  the private custom shortcut gate previously used short `hel`/`nihao` drafts.
  Append `run_long_checks` and one call immediately after the unchanged old
  `run_checks`. Keep the whole old fixture, runner, preflight, deadlines and
  six phase groups unchanged; no C/Rust implementation or lexicon edits.
- Add ten fixed workflows: standard/home-row × English/Chinese × word/sentence
  (eight), plus a genuine long-English multi-page case per profile (two).
  English uses `Earlier note. ` × 30 + `please sen`; Chinese uses `前文。` × 100
  + `hui yi`. Expected complete word/sentence payloads are authored constants,
  selected by exact text, Local source and kind, never by display labels.
  The revision-bound companion prepares an explicitly owned prefix; actual
  IBus events type each tail character with bounded frame drainage. These are
  not claims of physical typing of long prefixes or free-form model quality.
- Exercise configured Ctrl+N/P rows, Ctrl+Shift+F / Alt+Shift+B pages and
  Alt+Shift+A adoption. Check held code 38 with changed keysyms/modifiers,
  wrong and matching releases; clamped row/page operations compare complete
  fresh snapshots and retain adoption undo. Backspace restores the entire raw
  draft. Space retains the full text; word cases continue to a fixed sentence,
  undo exactly to the adopted word plus Space, then re-adopt. Alt+7 stays
  literal. Enter emits exactly one full CommitText with a retired context;
  release and a second empty Enter cannot duplicate it. Long `note ` × 60 +
  `hel` requires more than six rows, traverses all pages and both inert boundaries,
  then adopts/undoes the complete `prefix + hello`.
- Preserve the first failure (`native-custom-first.log`): all ten input actions
  finish, but this new helper incorrectly tries restoring `language` with the
  deliberately narrow U protocol. The host correctly rejects that field.
  Repair only the new cleanup to restore with separate L then narrow U; require
  both current settings and complete persisted JSON to equal the saved settings.
  Primary failures remain primary; a cleanup failure after successful assertions
  fails the gate. Publish the new PASS only after successful restoration.
- Final default private IBus gate passes all old phase groups and ten new cases.
  The separate source-built GTK/XTest custom gate passes its unchanged seven
  groups plus full-U, atomic rejection/clear and actual settings-window
  recording/acknowledgement/clear/close. The compiled C adapter passes seven
  checks; focused Rust tests pass 27 (custom settings 8, long completion 13,
  English window 6). Strict all-feature/all-target Clippy, formatting and diff
  checks pass. Existing language/keypad/held/model-fixture/keyboard-scope guards
  pass 13/13/18/19/5 respectively. The new independent source-only guard passes
  eleven checks and projects
  only the helper and exact adjacent call out to recover the frozen old whole-file
  SHA `ea2c9e0ed59a791d479dc46723142fffa4468fb7d4128ac5ae6ad29a15db4dc1`;
  it also checks the fixed matrix, actual chord paths and strict cleanup.
- Evidence and the implementation/test source fingerprint are updated without
  changing any maturity score. Logs live in `/tmp/suzaku-custom-long-audit.4ijcsB`;
  synthetic GTK files remain in `/tmp/suzaku-app-qa.zQ7iv6`. Builds/native gates
  run serially in task-owned 2 GiB high / 3 GiB max / zero-swap scopes. Daily
  service remains PID 1549795 and the selected desktop engine remains Rime.
  No installation, commit, push, release or personal configuration change.
  This turn does not rerun the complete native/model-fallback matrix, legacy
  49+4 GTK gate or all Rust tests; long-draft custom language switching,
  controlled write failures/cancellation, real Wayland delivery and physical
  keyboard comfort remain separate follow-ups.

### Unreleased — Held adoption across language and paging 2026 10 11

- The first new private-engine probe passes all old 26 language cases and
  twelve adoption workflows, then fails at a clamped PageUp after a successful
  keyboard language switch (`native-language-first.log`). A diagnostic run
  preserves the exact defect: only companion revision changes, 597→598
  (`native-language-red-diagnostic.log`). The completed-feedback clear calls
  full render before the otherwise inert page branch. Change only that call
  to presentation render: dismiss the hint without republishing input state
  or emitting another inline-preedit update. No draft, key semantics, worker,
  deadline, held-key set, candidate ranking or language algorithm change.
- Append four fixed normal workflows: standard/home-row × EN numeric `hello`
  adoption across ZH acknowledgement and clamped PageUp, or ZH literal `hel`
  Shift+Enter across EN acknowledgement and genuine PageDown→6/PageUp→0.
  Same physical-code repeats, changed keysyms/modifiers and other releases
  cannot edit, adopt or commit. Success retires old-language undo (`hello`→`hell`);
  a released key can immediately edit/adopt again, with exact new undo, Space
  continuity and one explicit final commit. The first repaired run exposes a
  new fixture's wrong assumption that the Chinese literal row is first
  (`native-language-fixed-first.log`); select the exact local Literal `hel`
  through the unchanged relative helper instead of changing ranks or text.
- Append four controlled slow-save workflows: both profiles × success/failure,
  with numeric `hello` adoption held before the language chord and through its
  durable-write barrier. Assert progress, bounded input response, exact disk,
  context and draft, pending/settled boundary snapshots, held repeats, success
  `hell` versus failed-save `hel` undo, matching-code release and exact commits.
  The first default slow gate passes its old 27 and new four cases. The first
  inline slow gate records a new observation race, revision 250→251 at the
  settled boundary (`native-pending-inline.log`): the success callback publishes
  once when rebuilding the draft and again for the acknowledgement hint.
  A client-only cached frame may lag that second publication. Read fresh host
  snapshots before and after each gesture, synchronizing the original watcher
  before the key, while keeping complete-frame/revision equality and deadlines.
  Independent read-only audit confirms this cause; no extra production change.
- The final default core gate passes its entire original non-fallback partition
  plus all four normal additions (`native-core-default.log`). This is not a new
  run of the separate 106-case HTTP fallback gate. Portal startup warnings stay
  in every receipt. The final inline language gate passes old 26+12 and new four
  (`native-language-inline-final.log`); the final default/inline slow gates
  each pass all old 27 plus new four (`native-pending-default-final.log`,
  `native-pending-inline-final.log`). Neither new helper replaces an old matrix
  or modifies shared typing, selection or peer code.
- Eighteen independent [held-language guards](../../../../scripts/test-held-language-coverage.py)
  pass (`held-static-root-final.log`). Remove only two new helpers and three
  exact adjacent calls to recover the complete prior native-file SHA; freeze
  eleven old functions, the worker and runner. C projection permits only the
  one presentation-render substitution and requires it in current source.
  Thirteen language and thirteen keypad guards retain their old hashes/matrices,
  updating only the exact status-render expectation/projection. Nineteen HTTP
  fixture guards retain their old core prefix and tail digests after deleting
  only the three new argument/order-checked calls; all HTTP 53-pair assertions
  and deadlines remain fixed. Actual static shape failures are retained in
  `language-static-red.log` and `partition-static-red.log`, not hidden by new hashes.
  Add the new held guard alongside the existing two CI commands; YAML parsing
  verifies all three. No claim that remote CI has run.
- Extend only the extracted adapter's render stubs/counters and existing
  feedback assertions: dispatch makes no feedback-dismissal render call while
  saving, and completed/failed feedback dismissal calls presentation once,
  full render zero times. Input-edit helpers are stubs here; this compiled check
  does not measure their normal real draft/preedit rendering. All seven checks
  pass (`adapter-final.log`), retaining five structure tests and the old seven
  adapter subcases. The first actual owned XTest→GTK gate passes all unchanged
  49 workflow groups plus the unchanged four keypad flows (`keyboard-default.log`);
  this does not add physical coverage of the eight new held-language combinations.
  Five physical-custom scope guards, 21 tensor checks and all 250 repository audit
  links pass. The latter runs against the working tree, not a newly built package.
  Strict all-feature/all-target Clippy passes in 27.84 seconds with warnings
  denied; formatting and whitespace checks pass. No kernel OOM entry is recorded
  during this window. The daily service remains running as PID 1549795 and the
  desktop input method remains Rime; no personal input state was altered.
  Source SHA is `ce5f27b47b9341e19bc5119f28d413724438c27d3c354689152d7233c6c758c8`;
  all 77 maturity cells stay unchanged. Receipt directory:
  `/tmp/suzaku-held-transition-audit.BJKfKB`. A misspelled scope property and a
  missing link-checker argument were rejected before their requested validation;
  those invocation logs are retained separately, not counted as successful checks.
  Heavy gates are serial with one build job, 2 GiB high / 3 GiB max / zero-swap
  task-owned scopes. No install, release, commit, push, personal input-method
  switch, physical-hardware or real-model acceptance.

### Unreleased — NumLock-off keypad navigation 2026 10 11

- A new fixed private-engine probe reproduces `KP_Up` falling through despite
  a live draft (`native-red.log`); all old row-boundary checks pass first.
  NumLock-on keypad digits are already explicitly literal input, not numbered
  candidate keys, so do not change that contract. This is a bounded ergonomic
  compatibility addition, not a claim that old keypad-navigation coverage failed.
- Add only `KP_Up/Down/Left/Right/Prior/Next` to the existing row/page branches.
  Keep raw keysyms through Compose first, then use the unchanged move/page
  helpers. Clamped rows and missing pages retain the entire frame and adoption
  undo; genuine navigation remains deliberate. No physical-keycode remapping,
  new input hook, NumLock/LED change, keypad Home/End/Insert/Delete support,
  settings worker, dictionary or Rust input algorithm change.
- Append 24 fixed native cases: two profiles × EN/ZH × six navigation keysyms.
  Check real relative movement, page starts, complete fresh snapshots at the
  boundaries, unselected Space spelling, immediate adoption undo, no commits,
  and empty/password/numeric/modifier ownership. Default and inline row gates
  both pass the old matrix and all 24 additions (`native-default.log`,
  `native-inline.log`). The first default native core gate passes its complete
  non-fallback partition (`native-core-default.log`); the separate 106-case HTTP
  fallback gate is not rerun this turn. Preserve portal warnings and all limits.
- The first actual private XTest→GTK keyboard run passes all old 49 workflow
  groups plus four additions (`keyboard-default.log`). Use previously cached
  physical KP2/4/6/8/3/9 positions with NumLock off, not injected IBus keyvals.
  EN/ZH row/page movement, boundary snapshots, adoption/undo, Space and exact
  single application commits pass; the observed editor stays empty until Enter.
  XKB state/keymap are unchanged. A new fixture's initially authored language
  wait was corrected in review before execution: repeated equal-value `L` can
  preserve revision, so confirm persisted/frame language and the empty draft,
  not a forced revision increase. No legacy assertion or deadline was changed.
- A separate adjacent check exposes a previous-turn fixture omission:
  the extracted real C adapter now reads `language_job`, but the adapter test's
  stub struct did not declare it. Preserve the actual compiler failure in
  `custom-native-static.log`. Add the matching presence-only pointer, reset it
  between fixtures, and a new adapter test for pending feedback surviving input
  and release, followed by normal completed/failed feedback clearing. All five
  structure checks and both compiled-adapter tests pass (`custom-native-final.log`);
  the old seven adapter subcases and two-second bounds stay unchanged.
- Thirteen new [keypad guards](../../../../scripts/test-keypad-navigation-coverage.py) pass
  (`static-root-final.log`). Exact source projection restores the pre-change
  whole C and GTK files; old 49/custom-7 globals/helpers, digit path, Compose
  handling and held/page/multilingual matrices remain fixed. Guard the six-key
  after-Compose placement and fixed 24/4 matrices. This static order check is
  not execution of a custom Compose sequence containing keypad navigation.
  Existing nineteen HTTP-fixture, thirteen language-workflow and five physical
  custom-scope guards pass. Add both language/keypad guard commands to CI without
  replacing its old stages; parsed YAML confirms the new stage's exact commands.
- Strict all-feature/all-target Clippy passes in 29.00 seconds; workspace
  formatting and whitespace checks pass. The tensor freshness check, all 21
  tensor guard tests and all 250 packaged audit links pass. No kernel OOM entry
  appears during this validation window. The daily `suzaku-ibus.service` remains
  running and the selected desktop input method remains Rime.
- Source SHA is `450ff3f74e47ce0a0f3c370d62e9afba118351a2e2589e430b8b7064fecdbaa3`;
  all 77 maturity cells stay unchanged. Receipt directory:
  `/tmp/suzaku-keypad-flow-audit.0nFQOH`. Heavy validation remains serial with
  2 GiB high / 3 GiB max / zero-swap scopes. No new physical-hardware,
  installed-version, native Wayland, arbitrary keypad/Compose, real-model or
  remote-CI acceptance. Long-held adoption across keyboard-language switching
  and real paging was still a separate combined probe in this keypad-only turn;
  the subsequent held-language chapter above records that coverage. It is not
  inferred from these independent chains. No install, release, commit or push.

### Unreleased — Language-switch adoption workflows 2026 10 11

- A controlled private IBus probe reproduces an auxiliary-feedback defect:
  while a keyboard language switch is still saving, numeric word adoption
  prematurely clears `正在切换输入语言…`. All nine existing slow-settings
  and ten delayed-language cases pass before the new `en/success-adopt` case
  fails (`native-pending-red.log`). Preserve this actual RED separately from
  the independent static guard's earlier shape failures (`static-red.log`).
- Change only the ordinary-key feedback-clear condition to require no live
  `language_job`. Adoption, undo and further typing retain the progress hint
  while saving. Success/failure/timeout still retire the job before publishing
  feedback; focus, Reset, privacy, commit and Compose independently cancel and
  clear it. No input-loop disk work, language protocol, worker-permit, key
  semantics, one-second language deadline or native-session deadline changes.
- Append two private-engine helpers without replacing old coverage. Twelve
  fixed success workflows cover both shortcut profiles, EN→ZH / ZH→EN and
  an ASCII-first mixed `API。nihao` prefix. Each deliberately adopts Word and
  Sentence rows via page-local numbers, restores exact spelling with Backspace,
  adopts again, continues with Space and Alt+7, deletes three Unicode scalars
  without reviving old undo, and commits the exact local payload once. Empty
  Enter remains application pass-through. Same-payload English rows can be
  Word rather than Literal; their exact text/source is the commit contract.
- Eight controlled pending workflows cover adoption, adoption→undo,
  adoption→ordinary edit, and failed save in both directions. Assert visible
  progress before adoption, immediately afterwards, and after undo/edit,
  all before releasing the `fsync` barrier. Success keeps the latest draft and
  retires old-language undo; failure keeps old language, exact on-disk settings
  and unchanged adoption undo. Cleanup releases the private worker and retains
  the primary failure instead of masking it with teardown errors.
- Default and inline focused language gates pass the unchanged 26 cases plus
  twelve new workflows (`native-language-default.log`, `native-language-inline.log`).
  Both slow-I/O modes pass the unchanged nineteen plus eight new workflows
  (`native-pending-default-final.log`, `native-pending-inline.log`). The earlier
  repaired default run remains separately retained (`native-pending-default.log`).
  The first complete default IBus gate passes core plus all 106 controlled HTTP
  fallback cases (`native-complete-default.log`). Inline coverage is focused,
  not a claim that its complete HTTP gate ran. Preserve portal startup warnings.
- The independent [workflow guard](../../../../scripts/test-language-workflow-coverage.py)
  passes thirteen checks: pre-edit hashes freeze both old language matrices and
  three shared typing/selection/private-peer nodes; projection permits only the
  exact two appended calls. Fixed new matrices, ordered adoption/commit checks,
  pending feedback stages and branch-specific undo are protected. Nineteen
  existing native HTTP-fixture guards and 21 tensor checks pass separately;
  these static checks are not native execution. All 77 maturity scores stay
  unchanged. Current implementation/test source SHA is
  `b520bbdf862a72644e3c698060fa58cd9959404766e5fc40da4604b537d6157d`.
- Receipt directory: `/tmp/suzaku-language-flow-audit.e5z2vR`. Heavy checks
  remain serial in task-owned 2 GiB high / 3 GiB max / zero-swap scopes.
  Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy-final.log`, 28.32 seconds); formatting and patch whitespace pass.
  This turn does not modify Rust input algorithms, dictionaries, settings
  workers, version/lock files, the CI runner or the slow-write fixture.
  Private Unicode protocol typing is not physical GTK/keyboard acceptance,
  real-model quality, a new installation or remote CI. The documented external
  settings-write publication window is not claimed fixed. No install, release,
  commit or push; the personal service and engine remain untouched.

### Unreleased — Chinese mixed-literal draft boundaries 2026 10 11

- An actual two-case probe confirms `已确认 API。nihao` has only its Literal
  choice in a short draft, while the same suffix after a long frozen Han prefix
  already converts to `你好`: one pass / one failure (`probe-red.log`). The
  long case is a positive control, not a second newly repaired defect.
- Add failure-only short routing: when a draft has at most 256 Unicode scalars
  and the whole decoder has no non-Literal conversion, reuse the existing
  written Han/CJK boundary and decode its tail once. Freeze the exact raw prefix,
  including acronyms, case, digits and Unicode. Share the old long-draft boundary
  and protected-token check; keep authored-progress routing ahead of that fallback.
  No recursive hint, new language detector, ASCII boundary splitting or unknown
  word inference. Successful whole conversions, local kinds, old homophone ranks,
  beam/completion caps, twelve displayed choices and model budgets are retained.
- First focused regression passes 59 checks (`focused-first.log`). The independent
  expanded matrix initially records thirteen passes / two failures
  (`matrix-first.log`). One new fixture incorrectly expected the exact context
  `我想学习中文` to match across an inserted internal Han-space; retain its
  no-gap sentence expectation, and correctly require the existing shorter `中文`
  sentence for the spaced case. Word/Literal/raw-prefix assertions stay unchanged.
  This is a fixture correction, not a claimed production fix for gap matching.
- The other failure exposes an older closing-quote hole: `zaishiyi'` consumes
  its terminal apostrophe as the boundary before an untyped `ci`, manufacturing
  a quote-free `再试一次` Word and authored sentence. Reject only Prefix matches
  ending in an apostrophe. Exact readings still leave closing quotes to the
  decoder; real internal syllable separators, horizontal padding and tones remain.
  A separate unit guard checks Prefix/Exact boundary semantics. No quote assertion
  is relaxed; the first repaired quote check passes (`quote-fixed-first.log`).
- Seven focused Rust targets pass 72 checks (`focused-final.log`). Strengthened
  final [mixed guards](../../../../tests/chinese_mixed_boundary.rs) pass all fifteen
  (`matrix-final.log`): short/long and 255/256/257-scalar raw prefixes, partial
  words and existing sentences, exact submission/undo, adoption and Space,
  tone/numeric distinctions, protected tokens, invalid splits and seven vertical
  boundaries. Quote preservation includes bare/adopted readings, short/long mixed
  prefixes and trailing horizontal padding, without discarding a closing quote.
- Existing private native bilingual checks pass all 102 workflows in default
  and inline preedit sessions separately (`native-bilingual-default.log`,
  `native-bilingual-inline.log`): numeric adoption, exact spelling undo, continued
  typing and single commits. These unchanged IBus-protocol cases do not qualify
  the new Unicode mixed fixtures through GTK typing or a physical keyboard,
  nor replace complete native HTTP, installed-version or real-model acceptance.
  Preserved portal startup warnings are not hidden. Receipt directory:
  `/tmp/suzaku-mixed-boundary-audit.QSky0U`.
- The first full all-feature Rust run passes 1,702 tests / zero failures /
  thirty ignored across 125 result entries (`full-rust-first.log`,
  `full-rust-summary.log`). Ignored opt-in cases are not executed acceptance.
  Heavy build/native/test checks remain serialized in task-owned 2 GiB high /
  3 GiB max / zero-swap scopes; no failure log is overwritten or deadline relaxed.
  The ten fallback-vocabulary checks finish in 75.45 seconds, rather than
  hanging. Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy-first.log`, 27.77 seconds).
- Lightweight gates pass: 22 vocabulary partition guards, 21 tensor checks,
  nineteen native HTTP-fixture shape tests and six pack-shipping checks. These
  shape tests are not execution of the 106 native HTTP subcases. Workspace
  formatting and patch whitespace pass; all 250 repository audit links resolve,
  not a new package/install qualification. Current tensor source SHA is
  `f1cd5393bbceff4578b5c3edeb6df5d7cb1255a93a0e78dc85fee9022027f16d`;
  all 77 maturity scores remain unchanged.
- The resource audit confirms EN/JA/ZH JSON, Cargo version/lock and English
  source are byte-identical to this turn's start, and all fourteen packs match
  the prior frozen audit (`resource-guard-readonly-audit.log`). `draft.rs` is an
  intentional production refactor, not counted as an unchanged resource.
  Chinese changes are boundary recovery and the quote Prefix guard, not new
  vocabulary, personal history, C/host/core engine or model-protocol changes.
  Read-only desktop checks retain the active daily host at PID 1549795 and Rime;
  no kernel OOM entries are observed since this turn's 20:40 baseline. No version
  bump, install, service restart, commit or push.

### Unreleased — basic Chinese connectors and adopted input flow 2026 10 11

- The direct adopted-word path lacks two basic standalone readings. The actual
  pre-data RED fails all three independent tests (`data-red.log`): missing
  `hai -> 还` metadata/Word, and `优惠券hai zai` autocompletes to longer entries
  instead of offering Sentence `优惠券还在`. The loops stop at those first
  failures; they do not independently establish a second `hou` failure. Existing
  longer-word adoption and normal editing could already construct the Han context;
  these basic readings improve direct input rather than making physical testing possible.
- Append only Word `hai -> 还` and `hou -> 后` to the JSON resource. All 2,920
  previous reading records, flags/order and other fields are unchanged
  (`append-audit.log`); totals are now 2,922 readings / 687 contexts / 1,372
  sentences. Bare `hai` and `hou` intentionally prefer the new exact words;
  old whole-word primary choices remain, not necessarily every combined array.
  No `huan` alias, new `候` / `厚` entry, authored sentence or context.
  EN/JA JSON and Cargo version/lock remain byte-identical to this turn's baseline
  (`unchanged-core.sha256`), and fourteen packs are unchanged. Chinese production
  source is unchanged; its later unit-test count update is separately audited below.
  Vocabulary remains model/host/decoder-independent; no personal history or corpus.
- First focused Rust run passes 59 checks (`focused-first.log`), including the
  original three new expectations and all six adjacent targets. Five additional
  [guards](../../../../tests/chinese_function_words.rs) pass with the original three unchanged
  (`function-guards-first.log`, eight total): full old-data fingerprints, old
  whole-word/prefix priority, selectable longer completions, page limits,
  protected tokens, invalid splits, vertical boundaries and immutable Han prefixes.
- Add separate `adopted-transition` QA: two physical Pinyin/numeric bootstrap
  chains, each with and without Space before the partial tail (four variants).
  Start `优惠券` / `登录失败` is Word; composed `优惠券还在` /
  `登录失败后可以` is Sentence, followed by verified Word completion and an
  existing authored Sentence. The fixture checks exact stage-specific undo,
  empty editor before commit and one physical Enter's exact insertion through
  unchanged shared helpers. Tail candidates are required within twelve, not
  falsely promised on page one or necessarily forced onto page two.
  Static RED records twenty passes / two missing-scope/helper errors
  (`partition-red.log`); all 22 guards pass after implementation (`partition-root.log`).
  The old raw workflow and four shared helpers are fingerprint-locked, as are
  ALL167/PACK74 tuples, old loops/paging/pack preparation and the 240-second limit.
  This focused scope cannot report a complete builtin/pack/native-HTTP gate.
- Formatting initially reports only the new test's edition-2024 layout
  (`fmt.log`); formatting alone fixes it (`fmt-repair.log`, `fmt-final.log`).
  Assertions and semantic expectations remain unchanged. Receipt directory:
  `/tmp/suzaku-adopted-flow-audit.sMuTqz`.
- The first full Rust run records 1,684 passes / two failures / 30 ignored over
  124 result entries (`full-rust.log`, exit 101). Both failures are exact reading
  counts, actual 2,922 versus the previous 2,920, in the language unit test and
  migrated-resource test; no behavior assertion fails. Update only those two
  exact metadata baselines to 2,922, retaining all old fingerprints, ranks,
  context/sentence counts and behavioral assertions. Replacing that one unit-test
  count back to 2,920 recreates the starting Chinese source SHA exactly
  (`production-unchanged.log`), proving no production-code delta in this turn.
  The first targeted command accidentally filters out all 23 integration tests
  (`metadata-targeted.log`), so its exit zero is not acceptance. The correctly
  selected integrations execute and pass all 23 (`metadata-integrations.log`),
  followed by the previously failed continuation unit test, one pass
  (`metadata-continuations.log`). No assertion is weakened or deadline extended.
- Current two-reading panel/host/tool binaries were rebuilt before the native
  check (`build.log`). All four `adopted-transition` variants pass actual
  XTest -> GTK -> IBus input (`gtk-adopted-first.log`): both entirely physical
  Pinyin/numeric Han chains, with and without literal Space, Word/Sentence
  bridge types, each adoption's exact undo, selectable tail Word and authored
  Sentence, actual page-local adoption and once-only Enter's exact buffer/file.
  The live panel agrees with host revision/context/cursor and page rows while
  the editor stays focused at each observation and empty before commit.
  These cases select whichever page contains the target; they do not themselves
  promise a second-page target or qualify broader matrix spellings. Private files:
  `/tmp/suzaku-app-qa.x1Yo8h`. Portal fallback/inhibit warnings remain visible
  in the preserved log, not hidden or counted as candidate failures.
- Both original raw `transition` groups also pass in a separate fresh private
  session (`gtk-raw-transition.log`, `/tmp/suzaku-app-qa.L2Dv6G`), including
  the second 收拾 sentence's mandatory page-two numeric selection, Word/both
  Sentence adoption and exact undo, Space continuation and once-only saved commits.
  Neither focused session runs or claims complete builtin, all-fourteen-pack,
  native HTTP/model, installed-version or personal-desktop acceptance.
- Final all-feature Rust executes and passes 1,686 tests / zero failures /
  30 ignored across 124 result entries (`full-rust-final.log`,
  `full-rust-summary.log`). Opt-in ignored tests are not executed acceptance.
  The fallback-vocabulary target passes all ten cases in 76.16 seconds; it is
  not a hung native session. Heavy checks are serialized in task-owned 2 GiB
  high / 3 GiB max / zero-swap scopes; preserved failures are not overwritten.
  Lightweight gates pass: 22 partition guards, 21 tensor checks, nineteen
  native HTTP-fixture shape checks and six pack-shipping checks. The HTTP shape
  result is not execution of the 106 native HTTP subcases. Python/shell syntax,
  formatting and patch whitespace pass; 250 repository audit links resolve,
  not a new package/install qualification. Tensor source SHA is
  `17ea2814b467f54b4da09fd13bd9fa61527c61246bf249c3135a6384a3110637`,
  all 77 maturity scores unchanged. No version bump, install, commit or push.
- Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy-first.log`, 30.72 seconds). Final read-only desktop check still
  shows the original daily service active at PID 1549795 and selected engine
  Rime; the installed input service was not replaced or restarted. No kernel
  OOM entry is observed since this turn's 20:00 baseline. This does not diagnose
  older OOM incidents or turn private automated events into physical-user acceptance.

### Unreleased — adopted Chinese partial sentence progress 2026 10 11

- Fix an existing-data continuation gap, without another vocabulary batch:
  `登录失败后可以zaishiyi` already offers Word `登录失败后可以再试一次`,
  but its authored sentence `登录失败后可以再试一次。` was absent. The
  correct verified Word is the sixth decoder choice; both sentence emission
  and long-draft routing previously inspected only the first five. The actual
  independent [probe](../../../../tests/chinese_partial_sentence_probe.rs) RED is one pass /
  one failure (`probe-red.log`). `优惠券还在youxi` already passes because
  `有效` is enough sentence progress; keep it as a positive control, not a
  second claimed defect. The preliminary read-only decoder analysis was not
  evidence that both inputs failed.
- Reuse existing typed decoder choices: the original first five retain their
  order, followed by at most four already verified Word completion paths.
  Actual emission still uses the precise-primary-Word guard and exact authored
  suffix validation. The long-draft hint only retains the raw Han context;
  it cannot emit or inject completion text. No new last-Pinyin-span parser,
  reading, beam width, completion cap, score, page quota or model budget.
- The first focused run passes all 53 unchanged/new checks (`focused-first.log`),
  including the two probes and old care, sentence-progress, horizontal-reading,
  long-draft and vocabulary-quality suites. Nine further independent
  [regression tests](../../../../tests/chinese_partial_continuation.rs) pass
  (`matrix-first.log`): five spellings, six horizontal paddings, frozen
  café/emoji prefixes, 255/256/257/512-scalar boundaries, Word/Sentence/Literal
  once-only commits/undo, adopted-word progress, wrong Han, invalid splits,
  unknown tails, seven vertical boundaries, protected tokens and the unchanged
  `shijian` / `世间` first-page rule. These are engine checks, not physical typing.
- Add a separate focused `transition` GTK diagnostic for the previous raw
  inputs `zaishiyi` and `chumenqianshoushiyixi`. It does not append to ALL167
  or PACK74, replace the complete gates or run their unrelated progress controls.
  All old tuples, complete tuple hashes, three physical loop hashes, old paging
  and pack-prepare hashes, and the 240-second deadline remain unchanged.
  Static RED retains the old fifteen passes and four missing-scope/helper
  errors (`partition-red.log`); final nineteen guards pass, including independent
  page-local number mapping (`partition-root.log`, `partition-green.log`).
- Rebuilt current panel/host/tool binaries (`build.log`) before the private
  native check. Both raw input groups pass actual XTest -> GTK -> IBus
  acceptance (`gtk-transition-first.log`): whole Word and both fixed Sentences,
  physical page-local numeric adoption, second-page selection of the second
  收拾 sentence, exact raw undo, Space continuity and one physical Enter's exact
  saved insertion. The actual panel frame agrees with host revision/context/cursor,
  page rows and local numbers; editor focus is retained at each observation and
  the owned buffer stays empty before commit. The one-Enter check observes a
  short stable exact buffer; it does not send another empty-draft Enter or claim
  arbitrary delayed-event coverage. No host-injected draft or keyboard-map change.
- The two adopted-Han contexts above are core-engine coverage, not new physical
  GTK coverage in that run: their direct bootstrap lacked independent `还` / `后`
  readings. Existing longer-word adoption and editing could also construct the
  Han context, but that route was not exercised here. No new complete builtin, all-pack, native HTTP/model,
  personal-desktop or installed-version acceptance is claimed by this diagnostic.
  Existing private portal warnings remain in the log, not hidden or counted as
  candidate failures. Synthetic session files: `/tmp/suzaku-app-qa.4rpCz0`.
- Final all-feature Rust passes 1,678 tests / zero failures / 30 ignored across
  123 result entries (`full-rust.log`); opt-in ignored tests are not counted as
  executed. Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 46.00 seconds). Heavy checks run sequentially under task-owned
  2 GiB high / 3 GiB max / zero-swap limits; no timeout or assertion is relaxed.
  Tensor tests pass 21, partition guards 19, unchanged native-HTTP fixture
  shape tests 19 and pack-shipping checks six. The HTTP shape result is not
  execution of the 106 native HTTP subcases. Formatting, Python/shell syntax
  and patch whitespace pass. The first audit-link command omitted its root
  argument and exits with usage (`audit-links.log`), not a product defect;
  the correctly scoped repository check passes all 250 links
  (`audit-links-final.log`), not a new package build/install qualification.
  The functional tensor records the new evidence/source fingerprint
  `9f47e91365c8f1e4104277eb3a2a20291ec2ebc495119d2630aa987837731679`
  without changing any of its 77 maturity scores.
- EN/ZH/JA JSON and Cargo version/lock files are byte-identical to this turn's
  starting snapshot (`frozen-resources.sha256`); totals and the strict English
  6,144 index ceiling are unchanged. No personal history or external corpus.
  Detailed receipts: `/tmp/suzaku-transition-audit.6kwZWi`. The daily input
  service is not replaced or restarted: final read-only check remains active at
  PID 1549795, with the desktop still using Rime. No commit, push or release requested.

### Unreleased — washing tidying and before leaving 2026 10 11

- Append EN `daily_care`: three missing basic forms (`wash`, `hair`, `hands`),
  eight contexts and sixteen original sentences. Append ZH 24 readings /
  eight contexts / sixteen sentences and JA twelve readings / six contexts /
  twelve sentences. Current totals: EN 6,143 indexed forms / 693 contexts /
  1,350 sentences; ZH 2,920 readings / 687 contexts / 1,372 sentences;
  JA 366 readings / 184 contexts / 367 continuation records. The existing
  English index guard stays strictly below 6,144; further word growth needs
  separate capacity work rather than silently raising this guard.
- Independent [English](../../../../tests/daily_english/daily_care_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_care_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_care_japanese.rs) expectations precede data.
  Actual unchanged-data RED passes six tests and fails 22 missing-candidate
  expectations (`red.log`). No third-party corpus or personal history is used.
  Read-only append audit confirms every old top-level field, nested value,
  ordered entry and separator flag unchanged, including all 6,140 old English
  first-index positions. All fourteen recommended packs remain byte-identical
  to HEAD, with no new context collision (`append-audit.txt`, `en-review.txt`).
- The first complete-data run passes 79 tests and fails three new expectations
  (`first-append.log`), not a regression of an old fixture. Two broad contexts
  already have both sentences but their second new sentences are on page two:
  EN `i'll check the ` preserves old `latest` / `latest version.`, and complete
  ZH `我先洗把脸zaichumen` preserves old 在 and 出门-prefix words. Add specific
  page-two exact selection/one-time commit/undo and independent old-choice
  checks; specific English `li` and Chinese unfinished `zaichume` remain strict
  first-page expectations. No page size, score or old data change.
- The third failure is a genuine continuation-generation gap, not pagination:
  `chumenqianshoushiyixi` offers the correct whole Word 出门前收拾一下, but its
  two fixed sentences are absent. The correct completion lies beyond the
  decoder's first five converted paths, which are finished alternate syllable
  splits. Generate additional continuations only from the already verified
  at-most-five whole-reading Word candidates, after the original decoder
  outputs, and only from each word's exact own context. Keep beam width,
  completion-table size, scoring, ranking implementation and candidate limit
  unchanged; never infer a shorter embedded context or rewrite adopted text.
- Preserve the first fix run (`focused-fix.log`): 83 passes / one new
  first-page assumption fails. Both previously missing sentences now exist;
  the second occupies page two. Keep the original first-page word choices and
  scores; explicitly verify page two rather than change quotas. Final focused
  run passes all 85 tests (`focused-final.log`), including 31 new tests, all
  prior carry fixtures, resource contracts and Japanese boundary/coexistence
  checks. Five full/partial Pinyin spellings, old primary conversion, literal
  input, exact commits and undo are checked without relaxing old assertions.
- The first full Rust run exposes a genuine old-page regression: new 时间安排
  sentences move 世间 to page two for exact `shijian`. Keep that old first-page
  assertion unchanged. The failed run is retained (`full-rust.log`, 1,609 passes /
  one failure / 29 ignored across 112 result entries, then fail-fast stops).
  Restrict the supplemental whole-word continuation path to inputs whose primary
  conversion is not already a dictionary Word. Accurate word/homophone inputs
  keep their previous continuation behavior; this deliberately does not promise
  extra sentences for a broad exact prefix such as `youxian` -> 优先.
  All 50 focused care/old-quality checks pass after this guard
  (`exact-word-guard.log`). An additional independent regression using only the
  old 再试一次 reading/context passes actual Rust validation in all five partial
  spellings (`old-word-generalization.log`): its correct completion beyond the
  first five split paths now produces both existing sentences, with exact
  once-only commit/undo. Exact 时间/世间 remains first-page, and invalid syllable
  splits, line boundaries and protected/unknown prefixes cannot manufacture
  these sentences. Empty conversion lists are also ineligible for supplementation.
- Other coverage includes case/apostrophes, horizontal padding, long Unicode
  frozen-prefix progress, line/protected-token controls, Romaji/Kana and five
  typed synthetic model failure/empty paths. Japanese 片付け remains canonical
  `かたづけ` / `kataduke`; this is not a new `katazuke` alias or a change to its
  existing >256-character limit. Host-like reseeding is not physical typing.
- Append six independent EN/ZH/JA GTK tuples while preserving every old tuple,
  physical assertion, loop fingerprint and original 240-second deadline.
  Complete builtin is 167 fixed cases + six controls = 173 workflows in
  parts 62 / 56 / 55. Complete all-fourteen-pack is 74 fixed cases + five
  controls = 79 workflows in parts 42 / 37. Focused `care` is six new cases
  + three Chinese controls = nine, not a complete builtin-gate pass.
  All fifteen partition guards pass (`partition-final.log`), with actual
  unchanged-runner RED retained in `partition-red.log`. Old ALL161/PACK68
  exact-tuple fingerprints are now frozen alongside all earlier fingerprints.
- Final complete all-feature Rust passes 1,667 tests / zero failures /
  30 ignored across 121 result entries (`full-rust-final.log`). This includes
  all 32 new tests and every unchanged old first-page assertion; ignored
  native tests are not claimed as executed. Twenty-one tensor tests, fifteen
  partition guards, nineteen unchanged HTTP-fixture shape tests, six
  pack-shipping checks and 250 audit links pass, with formatting, shell/Python
  syntax and patch whitespace. The full run uses no-fail-fast only to retain
  all target results; no assertion or time limit is changed.
- Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 31.08 seconds). Current panel/host/tool binaries build
  successfully (`build.log`), before any private native acceptance run.
- Focused physical GTK acceptance passes all nine workflows (`gtk-care.log`):
  six new independent EN/ZH/JA word/sentence samples plus three old Chinese
  progress controls. Actual editor focus, numeric adoption, exact spelling undo,
  Space continuity and saved text equality pass within the original private
  session deadline. Portal idle-inhibition warnings are retained, not assertion
  failures. This is not the full 173-workflow builtin gate or physical-keyboard
  comfort/personal-desktop acceptance. New page-two core tests are exact index
  selection/commit/undo, not a claim of physical paging for these specific seeds.
- Complete all-fourteen-pack physical GTK coexistence passes all 79 workflows
  in two fresh private sessions (42 / 37, `gtk-packs.log`). Each session
  exports/installs every pack with the current adjacent tool before host/panel
  startup, then checks the live companion/system-font draft, editor focus,
  labels, numeric word/sentence adoption, exact spelling undo, Space continuity
  and saved exact commits. Both original 240-second deadlines are unchanged;
  no old case, tuple or physical assertion is skipped. Portal warnings remain
  in the retained log. The harness cleans only its own synthetic temporary
  files, not personal files. This is complete pack coexistence, not the full
  builtin, HTTP/live-model, Wayland/personal-desktop or physical-keyboard gate.
- Final source digest is
  `3e2657b78d7f78e0fad93abdabe4b1d9b7a77791ebd15c64649d83f4db26c079`;
  add evidence only for F16/F17/F18/F19/F67, with all 77 maturity rows unchanged.
  Validation remains serialized in task-owned MemoryHigh 2 GiB / MemoryMax
  3 GiB / MemorySwapMax 0 scopes with one build job. Final read-only desktop
  checks still show daily host PID 1549795 active and Rime selected.
- Receipt directory: `/tmp/suzaku-care-audit.4NPe3r`. Source remains dirty
  0.8.6; no installation, version, commit, push or release requested. Embedded
  vocabulary requires a later rebuild/reinstall for daily use. Typed provider
  errors and nineteen unchanged HTTP-fixture shape checks are not a new actual
  HTTP/live-model gate; the old 53-pair HTTP matrix stays unchanged. No personal
  desktop keys, input-source change or remote-CI acceptance is implied.

### Unreleased — clothing and carry before leaving 2026 10 11

- Append EN `daily_carry`: one explicit form (`glasses`), eight contexts and
  sixteen original sentences. Append ZH 24 readings / eight contexts / sixteen
  sentences, JA twelve readings / six contexts / twelve sentences. Totals:
  EN 6,140 indexed forms / 685 contexts / 1,334 sentences; ZH 2,896 readings /
  679 contexts / 1,356 sentences; JA 354 readings / 178 contexts / 355
  continuation records. No decoder, model protocol, candidate capacity or
  index-budget change; 6,140 remains strictly below 6,144.
- Independent [English](../../../../tests/daily_english/daily_carry_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_carry_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_carry_japanese.rs) fixed expectations run before data:
  actual unchanged-data RED has six passes and 21 missing-data failures
  (`red.log`). English and Chinese/Japanese data are authored independently,
  with no third-party corpus or personal history.
- Preserve the dirty baseline: all 28 English layers / 677 contexts / 1,318
  sentences and all 6,139 first-index positions, 2,872 Chinese readings /
  671 contexts and 342 Japanese readings / 172 contexts. Read-only semantic
  audit confirms all old top-level fields, ordered entries, flags and nested
  values unchanged; only the fixed append is present. All fourteen recommended
  pack files are byte-identical to HEAD and no new context collides with them
  (`append-audit.txt`). Old `glass` stays a Word; `glasse` reaches `glasses`.
- Preserve the first append run (`first-append.log`): it compiled the English
  append before the parallel Chinese/Japanese append had finished, so those
  missing-data failures are not a test of the final resources. English passes
  all nine new tests; two historical English zero-growth assertions fail
  because they compare their own old baseline to every future layer. Fix each
  equality to its immutable own append window and additionally assert every
  old word's rank against the current full index; retain all old hashes.
- The first complete-data focused run passes 109 tests and fails two new
  Chinese first-page assumptions (`focused.log`). `koudaijianchayixi` has
  old 以 + 谢谢/现在 branches; complete `我先换双鞋zaichumen` has old 在/再
  and 出门-prefix choices. Their second new sentences occupy page two.
  Keep old first-page words/capacity, add explicit second-page exact selection,
  one-time commit/undo and independent ambiguity checks. Preserve a subsequent
  nine-pass / one-fail result (`chinese-pages.log`): unfinished `zaichume`
  has its second sentence on page one, unlike complete `zaichumen`. Only the
  verified complete spelling takes the page-two branch; partial/Hanji and all
  other first-page assertions stay strict. Final focused acceptance passes
  all 112 tests (`focused-final.log`), including all 28 new tests.
- Coverage includes full/partial spelling, case/apostrophes, Romaji/Kana,
  horizontal spacing, long Unicode frozen-prefix continuation, literal
  preservation, explicit selection/commit/undo, line/protected-token controls
  and five typed synthetic model error/empty paths. Core reseeding is not
  physical typing; Japanese's existing >256-character bound remains a limit.
- Append six complete EN/ZH/JA GTK tuples to both builtin and pack gates;
  every old tuple, physical assertion and original 240-second deadline remains.
  Builtin is 161 fixed cases + six progress/paging controls = 167 workflows
  (60 / 54 / 53). All-fourteen-pack is 68 fixed cases + five controls = 73
  (39 / 34), each part a fresh private session with all packs and the real panel.
  Focused `carry` is six new cases + three Chinese controls = nine, not a
  complete-gate pass. Fourteen partition guards pass after retained actual
  unchanged-runner RED (`partition-red.log`, `partition-final.log`); historical
  ALL149/PACK56 and ALL155/PACK62 hashes and old loop fingerprints stay fixed.
- Complete all-feature Rust passes 1,635 tests / zero failures / 30 ignored
  across 118 result entries (`full-rust.log`). Ignored native tests are not
  claimed as executed. Twenty-one tensor tests, nineteen unchanged controlled
  HTTP-fixture shape tests and six pack-shipping checks pass, with formatting,
  shell/Python syntax, patch whitespace and 250 audit links. The audit-link
  check's first invocation omitted its required directory (`audit-links.log`);
  corrected invocation succeeds (`audit-links-final.log`), not a code fix or
  assertion change. The initial read-only maturity comparison used the wrong
  JSON key `tensor`; corrected `cells` comparison verifies all 77 rows unchanged.
- Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 26.77 seconds); current panel/host/tool binaries build
  successfully (`build.log`, 0.23 seconds).
- Focused physical GTK acceptance passes all nine workflows (`gtk-carry.log`):
  six independent new EN/ZH/JA word/sentence fixtures plus three existing
  Chinese progress controls. Real editor focus, numeric adoption, exact
  spelling undo, Space continuity and saved-text equality are checked under
  the original private-session deadline. Portal idle-inhibition warnings are
  preserved, not assertion failures. This does not claim the full 167-workflow
  builtin gate, personal desktop or physical-keyboard acceptance. The harness
  cleans only its own synthetic temporary files; the outer receipt logs stay.
- Complete all-fourteen-pack physical GTK coexistence passes all 73 workflows
  in both fresh private sessions (39 / 34, `gtk-packs.log`). Each session
  exports/installs all fourteen packs through the current adjacent tool before
  host/panel startup and verifies the live companion's system-font draft and
  editor focus, labels, numeric adoption/undo, Space continuity and saved exact
  word/sentence commits, including all six new samples. Both original
  240-second limits are unchanged; no case, old tuple or assertion is skipped.
  Portal idle-inhibition warnings remain in the retained log. Synthetic private
  test files are cleaned by the harness, not personal files. This is not the
  full builtin gate, a new HTTP/live-model gate or personal-desktop acceptance.
- Current source digest is
  `e9402497ebf3189740c89a47bc920f0a00152409aba998481e1d4a67d15808f1`;
  evidence is added only for F16/F17/F18/F19/F67 without raising any score.
  Validation is serialized in task-owned MemoryHigh 2 GiB / MemoryMax 3 GiB /
  MemorySwapMax 0 scopes with one build job. Read-only desktop checks still
  show daily host PID 1549795 active and Rime selected.
- Receipt directory: `/tmp/suzaku-carry-audit.kKXYJB`. The source remains
  dirty 0.8.6, with no installation, version, commit, push or release requested.
  Embedded vocabulary needs a later rebuild/reinstall for daily use. Typed
  failures do not count as new HTTP or real-model acceptance; the frozen old
  53-pair HTTP fixture remains unchanged. No personal-history/packing access,
  physical-keyboard comfort, personal-desktop or remote-CI acceptance is implied.

### Unreleased — borrowing finding and small requests 2026 10 11

- Append EN 8 contexts / 16 original sentences in `daily_requests`, ZH
  24 readings / 8 contexts / 16 sentences and JA 12 readings / 6 contexts /
  12 sentences. Current totals: EN 6,139 indexed forms / 677 contexts /
  1,318 sentences; ZH 2,872 readings / 671 contexts / 1,340 sentences;
  JA 342 readings / 172 contexts / 343 continuation records. English has
  zero index growth; no decoder, model protocol, capacity or budget change.
- Independent [English](../../../../tests/daily_english/daily_requests_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_requests_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_requests_japanese.rs) expectations are fixed before
  data. Actual unchanged-data RED passes eight tests and fails 19 missing-data
  expectations (`red.log`); after appending, all 27 new tests pass.
  The complete focused run passes 84 tests, including prior routine fixtures,
  resource contracts, optional Japanese family coexistence and Japanese
  completion boundaries (`focused.log`). No old assertion is weakened.
- Freeze the current dirty baseline, not only HEAD: 27 English layers /
  669 contexts / 1,302 sentences and all 6,139 first-index ranks, 2,848 Chinese
  readings / 663 contexts, 330 Japanese readings / 166 contexts. New complete
  content/order/type/separator fingerprints coexist with all earlier ones.
  Readings and contexts only append; all fourteen optional pack files remain
  unchanged. No third-party corpus or personal history is used.
- Coverage includes full and specific partial spellings, case/apostrophes,
  Romaji/Kana, horizontal spaces, literal preservation, deliberate selection,
  adopted-word continuation, exact one-time commit/undo, line/protected-token
  boundaries and typed synthetic missing/unavailable/timeout/503/empty errors.
  Host-like reseeding is not physical typing; the actual GTK harness is separate.
  Japanese >256-character negative controls preserve the existing bounded
  prediction limitation, not a claim of newly generalized long Japanese input.
- Append six independent GTK requests tuples to both the complete and pack
  lists without removing/reordering old tuples. Full builtin list is 155 fixed
  cases plus five progress controls and one paging control = 161 workflows
  (58 / 52 / 51). Packs are 62 fixed cases plus five progress controls = 67.
  Since the previous 61-workflow pack session was near its 240-second limit,
  partition the complete pack gate into two fresh mixed-language sessions
  (36 / 31); each still installs all fourteen packs and starts the real panel.
  The original deadline and every old physical assertion remain unchanged.
  Exact-tuple guards, old-loop fingerprints, fail-closed scopes and fail-fast
  dispatch live in [partition regressions](../../../../scripts/test-vocabulary-partitions.py).
- Complete all-feature Rust passes 1,607 tests / zero failures / 30 ignored
  across 115 result entries (`full-rust.log`). Strict all-feature/all-target
  Clippy passes with warnings denied (`clippy.log`, 48.15 seconds); formatting
  and patch whitespace pass. The three current application binaries build
  successfully (`build.log`). Ignored native tests are not claimed as executed.
- New builtin physical GTK diagnostic passes all nine workflows: six new
  independent EN/ZH/JA samples plus three Chinese sentence-progress controls
  (`gtk-requests.log`). Numeric word/sentence adoption, exact spelling undo,
  Space continuity and actual editor saved-text checks run under the original
  240-second private-session limit. Synthetic files are
  `/tmp/suzaku-app-qa.FTOXDc`. This is focused new-request acceptance, not the
  full 161-workflow builtin gate or personal-desktop/physical-keyboard comfort.
- Complete all-fourteen-pack GTK coexistence passes 67 workflows in both
  fresh sessions (36 / 31, `gtk-packs.log`), each under its unchanged
  240-second deadline. All packs are CLI exported/installed into private QA
  data before host/panel startup; real companion system-font draft preview,
  editor focus, labels, numeric adoption/undo, Space continuity and saved
  exact commits are checked, including all six new request samples. Synthetic
  files are `/tmp/suzaku-app-qa.rq7KrR` and `/tmp/suzaku-app-qa.ccchXw`.
  Portal idle-inhibition warnings are retained; no assertion is relaxed.
- Thirteen lightweight partition tests pass (`partition-green-final.log`),
  after preserved unchanged-runner RED (`partition-red.log`) and one new
  fixture AST-selection error (`partition-first.log`); fix only the new AST
  lookup's `Expr` wrapper, without changing a physical assertion. CI now runs
  this guard. Also pass 21 tensor tests, 19 frozen native HTTP-fixture shape
  tests, six pack-shipping tests, 250 audit links and Python/shell syntax.
  These static checks do not execute the old 106 HTTP subcases in this round.
  The first format check identifies only new Chinese-test formatting; project
  formatting fixes it, with no semantic edit. Original outputs remain retained.
- Final tensor digest is
  `4862a76fcbc87ffcea20140ee192666755434806d0524c38db5361ee593aa7cc`;
  all 77 maturity scores match HEAD, with new evidence only for F16/F17/F18/F19/F67.
  Read-only desktop checks still show daily host PID 1549795 active and Rime
  selected. Validation is serialized in task-owned MemoryHigh 2 GiB /
  MemoryMax 3 GiB / MemorySwapMax 0 scopes, with one build job.
- Validation receipts and current JSON baselines are kept in
  `/tmp/suzaku-requests-audit.ResqCG`. The source version remains dirty 0.8.6;
  no new version, release, commit, push, installation, personal registry or
  input-source change is requested. Embedded data needs a later rebuild/reinstall
  for daily use. New typed errors do not count as new HTTP or real-model acceptance;
  the old frozen 53-pair HTTP function remains unchanged.

### Unreleased — daily routine/status fallback 2026 10 11

- Append finite authored waking, bedtime, work/rest and everyday-status expressions:
  EN 12 contexts / 24 sentences, ZH 32 readings / 12 contexts / 24 sentences,
  JA 16 readings / 8 contexts / 16 sentences. Current totals are EN 6,139
  indexed forms / 669 contexts / 1,302 sentences; ZH 2,848 readings /
  663 contexts / 1,324 sentences; JA 330 readings / 166 contexts /
  331 continuation records. English reuses existing forms: zero index growth.
  No model protocol, decoder, candidate capacity or 6,144-form limit changes.
- Independent [English](../../../../tests/daily_english/daily_routine_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_routine_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_routine_japanese.rs) fixtures precede the data append.
  The actual unchanged-data RED has six passes and 23 failures (`red.log`):
  22 missing-data expectations and one incorrect new legacy-sentence fixture.
  That fixture is corrected to the existing `i'll be home late tonight.`;
  no old sentence is changed or created to make it pass.
- First focused append validation passes 43 tests and fails one new Japanese
  first-page assumption (`green.log`). `kib` also matches existing 希望;
  its old word/sentences retain page one and both new 気分 sentences are
  independently selected/committed/undone on page two. Specific `kibu` remains
  a first-page probe. First full Rust validation (`full-rust.log`) finds the
  same kind of new-fixture error at Kana `しごとがえ`: preserve the exact
  `仕事がえ` progress, existing 選ぶ/映画 words and first new sentence on
  page one; select the second new sentence on page two. This now has its own
  test rather than being claimed as an unambiguous two-sentence first-page case.
- That first full run also finds three stale current-total guards: Chinese and
  English library tests and the Japanese optional-family test. Update only
  the explicit current counts. All historical content/rank assertions and
  the family package's exact metadata, absent/enabled and startup checks stay
  in place. The new routine suites now contain 31 independent tests.
- Read-only append audit confirms every old JSON metadata/array prefix against
  HEAD, old EN 26 layers / 657 contexts / 1,278 sentences, ZH 2,816 readings /
  651 contexts and JA 314 readings / 158 contexts, including types, flags,
  contents and order. All 6,139 old English first-index ranks and 49 historical
  resource hash constants remain unchanged. All fourteen pack filenames/bytes
  are unchanged, with no merged context, type or separator-flag conflicts
  (`append-audit.txt`). No personal input/history is used to author this data.
- New fixtures cover full/specific partial spellings, uppercase and Kana,
  apostrophes and horizontal spacing, long Unicode drafts, adopted-word
  continuation, literal text, single explicit commits/undo, seven line/control
  boundaries and five typed synthetic missing/unavailable/timeout/503/empty
  model paths. Host-like cumulative `seed(&raw)` tests are not physical-key
  acceptance. The old complete 53-pair HTTP function and its frozen AST hash
  remain unchanged; its actual 106 HTTP subcases do not become new-routine
  HTTP coverage. No live model or personal-desktop qualification is implied.
- Eight fixed routine samples are appended to the physical GTK complete and
  all-fourteen-pack gates without removing or reordering old tuples. The
  complete fixed list is 149 samples, split 50 / 50 / 49; five progress
  controls and one page control make 56 / 50 / 49 = 155 workflows.
  Packs have 56 fixed samples plus five progress controls = 61 workflows.
  A focused `routine` diagnostic is eight samples plus three Chinese controls,
  not a complete gate. Original 240-second sessions, focus/saved-text checks,
  numeric adoption/undo and the exact partition-Counter guard remain in place.
- Final all-feature Rust passes 1,580 tests / zero failures / 30 ignored
  across 112 result entries (`full-rust-final.log`), including all 31 new
  routine tests, corrected current-total guards and unchanged old regressions.
  The ignored private/native tests are not claimed as executed by this command.
- Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 26.78 seconds); project formatting and patch whitespace pass.
- The complete private GTK editor gate passes all 155 workflows, with all
  three mixed-language parts passing (56 / 50 / 49) under their unchanged
  240-second per-session limits (`gtk-all.log`). Physical XTest input covers
  labels, numeric adoption, exact spelling undo, Space continuity and saved
  word/sentence commits, including all eight new routine samples. Retained
  synthetic files are `/tmp/suzaku-app-qa.9XudpZ`,
  `/tmp/suzaku-app-qa.xor7p5` and `/tmp/suzaku-app-qa.4tlRix`.
  Portal fallback/idle-inhibition warnings are preserved; no focus or
  saved-text assertion is relaxed. This is private GTK/IBus acceptance,
  not personal-desktop or human physical-keyboard qualification.
- With all fourteen recommended packages exported/installed only into private
  QA data before host/panel startup, the GTK coexistence gate passes all
  61 workflows (`gtk-packs.log`, original 240-second deadline), including all
  eight new routine samples, live system-font draft preview, editor focus,
  numeric adoption/undo, Space continuity and exact saved commits. Synthetic
  files are `/tmp/suzaku-app-qa.QhGbQm`; the personal pack registry is untouched.
- The unchanged 53-pair focused private IBus HTTP fixture passes all 106
  503/actual-timeout subcases on the final built-in data: EN 40 / ZH 40 /
  JA 26 (`native-fallback.log`). Pending/Unavailable retain local choices,
  numeric adoption, exact undo, Space continuity and single commits. Original
  500 ms request timeout, wait limits and 120-second outer session are kept.
  This is the old complete fallback diagnostic, not new-routine HTTP coverage,
  the complete native/core matrix, inline-preedit or live-model acceptance.
  Private portal bus-startup warnings are retained alongside the passing
  request-received/finished, fallback and commit checks.
- Final static validation passes 21 tensor tests, 19 native HTTP-fixture
  shape tests, six pack-shipping tests, all 250 audit-document links,
  project formatting, patch whitespace and Python/shell syntax. Tensor
  digest is `26a2ba97f13716f3876ff796a93212385ae51f4eb65cbdf784e8425db443e5ec`;
  all 77 scores match HEAD and only F16/F17/F18/F19/F67 gain routine evidence.
  Final read-only desktop checks still show active daily host PID 1549795
  and Rime selected. No private fixtures modify that installation or registry.
- Validation is serialized with one build job in task-owned MemoryHigh 2 GiB /
  MemoryMax 3 GiB / MemorySwapMax 0 scopes. An initial binary-build command
  named the nonexistent `linux_ibus_probe`; its rejected command is retained
  (`build.log`) and the actual `linux_ime_probe` build succeeds
  (`build-correct.log`). An initial format check identifies only the new
  Chinese test's default-edition formatting; project-edition formatting fixes
  it without a semantic change. Failures are preserved, not treated as passes.
- Source remains 0.8.6 and dirty; no release, commit, push, install or personal
  configuration/input-source change is requested in this round. Embedded
  additions require a later rebuild/reinstall to reach the daily installation.
  All 77 maturity scores stay unchanged. Original remote Linux CI timeout is
  not resolved or requalified by these local checks. Receipts are retained in
  `/tmp/suzaku-routine-audit.HL3K2V`.

### Unreleased — bounded custom shortcuts 2026 10 11

- Settings → Shortcuts records six context-local actions: previous/next choice,
  previous/next page, editable adoption and EN/ZH switching. The shared logical
  protocol accepts Ctrl **or** Alt, optional Shift and A–Z/Space only; rejects
  AltGr, Super, Alt+Space, duplicates and another action's effective preset.
  Candidate bindings add aliases; a custom language binding replaces the default
  Ctrl+Shift+Space until cleared. Reset keeps the selected shortcut profile.
- The fixed-size bindings object is model/platform independent and included in
  configuration backups. Profile/bindings are validated together before any
  mutation. Narrow asynchronous saves retain the existing owner, baseline and
  deadlines; late acknowledgements cannot partially roll back a newer pair.
  The Linux client must not reduce enabled+bindings to legacy P0/P1. Only U
  controls gain a 1024-byte payload cap; other controls keep the old <128 bound.
- Recording is local to a focused settings window, before panel/editor commands;
  Esc, focus loss, closing and IME preedit cancel it. A known physical command key
  remains consumed until release even if modifiers are released first. Recording
  and errors do not mirror into the main window or persist as input text. All
  eight interfaces have translated controls, wrapped instructions and errors.
- First UI validation passed 245 panel tests but failed one of eight new tests:
  narrow/Large recording chips clipped translated text. Only new record controls
  now share multiline measurement/render/hit geometry; the unchanged assertion
  passes in all interface locales. Fixed focused results: 245 panel tests,
  eight custom-settings tests and four localization tests, zero failures.
- Two new native fixtures initially failed before exercising input: dynamic
  RegisterComponent is not listed by list_engines, and the settings test window
  started hidden. Registration is now proved by NameHasOwner and an actual
  Factory.CreateEngine; the recorder uses the production window-show completion
  and X11 VIEWABLE before focusing. No sleeps/retries or deadline increases.
  Fresh isolated IBus six-group acceptance and the real X11/winit recorder pass;
  the extended native settings acknowledgement/reload probe also passes.
- Actual private IBus coverage includes six-field U persistence, case/lock
  normalization, aliases, paging/clamps, adoption hold/release/undo, Space and
  exact explicit commit, language replacement/reset, Compose/privacy/focus,
  invalid-patch atomicity, persisted reload and actual control size boundaries.
  Existing shortcut flows and all 26 EN/ZH language-key flows pass. The extracted
  C/fixture suite passes six tests and existing controlled-HTTP/runner checks pass
  19; neither is a substitute for the actual IBus acceptance.
- Initial feature-disabled lib compilation encountered the existing ungated
  GPU/winit boundary. The supported all-feature lib run then exposed an incorrect
  new test assumption: selecting a candidate normally cancels prediction. The
  fixture re-arms its held synthetic provider before testing narrow settings;
  no production timing or assertions are relaxed. Fixed lib: 540 passes, two
  ignored. Receipts (including initial failures):
  `/tmp/suzaku-shortcut-audit.bHMlP4`. ShellCheck is unavailable locally; shell
  syntax, formatting, 21 tensor tests and 242 source audit links pass.
- New `ibus-custom-shortcuts` and existing `ui` CI gates contain these regressions;
  no remote run is implied. At that source-validation checkpoint no personal
  settings, daily 0.8.6 installation, version, release, commit or push changed.
  The approved installation follow-up below records the subsequent daily update.
  Global chord interception, hardware
  comfort and real-model quality remain separate checks; all maturity scores
  remain unchanged. See [shortcut usage](../../../shortcuts.md).
- Final serial all-feature Rust regression passes **1,548 tests / zero failures /
  30 ignored** across 109 result entries (`rust-all-first.log`). The original
  ignored gates remain opt-in, not implicitly qualified by this result. The
  isolated application gate passes all 49 strict physical-keyboard groups
  (`gtk-physical-keyboard-first.log`), including held legacy adoption, layouts,
  Caps/Num Lock, Compose and focus return; it does not certify arbitrary new
  custom chords against GNOME interceptors or personal hardware. The updated
  tensor source digest is
  `cc3a5c87b6f5c9f7c1ae63c19769c510964bc127af2ff7011d276c9c5c98e7e4`.
- Strict all-feature/all-target Clippy passes with warnings denied (25.64s,
  `clippy-first.log`). The wired `ibus-custom-shortcuts` runner also passes in
  its own fresh session (`ibus-custom-runner.log`), independently of the direct
  fixture run. All heavy checks are serial, one build job, under task-local
  MemoryHigh 2 GiB / MemoryMax 3 GiB / MemorySwapMax 0; no desktop-wide limits,
  keyboard mappings or other processes are changed.

### 0.8.6 custom-shortcut development installation — 2026 10 11

- Built the four optimized binaries serially, then packaged and tested them from
  an independent extraction before updating the user-local installation. This
  remains version **0.8.6**, based on `81bbce8` with `source_dirty=true`, not a
  new tagged release. Build libc is glibc 2.43, not Ubuntu 24.04 qualification.
- Package checking exposed a missing linked 0.8.6 installation report. Ship it
  and extend the audit-link checker to `install-audit-*` as well as `bug-audit-*`.
  The original artifact's corrected checker fails on the four missing links;
  the fixed package passes. Five package-CLI tests, five physical-fixture shape
  tests, six extracted native-adapter checks, formatting and strict all-target
  Clippy pass. The lightweight checks are not application acceptance.
- The tested package passes the six-group private IBus custom-control gate,
  all **32 GTK3 workflows** with `SUZAKU_GTK3_QA_INPUT_TASKS=1`, and the new
  **seven physical custom-key groups** plus full U/rejection/clear gates and
  actual installed-panel recording, host persistence ACK and clear. CI wires
  the physical custom opt-in separately from the unchanged legacy 49 groups.
  No remote CI is rerun or inferred green.
- First upgrade preparation fails before any program replacement because its
  helper compared GNOME array strings as unquoted Bash patterns. Exact byte
  comparisons and a synthetic bracketed-value reproduction prove unchanged
  preferences; quote both right sides and add non-sensitive stage/line errors.
  The corrected helper passes without bypassing a check or changing deadlines.
  It keeps the old host connected until the official registrar captures Rime,
  then restarts the user service. All four installed files and actual new host
  PID **1549795** match the tested package; original settings, registry, launchers,
  service preference, Rime and source/MRU bytes are preserved.
- Directly using `/home/chiharukiryu/.local/libexec/suzaku`, fresh private sessions
  again pass the seven custom physical groups/actual recorder, all **49 legacy
  physical-keyboard groups**, and all **32 GTK3 workflows**. These use synthetic
  documents and isolated Xvfb/D-Bus/IBus/configuration, never personal desktop
  key injection. They do not prove a post-ACK rendered binding label, personal
  GNOME/Wayland chord delivery, hardware LEDs, real-model quality or full CI.
- Retain first failures, both recovery backups and receipts under
  `/tmp/suzaku-custom-install.5LTNSX`; move the unused first staging directory
  there instead of leaving it beside the installed binaries. The successful
  recovery backup is `install-custom-shortcuts-20261011.puxbWq` in the user backup
  directory. Heavy checks use one build job and the same task-local 2/3 GiB
  memory limits with no scope swap. No personal shortcut choice, version, commit,
  push or release changed. See the [installation report](../../../install-audit-0.8.6-2026-10-11.md).
  The final implementation/test fingerprint is
  `a58d25bf174635449a6f784ba11542387e6adc67941f1da7ce48c36bf4af12f4`;
  all 77 maturity scores remain unchanged.

### 0.8.6 release preparation 2026 10 11

- Synchronize Cargo/package metadata to 0.8.6 and macOS/Android build 36;
  locked dependency records and fourteen optional packages remain unchanged.
  The six data batches since 0.8.5 add 432 authored sentences, five indexed
  English forms, 224 Chinese readings and 112 Japanese readings. Version
  metadata does not qualify a package, personal installation or non-Linux host.
- A release audit catches an additional Japanese alias regression: the new
  standalone noun `した → 下` can split an already supported adopted Word
  spelling, e.g. `ニホンゴを勉強shitai → ニホンゴを勉強下い`.
  Eight independent fixed [regressions](../../../../tests/release_japanese_tail.rs) first
  yield three passes / five failures (`japanese-alias-red-all-features.log`).
  The first invocation omitted GPU features and failed to compile against the
  previously documented feature boundary (`japanese-alias-red.log`); that is
  retained separately and is not the behavioral RED or an acceptance result.
- `is_authored_tail` keeps its exact-spelling fast path, then compares known
  Katakana Word aliases against each authored sentence. It uses the existing
  longest written segment, retains homophone alternatives and original output,
  and requires the consumed canonical prefix to include the continuation's
  context. No arbitrary reverse lookup, decoder budget, data, rank, model
  protocol or new whole-sentence candidate is introduced. Unknown text and
  all seven vertical boundaries cannot be discarded by the comparison.
- The unchanged eight tests and seven existing Japanese integration suites
  pass 64 tests / zero failures in the first focused GREEN
  (`japanese-alias-green.log`). They cover
  leading/middle aliases, adopted-word continued typing, unfinished consonant
  probes, horizontal separators, original raw spelling, exact one-time commit
  and undo; existing canonical sentences and standalone noun choices remain.
- After the version update and alias fix, the serial all-feature Rust run
  passes 1,521 tests / zero failures / 29 ignored across 108 result entries
  (`rust-all.log`). The ignored fixture/live gates retain their original opt-in
  scope; this is not a post-fix GTK/native-device or package-install gate.
  Static checks pass 21 tensor tests, ten controlled HTTP-fixture tests and
  six pack-shipping tests, all 242 repository audit-report links, formatting,
  shell/Python syntax and patch whitespace. An initial link-check invocation
  omitted its required root (`audit-links.log`); only the corrected source-root
  result (`audit-links-source.log`) qualifies these repository links, not
  an extracted-package check. ShellCheck remains unavailable.
  All 77 maturity cells keep their original scores; the updated source digest
  is `e19550b324458e8acbc9b9b02c60e283b09d48fad6ce4af804a48c104c290504`.
- Post-update strict all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 27.88s). Both compiler gates run sequentially with one job
  under MemoryHigh 2 GiB / MemoryMax 3 GiB / MemorySwapMax 0.
- Full-history secret scanning before commit passes 127 commits with fully
  redacted output. Retained release-preparation receipts are in
  `/tmp/suzaku-release-0.8.6.1VPDay`. Exact clean commit CI, packaging and clean
  installation gates are still required before publishing Release assets;
  this preparation does not update the personal input method or settings.

### 0.8.6 installed input tasks 2026 10 11

The clean `81bbce8` tar build and package checks pass on this machine (glibc 2.43,
not a clean Ubuntu 24.04 release acceptance). Its four binaries pass all 147
vocabulary/progress workflows, both 32-workflow GTK3 transports, 49 keyboard groups,
and 115 browser/Qt checks on owned displays, buses, settings and synthetic documents.
Eight opt-in GTK3 tasks add long physical English typing, literal numbers/punctuation,
adoption undo, real language chords, Japanese adopted-alias tails and consecutive
three-language commits without bypassing the original 24 baseline workflows.

The exact 0.8.6 remote Linux CI fails at the native session's 120-second boundary,
with 77 of 106 HTTP fallback subcases completed. The uncommitted runner follow-up
builds once and separates the full core and fallback into two original-limit
sessions. Frozen AST checks retain the original prefix, all 53 pairs and complete
tail controls. Nineteen lightweight checks and the first complete local native run
pass, including all 106 fallback cases; this does not turn the remote failure green.

After these gates, the authorized daily user installation upgrades from 0.8.1 to
0.8.6, with backups and exact binary/process verification. An initial manual-stop
attempt fails registration preflight and rolls back; the corrected atomic-rename
sequence lets the official registrar capture Rime before restarting the service.
Rime, settings, eight installed packs, input-source/MRU state, autostart and launchers
remain intact. Installed-file GTK3 default transport passes all 32 workflows;
installed native candidate default and synchronous transports each pass 30, with all ten English cards
clicked. Full receipts and scope are in the
[installation audit](../../../install-audit-0.8.6-2026-10-11.md). No production fix,
model inference, personal desktop key injection, CI rerun or Release publication
is implied; all 77 maturity scores remain unchanged.

### Unreleased contact vocabulary 2026 10 11

- Add authored phone clarity, volume, redial, connection-status and message-contact
  expressions: EN 12 contexts / 24 sentences, ZH 32 readings / 12 contexts /
  24 sentences, JA 16 readings / 8 contexts / 16 sentences. Current totals:
  EN 6,139 indexed forms / 657 contexts / 1,278 sentences;
  ZH 2,816 readings / 651 contexts / 1,300 sentences;
  JA 314 readings / 158 contexts / 315 continuation records.
  Every English next word and sentence token already exists in the index;
  zero growth preserves the strict 6,144-form budget and all 6,139 old ranks.
  These are finite presets, not contact/message-history access, calls,
  message delivery, connectivity probes or network configuration.
- Independent [English](../../../../tests/daily_english/daily_contact_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_contact_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_contact_japanese.rs) expectations run against the exact
  saved pre-contact data first: five passes / 22 expected missing-data failures
  (`contact-red.log`). All three JSON files are byte-identical to those saved
  copies before and after RED. Fingerprints lock every old entry/flag/order:
  25 English layers / 645 contexts / 1,254 sentences,
  2,784 Chinese readings / 639 contexts / 1,276 sentences, and
  298 Japanese readings / 150 contexts / 299 continuation records.
  New authoring is independently deduplicated against that full corpus and
  all fourteen recommended packages, not checked only against nearby examples.
- After only the frozen append and explicit current-total guards, the first
  focused run passes 71 tests / zero failures (`contact-focused-first.log`).
  This includes all 27 new contact tests, old Chinese choices, Japanese
  location/transit, historical resources, Japanese family optionality and
  all-fourteen-pack coexistence. No new-test correction, old assertion
  weakening, decoder, ranking quota or model protocol change is needed.
- Full all-feature Rust passes 1,513 tests / zero failures / 29 ignored
  across 107 result entries (`rust-all.log`). Strict all-feature/all-target
  Clippy passes with warnings denied (`clippy.log`, 33.18s).
- New tests cover complete and specific unfinished spellings, Word/Sentence
  branches, exact raw restoration, one-time commit and undo, six horizontal
  spacings, case/curly apostrophes, adopted-word continued typing and long
  Unicode drafts, seven control boundaries and protected/unknown negatives
  with positive controls. English cumulative raw drafts use the same
  `seed(&raw)` flow as the host, not the whole-fragment `append_seed` API.
  Five typed synthetic missing/failed/timeout/HTTP/empty-result paths retain
  immediate local candidates under the original two-second deadline.
- Preserve old Chinese `这个` / `这边` / `在哪里` / `neng` first-page choices.
  Japanese `bango` / uppercase / Kana keeps old `晩ご飯` ahead of new `番号`;
  both number sentences fit page one without removing the old word or raw
  spelling. Old `kanji`, `kou` and standalone `shit` keep their previous
  defaults, relative order, page-two choices and exact commit/undo paths.
  This is not a promise that every broad abbreviation can show every match
  on the first page, nor a full Japanese morphological analyzer.
- The fixed six contact samples are added to the complete, all-pack and
  controlled HTTP fixtures while preserving all old case tuples, assertions,
  deadlines and the part-Counter completeness guard. A focused `contact`
  scope is available without replacing the complete CI scope. Validation
  continues serially under a task-owned user scope with one build job and
  MemoryHigh 2 GiB / MemoryMax 3 GiB / MemorySwapMax 0; no desktop-wide
  limits or unrelated processes are changed.
- The complete private GTK editor gate passes 147 workflows: 141 fixed
  EN/ZH/JA samples and six sentence-progress/page controls, split into
  53 / 47 / 47 mixed-language sessions (`gtk-all.log`). All three parts
  pass under their unchanged 240-second deadlines; this is not a focused
  scope presented as complete coverage. Physical XTest events exercise
  Word/Sentence labels, numeric adoption, raw undo, Space continuation and
  exact saved commits. Synthetic editor files and panel logs remain in
  `/tmp/suzaku-app-qa.Y67jWQ`, `/tmp/suzaku-app-qa.9ZujNV` and
  `/tmp/suzaku-app-qa.nPITDI`. Portal idle-inhibition warnings are retained;
  all assertions and focus checks still pass in this run.
- All fourteen recommended packages are exported and installed only into
  private QA data before host/panel startup. Their GTK coexistence gate passes
  53 workflows: 48 fixed vocabulary samples and three Chinese/two Japanese
  sentence-progress controls (`gtk-packs.log`, original 240-second deadline).
  System-font draft rendering, editor focus, numeric adoption, raw undo,
  continued typing and exact saved commits all pass. The retained package
  QA files are in `/tmp/suzaku-app-qa.BsyXhm`; the personal pack registry is
  untouched. CONTRIBUTING now states this gate's actual count instead of
  its stale eleven-plus-three count; the independent native pack-only
  fourteen-workflow scope is unchanged.
- The focused private IBus HTTP-fallback diagnostic passes 106 workflows:
  the same 53 fixed samples under HTTP 503 and actual request timeout,
  EN 40 / ZH 40 / JA 26 (`native-fallback.log`). Local Word/Sentence
  candidates remain available during Pending and Unavailable; numeric
  adoption, exact raw undo, Space continuation and single commits all pass.
  The original 500 ms request timeout, two-second IPC/five-second waits and
  120-second outer gate remain unchanged. This focused diagnostic does not
  qualify the complete native matrix, live-model latency/quality, a personal
  installation or a human physical-keyboard session.
- Final static checks pass 21 tensor tests, ten HTTP-fixture tests, six
  pack-shipping tests, all 243 packaged audit links, formatting, patch
  whitespace, Python syntax and shell syntax (`static-final.log`). The
  tensor digest remains
  `2a43142263915460da17b3513689b27f5d731aa1f95696aff8ee115b23749c2c`.
  ShellCheck is unavailable, so no ShellCheck result is claimed.
- The completed read-only append audit protects all old JSON records,
  flags/order/metadata, exactly fourteen byte-identical package files and
  unchanged implementations except explicit total guards (`append-audit.log`).
  Two additional final-helper schema mistakes—optional English arrays and
  the long-form `evidence` field—are retained in
  `append-audit-final-first-error.log` / `append-audit-final-corrected.log`;
  those failed helper runs are not acceptance results. The final tensor
  comparison uses the actual schema and preserves all 77 old cells,
  scores, limits and evidence, adding only the five contact links
  (`tensor-audit-final.log`). No production data/assertion changes follow
  those helper corrections. The personal host PID 7135 is unchanged and
  no private Xvfb remains after the gates.
- Vocabulary documentation and tensor evidence distinguish this authored
  model-independent fallback from real-model prediction and personal-device
  acceptance. Only F16 / F17 / F18 / F19 / F67 gain contact evidence; existing
  cells, limits and maturity scores remain unchanged. A rebuild/reinstall is
  required to use these additions in the desktop IME.
- Receipts and exact pre-contact snapshots are retained in
  `/tmp/suzaku-vocabulary-contact.JrEhML`. Source stays 0.8.5; no release,
  commit, push or personal settings/installation/input-source change is made.

### Unreleased transit vocabulary 2026 10 11

- Add original boarding, transfers, platforms, arrival and ticket expressions:
  EN 12 contexts / 24 sentences, ZH 32 readings / 12 contexts / 24 sentences,
  JA 16 readings / 8 contexts / 16 sentences. Totals are now
  EN 6,139 indexed forms / 645 contexts / 1,254 sentences;
  ZH 2,784 readings / 639 contexts / 1,276 sentences;
  JA 298 readings / 150 contexts / 299 continuation records.
  All sentence tokens and next-word forms already exist in the English index;
  zero index growth still preserves the strict 6,144-form budget.
  This is authored fallback, not location access, live routes, timetables,
  fares, arrival alarms or ticket purchasing.
- Independent [English](../../../../tests/daily_english/daily_transit_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_transit_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_transit_japanese.rs) expectations run before appending
  data: six passes / 21 expected missing-data failures (`transit-red.log`).
  All three production JSON files match their saved pre-transit copies
  both before and after this run. Full historic fingerprints protect
  24 English layers / 633 contexts / 1,230 sentences and every old index rank,
  2,752 Chinese readings / 627 contexts / 1,252 sentences, and
  282 Japanese readings / 142 contexts / 283 continuation records.
  Old reading kinds, separator flags, content and order are not weakened.
- The first focused run passes 70 tests and fails two new fixture assumptions
  (`transit-focused-first.log`). The English cumulative-draft fixture used
  `append_seed` as if it accepted physical spaces; that interface deliberately
  trims and joins whole fragments. Only the new fixture is changed to
  `seed(&raw)`, matching the host's complete raw-draft flow. Every incremental
  character, Space, uncommitted state, final Word/Sentence selection and
  one-time commit/undo assertion remains. It is core draft coverage, not
  independent physical keyboard acceptance.
- Japanese partial `bas` also matches old `場所`. Its old Word and both
  authored sentences retain page one; new `バス` stays a first-page Word,
  with both bus sentences reachable on page two. Fixed `bas` / `BAS`
  expectations now check the unchanged default and old order, later-page
  selection, exact single commit, duplicate rejection, undo and raw restoration.
  Complete `basu` / uppercase / Kana still require both new sentences on page one.
- The next focused run has 26 passes / one new partial-fixture failure
  (`transit-fixture-corrected.log`). A bounded diagnostic prints all 25
  fixed Japanese partial variants before the unchanged failure
  (`transit-partial-diagnostic.log`). Only `bas` and `joushake` variants need
  later-page sentence expectations. For `joushake` / uppercase / `じょうしゃけ`,
  preserve the `乗車け` default and existing `け` suffix alternatives in order;
  `乗車券` and its first sentence remain on page one, while its second sentence
  is exactly selectable/committable/undoable on page two. Full `joushaken`
  retains both sentences on page one. Temporary diagnostic printing is removed.
  No production data, decoder, candidate capacity or old assertions change
  for these new-test corrections.
- All 27 new transit tests pass (`transit-focused-final.log`), including
  full/specific partial readings, adopted word continuation, long Unicode
  draft prefixes, literal spelling, horizontal spacing, seven control
  boundaries, malformed/unknown-input negatives, and five typed synthetic
  provider failure/empty paths under the original two-second deadline.
  Chinese short `这个` / `这边` / `在哪里` and Japanese `kanji` / `kou`
  page/order controls remain explicit. The shared provider fallback,
  all-fourteen-pack coexistence, historical resource and Japanese family
  tests pass in the first focused run. Append-only audit verifies every
  old record and unchanged metadata plus exactly fourteen byte-identical
  pack files (`append-audit-final.log`); the earlier audit's nonexistent
  `data/packs` target checks zero packs and is not pack acceptance.
- Full all-feature Rust passes 1,486 tests / zero failures / 29 ignored
  across 104 result entries (`rust-all.log`). Compilation and later native
  gates run serially with one build job under a user scope capped at
  MemoryHigh 2 GiB / MemoryMax 3 GiB / MemorySwapMax 0; no desktop-wide
  resource limits or unrelated processes are changed.
- Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 27.45s). Formatting, patch whitespace, Python syntax,
  shell syntax, 21 tensor checks, ten HTTP-fixture checks, six offline-pack
  shipping checks and 243 packaged audit links pass before native testing
  (`static-before-native.log`). Tensor evidence is added only to
  F16 / F17 / F18 / F19 / F67; all old cells, limits and maturity scores
  remain unchanged. Source fingerprint is refreshed, not a remote CI claim.
- The complete private-display GTK editor gate passes all three sequential
  mixed-language sessions: 51 / 45 / 45 workflows, 141 total (`gtk-all.log`).
  This covers all 135 fixed vocabulary samples plus three Chinese and two
  Japanese sentence-progress controls and the existing later-page selection.
  Every new transit sample is physically typed, with Word/Sentence labels,
  numeric adoption, undo, Space continuity and exact saved Word/Sentence commits.
  The original 240-second deadline per session, all existing case tuples,
  assertions and part-Counter completeness guard remain unchanged.
  Private artifacts: `/tmp/suzaku-app-qa.zcFNaC`, `.uMWaMz` and `.tp3wNF`.
  Portal idle-inhibition warnings remain in the receipts; they do not fail
  the gate or replace its independent key/focus/document observations.
- With all fourteen recommended packages enabled only in private QA data,
  the GTK pack gate passes 47 workflows: 42 fixed samples plus three
  Chinese and two Japanese sentence-progress controls (`gtk-packs.log`).
  Every new transit sample runs alongside the existing pack and built-in
  samples, with exact Word/Sentence adoption, undo, Space and saved commits.
  No catalog package or personal pack activation changes.
  Private artifacts: `/tmp/suzaku-app-qa.2BCp6o`.
- The focused private IBus HTTP fallback diagnostic passes 47 fixed samples
  under both HTTP-503 and socket-cancelling timeout: 94 scenarios
  (36 EN / 36 ZH / 22 JA; `native-fallback.log`). This observes immediate
  local Word/Sentence choices through Pending/Unavailable, numeric adoption,
  exact undo, Space continuation and one explicit commit. The unchanged
  500ms model timeout, two-second IPC, five-second wait and outer 120-second
  diagnostic deadline remain. It is explicitly not the complete native gate,
  real-model quality/latency or personal desktop/physical-device acceptance.
- Documentation keeps actual data counts, isolated test scope and unresolved
  language/model limits separate. Rebuilding/reinstalling is still necessary
  to use these additions in the desktop IME; no existing personal settings,
  input sources, package activation or installed host is changed.
- The final post-native static checks pass again (`static-final.log`),
  including the refreshed tensor digest and formatting/whitespace/syntax
  checks. ShellCheck is not installed: shell syntax is checked, but no
  ShellCheck result is claimed. Failed and diagnostic receipts remain intact.
- Receipts and exact pre-transit copies are retained in
  `/tmp/suzaku-vocabulary-transit.pPOba6`. Source remains 0.8.5;
  no release, commit, push or personal installation is performed.

### Unreleased shopping vocabulary 2026 10 11

- Add original shopping, price, size, availability, payment and return expressions:
  EN 12 contexts / 24 sentences, ZH 32 readings / 12 contexts / 24 sentences,
  JA 16 readings / 8 contexts / 16 sentences. Current totals are
  EN 6,139 indexed forms / 633 contexts / 1,230 sentences;
  ZH 2,752 readings / 627 contexts / 1,252 sentences;
  JA 282 readings / 142 contexts / 283 continuation records.
  English adds no indexed words; all prior records, flags, ordering and
  first-index ranks stay intact. The fourteen recommended pack files are
  byte-identical to HEAD. No decoder rule, model protocol, ranking quota
  or index capacity changes in this batch.
- Independent [English](../../../../tests/daily_english/daily_shopping_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_shopping_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_shopping_japanese.rs) tests run before the append:
  five historical/boundary checks pass and 19 missing-data checks fail
  (`shopping-red.log`). All three JSON files match their exact saved
  pre-shopping copies before and after that RED run. New tests cover
  Word/Sentence choices, full/specific partial readings, case and spacing,
  adoption and continued editing, literal preservation, one commit/undo,
  protected/control boundaries, long drafts and synthetic model failures.
  Japanese includes an empty reply mapped to NoCandidates as well as
  missing, unavailable, timeout and HTTP-503 errors.
- The first expanded focused run passes 51 checks and fails one new
  fixture assumption (`shopping-focused-first.log`): partial
  `wo'zai'bi'jiao'yi'xi` retains the old primary Sentence `我在比较以西`.
  The new Word `我再比较一下` and price continuation are on page one;
  the color continuation remains selectable on page two. A dedicated
  fixed regression proves all four spellings, the old default and three
  old first-page Word choices, exact later-page selection, single commit,
  undo and raw Literal. Complete readings still require both new sentences
  on page one; no prior assertion or candidate quota is relaxed.
- After correcting that new partial-reading assumption, all 25 new tests
  pass (`shopping-fixture-corrected.log`). Shared provider fallback,
  full historical resources, Japanese family-pack coexistence and all
  fourteen recommended packs also pass in the expanded focused run.
- The first complete all-feature Rust run passes 1,458 executions, fails
  one unchanged old Chinese choices test and retains 29 dedicated skips
  (`rust-all.log`, 101 result entries). Newly authored `这个打折吗` occupies
  the fourth Word slot for `zheg`, pushing the old standalone `这个` onto
  page two. `这个还有货吗` would take that same slot if only the discount
  reading were changed. Only the two new readings, texts and availability
  context/sentence heads are rephrased with the natural clothing-context
  equivalents `这件打折吗` and `这件还有货吗`. All previous corpus data,
  old first-page assertions, candidate quotas and decoding stay unchanged.
  Clippy does not run after this failed full gate.
- Before changing those new data entries, the revised fixed shopping
  expectations reproduce four expected absence failures, while the unchanged
  old choices regression still fails (`shopping-compat-revision-red.log`:
  ten passes / five failures). The shopping JSON remains exactly unchanged
  during that revision RED. This separates the compatibility correction
  from deleting or weakening an old expectation.
- With only those new authoring records corrected, all 25 shopping tests
  and all six unchanged old Chinese choices tests pass
  (`shopping-compat-green.log`, 31 passes / zero failures).
- The final complete all-feature Rust gate passes 1,459 executions with
  zero failures and the unchanged 29 dedicated skips across 101 result
  entries (`rust-all-final.log`). Strict all-feature/all-target Clippy
  passes without warnings in 23.47s (`clippy-final.log`). Compilation
  and native gates run serially with one build job in task-owned,
  memory-capped user scopes; no desktop-wide limits or unrelated processes
  are changed.
- The complete private GTK vocabulary gate passes all three sequential
  mixed-language sessions: 49 / 43 / 43 workflows, 135 total
  (`gtk-all.log`). This covers all 129 fixed samples, three Chinese and
  two Japanese progress controls and the unchanged physical page-two
  selection. Every sample checks labels, numeric adoption, exact undo,
  Space continuity and saved Word/Sentence commits. All six new shopping
  samples pass actual fixture key events. Original session and IPC
  deadlines remain unchanged; retained fixtures are
  `/tmp/suzaku-app-qa.6icHGx`, `/tmp/suzaku-app-qa.81xbeq` and
  `/tmp/suzaku-app-qa.E8OdAx`. This is not personal-desktop acceptance.
- With all fourteen packs exported, installed and enabled in private QA
  data, the GTK pack gate passes 41 workflows: 36 fixed samples plus
  three Chinese and two Japanese progress controls (`gtk-packs.log`).
  The companion displays the fixed new CJK Word previews; the old
  `junbichu` partial retains its separate Sentence preview contract.
  The fixture is retained at `/tmp/suzaku-app-qa.rrj4m2`; personal
  configuration and published-package installation are outside this gate.
- The controlled native fallback diagnostic passes all 41 fixed samples
  under both HTTP-503 and socket-cancelling timeout, 82 scenarios
  (`native-fallback.log`: 32 English / 32 Chinese / 18 Japanese).
  Local Word/Sentence choices remain usable through Pending/Unavailable;
  numeric adoption, exact undo, Space and explicit commits all survive.
  Japanese raw padded input is deliberately keyboard-selected before
  Return. This focused diagnostic does not certify the complete native
  IBus matrix, personal desktop or real-model quality. Deadlines and
  assertions are unchanged, with all failing source-test receipts retained.
- Formatting, whitespace and shell syntax pass alongside 21 tensor tests,
  ten controlled-model-fixture tests, six pack-shipping checks and 243
  packaged audit links (`static-final.log`). The tensor gains shopping
  test/evidence paths and the matching source digest, with maturity scores
  unchanged. ShellCheck remains unavailable; no ShellCheck pass is claimed.
- These finite presets do not inspect purchase history, query live prices
  or execute payments. They remain independent of model and host code.
  Current receipts and exact pre-shopping resources are retained in
  `/tmp/suzaku-vocabulary-shopping.baesr4`. The source stays at 0.8.5;
  personal installation, published packages, commits and remotes are unchanged.

### Unreleased time vocabulary 2026 10 11

- Append independent authored time, waiting and rescheduling fallback data:
  EN 12 contexts / 24 sentences with zero indexed-word growth;
  ZH 32 readings / 12 contexts / 24 sentences;
  JA 16 readings / 8 contexts / 16 sentences. Current totals are
  EN 6,139 indexed forms / 621 contexts / 1,206 sentences;
  ZH 2,720 readings / 615 contexts / 1,228 sentences;
  JA 266 readings / 134 contexts / 267 continuation records.
  All fourteen recommended pack files are byte-identical to HEAD.
  No decoder rules, model protocol, ranking quota or index capacity change.
- Fixed independent [English](../../../../tests/daily_english/daily_time_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_time_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_time_japanese.rs) expectations first run against
  unchanged data: each has two passing historical/boundary checks and six
  expected missing-data failures (six passes / 18 failures, `time-red.log`).
  Preserve every old layer, reading flag, context, sentence and item order,
  and every old English first-index rank. An independent duplicate audit
  finds that the draft `i'll be there in a few minutes.` already exists.
  Strengthen its new expectation to `i'll be there in a few minutes, please wait.`,
  reproduce its absence (`time-duplicate-revision-red.log`), then change
  only the new authored record; the old sentence remains intact.
- The first expanded focused run (`time-focused-green.log`) has 48 passes
  and four failures in new fixtures, not four production regressions.
  Two require unchanged English drafts ending in known `to` to be Literal;
  the existing classifier correctly labels complete known tokens as Word.
  Keep both Word/Sentence completions and exact raw submission/undo, with
  fixed existing `to`/`be` labels. Strengthen protected URL/file-wrapper
  negative examples with relevant authored tails and an ordinary-wrapper
  positive control instead of unrelated manufactured strings.
- The other new assumptions place both sentences on page one for ambiguous
  `ti'xing'wo'yi'xi` and `jikanta` / `じかんた`. Existing `以西` and `時間＋た`
  conversion paths occupy the primary Sentence slot; both new Word and first
  authored Sentence are on page one, while the second is still selectable
  on page two. Preserve the six-row page and old split/homophone choices.
  Dedicated fixed tests now prove both page positions, exact later-page
  selection, one commit/undo and raw preservation in all spelling variants.
  Complete readings still require both authored sentences on page one;
  no old first-page or later-page assertion is weakened.
- The first helper refactor fails compilation because its expected kind
  was not passed into the shared commit helper (`time-fixture-corrected.log`).
  Pass the expected kind explicitly; retain that failed receipt alongside
  the semantic failures. There is no resource-limit or timeout diagnosis.
- After these fixture corrections, all 26 new fixed tests pass
  (`time-fixture-helper-fixed.log`). Both complete/new partial choices and
  the explicit ambiguous later-page controls remain strict. The shared
  missing/failed/timeout/empty-provider and fourteen-pack checks already
  pass in the expanded focused run.
- The complete all-feature Rust gate passes 1,434 testcase executions with
  zero failures and the unchanged 29 dedicated skips across 98 result
  entries (`rust-all.log`). Strict all-feature/all-target Clippy passes
  without warnings in 27.00s (`clippy.log`). All compilation and native
  gates run serially with one build job in task-owned memory-capped scopes;
  no personal input service, keyboard setting or unrelated process is changed.
- The complete private GTK vocabulary gate passes all three sequential
  mixed-language parts: 47 / 41 / 41 workflows, 129 total (`gtk-all.log`).
  This includes all 123 fixed samples, three Chinese and two Japanese
  progress controls, and the existing physical later-page choice. Every
  sample checks labels, numeric adoption, exact undo, Space continuity
  and exact saved Word/Sentence commits. New `kon'ya` also passes actual
  fixture key events, not just pure Romaji conversion. Original session
  and IPC deadlines are unchanged; fixtures are retained at
  `/tmp/suzaku-app-qa.XmA6xs`, `/tmp/suzaku-app-qa.j6nZvi` and
  `/tmp/suzaku-app-qa.jOvS7v`.
- With all fourteen packs exported, installed and enabled only in private
  QA data, the GTK pack gate passes 35 workflows: 30 fixed samples plus
  three Chinese and two Japanese progress controls (`gtk-packs.log`).
  The independent companion displays the fixed new CJK Word previews;
  the old `junbichu` partial retains its separate Sentence preview contract.
  Its retained fixture is `/tmp/suzaku-app-qa.bybngr`; this is not a
  personal installation or a published-package acceptance result.
- The controlled native fallback diagnostic passes all 35 fixed samples
  under both HTTP-503 and socket-cancelling timeout, 70 scenarios
  (`native-fallback.log`). Local Word/Sentence choices remain usable and
  unchanged through Pending/Unavailable; numeric adoption, exact undo,
  Space and explicit commits all survive. Japanese raw padded text is
  explicitly selected with keyboard navigation before Return. This focused
  diagnostic does not certify the complete native IBus matrix, a personal
  desktop or real-model prediction quality.
- Final checks pass formatting, whitespace, shell syntax, 21 tensor tests,
  ten controlled-model-fixture tests, six unchanged pack-shipping checks and
  243 packaged audit links. The tensor test/evidence paths and source digest
  are synchronized without changing maturity scores. ShellCheck remains
  unavailable on this machine; no ShellCheck pass is claimed.
- Current receipts and exact pre-expansion JSON copies are in
  `/tmp/suzaku-vocabulary-time.6DjZvg`. Prior October 8 temporary receipts
  are no longer present as of this run; their development entries remain
  historical records, not currently inspectable log files.
  These presets do not access calendars or provide scheduled reminders.
  Source version, published 0.8.5 packages and the personal installation
  remain unchanged; embedded data still needs a rebuild/reinstall.

### Unreleased location vocabulary 2026 10 08

- Append location, directions and meeting expressions to independent JSON data.
  English adds five forms (`across`, `corner`, `corners`, `street`, `streets`),
  16 contexts and 32 sentences; Chinese adds 48 readings, 16 contexts and
  32 sentences; Japanese adds 24 readings, 12 contexts and 24 sentences.
  Totals: EN 6,139 indexed forms / 609 contexts / 1,182 sentences;
  ZH 2,688 readings / 603 contexts / 1,204 sentences;
  JA 250 readings / 126 contexts / 251 continuation records. All fourteen
  optional packs remain unchanged. This is authored input fallback, not
  location collection, navigation or general model-generated language quality.
- Fix independent [English](../../../../tests/daily_english/daily_location_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_location_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_location_japanese.rs) expectations before adding data.
  The baseline has six passing old-content/boundary checks and 23 expected
  missing-data failures (`location-red.log`). Appended data passes all 29
  new tests and the 29 previous courtesy tests (`location-and-courtesy-green.log`).
  Preserve all old item wording, reading flags, contexts, sentences and order;
  protect every previous English first-index rank and the original 6,144 cap.
  Prior courtesy shape checks use their fixed batch window, not a permanently
  frozen whole-catalog size; original content fingerprints and page requirements
  stay intact, with strict current totals checked separately.
- The original complete Rust run (`rust-all.log`) records 1,396 passes,
  three failures and 29 dedicated skips. New `下` exposes greedy splitting
  of `したい`/`したら` after recognized words, losing the old authored sentence;
  new `中央` exposes deeper splitting of the partial `準備中` reading, pushing
  its old second sentence off page one. Keep both new words and share a whole
  authored-tail check between conversion and completion. A first broad
  completion-depth return restores these failures but changes the old `kyouyu`
  later-page requirement (`japanese-fix-focused.log`); reject that approach.
  Instead filter only deeper completions that strictly extend an already
  completable Word, keeping other ambiguities and same-depth homophones.
  No score, page size, quota, timeout or old test assertion changes.
- The narrowed fix passes 82 focused testcase executions: the original
  conversion case, nine Japanese language units, seven coordination tests,
  all 58 location/courtesy tests and seven independent
  [Japanese completion-boundary tests](../../../../tests/japanese_completion_boundaries.rs)
  (`japanese-fix-narrow-focused.log`). Fixed variants cover Romaji, uppercase,
  Kana, adopted/written prefixes, positive `下`/`中央`, unknown/control boundaries
  and exact-once Word/Sentence/Literal submission with single undo. This only
  protects finite authored progress, not arbitrary Japanese conjugation.
- Its first full follow-up (`rust-all-japanese-fixed.log`) passes 1,404 tests
  but fails two old `準備gadeki` Word checks: stopping completion at the whole
  authored tail also blocks `が` progression and the genuine `できれば` completion.
  Stop only when an actual dictionary split would replace the authored tail;
  still advance particles and collect genuine longer partial readings. All
  64 affected fallback/language/new-boundary checks then pass
  (`japanese-fix-partial-completions.log`). An additional fixed consonant-probe
  test reproduces `完了shit` offering `完了下`
  (`japanese-consonant-probe-red.log`); apply the exact-tail protection to each
  matched vowel query too. Keep independent `shit` -> `下` completion valid.
  The boundary suite now has nine tests, including four `gadeki` variants.
  Authored-tail matching remains literal to the author's script; this does not
  promise arbitrary Katakana aliases or full-sentence phonetic/morphological inference.
- The full query-protection run (`rust-all-japanese-tail-final.log`) passes
  all old regressions and 1,407 tests, with one failure in the newly added
  standalone `shit` probe's page-one assumption: existing `失礼`/`質問` words
  and sentences retain priority, and `下` is correctly reachable at index 7.
  Correct only that new positive fixture to require a later-page Word and
  prove its exact selection, single commit and single undo. Keep all original
  first-page and unknown-tail assertions, and do not change production ranking.
- The corrected complete all-feature Rust gate passes 1,408 testcase
  executions with zero failures and the unchanged 29 dedicated skips across
  95 result entries (`rust-all-final.log`). All original failed receipts above
  are retained; no timeout, old expected word/page or source budget was relaxed.
- Strict all-feature/all-target Clippy passes without warnings in 22.39s.
  The first private GTK all run reaches 57 completed samples but exits 124 at
  the unchanged 240-second first-part deadline (`gtk-all.log`), before its
  remaining samples/progress/paging and before any pack or HTTP gate starts.
  No assertion traceback is recorded; the task scope reports a 608.7 MiB
  peak, not a confirmed OOM diagnosis. Retain its private fixture at
  `/tmp/suzaku-app-qa.05g3Ee`. Split exactly the same 117 fixed tuples into
  three 39-sample mixed-language parts instead of increasing deadlines:
  the first also runs three Chinese progress checks, two Japanese progress
  checks and one physical later-page check (45 / 39 / 39 = 123 workflows).
  A Counter guard checks whole-tuple coverage and each part must cover EN/ZH/JA;
  all three must pass before the launcher reports complete success.
- The first three-part run (`gtk-all-three-parts.log`) completes parts one
  and two (45 and 39 workflows), then rejects an overbroad new preview assertion
  on old partial `wo que ren yi xi`: default `我确认以西` is separate from the
  intended `我确认一下` Word at index 1 and its authored sentence at index 5.
  The historical bare-host contract requires these choices on page one, not
  that every partial reading's default preview is the completed Word. Move
  only the new preview check back inside the original panel/pack branch.
  Keep its old complete-word preview assertions, the new independently fixed
  `junbichu` preview, and every existing word/sentence label, adoption, undo,
  Space and exact saved-commit check. All three default parts run again after
  this fixture correction; original failure/fixtures stay retained.
- The corrected default private GTK gate completes all three parts and reports
  full success: 45 / 39 / 39 workflows, 123 total
  (`gtk-all-preview-scoped.log`). This includes the two physical adopted-word
  Japanese tails, the broad `junbichu` Word/second-sentence choice, old Chinese
  partial-reading choices, and original later-page selection/undo/commit.
  Its private fixtures are `/tmp/suzaku-app-qa.mrudiX`,
  `/tmp/suzaku-app-qa.mg3YeR` and `/tmp/suzaku-app-qa.SbUXAI`.
- With all fourteen packs exported, installed and enabled only in private
  QA data, the focused GTK pack gate passes 29 workflows: 24 fixed word/sentence
  samples plus three Chinese and two Japanese progress controls
  (`gtk-packs.log`, fixture `/tmp/suzaku-app-qa.8IwN06`). Complete CJK samples
  retain fixed Word-first companion previews; the broad `junbichu` sample
  independently expects the selected `準備ちゅ` Sentence preview, while its
  `準備中` Word and second authored sentence stay selectable on page one.
- The controlled native HTTP fallback diagnostic passes 29 samples under both
  HTTP-503 and socket-cancelling timeout, 58 scenarios (`native-fallback.log`).
  Immediate local choices remain identical through Pending/Unavailable;
  numeric adoption, undo, Space and exact commits survive both failures.
  Japanese padded Literal is still explicitly selected with real Tab/Up
  navigation before Return. This focused diagnostic does not certify the
  complete native IBus matrix, real-model quality or a personal installation.
- Final static checks pass formatting, whitespace, shell syntax, 21 tensor
  tests, ten controlled-model-fixture tests, six unchanged pack-shipping checks
  and 243 source-tree audit links. ShellCheck is unavailable on this machine;
  no ShellCheck pass is claimed. The tensor source digest/test/evidence links
  are synchronized without increasing maturity scores. Packaging, personal
  desktop input and live-model performance are not acceptance claims here.
- Original and follow-up logs are retained in
  `/tmp/suzaku-vocabulary-location.3CJEkT`. The model protocol, pack catalog,
  candidate capacity and English index budget are unchanged. Version 0.8.5,
  published packages and the personal installation remain unchanged.

### Unreleased courtesy vocabulary 2026 10 08

- Append project-authored thanks, apologies, polite requests and considerate
  responses to the independent JSON resources. English adds 16 contexts and
  32 sentences with zero indexed-word growth; Chinese adds 48 readings,
  16 contexts and 32 sentences; Japanese adds 24 readings, 12 contexts and
  24 sentences. Current totals: EN 6,134 indexed words / 593 contexts / 1,150
  sentences; ZH 2,640 readings / 587 contexts / 1,172 sentences; JA 226 readings /
  114 contexts / 227 continuation records. All fourteen optional packs stay unchanged.
- Fixed [English](../../../../tests/daily_english/daily_courtesy_english.rs),
  [Chinese](../../../../tests/daily_chinese/daily_courtesy_chinese.rs) and
  [Japanese](../../../../tests/daily_japanese/daily_courtesy_japanese.rs) expectations first reproduce the
  missing vocabulary against unchanged data: 1/7, 2/9 and 2/10 tests pass,
  respectively; 21 expected semantic failures remain in `courtesy-red.log`.
  Before appending data, add two English shape/old-priority checks and one
  Japanese broad-`ryou` paging check. All 29 new tests then pass. Full hashes
  retain the old 20 English layers, all earlier word ranks and every previous
  Chinese/Japanese reading, separator flag, context and sentence in order.
  Old need-help sentence priority and Japanese homophones remain protected;
  broad Japanese requests can expose the new choices on a later page.
- The complete all-feature Rust suite passes 1,370 testcase executions with
  zero failures and the original 29 dedicated skips across 91 result entries.
  The generic fallback matrix now includes six courtesy samples under missing,
  failed, timed-out, HTTP-503 and empty synthetic providers. These checks do
  not measure real-model language quality or latency.
- The complete private GTK vocabulary gate passes 114 workflows: 55 word/sentence
  samples plus three progress checks and one physical page-two check in part one,
  then 55 samples in part two. The six new EN/ZH/JA samples test actual editor
  contents, numeric adoption, exact undo, Space continuity and saved word/sentence
  submission. Both original mixed-language partitions run under the unchanged
  240-second per-session deadline; neither partition alone is the full gate.
- With all fourteen packs exported, installed and enabled only in private QA
  data, the focused GTK pack gate passes 20 workflows, including the same six
  new courtesy samples. The controlled native HTTP fallback diagnostic passes
  all 22 samples under both HTTP-503 and socket-cancelling timeout: 44 scenarios.
  It retains Pending/Unavailable local choices, adoption, undo and exact commits;
  the focused mode does not replace or certify the complete native IBus gate.
  Its first attempt passes 40 EN/ZH scenarios then fails a new Japanese
  literal-padding assumption (`native-fallback.log`). Japanese consumes reading
  separators for conversion but retains the padded raw choice. Fix only that
  new fixture path to explicitly navigate to the local Literal before Return,
  preserving the exact bytes, original EN/ZH assertions and all deadlines;
  the corrected run is `native-fallback-literal-selection.log`.
- Strict all-feature/all-target Clippy passes without warnings (22.36s), as do
  formatting, whitespace checks, 21 tensor tests, 10 controlled-model-fixture
  tests and six unchanged pack-shipping checks. Source-tree validation resolves
  243 audit links; this is not built-package or installation acceptance.
  Update the dirty tensor snapshot's base HEAD/date, source digest and courtesy
  test/evidence links while leaving every maturity score unchanged.
- Validation logs, including the original failed baseline, are retained in
  `/tmp/suzaku-vocabulary-courtesy.sCLhqP`; GTK fixtures are
  `/tmp/suzaku-app-qa.PjTyC1`, `/tmp/suzaku-app-qa.ogxZ0A` and
  `/tmp/suzaku-app-qa.aOTot5`.
  The model protocol, decoders, rankings, candidate capacity and 6,144 English
  index budget are unchanged. This is unreleased source data: version 0.8.5,
  published packages and the personal installation remain unchanged.

### 0.8.5 release preparation (2026-10-08)

- Collect the native long-candidate display fixes into a patch release. Only
  English/Chinese full-text labels with a verified shared prefix use bounded
  previews; the renderer measures the actual numbered card before shortening
  that prefix further. Full candidate text, frame state, absolute paging indices,
  adoption and exact-once submission remain unchanged. Short/custom labels,
  Japanese and uncertain Unicode boundaries retain their previous display.
- Keep the changing suffix visible and protect the final printable ASCII token,
  including one directly following Han text. This is conservative display logic,
  not general Unicode word segmentation or a replacement for the model protocol.
  Vocabulary data, dependency versions and candidate ranking are unchanged.
- Development checks pass 105 Rust testcase executions: 21 candidate-mix units,
  27 GPU units, 54 long-draft/language regressions and three private native UI
  cases. The candidate action case contains a 252-scenario pure-layout matrix
  across widths, font sizes, layouts and pages; these are not 252 additional
  Rust tests or acceptance on every physical desktop/font. Strict all-target
  Clippy and formatting pass. Logs and both original failed attempts remain in
  `/tmp/suzaku-native-responsive-qa.fI6gsp`; no personal input session is used.
- Synchronize the Rust root package/lock entry, two macOS plist versions,
  Android version name and current guides to 0.8.5; platform build number is 35.
  Keep historical 0.8.4 notes and dependency lock entries unchanged. Require
  fresh all-feature regression checks and the exact committed source's full CI,
  Ubuntu 24.04 package-content and clean-container installation gates before
  attaching the four Linux Release assets. The deferred upstream IBus daemon
  abort and unqualified platforms are not declared fixed by this release.
- After the version update, the full all-feature suite passes 1,341 testcase
  executions with zero failures and 29 dedicated skips across 88 result entries;
  strict all-target Clippy passes (22.82s). Formatting, version/build consistency,
  all unchanged dependency entries, 21 tensor checks and 81 Python fixture checks
  pass. The 242 audit links here are source-tree checks, not package acceptance.
  Pinned Gitleaks 8.30.1 finds no leaks in staged changes or existing 126-commit
  history. Release logs are in `/tmp/suzaku-release-0.8.5.GOJlIn`; local native
  development receipts above do not substitute for the committed source's CI.

### 0.8.4 release preparation (2026-10-07)

- Collect the preceding 2026-10-07 input-reliability, local-candidate and
  everyday/family fallback work into the next patch version. Historical
  `Unreleased` section titles below describe the development stage when those
  checks were run; old results and failed attempts are not rewritten.
- Synchronize the Rust root package/lock entry, two macOS plist versions,
  Android version name and current guides to 0.8.4; platform build number is 34.
  No other locked dependency version changes. The declared winit 0.30.13 path
  patch, complete upstream source, license and Suzaku provenance notice must be
  included in the source commit and package notices.
- Latest development validation before this metadata update: 1,335 Rust tests
  pass, 29 explicit/fixture entries stay outside the default gate, strict
  Clippy passes; complete private GTK vocabulary 108 and all-fourteen-pack
  focused GTK 14 workflows pass. These are not a post-version exact-commit CI
  result, full native matrix, real-model or personal-desktop acceptance.
- New release checks/logs use `/tmp/suzaku-release-0.8.4.BfFnx1`.
  After synchronizing metadata, all-feature Rust again passes 1,335 tests with
  zero failures/29 dedicated skips (`rust-all.log`, 272.47s); strict all-target
  Clippy passes (`clippy.log`, 21.65s). Formatting, version/build/dependency
  consistency, unique-key CI YAML, changed-script syntax, 21 tensor checks,
  nine GTK event-observer, 28 private-trace, one probe-teardown, ten controlled
  model-fixture and six shipping-manifest checks pass. The 242 audit links
  checked here are source-tree references, not packaged-artifact acceptance.
  Pinned Gitleaks 8.30.1 reports no leaks in staged source or existing 125-commit
  Git history. Local ShellCheck is unavailable; its required CI step remains.
  Main-branch CI and clean Ubuntu 24.04 package-content/container acceptance
  must pass on the exact source commit before Release assets are published.
  A pushed source tag alone does not complete the 0.8.0+ binary-release gate;
  there is no automatic tag-triggered Release workflow. The old 0.8.3 tag/CI
  failure and deferred upstream daemon abort remain unchanged.

### Unreleased — Everyday clarification and confirmation fallback (2026-10-07)

- Append authored independent data only: English `daily_clarification` adds
  16 contexts/32 sentences using existing indexed forms (`words=[]`), keeping
  6,134 words within the unchanged 6,144 builtin budget. It now has 20 layers/
  577 contexts/1,118 sentences. Chinese adds 48 readings/16 contexts/32 sentences,
  now 2,592/571/1,140; Japanese adds 24 readings/12 contexts/24 sentences, now
  202/102/203. Language algorithms, model protocol, candidate budgets and the
  fourteen-pack catalog are unchanged. These are finite authored fallback
  examples, not general prediction or Japanese morphological analysis.
- Before adding data, freeze new independent expectations and reproduce gaps:
  English 1/7 pass, cargo exit 101 in 1.95s; Chinese 2/8, exit 101 in 0.71s;
  Japanese 2/9, exit 101 in 1.40s. Passing cases preserve prior complete content
  fingerprints and literal/unknown input boundaries. `english-red.log`,
  `chinese-red.log` and `japanese-red.log` are retained under
  `/tmp/suzaku-vocabulary-clarification.i1ML24`.
- New guards freeze all old 19 English word-layer priorities and their 6,134
  first indexing positions, 561 contexts/1,086 sentences; all 2,544 Chinese
  readings/555 contexts and all 178 Japanese readings/90 contexts including
  kinds, separator flags, complete wording and order. Earlier snapshots remain.
  Current resource totals and the optional Japanese pack's builtin count
  expectations are updated; the latter still proves an absent registry doesn't
  install or activate family data.
- First data-green attempt stops at Chinese 7/8 (`targeted-green.log`,
  exit 101, 18.49s): adopted `我理解的是` + unfinished `zheg` emits the intended
  sentence at index 6, after valid older `这个词` choices. The adjacent run stops
  at English 6/7 (`adjacent-green.log`, exit 101, 2.25s): byte-exact original
  `…let me say it an` is classified Word because `an` is an existing whole word,
  not Literal. A further adjacent run passes Japanese 9/9 and all family EN/ZH
  cases, then reports the Japanese optional-pack test's stale builtin count
  178 versus 202 (`japanese-and-adjacent.log`, exit 101, 9.40s). All originals
  are preserved, not erased or presented as product fixes.
- Source/preview diagnostics distinguish test premises from defects. Chinese
  longest-context lookup applies separately to each bounded decoder result:
  the primary `这个词` branch does not match the new sentence, while another
  `这个意思` branch does. In a private 144-preview diagnostic, the 96 empty/long
  prefix + six-spacing + four-partial-spelling cases actually used by the test
  retain targets at index 6 (`我理解的是…`, pool 10) or 5 (`我确认一下…`, pool 7).
  The additional short mixed prefix with unknown `café` only retains literal
  input; it is a separate existing mixed-input limitation, not qualified here.
- Keep every original input/candidate text and old first-page expectation.
  For the ambiguous new `zheg` continuation explicitly freeze all six older
  first-page entries, the pool size 10 and exact second-page target at index 6,
  then still require Local, original spacing, exact-once submission and one undo.
  All full tails and other first-page cases stay strict. For English retain all
  sixteen original long `an` inputs with strict Word classification and add
  sixteen `anoth` inputs with strict Literal classification/byte-exact commit.
  No ranking, budget, timeout or production behavior is changed to force green.
- The resulting targeted run passes 73 tests across ten outer suites with one
  subprocess-only English family helper ignored externally but invoked by its
  parent tests (`targeted-final.log`, 31.29s). It includes all three new suites,
  all three family suites, resource snapshots, input/pack boundaries, all-pack
  quality and the nineteen CLI/SDK/registry integration tests. Typed provider
  errors are synthetic, not real network or live-model acceptance.
- The first full Rust run stops at two stale language-unit count assertions:
  Chinese 2,544 versus actual 2,592, English 561 versus actual 577 contexts;
  522 library tests pass, two fail, two are dedicated ignored entries
  (`rust-full.log`, cargo exit 101, 92.83s including compilation). Update only
  current totals (also English sentences 1,086 to 1,118); retain the exhaustive
  unique/reachable/padding loops and every historical hash. These are test-count
  maintenance, not relaxed limits or claimed language-algorithm fixes.
- The next full Rust run exposes an actual old first-page regression
  (`rust-full-final.log`, exit 101, 116.25s): new `这个怎么理解` is the fourth
  prefix completion for unfinished `zheg`, moving old Word `这个` to index 6.
  Keep the old `daily_choices_chinese` test unchanged. Replace only this
  unreleased new reading with independent `如何理解这句话`
  (`ru'he'li'jie'zhe'ju'hua`) and its fixed new-test expectation; all 2,544 old
  readings, 48-entry addition count, ranking and decoder limits are preserved.
  The new clarification-adoption page-two contract is separate from the old
  standalone demonstrative's first-page requirement; neither is relaxed.
  All twelve focused Chinese suites pass 75/75 after that data-only correction
  (`chinese-prefix-fixed.log`, 24.63s), including old daily, choices, social,
  needs, objects, coordination, follow-up, leisure and reading/progress guards.
- The all-feature Rust suite on the corrected data passes 1,335 tests across
  88 outer entries, with 29 dedicated/explicit gates ignored by the default
  invocation (`rust-full-fixed.log`, 255.88s). They are not claimed as executed
  native/live/device gates; the English family child-only helper is invoked
  explicitly by its parent integration tests. Earlier failed logs stay intact.
  Strict all-feature/all-target Clippy passes with warnings denied
  (`clippy.log`, 21.18s). Formatting, resource/fixture syntax, the six shipping
  manifest checks and 21 tensor-checker tests pass; the current implementation
  digest is refreshed without changing maturity scores or historical evidence.
- Correct the unreleased Chinese family wording from clothes `留一份` to
  `留一套`: fixed wording test first fails (`family-wording-red.log`, exit 101,
  1.48s), then both Chinese/Japanese family suites pass 9/9
  (`family-refinement-green.log`, 16.53s). Japanese family homophone priority is
  now checked for `sentaku`, `SENTAKU` and `せんたく`, preserving old `選択`
  choices and explicit `洗濯` selection. Original eleven shipped packs stay
  byte-identical; package sizes/units and manifest versions stay unchanged.
- Add six EN/ZH/JA word/sentence examples plus one physical page-two Chinese
  selection to the complete private GTK vocabulary gate: 104 examples, three
  older sentence-progress controls and one paging workflow (56 + 52 = 108).
  The focused `clarification` scope is six + three + one = ten, not the full
  gate. Paging must keep the raw draft and pool unchanged, numeric selection
  adopts without committing, Backspace restores exact unfinished spelling and
  Enter saves the exact intended sentence. The six examples also enter the
  existing synthetic missing/failed/timed-out/HTTP503/empty-provider matrix.
- The corrected builtin data passes the complete isolated Xvfb/GTK/IBus
  vocabulary gate: part-1 56 plus part-2 52 = 108 workflows, including the new
  page-two raw-draft/selection/undo/exact-save check (`gtk-full.log`, 404.70s).
  The native test keys are XTest-generated inside the fixture, not a human's physical
  keyboard or the personal desktop. Both partitions retain the existing
  240-second session deadline and use independent private configuration.
- The original separate pack-focused GTK scope passes eleven
  word/sentence examples plus three original Chinese progress controls = 14
  workflows (`gtk-packs.log`, 59.13s). Final log/source inspection shows its old
  setup only installed eleven selected packs, omitting EN/ZH outdoors and JA
  rail; do not confuse fourteen workflows with fourteen enabled packages.
  Extend only the fixture setup to explicitly export/install/assert all fourteen
  recommended packs in catalog order, retaining every word/sentence check and
  deadline. The expanded all-fourteen setup then passes all fourteen workflows
  (`gtk-all-packs.log`, 61.42s); its log independently confirms fourteen loaded
  recommended packages. The original eleven-selected-pack run is retained.
  This is not another complete builtin gate or a Release-package/
  personal-installation test. All expensive jobs were
  serial/offline under the task-owned 2G-high/4G-max/no-swap scope.
- Version remains 0.8.3; no personal installation, commit, push, Release package,
  live-model or physical-keyboard qualification is performed. Builtin additions
  require rebuilding/reinstalling before the personal desktop sees them;
  optional collections still require explicit install and host/panel restart.
- Follow-up coverage, not confirmed defects: independently enumerate very
  broad Chinese `ne`, `mingba`, `quere`, `bir`, `wozhida`, `nideyisish`,
  `zhejuhu` and `jieshi`, and Japanese `kan`/`かん`, `saika`/`さいか` in
  short/long drafts with all recommended packs active. Current complete Rust
  checks do not imply exhaustive reachability for every prefix; `jun`/`じゅん`
  already has fixed old-order/new-reachability coverage. Unknown short mixed
  prefixes and full Japanese morphology remain outside this batch's claims.

### Unreleased — Optional EN/ZH/JA family and home collections (2026-10-07)

- Append three model-independent v1 data packs with `family` / `home` topics:
  English 60 explicit forms/16 contexts/32 sentences, Chinese 36 readings/
  16 contexts/32 sentences, Japanese 24 readings/12 contexts/24 sentences.
  These are 88 authored short sentences, not personal family data or downloaded
  material. English contributes 26 new indexed forms against builtins, including
  sentence projections; explicit package entries are not unique net additions.
- Extend the optional catalog from eleven to fourteen. Preserve the original
  eleven raw files and catalog prefix with a fixed regression fingerprint.
  Builtin EN 6,134/561/1,086, ZH 2,544/555/1,108 and JA 178/90/179 are unchanged;
  English's 6,144 builtin budget, decoder/rank rules and model protocol stay
  unchanged. Japanese `sentaku` retains old `選択` ahead of appended `洗濯`.
  The new packs occupy 393/84/60 extension units and 12,692 bytes total,
  within existing limits; all fourteen packages can coexist.
- Before adding JSON/catalog entries, fixed independent tests reproduce missing
  optional collections: English 0/3 pass with one child helper ignored (1.37s),
  Chinese 0/7 (0.93s), Japanese 0/2 (0.98s), each cargo exit 101.
  Preserve `family_pack_english-red.log`, `family_pack_chinese-red.log` and
  `family_pack_japanese-red.log` under `/tmp/suzaku-family-packs.vFIsQu`.
  Expectations remain fixed; formatting changes no candidate expectations.
- First targeted green passes 49 tests across seven outer suites with
  one explicit child entry ignored by the outer runner (`targeted-green.log`,
  36.75s). Two English parent tests invoke that helper in fresh isolated
  processes. Family suites cover all authored words/sentences, spelling variants,
  partial readings, adoption/undo, editable Space and exact-once commits,
  synthetic typed model errors and absent/disabled/frozen startup snapshots.
  Earlier all-pack quality scenarios pass with all fourteen packs active.
- Fresh CLI tests filter each family language without installing on browse,
  export/install all fourteen into private data and independently disable each
  family package without affecting the other two. The package and package-smoke
  lists include the three new files. Six static shipping-list tests reject
  missing, duplicate or unknown entries; this is not artifact construction,
  Ubuntu ABI validation, clean-container installation or a new Release.
- Extend the private native pack gate from eleven to fourteen representative
  EN/ZH/JA workflows. The private GTK `packs` scope explicitly exports/installs
  eleven selected study/cooking/travel/work/family packs before host and panel
  startup, then exercises eleven examples plus three older sentence-progress
  controls. Japanese companion expectations use the existing selected-conversion
  snapshot contract, while the host must retain exact Romaji; previous EN/ZH
  assertions and all timeouts stay unchanged. This focused scope does not
  replace the unchanged complete builtin 101-workflow gate recorded below.
- Full all-feature Rust passes 1,311 tests across 85 result suites, zero
  failures (`rust-full.log`, 247.92s including compilation). The 29 outer-runner
  ignored entries are the usual 28 dedicated gates plus the English snapshot
  child explicitly exercised by its parent tests, not a skipped family workflow.
- All-feature/all-target Clippy with `-D warnings` passes (`clippy.log`,
  25.99s). Default and inline-preedit private IBus pack scopes each pass all
  fourteen workflows (`native-packs-default.log`, 3.86s;
  `native-packs-inline.log`, 3.09s). Both retain the 120-second bound, deliberately
  skip an independently damaged registry record, load all fourteen valid packs
  and keep the startup snapshot after later registry corruption.
- Real GTK editor and live companion pack scope passes eleven authored
  EN/ZH/JA pack examples plus three older sentence-progress controls, all
  fourteen workflows (`gtk-packs.log`, 61.55s). It exports/installs into its
  own private data, keeps editor focus, checks system-font draft rendering,
  numeric word/sentence adoption and exact spelling undo, editable Space,
  saved exact word/sentence commits and Japanese `掃除が…` continuation.
  No assertion or deadline is relaxed and no failing native run is retried.
  This is focused pack qualification, not a rerun of the complete builtin
  101-workflow, full C/IBus/UI, live-model or personal-desktop gates.
- Format/diff, Python/shell syntax, six shipping-list checks, source digest
  and all 21 tensor tests pass. Expensive jobs run serially with one build job
  in a task-owned 2GiB-high/4GiB-max/no-swap user scope. Parallel review confirms
  no data/metadata conflicts in the combined catalog; scores are unchanged.
- Version remains 0.8.3; these are opt-in collections, not automatically loaded
  into the personal desktop. No personal installation, commit, push, release
  package, live-provider or physical-keyboard acceptance is performed.

### Unreleased — Leisure, hobbies and weekend fallback (2026-10-07)

- Append authored model-independent data only: English `daily_leisure` adds
  16 contexts/32 sentences and five indexed forms (`listening`, `movie`,
  `podcasts`, `walks`, `watched`), reaching 6,134/561/1,086 within the unchanged
  6,144 index budget. Chinese adds 48 readings/16 contexts/32 sentences, now
  2,544/555/1,108; Japanese adds 24 readings/12 contexts/24 sentences, now
  178/90/179. Language algorithms, model protocols and candidate budgets stay
  unchanged. No downloaded corpus or personal-input data is used.
- Fixed independent tests reproduce the gaps before editing data: English
  0/5 pass (12.15s including compilation), Chinese 0/5 (0.81s), Japanese 1/7
  (0.67s). Each exits 101; `english-red.log`, `chinese-red.log` and
  `japanese-red.log` are retained under `/tmp/suzaku-vocabulary-leisure.nsejEZ`.
  The Japanese passing negative case preserves unknown text and line boundaries.
- Freeze all 18 previous English layers/ranks, 545 collocations/1,054 sentences,
  all 2,496 Chinese readings/539 contexts and all 154 Japanese readings/78 contexts.
  Retain every older snapshot. New tests keep literal spelling, word/sentence
  kinds, case/separators, long EN/ZH prefixes, explicit adoption, continued
  editable Space and exact-once submission/undo. Ambiguous Japanese prefixes
  explicitly retain old choices and later-page selection instead of requiring
  all matches on page one or changing their order.
- Add six mixed-language GTK/IBus workflows to the complete vocabulary gate:
  98 word/sentence workflows plus three older sentence-progress controls in two
  original bounded sessions (52 + 49 = 101). The `leisure` scope is only the six
  new workflows plus three controls. Synthetic NoLocalModel/Unavailable/Timeout/
  HTTP 503/empty-provider coverage includes all six new expressions.
- The first targeted green run passes all 60 assertions across seven suites:
  Chinese 5, English 5, Japanese 7, typed fallback 10, resource snapshots 15,
  all-pack quality 1 and pack/SDK integration 17 (`targeted-green.log`, 75.03s
  including compilation). Test expectations did not change after the red runs.
  The synthetic failure matrix preserves immediate Local candidates and exact
  adoption/commit after errors; all eleven recommended packs still coexist.
- Full all-feature Rust passes 1,297 assertions across 82 result suites with
  zero failures and the usual 28 ignored dedicated gates (`rust-full.log`,
  238.33s including compilation). All-feature/all-target Clippy with
  `-D warnings` passes (`clippy.log`, 23.32s).
- Complete private GTK/IBus vocabulary qualification passes all 101 workflows:
  part-1 passes 49 vocabulary examples plus three sentence-progress controls,
  part-2 passes 49 vocabulary examples (`gtk-full.log`, 389.75s including fresh
  binary compilation). Both mixed-language sessions retain their original
  240-second deadlines. All six new representative cases pass word/sentence
  labels, numeric adoption, exact spelling restoration, editable Space and
  saved word/sentence commits; Japanese `料理が…` also retains its sentence
  through adoption and particle continuation. This is the complete vocabulary
  gate, not every new authored phrase typed natively, a full C/IBus/UI gate,
  live-provider acceptance or human-keyboard testing.
- Format, diff/Python syntax, source digest and all 21 tensor tests pass.
  Expensive jobs are serial with one build job and a task-owned
  2GiB-high/4GiB-max/no-swap scope.
  Version remains 0.8.3; no personal installation, commit, push, release package,
  live-model/physical-keyboard qualification or maturity increase is made.

### Unreleased — Daily followup and Japanese coordination fallback (2026-10-07)

- Append only authored independent vocabulary data: English `daily_followup`
  has 24 contexts/48 sentences and only two new indexed forms (`having`, `stuck`),
  taking the built-in index to 6,129, still below the unchanged 6,144 budget.
  Chinese adds 64 readings/24 contexts/48 sentences, now 2,496/539/1,076;
  Japanese adds 32 readings/16 contexts/32 sentences, now 154/78/155.
  Decoder behavior, model protocol, candidate budgets and optional packs are
  unchanged. These are finite fallback examples, not a general language corpus.
- Before touching production data, fixed new tests confirm missing candidates:
  English 0/5 pass (11.97s including compilation), Chinese 0/5 (0.78s), Japanese
  1/6 (0.63s). Logs are `daily_followup_english-red.log`,
  `daily_followup_chinese-red.log`, and `daily_coordination_japanese-red.log`
  under `/tmp/suzaku-vocabulary-followup.9VPlRn`; each exits 101. Literal and
  unknown/boundary behavior is retained, not replaced by optimistic suggestions.
- Freeze all 17 old English word layers and their exact rank fingerprint,
  all 521 collocations/1,006 sentences, all 2,432 Chinese readings/515 contexts,
  and all 122 Japanese readings/62 contexts before appending. Earlier snapshots
  remain unchanged. Current count assertions are updated alongside actual
  authored input/commit regressions, not used as a substitute for them.
- The initial green attempt stops at two new Japanese tests, 4/6 pass,
  exit 101 in 14.95s including compilation (`targeted-green.log`). A separate
  diagnostic retains exact seeds and full candidates (`japanese-ranking-diagnostic.log`,
  exit 101, 0.96s): `kyouyu` has the second `共有` sentence at index 7 because
  `今日ゆ` and old-word tails compete; Kana `てん` keeps old `天気`, then `転送`,
  with `添付` at index 6. Both targets exist in a nine-entry candidate pool.
  This is an overstrong new-test first-page premise, not missing dictionary
  data or a corrected decoder defect. The tests retain every input and add a
  seventh strict ambiguous-prefix case: older priorities remain, later-page
  choices can be adopted/restored and committed/undone exactly once. All full
  readings and other specific partials still require first-page candidates.
  No production ordering, capacity, deadline or older regression is weakened.
- Independent bilingual/model-fallback/package checks pass all six result
  suites (52 assertions, `bilingual-packs-green.log`, 57.24s). The typed
  NoLocalModel/Unavailable/Timeout/503/empty-provider matrix includes both new
  English and Chinese expressions and Japanese `返信`/`準備中`; immediate local
  candidates remain identical through failure. These errors are synthetic,
  not live provider latency or model-quality acceptance. All eleven recommended
  packs coexist with the new built-ins; no pack content or registry was changed.
- The real GTK vocabulary harness now includes six fixed new mixed-language
  word/sentence cases in the default full scope (95 workflows in two original
  bounded sessions). Its explicit `followup` diagnostic runs those six plus
  three existing sentence-progress controls; passing that nine-workflow scope
  alone does not qualify the complete 95-workflow gate. Version remains 0.8.3; no personal
  install, restart, commit, push, release artifact or maturity increase is made.
- Final Japanese contract/resource qualification passes all 21 assertions
  (`japanese-contract-green.log`, 1.51s). All-feature Rust then passes 1,278
  assertions with zero failures across 79 result suites, retaining the usual
  28 ignored dedicated gates (`rust-full.log`, 249.71s including compilation).
  All-feature/all-target Clippy with `-D warnings` passes (`clippy.log`, 26.38s).
  The actual GTK/IBus `followup` scope passes all nine workflows with exact
  saved word/sentence commits, adoption, Backspace undo and Space continuity
  (`gtk-followup.log`, 34.41s including fresh binary compilation). These logs
  share the audit directory above. Full 95-workflow GTK and full native C/IBus
  gates were not rerun, and private XTest is not human-keyboard acceptance.
  Builds and native jobs were serial with one build job under a task-owned
  2GiB-high/4GiB-max/no-swap user scope; no OOM is inferred from earlier failures.
  Format, diff/Python syntax, source digest and all 21 tensor tests pass;
  architectural maturity scores remain unchanged.

### Unreleased — Event-time X11 clicks and presented-layout safety (2026-10-07)

- The independent owned-Xvfb regression reproduces the general stationary
  pointer bug without restoring the earlier semantic waiting-layout trigger:
  root point `[243,269]` initially clicks `z` at local `[167,186]`. Moving the
  owned GTK input/caret moves the real panel; both the rendered frame and the
  X server then identify `w` at local `[163,126]`, but the old binary appends
  another `z` (`qzxvzz`, not `qzxvzw`). The first button-only post-move tap fails
  exact-text validation, exit 1 in 10.99s. Original log:
  `/tmp/suzaku-pointer-audit.cK6oKR/pointer-red.log`; retained synthetic files:
  `/tmp/suzaku-app-qa.OBHCVX`. No desktop pointer, keymap or service was changed.
- Upstream winit 0.30.13's XI2 button conversion discards event coordinates,
  whereas its motion conversion de-duplicates cached local coordinates. Real
  ConfigureNotify on the no-WM fixture also does not emit the public Moved
  callback. Moved-only rebasing cannot cover this case. A later QueryPointer
  snapshot can belong to another queued click, so the fix does not poll the
  pointer or create an extra connection/worker. The fixed local dependency
  passes coordinates from the same XI2 button event before each MouseInput,
  with the original touch-emulation filter and wheel-only mapping retained.
  The full 3.2MiB upstream crate and its Apache-2.0 license are retained;
  `vendor/winit/NOTICE-SUZAKU.md` describes provenance, changes and removal.
- Two exploratory dependency-test invocations stop before compiling/running
  any assertions: without enabled GPU the dependency is not selected, and
  dependency-only feature selection is disallowed outside a workspace (both
  exit 101, `vendor-unit.log` / `vendor-unit-features.log`). The exact pure
  dispatcher helper is therefore shared with a root integration-test module,
  rather than adding a new workspace, test-only dependency graph or download.
- The new actual-window checks also exercise a real resize and button-only
  second tap, and queue clicks at two different positions before dispatch.
  Planning reads real old/new rendered geometry; it does not retry failed
  input, inject fake Configure events or extend the fixture deadline.
- The first shared-helper run passes four exact-module tests (18.42s including
  compilation). Focused actual-window default/synchronous runs both pass all
  three checks (9.25/7.20s), including `qzxvzw` → `qzxvzww` after the original
  move and two exact `d` inputs after resize, with ordered queued `q` → `qp`.
  These runs used the first CursorMoved-based patch, not the final separated
  button-position event. Review then identified a queued manual-drag risk:
  treating button coordinates as motion could advance the drag on release.
  The actual queued-motion/release regression confirms this: from `[76,83]`
  one motion of `[12,18]` ends at `[100,119]` (twice the displacement), not
  `[88,101]`. `drag-red.log` exits 1 in 11.09s; synthetic files are retained
  at `/tmp/suzaku-app-qa.YZ261x`. The complete native draft frame is unchanged,
  so the assertion measures movement rather than input-context replacement.
  The final adapter instead reports button positions without pretending they
  are a physical motion sample; that changed snapshot requires its own gates.
- The separated button-position adapter's focused gates pass all four actual
  stationary/queued-click/drag checks in both default and synchronous transport
  (`pointer-default-final.log`, 9.21s; `pointer-sync-final.log`, 7.39s). The drag
  ends at `[88,101]` exactly once, with focus, GTK insertions and the complete
  native draft frame unchanged. These are owned-Xvfb source-build results,
  not personal-desktop, multi-monitor, native Wayland or package acceptance.
- Initial UI runs also preserve failures rather than qualify a partial pass:
  `ui-first.log` (exit 101, 13.77s) expects `hela` but correctly inserts `ahel`
  because the new fixture left its caret at zero. The test now explicitly moves
  its caret to the end, retaining exact `a`/`aa`/`aab` assertions.
  `ui-complete.log` (exit 101, 19.18s) passes the window/drag gate, then rejects
  the old hidden-panel fixture's unpresented measured layout. Pointer fixtures
  now read back and actually present their owned viewport before testing a
  gesture; they do not bypass the guard, replay a press or alter ACK assertions.
  None of the later full Rust/Clippy/application pipeline stages ran after
  that stop, and neither UI run is counted as a complete pass.
- The next UI stop (`ui-final.log`, exit 101, 22.73s) reveals a genuine
  completion-release regression, not just a fabricated-frame fixture: after
  an identical candidate refresh, a held `hello` completion is lost (`hel`
  remains). With the click fixture changed to actual rendering, the independent
  confirmation still fails identically (`ui-identical-red.log`, exit 101,
  26.20s). The guard now keeps a narrow permission for that already-acquired
  completion release only, comparing its full edit, seed, language, original
  presented rectangle, geometry and truncation. It does not keep a whole stale
  scene or authorize a new unpresented press; candidate replacement, canceled
  gestures and changed geometry still fail closed. Later pipeline stages did
  not run after either failing UI stop.
- A subsequent qualification attempt compiles the production binaries in 4.58s,
  then stops before UI execution because the newly added resize fixture omitted
  the `PhysicalSize` import (`ui-qualified.log`, exit 101, 2.05s). It now uses
  the fully qualified type; this compile failure is retained and is not counted
  as a UI result. The candidate fixture also checks duplicate release and twelve
  mouse/touch boundaries without rendering between refresh and release.
- After those fixes the complete UI/launch gate passes all 18 required opt-in
  entries (`ui-release-guards.log`, 104.62s). Identical-refresh completion and
  duplicate release pass, as do the twelve negative boundaries and actual
  rendered-window fold/scale/orb/drag checks. This is the original gate with
  its deadlines and semantic assertions retained, not a selected subset.
- Full all-feature Rust qualification then passes 1,259 assertions, zero
  failures, across 76 result suites (28 dedicated tests remain normally ignored;
  `rust-qualified.log`, 228.80s including compilation). All five tests sharing
  the exact final production button-position helper execute and pass; this does
  not substitute for upstream's complete crate suite or another platform gate.
- The same snapshot's all-target Clippy gate is warning-free (21.94s), and
  actual GTK3 input/presentation passes all 24 workflows in both default and
  synchronous modes (21.64/21.79s). The subsequent default native-candidate gate
  stops at page-arrow readiness, exit 1 in 9.02s; none of the later layout gates
  ran in that pipeline. This failure is not attributed to an OOM or weakened.
- Read-only event diagnostics isolate a fixture transition, not a bad click
  coordinate: revision 6/page 0 first presents at 900×231, then requests its
  fitted 900×278. Resize is processed before the queued click and before redraw,
  so both presented-scene caches and the acquired press are absent; the product
  correctly rejects the unpresented-layout click. Retained diagnostic runs:
  `candidates-page-diagnostic.log` (exit 1, 15.39s; the first trace flag did not
  match application QA), `/tmp/suzaku-app-qa.7mqWxE`; and
  `candidates-page-events.log` (exit 1, 14.87s),
  `/tmp/suzaku-app-qa.etTyjh/process-2.log:18–22`. The temporary event traces
  have been removed. No claim is made that a delayed same-revision ACK caused it.
- Synthetic frame logs now report `viewport_settled`: actual native/render/config
  sizes agree, the existing resize acknowledgement is not pending, and the
  follow-caret Main frame equals the existing fitted-size calculation. The
  no-WM candidate fixture requires this before its single click; it neither
  retries a failed click nor adds sleep/deadline budget. This QA-only predicate
  is not a new production click policy or a universal compositor guarantee.
- With settled-fit readiness, the default full candidate gate passes 30 cases
  (21.07s). The synchronous gate passes its original 26 cases, then its new
  move planner detects a frame/server-position mismatch before sending the
  exercised click (`candidates-sync-settled.log`, exit 1, 12.51s;
  `/tmp/suzaku-app-qa.aEzLYy`). Caret geometry can change without a new candidate
  revision, so revision equality alone cannot prove the companion processed the
  newest cursor. Synthetic frame logs now include the observed native cursor,
  and `page_ready` requires it to equal the owned host subscription's cursor.
  This observation does not change the public companion protocol or input path.
- The first cursor-observation build stops before application execution because
  `NativeCursorRect` deliberately does not implement `Serialize`
  (`candidates-default-cursor.log`, exit 101, 1.31s). The private diagnostic now
  explicitly maps the four geometry fields instead of changing that public type.
  No application result or unchanged-snapshot rerun is inferred from this stop.
- With both readiness observations, full candidates pass 30 cases in each
  transport mode. The next default bottom-layout gate stops before layout
  activation (`bottom-default-settled-cursor.log`, exit 1, 9.94s;
  `/tmp/suzaku-app-qa.swlCSp`): its settings click used the initial 620×460
  presentation while settings fitting requested 620×485. `click_control` now
  requires settled presentation too. Settings readiness uses the same existing
  fitted-size calculation as the production request, extracted unchanged into
  `fitted_settings_size` rather than duplicating constants in the fixture.
- The corrected settings click passes, then the old immediate bottom stability
  fixture treats an unobserved new cursor as movement (`bottom-default-controls.log`,
  exit 1, 24.86s). Its failure snapshot has the same revision/context and position:
  host cursor `[220,116]`, companion cursor `[76,56]`, dock position `[12,464]`,
  size 1000×292 and settled viewport. This is not evidence that the dock moved.
  Both negative caret checks now await current-cursor observation while asserting
  unchanged composition identity and observed position on every poll, then run
  the original 0.15s stability predicates unchanged. The existing four-second
  wait budget is retained; no click is replayed and movement during the observation
  wait is also a failure.
- The next full bottom gate passes its original workflows, including restored
  follow-caret behavior, but the first new keyboard prime clears `qzxv` instead
  of appending `z` (`bottom-default-final-validation.log`, exit 1, 28.63s).
  Context 24→26 alone cannot distinguish two GTK resets from focus boundaries.
  A separate read-only root-pointer diagnostic stops before injecting that
  click: the actual recipient is GTK window 4194308, not panel 6291459
  (`bottom-stack-diagnostic.log`, exit 1, 22.97s; retained fixture
  `/tmp/suzaku-app-qa.NemNRB`). The window-tree stacking order confirms GTK
  is above the panel. The fixture's settings return reused an app-launch
  helper that explicitly raises GTK; it now restores only keyboard focus,
  without raising either window. Button-only regressions additionally require
  the root-pointer recipient to be their owned panel, rather than assuming
  translated panel coordinates prove ownership. No production click guard,
  stack policy, input retry or deadline is changed. This excludes an artificial
  no-WM fixture obstruction, not real-compositor stacking compatibility.
- The final settled-size/cursor/recipient snapshot passes every complete native
  candidate application gate in both transport modes: follow-caret 30/30
  (`candidates-default-qualified-stack.log`, 14.49s;
  `candidates-sync-qualified-stack.log`, 14.73s), bottom layout 39/39
  (`bottom-default-qualified-stack.log`, 25.47s;
  `bottom-sync-qualified-stack.log`, 23.94s), and production-detected Auto
  42/42 (`auto-default-qualified-stack.log`, 27.98s;
  `auto-sync-qualified-stack.log`, 28.56s). All six include real stationary
  move/resize double taps, ordered queued clicks and exactly-once manual drag.
  Their 222 workflows use private Xvfb/IBus/GTK only; no personal installation,
  live model quality, physical touch or compositor compatibility is inferred.
- Final source qualification after the settings-size extraction also passes
  the complete 18-entry UI/launch gate (89.39s), all-feature Rust with 1,259
  passes/zero failures across 76 suites (28 normally ignored, 180.64s), and
  all-feature/all-target Clippy with `-D warnings` (4.34s). Logs are
  `ui-final-validation.log`, `rust-final-validation.log`, and
  `clippy-final-validation.log` in the audit directory above. Both final GTK3
  input/presentation gates pass all 24 workflows (`gtk3-default-final-validation.log`,
  21.29s; `gtk3-sync-final-validation.log`, 21.76s). Jobs ran serially with
  one build job in a task-owned 2GiB-high/4GiB-max/no-swap user scope. Format,
  diff, shell/Python syntax, tensor digest/check and its 21 tests also pass.
  The full native C/IBus gate and release archives were not rerun in this
  pointer-only round. Version remains 0.8.3; no installation, commit, tag,
  push, remote CI qualification or desktop input-service mutation was made.
- Linux packages must collect licenses/notices for path dependencies as well
  as registry crates; `source:null` is not a reason to omit the modified winit
  license. Both tar/deb content gates now require its license and patch notice.
  Packaging-script changes and metadata checks alone do not qualify a newly
  built release artifact or a personal installation.

### Unreleased — Host-owned screen keys and linear commit history (2026-10-07)

- Native screen Backspace used to send a locally guessed full replacement:
  adopted `hello` became `hell` instead of restoring `hel`; Chinese `你好`
  similarly became `你` instead of `nihao`. The opt-in panel red regression
  exercises the actual `backspace_seed` path and captures `A... 11 Thell`
  (`/tmp/suzaku-screen-followup.SLVe7E/panel-screen-red.log`, exit 101).
  Screen Space also used the raw draft rather than the explicitly selected
  candidate. These edits now use host-owned Backspace/continuation semantics,
  including cancellation of unfinished Compose before any draft deletion.
- The distinct `E{host} {revision} B/S` requests require the same public,
  non-bypass input context and exact current revision. Success returns one
  acknowledgement byte plus the complete newline-delimited current frame on
  the same connection, within the original 350ms/64KiB result budget. The
  result supplies the actual spelling after undo, not an optimistic guess.
  Unknown/old hosts, stale targets, malformed/incomplete/oversized replies and
  privacy/focus changes fail closed; there is no replacement fallback or
  automatic resend. Existing `A` requests and frame schema v1 remain compatible.
  Empty screen Backspace is a fresh-revision no-op; empty screen Space starts
  an exact editable space rather than touching the application's document.
- The old compiled host rejects the new screen request with `0` in the protocol
  red gate (`native-screen-red.log`, exit 1). This is missing-capability evidence,
  not a second reproduction of the panel's wrong-string edit. That run also
  records a secondary fixture cleanup failure: it closed the engine before
  requiring a same-value settings publication. Restoration now acknowledges
  public focus and settings while the owned engine is alive; the original error
  remains primary and every normal revision/context assertion is retained.
- The first updated-host screen gate passes exact physical/semantic EN/ZH
  replay comparisons, adoption undo, default/explicit Space, Compose cancel
  and Space results, geometry-preserved undo, Unicode scalar deletion,
  consecutive returned-ACK requests, empty drafts and stale/focus/privacy/
  malformed rejection in 0.591 seconds. No CommitText is emitted in these
  editing checks. It does not alone qualify the panel's asynchronous queue.
- The shared engine's commit history previously cloned every accumulated
  committed prefix. With 1,000 commits of 1KiB each, those retained history
  copies alone total about 488MiB; 2,000 total about 1.9GiB. History now stores
  one UTF-8 byte checkpoint per commit and truncates to it on undo, preserving
  unlimited undo depth, existing editor separators and native verbatim commits.
  Current committed text still grows linearly; this is not a total-memory cap
  or proof of the cause of any earlier OOM. Four integration regressions cover
  Unicode/whitespace, failed commits, clearing, branch-after-undo and 130-step
  undo. One internal regression asserts the byte-only storage and exact native
  and editor joins. Future in-place changes to committed text must maintain
  those checkpoints. The first library run passes 522 tests with zero failures
  and two existing opt-in skips, including that storage test and four keyboard
  transport contracts (`rust-lib-first.log`).
- The first full Rust pass was deliberately stopped during registration tests
  after review found that disconnecting before a semantic reply and immediately
  recovering locally discarded the original draft prefix. The partial
  `rust-all-final.log` (exit 143) is preserved and is not a full validation pass;
  its later Clippy/UI/native/application stages did not run. Recovery now needs
  the last same-target authoritative public draft, including confirmed adoption
  and later semantic flights, plus unsent literal text. Unconfirmed Backspace
  and Space must never be guessed or automatically replayed.
- The panel keeps at most 64 ordered semantic/literal edits and 8192 unsent
  literal bytes. It waits for both parts of preceding adoption/tool actions,
  then for the complete semantic reply before sending following text. Opening
  settings, entering local focus, changing targets, failures and uncertain
  replies stop the queue rather than revive it. A selection barrier also checks
  the selected row: if the latest-only reader skips the chosen row and sees a
  later physical selection with the same raw spelling, queued Space must stop
  in either ACK/frame order instead of accepting that other candidate.
- New host fixtures cover partially written semantic requests across focus and
  privacy boundaries, and an edit that crosses the mirror byte limit. In the
  latter case the host may have applied Space but can only return a redacted
  snapshot; lack of a public confirmed result is not proof that nothing happened.
  The panel stops without retrying. One physical Backspace restores an in-budget
  public draft; the original request stays stale. These checks keep the original
  deadlines and do not inject keys into the desktop session.
- The complete-source serial pass (`*-complete.log`) records 1254 passed Rust
  tests, zero failures and 28 opt-in skips; strict all-target/all-feature Clippy
  and all 18 UI/launch opt-ins pass. Both full native gates pass (103.78/104.96s)
  and GTK3 passes 24 workflows in each transport (21.47/21.61s). It then fails
  the new real bottom-key sequence: the last
  intended Backspace at `[926,666]` leaves `hel p`, not `hel`
  (`bottom-default-complete.log`, exit 1). The synchronous bottom gate did not
  run. This is not a complete green application result; the original failure is
  preserved while click/frame/window geometry is investigated independently.
- The read-only diagnostic repeats the same failure (22.07s, exit 1) and keeps
  synthetic artifacts in `/tmp/suzaku-app-qa.oseQmu`. Immediately before each
  click, the rendered frame and X server agree on `[12,264]`, `1000x492`, and
  Backspace at `[926,666]`. Semantic waiting had temporarily cleared all
  candidates, shrinking the dock by 106px before restoring it. A stale local
  pointer coordinate could then land exactly on `p`. Local winit 0.30.13 source
  confirms that real ConfigureNotify without a WM need not emit Moved, and
  MouseInput omits the native button event's coordinates; a Moved-only rebase
  or mixing event-local coordinates with a later server origin is insufficient.
- The scoped fix retains the current host page as a read-only placeholder
  during pure semantic waiting. Busy cards are muted and absent from both hit
  paths; paging and native actions remain blocked. Ordinary unconfirmed literal
  typing still hides its old candidates. The new panel cases assert unchanged
  dock height and every global keyboard rectangle while B/S waits, then exact
  authoritative updates and restored interactions. The renderer regression
  checks identical busy/ready geometry, no busy hits, and restored ready hits.
  The unchanged real bottom sequence now passes all 35 workflows (34.33s
  including 11.46s rebuilding, `bottom-steady-first.log`); its synthetic images
  and logs are kept in `/tmp/suzaku-app-qa.qVNE95`.
  This removes the new semantic-wait resize/restore trigger, not every possible
  stale-pointer case after an unrelated window move. A general X11 pointer
  solution remains separate and must not introduce an unbounded UI-thread query
  or guess uncertain coordinates.
- Final steady-layout validation completes successfully in a fresh serial scope:
  all-feature Rust again passes 1254 tests, zero failures and 28 opt-in skips
  (241.65s); strict all-target/all-feature Clippy passes (21.86s); all 18
  UI/launch opt-ins pass (81.27s), including immediate disconnect recovery,
  expected-selection conflicts and pending dock geometry. GTK3 default/sync
  passes 24 workflows each (21.58/19.96s); bottom layout passes 35 each
  (19.88/20.47s); Auto layout passes 38 each (24.44/24.67s), including real
  settings, fresh-process persistence and both new screen-key sequences.
  See the distinct `*-steady-final.log` files under
  `/tmp/suzaku-screen-followup.SLVe7E`; the interrupted and red logs remain intact.
  The earlier full native default/inline gates qualify the unchanged C/transport
  protocol; they were not rerun after the scoped read-only-candidate UI change.
  Compilation and application checks used one build job, one Rust test thread,
  offline cached dependencies and task-owned 2GiB-high/4GiB-max/no-swap scopes;
  the last observed final-scope peak was 1.69GiB. No assertion, suite deadline or
  negative observation was relaxed. Functional tensor validation and its 21
  fixtures pass with the reviewed source digest; formatting, shell syntax and
  diff checks pass. Shellcheck is unavailable locally, not counted as a pass.
  No personal installation, desktop keyboard state, release version, commit,
  push or remote CI result changed. Real user/Wayland/touchscreen acceptance and
  the general stale-pointer boundary remain separate work.

### Unreleased — Adopted Compose undo and physical navigation coverage (2026-10-07)

- Starting a dead-key/Compose sequence used to discard the last adopted-word
  undo before the sequence changed any text. A private native red regression
  reproduces `hel -> hello -> dead_acute -> Escape -> Backspace` failing to
  restore `hel`, while the daemon and bus remain connected
  (`/tmp/suzaku-app-followup.WhcwwM/compose-undo-red.log`, exit 1).
  Pending Compose now keeps undo; actual printable edits still retire it
  through the existing input-sync path. No keyboard layout or lock state changes.
- Ten EN/ZH native workflows cover Escape/Backspace cancellation, a completed
  accent, an unmatched printable character, and the existing private rejected-control
  Compose result. Cancellation and rejected non-printable results must preserve the
  adopted draft/candidates and exact spelling undo, without committing or
  treating the final Compose digit as a candidate number. Real edits must keep
  UTF-8 scalar deletion and must not revive old undo. The initial eight-case
  focused post-fix run passes in 0.231 seconds (`compose-undo-green.log`);
  the two additional rejected-control cases are also included in the full gate.
  The fixture's Return keysym yields one raw U+000D byte on the local xkbcommon;
  printable validation rejects it. The test's `empty-result` label means no
  accepted draft text, not coverage of the distinct raw-length-zero branch.
- English `hello”` discarded a pending preference even though `hello"` retained
  it: the incremental red test fails with zero learned entries instead of one
  (`preferences-quotes-red.log`, exit 101). The closing smart double quote now
  shares the ASCII double-quote boundary rule. Eight incremental quote variants
  require exact literal commits, no learning before confirmation, and reversal
  on undo. Four straight/smart apostrophe possessive/contraction controls remain
  non-boundaries; URL, identifier and punctuation-run controls remain intact.
  All 13 preference tests pass after the fix (`preferences-quotes-green.log`).
  The full native gate also checks closing quotes versus smart apostrophes.
- The preceding source snapshot passes the original 17 strict GTK3 workflows
  in default/synchronous transport (19.69 / 20.01 seconds). Its native drawn
  candidate gate passes 26 workflows per transport (14.06 / 11.69 seconds),
  including all ten English card clicks, Chinese word/sentence commits,
  long-candidate packs, paging and caret placement. Those runs precede the
  Compose/quote fixes and do not qualify the final snapshot by themselves.
- GTK3 now adds seven physical-navigation workflows without replacing the
  original 17: EN/ZH first-row Up/Shift+Tab preserve exact state and literal
  Space; adopted-word boundaries preserve spelling undo; genuine adjacent-row
  roundtrips still select explicitly; one-row Down/Tab must not insert Tab or
  transfer focus. It checks the complete frame, focus and buffers for 150ms,
  with unchanged four-second key and 240-second session deadlines.
- The first expanded GTK3 run fails because its widget observer only sees
  key releases after IBus consumes the presses, not because the draft changed
  (`gtk3-default-expanded.log`, 8.72 seconds). The fixture now observes GDK
  before GTK's input-method filter, on its owned window only, and forwards
  each original event to the known default GTK handler exactly once. The
  old widget log remains, callback errors retain/raise the first failure, and
  teardown restores default dispatch. All nine no-display observer contracts
  pass; Linux CI runs them. No retyping, event reinjection or deadline relaxation.
  Model Pending preservation is still qualified by the separate private native
  HTTP gate, not this model-disabled GTK3 fixture. All logs are retained under
  `/tmp/suzaku-app-followup.WhcwwM/`.
- Final functional snapshot: all-feature Rust regression passes 1,239 tests
  with zero failures and 27 existing opt-in skips; formatting and strict
  all-target/all-feature Clippy pass. Complete default/inline private IBus
  gates pass in 105.92 / 104.87 seconds, including all ten adopted Compose
  workflows and all 14 preference-boundary cases per mode. No critical
  diagnostics occur in these two logs. The expanded GTK3 gate passes all
  24 workflows in each default/synchronous transport (22.39 / 21.96 seconds).
  These are owned Xvfb/IBus application tests, not human keyboard or Wayland
  qualification. No install, commit, push, version change or remote CI claim.

### Unreleased — Indexed local candidates and attributed native latency (2026-10-07)

- English sentence matching now scans a stable first-ASCII-letter bucket rather
  than every authored sentence at each eligible word boundary. The index retains
  layer/authored order and duplicates; the existing case, apostrophe, whitespace,
  protected-token and longest-context matching rules remain unchanged.
- Chinese dictionary-word classification now uses a startup-frozen membership
  set rather than rescanning all readings on every beam classification. This
  stores vocabulary only, not typed text, and does not change decoder or
  homophone priority. There are no new words, candidate budgets or model rules.
- Three deterministic equivalence tests cover the complete preset vocabulary,
  every English authored ASCII word start with case/apostrophe/Unicode-space
  variants, and Chinese reading/text/continuation/whitespace probes. All 28,452
  English probes preserve exact ordered results: 2,446,052 indexed comparisons
  versus 28,622,712 in the linear reference. This counts work, not UI latency.
- `SUZAKU_NATIVE_TIMING=1` reports outer native workflow times; nested checks
  retain one phase, and failures retain their phase for teardown diagnostics.
  Timing-output failures cannot replace the original workflow failure. Five
  isolated trace-helper tests cover these contracts (28 helper tests total).
- The pre-index full native baseline takes 115.42 seconds, with bilingual
  completion at 10.210 seconds, exact model context at 4.956 seconds and fallback
  provider failure/timeout coverage at 15.527 seconds. N32's 20 probes now hold
  explicit Pending response gates until their exact request context is checked,
  then release and require response completion/settlement. This removes only
  their second artificial delay; ten model-fixture checks pass. The real 500ms
  timeout cases, stable-negative windows, all workflow assertions and the
  120-second native session limit remain unchanged.
- All-feature Rust regression passes 1,238 tests with zero failures and 27
  existing opt-in skips; strict all-target/all-feature Clippy passes. Evidence
  remains in `/tmp/suzaku-native-followup.tPjRh7/`.
- Complete default/inline private IBus gates pass in 103.09 / 103.56 seconds
  including build/teardown, without critical diagnostics in these two logs.
  Bilingual completion takes 4.223 / 4.272 seconds versus 10.210 before indexing;
  N32 takes 3.776 / 3.733 seconds versus 4.956 before its explicit gates.
  These are local observations, not remote CI or real-keyboard qualification.
- A separate bounded GDB diagnostic, with `G_DEBUG=fatal-criticals` only on its
  owned private daemon, stops after presentation and during activation attempt
  1 at `_g_dbus_method_invocation_new`'s invalid-sender critical (7.278 seconds).
  It is an unsuccessful diagnostic, not a passing activation/release gate or
  a reproduction of the distinct `g_dbus_message_set_sender` value check.
  Preserve `capture-critical.hz_0f529/`: the worker is in method dispatch while
  the main thread processes a closed connection/unregisters an object. A debugger
  freezes other threads; this stack alone proves neither a deadlock nor the
  proposed connection-name use-after-free. Do not merge this failure into the
  successful uninstrumented gates or call the daemon risk resolved.
- On 10-07, official IBus source still has the borrowed name getter and name
  release in [connection.c](https://github.com/ibus/ibus/blob/d464316d9b9613005c5573a010fec7f9b40b93b6/bus/connection.c).
  The nearby [engineproxy cancellation fix](https://github.com/ibus/ibus/pull/2958)
  touches another lifetime; it is not evidence of a fix for this sender warning.
  No system library, personal installation, version/tag or remote publication
  is changed by these candidate optimizations or the isolated investigation.
- The second bounded diagnostic also fails (18.252 seconds, activation attempt
  6), now with identifier-only stack metadata: a `RemoveMatch` request has an
  invalid sender (`60c4` bytes), while worker dispatch and closed/unregister
  processing identify the same connection. Preserve `capture-critical.45g_vf1f/`.
  This strengthens the close-lifecycle evidence but still does not identify the
  exact allocation owner or reproduce the distinct sender-setter check.
- A concrete probe lifecycle gap is fixed: GDBusProxy finalization queues its
  unsubscribe only at the last context unref, which used to follow every engine
  restoration check and immediately precede bus unref/close. The probe now
  requires a same-connection `GetNameOwner` reply after context finalization and
  before closing the bus (250ms bound). Failure is stage 23 unless an earlier
  probe error already exists; the earlier error wins. No duplicate RemoveMatch,
  new sleep, substituted CLI or system-library patch is introduced. This repairs
  the owned probe's sequencing; it is not proof that every upstream sender
  lifetime fault or the original warning is resolved.
- The real cleanup block and helper are compiled against deterministic Gio-linked
  stubs by `scripts/test-native-probe-teardown.py`. All 12 subcases fail on the
  read-only HEAD baseline and pass after the fix: successful acknowledgement,
  missing/closed connection and failed RPC, each with prior stages 0/7/10.
  They require final context unref before the same-connection call, bus close
  last, bounded failure reporting, original-error precedence and reply/error
  release. Logs remain in `/tmp/suzaku-probe-teardown-logs.ApJJtO/`; this is
  not an IBus or upstream daemon qualification. The fixture is added to Linux CI.
- The final cleanup-fix snapshot again passes 1,238 all-feature Rust tests with
  zero failures and 27 existing opt-in skips, and strict all-target/all-feature
  Clippy (`rust-teardown-final.log`, `clippy-teardown-final.log`). The complete
  private UI gate passes 17 tests on the immediately preceding indexed snapshot
  (`ui.log`); the subsequent change touches probe cleanup, not UI input paths.
- Complete default/inline private IBus gates on the final cleanup-fix snapshot
  pass in 103.54 / 102.14 seconds including build/teardown
  (`native-teardown-default.log`, `native-teardown-inline.log`). Neither log
  contains a critical diagnostic. Bilingual completion takes 4.230 / 4.240
  seconds; the exact model-context workflow takes 3.718 / 3.653 seconds.
  The unchanged 120-second session bound and all complete-gate assertions
  remain in force; this does not replace the failed remote CI evidence.
- The final snapshot's independent offline-pack gate passes all 11 EN/ZH/JA
  workflows in 2.61 seconds (`native-teardown-packs.log`), including sentence
  continuation after word adoption and the immutable startup snapshot. The
  final cleanup contract also passes (`probe-teardown-final.log`).
- One post-fix diagnostic uses the same ten-activation/45-second bound and
  daemon-only fatal-critical instrumentation. All ten activation/release checks
  finish, driver exit is 0 in 27.772 seconds, and neither sender-setter nor
  invocation-sender critical is reproduced (`capture-critical.zphzyu09/`).
  Its owned debugger is terminated during fixture cleanup (exit 255), not
  qualified as a naturally exiting daemon. This is a bounded non-reproduction,
  not proof that every upstream sender fault is fixed; both pre-fix diagnostic
  failures remain preserved. No installation, commit, push or tag update occurs.

### Unreleased — Inert input boundaries preserve the writing flow (2026-10-07)

- First/last-row relative navigation now leaves a clamped selection unchanged
  in the shared engine, IBus host and native panel. It no longer locks a default
  choice, cancels Pending prediction, discards adoption undo or publishes/sends
  redundant revisions/actions. Actual movement and explicit same-row selection
  still lock the choice. Empty/single-row lists and extreme signed deltas are
  bounded without arithmetic overflow; no navigation keys or global bindings change.
- Local panel Backspace at the caret's start or on an empty draft no longer
  rebuilds candidates, clears word-completion undo or cancels prediction/translation.
  The native typing queue retains priority, and real character deletion still
  invalidates derived results. This does not add cursor movement inside IBus drafts.
- Red regressions reproduce both core row-boundary failures, an IBus Up causing
  an unnecessary revision, a panel boundary sending a Select request and local
  Home/Backspace losing completion history. Logs are retained under
  `/tmp/suzaku-input-ux.jZLlsL/`. After the fixes, all 27 prediction tests and the
  focused private IBus row gate pass. The latter includes EN/ZH keyboard/home-row/
  IBus cursor gestures, Space spelling, exact adoption undo, one-row fallback and
  four controlled HTTP preserve/cancel cases; real movement and explicit selection
  remain positive controls. The complete private UI gate passes all 17 tests,
  including local Backspace preservation and revision-bound panel navigation.
- The first complete native run stops at 17.254 seconds in the Japanese
  fixture (`native-default.log`): its row-zero Up expected an explicit selection
  and new revision. Test preparation now makes an actual adjacent move and
  return, checking each revision, index and unchanged full draft/candidate list;
  the single-row case requires a literal payload and uses explicit numeric
  selection. Editable-completion, destruction and unchanged-control fixtures use
  the same helper; shortcut boundaries require a fresh identical snapshot.
  No assertion or deadline is removed. The original failure log is retained;
  complete post-fixture results follow.
- The corrected complete default/inline IBus gates pass in 118.09 / 111.47
  seconds including build/teardown, with the 120-second session limit unchanged
  (`native-default-final.log`, `native-inline-final.log`). Default-mode local
  timing headroom is small and is not remote CI qualification. One
  `g_dbus_message_set_sender` GLib-GIO critical diagnostic
  appears during activation; the run completes without a daemon abort. Preserve
  it in the log rather than treating this UX fix as a resolution of that warning
  or the separately deferred daemon investigation.
- All-feature Rust regression passes 1,235 tests with zero failures and 27
  existing opt-in skips; strict all-target/all-feature Clippy also passes.
  Formatting, source digest, 21 tensor checks and nine model-fixture checks pass.
  Native/UI execution uses private sessions and owned synthetic drafts under
  serial, memory-capped scopes; the existing Xvfb DRI3 and private portal warnings
  are not suppressed or presented as personal desktop qualification.
- No model, vocabulary, timeout, personal installation, version, tag or remote
  publication changes are part of this work. The earlier v0.8.3 CI failure and
  deferred daemon-abort investigation retain their separate status.

### Unreleased — Discarded decoder work and native-gate latency (2026-10-07)

- The first 0.8.3 CI (`37462265391`, source `1bf93e1`) failed with exit 124
  at the native session's 120-second deadline, not a reported assertion or
  daemon abort. The prior successful native gate used about 112.7 seconds;
  its sentence-only marker was at 96.6 seconds versus 115.4 seconds in the
  failed run. This is cumulative timing evidence, not proof of a hung N52 case.
  Keep the failed CI log at `/tmp/suzaku-release-0.8.3.v3zXu7/ci-failed.log`.
- Fix actual input-thread work: after the existing English/Chinese bounded-tail
  route and empty/whitespace handling, IBus drafts beyond 256 scalars now take
  the existing literal-only result before invoking a whole-draft decoder whose
  candidates would be discarded anyway. Non-IBus plugin behavior, payloads,
  output budgets, long English/Chinese completions and model limits are unchanged.
- Six deterministic plugin-call regressions first produce two failures and
  four passes, then all pass: cover direct/generic decoders, Unicode scalar
  boundaries, adoption/deletion back to the budget, exact commit/undo, nonmixed
  semantics, supported tails and empty/whitespace inputs. The original red log
  and 35 passing focused Rust checks remain in `/tmp/suzaku-native-timeout.9hjcgy/`.
- The unchanged 72-case private native draft test now has a focused selector and
  per-language timings. Its Japanese 24-case segment falls from 7.907 to 0.275
  seconds on this host, while English/Chinese stay near 0.4/0.3 seconds. These
  local observations quantify the discarded work; they are not CI or all-device
  latency guarantees, and do not expand Japanese long-draft conversion support.
- Explicitly gated synthetic model replies no longer add a redundant 80ms sleep
  after the caller has released their Pending state. Ungated replies retain
  80ms; five-second gate limits, real HTTP timeout tests, cancellation guards,
  stable-negative windows and every original workflow/assertion remain intact.
  Nine isolated Python fixture tests pass and are included in CI.
- No timeout extension, retry-until-green, vocabulary/model/configuration change
  or personal installation is part of this fix. The deferred IBus daemon abort
  remains unresolved. The original failed CI and blocked package release are
  not relabeled as passes.
- Both complete private native gates pass on this host under the unchanged
  120-second session deadline: default preedit takes 107.50 seconds and inline
  preedit takes 108.45 seconds including build/teardown. The runs include the
  long-model, privacy, recovery and restart cases beyond the failed CI's last
  marker. Logs are `native-default.log` and `native-inline.log` in the same
  `/tmp/suzaku-native-timeout.9hjcgy/` directory. These are local results, not a
  replacement for fresh CI or package acceptance on a subsequent release commit.
- Full all-feature Rust regression passes: 1,232 passed, zero failed and 27
  existing skips (`rust-all.log`). Strict all-target/all-feature Clippy initially
  flags the new test's tuple type; factoring it into a named alias resolves the
  warning without changing test behavior. Clippy then passes (`clippy-fixed.log`)
  and all six budget tests pass again (`budget-final.log`). Formatting, source
  digest and diff checks, 21 tensor checks, 23 private-diagnostic checks, nine
  model-fixture checks and six borrowed-signal-lifetime checks also pass. The
  signal checks emit existing system PyGObject/Python deprecation warnings.

### 0.8.3 release preparation (2026-10-06)

The six accumulated development sections immediately below are included in
0.8.3; their "Unreleased" headings and validation statements retain their
historical scope. See [0.8.3 release notes](../../../releases/0.8.3.md) for the
consolidated changes and limits. Rust/lockfile, both macOS bundles and Android
share version 0.8.3, with platform build number 33. Only the root package
version changes in Cargo.lock; third-party dependency versions are unchanged.
Publication requires the exact clean tagged commit's full CI and package /
clean-container installation acceptance, followed by permanent Linux assets.
The deferred local IBus daemon abort is not declared fixed by this release.
Release review also aligns the legacy adapter's English language aliases with
the shared protocol policy: `en`, `en-US` and `en_GB` retain the same raw
indentation when an alternative completion differs from the local conversion.
The existing focused unit regression now checks all three IDs. Local release
logs are retained at `/tmp/suzaku-release-0.8.3.v3zXu7/`.
After the version and alias changes, all 1,226 Rust tests pass again with zero
failures and 27 opt-in skips. Strict all-target/all-feature Clippy, formatting,
source digest, 21 tensor checks, six borrowed-signal-lifetime checks, 23 private
diagnostic checks, shell/Python syntax and release metadata checks pass. The
full-history and staged secret scans pass. Local ShellCheck is unavailable;
the unchanged required CI step and full native/package gates remain pending.

### Unreleased — Prediction preservation and English boundary follow-up (2026-10-06)

- Apply provider-independent draft semantics in the worker, after structural
  protocol validation and before either display limit. New and legacy custom
  providers cannot drop an English raw prefix/indentation, echo the unchanged
  draft or expose generated request metadata. Filter individual invalid rows;
  an entirely rejected batch leaves the local pool intact with `NoCandidates`.
- Keep raw English text independent of the best local completion. Only positive
  dictionary-prefix evidence triggers the incomplete-word guard; mere absence
  from the fallback dictionary is not a universal vocabulary ceiling. CJK
  phonetic/homophone conversion remains allowed. Exact preserved Unicode and
  typed JSON prefixes are excluded from generated-metadata checks, even when
  an alternative conversion differs from the primary local conversion.
- Restore separate English word projections when a model sentence inserts extra
  horizontal spacing after an already typed separator. Preserve ASCII, NBSP and
  Unicode horizontal spacing in the payload, including a model separator after
  a known complete word. Do not cross vertical separators or split technical
  tokens. A protocol-to-word-to-explicit-commit test checks exact whitespace.
- Opening brackets/quotes now only continue an existing English word boundary;
  a wrapper inside a protected URL/path/identifier cannot expose hidden authored
  phrase context. Normal/nested wrappers and whitespace after protected tokens
  still work across short drafts, long local windows and own-session commits.
- Preserve original red logs in `/tmp/suzaku-prediction-followup.ol75Et/`:
  two spacing failures and five protocol/protected-context failures. The first
  shared guard over-restricted unlisted words, caught by three existing fixture
  failures in `focused.log`; refining the code (not weakening assertions) passes
  all 52 focused integration tests in `focused-refined.log`. Extra policy units
  cover CJK typed metadata and English alternative completions.
- Full all-feature Rust validation passes 1,226 tests with zero failures and
  27 existing opt-in/fixture tests ignored (`rust-all.log`). Strict all-target,
  all-feature Clippy passes (`clippy.log`), as do the 21 tensor-validator tests,
  source-digest, formatting and diff checks. Maturity scores remain unchanged.
- No vocabulary data, model/service installation, model sampling/network format,
  personal input source, native event routing, release version, commit or push
  changes. No real-model quality or full native/GTK/physical-keyboard acceptance
  is claimed; the previously deferred daemon investigation remains deferred.

### Unreleased — Model-independent prediction protocol v1 (2026-10-04)

- Introduce `prediction::PredictionProvider` with serializable versioned requests
  and responses, caller-owned request IDs, complete-draft replacement semantics,
  language/session input, typed word/sentence candidates and bounded output limits.
  No model name, endpoint, credential or UI annotation is part of the contract.
  Existing context/input/output budgets remain unchanged; callers may reduce the
  candidate count and generated-character budget, not expand global limits.
- Connect the engine worker, Linux host and standalone panel to the new contract.
  Validate request/response envelopes independently of providers while keeping
  local revision rejection, one worker, cancellation and immediate local fallback.
  Preserve the legacy completion provider and struct-literal APIs through an
  explicit adapter. Candidate ranking accepts neutral types with a legacy wrapper.
- Move chat prediction instructions, language/prefix rules, candidate content
  parsing and schema into `prediction/prompt.rs`. HTTP adapters retain discovery,
  authorization, transport, service envelopes and finish-state checks. Keep the
  small-model prompt and network format unchanged; translation remains separate.
- Add 15 protocol/engine integration tests, four controlled HTTP contract tests
  and one legacy English-spacing regression. The compatibility adapter preserves
  raw English indentation even when the local conversion is a different word;
  malformed legacy rows cannot erase other valid candidates. Dual HTTP envelopes
  and arbitrary model names produce equivalent task data and typed responses.
- Full all-feature Rust validation passes 1,209 tests, with zero failures and
  27 existing opt-in/fixture tests ignored. The 21 tensor-validator tests,
  strict all-target/all-feature Clippy, source-digest, formatting and diff checks
  pass; maturity scores are unchanged.
  Logs are retained at `/tmp/suzaku-prediction-protocol.TbEH8f/`. All model I/O
  validation uses owned synthetic providers/loopback fixtures, not real model
  services. No complete native gate, GTK or physical keyboard test is claimed.
- This creates a backend-independent extension point, not improved model accuracy,
  streaming generation, a new server, broader text collection or real-device
  acceptance. No vocabulary, model installation, personal input source, version,
  commit or push is changed by this work. See [the protocol contract](../../../model-providers.md).

### Unreleased — Chinese partial-reading spacing (2026-10-04)

- Fix disappearing Chinese word/sentence candidates when an unfinished Pinyin
  draft gains trailing horizontal whitespace: `zhongw `, `shu ru f  ` and
  adopted Han text such as `发音 ke y ` now retain their existing completions.
  Match through a trailing-spacing-trimmed view, without changing decoder byte
  offsets, literal drafts, internal syllable boundaries, quotes or line breaks.
  Keep adopted Han spacing and long frozen prefixes exact. Required separators
  still distinguish the primary `xian → 先` and `xi an → 西安` readings.
- Seven independent integration tests first produced five failures and two
  passing negative-boundary checks; the original log remains at
  `/tmp/suzaku-pinyin-spacing.A2r656/red.log`. After the fix all 44 focused
  tests passed, including provider failures, all eleven recommended packs and
  the previous Japanese reading-boundary regressions. Add one direct unit test
  for mandatory separators and exact consumed-byte offsets.
- The private bilingual fixture adds three seeds/six word-or-sentence routes
  for actual Space events, numeric adoption, immediate BackSpace undo, continued
  input and a single explicit Return commit. `SUZAKU_NATIVE_BILINGUAL_ONLY=1`
  selects this existing bilingual gate without executing unrelated lifecycle
  diagnostics; the default full gate still runs all cases as before.
- Both focused native modes pass all 102 bilingual workflows: default and
  `SUZAKU_IBUS_INLINE_PREEDIT=1`. The private desktop-portal helper's startup
  `Not connected to the ibus bus` warning remains visible in both logs; the
  owned input daemon/host complete the assertions and both commands exit zero.
  This is private IBus validation, not GTK/physical-keyboard or personal-install
  acceptance, and not a rerun of the previously failed full native gate.
- Full Rust validation passes 1,189 tests (27 ignored). Strict all-target,
  all-features Clippy, formatting, diff checks and the 21 tensor-validator
  tests also pass. Logs remain under `/tmp/suzaku-pinyin-spacing.A2r656/`;
  maturity scores are unchanged.
- Lexicon contents, candidate budgets, model protocols and native key routing
  are unchanged. The intermittent upstream IBus abort investigation is deferred
  at the user's request, not fixed or reclassified as a passing complete gate.
  No version, commit, push, personal installation or desktop input source changes.

### Unreleased — Japanese reading boundaries (2026-10-04)

- Fix disappearing partial-word/sentence choices after trailing horizontal
  separators (`nihong `, `JYUNB\t`, `jouk` plus NBSP). Probe incomplete Romaji
  vowels before those separators, using the same seven vertical boundaries as
  composition conversion. Literal drafts remain exact; do not join a syllable
  across internal whitespace or a line boundary.
- Fix conversion splitting an already recognized mixed-script word: adopting
  `同じ` then typing `kanji` incorrectly produced `同時間じ`. The primary
  conversion and tail completion now share a longest-prefix decision that
  preserves known written words/Katakana when longer than a phonetic match.
  Longer readings and equal-length original dictionary/homophone priorities
  still win. `同じ漢字` / `同じ感じ`, `後で` and `別の` have fixed regressions;
  no phrase-specific decoder branch or new model dependency is introduced.
- Five new independent tests first produced four failures and one passing
  negative-boundary test. After the fixes all 23 Japanese focused tests pass,
  preserving seven horizontal variants, seven vertical boundaries, unknown
  text, adoption, exact commits and undo. The provider-error and all-eleven-pack
  fixtures add fixed partial-space and mixed-script examples. Lexicon files,
  candidate budgets, native key routing and model deadlines are unchanged.
- Private IBus coverage adds six partial-Romaji Space word/sentence workflows,
  adopted Katakana plus partial-tail Space, and `同じ` adoption/continued
  Romaji/homophone adoption/undo/one explicit commit. Validation logs, including
  the original failures, are under `/tmp/suzaku-japanese-boundaries.mvgN0w/`.
  The focused Japanese fixture passes in both default and inline-preedit modes.
- Full Rust validation passes 1,181 tests (27 ignored), including typed provider
  failures and all eleven recommended packs. The 21 tensor-validator tests,
  strict all-target/all-features Clippy, formatting and diff checks pass;
  maturity scores are unchanged.
- The complete default IBus gate **failed**, not passed: after presentation
  checks, tray activation encountered a daemon SIGABRT at 8.738 seconds
  (`ibus-daemon` PID 3441209, return code -6, bus disconnected). The log shows
  the invalid-sender assertion followed by `call_in_idle_cb`'s missing-vtable
  assertion, matching the previously recorded abort signature below. This
  happened before the complete gate reached the Japanese fixture; no recent
  kernel OOM was logged. The specific sender-lifetime cause remains unproven,
  and the two focused Japanese passes do not turn this into a full native pass.
  Preserve `native-default.log`; do not retry until green, raise deadlines or
  alter installed dependencies. No version, commit, push, personal installation,
  input source or GTK fixture is changed.
  Installed IBus `1.5.34~rc2-1` / GLib `2.88.0-1ubuntu0.1` match the earlier
  investigation. Preserve the newly timestamped Apport report privately as
  `ibus-daemon.crash` alongside the logs (mode 0600); it is not uploaded or
  added to Git, and has not yet been unpacked or analyzed as a new core.
  Report SHA-256: `aa9a38cde12f54c5d0334d9f687e4945d94638fe337b28d671a5f83d19652f67`.

### Unreleased — Japanese choices fallback (2026-10-04)

- Extend daily Japanese comparisons, preferences, conditions and alternatives
  through independent authored data: 48 readings, 24 contexts and 48 sentences,
  for totals of 122 / 62 / 123. Preserve all 74 released readings and
  38 continuation contexts with new full historical fingerprints, in addition
  to the original 26-reading / 14-context snapshots. The preceding uncommitted
  English/Chinese choices work stays intact; no model-specific dispatch is added.
- Six new independent tests distinguish a verbatim Kana literal from a converted Word,
  specific Romaji prefixes from broad prefixes, and authored continuation from
  arbitrary sentence-level reading conversion. Exercise uppercase/Hiragana and
  horizontal separators, word/sentence choices, adopted words plus particles,
  exact commit/undo and negative unknown/line-boundary cases.
- Tests-first reproduced the missing choices: five new tests failed and the
  negative-boundary test already passed; the provider-fallback red run also
  failed on missing `KONOMI → 好み`. Both logs are preserved before appending
  data. Expectations are not generated by reading the production JSON.
- Provider-failure and all-eleven-pack tests add Japanese choices independently
  of the resource contents: four mixed-spelling word/sentence examples plus two
  adopted-particle progress examples in the pack gate. The focused run passed
  41 tests across new/old Japanese vocabulary, sentence progress, resources,
  provider failures and all packs. Missing/error/timeout/503/empty responses
  are synthetic typed errors, not live-model evidence.
  Private IBus exercises numeric word/sentence adoption,
  exact undo, literal Space, adopted-word particles and conflicting tails. No
  personal installation, input source, GTK fixture, model or timeout is changed.
- The first private IBus run exposed a genuine entry gap: `ひかく` works in
  the engine, but the native empty-draft path rejected its initial `ひ`.
  Accept only alphabetic Hiragana in Japanese mode; leave other languages,
  non-reading idle keys, application chords, hard-bypass purposes and unfocused
  events unchanged. Dedicated synchronous native checks assert these boundaries
  and no implicit commits. This is not a JIS Kana-layout implementation.
- After that fix, the native run found an old workflow displaced by new word
  competition: `準備gadeki` still offered its authored continuation, but only
  on page two. An independent engine red test reproduced the lost first-page
  choice. Rank non-primary Japanese base Sentence conversions below authored
  continuations, using the existing Chinese weighting rule; preserve the
  primary conversion, Word/Unspecified weights, literal, quotas and list limit.
  This also applies to non-primary sentence conversions from Japanese packs,
  not only mixed Katakana variants. No candidate text, kind or source changes.
  The first engine rerun then caught an incorrect new-test label: a pure
  phonetic Katakana variant is Unspecified, not Sentence. Correct the fixed
  expectations per variant, without changing classification; retain that log
  as `focused-final.log`. All seven progress tests then pass in
  `progress-fixed.log`, including the original first-page failure.
  Add the same fixed word/sentence expectation to provider-failure coverage
  and both adopted/Romaji variants to the all-eleven-pack progress gate.
- Both focused Japanese native modes and both complete private IBus modes
  (default and `SUZAKU_IBUS_INLINE_PREEDIT=1`) pass after these fixes. The
  Japanese fixture covers first-key/bypass boundaries, 16 daily word/sentence
  workflows, five positive/five conflicting-tail continuations, homophones,
  `nn`, adopted Katakana and later-page literal submission. These are private
  IBus events, not a physical-keyboard or personal-desktop acceptance.
- Validation logs and red/green results are kept under
  `/tmp/suzaku-japanese-choices.bo3VDg/`. The final all-features Rust run passes
  1,176 tests (27 ignored), including the provider/pack ranking additions;
  strict all-target/all-features Clippy, formatting and diff checks pass.
  The 21 tensor-validator tests pass without raising maturity scores.
  This remains bounded fallback, not full Japanese
  morphology, arbitrary Katakana-to-Kanji conversion or a longer Japanese draft
  window. No version, commit or push is changed.

### Unreleased — Daily choices bilingual fallback (2026-10-04)

- Append-only `daily_choices` covers comparisons, preferences, conditions and
  alternatives without model-specific or language-algorithm changes. English
  adds 24 contexts / 48 authored sentences and only three indexed forms
  (`depends/hurry/simpler`); Chinese adds 65 readings / 24 contexts / 48 sentences.
  Totals: EN 6,127 indexed forms / 521 contexts / 1,006 sentences; ZH 2,432
  readings / 515 contexts / 1,028 continuations. Japanese and all recommended
  pack contents are unchanged; the 6,144 English index budget stays fixed.
- Eleven new independent engine tests cover both branches, spelling variants,
  partial words/readings, first-page word/sentence choices, preserved literal
  text/long prefixes, editable adopted drafts, continuation and exact commit/undo.
  New snapshots freeze all v0.8.2 English ranks, contexts and sentences and all
  Chinese readings/contexts, in addition to every existing historical snapshot.
- Both tests-first runs failed all five new tests before their language's data
  was appended; logs remain in `/tmp/suzaku-vocab-choices.XZixA7/`. Provider-error
  and all-eleven-pack gates add five fixed bilingual variants. These synthetic
  missing/error/timeout/503/empty results are not live-model quality evidence.
  The first full run then found one stale Chinese unit-test total (2,367 versus
  the new 2,431); only that current-total assertion was updated. Every historical
  fingerprint and per-entry reachability/uniqueness assertion remains intact,
  and the failing full-run log is retained as `rust.log`.
  The next full run (`rust-final.log`, retained despite its original filename)
  exposed a real data gap: `这个词/这个意思` existed, but standalone `这个` did not.
  After adopting `我更喜欢`, `zhe ge` expanded to longer words and could not
  continue the authored sentence. Append the basic `zhe'ge → 这个` reading;
  keep the original sentence expectations and separately test it alone and
  after different adopted prefixes. No phrase-specific decoder logic is added.
  The focused rerun passed all eleven new engine tests, then caught a new
  fixture mislabeling the complete multiword `我更喜欢这个` as Word rather than
  Sentence. The bilingual word/sentence helper now explicitly checks the old
  longer Word `我更喜欢这个词` alongside the intended authored sentence; the
  dedicated demonstrative test retains exact full-conversion Sentence checks.
- The private IBus vocabulary fixture adds four seeds / eight word-or-sentence
  adoption, undo, continuation and single-commit routes (96 bilingual routes
  total). Its reset now requires a newer context plus an empty draft before
  subsequent language controls or typing, closing an asynchronous fixture race.
  Native typing tests internal double spaces; engine tests additionally accept
  leading spaces supplied as a draft, since Space on an empty native draft
  correctly passes through. No GTK scenarios or timeouts are changed.
- Final serial validation passed 1,168 non-ignored all-features Rust tests,
  strict all-target Clippy, formatting, diff checks and 21 tensor tests. The
  27 opt-in Rust tests remain separate. The successful complete Rust run is
  `rust-verified.log`; earlier failures are not reclassified as passes.
  All eleven recommended packs passed together, including the new bilingual
  variants and the adopted `这个` sentence route. Default and inline-preedit
  full private IBus gates passed (`native-default.log` / `native-inline.log`),
  each including all 96 bilingual vocabulary workflows. These two runs do not
  establish a fix for the previously investigated upstream IBus crash.
- Tensor source evidence and the current dirty-snapshot base (v0.8.2 commit
  `a019b7c`) are refreshed without changing maturity scores or historical runs.
  No GTK gate, physical-keyboard/personal-desktop test or live-model quality
  evaluation was run this round. No personal installation, input source,
  version, commit or push is changed.

### 0.8.2 release preparation (2026-10-04)

The accumulated development sections below are included in 0.8.2; their
"Unreleased" headings and validation statements retain their historical scope.
See [0.8.2 release notes](../../../releases/0.8.2.md) for the consolidated changes,
platform limits and installation instructions. Rust/lockfile, both macOS bundles
and Android now share version 0.8.2, with platform build number 32. Only the
root package version changes in Cargo.lock; dependency versions are unchanged.
CI also explicitly validates the functional tensor and its 21 fixture tests.
Publication still requires the exact commit's complete CI and clean-container
package acceptance, followed by permanent Release attachments. Local validation
logs for this preparation are under `/tmp/suzaku-release-0.8.2.H7rcvj/`.
After the metadata bump, 1,155 ordinary all-features Rust tests and strict
all-target Clippy passed again (27 opt-in tests stay separate), together with
formatting, shell syntax, 21 tensor tests and staged/full-history secret scans.
Local ShellCheck is not installed; the mandatory CI gate remains enabled.

The first [0.8.2 CI run](https://github.com/chiharu-kiryu/Suzaku-map/actions/runs/37182510232)
passed Rust, both complete IBus modes, UI, native layout/candidate gates, the
complete GTK vocabulary gate and physical keyboard checks. Stock-popup navigation
then failed: its old fixture expected row 9 on a second Down click with ten
candidates, although the new page-start contract correctly retained row 6.
The failed log remains at `ci-failed.log` in the preparation directory above.
The fixture now explicitly requires a partial second page and expects Down
`6,6,6` / Up `0,0,0`, while preserving all real XTest, accessibility, focus,
literal draft and exact-save assertions. It additionally checks every observed
navigation snapshot for page-start selection and unchanged draft/candidate state.
All 47 stock-popup workflows, including 18 ordinal-glyph checks, passed locally
after this fixture-only correction (`popup-fixed.log`, owned files at
`/tmp/suzaku-app-qa.eBXOyy`). Product code and timeouts were not changed; no failed
CI is reclassified as success, and final-commit CI/packaging must run again.

### Unreleased — Japanese sentence progress (2026-10-04)

- Fix authored sentences disappearing once Japanese input advances beyond an
  exact trigger: `予定ga`, `nihongo wo` and `JYUNBI GADEKI` now retain matching
  sentences. Match the whole converted draft, prefer longer applicable contexts
  stably, deduplicate and bound added sentence choices. Existing exact-trigger
  order remains covered independently; unknown prefixes/conflicting tails are
  never removed to recover an unrelated sentence.
- Continue consuming horizontal Romaji reading separators only in converted
  choices, while the literal draft remains exactly selectable. Preserve LF,
  CR, CRLF, vertical tab, form feed, NEL and Unicode line/paragraph separators;
  conversion and sentence matching must not silently join separate lines.
- The first full regression run exposed another real boundary in a new rail-pack
  case: `shuudennha` became `終電んは`, although `shuudenn` already ended in one
  `ん`. Keep a completed `nn` as one `ん` before the next consonant; preserve
  `nna`, `nni`, `nnya`, `nnna`, repeated n and both explicit apostrophe rules.
  Fixed unit expectations cover the intermediate `shuudennh` state too, with
  a private IBus `denn` → `dennwa` → `電話` adoption/undo/commit workflow.
- No new vocabulary or model-specific path: the implementation consumes the
  active lexicon. Six new independent engine tests cover 21 particle/progress
  spellings, every literal prefix of three fixed sentences, adoption, negative
  boundaries and exact commits/undo. Ten rail-pack progress spellings exercise
  the same behavior with all eleven recommended collections enabled.
- Red runs reproduced both issues: two unit failures and five of six new engine
  test failures. The subsequent full-run rail failure and focused `nn` red test
  are also retained; the original test was not removed or relaxed. Logs remain
  in `/tmp/suzaku-ja-progress.LS2hah/`. The first
  purported inline invocation used an unrecognized environment variable and
  was another default-mode run (`native-extra-default.log`); the corrected
  `SUZAKU_IBUS_INLINE_PREEDIT=1` run is recorded separately as `native-inline.log`.
- Final validation passed 1,155 non-ignored all-features Rust tests, strict
  all-target Clippy, formatting, diff checks and 21 tensor checks. The 27 opt-in
  Rust tests remain separate. This includes the ten rail progress cases in the
  all-eleven-pack fixture; the first failing full run is not reported as a pass.
- Focused private IBus passed again after the `nn` fix in default and inline modes, retaining the old
  Japanese cases and adding three sentence-progress and three conflicting-tail
  workflows plus the `nn` consonant transition, with numeric adoption, exact
  spelling undo and single Enter commits.
  Four focused GTK/XTest workflows passed, including new adopted-word + Space
  + `ga` sentence selection/undo and observed exact editor saves for `予定` and
  `準備`. Final owned editor artifacts: `/tmp/suzaku-app-qa.G0s3jy` (the earlier
  pre-`nn` run remains at `/tmp/suzaku-app-qa.klFSAZ`).
- This round does not rerun full IBus, full 89-workflow GTK, personal installation,
  physical keyboard, native Wayland or live-model quality acceptance. It does
  not infer readings of unknown Kanji in sentences (`予定がkima`), perform full
  morphological analysis, scan arbitrary history or extend the Japanese
  256-scalar local window. Version, dependencies, personal input source and
  service installation remain unchanged; no commit or push is performed.

### Unreleased — Gradual Japanese everyday input (2026-10-04)

- Japanese now begins a bounded expansion alongside the English/Chinese core.
  Append 48 authored readings and 24 pairs of continuations: 74 readings,
  38 contexts and 75 continuation records in total. The original 26-reading
  fingerprint remains, and a new fingerprint freezes all 14 original contexts.
  All English/Chinese resources and recommended packs remain unchanged this round.
- Fix terminal `nn` before punctuation/non-Romaji text duplicating `ん`, recognize
  curly `n’` alongside `n'`, and accept `jya/jyu/jyo` aliases. ASCII-only case
  normalization protects unrelated Unicode such as `Ω`, `Σ` and `İ`; uppercase
  Romaji still works. Preserve the old `nn'` interpretation rather than leaking
  an apostrophe through the new terminal-n folding branch.
- Exact final readings after known prefixes now retain homophones:
  `watashihakanji` offers `私は漢字` and `私は感じ`. Known adopted spellings,
  including `ニホンゴ`, can precede partial Romaji (`wobenky` → `を勉強`)
  without replacing that spelling. Prefix matching is allocation-free and bounded;
  arbitrary unknown prefixes, digits and emoji are not skipped to find a suffix.
- Independent daily tests cover complete/partial Romaji and Hiragana, uppercase,
  first-page words/sentences, original text, exact single commits and undo.
  Typed missing/error/timeout/503/empty providers cover the new vocabulary without
  pretending to be live-model evidence. Full-pack tests check new Japanese words
  alongside the existing rail collection. New private IBus and GTK vocabulary
  scenarios cover actual key delivery and editable adoption; their execution
  results are recorded below, separately from test-source coverage.
- Initial red tests reproduced lost suffix homophones, failed adopted Katakana
  completion and repeated `ん`. A data test additionally assumed literal input
  must be on page one; `as` legitimately retains that choice on the next page.
  The test now searches the full list only for Literal, while words and sentences
  still require page one for complete/specific spellings. The next run exposed
  the same overbroad assumption for a single Kana (`あ`); those broad prefixes
  instead require reachability within the bounded list, retaining old word ranks.
  A native keyboard case explicitly selects the later literal row. Logs and
  retained failures: `/tmp/suzaku-japanese.3vStYH/`.
- Final validation passed 1,147 non-ignored all-features Rust tests, strict
  all-target Clippy, formatting and 21 tensor checks; 27 opt-in Rust tests remain
  separate. Default-mode full private IBus passed, including 88 EN/ZH workflows
  and the new Japanese suite (eight daily word/sentence routes, two homophones,
  adopted Katakana and later-page literal). The focused Japanese suite also
  passed with inline preedit; this is not an inline full-suite claim.
  Four focused Japanese GTK/XTest workflows passed with actual key delivery,
  observed editor buffers and exact saved commits, including uppercase `JYUNBI`.
  All new cases are also included in the default full vocabulary gate, now
  86 vocabulary cases plus three Chinese sentence-progress controls; that
  complete 89-workflow GTK gate was not rerun this round. No personal-desktop,
  native Wayland, physical-keyboard or live-model quality acceptance is claimed.
- This is not a complete morphological analyzer or arbitrary Kana/Kanji converter.
  The 256-scalar local/model budget, Japanese long-draft limitation, model interfaces,
  candidate capacities and Space-as-reading-separator contract remain unchanged.
  No personal installation, input source, dependency, version, commit or push is changed.

### Unreleased — Everyday objects bilingual fallback (2026-10-04)

- Append-only `daily_objects` data covers finding/placing belongings, borrowing
  and returning items, small requests, quantities and sizes. English adds 24
  contexts and 48 authored sentences, reusing existing vocabulary except seven
  explicit forms: `chairs/cups/mine/plates/scissors/tape/yours`. Chinese adds 64
  readings, 24 contexts and 48 continuations. Current totals: 6,124 English
  indexed forms / 497 contexts / 958 sentences; 2,367 Chinese readings / 491
  contexts / 980 continuations. Japanese and recommended pack contents are unchanged.
- Vocabulary remains independent JSON and a model-unavailable fallback, not a
  replacement for open-ended generation. No decoder/model branches, candidate
  capacities or index budgets change. New snapshots freeze the previous 15
  English layers' ranks, all 473 contexts/910 sentences and the previous 2,303
  Chinese readings/467 contexts; every older snapshot remains in place.
- Independent fixed expectations cover all new expressions, both sentence
  branches, partial/separated Pinyin, case/apostrophes/spacing, long mixed
  prefixes, literal choices, exact commits and undo. Six new bilingual scenarios
  join typed provider-error fallback, native IBus and GTK/XTest vocabulary gates.
  Full-pack regression also checks new built-ins and the old cooking pack together.
- The first package regression caught a real new-data collision:
  `please pass me the` already belongs to the cooking pack. Only the new built-in
  context was changed to `could you pass me the`; the shipped pack and its
  `colander/spatula` choices remain intact. Logs, including the original failed
  run, are retained in `/tmp/suzaku-vocab-objects.7nYSBX/`.
- The first GTK full-vocabulary run stopped before delivering `There's a spare ch`:
  its typing fixture explicitly rejected uppercase ASCII. The helper now sends
  uppercase letters through the existing physical Shift/key press/release path;
  lowercase, digits and supported punctuation retain their old mapping, and
  unsupported characters are still rejected. The uppercase scenario and exact
  text assertions remain unchanged. A display-free mapping check verifies this
  fixture correction; the original failure and owned QA artifacts are retained.
- Final source validation: 1,138 non-ignored all-features Rust tests, strict
  all-target Clippy, formatting and 21 functional-tensor tests passed. The 27
  opt-in tests remain distinct from that Rust count. Default and inline-preedit
  full private IBus gates passed, each including 88 bilingual vocabulary
  word/sentence adoption/undo/continuation/commit workflows. The default gate
  still emitted the previously investigated IBus invalid-sender GIO warning but
  completed successfully; this data change does not claim to fix that dependency
  issue. Source fingerprints and evidence are updated without raising scores.
- After the fixture correction, the full isolated GTK editor vocabulary gate
  passed both mixed-language partitions: 41 vocabulary cases plus three Chinese
  sentence-progress controls in part 1, and 41 vocabulary cases in part 2 (85
  workflows total). This includes the uppercase English example and all six
  added bilingual cases, with real XTest delivery, observed editor buffers and
  exact saved word/sentence commits. The original per-session deadlines and all
  assertions remain unchanged. Fourteen editor-observer unit checks also passed.
  Xvfb/XTest is not a physical-keyboard, native Wayland or personal-desktop test;
  no live-model quality, package installation or GPU visual acceptance is claimed.
- This source expansion does not change the personal installation, version or
  desktop input source. Rebuilding/reinstalling is needed to use the compiled-in
  additions on the desktop; no release, commit or push is part of this round.

### Unreleased — Prose boundaries and consistent candidate paging (2026-10-04)

- English mode now completes words and authored sentences after explicit prose
  boundaries `—，。！？；：、`, without requiring an extra ASCII space. Examples:
  `前文，hel` → `前文，hello` / `前文，hello, how are you?`, and
  `说明—please sen` → `说明—please send` / `说明—please send me the details.`.
  Exact prefixes, case and spacing remain intact. Word, sentence, committed-context
  and long-draft paths share a linear boundary scan; ASCII URL/path/identifier
  syntax prevents a punctuation cut from exposing a fabricated natural-language
  suffix. The 160-scalar context and 256-scalar local/model budgets are unchanged.
  Final review caught repeated scanning of already-finished session history;
  the scan now starts at the current window's containing whitespace-delimited
  token. Structural tests exclude old history from the scanned slice, and 350
  boundary combinations compare it with the initial full-scan semantics. An
  unbroken token still retains its complete syntax for conservative URL protection.
- English adoption followed by an em dash retains pending preference feedback
  until explicit commit; undo still reverses it. ASCII hyphens, en dashes, URLs
  and identifiers do not become word boundaries for preference learning. This
  changes neither vocabulary resources nor model/provider coupling. Generated
  model suffixes with CJK punctuation remain whole sentence candidates, not
  automatically projected word candidates.
- IBus PageUp/Down, home-row Alt+H/L and IBus page events now select the adjacent
  page's first row, matching native panel arrows. Unavailable pages are inert:
  selection, revision, adoption undo and in-flight predictions remain unchanged.
  Draft page keys remain consumed; empty/private/unfocused targets retain the
  existing pass-through behavior. Row navigation and explicit adoption are unchanged.
- Red tests established missing mixed-prose completions, lost `hello—world`
  preference feedback, and first-page PageUp changing native revision. The new
  native fixture initially assumed a settings file already existed; it now saves
  the loaded default settings when starting fresh. A new test also incorrectly
  demanded typed sentence candidates from the short legacy nonmixed API; it now
  respects that existing untyped-word contract, while IBus and both long-draft
  modes still require first-page words and sentences. Original failures and
  subsequent validation logs are retained in `/tmp/suzaku-input-ux.6wkCJf/`.
- Final source validation: 1,126 non-ignored all-features Rust tests passed,
  with 27 native/opt-in tests kept separate; strict all-target Clippy, formatting,
  23 native-fixture diagnostic tests and 21 functional-tensor tests passed.
  Default and inline-preedit complete private IBus gates both passed on the final
  source, including the new EN/ZH three-entry page checks and four mixed-prose
  word/sentence adoption/undo/Space/exact-commit workflows. This is synthetic
  native protocol coverage, not physical keyboard, GPU redraw or real-model
  quality acceptance; those independent UI/installation gates were not rerun.
  The tensor source fingerprint is updated without increasing maturity scores.
- The earlier dependency crash investigation is parked, not declared fixed.
  No personal input source, installation, system dependency or version is changed.

### Investigation — IBus daemon abort recovered from the original crash (2026-10-04)

- Recovered the original Apport report at `/var/crash/_usr_bin_ibus-daemon.1000.crash`.
  Its 2026-10-03 21:57:46 +08:00 timestamp, daemon PID 2497370, parent fixture
  PID 2497361 and private `suzaku-sync-qa.NUQA9k/ibus.sock` address match the failed
  inline gate. Report SHA-256:
  `4f6da2c2944ba735473c638d2a9344f845cbaaa814e3aa5972ca58a3cd7bbd4b`.
  This establishes a daemon SIGABRT, not merely a client disconnect, OOM kill or
  outer test timeout. It does not imply that the user's desktop daemon crashed.
- The exact GIO Build-ID `a9791477ead64658f8936bdcc9e63a5d3f02a4f0` debug symbols
  confirm `call_in_idle_cb(user_data=0x0)`, `invocation=0x0`, at
  `gio/gdbusconnection.c:5474`. The assertion is
  `vtable != NULL && vtable->method_call != NULL`. Core-resident diagnostic text
  also retains the earlier `_g_dbus_method_invocation_new` sender-name validation
  failure. Thus an invalid non-null sender caused construction to return NULL;
  scheduling that NULL invocation led to the later assertion and daemon abort.
  The worker had already returned to its event loop: the actual sender bytes,
  method and corruption origin cannot be reliably recovered from this core.
- Scope: Ubuntu 26.04, IBus `1.5.34~rc2-1`, GLib `2.88.0-1ubuntu0.1`.
  This is not the Ubuntu 24.04 CI baseline. Official GLib
  [dispatch source](https://github.com/GNOME/glib/blob/2.88.0/gio/gdbusconnection.c)
  and [invocation construction](https://github.com/GNOME/glib/blob/2.88.0/gio/gdbusmethodinvocation.c)
  explain the observed failure chain; matching symbols were downloaded only into
  a private temporary directory, not installed as system packages.
- Still a hypothesis: the IBus worker's
  [sender assignment](https://github.com/ibus/ibus/blob/1.5.34-rc2/bus/dbusimpl.c#L1554)
  borrows the connection name while
  [connection destruction](https://github.com/ibus/ibus/blob/1.5.34-rc2/bus/connection.c#L80)
  can release it after removing the filter. GLib documents that filter removal
  does not wait for an already-running callback. However, the sender setter also
  validates before copying; proving this particular race requires observing the
  narrow lifetime window, not merely finding the static code pattern. No evidence
  establishes that the separately published engine-request cancellation fix is
  the same bug, or that a system upgrade alone resolves this failure.
- Diagnostic results: a no-Suzaku private IBus control survived 600 connection
  open/close cycles and 38,400 valid no-reply ListNames requests. The unchanged
  complete inline gate passed again, including N45/N44. These are negative
  reproduction results, not proof of a fix. Two temporary attempts to repeat N45
  on one bus stopped at iteration 2 with missing panel content-type events while
  the daemon remained alive; adding an inter-case drain did not resolve that
  harness-reuse limitation. Neither reproduced the historical daemon abort.
- Logs, temporary diagnostic drivers, matching symbols and the privately unpacked
  crash remain under `/tmp/suzaku-disconnect-investigation.TDhKk6/`. Raw core and
  environment data are not added to the repository or uploaded. The initial
  diagnostic-run approval timed out; the permitted retry executed normally.
  Next useful experiment is instrumented/ASan validation of sender ownership on
  a disposable upstream daemon, not changing product sleeps or suppressing errors.
  No production code, dependencies, personal input source, installation or version
  was changed. Ordinary Rust/Clippy and default-mode full gates were not rerun.

### Unreleased — Native recovery fixture diagnostics and cleanup

- Investigated the previous inline N45 connection loss. The original run discarded
  `ibus-daemon` stderr, and a failed panel-name release replaced the first engine
  query assertion. The surviving evidence cannot distinguish daemon termination
  from a single client disconnect; no production root cause is established.
- Keep daemon stderr and unbuffered Python output in the gate log. Before teardown
  changes process status, record the phase, local connection flags, daemon PID/exit
  status and the last eight owned children. No diagnostic D-Bus RPC is sent and
  full child arguments are not logged. Broken observation/stderr cannot hide the
  original error; this is a test-fixture diagnostic, not new product telemetry.
- N45 now owns and retires its delayed GLib source IDs, disconnects the panel
  handler and cancels remaining callbacks before the next recovery workflow.
  This replaces the old fixed 120 ms cleanup pump, not the 350 ms restoration
  stability check. Every cleanup stage is attempted, preserving the first failure
  and attaching later errors. PASS is printed only after cleanup succeeds.
- PyGObject can swallow asynchronous callback exceptions. Save the first callback
  exception and explicitly check it in the probe wait, stability loop and cleanup;
  bound additional error notes. Recheck every switch ACK after the stability loop
  so a late false result cannot pass merely because the engine was already right.
- Validation: 23 isolation/cleanup/diagnostic Python tests and six real GLib/C
  signal-lifetime tests passed, including callback failure and cancellation.
  Both complete default/inline private IBus suites passed, including N45/N44;
  neither reproduced the old disconnect. Shell syntax, ShellCheck, Python syntax,
  diff checks, 21 inventory tests and the refreshed source digest passed. Logs are retained in
  `/tmp/suzaku-recovery-audit.DwfJcp/`; the previous connection-loss log remains in
  `/tmp/suzaku-long-chain.WpURFn/ibus-inline.log`.
  The early scoped inline recovery run also passed. The initial bare `shellcheck`
  invocation was unavailable on PATH; validation used the already-installed
  `target/linux-lint.hijeqZ/root/usr/bin/shellcheck`, with no package download.
  No production Rust/C, personal installation/input source, model, vocabulary or
  version changed. This round does not rerun the ordinary Rust/Clippy suite or
  claim physical-keyboard, GNOME/Wayland, remote CI or release acceptance.

### Unreleased — Exact local-window boundary

- Follow-up on F64/F17/F18: the 256-scalar local-tail search did not inspect the
  separator immediately before a full-sized tail. Chinese could lose all local
  conversion for an otherwise decodable 256-character reading; English could
  discard the first complete word and lose its authored sentence continuation.
- Inspect one extra boundary scalar, then leave that scalar in the frozen prefix.
  The actual decoder window remains at most 256 Unicode scalars. Do not change
  the last-Han/CJK-prefix freezing policy, split protected tokens, normalize the
  preserved prefix or enlarge the whole-draft model/transport limits.
- Recorded red tests independently reproduced Chinese missing conversion and
  English missing sentence context at exactly 256; their short and over-budget
  controls passed. Added tests cover 254/255/256/257 boundaries, both candidate
  policies, Unicode/whitespace prefixes, exact commits and undo, protected tokens,
  and a valid 8,192-byte draft whose expanded conversion must be filtered intact.
  Controlled-provider tests retain the long-draft no-request check and a positive
  exact-256 short-draft request after shortening; no real model is called.
- The private IBus fixture adds 14 compact boundary workflows: owned full-text
  replacement or a final real host key event, word/sentence adoption, exact
  Backspace restoration and one full-payload Enter commit. A 257-scalar reading
  remains literal; English may complete its final word but not reuse frozen
  phrase context, including on later candidate pages. This is not physical-keyboard
  or personal-desktop acceptance, and does not require a personal installation.
- The 38 targeted long-draft/English-window/prediction tests passed after allowing
  the prediction suite's private local endpoint. The first sandboxed attempt hit
  `PermissionDenied` in an existing endpoint fixture; no assertions were relaxed.
  The subsequent complete all-feature Rust run passed 1,116 ordinary tests;
  27 opt-in gates remain separately enabled, not implicitly passed.
  Default private IBus passed the complete suite, including all 14 new boundary
  workflows. The first inline run passed those workflows and later input/host
  restart checks, then its existing IBus connection closed during the final N45
  password probe. The engine query failed, followed by the panel-name release;
  this was not the outer 120-second timeout. The unchanged isolated N45/N44
  recovery gate and an unchanged complete inline rerun both passed. Both final
  preedit modes include all 14 new boundary workflows. No cause of that connection
  loss is established; the first failure remains in `ibus-inline.log`, not erased
  by the passing `ibus-inline-recovery.log` and `ibus-inline-rerun.log`.
  Strict all-feature/all-target Clippy, formatting, diff checks, the 21 inventory
  tests and the refreshed source-digest check passed. No hardware/GUI acceptance,
  reinstall, packaging, version change, commit or push was performed this round.
  Logs, including both independent red tests, are in `/tmp/suzaku-long-chain.WpURFn/`.
  No vocabulary data, model provider, version, personal input source or install changed.

### Unreleased — Pointer deltas and English preference boundaries

- Follow-up from the sparse inventory, along F60/F36/F40 and F66/F16: signed-zero
  pixel-wheel and pinch events previously became ±1 through `signum`, causing
  horizontal/no-motion gestures to page candidates or resize the panel. Nonfinite
  deltas could also trigger actions or contaminate the settings scroll position.
  Check the original vertical value before taking its sign/narrowing precision;
  keep finite line-wheel magnitudes and existing nonzero gesture-phase behavior.
- The production event dispatcher now has 70 inert-event and 28 valid-event cases
  in the existing private native-action gate, covering candidate pages, Ctrl-wheel
  zoom, pinch and settings. These dispatch synthetic winit events inside owned
  Xvfb windows; they are not physical touchpad/touchscreen acceptance.
- English `hel -> hello` adoption no longer teaches that word when subsequent
  typing makes `hello.com`, `hello:world` or another attached period/colon token.
  Sentence endings, whitespace, closing punctuation and CJK separators retain
  their existing learning behavior. Canceled pending choices do not resurrect
  after deleting back to the old spelling; confirmed feedback still has undo.
  This is a choice-lifecycle guard, not a dictionary/parser dependency or new
  persistent cache. The private IBus fixture also checks ten token/punctuation
  continuations with exact commits and no learning while typing.
- Before the fixes, two ordinary gesture tests and the private native-action
  dispatcher gate failed; the new English preference regression recorded one
  erroneous learned entry for `hello.com` while its punctuation controls passed.
  Reproduction and validation logs are under `/tmp/suzaku-chain-audit.Vwd7sH/`.
  No personal installation, input source, vocabulary, model or version is changed.
- Validation: 1,110 ordinary all-feature Rust tests passed; 27 opt-in gates remain
  separately enabled, not implicitly passed. The updated private native-action
  gate passed all 70 inert and 28 finite-event checks, including real separate
  settings-window dispatch. Both complete private IBus preedit modes passed the
  ten English continuation cases and existing input/lifecycle/model-fixture checks.
  Real GTK/IBus/XTest candidate workflows passed 26 cases per default/synchronous
  client transport (52 total), including paging, word adoption/undo and exact long
  English/Chinese candidate clicks. Strict all-feature/all-target Clippy, formatting,
  diff checks, all 21 inventory tests and the refreshed source digest passed.
  Application fixture artifacts remain in `/tmp/suzaku-app-qa.KFvSY9/` and
  `/tmp/suzaku-app-qa.efxBx0/`; these owned X11 fixtures are not personal desktop tests.
- Retain intermediate diagnostics: the first ordinary run could not bind its
  fixture endpoints under the sandbox; the permitted local-fixture rerun passed.
  The settings positive control initially failed because the probe rendered the
  main window, which deliberately excludes settings. The fixture now opens a real
  settings window with a scrollable viewport and retains its nonzero-range and
  bidirectional assertions. A missing test-only enum import briefly blocked the
  first inline-mode attempt before it ran; the corrected compile and gate passed.
  Private Xvfb software-renderer DRI3 and IBus portal startup warnings are retained
  in logs; these are not proof of physical GPU/desktop acceptance.

### Unreleased — Architecture/function/implementation maturity inventory

- Preserve F01–F59 and index nine existing cross-cutting capabilities as F60–F68:
  native paging, caret placement, bottom layout, automatic platform layout, long
  drafts, payload budgets, preference frequency, resource decoupling and shortcuts.
- `docs/functional-tensor.json` records 10 architecture domains, 68 functions,
  47 scoped implementations and 77 sparse relationships (308 maturity coordinates).
  Implementation, regression, real-environment acceptance and delivery readiness
  remain separate ordinal scores; unknown is null, never an implied zero/pass.
- The read-only `scripts/functional-tensor.py` validates references, evidence,
  paths, score constraints and a digest of the declared implementation/test files;
  it can slice by architecture/function/implementation or export COO records.
  The network document explains the rubric and retains historical evidence.
- This is a documentation/data inventory, not a product behavior change. Historical
  source-build/Xvfb results, personal installations and releases are not promoted
  to current dirty-snapshot acceptance. No new Cargo/GUI run, installation,
  remote CI inspection, version change, commit or publication is implied.
- Inventory validation passed 21 isolated Python tests, all 68 unique function IDs,
  both identical Mermaid projections, direct documentation links and source-digest
  checks. Interactive slices and evidence disclosure were checked at 736/320px.
  Linux package documentation now includes the JSON inventory; shell syntax and
  static link checks passed, but packages were not rebuilt or installed this round.

### Unreleased — Input and offline-pack boundary fixes

- Pinyin tone digits now terminate before paired ASCII/CJK aside punctuation and
  Chinese em dashes. Numeric literals, decimals, versions, times and ranges retain
  their digits; conversion, original-text selection, exact commit and undo are covered.
- English contexts and phrase endings use startup-cached canonical keys for case,
  spacing and straight/curly apostrophes. Equivalent appended contexts keep the first
  authored entry. Sentence-only contractions are indexed and completed as whole words,
  preserving the typed prefix and existing vocabulary ranks.
- Offline registry records retain raw JSON until strict typed decoding, rejecting
  duplicate fields instead of silently using the last value. Startup isolates only
  damaged records; listing/mutations report corruption without overwriting the file.
  This enables the existing `serde_json/raw_value` feature, without a version change.
- Short-draft pack candidates now share the native byte/frame budgets already used
  for long drafts. Oversized alternatives are filtered from the actual candidate list,
  never truncated only in the mirror; literal input and rendered commit indices stay
  aligned. Model merges apply the final byte budget after preference ranking.
- Native numbered candidate cards commit the full text with one click even when
  their label is truncated. The independent editor keeps its existing first-click
  scrolling preview; stale-revision and duplicate-release guards remain in place.
- Independent `input_edge_audit_{chinese,english,packs,budget}` regressions cover these
  boundaries, including legal Unicode/JSON-escaped long entries and single-row limits.
  The initial failing reproductions are retained separately from validation results.
  No dictionary data, protocol limits, personal installation or version is changed.
- Local validation on 2026-10-03 passed 1,104 ordinary all-features tests (27 opt-in
  tests remain separate). After the final native-click change, all 228 ordinary panel
  tests, the expanded private native-action test and strict Clippy passed again.
  Both IBus transports of follow-caret/bottom/auto passed 26/33/36 workflows each:
  190 real private GTK/IBus/XTest workflows, including all three long-pack cases.
- First runs are retained in `/tmp/suzaku-input-audit.jMX1kg/`: regression testing
  caught an empty-list fallback and a test's incorrect assumption about the IBus
  12-candidate convenience switch. GUI failure persisted after strengthening the
  undo geometry-readiness check, exposing the native first-click-preview bug; its
  independent mouse/touch red test then passed after the guarded production fix.
  No failed action is retried, no deadline is extended, and these source-build gates
  do not establish personal GNOME/Wayland or physical-touch acceptance.

### Unreleased — Everyday social fallback

- Adds a separate `daily_social` English data layer and append-only Chinese readings for
  social check-ins, listening/support, invitations and polite declines. Both languages add
  24 contexts and 48 authored sentences; Chinese adds 64 readings.
- English adds only four indexed forms (`tiring`, `quiet`, `cafe`, `shall`), reaching 6,117
  indexed forms, 473 contexts and 910 sentences. Chinese reaches 2,303 readings,
  467 contexts and 932 sentences. Earlier ranks, homophone order, kinds and separator flags
  remain unchanged; additional fingerprints lock all pre-existing contexts and wording.
- Fixed-expectation tests cover offline first-page word/sentence choices, partial spellings,
  exact commits/undo, literal spacing/case/apostrophes and continued long drafts. Six added
  GTK scenarios exercise physical spelling/adoption/Space and saved commits; the full gate
  contains 79 workflows split into two mixed-language sessions with unchanged deadlines.
  Synthetic unavailable/timeout/HTTP-error/empty-model outcomes cover the new phrases too.
  These are finite authored expressions, not live message access or a model-quality claim;
  personal installation, Japanese resources and optional packs are unchanged.
- Local validation on 2026-10-03 passed 1,091 ordinary all-features tests (27 opt-in tests
  remain separate), strict Clippy, formatting checks and the complete 79-workflow private
  GTK gate (41 + 38). New phrases were actually selected, undone, continued with Space
  and saved exactly. The first language-only run caught an old aggregate count assertion;
  only its measured totals were updated, retaining every historical rank/content fingerprint.
  Private portal inhibition warnings remain visible; this is source-build validation, not
  a personal installation, native Wayland acceptance or real model-quality evaluation.

### Unreleased — Everyday communication and coordination

- Appends a model-independent `daily_coordination` English layer and Chinese daily phrases
  for clarification, confirmation, polite requests, sharing messages and coordinating help.
  Both languages add 24 contexts and 48 authored sentences; Chinese adds 64 readings.
- English reuses the existing vocabulary except for `hand` and `middle`, reaching 6,113
  indexed forms, 449 contexts and 862 sentences. Chinese reaches 2,239 readings,
  443 contexts and 884 sentences. The released 13 English layers and 2,175 Chinese readings
  are protected by additional rank/order fingerprints; earlier snapshots remain unchanged.
- Extends fixed-expectation word/sentence, literal-prefix, long-draft and unavailable-model
  regression coverage, plus six real GTK input scenarios and a physical consecutive-word
  continuation through `帮我看看` / `有没有`. At that stage the complete vocabulary gate
  contained 73 workflows in two mixed-language sessions with unchanged per-session deadlines.
  Native HTTP 503/deadline checks also cover the new English/Chinese phrases. An explicit
  `SUZAKU_NATIVE_QA_BIN_DIR` override selects installed host/probe/tool binaries; source-built
  panel tests remain distinct from the installed panel's application checks.
  These are finite fallback expressions, not live message access or model-generated suggestions.

### 0.8.1 — Native candidates and everyday bilingual fallback

- Adds optional English/Chinese study-writing, cooking-preparation, travel-lodging and team-work
  packs, bringing the bundled catalog to eleven collections. The eight new packages are version
  1.0.0 and contain 240 explicit English forms, 144 Chinese readings and 256 authored sentences,
  before built-in deduplication.
- Optional packs leave existing embedded vocabulary, prior ranks, Japanese data, decoder/model
  contracts and budgets unchanged. The new JSON can also be installed by the released 0.8.0 CLI;
  its existing catalog does not gain the new exports until the tool is rebuilt/upgraded.
  Nothing is auto-installed.
- Adds candidate-quality and catalog/source/export parity regressions; extends the native IBus
  pack fixture and Linux distribution checks to the new collections. See
  [vocabulary data](lexicons.md) and [pack usage](../../../linux-packaging-data.md#离线词库包与制包-sdk).
- The travel/work follow-up retains the old meeting-minutes and acceptance-standard continuations,
  adding more specific contexts instead. Independent enable/disable checks keep themes opt-in;
  generated phrases neither read bookings/project records nor perform external actions.
- Adds a private GTK3 per-key gate for the earlier desktop draft-check failure: stable real
  input contexts, exact first/repeated keys, bilingual adoption/undo/commits, language chords,
  field changes and companion focus. CI runs default and forced-sync IBus transport. This
  improves diagnostics and coverage; it does not establish a fix for the GNOME/Wayland failure.
- Completes that gate's tray fixture: an owned StatusNotifierWatcher lets the real panel
  register its menu, and the tenth workflow activates through that menu from a real private
  XKB engine before switching Chinese to English. Menu readiness is observed after one
  AboutToShow, without repeating activation or input. Personal desktop acceptance remains open.
- Fixes a separate tray-activation visibility race: automatic preparation is published when
  the tray accepts activation, before queued refresh/switch work, and never marks the active
  draft as manually hidden. A first native draft arriving before preparation remains visible;
  delayed worker preparation/completion cannot override later explicit Show/Hide. Busy or
  disconnected requests do not prepare visibility.
- Opening settings or editing the seed transfers an automatic popup to explicit visibility;
  empty/unfocused/disconnected native snapshots no longer close that interaction or its window
  after editing finishes. Late native drafts cannot overwrite local text while the window-focus
  event is pending. Native tool tabs still update/auto-hide, and invisible snapshots still clear
  mirrored content. These fixes do not establish the cause of the earlier personal-desktop
  synthetic-key failure.
- Defaults to the custom Suzaku candidate surface once it has actually presented a public
  native frame. A short host/context-bound lease suppresses only IBus lookup/auxiliary UI;
  hidden, folded, occluded or locally edited panels relinquish it. UI-thread heartbeats and
  a 1.2-second host expiry after the last accepted renewal restore system candidates after
  stalls/crashes without another key (up to about 1.8 seconds from a UI stall).
  Passive snapshot subscribers do not suppress candidates, and display acknowledgements never
  change draft revisions, selection, model requests or commits.
- Fills a basic Chinese fallback gap with data-only readings for 强、厉害、很强、很厉害 and four
  authored continuations. Original 2,043 reading ranks are retained; full/separated Pinyin and
  adoption/spacing regressions stay independent of model availability.
- Adds everyday reactions, feelings, replies, meeting updates and rest/meal expressions to the
  default offline fallback. English adds 24 collocations and 48 sentences with just six new
  indexed forms; Chinese adds 64 readings and 24 contexts / 48 continuations. All eleven earlier
  English layers and 2,047 Chinese readings keep their original order and priority. Data-only
  additions remain independent of models and optional packs; index/candidate budgets are unchanged.
- Appends a `daily_needs` batch for food preferences, weather/outings and last-minute plans:
  64 Chinese readings and 24 contexts / 48 sentences per language. English reuses the existing
  index except for three explicit forms (tastes, dessert, road), totaling 6,111 indexed words.
  All twelve earlier English layers and 2,111 Chinese readings retain their ranks; this adds
  authored input expressions, not weather/menu/location services or model-specific behavior.

See the [0.8.1 release notes](../../../releases/0.8.1.md). Historical “unreleased” records below and
in linked audit guides retain their original development context; publication requires same-commit CI.

### 0.8.0 — Offline vocabulary packs and authoring SDK

- Introduces versioned, data-only offline packages independent of model providers. Language/topic
  collections can be browsed/exported, installed, replaced, enabled, disabled and removed through
  `suzaku_tool pack`. Built-ins stay available; conflicting contexts fail safely and damaged startup
  records are isolated. Limits bound file sizes, package counts and per-language indexing work.
- Freezes optional EN/ZH/JA vocabulary once at host/panel startup, keeping file I/O off the input
  path. Changes require restarting both processes; no live reload or settings-panel manager yet.
- Ships English/Chinese outdoors and Japanese rail collections plus a Python standard-library
  authoring SDK. SDK outputs are validated by the Rust tool and published without overwriting.
- Adds `digital`, `home` and `errands` built-in layers: 98 new indexed English forms, 237 Chinese
  readings and 128 / 128 authored English / Chinese sentences. Totals are 6,102 / 2,043 forms/readings
  and 718 / 736 sentences. Existing rank/order fingerprints, candidate and model budgets remain.
- Improves isolated validation on newer GLib/PyGObject: retains borrowed signal payloads until C
  dispatch returns, reuses accessibility observations only within one snapshot, and keeps Compose
  fixture rewrites inside private copies. These are test-harness fixes, not desktop keymap changes.
- Begins the required Linux Release asset policy: publish the exact clean source commit's `.deb`,
  `.tar.gz` and checksums only after that commit's CI and clean-container install checks pass.

See the [0.8.0 release notes](../../../releases/0.8.0.md) and
[pack lifecycle and SDK](../../../linux-packaging-data.md#离线词库包与制包-sdk).

### 0.7.5 — Bilingual sentence continuity and safer English context

- Adds an independent `clarity` vocabulary layer: 58 explicit English forms (70 indexed forms
  including sentence projections), 175 Chinese readings including the additional 再 homophone,
  and 80 authored sentences per language. Totals are 6,004 English forms and 1,806 Chinese readings;
  prior ranks, homophone order, Japanese data and budgets remain protected by existing fingerprints.
- Fixes N58: Chinese authored sentence suggestions retain the full matching progress across
  word adoption and verified Pinyin tails within the existing 256-character local window.
  Same-sound alternatives can supply a sentence without replacing the primary conversion or
  already adopted Han text. Literal spacing and exact adoption/undo/commit behavior remain.
- Fixes N59: English local collocations and sentences no longer cross real line/paragraph
  boundaries or normalize identifiers, domains, digits and clipped context fragments into words.
  Horizontal spacing, case, contractions and valid new phrases after protected text remain usable.
- Expands fallback checks to 44 authored scenarios per language and real GTK vocabulary checks
  to 42 workflows, including Chinese multi-word sentence progress. Native modes each include
  16 actual loopback HTTP 503/deadline cases, three N58 workflows and eight N59 workflows.
  The basic GTK gate adds two physical English boundary/edit-recovery workflows.

See the [0.7.5 release notes](../../../releases/0.7.5.md),
[Chinese sentence-progress audit](../../../bug-audit-sentence-progress-2026-09-27.md) and
[English context audit](../../../bug-audit-english-context-2026-09-28.md).

### 0.7.4 — Reliable model fallback and broader bilingual vocabulary

- Adds three independent fallback vocabulary layers: 658 explicit English forms, 488 Chinese
  readings and 272 short sentences in each language. The English index grows to 5,934 forms;
  Chinese reaches 1,631 readings. Old base ranks, homophone order and Japanese data are preserved.
- Covers everyday clarification, work/travel, time arrangements, shopping/after-sales and common
  verb forms. Local candidates appear immediately with or without a model; this is bounded authored
  fallback, not open-ended generation, a downloaded corpus or runtime dictionary import.
- Fixes N57: a full model response could discard a learned local sentence before applying its
  preference bonus. Ranking now precedes the final cutoff within the existing bounded merge pool;
  final capacity, word/sentence quotas, typing anchors and explicit selection locks stay unchanged.
- Extends offline regression cases to 36 per language, real GTK vocabulary workflows to 36, and
  actual HTTP 503/deadline cases to 12 per native mode. Tests retain literal spacing, adoption undo,
  continued drafts and exact commits without changing the original suite deadlines.

See the [0.7.4 release notes](../../../releases/0.7.4.md),
[fallback vocabulary record](../../../ibus-candidates.md#模型不可用时的本地兜底词库) and
[N57 preference/model audit](../../../bug-audit-preference-model-2026-09-27.md).

### 0.7.3 — Vocabulary resources and in-memory candidate preferences

- Adds two rounds of authored everyday English/Chinese vocabulary: 5,251 indexed English
  forms, 1,143 Chinese readings, 238 English and 256 Chinese sentence examples in total.
  Existing spelling, spacing, literal choices and word/sentence quotas remain protected.
- Moves English, Chinese and Japanese vocabulary into versioned embedded JSON resources.
  The data interface is independent of decoders, native hosts and model providers; parsing
  and indexing happen once per language. This is not runtime import or hot reload.
- Adds a bounded frequency cache independent of dictionary/model implementation. Confirmed
  choices adjust existing IBus candidates; editable adoptions wait for final submission.
  Canceled, undone, private or edited-away choices do not learn. English identifier/word
  boundaries are checked, and asynchronous model refreshes do not stack bonuses.
- Preferences contain salted fingerprints and decaying counts in memory only; the tray can
  clear them, and host restart forgets them. No history file or input-thread persistence is added.
- Adds a real GTK vocabulary workflow suite and connects it to CI. Native preference checks
  cover numeric, Shift+Enter, Space and companion adoption, undo, privacy, focus and clear.

See the [0.7.3 release notes](../../../releases/0.7.3.md), [vocabulary contract](lexicons.md)
and [candidate preference scope](../../../ibus-candidates.md#偏好频率缓存).

### 0.7.2 — Draft-preserving language shortcuts and responsive settings

- Ctrl+Shift+Space toggles English/Chinese in a normal, focused IBus field, retaining the
  latest draft after persistence succeeds. Empty drafts and both shortcut profiles are supported;
  Japanese switches to English. Held keys remain one-shot, including early modifier release.
- N56 moves settings reads, writes and file sync out of the input loop and shared session lock.
  A single worker stages the change; publication validates the request lifetime, deadline and
  settings baseline. Canceled jobs never publish late, and a busy worker cannot multiply.
- Pending language gestures are canceled by focus, commit, clear, privacy and Compose boundaries.
  Save errors keep the old language and draft. Physical modifier presses preserve pending accents.
  F1 exposes the localized shortcut reference; no global bindings or arbitrary rebinding are added.
- The isolated keyboard gate grows to 49 groups; the controlled slow-I/O gate checks 9 settings
  cases plus 10 keyboard-language cases. Historical release failures are not attributed to this fix.

See the [0.7.2 release notes](../../../releases/0.7.2.md), [shortcut reference](../../../shortcuts.md)
and [N56 settings I/O audit](../../../bug-audit-settings-io-2026-09-27.md).

### 0.7.1 — Activation diagnostics and installation audit

- Private IBus tests preserve real CLI stderr and exit codes on activation/release failures,
  without changing production restoration logic or retrying failures until success. Dedicated
  checks reject desktop access, invalid scope, self-recursion and unrelated commands.
- A guarded repeat-test mode complements the complete native suites. The 0.7.0 CI failure
  did not reproduce in 130 repeated cycles; rerunning the failed job at the same commit passed.
  Its root cause remains unconfirmed, and that older run does not validate the new diagnostics.
- The 0.7.0 installation audit records 124 isolated application checks and 13 real GNOME
  input workflows, plus tray/service quit and reopen. Two desktop cases stopped at the focus
  guard remain incomplete; package metadata and documentation do not update the installed app.

See the [0.7.1 release notes](../../../releases/0.7.1.md),
[activation follow-up](../../../ci-activation-followup-2026-09-27.md) and
[installation audit](../../../install-audit-0.7.0-2026-09-27.md).

### 0.7.0 — Continuous word-to-sentence input

- N54 keeps an adopted Chinese phrase and its horizontal spacing in the bounded local window,
  preserving authored sentence choices before the next Pinyin input. Longest matches retain
  the complete phrase rather than falling back to a shorter suffix. See the
  [round-46 audit](../../../bug-audit-adopted-continuation-2026-09-27.md).
- N55 shares that match with the ordinary IBus mix: adopting Pinyin can shrink a draft from
  above 256 code points back within the short path without losing its sentence. Prefixes,
  whitespace, protected tokens and full-draft model limits remain unchanged. See the
  [round-47 audit](../../../bug-audit-continuation-threshold-2026-09-27.md).
- Bilingual native and real-editor checks cover threshold changes, Space, punctuation deletion,
  exact word/sentence undo and explicit submission. Controlled providers verify full-draft
  requests and stale-result rejection at the model limit; no model quality claim is added.
- The stock-popup fixture no longer assumes exactly nine English candidates. It checks every
  actual slot while still requiring a full first page and a partial last page. This fixes the
  0.6.9 CI fixture failure without reducing click or saved-text coverage.

See the [0.7.0 release notes](../../../releases/0.7.0.md) for verification and upgrade boundaries.
Historical audits retain their original test counts and publication/installation state.

### 0.6.9 — Vocabulary, long drafts and panel ergonomics

- The curated English index grows from 1,242 to 3,906 explicit forms; Chinese Pinyin grows
  from 98 to 602 entries. More authored collocations offer words and sentences together.
  A stable first-letter Pinyin index bounds matching work; ambiguous alternate conversions
  no longer crowd authored/model sentences off the first page. No downloaded corpus,
  personal learning, forced correction or model dependency is introduced.
- English and adopted-Chinese drafts beyond 256 code points retain bounded local tail
  completion, preserving the exact earlier prefix. The existing 8192-byte mirror text and
  65536-byte frame limits remain; fewer alternatives fit very long drafts. Model requests
  still use the unchanged 256-code-point limit. See the [round-45 audit](../../../bug-audit-long-draft-window-2026-09-25.md).
- Settings support visible Tab/arrow navigation, Enter/Space activation, Ctrl+F search and
  scroll-to-focus. Zoom targets are larger and separated, reset uses live scale, and an orb
  press begins WM dragging only after movement. Window titles omit user drafts and debug text.
  See the [installed ergonomics checks](../../../ergonomics-audit-2026-09-25.md); these are not full
  screen-reader or human-comfort acceptance.
- Regression fixtures now compare constant dictionary contents rather than addresses and
  compare runtime-report dispatch against fixed ready/unready states. Development instructions
  distinguish toolchain visibility, required feature flags and short Unix-socket fixture paths.

See the [0.6.9 release notes](../../../releases/0.6.9.md) for verification and upgrade boundaries.
Historical reports retain their original test counts and installation state; source publication
does not update the installed application or establish remote CI/package success.

### 0.6.8 — Bilingual candidate continuity and Linux QA

Includes audit rounds 40–44 and N50–N53. See the [0.6.8 release notes](../../../releases/0.6.8.md)
for validation and upgrade scope; a source tag does not update the installed application.

#### Strict real-editor save synchronization

- The 0.6.7 Linux CI stopped at a popup saved-document assertion. Local repetition also exposed
  a cleared editor buffer with old file contents. File bytes can change before the asynchronous
  editor save has finished; a following Ctrl+S may encounter a disabled Save action.
- Real GTK checks now observe only their owned editor PID/document and require exact buffer text,
  an idle save indicator and exact file contents. Only disposable editor preferences postpone its
  periodic draft autosave beyond the unchanged 240-second gate, avoiding a disabled Save action.
  Editor-only GTK animations are disabled so readiness checks do not wait for decorative fades.
  Each save still uses one real key chord, with no repeated input or relaxed text assertions.
  Fourteen deterministic barrier/scope checks and a real two-editor observation gate are in CI.
- This changes test synchronization, not Suzaku input routing, save behavior in personal applications
  or keyboard mappings. See the [round-40 audit](../../../bug-audit-editor-save-2026-09-24.md).

#### One-word English continuations before Space

- N50 classifies a single next word after a known complete English word consistently with the
  same continuation after a typed Space. `hello → hello world` is a word continuation, while
  longer phrases and punctuated sentences remain sentence candidates. Literal anchors stay put.
- Sentence-only model replies can now also supply that next-word choice before Space, using an
  exact prefix of the returned text and retaining the full sentence. Unknown/incomplete readings,
  identifiers, URLs and hyphenated tails are not split into invented word choices.
- The change is provider-independent and does not add vocabulary, auto-correction, automatic
  submission or new keyboard bindings. Chinese/Japanese algorithms remain unchanged. See the
  [round-41 audit](../../../bug-audit-english-next-word-2026-09-24.md).

#### Pinyin tone numbers at punctuation boundaries

- N51 consumes an optional Pinyin tone number before sentence punctuation or a closing quote/bracket,
  so `ni3hao3，shi4jie4！` converts to `你好，世界！` without leaking tone digits into the text.
  Punctuation and the exact raw-spelling candidate remain available; no automatic commit is added.
- Decimal/time separators followed by alphanumerics and numeric grouping commas remain literal,
  as do multi-digit numbers, fractions, operators and digits outside the existing 1–5 tone range.
  The current vocabulary and English/Japanese algorithms are unchanged. See the
  [round-42 audit](../../../bug-audit-pinyin-tone-punctuation-2026-09-24.md).

#### Exact local prefixes in model continuations

- N52 preserves the whole known CJK local-conversion prefix in provider validation and in both
  standalone/native candidate merging. Indentation, repeated spaces and Unicode horizontal spaces
  no longer disappear from a correctly prefixed Chinese model reply or break its bounded length check.
- Built-in HTTP providers reject prefix-losing replies instead of silently accepting trimmed text.
  English behavior, unconverted phonetic input, candidate budgets, model permissions and cancellation
  stay unchanged. Both protocols and synthetic native adoption/undo/Space/Enter flows are covered.
  See the [round-43 audit](../../../bug-audit-model-prefix-spacing-2026-09-25.md).

#### Pinyin continuation after long adopted drafts

- N53 fixes the offline decoder's 128-round cutoff within its existing 256-code-point input
  limit. Long literal prefixes and repeated syllables no longer hide the exact conversion or
  promote a guessed extension ahead of it. The bounded input determines the search rounds;
  beam width, vocabulary, ranking and maximum input length stay unchanged.
- Long Chinese/English adoption, exact undo, Space continuation and commit checks now cover
  both native entry routes and real GTK editor output. Shortening a 257-character draft restores
  conversion at 256; see the [round-44 audit](../../../bug-audit-long-pinyin-continuation-2026-09-25.md).

### 0.6.7 — Context-local shortcuts and literal boundaries in Chinese drafts

- A searchable Shortcuts settings page preserves the standard layout and offers opt-in QWERTY
  home-row IBus aliases: Alt+J/K navigate, Alt+H/L page, Alt+semicolon adopts without submitting.
  Focus-local F1 opens the reference; Ctrl+comma opens panel settings. No global key grabs.
- Shortcut preferences use acknowledged narrow native patches and configuration backups, with
  failure/conflict protection. Changing only the layout preserves input, selection, undo, Compose
  and prediction. Modifier/privacy/idle guards preserve application keys. See [shortcuts](../../../shortcuts.md).
- N49 makes physical candidate-adoption holds one-shot until release, retaining exact undo and
  immediate separate taps. Releasing a modifier first cannot turn held adoption into submission;
  navigation/text editing still repeat. See the [repeat audit](../../../bug-audit-shortcut-repeat-2026-09-24.md).
- Physical keyboard coverage now includes releasing selection keys in another real editor window,
  reusing the same key, exact undo and returning focus without replaying the old draft. The gate
  has 44 workflows; see the [focus follow-up](../../../bug-audit-shortcut-focus-2026-09-24.md).

- N48 keeps literal whitespace, quotes and non-Pinyin Unicode case around converted/adopted text.
  Only actual phonetic separators are consumed; line/paragraph boundaries are never syllable joins.
  Existing `ü`/`u:` and tone forms, `xi'an` disambiguation and literal fallback remain available.
- Word/sentence continuations retain literal horizontal padding. New paired native checks cover
  owned-prefix keyboard continuation and companion replacement, adoption/undo and exact submission.
  English input is a regression control; its algorithm and dictionary are unchanged.
  See the [literal-boundary audit](../../../bug-audit-chinese-literal-boundaries-2026-09-24.md).
  See the [0.6.7 release notes](../../../releases/0.6.7.md) for validation and upgrade boundaries.

### 0.6.6 — Bilingual input and model responsiveness

- Existing Chinese entries now match joined or correctly separated Pinyin, including unfinished
  readings, while preserving syllable boundaries and literal fallback. Paired Chinese/English
  quality suites and native word/sentence adoption, undo and continuation checks guard the core flow.
- Newer drafts cooperatively cancel obsolete connected local HTTP candidate/discovery requests;
  a single worker and the original total deadline remain. Blocking cloud/legacy calls still
  finish or time out before discarding results. Translation cancellation is unchanged.
- Compact, model-independent candidate prompts request two complete strings and reject request-field
  echoes. Translation restates its task and rejects lost question marks without changing the draft.
  Real CPU LLaMA still has default-budget timeouts and semantic limitations.
- Added isolated physical-keyboard/layout checks to CI and Firefox, VS Code and opt-in real-model
  workflows. These do not qualify hardware LEDs, native Wayland or every browser/editor.
  See the [0.6.6 release notes](../../../releases/0.6.6.md) for validation and release boundaries.

### 0.6.5 — Service retries and verified input-source recovery

- Newly registered host units retry every two seconds without exhausting systemd's start quota.
  Explicit stop still cancels retries; existing units need explicit re-registration to update.
- A panel owning the registered desktop host observes same-bus host replacement and can restore
  only a confirmed missing global engine. Newer valid choices win; IBus disconnection discards
  observation history. No application text is monitored and no old draft is replayed.
- Password diagnostics reset their own input purpose and destroy their synthetic context before
  bounded, read-back-verified restoration. Missing fallback input sources fail before switching.
- Added private daemon-loss, real isolated systemd and input-source recovery regressions. Explicitly
  authorized GNOME 46/X11 installation checks also pass with the same fixes before the version bump.
  See the [0.6.5 release notes](../../../releases/0.6.5.md) for validation and upgrade boundaries.

### 0.6.4 — Smaller build caches and test fixture cleanup

- Development/test profiles omit debug symbols and disable incremental compilation, matching CI.
  Ordinary dependency caching, assertions and overflow checks remain; release settings are unchanged.
- Theme-setting tests remove their freshly owned temporary directories when the fixture drops,
  including during unwinding. A regression verifies cleanup; personal settings are never targeted.
- Kotlin's local cache is ignored, and the contribution guide documents scoped cleanup and debugger
  overrides. No automatic user-cache deletion or input-rule change is introduced.
  See the [0.6.4 release notes](../../../releases/0.6.4.md).

### 0.6.3 — Bounded popup previews and clickable ordinals

- Candidate-area draft previews keep a suffix within 48 display cells and 160 Unicode code points,
  preventing tested unwrapped stock popups from extending beyond the screen. Drafts remain lossless.
- Superscript shortcuts now share the candidate text's click target, avoiding IBus 1.5.29's invalid
  separate-label indices without changing system files, candidate payloads or number-key adoption.
- Strict popup coverage includes 46 workflows, with 17 actual ordinal-glyph checks; another 21
  real GTK lifecycle workflows cover switching, privacy and process reconnection.
  See the [0.6.3 release notes](../../../releases/0.6.3.md).

### 0.6.2 — Candidate-area drafts and literal numeric input

- Default drafts stay in the candidate area/companion, not the application's preedit cache.
  Tested Chrome/Qt fields no longer commit them on focus changes, and cancelling a replacement
  preserves the original selection. Enter/candidate clicks remain explicit submission.
- With no draft, ordinary/keypad digits go directly to the application. Within a draft, number
  choices and Alt+digits retain their existing behavior; Space still continues writing.
- Opt-in inline preedit remains available, with complete empty updates for synchronous IBus
  cleanup. It retains the client's implicit-confirmation risk on focus changes.
- Real GTK/Chrome/Qt workflows and Unicode/long-draft boundaries have isolated regression coverage.
  See the [0.6.2 release notes](../../../releases/0.6.2.md).

### 0.6.1 — Input-target boundaries and safe continuous typing

- Independent panel sends cannot inject into PRIVATE fields. Privacy/bypass transitions invalidate
  old input targets, including brief round trips hidden by coalesced snapshots.
- Actual language changes and whole-draft cancellation reject delayed old sends and stale presses;
  same-language settings, Compose-only cancellation and ordinary editing remain continuous.
- Physical Enter, native candidate clicks and independent text sends end old input work after a
  successful commit. Revision-bound companion commits keep their acknowledged follow-up typing.
- Candidate-commit history remains exact within the same field; late model replies cannot restore
  canceled or committed drafts. See the [0.6.1 release notes](../../../releases/0.6.1.md).

### 0.6.0 — Native input state and exact model context

- Reselecting the current language preserves drafts, completion undo and pending Compose sequences.
- Repeating the current prediction switch or Tone preserves candidate selection and model results;
  configuration conflict checks, failed-save protection and explicit reloads remain enforced.
- Destroying the focused IBus engine without FocusOut ends its session and clears companion state.
  Late destruction or model results cannot affect a newer field.
- Native model context concatenates the exact candidate payloads, without the independent editor's
  automatic separators. Application output, editor spacing and continuous-drafting keys are unchanged.
  See the [0.6.0 release notes](../../../releases/0.6.0.md).

### 0.5.9 — Translation gestures and continuous candidate input

- Translation requests require a fresh gesture after the source, field or configuration changes;
  cancelling also invalidates a press that has not started a request yet.
- Screen-keyboard input after acknowledged tool/candidate operations starts from the resulting draft
  and waits for its authoritative revision. Newer local work and target/privacy boundaries remain protected.
- Intermediate empty snapshots no longer hide a companion with queued input or forget manual hiding.
- Selecting unchanged literal text publishes the new selection to IBus and the companion without
  rebuilding candidates or committing. See the [0.5.9 release notes](../../../releases/0.5.9.md).

### 0.5.8 — Lifecycle recovery and input-target boundaries

- Quit retries retain unfinished input-method restoration and queued host-start cleanup.
- Failed single-instance handoffs no longer open an unguarded extra panel. Coalesced native
  updates can wake the companion for a new field without overriding manual hiding in the old field.
- Voice/handwriting adoption gestures are cancelled when their native input target changes;
  source material remains available for a fresh click. Continuous drafting and explicit submission
  rules are unchanged. See the [0.5.8 release notes](../../../releases/0.5.8.md).

### 0.5.7 — Continuous input and Linux reliability

Completion/undo, tool insertion, settings recovery, confirmed model configuration, data restore
locks and Linux registration/packaging were hardened. See the [0.5.7 release notes](../../../releases/0.5.7.md).

### 0.5.6 — English completion and input reliability

Improved English completion, Compose/dead-key handling and native editing recovery, with functional
network audits and strict Clippy coverage. See the [0.5.6 release notes](../../../releases/0.5.6.md).

### 0.5.5 — Draft translation, clearer text and compact settings

- Declared numeric/decimal/phone fields bypass candidate shortcuts and panel injection.
  Screen-keyboard bursts retain unsent edits behind one acknowledged write; stable letter
  presses survive candidate refreshes. Uncertain writes never automatically replay across fields.
- English word/sentence continuation shares authored collocations through spaces and partial
  words. Long previews show the differing suffix without changing payloads; Ctrl+Backspace
  deletes a whitespace-delimited English draft word.
- Linux packaging declares keyboard runtime and Latin/CJK font dependencies. Clean Ubuntu
  container checks cover install/upgrade/remove; registration checks cover special paths and safety.

- **Settings → Appearance → Interface** selects the application's display language independently
  of input and translation languages. English, Simplified Chinese, Japanese, Korean, Spanish,
  French, German and Portuguese are bundled offline; **System** follows the locale environment
  with English fallback. Changes update panel/settings/tray immediately and survive restarts and
  settings backups. Search accepts translated and English labels; narrow layouts reflow longer
  labels. Drafts, candidates, model results and provider consent are unchanged. Raw system/service
  diagnostics retain their original wording. See [interface languages](../../../interface-languages.md).

- The panel's **文 / Translation** tool translates the current draft between English, Simplified
  Chinese, Japanese, Korean, Spanish, French, German and Portuguese. Choose **From / To**, then
  **Translate**; **Auto** detects the source. Read longer output with the page arrows and use
  **Use draft** to replace the editable composition, never to send it automatically.
  Translation uses the configured local/cloud provider with a separate 30-second deadline;
  cloud consent remains required. Source text, translations and navigation are session-only.
  Editing the source, changing language/context or reloading model settings discards stale results.
  See [translation behavior and limits](../../../translation.md).

- Settings are grouped into **Appearance**, **Input** and **Model** tabs. Search spans every tab;
  selecting a tab clears search and resets scrolling. Labels/options share aligned columns, the
  search field uses the available width, and the window fits the current page's content height
  while retaining scrolling on smaller screens. Category changes never modify saved IME options.

- **Settings → Appearance → Title Bar → Hide** removes the desktop window title bar from the panel and
  settings immediately; **Show** restores it. Suzaku's own drag regions and close buttons stay
  available. The choice survives restarts, settings backups and orb expansion. Existing profiles
  keep their title bars until changed; no GNOME-wide settings are modified.
- Borderless panels and settings now have transparent exteriors instead of a square pale
  backplate. Rounded cards retain their subtle shadow and unchanged controls. Both windows request
  alpha-capable native surfaces, including Linux/XWayland's inherited-alpha path; opaque-only
  drivers fall back to the theme background. Showing the system title bar restores its backdrop.
  On hybrid-GPU Linux laptops, an alpha-capable hardware adapter is preferred over an opaque-only
  adapter, with fallback if device initialization fails; software rendering is not forced for this.

- Panel and settings text now rasterizes at the glyph's physical display height, rather than
  shrinking a shared large bitmap. Pixel-aligned ink retains its native width and antialiasing;
  fractional layout advances and clipping stay intact, including at 90% zoom and higher DPI.
- A bounded, padded atlas caches multiple sizes of each character without stretching narrow
  letters or mixing neighboring glyphs. Zoom and raster eviction retain resolved fonts and stable
  layout measurements. Saved font, smoothing and zoom choices are preserved; system IBus popup
  rendering and global font settings are not changed.

### 0.5.4 Guardian themes, continuous input and service lifecycle

- Linux panel startup now starts the registered `suzaku-ibus.service` and waits for its IPC
  readiness without activating Suzaku. Activation retries a stopped host automatically. A full
  quit restores the observed previous input method before stopping the host; hide-to-tray keeps
  it running. Startup/shutdown run on the background controller, including desktops without a tray
  extension. Restore/stop failures remain visible and retryable; a disconnected host is no longer
  mislabeled as an outdated version. Custom/private endpoints remain owned by their own launcher.
- Native IBus now uses one continuous writing stream: plain **1–6** adopts the current page's
  candidate without committing, **Alt+digits** enters numbers, and Space/punctuation stay in the
  draft. Enter or a primary candidate click submits it. Shift+number symbols retain the active
  keyboard layout. English, Pinyin and Romaji share the same rules; both local and model
  predictions see the complete uncommitted draft. Panel candidate shortcuts also keep text editable.
- New default **Suzaku** theme: warm ivory surfaces, vermilion accents, soft gold details and
  quieter candidate highlights. Choose **Settings → Theme → Suzaku** for an existing profile;
  explicitly saved themes are retained. The native companion and backup format recognize `suzaku`.
- Three additional styles under **Settings → Theme**: **白虎 · 米白** (warm ivory / graphite),
  **青龙 · 青紫** (misty jade / violet), and **玄武 · 靛蓝** (deep indigo / silver blue).
  They cover the panel, candidate highlights, keyboard, handwriting, dictation, settings and
  tooltips. Saved IDs are `baihu`, `qinglong`, and `xuanwu`; settings reloads and backups retain them.
  The orb and Linux tray use matching curved tiger, dragon, and tortoise/serpent emblems. Tray
  icons update only when the theme changes, on the background worker, not on input/render frames.
- Rounded cards and the redesigned toolbar icons use resolution-independent, antialiased curves
  and strokes. The default floating orb and Linux tray share a swept-feather phoenix emblem; tray sizes
  are supersampled individually. The orb has transparent surroundings when the compositor and
  graphics surface support premultiplied alpha, with a themed background fallback otherwise.
- New profiles use the system Auto font and Smooth text. Loading settings no longer silently
  replaces Auto/Smooth with Monaco/Sharp. Text layout, centering and the caret use cached system
  glyph widths, so narrow letters are no longer stretched across a fixed character cell.
- Existing candidate actions, non-functional drag regions, close-to-tray behavior and content-fit
  resizing are retained. Desktop panel styling does not override GNOME's system IBus popup theme.
- Bug fixes: the input row preserves repeated spaces and scrolls long drafts with the caret,
  instead of wrapping over controls or eliding editable text. Its height follows text size.
  Fractional zoom keeps glyph geometry intact, Smooth/Sharp changes the active sampling filter,
  and new tooltip/feedback glyphs are measured before the first frame is displayed. Single-symbol
  controls fit their real glyph width so the zoom `+` cannot turn into an ellipsis at Large text size.
- Model reloads preserve the current IBus draft while a provider change forgets previous committed
  context. English model candidates retain typed indentation, spacing and literal list prefixes
  through parsing, ranking and commit. A missing/disconnected local model invalidates discovery
  for the next request instead of keeping a stale success entry for 60 seconds; no failed generation
  is automatically retried.
- Output fixes: consecutive native commits preserve each candidate's exact leading/trailing
  spaces. Standalone Linux panel sends use the displayed candidate, not another bridge's candidate or
  cumulative history. Only acknowledged delivery clears the editable draft and records a local
  commit; rejected/uncertain sends retain it with an explicit warning and are never retried automatically.
- IBus focus boundaries now reject late key, navigation and candidate-click events from unfocused
  engine objects. Focus-in clears the previous field's preedit, undo and prediction context even
  when focus-out is delayed. Native candidates commit only on primary clicks without application
  modifiers; physical Mod4 and virtual Super/Meta/Hyper shortcuts pass through without changing input.
- Linux configuration loading opens nonblocking and validates the opened file type before reading.
  FIFOs (including symlink targets), sockets and directories fail without freezing native input;
  failed reloads preserve the current settings and draft. Symlinks to regular JSON files still load.
  The real activation/input/release regression now checks six-row English/Chinese/Japanese
  candidates and runs in CI only under a guarded private IBus session.

### 0.5.3 Model services and IBus candidate experience

Model identity, local/cloud scope and API protocol are now independent. Local discovery prefers
an installed LLaMA through fixed loopback metadata endpoints; explicitly configured HTTPS cloud
services require opt-in consent. Credentials are read from a named environment variable, never
saved in settings/backups; restoring a backup revokes cloud consent. Legacy Llama configuration
and command aliases remain compatible. See [model provider configuration](../../../model-providers.md).

IBus now mixes alphabet/Pinyin/Romaji word completions with short phrase/sentence candidates.
There are six rows per page and at most twelve candidates. Superscripts distinguish words (`ᵂ`),
sentences/phrases (`ˢ`), literal input (`ᴿ`) and model suggestions (`ᴬᴵ`); subscripts show bounded
ranking weights, not confidence percentages. The first page reserves room for both types when
available, while preserving the literal/best-offline typing anchors. Offline collocations work
without a model; enabled local or cloud providers can add typed word and sentence suggestions.
See [IBus candidate UX and keyboard controls](../../../ibus-candidates.md).

Continuous CJK input now completes an unfinished final word without losing the converted prefix
(`woxihuanbei` → `我喜欢北京`, `watashihanihong` → `私は日本語`). Pinyin spaces preserve
syllable boundaries (`xi an` / `xi'an` → `西安`, distinct from `xian`).

Shift+Enter adopts a full candidate into editable preedit; Space continues from an explicitly
selected candidate. Immediate Backspace restores the previous spelling. This one-step undo stays
in memory and is cleared at editing, reset, language, privacy and focus boundaries. No candidate
annotation or truncated preview enters the committed text.

### 0.5.2 Linux packaging and data management

- Build binary `.tar.gz` and Debian/Ubuntu `.deb` packages with
  `bash scripts/package-linux.sh`. Packages include the four Linux programs, desktop launcher
  (for `.deb`), manifest, checksums and dependency license inventory. Installation never starts
  a service, registers an input source or downloads a model automatically.
- Tray **数据管理** provides configuration backup and folder shortcuts. `suzaku-tool data`
  supports status, backup, validation and preview-first restore. Linux restore requires stopped
  hosts/panel, saves a before-restore backup and preserves unrelated user files.
- Existing configuration locations are retained; new configuration writes are private and atomic.
  No input history, drafts, caches or external model weights are collected.

See [Linux packaging and data management](../../../linux-packaging-data.md) for installation,
upgrade/uninstall, path conventions, restore commands and compatibility limits.

### 0.5.1 Patch fixes

- Preserve literal English digits and preedit across modifier/function keys. Keep CJK numeric
  candidate selection, and use absolute candidate navigation for later-page AI probe results.
- Prevent stale candidate presses and duplicate mouse/touch completions. Synchronize Tone through
  acknowledged native settings, preserve custom temperatures, and retain decimal/version prefixes
  in Llama responses. Use a process-lifetime lock for concurrent panel startup and crash recovery.
- Keep Linux/IBus IPC reads and replies off the blocking path with main-loop socket sources.
  Incomplete requests have a one-second absolute deadline, a 65,535-byte limit, and a cap of
  16 pending clients. Oversized, invalid UTF-8 and incomplete requests cannot commit a prefix;
  legacy commits are rejected if focus changes before the complete request arrives.
- Refresh Linux panel capability/status checks in one on-demand background worker. Startup uses
  a conservative snapshot; an expired three-second cache returns its last result immediately.
  External status commands have a 350 ms deadline and 64 KiB output limit; timed-out probe
  process groups are stopped and the direct child is reaped. Diagnostic APIs remain synchronous
  with these bounds; UI input handlers never wait for a status subprocess.
- Apply one total deadline to Linux client connections, partial writes and responses: 200 ms
  for subscription setup/each read turn, 350 ms for native actions, availability checks and legacy
  text output, and 700 ms for settings. A saturated accept queue cannot block indefinitely;
  trickled responses cannot reset the budget. Timed-out operations are never replayed.
- Reuse the bounded command runner for tray IBus operations, including output collection, with
  a two-second deadline and 64 KiB output limit. Inherited stdout cannot extend the deadline;
  the unreaped direct child reserves its process-group identity until cleanup. Failed/uncertain
  switches retain their restore target. Native sync workers support cancellation on panel exit,
  and partial subscription frames yield without recursion or discarding their buffered bytes.
- Keep voice transcripts and handwriting drafts until a revision-bound native replacement is
  acknowledged. Busy, rejected, disconnected or timed-out requests retain the source for explicit
  retry, without falling back to another target. Late acknowledgements cannot clear newer drafts.
- Wait for 900 ms without a transcript change before automatic voice insertion, including backends
  that emit each update only once. Changed partials restart that interval; failed handoffs stop
  capture and never auto-retry. This is a quiet-time heuristic, not a final-utterance signal.
- Preserve leading/trailing spaces, tabs and newlines in fallback text output. Blank-only input is
  still rejected and embedded NUL bytes are still replaced by spaces.
- Remove macOS speech file logging, including transcripts and framework error descriptions.
  This prevents new logs; pre-existing logs are not removed. macOS runtime verification is pending.

### 0.5.0 Highlights

- Added shared English, Chinese and Japanese input profiles, with English-first offline word and
  phrase completion, language-aware commit spacing, and persisted settings.
- Added opt-in asynchronous local Llama candidates through Ollama or compatible local servers,
  with configuration, status, warmup and probe tools; offline candidates remain available.
- Completed Linux/IBus tray activation and restoration, plus real-time native composition,
  candidate and selection synchronization with the non-focusing panel. Revision-checked panel
  actions prevent stale commits, and private fields do not expose input to the panel.
- Restored direct panel keyboard editing, including IME preedit/commit events and focus return,
  while keeping candidate clicks and background dragging non-focusing.
- Fixed multilingual glyph fallback, candidate visibility, handwriting overlap, control alignment,
  background dragging, and content-fit resizing through tab folding, zoom and compact mode.

Native input synchronization is currently implemented and exercised on Linux/IBus. The shared
language framework is portable; other native host adapters and larger CJK dictionaries remain
follow-up work. See verification and known limitations below.

### 0.5.0 IME foundation

- Shared Chinese, English and Japanese language profiles with language-specific conversion and
  commit spacing; the former English demonstration sentences have been removed.
- Immediate offline candidates plus debounced, asynchronous local-LLM enrichment in the native IBus
  host and desktop companion. Late responses cannot replace a newer composition or a selected list.
- Tray language selection, local-LLM opt-in, model configuration reload, and persisted IME settings.
- A literal fallback stays available, AI candidates are marked, and only explicit selection commits
  generated text. In native IBus input, password/PIN fields bypass the engine and private fields use
  offline conversion only; the companion commit channel also refuses password/PIN targets.

This is the first functional foundation, not full dictionary coverage. Chinese currently has a small
bootstrap Pinyin vocabulary and bounded phrase segmentation; Japanese has Romaji/Kana conversion
and a small Kanji vocabulary. Large dictionaries, learned user vocabulary, reliable long-sentence
conversion and automatic next-word suggestions after commit remain follow-up work. Language
profiles can be extended independently of the LLM provider and platform host.

### Using multilingual model candidates (local or cloud)

After building/installing the native host, right-click the Suzaku tray icon and select **输入语言**:

- **中文（简体拼音）**: e.g. `nihao` → `你好`, `shurufa` → `输入法`.
- **English**: literal input first, then word/phrase completions; Space keeps the writing stream editable.
- **日本語（ローマ字）**: e.g. `nihongo` → `日本語` / `にほんご` / `ニホンゴ`.

English is the default for new settings; saved Chinese/Japanese choices are retained. The panel
starts with an empty composition instead of a Chinese demo phrase. The project-authored offline
English baseline has over 900 common words, contractions and computing terms in a cached prefix
index, with explicit collocations for context-sensitive ranking. It is not a comprehensive spelling
dictionary or automatic correction system: literal input remains first and unknown input is kept.

Examples: `hel` → `hello` / `help`, `please sen` → `please send`, `good m` → `good morning`,
and `thank you ` → `thank you for` / `thank you very`. Typed case and spacing are preserved;
URLs, paths and identifiers are not split into word completions. Same-session committed words can
rank the next prefix (`good` followed by `m` prefers `morning`); this context is cleared on focus
loss and private fields do not retain it. An empty preedit does not yet open next-word candidates.

Panel word chips complete the current word or append only the immediate next word. For example,
clicking `hello` after `hel` produces `hello`, never `hel hello`; clicking `world` then gives
`hello world`. The back action reverses each exact completion. Single-word full candidates remain
visible for immediate commit; no arbitrary `is/can/will` words fill an empty live candidate list.
Mouse and touch completion/rewind use one repeat guard. If a model response replaces the
candidate list during a press, releasing that old press cannot select or commit its replacement;
refreshing an unchanged list still permits the click.
On native IBus, **1–6** adopts the current page's full candidate into editable preedit in all three
languages. **Tab / Shift+Tab** navigates, and **PageUp/PageDown** changes pages. **Space** keeps
composing: it adopts an explicitly selected candidate and appends a space, or simply preserves the
literal spelling and adds a separator. **Shift+Space** remains an alias. For example,
`hel` → `2` → Space → `world!` stays one editable `hello world!` draft; only **Enter** or a candidate
left-click commits it. Punctuation does not implicitly end the writing stream.
Use **Alt+0–9** or keypad digits for literal numbers such as `v123` and `2026`; this preserves
Shift+number punctuation (`! @ #`, etc.) and the active keyboard layout. Plain number keys select
while candidates exist; empty slots (including unassigned `0/7/8/9`) do nothing. Without a draft,
digits can start literal input. Neither this mapping nor continuation modifies system lock state.
**Shift+Enter** adopts the current full candidate into preedit without adding a space or committing.
An immediate **Backspace** undoes the replacement and restores the exact previous spelling;
ordinary editing, another selection, reset, language/privacy changes and focus loss clear this
one-step, memory-only undo. AI sentence previews also expand to their full editable text.
Shift, Caps Lock and other non-text keys do not submit pending input. AltGr and system shortcuts
remain separate from candidate selection; password/PIN input still bypasses Suzaku entirely.

Enable **LLM 联想** to enrich the current composition. Offline candidates remain usable
immediately; the local first candidate never changes under Space. The model gets a structured
language ID, raw composition, local conversion, and up to 160 characters committed in the current
focused session. Context is cleared on focus loss and never written to settings. No surrounding
desktop text is collected. Local discovery is the default; cloud input requires an explicit HTTPS
endpoint, model and separate consent. Private input fields never request model candidates.
The former synchronous `IME_NEXT_TOKEN_MODEL_*` environment-variable path has been removed;
use the shared settings and LLM switch below. Panel refreshes never make their own model requests,
and Chinese/Japanese previews do not insert English next-word fillers.
Outside the native mirrored view, sending a standalone Linux panel candidate clears its draft only after
the target acknowledges delivery. Rejected or uncertain output leaves the draft and prior committed
context intact; check the target before an explicit retry, since a lost reply cannot prove non-delivery.

On Linux the model configuration is `$XDG_CONFIG_HOME/suzaku-ime/settings.json`, defaulting to
`~/.config/suzaku-ime/settings.json`. Tray changes create it automatically. Example:

```json
{
  "language": "en",
  "llm_enabled": false,
  "llm_scope": "local",
  "llm_protocol": "auto",
  "llm_endpoint": "http://127.0.0.1:11434/api/chat",
  "llm_model": "auto",
  "llm_api_key_env": null,
  "llm_cloud_consent": false,
  "llm_timeout_ms": 1200,
  "llm_temperature_tenths": 4
}
```

The provider is model-agnostic: model identity, local/cloud scope and API protocol are independent.
Default `auto` discovery prefers an installed **LLaMA** without pinning a particular release or size;
other local model families can also be selected. The native Ollama `/api/chat` integration
uses a bounded typed JSON candidate schema (up to three words and three short sentences),
a 256-token output budget, a 2,048-token context, and a five-minute idle residency.
Existing `/v1/chat/completions` configurations remain compatible, including local llama.cpp servers.
English completions and already-converted CJK phrases keep their local prefix; unrelated output,
unchanged input and pronunciation-only replacements are filtered out. Unknown Pinyin/Romaji can
still be converted by the model without being forced to keep the raw Latin prefix. These guards
do not judge semantic correctness; small-model language quality still needs broader evaluation.
English candidates preserve the exact typed prefix, including indentation, repeated spaces and
literal list markers; response cleanup only removes padding outside that prefix.
English model requests distinguish incomplete-word completion from next-word continuation, and
reject outputs that merely append words to an unfinished fragment. The literal and best offline
English completion keep their positions when AI results arrive; selecting a candidate freezes
the list until the next edit. `suzaku_tool llama probe en` exercises five fixed English examples.
Leave `llm_model` as `auto` to discover local models, or set an **already installed** model explicitly.
Start its service separately. Existing saved model names are preserved, not silently migrated to auto.
Suzaku never downloads a model during typing or starts a model server implicitly.
Choose **重新加载模型配置** after editing. `SUZAKU_IME_CONFIG` can select an isolated settings file
for development. An absent, slow or invalid model response leaves offline candidates available.
Reloading preserves the current IBus composition unless the language changes. Changing the model,
endpoint, protocol, scope or credential reference clears earlier committed context and pending
prediction results, so the new provider starts with only the current draft.
The settings window's **Tone** updates the native Linux host and its saved configuration:
Focused = 0.2, Balanced = 0.4, Expressive = 0.7. Both windows follow acknowledged values;
failed writes roll back, and late replies do not overwrite a newer selection. Reloaded custom
temperatures remain exact and appear as **Custom**, rather than being rounded to a preset.
Tone changes preserve the current composition and do not change the model or language.
The compatible API's line parser preserves decimal/version prefixes such as `3.14` and `1.2.3`.

The tray provides **发现 / 检查本机模型** and **预热本机 Ollama 模型**. Checking only reads metadata;
preheating sends an empty request, not typed text, and runs independently of input-method switching.
The configured service, missing model, timeout, malformed response, and empty candidates are
distinguishable instead of silently appearing as one generic failure. Status reports describe the
last explicit check, not continuous monitoring.

```sh
# Install/start Ollama separately first; keep it local-only (OLLAMA_NO_CLOUD=1).
cargo build --release --all-features --bin suzaku_tool
target/release/suzaku_tool model configure   # local auto; preserves language and opt-in
target/release/suzaku_tool model discover    # metadata only; no downloads or warmup
target/release/suzaku_tool model status
target/release/suzaku_tool model warmup      # Ollama only; empty request, bounded to 30 seconds
target/release/suzaku_tool model probe all   # fixed zh-Hans/en/ja examples, not desktop input
```

`model configure --model NAME --endpoint URL --timeout-ms N` updates only the supplied fields;
no-argument `configure` restores local auto discovery and clears cloud credentials/consent references.
Reload from the tray afterward. `llama` remains a command alias. `probe` preheats explicitly configured
Ollama models and reports local-conversion time, model-request time and actual
candidate text. It does not change the active input method or enable LLM input by itself.

Discovery checks only `127.0.0.1:11434` (Ollama), `127.0.0.1:8080` (llama.cpp) and
`127.0.0.1:1234` (compatible desktop servers), using `/api/tags` or `/v1/models`. A custom
endpoint is checked alone. It uses an 800 ms total metadata budget, caches success for 60 seconds
and failure for 5 seconds, and runs on the prediction worker when first needed, never the UI thread.
Local generation failures reporting a missing model/interface (404) or unavailable service discard
the matching success entry; the next request discovers again, without retrying the failed request.
Timeouts, rate limits and cloud failures do not trigger discovery.
It does not scan files/ports, load/download weights, or fall back to cloud. Ollama entries marked
remote are excluded even when an explicit local model alias is configured. Keep Ollama in local-only
mode as an additional runtime safeguard. The inventory describes the service at check time.

For HTTPS services exposing compatible chat completions, see [model configuration](../../../model-providers.md).
The panel now says **Configured service**, not a fixed Llama preset; `settings.json` is authoritative.

Meta's Llama 3.2 model card does not list Chinese or Japanese among officially supported languages;
these profiles retain deterministic local candidates, and model-quality evaluation is still needed.
See the [Llama 3.2 model card](https://huggingface.co/meta-llama/Llama-3.2-3B-Instruct),
[Ollama chat API](https://docs.ollama.com/api/chat), and
[local-only/preload settings](https://docs.ollama.com/faq).

Romaji spelling conventions were checked against the upstream
[Mozc conversion table](https://github.com/google/mozc/blob/master/src/data/preedit/romanji-hiragana.tsv).
Suzaku's current converter and bootstrap vocabulary are independent, limited implementations.

### IME foundation verification

The Linux build is verified with `cargo test --all-features` and release builds using
`--all-features`. Native IBus checks cover all three languages, AI-candidate selection, private
fields, password/PIN bypass, panel commits, and activation/restoration. Model transport checks
include synthetic loopback HTTP fixtures as well as the local real-model smoke test below.

On 2026-09-08, Ollama 0.33.3 with `llama3.2:3b` (Q4_K_M, approximately 2.02 GB on disk)
was exercised on a Linux machine with an RTX 4050 Laptop GPU (6 GB VRAM). The model used a
2,048-token context and approximately 2.32 GB of VRAM. Initial empty-request loading took about
26 seconds; early generation requests hit the 1.2-second timeout and safely kept local candidates.
After warmup, one fixed `probe all` run measured 523 ms (Chinese), 665 ms (English), and 789 ms
(Japanese), with local conversion taking 14–35 microseconds. These are individual observations,
not latency percentiles, end-to-end keypress timings, or a comprehensive quality benchmark.

An isolated real IBus session also successfully selected and committed AI candidates for `nihao`,
`hello`, and `nihongo`, retained local-only candidates in private fields, bypassed password fields,
and restored its previous engine after each probe. The desktop's active `rime` engine and LLM
opt-in remained unchanged. The current feature-enabled regression suite passes 634 tests, with eight
opt-in tests ignored by default. All seven isolated UI/GPU checks pass separately; the live-desktop IME
activation test is intentionally not run. The local service binds loopback only with cloud use disabled;
model residency expires after five idle minutes.

The Linux blocking-path follow-up uses private IBus/Xvfb sessions and a fixed, non-recursive slow
status-command fixture. In one local run, an idle/partial IPC client increased native key handling
to about 953 ms before the fix and about 1–2 ms afterward. With a 1.2-second status-command fixture,
panel focus/edit/selection handlers returned in about 0.4–0.8 ms, including cache expiry. These are
synthetic regression observations, not latency percentiles or whole-desktop performance claims.
Transport checks also cover fragmented Unicode, exact/oversized frames, trickling clients, focus
changes before a legacy commit, abandoned replies, and bounded pending-client/descriptor cleanup.

The client/tray follow-up also reproduces a full Unix accept queue and inherited stdout without
using the desktop host. The corrected subscription/action/settings/availability calls returned at
about 200/350/700/350 ms, a trickled settings reply stopped at 700 ms, and the tray command that
previously waited three seconds stopped at its two-second limit. Isolated native-sync shutdown
checks cancelled and joined both workers in about 0.6–24 ms, including connected peers withholding
frames/acknowledgements. These timings describe the fixed fixtures, not whole-application shutdown
or general performance guarantees; IME restoration on quit remains a separate bounded operation.

The English-completion follow-up verified native Tab + Space commits for `hel`, `HEL`, `sched`,
`compati` and `don'`, alongside lossless literal commits and Chinese/Japanese privacy checks.
Five fixed English Llama examples returned useful-prefix candidates in 225–461 ms in one warmed
run. This is a transport/interaction smoke test, not a grammatical-accuracy benchmark. GPU readback
also covers English word chips and equal-width collapsed word cards without short-word truncation.

Known repository-wide follow-ups remain: strict `cargo clippy --all-features --all-targets -- -D warnings`
is not clean (including existing GPU/FFI diagnostics), and no-GPU/default-feature builds still have
UI-type/feature coupling. Use the feature-enabled commands above for this native/desktop build.

### Continuous integration

[GitHub Actions CI](https://github.com/chiharu-kiryu/Suzaku-map/actions/workflows/ci.yml)
runs on pushes to `main`, pull requests targeting `main`, and manual dispatches. It uses Rust
1.95.0 and the checked-in lockfile, with read-only repository permissions and pinned action commits.
New commits cancel superseded runs on the same branch or pull request.

- **Rust formatting** checks the entire workspace with `cargo fmt --all --check`.
- **Linux** runs the complete feature-enabled test suite serially, then exercises real IBus
  composition/candidate synchronization in a private D-Bus session. Separate Xvfb processes test
  keyboard focus, mouse/touch candidate completion and async-refresh races, content-fit
  resizing/dragging, Tone acknowledgement/reload, voice/handwriting handoff safety, slow status
  probes, native-worker cancellation, and multilingual GPU readback using Mesa software rendering
  and installed CJK fonts.
  The job also verifies data-folder actions against a private FileManager1 fixture, builds the four
  Linux release binaries, packages `.tar.gz`/`.deb`, checks extracted contents and uploads packages
  plus checksums as 14-day CI artifacts. None of these checks installs a package on the host.
- **macOS and Windows** compile-check GPU-enabled desktop code and test targets on native runners;
  these checks do not claim native input-method or graphical runtime coverage.

The native checks use temporary settings and a deterministic local model fixture. They do not
download Llama, contact a real model, capture the desktop, or change the desktop's input method.
They check actual model-request temperatures, rejected/failed configuration writes, draft/context
boundaries on model reload, and persistence across host restart. Single-instance tests cover
concurrent launches, crash recovery and legacy running panels without opening desktop windows.
Candidate tests also cover exact consecutive commits, standalone delivery acknowledgements,
confirmation gates, and retained drafts after rejection or a lost acknowledgement.
Reproduce them on Linux after installing the packages listed in `.github/workflows/ci.yml`:

```bash
bash scripts/test-linux-ci.sh ibus
LIBGL_ALWAYS_SOFTWARE=1 bash scripts/test-linux-ci.sh ui
```

CI does not yet gate on the known strict-Clippy/default-feature issues above, package Android,
publish releases, or claim real-model quality/latency coverage. A committed workflow is not proof
of a passing run: GitHub Actions must be enabled, and reading private-repository results requires
a GitHub connection authorized for this repository.

### 0.5.0 UI refinements

- Allocate handwriting title, status, guidance, canvas and footer using full text line heights.
  Narrow guidance can wrap onto two rows without moving the canvas when status changes; Undo,
  Clear and candidate chips share a non-overlapping row. Ink is clipped to the canvas after resize.
- Drag from the header, margins and other non-interactive space in the main panel, settings or
  floating icon. Functional hit targets (including their touch padding) take priority; the seed
  text row remains editable, and dragging across a button cannot click it on release. Grab/grabbing
  cursors distinguish window movement from text editing, handwriting and scale/scroll controls.
- Fit the native panel height to the visible input mode and candidates on startup, tab fold/unfold,
  zoom and content changes. Width-driven control scaling avoids height/scale feedback; the panel
  stays top-anchored during resize and no longer has a fixed 1360px content-width cap.
- Deduplicate native resize requests and keep delayed programmatic size acknowledgements out of
  the zoom base, including a quick shrink-and-restore before the first acknowledgement arrives.
  Content fitting respects the monitor height limit; settings keep their independent window.
- Switch minimum/maximum size constraints when entering the 92×92 floating icon, then restore the
  main panel constraints and its previous decoration style when expanding again.
- Render visible Unicode glyphs on demand, with per-character system-font fallback instead of
  replacing Chinese/Japanese candidates with question marks. Repeated frames reuse glyphs and
  GPU coordinates; the atlas has a fixed memory budget and evicts stale glyphs when full.
- Use full-width CJK geometry consistently for candidate labels, wrapping, cursor measurements
  and scrolling. Collapsed CJK candidates share available width so alternate readings stay visible.
- Center keyboard, candidate-chip, and toolbar labels within their button surfaces at every text scale.
- Share one settings layout between standalone and embedded views, with measured option widths and font-aware row heights.
- Keep matching settings expanded during search, show an empty-result hint, and clip scrolling text and click targets to the content viewport.
- Draw tooltips and commit feedback above the full panel scene; delay hover hints until a 600 ms dwell, hide them during input, and keep them inside the window without idle redraw polling.

#### Font compatibility and visual verification

The panel keeps the chosen UI font and falls back per missing character. On Linux, Fontconfig
selects a language-appropriate CJK face (including the face index inside `.ttc` collections);
known Noto/WenQuanYi paths cover systems without Fontconfig. macOS and Windows have native CJK
fallback paths as well; Windows font paths respect `WINDIR`. Only Linux has been exercised on
hardware for this change. A CJK font must be installed (this machine uses Noto Sans CJK SC/JP).
After installing fonts, restart the panel. Unsupported glyphs use a distinct missing-glyph marker,
not literal `?` candidate text; the window title also reports missing coverage. Color-emoji and
complex-script shaping are not provided by this single-glyph renderer.

The opt-in visual test renders synthetic Chinese, English and Japanese candidates using the actual
panel shaders, font atlas and GPU readback, including 2.5× scaling, collapsed/expanded layouts,
bounded-cache eviction and repeated-frame reuse. Handwriting scenes additionally cover 420–2500px
widths at medium/large text sizes. It does not capture the desktop or read typed text:

```bash
cargo test --all-features --offline --bin panel \
  multilingual_candidates_render_through_the_gpu_without_question_mark_fallback -- --ignored --nocapture
# Optional: set SUZAKU_GLYPH_QA_DIR to an output directory to retain synthetic BMP images.
cargo test --all-features --offline -- --test-threads=1
# In an isolated test IBus session with English selected:
target/release/linux_ime_probe --complete hel   # Tab + Space (editable), then Enter; verifies exact text
```

Some existing FFI tests share global theme state and can interfere under parallel test execution;
the serial regression command avoids that interference. This does not remove the repository-wide
strict-Clippy and default-feature limitations described above.

The isolated UI suite also checks voice/handwriting handoff acknowledgements, source retention on
failure and late replies, and Linux's consume-once transcript path with an injected clock. It uses
only synthetic text, with live voice capabilities disabled; no microphone is opened. This validates
panel/bridge integration, not production Linux speech recognition. Text-output tests use a private
Unix socket, and a cross-platform source guard prevents macOS speech logging from being reintroduced.

The Linux native-window regression uses an isolated Xvfb display and temporary settings. It tests
keyboard/voice/handwriting folding, zoom and restore through real window-size events. It also checks
mouse/touch drag routing, control priority, cancellation, releases over other controls, compact
background clicks, and actual X11 window movement. It does not capture the desktop, switch its input
method or inject global input events. The fixed English example goes from 900×487 expanded to
900×165 folded and back without zoom-base drift:

```bash
suzaku_fit_qa=$(mktemp -d /tmp/suzaku-fit-qa.XXXXXX)
env -u WAYLAND_DISPLAY XDG_CONFIG_HOME="$suzaku_fit_qa/config" \
  SUZAKU_IME_CONFIG="$suzaku_fit_qa/ime.json" SUZAKU_PANEL_NATIVE_QA=1 \
  xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp' \
  cargo test --all-features --offline --bin panel \
  native_window_fits_content_through_fold_zoom_and_restore -- --ignored --nocapture
```

Geometry tests also cover empty/non-empty English/CJK candidates, three input modes and scaled
viewports; GPU readback uses the fitted height rather than a fixed large canvas. Only Linux native
window behavior has been exercised on this machine.

The keyboard regression sends X11 key events only to windows it creates on an isolated Xvfb
display. It checks actual focus acquisition after clicking the input field, text/digits/spaces on
all three input tabs, IME preedit/commit routing, focus return, and self-target commit protection:

```bash
suzaku_key_qa=$(mktemp -d /tmp/suzaku-keyboard-qa.XXXXXX)
env -u WAYLAND_DISPLAY XDG_CONFIG_HOME="$suzaku_key_qa/config" \
  SUZAKU_IME_CONFIG="$suzaku_key_qa/ime.json" SUZAKU_PANEL_NATIVE_QA=1 \
  SUZAKU_LINUX_PANEL_BACKEND=x11-nofocus \
  xvfb-run -a -s '-screen 0 1920x1080x24 -nolisten tcp' \
  cargo test --all-features --offline --bin panel \
  native_keyboard_editing_and_focus_return -- --ignored --nocapture
```

### 0.4.9 Highlights

- Added a native Linux IBus engine host, user-service installer, runtime diagnostics, and a
  private panel-to-host commit channel.
- Added a Suzaku system tray with show/hide, settings, position reset, and quit actions, plus
  per-session single-instance activation.
- Refined the Ubuntu / GNOME Wayland panel with non-focusing input, monitor-bound dragging,
  close-to-tray behavior, compact outer spacing, and correctly positioned settings windows.
- Reduced desktop input latency through idle-aware redraw scheduling, reusable GPU buffers,
  cached system-font atlases, displayed-scene hit testing, and width-aware candidate wrapping.
- Improved the Android IME with clipboard privacy controls, batched native render snapshots,
  interruption-safe animations, and frame-aligned handwriting updates.

### 0.4.8 Highlights

- Scaled-aware text rendering pipeline for clearer zoomed desktop UI.
- Performance-safe font atlas rebuild behavior on window scale changes.
- Updated font atlas and sampling defaults to improve readability at larger scales.
- Tunable handwritten-stroke sampling and smoothing via environment variables, enabling faster on-device touch calibration for 0.4.8.
- Added theme presets for desktop panel visuals.
  - Supported values in `panel-settings.toml` (`theme_preset`):
    - `daylight`
    - `device_dark`
    - `solarized`
    - `high_contrast`
  - Default config paths:
    - Linux: `~/.config/suzaku-panel/panel-settings.toml` (or `$XDG_CONFIG_HOME/suzaku-panel/panel-settings.toml`)
    - macOS: `~/Library/Application Support/SuzakuPanel/panel-settings.toml`
    - Windows: `%APPDATA%/SuzakuPanel/panel-settings.toml`

The repository currently contains three layers that evolve together:

- a shared Rust IME core
- platform-specific system IME host adapters
- debug and companion UIs for desktop and Android

The codebase is no longer a single-file prototype. The current shape is:

- Shared engine: [src/ime.rs](../../../../src/ime.rs)
- Host session contract: [src/ime_host.rs](../../../../src/ime_host.rs)
- Platform adapters: [src/platform](../../../../src/platform)
- Desktop GPU companion: [src/bin/panel.rs](../../../../src/bin/panel.rs)
- Android IME app: [android](../../../../android)

## Architecture

### 1. Shared IME Core

The shared IME core owns:

- seed text normalization
- candidate generation
- candidate selection
- commit flow
- language-plugin dispatch

Key files:

- [src/ime/core_engine.rs](../../../../src/ime/core_engine.rs)
- [src/languages/mod.rs](../../../../src/languages/mod.rs)
- [src/languages/english.rs](../../../../src/languages/english.rs)
- [src/languages/llm.rs](../../../../src/languages/llm.rs)
- [src/languages/llama.rs](../../../../src/languages/llama.rs)

### 2. System IME Host Layer

The host layer is where platform-native IME lifecycles connect to the shared session.

Core contract:

- [src/ime_host.rs](../../../../src/ime_host.rs)

Adapter and lifecycle contract:

- [src/platform/ime_host_adapter.rs](../../../../src/platform/ime_host_adapter.rs)

Dispatch and capability map:

- [src/platform/mod.rs](../../../../src/platform/mod.rs)
- [src/platform/ime_host_adapter.rs](../../../../src/platform/ime_host_adapter.rs)
- [src/platform/ime_host_dispatch.rs](../../../../src/platform/ime_host_dispatch.rs)
- [src/platform/ime_host_runtime.rs](../../../../src/platform/ime_host_runtime.rs)
- [src/platform/panel_companion_dispatch.rs](../../../../src/platform/panel_companion_dispatch.rs)

Current platform direction:

- macOS: InputMethodKit host path is the most complete
- Windows: TSF skeleton is present
- Android: InputMethodService app path is active
- Linux: native IBus engine host is available; Fcitx remains a registration scaffold

### 3. Companion UIs

The project uses two kinds of companion UI:

- desktop GPU debug companion
- native or app-hosted candidate/input surfaces per platform

Desktop GPU scene builders live in:

- [src/ime/gpu](../../../../src/ime/gpu)

Companion style lives in:

- [src/platform/companion_style.rs](../../../../src/platform/companion_style.rs)

## Repository Layout

### Core Rust

- [src/lib.rs](../../../../src/lib.rs)
- [src/ime.rs](../../../../src/ime.rs)
- [src/ime_host.rs](../../../../src/ime_host.rs)
- [src/platform/ime_host_adapter.rs](../../../../src/platform/ime_host_adapter.rs)
- [src/platform/ime_host_runtime.rs](../../../../src/platform/ime_host_runtime.rs)
- [src/panel_support.rs](../../../../src/panel_support.rs)

### Desktop Panel

- [src/bin/panel.rs](../../../../src/bin/panel.rs)
- [src/bin/panel](../../../../src/bin/panel)

### macOS

- [src/platform/macos_ime.rs](../../../../src/platform/macos_ime.rs)
- [src/macos/ime_host_bridge.m](../../../../src/macos/ime_host_bridge.m)
- [src/macos/speech_bridge.m](../../../../src/macos/speech_bridge.m)
- [src/macos/text_output_bridge.m](../../../../src/macos/text_output_bridge.m)

### Android

- [src/platform/android_ime.rs](../../../../src/platform/android_ime.rs)
- [src/platform/android_jni_bridge.rs](../../../../src/platform/android_jni_bridge.rs)
- [android/app/src/main/java/dev/suzaku/android/ime](../../../../android/app/src/main/java/dev/suzaku/android/ime)

### Concept Notes

The original system notes are still part of the repository and now serve as background design documents:

- [src/00-Map.md](../../../../src/00-Map.md)
- [src/01-Signal.md](../../../../src/01-Signal.md)
- [src/02-Control.md](../../../../src/02-Control.md)
- [src/03-Resilience.md](../../../../src/03-Resilience.md)
- [src/04-Coordination.md](../../../../src/04-Coordination.md)
- [src/05-Expression.md](../../../../src/05-Expression.md)
- [src/06-IME-XR-Tablet.md](../../../../src/06-IME-XR-Tablet.md)

## Main Commands

### Rust checks

```bash
cargo check --features gpu
./scripts/test-gpu-smoke.sh
cargo test --features gpu
cargo build --features gpu
cargo build --release --features gpu
cargo run --release --features gpu --bin suzaku-map -- --help
cargo ime-host
```

### Desktop GPU companion

```bash
cargo run --features gpu --bin panel
```

Or use one-command launcher:

```bash
./scripts/panel-gpu.sh
./scripts/panel-gpu.sh release
./scripts/panel-gpu.sh build-release
```

#### Current local priority: Ubuntu / Wayland

The desktop GPU companion is the primary development path on the current workstation. Its event
loop sleeps while the UI is idle, wakes at frame cadence only for active voice/feedback/text-scroll
animation, reuses streaming GPU vertex buffers, and uses the last displayed scene for pointer hit
testing. Installed platform fonts are rasterized into a cached GPU atlas, with the built-in bitmap
font retained only as a startup fallback. On GNOME Wayland with XWayland available, the main panel
automatically uses a non-focusing X11 override-redirect window. It opens at the bottom center,
continues to accept pointer/touch input, and leaves IBus focus in the target application while
candidates are clicked. The top-center grip provides manual drag handling for this unmanaged window,
keeps the panel inside the active monitor, and preserves its expanded position. The default 100%
layout uses a compact outer gutter, a dedicated close-to-tray button, and readable two-column
candidates with an unpaired candidate spanning the final row. A native StatusNotifierItem with a
Suzaku red-and-gold icon remains available after the panel is hidden: click it to show or hide the
panel, or use its menu to activate/release the input method, open settings, reset the window
position, and quit the process. Activating Suzaku hides the large companion and remembers the
previous IBus engine; native candidates appear only while composing in the target app. Releasing
or normally quitting restores the previous engine, unless the user has already switched to another
input method. A failed restore keeps the tray open with a retryable error. The
settings window is placed above the main panel and clamped to the active monitor. Tray-state updates
run off the UI thread. Launching the panel again signals the existing process to show its window
rather than creating duplicate windows or tray icons. Set
`SUZAKU_LINUX_PANEL_BACKEND=wayland` to force the native Wayland window path.
Cross-platform adapters remain in the tree, but local desktop behavior is validated first.

### GPU smoke test profile

The GPU smoke suite includes deterministic loopback HTTP fixtures. No downloaded model is required.

```bash
# Local validation (default)
cargo test-gpu-smoke
./scripts/test-gpu-smoke.sh
```

### Integration validation (local-loopback llama bridge required)

```bash
cargo test-gpu-smoke-llm
./scripts/test-gpu-smoke.sh llm-bridge
```

### Common build note (important)

The root crate is feature-gated for GPU components.
Builds without `--features gpu` may fail with errors about missing `winit` or `ime::gpu` items.
For desktop companion/scene/debug work, prefer:

```bash
cargo build --features gpu
cargo run --features gpu --bin panel
cargo run --release --features gpu --bin suzaku-map -- --help
```

Shortcuts from Cargo aliases:

```bash
cargo panel-macos
# GPU-focused tests:
cargo test-gpu                 # raw GPU test run (no --nocapture)
cargo test-gpu-smoke           # local smoke run (bridge test skipped unless enabled)
cargo test-gpu-smoke-llm       # includes a deterministic local HTTP fixture, not a live model
```

### macOS panel bundle

```bash
cargo panel-app-macos
cargo open-panel-app-macos
cargo install-panel-app-macos
cargo install-open-panel-app-macos
```

### macOS IME bundle

```bash
cargo ime-app-macos
cargo open-ime-app-macos
cargo install-ime-app-macos
cargo install-open-ime-app-macos
cargo enable-ime-app-macos
cargo install-enable-ime-app-macos
```

### Android

Environment check:

```bash
cargo android-doctor
```

Linux registration helper:

```bash
cargo linux-register install
cargo linux-register status
cargo linux-register uninstall
cargo linux-register verify
cargo linux-register diag
```

Rust-side host bootstrap:

```bash
cargo ime-host
cargo android-ime-host
```

Native helper actions (Rust-native runner):

```bash
eval "$(cargo android-env)"
cargo android-build-native
cd android && ./gradlew assembleDebug
cargo android-install-debug
cargo android-enable-ime
```

### Handwriting tuning (desktop panel)

The desktop panel supports runtime tuning for touch/mouse handwriting capture through environment variables (set before launch):

- `SUZAKU_HANDWRITING_TOUCH_SAMPLE_MS` (default `8`) – minimum touch sample interval, milliseconds.
- `SUZAKU_HANDWRITING_MOUSE_SAMPLE_MS` (default `4`) – minimum mouse sample interval, milliseconds.
- `SUZAKU_HANDWRITING_EDGE_PADDING` (default `4.0`) – in-canvas inset for clamped stroke coordinates.
- `SUZAKU_HANDWRITING_MIN_POINT_DISTANCE` (default `1.2`) – base minimum point distance.
- `SUZAKU_HANDWRITING_INTERPOLATION_STEP` (default `3.2`) – base interpolation segment size.
- `SUZAKU_HANDWRITING_SMOOTH_ALPHA` (default `0.22`) – base smoothing amount.
- `SUZAKU_HANDWRITING_SPEED_REFERENCE` (default `16.0`) – speed reference for adaptive profile.
- `SUZAKU_HANDWRITING_SPEED_RATIO_MIN` (default `0.55`) – minimum speed ratio.
- `SUZAKU_HANDWRITING_SPEED_RATIO_MAX` (default `2.0`) – maximum speed ratio.
- `SUZAKU_HANDWRITING_INTERPOLATION_STEP_MIN` (default `2.0`) – lower clamp for interpolation step.
- `SUZAKU_HANDWRITING_INTERPOLATION_STEP_MAX` (default `6.8`) – upper clamp for interpolation step.
- `SUZAKU_HANDWRITING_MIN_DISTANCE_MIN` (default `0.78`) – lower clamp for min distance.
- `SUZAKU_HANDWRITING_MIN_DISTANCE_MAX` (default `2.0`) – upper clamp for min distance.
- `SUZAKU_HANDWRITING_SMOOTH_ALPHA_MIN` (default `0.14`) – lower smoothing clamp.
- `SUZAKU_HANDWRITING_SMOOTH_ALPHA_MAX` (default `0.34`) – upper smoothing clamp.
- `SUZAKU_HANDWRITING_TOUCH_SMOOTH_FACTOR` (default `1.05`) – extra touch smoothing multiplier.
- `SUZAKU_HANDWRITING_TOUCH_MIN_DISTANCE_SCALE` (default `1.18`) – touch distance scale.
- `SUZAKU_HANDWRITING_TOUCH_INTERPOLATION_SCALE` (default `0.9`) – touch interpolation scale.
- `SUZAKU_HANDWRITING_TOUCH_SAMPLE_DISTANCE_SCALE` (default `0.85`) – touch-specific distance scale.

Example:

```bash
SUZAKU_HANDWRITING_TOUCH_SAMPLE_MS=6 SUZAKU_HANDWRITING_TOUCH_MIN_DISTANCE_SCALE=1.2 cargo run --features gpu --bin panel
```

Recommended default entry (no script dependency):

```bash
eval "$(cargo android-env)"
cargo android-build-native
cargo android-install-debug
cargo android-enable-ime
cargo linux-register install
```

APK output (generated locally after an Android build, not tracked in the repository):

`android/app/build/outputs/apk/debug/app-debug.apk`

## Current Platform Status

### macOS

Most complete desktop path today.

Available:

- GPU panel companion
- app bundle packaging
- IMK host bootstrap
- marked text / commit roundtrip skeleton
- native candidate companion window path
- voice bridge

### Windows

Scaffolded:

- platform capability map
- IME host skeleton
- voice backend skeleton

### Android

Active app-host path.

Available:

- InputMethodService app
- shared HostImeSession integration
- adaptive letter, number, and symbol keyboard layouts
- one-shot Shift, Caps Lock, editor actions, and Unicode-safe repeating backspace
- context-aware email/URI shortcuts, dedicated numeric/phone/date-time pads, and action labels
- system keyboard switching plus candidate-boundary spaces, punctuation, and Enter actions
- app-provided Android completions and stale-composition cancellation on cursor movement
- transient clipboard paste drawer with sensitive-preview protection and no saved history
- persistent Android controls for auto-capitalization, a dedicated number row, and haptics
- a setup/settings hub for enabling Suzaku, choosing it, sharing preferences, and diagnostics
- keyboard, voice, and handwrite drawers
- secure password-field input with candidates, voice, and handwriting disabled
- compact-bubble-first activation flow
- in-panel candidate strip
- batched native render snapshots, reused keyboard/candidate views, interruption-safe panel
  animation, and frame-aligned handwriting redraws for a smoother input loop

### Linux

Current workstation-first path: the Rust GPU companion and native IBus host on Ubuntu / GNOME
Wayland.

- event-driven desktop redraw with idle suspension and bounded animation wakeups
- reusable GPU vertex buffers and displayed-scene pointer hit testing
- platform-font GPU atlas rendering with a deterministic bitmap fallback
- settings-window synchronization without redraw loops or repeated idle config writes
- bottom-centered, pointer-active, non-focusing XWayland panel mode on GNOME Wayland, with an
  explicit native-Wayland override, visible drag grip, and monitor-bound position clamping
- explicit click-to-type focus for the panel input field, independent of keyboard/voice/handwriting
  tabs; regular text, digits, repeat keys and single spaces take priority over panel commands
- OS IME preedit/commit input for Chinese, Japanese and accented text; preedit stays a display-only
  preview until committed. The event lifecycle follows the [winit IME contract](https://docs.rs/winit/0.30.12/winit/event/enum.Ime.html).
- Enter / Esc finishes panel editing and restores its borrowed X11 focus if the user has not
  already switched apps; show, drag and candidate clicks never request editing focus. On native
  Wayland and other platforms, focus activation/restoration remains subject to the OS/window manager.
  Before sending a candidate, focus the target app; Linux rejects commits into the panel itself.
- StatusNotifierItem system tray with a built-in Suzaku icon, show/hide activation, position reset,
  direct settings access, close-to-tray behavior, and an explicit quit action
- per-session single-instance control that reopens the existing panel on a repeated launch;
  a process-lifetime OS lock serializes startup and releases on crash. The empty `panel.lock`
  file is intentionally retained after clean shutdown so contenders always lock the same file.
- Ubuntu / Arch / SteamOS capability profiles
- Linux voice backend and probe path
- native IBus `Factory`/`Engine` host backed by the shared Rust candidate engine
- engine-owned IBus drafts shown in the candidate area's auxiliary line by default, with six
  visible candidate rows, mixed word/sentence ranking, and bounded annotated previews;
  arrow/Tab navigation, paging, 1–6 editable selection in all three languages, Alt+digits
  literal draft input, candidate clicks, Space continuation, and explicit commit
- tray-controlled IBus activation/restoration with verified switches, bounded off-thread host I/O,
  on-menu-open status refresh, and no global keyboard hook or input polling
- native roundtrip probe coverage for input-triggered preedit/candidates, final commit, and dismissal
- local user-only panel-to-IBus commit channel at `$XDG_RUNTIME_DIR/suzaku-ime/host.sock`
- live native-to-panel composition subscription: preedit, exact candidate labels/text, selection,
  language and asynchronous AI updates come from the native host rather than a second LLM request
- revision-checked panel candidate commits and word/on-screen completion edits; stale clicks, old
  host instances and private contexts are rejected without retrying or falling back to a new target
- truthful runtime registration status:
  - bootstrap reads `SUZAKU_LINUX_IME_FRAMEWORK=fcitx` to switch to Fcitx checks
  - a component marker alone does not imply marked-text or commit readiness
  - IBus static and dynamically registered engines are probed separately from daemon and host state
  - quick local override for staging: `SUZAKU_LINUX_IME_REGISTERED=1`
  - lifecycle simulation overrides for host checks:
    - `SUZAKU_LINUX_IME_DAEMON_READY=1|0`
    - `SUZAKU_LINUX_IME_RUNTIME_VISIBLE=1|0`
    - `SUZAKU_LINUX_IME_ACTIVE=1|0`
    - `SUZAKU_LINUX_IME_HOST_READY=1|0`
    - `SUZAKU_LINUX_IME_MARKED_TEXT=1|0`
    - `SUZAKU_LINUX_IME_COMMIT=1|0`
    - `SUZAKU_LINUX_IME_NATIVE_CANDIDATE_WINDOW=1|0`

Build and install the native host without root:

```bash
# Normally install the build headers once through your distribution:
# sudo apt install libibus-1.0-dev
cargo build --release --features linux-ibus --bin linux_ime_host --bin suzaku_tool
SUZAKU_LINUX_IME_HOST_BIN="$PWD/target/release/linux_ime_host" \
  target/release/suzaku_tool linux-register install
target/release/suzaku_tool linux-register verify
```

The installer copies the host to `~/.local/libexec/suzaku/linux_ime_host`, enables
`~/.config/systemd/user/suzaku-ibus.service`, dynamically registers
`dev.suzaku.linux.ime` with the running IBus daemon, and safely appends Suzaku to GNOME's input
source switcher when that setting is available. During a host upgrade it records and restores
the active IBus engine, so restarting the service does not leave the desktop on an empty engine.
After installation, launching `panel` ensures the registered user service is ready without
changing the selected input method. Right-click its tray icon:

- **激活 Suzaku 输入法** first starts a stopped host, then selects the native engine and hides the large panel. Focus a text field
  and type to summon the cursor-anchored candidate window; on the non-focusing Linux backend the
  companion also reappears as a collapsed candidate view. No held shortcut is required.
- **释放并恢复：…** restores the input method used just before activation. The menu shows that
  actual engine, not a guessed English/default layout. Repeated activation preserves it.
- **退出 Suzaku** (or the full quit shortcut) restores the observed previous input method, stops
  the managed host service, then exits. Restore/stop failures leave the UI available for retry.
  Hiding the panel or closing it to the tray leaves input working. A manually selected different
  engine is never overwritten on release. The release action alone keeps the host ready for reuse.

This control currently targets Linux / IBus. It does not install global shortcuts, change the
configured input-source list, or automatically take over at startup. If Suzaku was already selected
outside this tray session, switch back through the system input-source menu; there is no known
previous engine to restore. Private/custom host endpoints remain owned by their original launcher,
not by the desktop service controller. Forced process termination is not a normal tray quit and cannot run
the session's restore step.

Native companion synchronization uses a persistent `W` subscription on the existing user-only
host socket. Frames carry a host-instance UUID, focus-context ID and monotonic revision. The host
pushes on input, selection, prediction, commit/cancel and focus/privacy changes; the panel queues
only the newest frame and does not run its own predictor while mirroring. Slow readers are
disconnected using nonblocking writes, and a restarted host supplies a fresh snapshot on reconnect.
The settings/status (`S`) channel remains text-free.

Clicking a mirrored candidate submits that exact native candidate through a revision-checked `A`
action; word chips and the on-screen keyboard update native preedit through the same channel.
There is no automatic retry or fallback commit when focus/content/selection changes. A candidate
press is cancelled if its displayed revision changes before release. Directly clicking the seed
input returns to the independent panel draft and the normal click-to-type behavior.

Password/PIN and application-marked private contexts send empty frames, never text or candidates;
surrounding text and committed history are never included. Privacy detection depends on the client
reporting its IBus content purpose/hints. Automatically summoned views hide after completion or
focus loss; an explicitly shown panel stays open but clears native text. Manually hiding a native
view suppresses automatic reopening for that focus context. This transport is implemented for
Linux/IBus; other platform hosts still need their own native subscription adapters.

The real native sync test runs its own D-Bus and IBus daemon, creates synthetic input contexts,
and uses a deterministic loopback model fixture (not the user's model/settings or desktop):

```bash
bash scripts/test-linux-ci.sh ibus
```

This checks full candidate/selection equality, late subscriptions, panel commits and preedit edits,
stale actions across input contexts and host restarts, asynchronous AI updates, English/Chinese/
Japanese, privacy, Escape and focus-out. Direct engine peers also check reordered focus notifications,
late key/navigation/click events, field-context isolation and primary-click selection on both pages.
The runner builds and locates the activation test executable, verifies the test exists, and exercises
the tray controller's real activation/input/release path in all three languages, including cleanup
restoration. Special/invalid configuration reloads must leave both native keys and the host responsive.
The Xvfb keyboard regression additionally exercises the panel's native-view routing, independent draft
preservation, and cancellation of outdated presses.

You can also use `Super+Space` to select **Suzaku**, type a Latin seed, use arrows or Tab to
move through candidates, `Page Up` / `Page Down` to change pages, and `1`–`6` to adopt a candidate
without committing. Space and punctuation continue the draft; Enter or a left click submits it.
Without an active draft, ordinary digits go directly to the application. Alt+digits explicitly
enters literal numbers into the draft. Escape cancels the current draft.

The 0.6.3 IBus presentation places each superscript shortcut inside the candidate's text
hit target and leaves the separate shortcut label empty. Clicking the visible ordinal therefore
uses the same correct row index as clicking its text, including on later pages; commit payloads
and number-key adoption are unchanged. See the [ordinal compatibility fix](../../../bug-audit-ordinal-click-2026-09-23.md).

Unconfirmed text appears in the candidate area/companion panel, not in the application's inline
preedit buffer. This prevents clients such as Qt and Chrome from committing cached draft text
when focus changes. The 0.6.3 candidate-area preview keeps a suffix within 48 display cells
(wide characters count as two, zero-width marks as zero), capped at 160 Unicode code points.
This limits unwrapped native labels, not the draft or committed text; see the
[native popup audit](../../../bug-audit-native-popup-2026-09-23.md). Advanced users may start the host with
`SUZAKU_IBUS_INLINE_PREEDIT=1` to restore inline preedit, but that also restores the risk of
client-initiated commits on focus changes. See the
[cross-application fix audit](../../../bug-audit-cross-app-fixes-2026-09-23.md) for tested boundaries.

`linux-register uninstall`
removes Suzaku from the GNOME switcher, disables the user service, and removes the installed host
and component metadata.

Useful commands:

- `cargo linux-register install`
- `cargo linux-register status`
- `cargo linux-register uninstall`
- `cargo linux-register verify`
- `cargo linux-register diag`
- `cargo run --features linux-ibus --bin linux_ime_probe -- ni`
- `cargo run --features linux-ibus --bin linux_ime_probe -- --ipc "panel commit probe"`
- `cargo run --features linux-ibus --bin linux_ime_probe -- --llm nihao`
  (requires an enabled, running local model; waits for an AI candidate and selects it)
- `cargo run --features linux-ibus --bin linux_ime_probe -- --private nihao`
- `cargo run --features linux-ibus --bin linux_ime_probe -- --password nihao`
- `bash scripts/test-linux-ci.sh ibus` (private activation/input/release and native regression suite)
  (opt-in live-desktop check: activates, types in an isolated input context, then restores)

Framework selection is shared with bootstrap:

- `SUZAKU_LINUX_IME_FRAMEWORK=fcitx` to register and check Fcitx layout
- default remains IBus when not set

Fcitx currently retains marker/status support; a native Fcitx engine service is still pending.

## Optional bottom panel layout (unreleased)

Display settings persist `panel_layout_mode=auto|follow-caret|bottom-dock`; missing or invalid
values default to Auto. Existing explicit values remain manual overrides. Backup validation
accepts all three preferences, never the machine-specific `detected_panel_layout` runtime field.
`PanelChromeState::effective_panel_layout()` resolves Auto before rendering, positioning and
native input lifecycle decisions; settings windows inherit the main window's cached detection.
The automatic option displays the detected choice even when another layout is selected.

`src/platform/panel_layout.rs` performs a bounded, local startup probe: Android prefers bottom;
desktop/unknown operating systems prefer caret following. Linux recognizes exact mobile/gaming
session tokens, then valid `/etc/machine-info` `CHASSIS`, DMI chassis type, and DeviceTree chassis
type in that order. A configured desktop/laptop classification overrides contradictory hardware
fallbacks. Unknown metadata, missing/unreadable files, convertibles and detachable devices without
a known posture remain caret-following. Mere touchscreen presence, display size, distribution,
or `XDG_CURRENT_DESKTOP=gamescope` from a nested game do not trigger the bottom layout.
The conservative chassis categories follow the [systemd hostnamed mapping](https://github.com/systemd/systemd/blob/main/src/hostname/hostnamed.c).
No device event stream, device identifier, external command or network request is used. Detection
is not live posture/hot-plug monitoring and does not qualify native mobile window integration.

The GPU layout is separate from Linux caret tracking: `PanelLayoutMode` changes scene ordering
and touch target sizes, while `src/bin/panel/bottom_layout.rs` owns monitor bounds, size/position
requests and restoring the previous floating width. Bottom dock is an overlay, not a reserved
desktop work area or a native Wayland input-method surface.

An expanded native keyboard may remain after submission only for the already-woken public
host/context. Context changes, privacy, focus loss, disconnect and local editing clear that
retention; empty fields alone do not authorize it. Asynchronous window growth waits for a
size acknowledgement before drawing the enlarged page, with the existing bounded resize
deadline preventing a permanent wait on a clamping window manager.

`bash scripts/test-linux-apps.sh bottom-layout` exercises actual settings clicks and restart
persistence, all native candidate slots, pagination, screen-key continuation after commit,
orb restoration, folding and switching back to caret following on an owned 1024×768 Xvfb
display. Run both the default and `SUZAKU_GTK3_QA_SYNC_MODE=1` transports; screenshots/logs are
retained with `SUZAKU_APP_QA_KEEP=1`. `candidates` remains the separate full caret-follow gate.
`auto-layout` starts without saved settings in a private Phosh-labelled session and uses the
production detector. Its 36 workflows include actual manual override, restarting with that
override, restoring Auto, restarting again, and the shared bottom-layout input checks.
Each layout now includes three private offline-pack byte-budget workflows: Unicode
single-entry overflow, aggregate-frame overflow and JSON escaping. They install with the
adjacent `suzaku_tool` before host startup, then verify real drawing, number adoption,
Backspace undo and exact card-click submission. Follow/bottom/auto counts are
`T + 20` / `T + 29` / `T + 32`, where `T` is the complete observed English card
count. The earlier 26/33/36 checkpoint used six cards; 0.8.6's installed default
follow-caret check has ten cards and 30 workflows. These numbers do not establish
new bottom/auto acceptance; the counts below remain historical validation records.
Both transports of all three suites are included in the Linux CI workflow. This does not qualify
physical touch, GNOME Shell/native Wayland positioning, or install the changed binaries into a
desktop session.

Local validation on 2026-10-03 passed the all-features regression, final panel regression,
strict Clippy, ShellCheck, 17 private native UI checks, and both IBus transports for all
30 bottom-layout plus 23 follow-caret workflows. First failures exposed hidden-window
fixture clicks, overlapping collapsed controls, an over-constrained vertical hit tolerance,
and candidate rendering before the resize acknowledgement; the fixes retain the original
timeouts and assertions. The follow-restore fixture now moves to a genuinely different
vertical caret anchor rather than requiring movement from an already edge-clamped position.

The automatic-layout follow-up passed 1,079 non-ignored all-features tests, strict Clippy,
ShellCheck, the 17 opt-in native UI checks, both transports of the 33 Auto and 23 caret-follow
workflows, and the 30 manual-bottom workflows with the default transport. The desktop fixture
resolved this machine to `follow-caret` via `linux-dmi-non-mobile`; the private Phosh fixture
resolved to `bottom-dock` while preserving explicit overrides across process restarts.
An extra `cargo check --locked --no-default-features --all-targets` did not pass: unchanged
core icon/platform modules still import GPU types and `winit` without feature guards. This
existing feature-boundary issue is not repaired by the layout work; the validated build uses
`--all-features`. Its first failure is retained separately from the passing regression logs.

## Refactor Policy

This repository is intentionally being kept in a refactor-friendly early state.

Current codebase rules that the project is trying to hold:

- keep modules small enough to reason about
- separate shared IME logic from platform lifecycles
- separate system-host code from debug companion UI
- let README describe the current codebase, not the historical prototype

## Current Refactor Snapshot

This repository was recently cleaned up in two important ways:

- the GPU scene builder no longer carries the old unused `*.inc` and `*_macro` fragments
- the top-level README now describes the current architecture instead of the original single-file prototype story

That makes the current structure a better base for continued platform work, especially Android and system-host integration.
