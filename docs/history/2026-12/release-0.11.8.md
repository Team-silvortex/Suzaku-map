# 0.11.8 source preparation — 2026-12-13

[0.11.8 / build 67](../../releases/0.11.8.md) follows
`bcb45141dc116af20589a9fc6adfda5ee29feafc`. The public Linux download
remains [0.11.0](../../releases/0.11.0.md).

## Development checks before the version change

The [candidate window study](candidate-latency-0.11.7.md) compares the
parent source with the resizing and rapid-edit changes. Its measurements
cover the test environment and workloads described there.

On the [Android development build](../../../android/README.md#candidate-actions-and-rendering),
all nine input flows passed together on a disposable Android 10 x86-64
emulator. They included a press held through typing and erasing a letter
within one frame, callbacks from a detached pager after rotation, and a
fresh tap on **你们**. The original spelling survived the stale gestures.
Strict Clippy passed for the development and test profiles on ARM64, ARMv7,
x86 and x86-64 Android targets.

The isolated Linux checks passed 26 UI cases and all four native IBus
partitions. The panel tests included a plugin changing the text behind
an identical caption before a redraw.

## Checks on 0.11.8 / build 67

Cargo, the lockfile, CLI, Android and both macOS bundles agree on 0.11.8.
The debug APK's manifest reports code 67, matching the two macOS build
numbers. The app and instrumentation APK signatures verified. Both
ARM64 and x86-64 libraries exported all 25 JNI methods declared by the
app. The app passed the 16 KiB alignment check. An explicit rerun of
the Android unit tests passed all 68 cases. The emulator results above
belong to the development build before the version change.

Formatting and strict all-target Clippy passed with all features and
without default features. The static checks covered CI routing,
native fixtures, documentation and the functional inventory.
The audit check resolved 300 links in the source tree.

The serial Rust run with all features passed 2,040 tests and ignored
36 opt-in cases. It covered the library, the panel, the CLI, two Android
host tools and 59 integration targets. GitHub CI runs the full suite.
The overlapping run without default features passed 1,052 tests and
ignored two opt-in cases. Both editor documentation examples passed.

All 26 isolated Linux UI checks and the four IBus partitions passed again
on the versioned tree. The fallback partition included 53 simulated HTTP
503 responses and 53 timeouts. The GTK3 tests passed 30 native paging
and caret workflows and 39 bottom-layout workflows on private displays.

ShellCheck 0.11.0 reported SC2329 on a cleanup function called only by
the install fixture's exit trap. Moving the two cleanup commands into
the trap removed the warning and the old suppression. ShellCheck passed.
An isolated check with a temporary child verified exit codes 0 and 13
with the child running and already finished. This check did not install
packages or run the container upgrade suite.

## Scope

This source update has no release tag or published installation package.
The checks do not cover physical Android touch latency, haptic feedback,
native macOS or Windows execution, or live model quality.
