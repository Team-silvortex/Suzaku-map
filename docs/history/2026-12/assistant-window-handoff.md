# Assistant and candidate windows on Linux

On 2026-12-21 we exercised the 0.11.9 development tree with the
[LeseLang 0.5.0 integration](leselang-050.md) on Ubuntu 26.04.1, IBus
1.5.34~rc2 and GNOME Text Editor 50.1. We used real applications with
synthetic documents and XTest input on two private 1024 × 768 displays.

| Display | Coverage |
| --- | --- |
| Xvfb with JWM 2.4.6 and Mesa software rendering | Window frames, activation and the order of X11 windows |
| Headless Mutter 50.1 with a virtual monitor and Xwayland | GNOME session detection, actual root hit regions and rapid input after a focus change. The panel reported Vulkan on AMD Radeon 680M (RADV REMBRANDT). |

## What failed

| Action | Observed before the fix | Expected now |
| --- | --- | --- |
| Prepare `/draft` in a 620 × 460 Assistant window | Page 2 of 3 contained only the operation heading. | Page 2 of 2 includes `suzaku.draft.read {}`. |
| Type `hel`, press Down, visit Assistant with F6, return and press 2 | The draft became `hel2` and Ctrl+Z left it there. | The second card gives `hello` and Ctrl+Z restores `hel`. |
| Repeat F6 or click the exposed input field before F6 | The editor could stay covered or the WM could ignore the next activation. | The active Suzaku editor comes forward. A later focus change wins. |
| Start typing in an application above a manually opened panel | The host and panel agreed on the revision, but the editor covered the cards. | The panel comes above the editor once for the new composition. The editor keeps the keyboard. |
| Revisit Assistant after Enter | The window stayed behind the document. | Click Assistant to review the result, then F6 to resume the independent draft at its original caret. |
| Focus Assistant under Mutter | A successful stacking request still left the panel covering the assistant. | The overlap belongs to the focused assistant. The exposed part of the input panel remains clickable. |
| Switch back immediately or type as soon as the window gets focus | F6 could stall until a repaint. Tab and 2 sometimes responded only on release. | F6 finishes on release. Tab and 2 take effect on press without requiring more input. |

## Reproduction

