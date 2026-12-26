# Project maintenance and regression record

26 December 2026 · Working tree based on `3ba9002` · Source 0.12.2 (71)

[Contributor setup](../../../DEVELOPMENT.md) · [Test index](../../../tests/README.md) · [Android development](../../../android/development.md) · [Feature map](../../functional-network.md)

The starting checkout already contained changes to Android input, provider
setup, Lese operations and documentation. The baseline here is that checkout
before maintenance. These observations do not imply publication, a new
build number, a physical-device run or an additional live model trial.

## Finding a test after the move

The old `tests/ime_engine.rs` entry compiled five fixtures that Cargo also
built as standalone targets. The same 62 cases ran twice. The six groups
below use Cargo's directory convention. A fixture belongs to one entry
point. Tests that start themselves as child processes keep independent
targets.

| Target | Purpose |
| --- | --- |
| [ime_engine](../../../tests/ime_engine/main.rs) | Core and GPU scene coverage |
| [draft_edits](../../../tests/draft_edits/main.rs) | Editing, context, lifecycle and protocol |
| [english_context](../../../tests/english_context/main.rs) | Spacing and retained context |
| [pinyin](../../../tests/pinyin/main.rs) | Chinese boundaries and continuation |
| [romaji](../../../tests/romaji/main.rs) | Japanese boundaries and release tails |
| [panel_layout](../../../tests/panel_layout/main.rs) | Controls, settings and localized rendering |

All 50 original fixture bodies matched byte for byte after accounting for
the extra directory level in one catalog include. The comparison used
Cargo's all-feature test executables, `--list` and `--list --ignored`,
normalizing each moved case by its module. The 358 cases in the six
groups passed together with one test thread and again with two.

| All-feature debug build on the same Linux host | Starting tree | After maintenance |
| --- | ---: | ---: |
| Rust harness executables | 199 | 154 |
| Integration executables | 187 | 142 |
| Combined size of those integration executables | 1,692.2 MiB | 1,306.8 MiB |
| Integration cases listed, including duplicates | 2,272 | 2,210 |
| Distinct Rust cases across all executables | 3,903 | 3,905 |
| Explicitly ignored cases | 43 | 43 |

The two additions exercise [reflow and clearing](../../../src/bin/panel/assistant_view/history.rs).
All 64 assistant view cases passed in a focused run, including the
[controller and rendering tests](../../../src/bin/panel/assistant_view/tests.rs).
The size comparison sums executable file lengths from Cargo's JSON build
messages. It excludes dependencies and caches. It measures the steady
cost of these targets separately from a one-time local cache cleanup.

