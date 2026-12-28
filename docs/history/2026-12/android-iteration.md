# Android keyboard modules and test groups

2026-12-27 · Local work on top of `e920866` (0.12.4, build 73).
[Code ownership](../../../android/development.md#what-survives-a-keyboard-rebuild) ·
[Run a group](../../../android/development.md#work-on-one-keyboard-feature) ·
[Earlier touch checks](android-ergonomics.md)

## Which edit causes a native build

The Android branch of [build.rs](../../../build.rs) has no native build
step of its own. Cargo previously treated a Kotlin comment as a reason to
recompile the Android library. The script now declares its own input on
Android. Gradle still calls Cargo. The other platform branches are unchanged.

In a separate copy of the source snapshot, a single Cargo worker built
each debug library with the local NDK 28.0.13004108 and warm dependencies.
Each trial ran `cargo build --offline --locked --lib --no-default-features`
with the corresponding Android target. Times are wall seconds for that
command on one Linux host.

| Target | Kotlin edit before | Three Kotlin edits after | JNI source edit | Dictionary edit |
| --- | ---: | ---: | ---: | ---: |
| x86_64-linux-android | 5.926 | 0.164, 0.165, 0.164 | 5.877 | 5.875 |
| aarch64-linux-android | 7.179 | 0.164, 0.165, 0.165 | 7.528 | 7.578 |

The verbose logs showed a rebuild on the first Kotlin edit, reuse on all
six later edits and compilation on both native edits per target. The new
script produced the original library bytes for each ABI. Appending a newline
to the embedded English JSON changed both library hashes. Restoring the
files brought both hashes back. Rust dependency files still included the
JNI session, all four language files and 25 offline packs. These measurements
exclude Gradle, Kotlin compilation, APK packaging and keyboard runtime.

## What moved

The working input service had grown to 3,036 lines during the touch work
(2,733 at the base commit). The initial split left 2,314. The service
still owns the connection, editor policy, choice of typing surface and
delivery. View bindings now belong to
one dock. The native page adapter and candidate sizing rules can run under
JVM tests without the Android UI.

Write and the assistant share [inline keyboard editing](../../../android/app/src/main/java/dev/suzaku/android/ime/InlineDraft.kt).
Enter can add a line break only in multiline Write. An empty Backspace or
a full draft stays on that surface. The owning service keeps the assistant's
view, connection, editor generation, original page and return preview in
one binding. The settings card and the final review share the same test
for an actual change. The service checks live preferences again at Apply.

Immediately before the test split, the keyboard suite contained 9,123
lines including extra failure diagnostics. All 219 existing keyboard
scenario bodies were compared after moving them, accounting only for
the class indentation, annotation and receiver. The same JUnit class and
method names call the same scenarios. Each JUnit instance gets a fresh
editor session. The runner checks the correspondence in both directions.
At that point the longest of 20 scenario files had 691 lines. Three new cases covered
the moving bubble, a retired toolbar and the language picker across surfaces.

For the reverse lookup, try `--impact` in the
[functional network](../../functional-network.md#querying-and-maintenance).
An edit to `WritingReturn.kt` mapped to F84, the broader F56 inventory and
the R27 contract. The query reported drift and failed before the manifest
was updated. The same paths, tests and contracts came back after calibration.
The query has no effect on product scores.

## Failures during the split

- A delayed click on a detached handwriting button changed the **new**
  landscape keyboard. The test retained the real old control and called
  `performClick()` after detachment. The toolbar now checks its dock,
  attachment, visibility and enabled state before dispatch. The test also
  tries the old clipboard and overflow controls.
- One later pass rejected every old click but the next Backspace left two
  letters without a composing range. A measured dock alone cannot confirm
  editor readiness. The regression dispatches the detached actions as
  soon as the new dock appears, then requires the two letters to be marked
  before Backspace and a single marked letter afterward.
- A separate failure happened before any gesture. Repeated Android 15
  instrumentation launches lost focus at the first empty editor on passes
  9, 6 and 9 of three independent attempts. A temporary callback saw
  `View.sizeChange` clear focus. Another run recorded a 2,400 px host,
  63 px top padding and a 2,337 px IME inset. The actual IME window was
  865 px high. The focused scroll view reached zero height. Omitting the
  explicit show request still failed on pass 12, so that change was removed.

The [debug editor](../../../android/app/src/debug/java/dev/suzaku/android/ime/ImeTestActivity.kt)
keeps the last layout of a focused form during an empty viewport.
The [session](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestSession.kt)
requires usable space again before interacting. It never reissues a gesture
or takes focus back. The original 15-second editor deadline and field,
connection and candidate checks remain. No personal app adopted a new
inset policy. The diagnostic stack collection was removed.

Two tests then ran together in 18 fresh instrumentation processes on one
disposable API 35 guest at 200% text. All 36 checks passed. Seven launches
observed a deferred empty viewport. Twelve launches used the pre-existing
first blank editor rebind. These counts overlap. A separate check of the
original folded-button drag passed 12 consecutive runs, seven with that
initial rebind. The technical cause of the [earlier post-drag timeout](android-ergonomics.md#full-catalog-at-200-text)
is still unconfirmed.

## Keeping the right draft and page

- At 200% text on both API 29 and 35, changing only the language in
  Write, returning to quick typing, opening and closing the assistant and
  returning to Write lost the Chinese selection. Back previously retained
  only edited text or an answer. It can now retain just the language pair
  for that field. The test also deletes the last letter in `hi`, checks
  that Write has Chinese and `h`, and verifies a fresh English draft in
  the next field. The 35-case selection passed on both guests. After
  unifying inline key handling a 48-case selection passed on both guests.
  These selections overlap.
- A JVM fixture returned no next page. The assistant replaced the first
  page of `ni` with an empty snapshot, making 你 disappear. Both inline
  surfaces now keep the original page on a missing, malformed or mismatched
  result. A **new spelling** without results must still retire the old page.
- A test adapter with a page reader but no movement entry point raised
  `UnsatisfiedLinkError`. The adapter now switches to single-page reads
  in that case. A rejected move leaves paging enabled. Neither event
  selects anything. These two failing tests passed after the changes.
  Only the test adapter deliberately omitted the movement entry point.

## First-pass selection

The [Android check planner](../../../scripts/android-checks.py) reads the
same implementation paths as `--impact`. It looks up each input file
independently. A shared file that needs both emulator profiles retains
those checks even alongside a file with its own small group. Only the
emulator runner expands groups into JUnit names. The planner uses that
same function to validate its selections without starting a guest.

At the initial split, all 263 files in `android/app/src` produced a plan.
There were 61 distinct command combinations. For 126 files, the first
device pass used Android 15. For 82 files it used Android 10 with a system
theme change. The other 55 produced both full commands. All requested
classes matched the compiled JVM results and the 254-case device catalog.
This checked the selections, without executing all 61 combinations.

The two-case drawing example in the [guide](../../../android/development.md#work-on-one-keyboard-feature)
ran twice in fresh instrumentation processes per system. The Android 10
guest used English, the Android 15 guest used Simplified Chinese and both
used 200% font size. The initial strip, second page, language menu and
mid-swipe message had matching dimensions and bytes between the two
passes on each system. The images were 320 × 228 and 1080 × 865 pixels
respectively. They came from the debug keyboard view with a synthetic
editor. No device screenshot was taken.

## Loading only the active tool

The earlier shell inflated 32 optional XML views on the first tool visit.
A view-tree check, including hidden controls, found all four tools after
opening just the sticker picker. The [shell](../../../android/app/src/main/res/layout/ime_auxiliary_drawers.xml)
now creates a scroll area and a container. [Each tool](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuDrawerViews.kt)
has an independent layout. Comparing the extracted trees with the original
children preserved each element and its attributes.

| Tool | XML views when first requested | Separate behavior |
| --- | ---: | --- |
| Stickers | 1 | Builds the current editor's actions dynamically |
| Handwriting | 10 | Keeps the canvas and stroke cancellation together |
| Clipboard | 6 | Reads the disposable sample only on an explicit visit |
| Voice | 15 | Owns the level meter, transcript and action row |

On API 29 and 35 with 200% text, the [tool scenario](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeToolCases.kt)
opened each tool twice with a marked draft. It checked creation order,
view identity, two synthetic clipboard reads, two synthetic speech starts
and cancellations, then detached controls after a theme rebuild. Counts
above exclude dynamic buttons. This measures view creation only.

The night-mode test passed its own assertions but exported the same light
frame name twice. The runner rejected the duplicate. The return frame now
has its own name. A 38-case API 29 run verified 34 drawings, including
byte-identical light frames surrounding a distinct dark one.

## Editor handoff

One full Android 15 run at 200% reported 20 consecutive failures at cases
161 through 180 of 254. All timed out **before** typing, with a focused
field but no focused input window. The window manager reported the editor
in front. The input dispatcher reported no focused window and marked the
editor invisible with alpha zero. This observation does not identify a
platform root cause.

A smaller test demonstrated the teardown race. Immediately after
`finish()` the old window was still attached and focus had not moved.
The [test session](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestSession.kt)
now waits for detachment and focus transfer. The original setup deadline
and assertions still apply. The check neither refocuses an editor nor
replays a test. Three successive window replacements, the tool scenario
and the two cases on either side of the original failure passed together
on both systems.

The [draft field](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuDraftField.kt)
identifies a binding by reference. Two tokens that compare equal still
cannot exchange drafts. The [JVM cases](../../../android/app/src/test/java/dev/suzaku/android/ime/SuzakuRotationDraftTest.kt)
also check absent field IDs and changed selections. This identity holds
neither editor text nor an input connection. Rotation still verifies the
exact suffix, and a voluntary hide uses the original composing range and
cursor anchor. Folding the keyboard has a separate layout-only match.

## Candidate width and activation

On Android 10 at 320 dp and 200% text, the idle hint took 254 px in a
216 px viewport. A passive label now fits the viewport independently of
clickable words. The first fixture incorrectly assumed the third item
on page two of `ni` was short. Its ten characters measured 284 px. The
revised checks use page one for three short conversions and page two for
the real long choice. The first two conversions keep priority. Where the
remaining space allows a 48 dp target, an oversized tail can show an
ellipsis and open the full preview.

Three of four checks failed before the change. The empty label overflowed,
the tail had just 34 px exposed and a direct Android click on a clipped
local word wrote it immediately. The touch path already checked visibility
at press and release. The local activation path now also checks the line
at click time, including clicks without pointer events. This exercises
the Android click handler, without testing a physical accessibility service.

The first correction exposed another failure. After scrolling to
`hello, how are you?` and typing the next letter the anchor stayed put,
but the text needed 235 px in a 168 px viewport. The new check opened
review and the test timed out expecting a direct choice. An individually
scrolled label can now use the largest measured size that fits, down to
the ordinary size. Longer lines still need review if clipped.

The same ten cases passed at 200% on API 29 and 35. On API 29 the line
measured 160 px in the same 168 px viewport. On API 35 it measured
554 px rounded in a 580 px viewport. Both kept the exact offset, then
inserted the full sentence once. Temporary dimension reports were removed.
The position and insertion assertions remain.

## Checking a change by filename

Before the shared window cleanup the service had 2,296 lines. The JUnit entry file
had 489 lines. Its 228 scenarios lived in 20 files, the largest with 784
lines. The complete device catalog included another 32 tests.

Every one of the 268 files under `android/app/src` produced a plan. Of
those files, 131 selected Android 15, 82 selected Android 10 with the system
theme test and 55 selected both full profiles. All 62 distinct command
combinations resolved against the compiled JVM suites and the device
catalog. This checked command selection. Two earlier edits also exercised
their actual [first passes](../../../android/development.md#work-on-one-keyboard-feature).

| File | JVM classes | JVM passes | Android 15 passes |
| --- | ---: | ---: | ---: |
| `WritingReturn.kt` | 5 | 59 | 28 |
| `SuzakuDraftField.kt` | 15 | 127 | 112 |

The [repository check](../../../scripts/test-functional-tensor.py)
now evaluates the declared scopes using just Python and source files.
In-memory changes to a JVM class name, its package or an IME scenario
name failed the check. Restoring the original inputs passed. This
source check cannot establish that Gradle compiled or ran those cases.

The [runner](../../../scripts/android-emulator.py) previously accepted
an otherwise intact report with every position removed, conflicting
positions on the same event or the total missing on one event. All three
mutations reproduced on both earlier 254-case reports. The runner now
requires unambiguous positions and totals for each named event when
matching a selection. Both intact reports retained their original counts.

## Build comparison

Debug, Online and Preview each passed the same 216 JVM tests in 31
classes, including every one of the 159 test names at `e920866`. Each
variant ran separately. Lint found the same 14, 12 and 12 warnings as
the [rebuilt baseline](android-ergonomics.md#build-and-test-boundaries)
respectively, matching file, severity, issue ID and message.

The four APKs passed signature, archive and alignment checks. The app
IDs, versions, declared permissions and signers matched the reference.
Each app's ARM64 and x86-64 libraries matched its own reference bytes,
including all 44 JNI exports and 16 KiB ZIP and ELF alignment. These
comparisons use the fresh source build described above. The discrepancy
with some historical APK hashes remains unexplained.

## A toolbar timeout after rotation

The first 260-case run at standard font size on API 35 failed at case 171,
`aHeldMicrophoneCannotStartListeningInAnotherEditor`. After switching to
landscape, the test timed out waiting for the voice button. It had not
pressed the button or moved to the second editor. This failure did not
demonstrate speech recognition starting in a different field.

Cases 170 through 172 then passed in the original order in six independent
instrumentation processes on one fresh Android 15 guest. Neither APK
changed between the failure and those 18 checks. The original timeout
remains unexplained.

The [tool lookup](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestSession.kt)
now takes compiled resource IDs in all 13 callers. It requires an enabled
node and a visible, enabled control on the actual keyboard. It may open
More only if the tool is absent and both representations show More as
available and closed. Timeout details distinguish window focus, usable
viewport, dock layout and both sets of control states. No text is reported.
The deadline remains 15 seconds. The application APK stayed byte-identical.

## Cancelling the system keyboard picker

The first attempt to time the 28-test writing plan failed at case 24.
The synthetic AI test saw the Android picker, then could no longer confirm
ownership immediately before Back. In a two-test reproduction the same
check failed in the local paging case in the second process. JUnit reported
four failures across those two tests, including later setup and teardown
timeouts. The instrumentation status showed only the teardown error. The
runner now also reports the first JUnit method and source location when
available. Replaying both reports located the earlier check in
[`ImeLanguageCases.kt`](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeLanguageCases.kt).

Requiring the row to keep its exact position across the editor change
also failed, in the third process. One diagnostic guest lost adb during
its identity checks and ran no tests. A fresh guest passed ten processes.
The next guest caught a movement in the first process. The row moved
12 px up. Seven observations from 534 to 1,125 ms after opening showed
the **same** active, focused Android window and the same new position.
The editor lacked window focus throughout those observations. This
explains the coordinate failure. Earlier reports contained no geometry.

The test now checks the window ID across both phases and measures the
row separately in each. It requires two consecutive matching observations
of the visible Suzaku label in Android's focused, active window before
changing the synthetic editor and again before Back. A different window
or a premature return of editor focus aborts the action. Both phases
share the original 15-second deadline. The editor change and Back each
occur at most once. The temporary timing probe was removed.

On that test build the two picker cases passed in 15 new instrumentation
processes on one API 35 guest and six on API 29. The 28-case Android 15
writing plan then passed in 89.061 seconds of device test time.

## Closing a stack of test windows

The next full Android 15 run at standard text size failed at case 10,
`voiceSetupIsExplicitEvenWithAnApprovedChatAndNeedsNoMicToTurnOff`.
The setup page had started and resumed. It never got input focus, so
the test did not reach the voice controls. The preceding test had already
returned to the practice field when teardown requested a second finish
of the credential activity. Android logged the duplicate. The system
launcher gained input focus for 79 ms and lost it before the next
activity started. The display was awake. The input dispatcher reported
no focused window and marked later windows invisible at alpha zero,
including the system launcher. The sequence establishes overlapping
cleanup. It does not establish what left the display layers invisible.
The run hit its 1,200-second limit. The last observation before the
deadline contained failures for at least 45 distinct cases. These included
four provider flows, nine settings cases and 32 keyboard cases.

[TestActivityWindows](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/TestActivityWindows.kt)
now gives the credential flow, standalone settings, pairing and editor
tests one way to release their windows. It closes each child at most once
and waits for window detachment and a focus transfer before closing the
parent. The whole stack shares a single deadline. The provider flow uses
JUnit teardown so a cleanup failure cannot replace a failed setup assertion.
An interrupted adb run reports known test names from complete status
events only. Neither a partial report nor a nonzero exit can pass.

Keeping the application APK byte-identical, the new instrumentation APK
passed 29 window and settings cases in three successive processes on
each API. The two adjacent cases ran in the original order every time.
During the failure, parent close preceded child destruction by 892 ms.
Two observations after the change showed child destruction 87 and 28 ms
before parent close. This verifies the ordering on those runs.

Separately, simulated interruption of 118 saved failure reports covering
63 distinct first-failure names retained the first failing case reported
by instrumentation in each. These were offline checks of the runner.
The first failing **case** does not always identify the original assertion
when the final JUnit summary is unavailable.

## Repeating the writing plan on a fixed build

With the shared test helper, 269 Android source files now resolve to 62
distinct plans. The helper itself selects both profiles. That brings
the number of files that require both to 56. The other counts are unchanged.

Two fresh Android 15 guests used the same application and test APKs, the
default text size and the same locale. The following times come from JUnit.
They exclude compilation, startup and installation.

| Run | Device cases | Time |
| --- | --- | ---: |
| [First pass for WritingReturn.kt](../../../android/development.md#work-on-one-keyboard-feature) | 28 passed | 99.107 s |
| Full API 35 catalog | 259 passed, one system theme assumption | 556.156 s |
| Full API 29 catalog, including the system theme test | 260 passed | 430.380 s |

The first pass selected the language, writing and assistant bridge cases.
All 28 appeared in the full run. This example measures the time to get
feedback on one change. Full acceptance still requires both profiles.

## Distinct images from shared scenarios

The 145-case narrow-screen selection and the 130-case Chinese selection
passed their assertions but failed the drawing audit. The fixed lists
in a separate local collector omitted four and ten scenes respectively.
In both receipts two tests used the same filenames for a spoken settings
proposal and its revision. The [checked-in exporter](../../../scripts/android-emulator.py)
rejected each receipt before reading a single file.

The two branches of [the shared scenario](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeSettingsCases.kt)
now use different prefixes. Each instrumentation process reserves a
name before drawing and reports the image only after closing the file.
The host still rejects duplicates. The change affected only the test
APK. Both cases ran together twice on each API at 200% text. Each
process returned four distinct files with the reported dimensions.

On the first full capture on API 35 the host command terminated with
status 143. No complete device result was available. The system OOM
counter had not increased. The cause of the termination is unknown.
That attempt is excluded. A new guest ran the entire command with the
same two APKs. No results were combined across attempts.

| Full capture at 200% | Device cases | Verified keyboard drawings |
| --- | --- | ---: |
| Android 10, English, 320 × 640 dp | 260 passed | 110 |
| Android 15, Chinese, 1080 × 2400 px at 420 dpi | 259 passed, one system theme assumption | 107 |

All 107 shared names appeared on both devices. The three extra drawings
cover the system theme transitions on Android 10. The initial and final
light drawings matched byte for byte and differed from the dark drawing.
These are offline views of the keyboard with synthetic inputs, including
the voice and model responses. They exclude the host editor and system UI.

## Stopping a local run

A subsequent standard-size Android 15 command also ended with status 143
before a complete result arrived. It left about 1.1 GiB of guest files.
The OOM counter again showed no increase. Both interruptions remain
unexplained. Neither contributes to a passing result.

The command-line [runner](../../../scripts/android-emulator.py) now unwinds
its existing cleanup on `SIGTERM`. A subprocess comparison sent a real
signal while the runner was inside a simulated device test. With the base
runner the subprocess died from the signal and left its directory behind.
With the change it called the device shutdown path, removed its own
directory and exited with code 143. The neighboring control directory
remained in both cases. This checks the host cleanup path with a device
stand-in. It cannot establish the origin of either interruption or cover
`SIGKILL`. Embedded callers with a custom signal handler retain it.

Later, the outer command for an Android 15 selection at 130% text
reported 143. It left about 1.5 GiB and no runner exit record. The
launcher log ended before the 130-case receipt. The OOM counter was still
unchanged. The directory was removed only after its exact name matched
the launch, its port was free and neither a process nor an open file
used it. The available evidence cannot show which processes received
which signals.

A separate host regression interrupted the guest shutdown itself. In
two subprocesses the simulated device sent a real `SIGTERM` to the
runner during `terminate()`. One had already received a signal during
testing. Both exited 143 before calling `wait()`. Both now wait for
the guest while its directory exists, leave the control directory alone
and exit 143 without exporting drawings. The existing 20-second grace
period and final wait after a forced stop are unchanged. This reproduces
a cancellation race independently of the three interrupted commands.
A repeat with an actual Python child standing in for the emulator
confirmed that the runner collected the child before removing its
directory in both cases.

### Cancelling and starting the next guest

A separate check booted a temporary Android 10 emulator, verified its
identity and sent the runner a real `SIGTERM` in place of instrumentation.
The runner exited 143 with no remaining directory or partial drawings.
The immediate ADB check **failed**. A second trial observed the process
gone but the serial still listed as offline 6.65 ms after return. It was
absent at the next observation, 110.26 ms after return.

The [runner](../../../scripts/android-emulator.py) now waits for its child
and then observes the disappearance of that exact serial for up to two
seconds. No device is disconnected. An occupied port still fails before
launch. A cleanup failure blocks frame export and keeps any earlier test
failure visible. The original cancellation check passed, and a second
run found no entry 6.12 ms after return.

A test also delivered a cancellation inside `Popen` after creating a
child but before returning its handle. The earlier implementation missed
the termination call entirely. Launch and teardown now finish under the
same owner. A pending cancellation prevents testing or publishing frames.
A separate control delivered two real signals during each of four phases
in independent processes (launch, test, stop and ADB removal). Each
collected its Python child, preserved the neighboring file and left
no frames. The launch case never began a test. This control substituted
the emulator and ADB. It does not explain the earlier interruptions.

## Cross-check on the final test build

The two APKs were identical throughout the following runs. The first
12 characters of their SHA-256 hashes are `158ee8377cbc` for the app
and `67df8cb0bb41` for instrumentation. Each row used its own guest.
Times cover JUnit execution only.

| Check | System | Text | Passed | Skipped | Seconds |
| --- | --- | ---: | ---: | ---: | ---: |
| Writing return, first pass | Android 15 | 100% | 28 | 0 | 80.849 |
| Full catalog | Android 15 | 100% | 259 | 1 | 585.525 |
| Full catalog | Android 10 | 100% | 260 | 0 | 411.348 |
| Full catalog with drawings, Chinese | Android 15 | 200% | 259 | 1 | 543.561 |
| Full catalog with drawings, English | Android 10 | 200% | 260 | 0 | 426.895 |

Running `python3 -B scripts/android-checks.py WritingReturn.kt` from
the root selected 5 JVM classes with 59 methods and 28 device cases.
The first row measures the device command it printed. Every selected
case passed in the standard Android 15 run as well. For this edit,
the smaller selection gave feedback 504.676 seconds earlier. This
comparison excludes JVM tests, builds, guest startup and installation.

Each full result had start and end events at the same position for all
260 names, including the 129 names in the 0.12.4 reference. All 45 cases
seen failing before the earlier timeout passed in all four runs, as did
the 20 cases affected by the earlier window handoff. The sole assumption
on Android 15 was the system theme tile, exercised twice on Android 10.

The four full runs and the writing sample preceded the shutdown
change in the Python runner. Their complete receipts also passed the
updated validator. The two 200% selections below exercised cancellation
handling on normal shutdown, before the separate ADB removal check.

With the final launch and teardown changes, cancelling a booted Android
10 test guest again produced exit 143 with no leftover serial, temporary
disk or exported frames. The next command immediately reused the same
port. On each API, two fresh instrumentation processes then ran the
language, cancelled swipe and screen coordinate cases at 200%. Each
passed all three and exported four keyboard drawings.

The drawings matched byte for byte **between repeats of the same
selection**. The earlier full catalog used a different sequence.
Comparing the same scenes across those two sequences found pixel
differences in small areas around the icons and the outer A and L
glyphs (at most 416 pixels per Android 10 image). On Android 15 only
the mid-swipe drawing differed, by 182 pixels around the icon. The
dimensions matched. The cause of the raster differences is unconfirmed.

### Full runs after the runner changes

With [the runner](../../../scripts/android-emulator.py) at SHA-256 prefix
`916101e7132b`, the standard Android 10 command with `--night-mode`
passed all 260 cases. The outer command for the following Android 15
run exited 143 without a receipt or a runner exit record. The system
OOM count remained unchanged. The signal source is unknown. After
checking that the guest had stopped, its port was free and no files
were open, we removed the 1.3 GiB temporary directory.

A new Android 15 guest ran the full suite from the beginning. It passed
259 cases with the system theme assumption. Both completed runs used
the same APKs, runner and 1,200-second instrumentation timeout.

### Planning from Git

The final change to the planner and its tests adds `--changed`. This
checkout had 63 tracked edits and 59 new files under `android/app/src`.
Independent Git diff and untracked file lists matched all 122 paths.
The combined plan included both full commands. The single-file plans
still covered 269 files with 62 distinct command combinations.

A temporary Git repository covered staged files, further edits after
staging, non-ASCII names, spaces and new files. Ignored files and paths
outside the source tree were excluded. The index stayed byte-identical.
Removing a staged path during a rename prevented a partial selection.

### Additional layout checks

Eight selections covered 186 distinct cases from the catalog. All 531
executions passed. Counts overlap with one another and the full runs.
The interrupted 130-case command was excluded in full. Its replacement
used a fresh Android 15 guest and the same APKs, selection and deadline.

| Scope | System and text scale | Cases | Keyboard drawings |
| --- | --- | ---: | ---: |
| Touch, Latin shift and editing | Android 10, 150% | 145 | 65 |
| Touch and editor changes in Chinese | Android 15, 130% | 130 | 44 |
| Large labels and touch | Both, 200% | 90 each | 59 each |
| Provider and keyboard settings | Android 10 at 320 dp and 150%, Android 10 at 280 dp and 130%, Android 15 at 130% | 21 each | None |
| System three-button navigation | Android 15, 130% | 13 | 7 |

The drawing audit checked each file against the scene name, dimensions
and text scale in its own run. The two formerly colliding voice paths
now have separate initial and revised drawings. The 280 dp device and
the navigation override used temporary local profiles. The standard
runner keeps its two default display configurations.

### What a second app received

Temporary offline apps on new guests exercised the same debug keyboard
(`158ee8377cbc`) across a process boundary. The editor checked the text,
selection and composing range. These checks repeat the
[touch scenarios](android-ergonomics.md#screen-coordinates-and-moving-keys)
independently of the repository's 260-case catalog.

| Check | Android 10, 150% | Android 15, 130% |
| --- | --- | --- |
| Keyboard handoff | Four returns | Four returns, including picker cancellation |
| Overlapping releases | 12/12 | 12/12 |
| Rapid edits | Three widths | Three widths |
| Keep the next two letters together after punctuation or correction | 36/36 | 36/36 |
| Double deletion, immediate and delayed | 24/24 | 24/24 |
| Double deletion, including a response during the next press | 24/24 | 24/24 |

On each device the last row included 12 cases where the first deletion
arrived during the second press. All 12 retained the new word. A separate
Android 10 run kept both letters together in 54 delayed period sequences.
An earlier Android 10 command for the last row exited with status 143
before a receipt. This was a separate temporary launcher. It left about
334 MiB. The OOM count was unchanged. A fresh run covered the whole row.

The image receiver accepted a 512 × 512 PNG, released its read grant
and could not read a sibling image. A rejection inserted nothing.
An explicit text choice inserted once. Both guests then hid the keyboard
in both directions on page two of `ni`, reopened the original editor
and continued to 你好. A variant held the image grant over a field change.
On Android 15 this variant passed the image checks and the first swipe,
then failed to establish `ni` in the next field. It remains a failed run.

A timing trace in a separate diagnostic build showed the host creating
its new connection 58 ms after focus changed. The test saw key rows
at 116 ms. The IME processed the two keys at 159 and 210 ms, still
using the **old** field. Both composing calls returned true. Neither
editor received the letters. The IME got the new binding at 220 ms.
These measurements describe one reproduction on an emulator.

Waiting for a show callback passed a 30-round diagnostic but failed
on startup with the regular debug app. Android's
[showSoftInput reference](https://developer.android.com/reference/android/view/inputmethod/InputMethodManager#showSoftInput(android.view.View,%20int,%20android.os.ResultReceiver))
describes the limits of that callback. Instead the separate app gave
its three fields distinct editor actions (Done, Next and Search) and
required the corresponding key to appear. Both guests completed the
deferred image and two swipe checks with this change. The in-process
[test session](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeTestSession.kt)
already checks the actual package, field ID and live connection even
when the actions look the same. The keyboard never resends an earlier
tap to a newly focused field.

### Screen taps after returning to the keyboard

The separate app also tried tapping the centers of N, I, H, A and O
instead of using Android's click action. On Android 15 it timed out
after the first swipe. Waiting for the host's keyboard animation
to end was insufficient. With the regular debug keyboard the editor
contained only four letters. Android 10 completed all 14 rounds.

A diagnostic copy recorded the screen positions of the synthetic taps
and which contacts arrived in the keyboard window. An initial check
wrongly assumed the APK contained over 100 resources. Comparing the
complete archives instead showed 95 entries in each, with 94 identical
and only `classes3.dex` changed. In the trace, H was at y = 1,998
before hiding. After reopening, the coordinates supplied through the
accessibility tree put H and A at y = 2,826 on a 2,400 px display.
Neither contact reached the keyboard. O at y = 1,870 did. Clearing
the test cache once still reported the same out-of-bounds H.

The final check used the regular debug keyboard. Each round changed
fields, composed `ni`, moved to page two, swiped away, tapped the same
editor, verified the page and continued with `hao`. In the existing
15-second window the fixture required the host animation to finish
where available and all three key rectangles to match their original
positions. It rejected off-screen letter targets before sending any
contact. It checked both fields after accepting 你好.

| Host observation | Android 10 | Android 15 |
| --- | ---: | ---: |
| First H center differed from the original | 0/14 | 13/14 |
| First H center was below the display | 0/14 | 12/14 |
| Completed with an intact spelling and exactly one acceptance | 14/14 | 14/14 |

No failed tap was repeated. Only the separate fixture checks these
coordinates. The [in-process route](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/ImeHideCases.kt)
uses the views themselves. This finding cannot measure how often
a person's touch misses or how quickly a physical phone responds.
