# 0.12.1 source preparation — 2026-12-22

[0.12.1 / build 70](../../releases/0.12.1.md) follows
`9e8b07d916d1c139e2d7813313deff098fcde433`. The published Linux Alpha
remains [0.12.0](../../releases/0.12.0.md).

## Before the version change

The [keyboard handoff record](../../../android/README.md#keyboard-handoff-checks-on-2026-12-22)
describes local Android builds that still identified themselves as
0.12.0 / build 69. They used synthetic text in dedicated practice fields.

- On a Redmi K50 running Android 14, switching back kept the editor and
  caret. Language changes, the wheel and folding were checked in separate
  sessions. Direct activation with the optional service remains unverified
  on that phone.
- On an Android 15 emulator, the first extended run lost the Japanese
  composing range on rotation 69. After the fix, two uninterrupted runs
  each completed 27 rounds and 98 rotations in just over 30 minutes.
  A separate four-cycle recording caught and verified the fix for a
  misplaced bubble during the fade.
- Four synthetic model calls exercised the host provider. Three used
  an isolated Android assistant with a host-side adapter. No provider
  credential was installed on the phone. These checks cover explicit
  chat requests only.

## Source version

The Cargo manifest, lockfile, Android application and two macOS bundles
use 0.12.1. The Android version code and both bundle builds are 70. The
version step changes eight values in those five files. The app identifiers
remain separate for the online and offline trials.

## Android build 70

Debug, Online and Preview each passed the same 101 unit tests with no
skips. Lint found no errors and reported 17, 15 and 15 warnings respectively.
The Rust checks covered the four API 29 Android targets in the development
and test profiles.

Both trial APKs passed signature verification against their respective
build 69 trial certificates. Their ARM64 and x86-64 libraries passed the
16 KiB alignment checks. Only Online declares Internet access. Both
manifests disable backups and cleartext traffic. Build 70 was checked
locally without installing it on the K50 or distributing either APK.

## Linux graphics

With automatic adapter selection under Xvfb, 23 UI cases passed before
`native_panel_input_does_not_wait_for_status_probes` stopped at device
creation. Vulkan selected the discrete NVIDIA adapter despite
`LIBGL_ALWAYS_SOFTWARE=1`. The selected adapter returned `Device(Lost)`
before the input assertion ran. The runner exited with status 101. The
kernel recorded two Xid 32 events for that test process in the same second.

The [software comparison](../../development/testing.md) used the Mesa
Vulkan ICD and EGL vendor file for the test process only. The adapter log
confirmed CPU rendering with llvmpipe. All 26 UI cases passed with the
original assertions and deadlines. The discrete GPU failure remains open.

## Input and settings

The isolated [Assistant workflow](../../../scripts/test-linux-assistant.py)
ran with a real GTK editor, a private X11 display and synthetic input. It
covered F6 and pointer handoff, returning to a parked caret, adopting
and undoing candidates, and pressing Escape without another editor change.
The English, Chinese and Japanese pages all passed. Nine targeted settings,
tool and data recovery checks passed. The Secret Service round trip ran
separately with a temporary keyring.

The locked all-feature Rust suite passed 3,906 tests across 200 result
groups including doctests, with 43 explicit ignores and no filters.
With default features disabled, the library, CLI, macOS host target and
LeseLang worker tests ran on Linux. They passed 1,106 tests with three
explicit ignores. The suites overlap. The command-line tool printed
`suzaku-map 0.12.1`. Both configurations passed strict Clippy.

## Settings test correction

The first software run stopped in the slow settings suite. A thread
exited while `check_custom_language_pending_boundaries` read its
`/proc` task name. The observer raised `ProcessLookupError` before it
could check that the canceled worker had exited.

All four local counters now use the [shared settings worker
counter](../../../scripts/fixtures/native_probe_cleanup.py). With a
simulated disappearing task and one live settings worker, all four old
counters raised the error and all four replacements counted one worker.
The fixture still fails on a missing host task directory or a permission
error. The original worker limits, file checks, deadlines and historical
hashes remain in force. The 22 script suites passed 325 tests. Only test
scripts and documentation changed after the Rust and Android checks.

One complete run with the corrected observers passed the 26 Mesa UI
cases, native IBus with HTTP fallback, custom shortcuts, offline packs,
legacy inline preedit and slow settings I/O. This included all 28 cases
in the previously interrupted boundary check. The panel, host, probe and
CLI binaries matched their original checksums throughout. Documentation
checks passed 129 tests and resolved all 300 packaged audit links.
