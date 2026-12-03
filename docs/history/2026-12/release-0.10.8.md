# 0.10.8 source preparation

Date: 2026-12-03. Baseline: `2b927fe4b8709524d4af3e01f110e0cab1b36167`
(0.10.7/build 57). The user explicitly selected commit and push only: no tag,
GitHub Release, installation package or restored automation.
The [release notes](../../releases/0.10.8.md) describe the product scope.

## Scope and metadata

The change set combines the previously uncommitted Lese native/assistant and
Silvortex preview work with English-first documentation. Authored lexicon JSON,
25 pack JSON files and SDK programs retain their original bytes. The verified
download remains 0.10.6, with 0.10.2 as the rollback reference.

Version/build 0.10.8/58 updates five authoritative files and eight values:
Cargo manifest and root lockfile version, Android version/build, and both macOS
plist versions/builds. A direct reference to already-locked `base64` 0.22.1
(MIT OR Apache-2.0) is added; dependency package versions and checksums do not change.
Old previews, hashes, failures and registration evidence keep their original scope.

## Verification record

Commands use Rust 1.95.0, locked offline dependencies, two build jobs and serial
Rust tests. Each command has a separate full log and receipt with its original
process exit status under `/tmp/suzaku-release-0.10.8.C787Ff/`. Temporary logs may
be removed later. Targeted, headless and opt-in runs are separate evidence, not
extra tests added to a complete-run total.

| Check | Observed result |
| --- | --- |
| Independent final all-feature Rust regression | Exit 0; 3430 passed, 0 failed, 40 explicitly ignored, zero filtered; 334 top-level groups, 1486.445 seconds |
| Headless library, tool, macOS host and worker transport | Exit 0; 815 passed, 2 explicitly ignored, 4 top-level groups, zero filtered |
| Tail preflight after CPU-fixture repairs | Exit 0; 215 passed, 2 explicitly ignored, 32 selected integration targets, zero filtered |
| Strict Clippy, all features and all targets | Exit 0 with `-D warnings`, 59.792 seconds |
| Strict Clippy, no default features and all targets | Exit 0 with `-D warnings`, 43.490 seconds |
| Private software-rendered UI gate | Exit 0; 24 exact opt-in panel tests plus 1 single-instance startup test, 131.044 seconds |
| Official Lese evaluator interoperability | Exit 0; 26 tests against the source-built 0.10.8 tool |
| Private IBus `J` protocol | Exit 0; 7 groups, 2.422 seconds; no physical key injection or personal engine activation |
| Independent Python static rerun | All 28 commands exited 0 (`final2-static-*`) |
| Rust formatting and whitespace | Passed after fixture changes |
| Secret scanning before the release commit | Full 163-commit history and the final staged change set exited 0, with values redacted |

The final Rust command uses `--no-fail-fast` and finishes all 333 distinct Cargo
targets plus the Doc-tests group (which contains zero examples). There are no
duplicate top-level targets. The auxiliary and surface CPU-harness wrappers each
pass once; their internal subprocess assertions are not counted again. The
40 explicit ignores include separately selected UI gates and opt-in/live or
subprocess-only tests; a complete default run is not a claim that every ignored
scenario was executed. The private UI gate above executes 25 selected tests
separately and is not added to the 3430 total.

The static set checks documentation structure/provenance, 52 documentation tests,
21 package-documentation tests, 11 offline-pack shipping tests, 300 packaged audit
links, 34 tensor tests and the CI/native workflow guards. The source inventory has
70 functions and 80 cells; its digest is
`9979c52fcf7d0cd81a098bd6aa4bb9a70dc848bf9d67fc9da3822bd88f62693e`.
Maturity scores are unchanged. Package-documentation tests stage synthetic tar
and Debian trees; they do not install or execute packaged programs.

The interoperability worker was built separately from LeseLang commit
`1122a926b1aa80973dc526dc17180d39ff1fa577`; the executable's observed SHA-256 is
`ae7d95973736569e539d85df15456c474008c7da6d3bf0668080dfd4b2c2365f`.
It is neither bundled nor rebuilt as part of this source release.

### Original failures and repairs

- The polling regression was frozen before its fix. Original semantics produced
  3 failures and 1 pass; aggregating the earliest real wake deadline produced
  4 passes. The assistant's 350 ms acceptance limit was not extended.
- The first static pass had 7 failures in historical native workflow guards.
  The new assistant gate and `J` branch are now projected through exact, bounded,
  separately tested inverse edits. Historical hash constants, old assertions,
  timing limits and the original C branches are preserved. The final static
  rerun is independent of those failures.
- The first complete Rust attempt exited 101 after 1398.974 seconds: 3215 passed,
  1 failed and 38 explicitly ignored in 302 top-level groups, with zero filtered.
  Its failure was the auxiliary-window test's generated CPU harness: 17 missing
  assistant types, fields or methods, not a production binary compile failure.
  The surface-recovery harness had the same stale-field risk. Both fixtures now
  include fail-closed assistant stubs and new focus/resize boundary assertions;
  no production branch or previous assertion was removed. The 32-target tail
  preflight passed, but is not combined with the failed attempt as a full pass.
- ShellCheck 0.11.0 reported `SC2329` for the unchanged container fixture's
  EXIT-trap cleanup function. This nonzero result is retained, not suppressed.
  The exact CI shell-file list passed with the
  [0.9.0 upstream release](https://github.com/koalaman/shellcheck/releases/tag/v0.9.0),
  matching the [Ubuntu 24.04 package baseline](https://packages.ubuntu.com/en/source/noble/shellcheck).
  The upstream archive's locally observed SHA-256 is
  `700324c6dd0ebea0117591c6cc9d7350d9c7c5c287acbad7630fa17b1d4d9e2f`;
  the old GitHub asset supplies no digest, so this is not an independent pinned
  checksum claim. Neither ShellCheck version was installed system-wide.

### Acceptance boundaries

The UI gate uses private Xvfb/D-Bus/XDG sessions and synthetic frames/events with
Mesa software rendering. The native protocol gate creates a private IBus Factory
engine. Rust queue tests use a controlled socket peer, while the `J` gate tests
the real C host separately: this does not establish a whole Rust-queue-to-real-C
end-to-end result or a physical desktop keyboard workflow. An unfinished Compose
sequence followed by `J`/`S` has not been separately exercised through the C host.

Real platform login, account expiry/revocation, independent task permissions and
production cloud providers remain pending. No real account or model call,
cross-platform runtime, hardware-GPU, clean package installation or daily-use
input acceptance is claimed by these local checks.

Local results do not substitute for the pushed commit's remote CI. This task
does not install software, alter the personal input method, perform real
account/model calls or restore scheduled follow-up.
