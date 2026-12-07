# 0.11.1 source preparation — 2026-12-07

## Scope

The user explicitly selected **commit and push only**. Prepare 0.11.1 / build 60
from `d51ac13d30e2703ac7b969ee7f0946d203f13215`, without a tag, Release,
installation package, personal installation or restored automation. The
published download remains [0.11.0](../../releases/0.11.0.md).

The five version authorities change eight values: Cargo package and lock entry,
Android name/code, and the two macOS short-version/build pairs. Dependency
versions, vocabulary, offline packs and SDK are not part of this bump.

## Development evidence retained

- [Upstream worker compatibility](leselang-upstream-refresh.md)
- [Shared operation preparation](assistant-operation-preparation.md)
- [Candidate availability](assistant-candidate-busy.md)
- [Storage recovery](assistant-storage-recovery.md)
- [IME composition ownership](assistant-composition-ownership.md)

These records keep their original failures, corrections, limits and test counts.
They are not added to a new release total or reclassified as full-project,
real-model, personal-desktop or remote-CI acceptance.

## Post-bump verification

Temporary logs: `/tmp/suzaku-release-0.11.1.8NotfT/`.
Rust uses toolchain 1.95.0, locked offline dependencies, at most two build jobs
per invocation and serial tests. Timings are diagnostic, not performance claims.

The exact selected Rust command is:

```sh
cargo test --locked --offline --all-features --lib --bin panel --bin suzaku_tool --test leselang_worker -- --test-threads=1
```

Its first sandboxed attempt (`related.log`, exit 101, 46.314 seconds) stopped
after the library: 833 passed, 111 failed, 2 ignored. The sandbox denied local
socket operations. Of the 111 failures, 89 directly reported permission denial,
13 reported fixture-bind EPERM, one returned permission denial instead of the
expected timeout, one saw EOF after a denied helper socket operation, six wrapped
listener initialization as `CallbackUnavailable`, and one reported `Error`
instead of the expected missing-socket `Unsupported`. The last log omits its
underlying errno, but the source's permission-error mapping is consistent with
this environment. No independent product regression was identified by that
read-only failure audit; no assertions or deadlines were changed.

The same command then completed with local socket permission (`related-local.log`,
actual exit 0, 83.775 seconds): library 944 passed / 2 ignored, panel 412 passed /
30 ignored, CLI 53 passed and worker integration 15 passed. Together these **four
targets** contain **1,424 passed, 0 failed, 32 explicitly ignored, zero filtered**.
This is not the complete project suite or Doc-tests. Separate UI/headless/worker
checks overlap this scope and are not added to that total.

Strict all-target/all-feature Clippy with `-D warnings` passed (actual exit 0,
45.866 seconds); formatting passed (3.010 seconds). Static checks passed:
52 documentation tests, 21 package-document tests, 11 pack-shipping tests,
34 tensor tests, 23 native-partition tests and 21 CI-graph tests. Documentation
validation found 17 entries, 509 local links, 588 moved-page backlinks and 1,263
language-page links; all 300 packaged audit links resolve. ShellCheck passed for
the changed Linux gate. The tensor retains 71 functions, 81 cells and prior
maturity scores; its source digest is
`7932ac99fb313533358b06bb6bbc45e39529a7d54ab4cdc53e20465fb6896e97`.

Version review confirmed all five authorities/eight values. All 372 dependency
packages and 371 registry checksums are unchanged. Four vocabulary files,
26 pack files (25 JSON plus README) and three SDK files match the parent;
the sorted 33-file `sha256sum` manifest digest is
`b1579d929a0f9e1a2ca32be840597d11014442a1a910d1b649a248f74ed099d4`.
Existing Gitleaks 8.30.1 scanned all 167 parent-history commits with no findings
(5.803 seconds, redacted output). The separate staged-change scan also passed
without findings (redacted output). This does not substitute for the remote
secret gate.

The separate private UI gate (`ui.log`, actual exit 0, 149.976 seconds) passed
all **26 unique checks**: 25 panel checks and the CLI single-instance startup
gate. It uses private Xvfb, D-Bus and XDG state, not the personal desktop. Mesa
reported missing DRI3 support, but no assertion failed. Despite the software
rendering environment flag, the glyph fixture reports NVIDIA RTX 4050 / Vulkan;
this is not evidence of a purely software renderer or other GPU acceptance.

The no-default-features run (`headless.log`, actual exit 0, 84.912 seconds)
selected the library, `suzaku_tool`, `macos_ime_host` and `leselang_worker`:
**959 passed, 0 failed, 2 ignored, zero filtered**. The macOS host target has
zero tests on Linux; this does not qualify macOS runtime. The CLI was then
rebuilt with all features (`cli-build.log`, actual exit 0, 7.813 seconds).
Against that fresh executable, all **48** explicit official-worker integration
methods passed (`worker.log`, actual exit 0, 9.866 seconds). The worker SHA-256
was independently rechecked as
`8726aae0118e3e9db82981ff1b76387682b640e9a60c175f0028d2adab41b0bb`, matching
the source identity recorded in the upstream refresh. This does not test native
CLI scripts, personal IBus, live cloud authentication or a real model.

Strict no-default-features/all-target Clippy with `-D warnings` also passed
(`headless-lint.log`, actual exit 0, 32.751 seconds).

Diagnostic log SHA-256 identities (temporary files, not published artifacts):

| Log | SHA-256 |
| --- | --- |
| `related.log` (sandbox failure retained) | `7cb8bdc2629e6152e251b528f16c86983dc7deb1bf0dfe4f33e73e227d8d8a54` |
| `related-local.log` | `c2cce76992a91279dcfba01932ee83a3bf265cb1532e53af6315cc57e36fe2c6` |
| `ui.log` | `72901fe0897bd2a31a38b597c2148eab5a403cb32952d989006643fb8fdbe810` |
| `headless.log` | `d55bbc6afa8662ad1c82af56f57298ece83e441ba2f8059df41a5204d8e9a415` |
| `worker.log` | `9fc78a0942a34234060185727aaea093c0d63725593f3cccb8f2e20e6c9b0164` |

No remote CI result, package verification or publication is established by this
preparation record. The exact source commit and remote push are reported after
the final commit; this file cannot embed its own commit hash.
