# 0.11.2 source preparation — 2026-12-07

## Scope and metadata

The user selected **commit and push only** for **0.11.2 / build 61**, based on
`90b15fd6f98d9b47d9669931c8c98601da2acf60` (0.11.1 / build 60). This preparation
creates no tag, GitHub Release or installation package and restores no scheduled
task. The representative published download remains
[0.11.0 Linux Alpha](../../releases/0.11.0.md); its accepted source and package
receipts retain their original scope. The [version notes](../../releases/0.11.2.md)
describe this source update.

Five authoritative files change eight values: Cargo manifest and root lockfile
package versions, Android version name/code, and the short-version/build pairs
in both macOS plists. Dependency versions, vocabulary, offline packs and SDK
are outside the metadata bump. No personal installation, input service,
configuration or global authentication is changed.

## Development evidence retained

- [Functional network recalibration](functional-network-recalibration.md)
  records schema-v2 relations, ownership and evidence categories, separately
  scoped implementation slices, unchanged earlier maturity vectors and the
  earlier Space synchronization. This source preparation performs no new Space
  write or scheduled maintenance.
- [Assistant deadline and keyboard retry admission](assistant-deadline-and-retry.md)
  records timeout reporting while a physical worker remains occupied, shared
  pointer/keyboard admission and preservation of retired-work notices.
- [Explicit settings-form replacement](assistant-explicit-form-reset.md)
  records same-identity copying and default-to-default Load/Clear replacing
  unapplied fields while preserving conversation-owned composition.
- [Same-composer focus and IME ownership](assistant-composer-refocus.md)
  records accepted/rejected preedit preservation through presented same-field
  clicks and the held-Enter regression after IME Commit.

These dated records preserve their original source baselines, failures,
corrections, assertions, time limits and test counts. Their statements about
uncommitted work and unchanged version metadata describe the earlier
investigations. They are not rewritten as 0.11.2 results or summed into a new
release total. The source digest indexes registered implementation/test files,
not whole-repository bytes, a package or remote acceptance.

## Post-bump verification

Temporary logs are under `/tmp/suzaku-release-0.11.2.m6lkl4/`; these are diagnostic
files, not published artifacts. Each receipt retains the actual child-process
exit status, command and elapsed time; timings are not performance claims.

Rust checks use toolchain 1.95.0, locked offline dependencies, at most two build
jobs per invocation and serial tests. Selected-target, headless, private UI and
static checks remain separate evidence; overlapping suites are not added
together. The selected full-feature Rust command is:

```sh
cargo test --locked --offline --all-features --lib --bin panel --bin suzaku_tool --test leselang_worker -- --test-threads=1
```

`related.log` completed with actual exit 0 in 101.158 seconds. The library had
946 passed / 2 ignored, panel 420 passed / 30 ignored, CLI 53 passed and worker
integration 15 passed: **1,434 passed, 0 failed, 32 original explicit ignores,
zero filtered**, across these four targets. This is not the complete project
suite or Doc-tests.

The independent `scripts/test-linux-ci.sh ui` gate (`ui.log`, actual exit 0,
106.255 seconds) passed **26 unique checks**: 25 panel checks and the
single-instance CLI startup check. The gate used private Xvfb, D-Bus and XDG
state. Explicit Mesa Vulkan/EGL driver selection and recorded adapter diagnostics
establish llvmpipe CPU rendering for this run, not personal desktop or hardware
GPU acceptance. Named ignored checks were selected individually; they are not
added to the four-target total above.

The first static command (`static.log`, exit 2) named the nonexistent
`scripts/test-native-partitions.py` after earlier checks had passed. It did not
run that check, formatting or the final diff check. This was an orchestration
path error, not a test assertion failure. The corrected **whole command**
(`static-corrected.log`, exit 0) used `scripts/test-native-core-partitions.py`:
52 documentation, 21 package-document, 11 pack-shipping, 50 tensor, 21 CI-graph
and 23 native-partition tests passed. The same command passed documentation
validation (17 entries, 519 local links, 596 moved-page backlinks and 1,277
language-page links), all 300 packaged audit links, tensor digest validation,
formatting and `git diff --check`. No product code, assertion or time limit was
changed in response to the wrong path; the original failure remains recorded.

Strict all-target/all-feature Clippy with `-D warnings` passed (`lint.log`,
actual exit 0, 41.563 seconds).

The no-default-features run (`headless.log`, actual exit 0, 78.712 seconds)
selected the library, `macos_ime_host`, `suzaku_tool` and `leselang_worker`, with
the same locked/offline and serial-test flags: **961 passed, 0 failed, 2 explicit
ignores, zero filtered**. Its library contributed 893 passes, CLI 53 and worker
integration 15. The macOS host has zero tests on Linux; this is not macOS runtime
acceptance. This overlapping headless suite is not added to the desktop total.
Strict no-default-features/all-target Clippy also passed with `-D warnings`
(`headless-lint.log`, actual exit 0, 31.765 seconds).

## Metadata and preservation

Independent comparison confirmed the five authorities/eight values at
0.11.2 / build 61. All 372 dependency packages and 371 registry checksums match
the parent. Four vocabulary files, 26 pack files (25 JSON plus README) and three
SDK files retain their exact 967,668 bytes. Their sorted 33-file SHA-256 manifest
digest remains `b1579d929a0f9e1a2ca32be840597d11014442a1a910d1b649a248f74ed099d4`.

The original 10 architectures, 4 criteria, 71 functions, 51 implementations,
81 cells, 227 evidence records and all semantics match the parent's prefixes
exactly. Current totals are 75 functions, 57 implementation slices, 87 cells,
253 evidence records and 17 relations; six new cell vectors are `[2,2,null,null]`.
The registered path union remains 631 files, with post-bump source digest
`e1e13918c77f8f53e7d652a3835e60dd981530f8a66ed9d2411ddc9c2160aed2`.
This preparation snapshot records its parent and dirty state before committing;
it does not predict its own commit hash or change historical source identities.

Gitleaks 8.30.1 scanned all 168 parent-history commits with redacted output and
no findings (`secret-history.log`, actual exit 0, 5.653 seconds). Staged-change
scanning also passed without findings (`secret-staged.log`, actual exit 0,
0.362 seconds). These local scans do not substitute for the remote secret gate.

Diagnostic log identities (temporary evidence, not installation artifacts):

| Log | SHA-256 |
| --- | --- |
| `related.log` | `9b14272d34add035311811936d507e17e55e91f463b6ff09fa2bdbd7dd2fa32d` |
| `ui.log` | `253a5f0ea63889c2ff2c0ee94c3d3af7602a8e7c0cb9879bc15785de8844dffb` |
| `headless.log` | `a11ab3f2cccf279f376c04f91d58d98af486d09ecce2536514f9223e178184d6` |
| `static.log` (incorrect command path retained) | `e722c1bc8aacab6c88188290b81b3ac3abcbdeaab052b276db912c0de2a7e53f` |
| `static-corrected.log` | `686aa9ccdc1d84524363a80674baedb6a5eb43f0dfeda618fba513d419712ce2` |

No exact-commit remote CI, package verification, publication, personal-desktop,
physical-keyboard or real-model acceptance is established by this preparation
record. Synthetic event-handler and private graphics checks retain their
platform and rendering scope. Cancellation or timeout does not prove a remote
provider did not execute or bill a request. The exact source commit and remote
push are reported after the final commit; this file cannot contain its own
commit identity.
