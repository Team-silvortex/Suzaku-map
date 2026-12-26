# Finding the keyboard assistant and inserting dictation on the K50

26 December 2026 · [Android guide](../../../android/assistant.md#dictate-a-sentence) · [Feature map](../../functional-network.md) · [Build 72 baseline](input-contracts-0.12.3.md)

## What the phone exposed

The owner tried the microphone in **Local practice** and could not find
the assistant. That editor requests no personalized learning. Suzaku
disables speech and chat there. The device had a system recognizer, but
the app did not yet have microphone permission. The original shortcut
opened a drawer without explaining the next step.

Two further actions were easy to confuse. **Use transcript** replaced
the pending spelling. **Commit** operated on the current candidate,
which could be empty even when the transcript was on screen. An Android 15
emulator reproduced the loss with `nihao` followed by `今天是个好天气`.
The editor contained only the spoken words. The regression now requires
`nihao今天是个好天气` once, without a composing span. Selecting **你好**
before dictating remains a separate user choice.

## Handset observations

Redmi K50, Android 14, 1080 × 2400 at 420 dpi. The online personal build
retained its app ID, data and signing identity. All four APKs reported
0.12.3 / 72. Use the SHA-256 values to distinguish them.

| Installed Online APK | SHA-256 | Observation |
| --- | --- | --- |
| Source baseline | `8020a0fc0812293051436e3029a01c1a3eeb4f357c7621ac4fd1c17adf41b7cc` | Protected practice, mic permission off and system speech service present. |
| First local revision | `fd2308799fc3e7660c37e057d662c02e322d64a69b0dc7115829dd2b85c73158` | The owner granted permission, spoke the sample and confirmed the transcription. A Home tap opened the assistant composer, mic and commands. The two actions after recognition still caused confusion. |
| Single insertion action | `d554d4088742821d5f4d4d711b499b99b0ba318a821ec0730915b3d3cc99c623` | The wireless installation matched the local APK byte for byte. Home opened the idle voice drawer. The owner spoke and confirmed that one tap inserted the words and brought the keys back. The keyboard showed the keys and disabled the old action. A fresh Home tap opened the assistant in the same exercise. |
| Fixed action row | `95f0a911fddcd68e8f69bfee639b6043ed92356a84732fdb4278a7e53077180a` | The wireless update matched the local APK byte for byte. The keyboard remained selected and microphone permission was retained. No second microphone sample was collected for this layout. |

On the fixed build, Home opened the idle dictation drawer. Cancel, Insert
and Listen measured 272, 476 and 272 pixels wide. Each was 126 pixels
high (48 dp). Insert was disabled until a transcript was available. Back
returned to Home, and the assistant shortcut reopened an empty question
with the mic and commands visible. These observations cover the portrait
layout and navigation only.

The owner operated the real microphone and checked the words. Device checks
used control IDs, visibility and enabled state. No recording, transcript,
pairing secret or model credential was collected. The system speech
service can use its own network connection. The speech trial did not
exercise a chat provider or a third-party editor.

## Which actions may change text?

| Boundary | Rule |
| --- | --- |
| Home → keyboard | A one-use request belongs to the app, exercise field and editor instance. Losing focus cancels the request. Opening a tool and granting permission leave the mic idle. |
| Mic → preview | A tap in an eligible editor starts at most one utterance. Stop permits one final result. Cancel retires the listener before releasing the service. Late callbacks cannot write text. |
| Preview → field | The user selects Insert or Append. A single editor write preserves the composing prefix literally. A cursor move or field change retires the old preview. No candidate selection, Send action or automatic retry follows. |
| Preview → chat | Add to chat fills the question. A separate opt-in controls spoken questions from the assistant mic. No transcript approves an operation. |

## Reproduction and boundaries

Use the [isolated emulator procedure](../../../android/development.md)
and the [IME tests](../../../android/app/src/androidTest/java/dev/suzaku/android/ime/SuzakuImeTest.kt).
The synthetic recognizer emits partial, duplicate and late results without
accessing a real microphone. The checks include a second attempt, a
cancelled turn, moving a caret next to an emoji, changing fields, preserving
local practice text and reusing the same trial field.

The first Android 15 run exposed an early focus check and a comparison
between styled preview text and a plain string. The checks now require
window focus, the intended setup tab, the exact editor text and a visible
accessibility preview. On Android 10, two fresh starts rejected the first
keyboard show while binding the test process. Only the first empty fixture
can wait for acceptance under the existing 15-second deadline. Later
transitions still fail on rejection.

## Regression results for the single insertion action

| Check | Scope and result |
| --- | --- |
| Local unit tests | Debug, Online and Preview each passed 158 tests in 26 suites. These variants share tests. |
| Focused Android 15 run | All 10 Chinese UI tests passed at 1080 × 2400 and 420 dpi. They cover the two shortcuts, permission setup, speech, insertion and assistant controls. |
| Full Android 10 run | All 115 tests passed at 320 × 640 and 160 dpi with `--night-mode`. The runner checked that the initial theme was restored. |
| Full Android 15 run | 114 passed at 1080 × 2400 and 420 dpi. The runner reserves the system night-mode tile check for Android 10, so it was skipped here. |

Both full runs used separate temporary x86-64 emulators. The Debug app
SHA-256 was `d1e8a16da12deba219316add8698220195557bbc8693a856c5b48e94a090110c`.
Its instrumentation APK was `a4c4c47f76370ec62302a31faf2dcfc2402711e5e5488aeeb324f36a26fbba85`.
The source and test digest at this point was
`efd4880e69efe3a3940c504145942ac8290b5602d7a1f7abdf1b1dd2c8f2a9e3`.

## Keeping the buttons in reach

Android lint flagged the position of Cancel. Moving it to the start of
the row kept Insert in the middle, but a stricter check exposed a separate
problem. At 320 dp, two of ten focused tests failed. Accessibility could
activate a button while the bottom of its touch area was outside the
visible drawer. The privacy notice, preview and actions had competed for
the same height.

The drawer now reserves a 48 dp action row. Before speech arrives, the
middle area explains setup or speech processing. Partial and final words
occupy that same space. Long transcripts scroll inside the preview.
The checks compare the bounds of Cancel and Stop before speech, during a
partial result and after the final result. A drag starts in the outer
drawer and scrolls the 369-character synthetic transcript. The drawer
must stay at its original position and the editor must remain empty until
the user inserts the complete text once.

The fixed layout passed 11 focused cases on the 320 dp emulator and 11
on the Android 15 emulator at the K50 resolution with Chinese labels and
130% font scale. The additional drag assertion then passed on a fresh
Android 10 image. All three passes used Debug app
`19fdb108698246a2f84ecf28dbfcf9eba924636ff1dfc21d356fb4cd58417567`.
The test APK changed from
`b5ee2517aa77ce7d85fb1b54f770a32ca66b3fb0fe95210f0511ebbb9ac5b6c2`
to `b9787a8d8c65f9970bb4e6bcd071e1665241111776cdcf00c0a3eeee57ed8280`
when the gesture was added.

With that final instrumentation APK, Android 10 passed 116 of 116 cases,
including the system theme check. The first Android 15 run timed out at
case 64 while looking up the visible bounds of `compactBubbleButton`,
before the drag in
`collapsedBubbleDragDoesNotClickAndRetainsTheOriginalDraft`. Both
folding tests then passed in isolation. A fresh full Android 15 run on
the same APKs passed 115 cases and skipped only the Android 10 theme
check. The original timeout remains unexplained. No assertion or time
limit changed between runs.

The final source and test digest for this check is
`a1c4980b49b7370c3c9e6271885afeb14b2fa82251d371d89ed51dc4c6986977`.
The permissions, signing certificate and native libraries in the final
Online APK matched the owner-tested voice build. The offline Preview APK
`17545f18a3a00d26c8a1a58b88ad6357ef5d6b7150f7374bc7985787d7929841`
was checked separately and kept its own package ID without the internet
permission. Both packages passed APK signature, ZIP and ABI checks.
The system recognizer can use its own network connection in either build.

All three variants again passed their 158 JVM cases. Android lint
reported no errors. Comparing issue identifiers, messages and source
files against the build 72 baseline showed no new warnings. Debug kept
14 warnings, Online and Preview 12 each. The button order warning was
resolved by changing the layout. No lint check was suppressed.

Use `python3 -B scripts/functional-tensor.py --trace R28` to follow the
[tensor](../../functional-tensor.json) to the handset observations and
emulator checks. F85 retains its previous maturity scores.

The base is [e86b7bf](https://github.com/Team-silvortex/Suzaku-map/commit/e86b7bf4b7986e7532c371383406565eb0083e91).
These local changes have no published package. The [earlier CI failure](input-contracts-0.12.3.md#build-and-evidence-boundaries)
remains on record. Phone and emulator observations do not establish a new
release, a speech quality score or current-snapshot qualification.
