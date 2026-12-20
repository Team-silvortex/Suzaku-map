# 0.11.9 source preparation — 2026-12-20

[0.11.9 / build 68](../../releases/0.11.9.md) follows
`68b3acdbab427e5078bfb70cf8855889e8650f36`. The published Linux Alpha
remains [0.11.0](../../releases/0.11.0.md).

## Before the version change

Three separate development rounds used fixed, synthetic drafts.

| Study | Live requests | What the offline checks established |
| --- | ---: | --- |
| [Completion timing](cloud-completion-0.11.8.md) | 9 | Typing pauses can combine consecutive edits into one request. |
| [From reply to committed text](cloud-adoption-0.11.8.md) | 5 | Deep completion rejects punctuation alone. Japanese wording survives adoption and Enter. |
| [IBus and the independent panel](panel-prediction-ownership-0.11.8.md) | 4 | Replaying the same panel choice and undo reduced three requests to one. An old answer stayed out after a delete and retype. |

In the last comparison, three requests returned usable suggestions and
one timed out. The local conversion remained available. The sample is too
small to estimate a change in provider speed or response quality.

The full offline Rust run with all features passed 3,856 tests with 42
explicitly ignored. This run used the development tree before the bump.

## Checks on 0.11.9 / build 68

Cargo, the lockfile, the CLI, Android and both macOS bundles agree on
0.11.9. The Android version code and both macOS bundle builds are 68.
All eight version fields were checked against the development tree.

The focused run with all features covered the library, binaries and 98
integration targets. It passed 2,326 tests with 38 ignored. The overlapping
run without default features passed 1,071 with two ignored. Both Rust
documentation examples passed. Formatting and strict all-target Clippy
passed with all features and without default features. The Rust library
passed Android API 29 compilation checks for ARM64, ARMv7, x86 and x86-64.

All 26 isolated Linux UI checks and seven Settings and tool checks passed.
The four native IBus partitions and the custom shortcut checks passed.
The fallback tests included 53 simulated HTTP 503 responses and 53 timeouts.
In each IBus mode, default and synchronous, the private displays ran 24
GTK3 input workflows and 30 candidate paging and caret workflows.

We also ran `panel-wait` and `cloud-wait` in both modes.
The panel made one request across three adoptions and undos.
The GTK3 fixture held a reply during a deletion and retype, then returned
the earlier answer after the draft revision changed. Only the fresh answer
reached the new list. The [replay instructions](panel-prediction-ownership-0.11.8.md#repeat-the-checks-offline)
use loopback services and need no cloud account.

## Scope

The version checks made no live model requests. Linux UI tests used
software rendering and private sessions. Physical input latency, Wayland,
device testing and native macOS and Windows execution remain outside these
local checks. This source update includes no release tag or installation
package.