The original [October ledger](../2026-10/pre-reorganization/manifest.json)
and its six archives remain byte-identical. Original paths and commands
inside historical records refer to their original tree. The
[lookup table](../../../tests/README.md#paths-in-the-october-archive)
maps all 16 affected file names in those archives to their current source.

## View ownership and lifetime

The [assistant controller](../../../src/bin/panel/assistant_view.rs)
routes events and validates presented targets. The [scene](../../../src/bin/panel/assistant_view/scene.rs)
lays out the window. The [transcript](../../../src/bin/panel/assistant_view/history.rs)
owns the message limit, display proposal, page anchor and one reflow cache.
A redraw can reuse that cache until text, locale or geometry changes.
Clearing also clears cached pages and pending page focus.

On Android, [keyboard rows](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyboardRows.kt)
own key reuse and repetition. The [touch handler](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuKeyTouch.kt)
treats an event for a retired key as a cancellation of that key alone.
[Candidate chips](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuCandidateChips.kt)
bind views. The [service](../../../android/app/src/main/java/dev/suzaku/android/ime/SuzakuInputMethodService.kt)
keeps the editor, page and commit authority. The unused standalone
candidate layout was removed.

The first reproduction switched ordinary editors. That reused the same
button and failed the setup check. The corrected reproduction opened the
assistant, saved its Backspace view, then returned to the original editor.
With the current Backspace held, replaying a down/cancel from the detached
button failed on the original build with
`Detached Backspace interrupted the active key`. Checking only at click
time allowed the stale down event to replace the repeat owner. The fixed
test requires one deletion in the original editor and no change in the
second. A separate test covers a late answer and a retired Enter key.

The [instrumentation cases](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt)
and transcript tests cover these boundaries. The last column follows the
[keyboard lifecycle review](lese-keyboard-settings.md#stale-work-and-recovery).

| Question | Authority and observable boundary | Review |
| --- | --- | --- |
| Is the input still valid? | The current dock owns the view. History pages use a content revision, locale and cell grid. | AL-04, AL-09 |
| Is work still running? | Each repeat callback checks its current button and press before deleting. | AL-01 |
| When is state released? | Key cancellation removes repeat callbacks. Clearing the transcript retires its page cache. | AL-03 |
| Who accepts a result? | The active editor and current candidate page resolve clicks. A real Enter touch checks the answer at both press and release. | AL-04, AL-05 |
| What external effect occurred? | The synthetic editor verifies the resulting text. Network delivery, billing and remote acknowledgments remain untested here. | AL-06, AL-08 |
| Which draft owns the input? | The assistant and editor own separate presses and drafts. A stale release cannot transfer that ownership. | AL-09, AL-10 |

Provider deadlines, retries and settings resets were outside this change
(AL-02, AL-07, AL-11). The records below separate fixture failures,
application failures and complete re-runs (AL-12).

## Inventory and documentation

After accounting for the test moves, the [functional tensor](../../functional-tensor.json)
grew from 887 to 1,023 distinct implementation and test paths. The 136
additions include the new modules, build inputs, tools and test fixtures.
The inventory associates the manual local retention tool with package
maintenance. It does not run the tool. Two repeated Android entries were
removed. The catalog still has 75 features and 87 associations. All scores
are unchanged. The [repository
test](../../../scripts/test-functional-tensor.py) checks source coverage
independently of the digest so that an unregistered file is visible.

[Android setup](../../../android/README.md) now links directly to typing,
smart mode, assistant and development guides. The 35 former fragments
remain addressable. The dated records moved to [Android trials](android-trials.md).

The [history index](../README.md) now covers all 66 monthly records and
55 earlier reports. Of those, 62 previously lacked a direct link from
the index. Their addresses stay available to existing release and package
documentation. The [navigation tests](../../../scripts/test-documentation.py)
check the index against both locations.

The first package check verified translations but missed English originals.
An independent link walk found 15 missing Markdown files in **each** layout.
The [packager](../../../scripts/package-docs.py) now lists the five Android
guides, test index, seven early design notes, native settings guide and
font patch notice by exact path. The [package tests](../../../scripts/test-package-docs.py)
check original and translated pages, local Markdown links and fragments,
and exclude neighboring builds, workflow files and machine configuration.
Staging and verification passed with 287 static documentation files in
the tar layout and 282 in the Debian layout. Five top-level guides account
for the difference. Code links still require the source checkout. No
distribution binary was built or installed for this check.

## Reproducing the checks

Use the [Rust and Linux commands](../../development/testing.md) and the
[Android commands](../../../android/development.md). The Linux checks
use temporary home and configuration directories. The Android runs used
synthetic text and model fixtures in Debug, which declares Internet access.

### Android

The [debug, online and preview builds](../../../android/development.md#check-both-trial-variants)
each passed 158 JVM cases with no skips. These suites overlap.
The two trial APKs contained ARM64 and x86-64
native libraries, passed signature and ZIP checks and retained separate app
IDs. Of the two trials, Online declared Internet access and Preview
omitted it. These were local trial builds.

Lint reported zero errors. Warning counts fell from 17 to 14 in debug
and from 15 to 12 in each trial variant after removing the unused layout
and using plural resources for the handwriting count. Remaining findings
include physical left and right positioning, touch accessibility, target
API and orientation of the test activity. The Gradle plugin still reported
deprecations. The second build completed without the earlier metaspace
pressure warning.

The first full API 35 run reported seven failures on a read-only clone.
The guest reported a Keystore database I/O error while the overlay reached
the host's per-user temporary storage limit. Repeating the complete suite
on an empty disk-backed guest with the same APKs cleared those failures.
The [runner](../../../scripts/android-emulator.py) now creates a fresh
device under `target/`, verifies its identity before changes and removes it
on exit. Its [host tests](../../../scripts/test-android-emulator.py) cover
occupied ports, guest replacement and incomplete instrumentation reports.
Only named test results count. Timing messages and assumptions cannot
increase the pass count.

| Instrumentation profile | Passed | Skipped |
| --- | ---: | ---: |
| API 29, 320 × 640, system theme tile enabled | 110 | 0 |
| API 35, 1080 × 2400, default profile | 109 | 1 |

The skipped case requires the opt-in system theme tile. The API 29 run
exercised it and checked restoration. These are x86-64 emulators. Strict
Android Rust Clippy passed for x86-64 and ARM64 in the library and test
profiles. ARM64 received compile and package checks only.

### Host checks

Two local artifact tests originally failed under a custom `TMPDIR`.
The [fixture](../../../scripts/test-local-artifacts.py) now explicitly
uses the report location the tool accepts and checks that a different
temporary root stays outside that boundary. All 18 cases passed with
both temporary directory configurations. No retention rule was changed.

The 22 supporting checks included 304 reported Python tests. Separate
documentation, packaging and feature-map suites passed 57, 25 and 53
tests respectively. Rust formatting and strict Clippy passed for all
targets with all features and with default features disabled.

| Local check | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Full Rust suite, all features | 3,864 | 0 | 43 |
| Headless library, CLI, macOS host skeleton and LeseLang worker tests | 1,124 | 0 | 3 |
| Pinned LeseLang 0.5.0 worker with the local CLI | 64 | 0 | 0 |

The complete Rust run exited successfully and reported 155 distinct
groups with no filtering. Its two documentation tests run separately
from the 3,905 listed cases. The headless build checks the macOS skeleton
on Linux only. The worker check verified the build receipt against the
[pin](../../../scripts/leselang-worker.json) and the executable digest
before running the [integration suite](../../../scripts/test-leselang-integration.py).
The rows have overlapping coverage. A separate [IBus protocol check](../../../scripts/test-leselang-native.py)
passed all nine edit-without-commit groups on the rebuilt host and
synthetic Factory peers.

### Linux input and windows

The [isolated UI gate](../../../scripts/test-linux-ci.sh) passed 26 named
cases, including the single-instance launch check. All 174 reported glyph
samples had zero missing glyphs. Both the default and inline preedit runs
completed the four native IBus sessions for lifecycle, composition, recovery
and fallback. Each run included 40 English, 40 Chinese and 26 Japanese
local HTTP 503 and timeout cases. The custom shortcut and slow settings I/O
checks also exited successfully.

The [assistant workflow](../../../scripts/test-linux-assistant.py) ran in
four private sessions with GNOME Text Editor. JWM on Xvfb and Mutter
with Xwayland each passed with the default IBus client and with synchronous
delivery. The checks exercised F6, the first key after returning, adoption,
undo, one-time review, explicit commit, English, Chinese and Japanese pages,
caret restoration and Escape. Both Mutter runs also verified click targets
after moving and resizing the window.

The first Mutter launch stopped before the application started because
the compositor looked for its default plugin in the system directory.
The local launcher selected the matching `libdefault.so` with
`--mutter-plugin` from the verified Ubuntu package. All four runs completed
in a new sequence. Neither window manager was installed on the desktop.
The private sessions logged portal warnings. No claim is made about
the personal desktop's portals, audio or hardware keyboard.

The shell running several checks exited with status 143 during the focused
offline pack check. A success line was present but there was no process
receipt for that command. The sender of the signal is unknown. The same
pack command in a fresh session passed all 14 workflows and exited with
status 0. This separate run kept the original assertions and deadlines.
A later uninterrupted run of the full sequence also exited with status 0.
It covered UI, default IBus, custom shortcuts, offline packs, inline
preedit and settings I/O in that order.

### Local disk use

Before moving the tests, the [package-scoped cleanup](../../development/testing.md#prepare-the-build-environment)
was previewed against the original Cargo target names. The four Linux
development executables were retained. Only the selected package's
development output was cleaned. Cargo reported 47,212 files and 17.5 GiB
removed. The number below includes rebuilt tests and local backups.

| Allocated space on this checkout, measured with `du -sk` | Before | After rebuilding |
| --- | ---: | ---: |
| Project including generated files and Git metadata | 25.43 GiB | 10.09 GiB |
| Cargo target directory, included above | 24.43 GiB | 9.10 GiB |

The net reduction was about 15.34 GiB. Stale build outputs account for
most of it. A byte check matched the earlier digests for 3,164 retained
build and dependency files and 131 distribution files. These measurements
describe one working tree. They do not predict installation size.

A separate copy restored from the starting archive contained 1,536 files.
Applying just the maintenance changes there reproduced all 1,554 files
in the working tree, including executable flags. Reversing the patch
restored the starting copy byte for byte. The comparison excluded ignored
build output.

## Earlier snapshot note

This is the previous free-form note from the tensor. Its dates and scope
belong to earlier work. New measurements belong in dated records.

<details>
<summary>Prior note, preserved verbatim</summary>

```text
Lese keyboard settings on 3ba9002. See E-lese-keyboard-2026-12-26 for the isolated worker and the Android owner. Android everyday input on 3ba9002. See E-android-everyday-2026-12-26 for separate device, emulator and workstation observations. Maturity scores are unchanged. 0.12.2 / build 71 source preparation on c86e53e. See docs/history/2026-12/release-0.12.2.md for build and device coverage. The published Linux Alpha remains 0.12.0. Spoken revisions, iterative continuations and the local sticker picker on c86e53e. See E-android-daily-input-2026-12-24. Android smart completion and wheel review on c86e53e. See E-android-smart-2026-12-24. Local Android conversion fix on c86e53e. See E-android-conversion-2026-12-24 for K50 and emulator checks. Maturity scores are unchanged. 0.12.1 / build 70 source preparation on 9e8b07d. See docs/history/2026-12/release-0.12.1.md for verification scope, E-android-switching-2026-12-22 for keyboard handoff, E-offline-provisioning-2026-12-22 for opt-in credentials and E-android-wheel-2026-12-22 for continuation browsing. This work is outside the published 0.12.0 package. 0.12.0 / build 69 registration fixture correction on 03d27d8. The Linux regression now checks interrupted desktop writes. See docs/history/2026-12/release-0.12.0.md. Initial version preparation on e010a78. E-assistant-window-handoff-2026-12-21 covers the Linux focus and presentation changes before the version step. LeseLang 0.5.0 on the 0.11.9 working tree. R10 and R11 now use the registered source, portable read tasks and explicit worker extensions. See E-leselang-050-2026-12-21. Long completion on the 0.11.9 baseline. Six synthetic OpenAI calls compared one draft per language before and after. Offline replays covered selection, undo and editing during a delayed reply. See E-long-completion-0119. Earlier work follows. Source preparation for 0.11.9/build 68 on the 0.11.8 baseline. Four additional synthetic requests through IBus and the panel yielded three usable replies and one timeout. Offline replay checked single ownership, focus and late replies. An adoption follow-up used five new synthetic requests. It found a punctuation-only continuation and a Japanese delivery mismatch. Private GTK3 replay verified both fixes with no further provider calls. Earlier sample follows. Eight of nine synthetic OpenAI requests yielded model candidates. Five of six deep continuations reached slot 2 and were replayed separately through private IBus. The Sol English deep case timed out. An offline follow-up replayed the same nine timings under automatic deadlines and coalesced five synthetic typing sequences from 35 dispatches to five. Earlier local measurements follow. Local regression coverage includes keyboard layer changes, previews after resizing, handwriting targets, label scheduling, tray rasters and the IBus registration projection. The follow-up measures first local candidates, offline pack merges and long host sessions. All 419 candidate vectors are unchanged across English, Chinese, Japanese and the nine-pack Japanese fixture. Panel checks cover locale-specific fonts, texture reuse, repeated atlas overflow, idle subscription and action workers, and presentation lease recovery. A private X11 probe measures first frames and resident memory across repeated settings and Assistant window lifetimes with on-demand glyphs and shared GPU resources. Focus transfer tests cover delayed preedit and commit events between the panel, settings and report. Language-switch checks cover shared font bytes, distinct CJK rasters and repeated labels. Local candidate navigation uses borrowed state and the full snapshot API retains committed history. Input checks cover coalesced IBus reconnects, disappearing number slots, selection after a prediction refresh and cancellation before decoding. A language change with a retained panel draft now performs one local conversion. Provider changes preserve request identity and limit each engine to one active call. Repeated input checks cover empty and learned preferences, exact native byte limits and cached frames after an unavailable glyph leaves view. A private GTK3 and IBus fixture measures individual local edits through the first settled follow-caret presentation in three languages. Paced and five-key burst checks cover ordered typing and backspace, deletion to empty and immediate retyping. The follow-caret view can combine consecutive suffix-deletion paints for up to half a UI frame without delaying host edits or postponing the deadline. Resize checks cover pointer targets, presentation ownership and missing caret geometry. The renderer skips transparent outline centers and fully covered shadow regions. Measurements exclude full desktop startup, physical keyboard and display latency, power consumption and real models. Maturity scores and the R16 published baseline remain unchanged. F56 includes Android offline spelling, checked candidate taps, JNI pages, thumb-side placement, short-window layouts, pressed states and test-only editors. Emulator coverage is separate from physical device acceptance. Current source evidence includes guardian appearance selection (F38, F56) and reviewed keyboard chat (F56, F71) without changing maturity scores.
```

</details>
