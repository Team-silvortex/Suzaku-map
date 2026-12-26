# 0.12.4 source preparation

26 December 2026 · [0.12.4 / build 73](../../releases/0.12.4.md) · Parent
`e86b7bf4b7986e7532c371383406565eb0083e91`

The public Linux Alpha remains [0.12.0](../../releases/0.12.0.md).
This source update keeps the existing Android application IDs.

## Device and model observations before the version change

The development builds below still reported 0.12.3 / build 72. Their
records identify the APKs by hash.

- [Assistant entry and dictation](android-voice-entry.md) covers the
  Redmi K50 owner's transcription and insertion checks and the regression
  where an unfinished spelling disappeared.
- [Local and model suggestions](android-live-input.md) compares local
  Pinyin with Balanced and Deep on synthetic examples. All 138 live
  dispatches preceded the written-prefix fix. The later K50 checks
  verified the ordinary online APK and opened the typing review without
  approving a request.
- [LeseLang comparison](leselang-051.md) records the separate worker
  builds and the limits of the Linux keyboard preview.

## Version consistency

The Cargo manifest and lockfile, Android app and two macOS bundle
templates agree on 0.12.4. Android and both macOS bundles use build 73.
The version change touched eight values in those five files. It kept
all dependency versions and checksums intact.

## Android build 73

Gradle built Debug, Online and Preview for ARM64 and x86-64. Each
variant passed the same 159 JVM tests in 26 classes, with no skips.
Lint reported zero errors. The 14 Debug, 12 Online and 12 Preview
warnings matched build 72 by issue, message and file. Gradle also
reported deprecated build behavior.

The three apps and instrumentation APK passed signature and ZIP checks.
Each retained its application ID, signing identity and permissions.
Debug and Online declare Internet access. Preview omits it. Both
architectures passed the 16 KiB ELF and ZIP alignment checks and
exported the 44 JNI methods declared by Kotlin. The libraries matched
byte for byte between Online and Preview for each ABI.

Android Clippy passed with warnings denied for the library and test
profiles on ARM64, x86-64, ARMv7 and x86. The two 32-bit targets were
compile checks only.

The Android 10 emulator passed 129 tests, including the system day and
night switch. On Android 15 the first run timed out looking for
`toolAssistant` after rotating to landscape in
`landscapeAssistantCanTypeOnEitherSideWithFiveRows`. A second clean
emulator ran the complete suite with the same app and test APKs.
All 128 applicable cases passed. One existing system theme case is
reserved for the Android 10 run. The cause of the first timeout remains
unconfirmed. Both attempts used the same assertions and deadlines.

## Linux input and keyboard proposals

The [0.5.1 candidate](leselang-051.md) passed all 64 worker tests using
the new full-feature CLI. The [keyboard example](../../../examples/leselang/keyboard.lese)
proposed a right-handed layout, Baihu by day and Xuanwu at night.
The output matched the earlier 0.5.0 example byte for byte. The preview
reached revision 2 with `device_attached=false` and `persisted=false`.

The [private IBus checks](../../../scripts/test-leselang-native.py)
passed all nine protocol groups. The [GTK application run](../../../scripts/test-linux-apps.sh)
passed 13 groups, including preedit, undo, field changes and focus
while the companion panel was visible.

The [IBus runner](../../../scripts/test-linux-ci.sh) passed its lifecycle,
composition, recovery and fallback sessions. Each of 53 synthetic inputs
(20 English, 20 Chinese and 13 Japanese) ran against both an HTTP 503
and a timeout. Local words and sentences remained selectable. The
separate offline pack run passed 14 workflows. These checks used local
fixtures and made no paid requests.

The first [desktop UI run](../../../scripts/test-linux-ci.sh) stopped
at the first window test, before opening a window. A custom `TMPDIR`
excluded the runner's own configuration directory under `/tmp`. With
that override removed, the full run passed all 26 cases on private
displays. The isolation check, assertions and time limits stayed in
place. These checks used no personal desktop session.

## Rust and documentation

The full-feature run passed 3,871 tests in 155 groups, including
doctests. The same 43 tests as in 0.12.3 were explicitly ignored.
The headless CI selection passed 1,127 tests in four groups, with the
same three explicit ignores. Neither run filtered out any tests.
The two selections overlap. Formatting and Clippy with warnings
denied passed, including the build without default features.

All 22 supporting Python scripts passed, with 306 explicit tests.
The documentation checks covered the two release indexes, the original
archived pages and the links in the staged tar and Debian documentation.
The [functional tensor](../../functional-tensor.json) retained 90 functions
and 105 associations. The preparation checks used a clean source export
for the documentation and manifest checks. They do not establish a
GitHub Actions result or a new binary release.