From the repository root, install the [application test dependencies](../../development/testing.md#run-application-workflows)
and run the following optional checks.

```sh
for mode in assistant assistant-mutter
do
    bash scripts/test-linux-apps.sh "$mode"
    SUZAKU_GTK3_QA_SYNC_MODE=1 bash scripts/test-linux-apps.sh "$mode"
done
```

All four runs passed. The [test](../../../scripts/test-linux-assistant.py) uses
an isolated display, IBus daemon, D-Bus session and temporary document.
Under JWM it checks the actual client and its frame in the X11 stack.
Under Mutter it checks which root child owns points inside and outside the
overlap after moving and resizing Assistant by 80 pixels. It checks that
closing Assistant removes the cutout. The test requests a move and a resize
through X11. It does not simulate a physical drag. Document portal FUSE and
remote desktop portal warnings in the disposable session did not prevent
the private X11 checks or GTK saves.

The test prepares a local read, visits the numbered choices three times,
undoes after another round trip and switches with both pointer and keyboard.
It also runs 16 rapid F6 round trips in each session, checking keyboard
focus on release and the effect of Tab and 2 before releasing those keys.
The standalone draft is `hell|o` where the bar marks the caret. In the GTK
field, `hel` stays editable while the user reviews and authorizes the read.
Adopting `hello` and adding ` world` leaves the saved document empty until
Enter. Explicitly saving after Enter produces `hello world` and its final newline.
Back in the standalone editor, 2 produces `hell2o` without changing that file.
The same GTK window then receives English, Chinese, Japanese and English
input in order. Each choice is undone and adopted again before Enter.
The saved line is exactly `please send me the details.会议什么时候开始？日本語hello`.

An additional run used `wel|come` and the same GTK input. Returning to the
panel produced `wel2come`. A separate 20-cycle XTest run pressed 2 as soon
as the server reported the panel focused. Each choice and undo succeeded.
Visiting a third window retired the old numbered mode.

## Why the first key mattered

The original rapid test timed out on the third return under Mutter.
Two of 40 diagnostic trips resumed immediately after exposing one pixel of
the test window. With the overlap handling disabled, nine of 80 still needed
that extra event. In a separate press test, two Tab presses and two number
presses reached the visible action only after release. The regression above
also failed on Tab with the previous executable.

An experimental 20 ms wake after presenting a frame passed the first
80 rapid trips but missed one of 128 trips with a range of key durations.
We dropped that approach. The [X11 surface](../../../src/bin/panel/x11_surface.rs)
now gives the graphics driver a dedicated XCB connection. Winit keeps its
existing input connection and window. The graphics connection selects no
input events and lives only as long as its surface. If another connection
or a compatible surface is unavailable, the original winit path remains
available. The test checks that both windows actually use the separate path.

The [window layer](../../../src/platform/panel_text_focus.rs) only adjusts
Suzaku's own non-activating window. Under Xwayland it can temporarily exclude
the area behind the focused auxiliary window from both drawing and clicks.
No change to a user's window manager or input settings is necessary.

## Additional desktop checks

An exploratory XTest run on the final development binary used eight fresh
Mutter sessions. It completed 270 round trips with an adoption and undo on
each trip. This included 80 trips with 12 ms key holds, 62 with a separate
check that actions were visible while the key was down and 128 with 18–60 ms
holds. No extra expose or recovery keystroke was sent. Six sessions also
tested a deliberate switch to another application. The old numbered mode
did not return when the user visited Assistant again.

| From F6 release to X11 reporting focus | P50, ms | P95, ms | Maximum, ms |
| --- | ---: | ---: | ---: |
| Panel to Assistant | 6.64 | 7.67 | 8.49 |
| Assistant to panel | 3.71 | 4.89 | 5.68 |

These timings cover already open windows. They include polling the private
server for focus, which does not establish when the new pixels were visible.
In a ninth session, opening and closing Assistant 25 times produced 26
dedicated surface connections including the main panel. The process had
62 open descriptors, including 12 sockets, after the first and last closes.
Two intermediate samples had one more descriptor and socket. Resident memory
after close went from 187,060 to 187,772 KiB. This short test checks resource
turnover and cannot establish long-term memory use.

We also resized Assistant to 420 × 220 and placed it entirely inside the
900 × 548 panel's bounds. Three F6 round trips on each display restored the
expected window under the test point each time.

### Real application fields

Separate exploratory runs used the project's [application fixtures](../../../scripts/test-linux-cross-apps.py)
with a manually opened panel. These are additional observations, outside
the two checked-in Assistant commands. The dedicated VS Code fixture
initially declined to start under a generic panel test. It ran with its
own `vscode` suite, an isolated profile and the original timeout. The
first standalone Mutter launch for VS Code looked for its plugin in the
system location. We selected the matching plugin from the unpacked test
package and repeated the full check without installing it.

| Client | JWM | Mutter/Xwayland | Fields |
| --- | ---: | ---: | --- |
| Chrome | 12 | 12 | Plain, rich and single-line browser input |
| Qt 5 | 24 | 24 | Three widgets with asynchronous and synchronous IBus |
| Qt 6 | 24 | 24 | Three widgets with asynchronous and synchronous IBus |
| VS Code 1.151.1, Electron 43.8.13 | 12 | 12 | Two documents and an input box |

The 144 cases used the same four inputs in each field. English `please sen`
became `please send me the details.`, Chinese `hui yi` became
`会议什么时候开始？`, Japanese `nihongo` became `日本語` and then
`日本語wo benkyoushitai` became `日本語を勉強したいです。`. The final English
`hel` became `hello`. The fixture checked the current context and revision,
adopted the choice, undid it, then adopted it again. The focused field
retained its previous content until Enter and received the chosen text once.

## Boundaries

- F6 carries the choice mode only across a direct trip. A changed projection
  retires it, even if the labels change back. The presented candidate still
  has to match the current draft. Each focus transfer has a one-second limit.
  Reading in Assistant has no such limit.
- Pending edits, private fields, an active native draft and a retained touch
  keyboard keep their existing ownership. Detached typing still requires a
  click on the input field. Only the separate authorization gesture runs the
  proposed read.
- The [private Rust fixture](../../../src/bin/panel/assistant_native_test.rs)
  covers late IME commits, reversed notifications, duplicate focus events,
  a stale source and a changed draft. The history test covers three window
  sizes and all eight UI languages plus the system setting.

### What if the suggestions change during a visit?

Three fresh sessions on each display used the [standalone panel fixture](../../../scripts/test-linux-panel-wait.py)
with a held loopback HTTP response for the same 124-character synthetic
[English draft](../../../scripts/fixtures/candidate_wait.py). We pressed Down
from the text field, opened Assistant with F6, focused its message field with
Tab and returned with F6. Both the local and the updated page displayed
four cards.

| When the response arrived | Keys after returning | What happened |
| --- | --- | --- |
| Before the first Down | 3 | The third card supplied the full 188-character sentence. |
| While Assistant had focus | 3 | The panel resumed editing and appended a literal 3. |
| While Assistant had focus | Down, 3 | The user could select the new third card and get the full 188-character sentence. |

Ctrl+Z restored the original page after each adoption. All six exploratory
sessions observed one request each for the original draft. The initial
test sequence used Escape and then Down, which did not establish the
intended starting selection. All comparisons start with Down directly
from the focused editor.

## Local input responsiveness

The [latency workflow](../../../scripts/fixtures/candidate_latency.py)
drove the Cargo development build in separate private GTK3/IBus sessions.
Vulkan reported llvmpipe (LLVM 22.1.2) with two rendering threads.
Timing starts before XTest sends the first key and ends when the matching
candidate frame has been presented. The single-key column excludes the first
letter and a warm-up cycle. Each language had 100 individual edits and
100 five-key bursts in each direction. No intermediate frame was counted
as a settled result.

| Language | First key, ms | Single P50, ms | Single P95, ms | Single P99, ms | Type five P95, ms | Delete five P95, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| English | 41.71 | 6.89 | 7.39 | 7.55 | 10.04 | 12.67 |
| Simplified Chinese | 20.58 | 6.76 | 7.93 | 8.17 | 11.72 | 10.82 |
| Japanese | 16.20 | 6.97 | 7.74 | 8.22 | 12.49 | 10.81 |

```sh
bash scripts/test-linux-apps.sh latency
SUZAKU_CANDIDATE_QA_BURST=1 bash scripts/test-linux-apps.sh latency
```

### Isolating the graphics connection

We also built a pair of temporary panel binaries using the same source,
compiler options and dependencies. Only the surface creation path differed.
The control used winit's shared connection and the other used a dedicated
XCB connection. Each session logged which renderer it used. The first
block ran shared, dedicated, dedicated, shared. The second reversed the
order. Each run included both latency commands, for 2,400 single edits and
4,800 bursts overall. Each cell compares the medians of four per-run P95
values per variant, not a pooled percentile.

| Language | Single, shared → dedicated, ms | Type five, ms | Delete five, ms |
| --- | ---: | ---: | ---: |
| English | 7.39 → 7.53 | 11.00 → 10.52 | 12.38 → 12.66 |
| Simplified Chinese | 7.66 → 7.71 | 12.00 → 11.67 | 10.92 → 10.80 |
| Japanese | 7.96 → 8.05 | 13.21 → 12.38 | 11.23 → 10.94 |

The dedicated connection removes a missed input wake-up during window
switches. It does not make every edit faster. Five-key typing improved
on this fixture, but five English backspaces took 0.07–0.53 ms longer
at P95 in all four pairs. The queue before presentation also had a higher
P95 in those runs. The stage percentiles cannot be added or used on their
own to establish a cause.

These observations cover local prediction in the test sessions. They do not
measure physical display latency, native Wayland, GNOME Shell or a live model.
No daily installation, personal input method or model configuration changed.
