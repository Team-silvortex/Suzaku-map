# LeseLang 0.5.0 on Linux

On 2026-12-21 Suzaku tested the registered LeseLang 0.5.0 candidate on the
0.11.9 working tree based on `e010a78a0c5e6b840fe8142beaf10e5de6fdf1af`.
The tree also contained [long sentence improvements](long-completion-0.11.9.md).
This trial used synthetic data, local processes and private input sessions.
It made no model requests and did not change the installed input method.
For current commands see the [integration guide](../../development/leselang-integration.md).

## Build identity

| Item | Value |
| --- | --- |
| [Registration](https://github.com/Team-silvortex/leselang/blob/75d5026b63871d41519754f552ec0434c0b0708c/project/version.json) | `75d5026b63871d41519754f552ec0434c0b0708c` |
| [Worker source](https://github.com/Team-silvortex/leselang/blob/dea5b4e52addb7aa17a43eb6b439f91d85c13aae/hosts/registered/Cargo.toml) | `dea5b4e52addb7aa17a43eb6b439f91d85c13aae` |
| [Build inputs](../../../scripts/leselang-worker.json) | Rust 1.98.0, lean profile, locked and offline |
| Locally prepared x86_64 worker SHA-256 | `6c68ee8a37d01a5ce8d660106e2103a2efabb716998d7c9780931920c2f7d17c` |
| Scalar discovery SHA-256 | `be1067a9116e95bdabe5c2fdb66c3b949dac936508f2aee19b65f808079816c3` |
| Previous worker source | `14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d` (0.3.7) |

The registration follows the source commit, whose own version file still
describes 0.4.9. The [builder](../../../scripts/prepare-leselang.py) reads
the registered Git objects and keeps both upstream dependency graphs outside
Suzaku. A version banner or discovery reply alone cannot authenticate a binary.

Early builds from random source paths produced different executable hashes
despite identical discovery bytes. Cargo assigned different identifiers to
path dependencies outside the host workspace. The builder now reserves a
stable export path per revision, remaps source and Cargo paths, builds in a
fresh temporary target and releases its own export. Independent builds in
this checkout matched both the executable and receipt. This observation is
limited to the same machine, checkout path and toolchain. A conflict test
preserved changed bytes, a damaged receipt, an extra file, a symlink and an
occupied build directory.

## What went through the official worker

- The original interoperability trial passed 53 of 54 methods with the new
  executable. Its explicit 0.3.7 version check correctly failed. The updated
  [trial](../../../scripts/test-leselang-integration.py) verifies the registered
  version and discovery digest. All 61 methods passed against 0.5.0 in the
  full and headless builds and on the restricted pipe path.
- The pre-upgrade Suzaku CLI also passed the original 54 methods with each
  worker when the test copy pinned the exact version under test. The only
  other change to the temporary copy resolved the shipped examples from
  the repository. Both checks kept the old discovery shape and operation grants.
- The nine [shipped programs](../../../examples/leselang) ran in 19 scenarios.
  Ordinary execution and profiled execution with v1 and v2 diagnostics yielded
  identical reports after removing timing data. All 19 runs missing a required
  grant returned only an error. The initial test count guard still expected 60
  and exited 1 despite the 61 successful methods. It now requires 61 with zero
  skips and reports mismatches explicitly. All three final runs exited 0.
- With the new host and a separately built 0.3.7, the original 54 methods
  passed with the new `compile_diagnostics_v2: false` field in the expected
  discovery summary. Ordinary runs send no new options. A profiled `nihao`
  read returned `你好` with v1 on both workers and v2 on 0.5.0. Requesting
  v2 from 0.3.7 returned `unsupported_compile_diagnostics`.
- The [upstream interface reader](../../../scripts/fixtures/suzaku_catalog.rs)
  checked each registered signature and derived the exact `lese.tasks` catalog.
  The local, native and settings catalogs contained 10, 8 and 2 read tasks.
  All 12 executable tasks matched the upstream-generated programs in
  result and effect count. Native discovery never opened an IBus connection.
- A separate comparison used all ten draft tasks on `hel`, `nihao` and
  `nihongo` and both settings tasks on fresh previews. Each case ran twice
  on 0.3.7 (ordinary and profiled v1) and four times on 0.5.0 (ordinary,
  v2 alone, profiling alone and profiled v2). All 192 invocations agreed
  on the observable task reports, including the effect count. Candidate
  lists contained `hello`, `你好` and `日本語` respectively.
- Ten [upstream nesting cases](https://github.com/Team-silvortex/leselang/blob/dea5b4e52addb7aa17a43eb6b439f91d85c13aae/fixtures/application-operations/scalar-nesting-v2.json)
  used Suzaku revision and candidate weight reads with matching signatures.
  Five programs produced 16, 16, 17, 32 and 32 effects. The remaining five
  produced one syntax nesting rejection, three call limits and one node limit.
  The control depth reason was checked separately with a local fixture.

## Lifetime and owner checks

Default execution still starts a fresh worker for one task. The host keeps
64 operations, 10,000 initial Fuel, explicit grants and revision validation.
No sequential pool, cross-application job launcher or new native grant was
enabled. The 37 distinct operations and 33 Assistant proposals stayed fixed.

| Check | Observation |
| --- | --- |
| Stream setup | One restricted environment allowed `socketpair` but rejected `shutdown`. Selecting a pipe before spawn restored the same checks without retrying a task. |
| Slow reader | In three real worker runs, a 4,608-byte socket send buffer and a 50 ms pause delivered a single intact 28,904-byte terminal frame. All 4,096 escaped input characters survived. An additional CLI run checked the socket type before handing both launches to the official worker. |
| Shared deadline | A local delay fixture spent 340 ms in discovery and requested another 340 ms before ready. A 500 ms task stopped at about 505 ms before start. A late response after start stopped at about 506 ms. Both failures published no result and had a single execution launch. These are fault injections, not latency targets. |
| Result verification | Controlled workers attempted skipped, reordered, stale and extra reads and a forged list. None produced a task result. Unknown timing data was discarded. |
| Reclamation | Success requires the report, EOF on stdout and stderr and a zero exit before the original deadline. Failure retires the process group. A timeout alone makes no claim about earlier effects. |
| Native ownership | Nine groups in [private IBus](../../../scripts/test-leselang-native.py) covered composition, undo, Unicode, limits, target identity, context, privacy and receipt validation. Native actions still require a live owner and one-time grant. |

## Regression scope

The first restricted run denied all 16 private socket binds. Three upstream
socket tests also required normal Linux socket operations. Rerunning in
isolated temporary homes with local sockets enabled passed the native
fixtures and the upstream registered-host suite (94 passed, one explicitly
ignored release benchmark). The application tests used no personal account,
physical keyboard, external model, release package or installed worker.

| Local run | Observed result |
| --- | --- |
| Full offline Rust regression with all features | 200 result groups including doctests. 3,885 passed, 42 explicitly ignored, none failed or filtered out. |
| Headless Linux CI selection | 1,094 passed, two opt-in local model tests ignored. |
| Strict Clippy with all targets | Both all features and no default features passed with warnings denied. |
| Private graphical suite | All 26 passed, including the two display-dependent Assistant tests excluded from ordinary runs. |
| Private IBus | The lifecycle, composition, recovery and fallback partitions passed, as did the separate custom shortcut gate. |
| Repository checks | 268 CI guards and 140 documentation, tensor and distribution tests passed. All 300 packaged audit links resolved. |

These runs overlap. The 412 focused host, CLI, worker, sync, Assistant and
panel checks are a subset of the Rust coverage. The GUI checks used Xvfb
and software graphics. No CI run or distribution package was requested.

Android API 29 library checks passed for arm64, armv7, x86 and x86_64 using
NDK 28.0.13004108 and no default features. These checks exercise compilation.
The external worker transport remains Linux-only.
