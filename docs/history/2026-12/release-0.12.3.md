# 0.12.3 source preparation

26 December 2026 · [0.12.3 / build 72](../../releases/0.12.3.md) · Parent
`3ba900200d2ea1da5ddf73ec2277aaf1b3ae6db9`

This source update keeps [0.12.0](../../releases/0.12.0.md) as the
published Linux Alpha. Android trials use their existing application IDs.

## Earlier development builds

The following checks used a working tree that still identified itself
as 0.12.2 / build 71. They describe changes included in 0.12.3.

- [Everyday typing](android-everyday-input.md) records the Redmi K50
  practice field, the narrow keyboard and separate workstation model calls.
- [Keyboard settings](lese-keyboard-settings.md) covers local commands,
  eight synthetic workstation requests, corrections and confirmation.
- [Project maintenance](project-maintenance.md) records the regression
  cases for retired keys, test regrouping, desktop window checks and
  offline documentation repairs. It retains the initial storage failure
  and interrupted test run alongside the completed reruns.

## Version consistency

The Cargo manifest and lockfile, Android app and two macOS bundle
templates agree on 0.12.3. Android and both macOS bundles use build 72.
The version change updated eight values across those five files.
The feature inventory keeps all 75 functions, 87 associations and their
existing maturity scores.

## Android build 72

Gradle built Debug, Online and Preview from the same source with ARM64
and x86-64. Each variant ran the same 158 JVM cases in 26 classes.
All passed with zero skips. Lint reported zero errors, with 14 warnings
in Debug and 12 each in Online and Preview. The issue IDs, severities,
messages and affected files matched the final build 71 reports. Gradle
also reported deprecated plugin behavior.

The three apps and the test APK passed signature and ZIP checks. Each
matched its prior application ID, certificate and permissions. Debug and
Online declare Internet access. Preview omits it. The instrumentation
fixtures use synthetic responses. The [Android development guide](../../../android/development.md)
now distinguishes offline dependency resolution from app permissions.

Each application library passed the 16 KiB alignment checks and exported
the 34 bridge and 10 pairing methods declared by Kotlin. For each ABI,
Online and Preview carried identical library bytes. Strict Clippy passed
for the library and test profiles on x86-64, ARM64, x86 and ARMv7. The
two 32-bit targets received compile checks only.

### Emulator checks

The [isolated runner](../../../scripts/android-emulator.py) used the same
Debug app and test APK bytes on two disposable x86-64 devices. Both runs
exited successfully and removed their guest directories.

| Profile | Passed | Skipped |
| --- | ---: | ---: |
| Android 10, 320 × 640, system theme tile enabled | 110 | 0 |
| Android 15, 1080 × 2400, default profile | 109 | 1 |

The system theme transition case requires an explicit opt-in. Android 10
ran it and restored the original mode. Android 15 omitted that case.
The suite includes both retired-key regressions, switching editors,
candidate pages, review cards and cancellation of a pending completion.

## Keyboard proposals and editing

The 0.12.3 CLI ran 64 tests with the local LeseLang 0.5.0 worker after
checking its build receipt and executable digest. All passed. The
[keyboard example](../../../examples/leselang/keyboard.lese) returned a
right-hand layout and the Baihu and Xuanwu theme pair in two ordered
proposals. The isolated revision advanced to 2. The receipt reported
`device_attached=false` and `persisted=false`.

The rebuilt Linux host passed nine [private IBus protocol checks](../../../scripts/test-leselang-native.py)
with synthetic editors. These exercise edits without committing text,
including undo, target changes and acknowledgement validation. No
personal desktop input session, real model, microphone or physical phone
was used for this version check.

## Rust and documentation

With the locked dependencies and Rust 1.95.0, both all-target Clippy
runs passed with warnings denied. The two test configurations overlap.

| Configuration | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| All features, including two documentation tests | 3,864 | 0 | 43 |
| Headless library, CLI, macOS host skeleton and LeseLang worker | 1,124 | 0 | 3 |

The all-feature run completed 155 groups and the headless run completed
four. Neither run filtered out cases. Test names, explicit ignores and
per-group results matched the pre-version runs. The macOS skeleton was
tested on Linux. Native platform acceptance is separate.

The 22 supporting checks included 304 reported Python tests. The
documentation, offline documentation layout and feature inventory
suites passed 57, 25 and 53 cases respectively. A clean export of the
proposed Git tree passed the navigation and inventory checks without
local project caches. The tar layout staged 289 static documentation
files and the Debian layout staged 284. All local Markdown destinations
and section links resolved in both layouts. These checks cover
documentation staging only. No package or tag accompanies this update.
