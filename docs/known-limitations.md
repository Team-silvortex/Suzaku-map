# Alpha limitations and support

English source · [简体中文参考](zh-CN/known-limitations.md) · [Everyday use](users/README.md) · [Advanced use](advanced/README.md)

[Linux desktop](#before-your-first-draft) · [Android keyboard](#android-keyboard) · [Platform coverage](#platform-coverage) · [Earlier checks](#feature-limits-and-verification-history)

Use a blank document and sample text. If you lose a delivery confirmation,
check what reached the editor before trying again.

## Before your first draft

The [0.12.0 Linux Alpha download](releases/0.12.0.md) targets Ubuntu 24.04 amd64
(glibc 2.39), IBus and X11 or GNOME/XWayland. Keep a second input method available.

| What you might notice | What to do |
| --- | --- |
| The tray icon is missing or the candidate panel appears far from the caret. | Check GNOME tray support. Try a regular GTK editor under X11 or XWayland. Native Wayland positioning is experimental and Fcitx support is incomplete. |
| The editor stays empty while you type. | Watch the draft in the candidate area. Press the number beside a word to keep editing. Enter or a left click on a candidate commits text. |
| A draft disappears when you change fields or use the tray to change languages. | Finish the draft before leaving the field. For English ↔ Chinese, use the [language shortcut](shortcuts.md#switch-between-english-and-chinese) to keep the draft. |
| A word or sentence is missing. | The [offline vocabulary](../data/lexicons/README.md) is finite. You can still type the literal text. Japanese conversion covers basic readings. |
| An app masks text but still shows candidates. | Stop typing and use a trusted input method. Some apps omit the private-field hint that IBus relies on. See [privacy boundaries](privacy.md). |

To switch back, finish or cancel your draft and choose **Release and restore**
in the tray. If that fails, select your previous input source from the system menu.
See [first-run troubleshooting](users/getting-started.md#if-something-goes-wrong)
for diagnostics and how to report a problem using sample text.

## Android keyboard

The [Android 10+ trial](../android/README.md) uses a separate build and its own settings.
Start with `nihao` in **Local practice** and hold the language key to choose **中**.
Compare what happens there with an ordinary field.

| Symptom | What to check |
| --- | --- |
| I can't find the assistant | Select suzaku-map in Android, then open [Home → AI Assistant](../android/assistant.md#keyboard-assistant). **Local practice** keeps the assistant off. Its text stays in that field. |
| The microphone does nothing | **Local practice** and private fields keep the mic off. Open [Home → Voice input](../android/assistant.md#dictate-a-sentence), allow the mic, then choose **Try dictation**. Select your language and tap **Listen**. If no recognizer is available, check the phone's speech service. |
| One app shows direct input | Passwords, numbers, phone, date, email and URL fields use direct input. In ordinary text with suggestions disabled, switch to Pinyin or Romaji for [local conversion](../android/typing.md#when-an-app-turns-off-suggestions). |
| Saved a key but see no AI answers | In an ordinary field on the online build, tap [AI typing](../android/smart-mode.md#start-on-the-keyboard) on the suggestion row. Review the model and trigger. Chat has its own permission. |
| Waiting after returning to AI | Tap for the current spelling or finish it. A single Latin letter, Tap only and [Write](../android/smart-mode.md#write-a-longer-draft) also require a tap. |
| Model is slow or offline | Keep editing, retry explicitly or choose [Local](../android/smart-mode.md#try-a-sentence). A stopped request can still incur charges. |
| Wheel closed or Write disappeared | Edits, paging and rotation can close the wheel. Moving the app's caret or leaving the field ends the workspace. Insert text you want to keep first. |
| Two floating buttons or no quick switch | Check [the separate system shortcut and bubble](../android/typing.md#switching-keyboards-and-moving-the-bubble). Hold the globe for the system picker without extra permissions. |

## Platform coverage

- The Linux download uses X11 or XWayland for its companion panel. Other
  distributions, ARM64, native Wayland and Fcitx need independent validation.
  A missing [Ubuntu keyring option](model-providers.md#ubuntu-keyring) or
  [system theme switch](users/README.md#panel-and-tray) is expected on 0.12.0.
- Android builds are [personal trials](../android/development.md#check-both-trial-variants).
  A passing emulator test covers its specified image, editor and configuration.
  Windows and macOS jobs check desktop compilation. Native input needs separate testing.
- Offline vocabulary and Japanese reading coverage are finite. Review model
  output and [translations](translation.md) before use. Desktop speech uses a
  simulated bridge. The Android speech service may use a network connection.
- Input and recovery drafts live in memory. Finish important work before
  changing fields. Treat a masked field as sensitive even if an application
  omits the [private-field hint](privacy.md#local-data).

## Feature limits and verification history

For recent checks, start with [history by version](history/README.md#version-checks).
The notes below describe the applications, versions and sessions named in each record.

<details>
<summary>Earlier notes on model behavior, vocabulary, compatibility, input and delivery</summary>

- **Assistant integration:** the separate conversation model is disabled
  by default and independently configured. Settings persist in their own private
  file; conversation remains RAM-only and existing backups exclude assistant
  configuration. No Silvortex assistant permission/gateway or real-model acceptance is
  claimed. A model can propose one operation but cannot grant authority or commit
  text. Synthetic HTTP and private-window checks do not qualify personal IBus,
  physical keys or live model quality. See the [assistant guide](assistant.md).

- **Historical 0.9.4 preparation and finite scope:** five further dressing/room/stationery/reading/plants
  batches add28 English forms,82 CJK Word readings and180 authored sentences. New compound entries
  can alter short-prefix conversions, score indices and tail choices; the narrow Japanese repairs
  do not promise universal dual-author visibility at six rows or arbitrary prefix conversion.
  Corrected merged-layer accounting does not raise individual-pack,16-installed-pack or candidate
  budgets. Versioned local checks pass2,585 Rust tests with32 original ignores,19 isolated UI
  checks and strict Clippy; these are separate from this exact commit's eight CI/accepted-package
  gates, which were still pending at that preparation stage. No new real-model, UI/native latency or personal-installation
  acceptance is implied. See [0.9.4 scope and release gates](releases/0.9.4.md).

- **Historical 0.9.3 preparation:** five everyday batches add eight
  English forms, 122 CJK readings and 188 authored sentences, not unrestricted generation.
  Immutable catalog indexes do not cache typed input; earlier warm timings do not qualify
  final-build latency, cold start, UI/native input or real models. Narrow Japanese sentence-slot
  proofs do not change the greedy conversion, raise the twelve-item limit or hard-pin local
  authors above models/preferences. New vocabulary can change weights and displace tail choices.
  Final versioned local checks pass 2,456 Rust tests, with 32 existing explicit ignores and
  zero filtering, plus 19 isolated UI checks and strict Clippy. These are not remote acceptance;
  the preceding 1,872 scoped checks are not counted again. This exact new commit's required CI and accepted-package checks must pass before
  publication. See [0.9.3 preparation and release gates](releases/0.9.3.md).

- **Historical 0.9.2 preparation and finite vocabulary:** local 0.9.2/build-42 validation passed
  2,313 Rust checks, 19 private UI gates and strict Clippy. Remote CI/package acceptance was
  still pending at that preparation stage, before the separately accepted 0.9.2 publication;
  these historical totals are not 0.9.3 acceptance or a personal-installation receipt. The three message,
  appointment/queue and aftercare/packaging batches add 100 CJK readings and 122
  trilingual authored sentences/continuations, not unrestricted generation. English's
  6,143 indexed forms and their first-occurrence order are unchanged; Chinese/Japanese
  remain curated dictionaries. Examples do not deliver messages, make reservations,
  query real queues or determine store/refund policies. Builtin independent 里/那 and
  the full-pool branch limitations described below remain unresolved.
  Vocabulary additions may intentionally change candidate positions and weight indices:
  `包装` gains an exact Word, and `renraku` gains second-page `連絡漏れ` while four
  older sentence weights decrease by 0.5 under the unchanged formula. This is not a
  claim that all rankings are identical to 0.9.1. The 25 recommended packs, SDK and
  16-installed-pack limit are unchanged; both processes still need a restart for
  pack changes. See [0.9.2 scope and acceptance status](releases/0.9.2.md).

- **0.9.2 performance scope:** five alternating warm release replay pairs on one
  Linux/Ryzen development machine measure lower candidate-computation mean times for
  English (33.77%), Japanese builtin (54.06%) and Japanese with nine packs (57.66%).
  These are local workload measurements, not UI/native-input, cold-start, arbitrary
  application or real-model latency guarantees. The Japanese immutable Word-form
  index stores up to three forms per Word once; startup/memory costs were not
  benchmarked, and it is not a cross-draft input cache. A Chinese per-decode cache
  trial was withdrawn for marginal benefit and added temporary storage. With its
  source restored, the final Chinese control is observed slightly slower: mean
  elapsed time +3.70%, p95 +4.84%; timing variation is possible, but no Chinese
  acceleration or equal execution time is established. All 419 sampled full
  candidate vectors are byte-identical across the performance-only comparison on
  the same expanded data; this is not coverage of every draft or proof of all
  pre-expansion rankings. See [measurement method and retained negative result](history/2026-10/pre-reorganization/development.md).

- **0.9.1 finite fallback and branch competition:** builtin Chinese still lacks independent
  里/那 readings. Adding 里 experimentally changed `lian` into 里安; that change was rejected,
  not hidden by updating old vectors. Private-pack tests for 那 protect displaced authored
  sources and selected-Han continuation, but a long full-Pinyin `na ben shu gei ni` alternative
  can still be cut from the twelve-slot pool. Source recovery is bounded and provenance-based,
  not arbitrary segmentation, tone disambiguation or a promise that every old/new branch fits.
  Word/sentence slots and scores may intentionally change when adding exact readings.
  Engine selection/reseeding tests are not physical-keyboard or native-application acceptance.
  Resource counts describe authored data, not language coverage or model quality. See the
  [0.9.1 scope](releases/0.9.1.md) and [lexicon record](../data/lexicons/README.md).

- **Ubuntu 26.04 development checks:** the initial home-life vocabulary run timed out after
  44 of 50 GTK workflows and emitted Python IBus `g_object_is_floating` warnings; those failures
  remain recorded. After system GLib/xkbcommon development libraries became available, a follow-up
  fixed redundant per-observation accessibility queries and Python signal-payload lifetimes.
  The complete home-life GTK gate then passed all 50 workflows in 194.7 seconds, within the same
  240-second deadline. The later errands expansion also passes its full 54 workflows. Both
  complete private IBus modes pass without those object warnings (28 HTTP failure/deadline
  cases per mode after the errands expansion).
  Compose fixtures also use private copies with shared/link-path rejection. IBus headers still
  come from the task-local extracted package; this is not a clean Ubuntu 26.04 installation or
  package qualification. Private desktop-portal inhibition warnings remain visible and are not
  the signal-lifetime defect. None of these checks expands the Ubuntu 24.04 package baseline or
  updates the personal installation; see [validation scope and retained failures](ibus-candidates.md#居家生活兜底词库未发布2026-10-02).

- **Candidate preference scope (introduced in 0.7.3):** Linux/IBus ranks existing
  candidates using bounded, decaying feedback from confirmed choices. Preferences are scoped to
  the exact language/query/candidate, not a persistent user dictionary. Versions before
  0.8.8 forget them on restart; 0.8.8 saves them locally by default as described below.
  Private fields bypass learning/ranking, and the tray can clear the cache.
  Other hosts retain their existing candidate policy. No installation is changed by this source
  addition. See [frequency cache](ibus-candidates.md#偏好频率缓存).
  0.7.4 fixes early removal of learned local sentences when a full model response arrives;
  the bounded merge pool is ranked before its final cutoff. This does not broaden cache scope,
  persist preferences or qualify actual model quality. See the [N57 audit](bug-audit-preference-model-2026-09-27.md).

- **Native persistence (0.8.8):** the Linux source host now
  defaults to background save/startup restore and acknowledged RAM+file clear.
  Eight private IBus workflows exercise real restarts, blocked/failed file sync,
  privacy and isolated state/config paths. The installed/released 0.8.7 is not
  replaced by this work. Other hosts retain memory-only behavior. Files contain
  their fingerprint key and are sensitive, not encrypted or anonymous; backup
  excludes them. Slow/insecure/corrupt startup falls back to RAM with a reported
  error. A forced kill or failed bounded shutdown may lose the latest unconfirmed
  save and leave unpublished sensitive staging until the next disk-mode startup
  or explicit clear. New dedicated staging is recovered under the exclusive
  lease, only after a bounded private-file preflight; unsafe/over-limit inventory
  reports an error rather than sweeping unrelated files. A ninth native workflow
  covers pending-save shutdown and this recovery; the earlier eight-group result
  remains historical. Clear timeout/disconnect is unconfirmed, not proof of deletion or an
  obsolete host. The source tray now reconciles an accepted clear on later
  read-only refresh using the exact host/task receipt; a restart or different
  clear never confirms the old operation. It distinguishes clearing from saving,
  exposes entry count and failure details, and localizes preference status and
  storage errors in eight languages. These menu-state tests do not qualify
  rendered desktop menus. Visual tray, personal installation/upgrade, physical keys and
  native Wayland remain unqualified. See the
  [storage policy and acceptance scope](ibus-candidates.md#偏好文件持久化088).

- **App compatibility:** focus/preedit behavior needs broader desktop testing. Do not rely on an
  Alpha input method as the only way to enter essential credentials.
  Isolated real GTK application checks now cover Text Editor and Zenity, with a 0.6.2 fix
  for stale synchronous IBus preedit. Zenity 4.0.1 `--entry --hide-text` does not declare a password
  purpose and can expose its synthetic test input to candidates; use a trusted alternative input
  method for credentials. This is distinct from the tested `--password` dialog. See the
  [GTK application audit](bug-audit-gtk-apps-2026-09-23.md).
  Tests included in 0.6.6 also pass 23 Firefox 156.0 and 14 VS Code 1.138.0 / Electron 42.10.0
  workflows on private X11 sessions, including focus cancellation and declared password fields.
  The Firefox executable was launched directly from its installed Snap files; Snap launcher,
  native Wayland, arbitrary Electron apps, terminal and webview editors remain unqualified.
  See the [browser/model audit](bug-audit-browser-model-2026-09-24.md).
  The 0.6.7 source-tag CI stopped at a GTK popup saved-document assertion; later package steps did
  not run. The 0.6.8 [editor-save follow-up](bug-audit-editor-save-2026-09-24.md) strengthens
  owned-buffer observation and isolates the editor's background draft saves. It does not patch
  personal applications or establish remote CI success; default editor autosave timing is not qualified.
- **Draft presentation and numeric fields:** 0.6.2 moves the default Linux draft
  preview to the candidate area/companion, preventing tested Chrome/Qt clients from confirming
  cached inline preedit on focus changes. Empty-draft digits now pass literally; digits still
  select candidates inside a draft. The advanced `SUZAKU_IBUS_INLINE_PREEDIT=1` host option
  restores inline previews, including the client's implicit-confirmation risk. Some clients
  still omit numeric/privacy purposes: literal digit routing does not make the whole field
  private or reject panel injection. Use a trusted alternative for sensitive input. See the
  [compatibility fixes](bug-audit-cross-app-fixes-2026-09-23.md). A source tag does not update an installation.
- **Stock candidate popup:** 0.6.3 bounds long auxiliary previews by display cells,
  not just code-point count. Its compatibility fix places ordinal shortcuts
  inside candidate text hit targets, avoiding IBus 1.5.29's broken separate label-column clicks.
  All 46 stock GTK3 workflows, including 17 actual ordinal-glyph checks, pass on an 800x600 private
  screen. No system files are patched; other engines using the broken column are unaffected.
  This is not arbitrary-font/DPI or GNOME Shell/Wayland acceptance, and does not update an older
  installation. See the [ordinal compatibility fix](bug-audit-ordinal-click-2026-09-23.md).
- **Dead keys and Compose:** 0.5.5 can lose accents or produce literal sequence parts.
  0.5.6 adds locale/XCompose-based composition into editable drafts, with
  isolated tests for accents, symbols, cancellation and field isolation. It needs an available
  Compose table; arbitrary layouts and custom tables are not fully validated. Only printable
  composition results of at most 255 UTF-8 bytes are supported (the system library may impose a
  smaller limit); results are never truncated or
  interpreted as application shortcuts. A sequence absent from the compiled table keeps its final
  printable key literally.
  Eight interface/translation languages do not imply eight complete native input systems.
- **Keyboard layouts and locks:** additional 0.6.6 source-tree tests cover 26 real GTK
  workflows using physical XTest keycodes: US/UK/German/French/US-international layouts, Caps,
  both Shift keys, NumLock, AltGr, keypad literals and mid-draft layout/lock changes. They verify
  XKB lock/indicator state and keymap preservation on a private Xvfb server, not actual keyboard
  LEDs, firmware, arbitrary remappings, native Wayland or all application shortcuts. No new
  product defect was reproduced. See the [keyboard audit](bug-audit-keyboard-layouts-2026-09-24.md).
- **Settings accessibility:** 0.6.9 adds visible Tab/arrow-key focus,
  Enter/Space activation, Ctrl+F search and scroll-to-focus; enlarge and separate zoom targets;
  fix zoom reset using stale state and GNOME/X11 orb clicks consumed by immediate WM dragging;
  and remove input text/debug hints from window titles.
  These fixes were installed and checked locally before this source release; the 0.6.8 tag lacks them.
  This custom-drawn UI still lacks full native accessibility/screen-reader semantics and
  human comfort/touchscreen validation. See the [installed ergonomics check](ergonomics-audit-2026-09-25.md).
- **Standalone adoption history (0.8.9 source):** panel number choices now share the
  reversible draft history used by word chips. Back remains available for Chinese/Japanese
  choices without English suggestions; unchanged choices and stale source drafts do not
  destroy history. Manual edits, ordinary Space and normal local language updates retain
  their existing history-clearing behavior. Confirmed configuration changes now also
  clear suspended standalone history during native view; unchanged settings, shortcut-only
  changes and plain view roundtrips preserve it. Private-display transition regressions
  cover both settings entry branches, not the full asynchronous settings-write workflow
  or nonempty native queues. Held Back gestures now bind to the history revision,
  draft and language, so new adoption or undo/reapply cannot repurpose an old press;
  native view entry cancels that press without discarding the saved local history.
  Fourteen English mouse/touch scenarios cover these boundaries and unchanged-refresh
  controls. These and the other rendered mouse/touch checks do not qualify
  physical keys, native Wayland or the daily installation.
  The standalone panel's candidate-generation policy is unchanged.
- **Shortcut presets (0.6.7):** opt-in Alt home-row aliases apply only to public, nonempty
  Linux IBus drafts; direct panel editing keeps editor semantics. Defaults preserve application
  Alt keys. Desktop-reserved chords, arbitrary remapping, non-QWERTY ergonomics and native Wayland
  need separate validation. These are not global activation hotkeys. See [shortcut scope](shortcuts.md).
- **Held adoption keys (0.6.7):** N49 prevents physical number/Shift+Enter/Alt+semicolon
  repeats from chaining new candidates or losing immediate undo. Physical key identity and release
  events are required; zero-keycode synthetic events retain discrete semantics. Real GTK/Xvfb and
  private IBus checks do not qualify arbitrary remappers or native Wayland. See the
  [repeat audit](bug-audit-shortcut-repeat-2026-09-24.md).
- **Small dictionaries:** English collocations and Chinese/Japanese conversion are bounded. There
  is no complete Japanese morphological analyzer, personal learning dictionary or arbitrary
  long-sentence offline conversion. Unknown text remains available literally.
  The 0.8.9 Japanese expansion adds everyday readings/continuations and fixes
  Romaji boundary and adopted-prefix completion gaps; it does not remove these limits.
  Authored Japanese sentences now remain available as the whole converted draft
  advances through matching particles/text. This is prefix matching against the active
  lexicon, not an inferred reading index for every Kanji in a sentence: `予定がkima`
  cannot infer `決ま` without a corresponding reading. Unknown prefixes/conflicting tails
  are not discarded. Horizontal reading separators still disappear only in converted
  choices (the exact literal stays selectable); line boundaries remain intact.
  The latest source also probes the final unfinished Romaji syllable for an
  already-authored sentence, so matching choices can survive stages such as
  `引用sh` and `引用shit`. This does not infer missing Kanji, rewrite a complete
  terminal `ん`, or guarantee all sentences on page one. `thi` now supplies
  `てぃ` (e.g. lodging-pack `amenithi`); legacy `ti -> ち` is unchanged.
  Pending syllables do not merge across reading separators (`引用s h` is not
  `引用sh`). A raw single `n` may also offer authored `na`/`ni`/`no` continuations
  without replacing its primary `ん`; explicit `nn`/`xn`/`n'`, written Kana and
  complete known word endings remain intact. These are local prefix queries,
  not automatic submission or a general whole-sentence reading index.
  Explicit closing punctuation now preserves a matching grammatical fragment
  (`完了shita! -> 完了した!`) instead of reinterpreting `した` as the noun
  `下`. Marks remain verbatim and still prevent recovery of an incompatible
  longer authored sentence. This is a small punctuation whitelist, not general
  parsing of arbitrary clauses, quotations or code.
  Katakana-to-Kanji lookup and Japanese local continuation beyond 256 scalars remain outside
  this phase. See [the Japanese data scope](history/2026-10/pre-reorganization/lexicons.md#日语日常基础扩充未发布).
  The 0.6.9 source expands the deduplicated English index to 3,906 forms and
  Chinese readings to 602 entries, with more authored collocations and a stable Pinyin
  first-letter index. This is still a curated vocabulary, not a downloaded corpus or learned
  user history. After restoring the agent session's access to the existing Rust toolchain,
  897 Rust tests and strict Clippy pass; 27 opt-in tests are skipped by the ordinary suite.
  The complete private IBus regressions pass separately in default and inline-preedit modes.
  Expanded Pinyin branches no longer crowd authored/model sentences off the first page.
  Independent performance measurements, GUI and installation remain unverified for this expansion.
  See [vocabulary expansion and validation status](ibus-candidates.md#中英词库扩充0692026-09-27).
  0.7.3 adds everyday writing vocabulary: 5,251 indexed English
  forms, 1,143 Chinese readings, 238 English and 256 Chinese authored sentences. Earlier English
  index ranks, Chinese entry order and all input/model budgets remain unchanged. It was subsequently
  installed locally: 141 isolated installed-app checks and five current GNOME desktop workflows pass,
  including new vocabulary and draft-preserving language switching. That development installation
  predates the data refactor and preference cache; it is not full 0.7.3 installation acceptance, a
  general language-quality benchmark or arbitrary-application/Wayland acceptance; see the
  [current vocabulary scope](ibus-candidates.md#中英日常写作词库).
  The subsequent data refactor, also in 0.7.3, separates EN/ZH/JA vocabulary into versioned JSON
  resources behind a model/platform-independent data interface. Resources are still embedded:
  editing them requires rebuilding/reinstalling, not hot reload or personal-dictionary import.
  See the [data contract](../data/lexicons/README.md).
  0.8.0 adds opt-in, data-only offline packs and a small Python authoring
  SDK. EN/ZH/JA packs are installed/enabled through a CLI, grouped by language/topic, and appended
  to built-ins at host/panel startup. Both processes need a restart; there is no live reload,
  settings-panel package manager, remote marketplace or authenticity/signature verification.
  Package/aggregate budgets are bounded; installation rejects conflicting contexts. Damaged
  startup entries fall back without replacing built-ins. User packs are excluded from settings
  backups. See [pack lifecycle and SDK](linux-packaging-data.md#离线词库包与制包-sdk).
  0.7.4 adds three fallback expansions, bringing the totals to 5,934 indexed English forms,
  1,631 Chinese readings and 510 / 528 authored English / Chinese sentences. Disabled, absent
  or failing models do not block these local choices. The 36 real GTK workflows use source-built
  programs in private sessions, not the older personal installation or an independent language
  benchmark. Japanese data, old ranks and input/model budgets remain unchanged; see
  [fallback vocabulary](ibus-candidates.md#模型不可用时的本地兜底词库).
  0.7.5 adds explanation/learning/follow-up data: 6,004 English forms,
  1,806 Chinese readings and 590 / 608 authored sentences (including the later 再 homophone).
  Its source-build checks are separate
  from installation acceptance. Authored continuations remain finite; this is not unrestricted
  sentence generation or automatic adaptation to every partially typed Chinese sentence.
  N58 keeps a matching authored sentence across subsequent word adoptions and valid Pinyin
  homophones within the existing local window; literal adopted Han text is not autocorrected.
  See the [sentence-progress audit](bug-audit-sentence-progress-2026-09-27.md).
  The digital-life vocabulary, now included in 0.8.0, adds account/file/call/display/offline presets:
  6,041 English forms, 1,931 Chinese readings and 654 / 672 authored sentences. These examples
  do not access or fill real credentials, verification codes or clipboard content. The existing
  installation and released 0.7.5 resources are unchanged; see [vocabulary scope](../data/lexicons/README.md).
  The subsequent home-life layer in 0.8.0 adds finding belongings, chores, tools and repairs:
  6,074 English forms, 1,984 Chinese readings and 686 / 704 authored sentences in total.
  Old layers, homophone order and existing contexts are retained. These are finite presets,
  not automatic household actions, a repair advisory system or broader model capability.
  The latest errands layer in 0.8.0 adds parcel collection, library loans, printing and queues:
  6,102 English forms, 2,043 Chinese readings and 718 / 736 authored sentences in total.
  Existing English ranks, Chinese homophone order, prior contexts and Japanese data are unchanged;
  these presets do not look up real tracking/collection codes, library accounts or opening hours.
  Resources still require a rebuild and reinstall; see [errands scope](ibus-candidates.md#日常办事兜底词库未发布2026-10-02).
  0.8.1 extends everyday fallback to 6,111 English forms, 2,175 Chinese readings and
  814 / 836 authored sentences, with eleven optional topic packs. These remain finite data,
  not open-ended model generation. The native candidate surface suppresses system lookup UI
  only while its host/context-bound display lease is valid; hidden/folded/local-edit panels
  release it. Crash/stall recovery may take up to about 1.8 seconds from the last UI heartbeat.
  Private GTK/Xvfb checks do not establish universal GNOME/Wayland focus or application behavior;
  see [0.8.1 validation and limits](releases/0.8.1.md).
  Current input work prioritizes English and Simplified Chinese. N47 in 0.6.6 makes existing
  Chinese words match valid separated syllables (`shu ru fa` as well as `shurufa`), with fixed
  English/Chinese quality regressions. This does not provide a complete Pinyin dictionary,
  typo correction, arbitrary Chinese/English mixed conversion or a general quality score.
  See the [bilingual core audit](bug-audit-bilingual-core-2026-09-24.md).
  N48 in 0.6.7 preserves literal spacing/quotes and non-Pinyin Unicode case around converted
  text; line boundaries are no longer syllable joins in the core converter. This does not add
  native multiline input or relax companion control-character checks. See the
  [literal-boundary audit](bug-audit-chinese-literal-boundaries-2026-09-24.md).
  N50 in 0.6.8 fixes English one-word classification and model-derived next-word choices before
  a typed Space. This uses the existing known-word guard, not arbitrary grammar or vocabulary
  inference; see the [next-word audit](bug-audit-english-next-word-2026-09-24.md).
  N59 in 0.7.5 keeps English local collocations/sentences within the current line and prevents
  symbols, digits, domains or a clipped committed-context token from becoming false words.
  This does not add general tokenization, change model prompts or permit native multiline input;
  the personal installation is unchanged. See the [context-boundary audit](bug-audit-english-context-2026-09-28.md).
  N51 in 0.6.8 fixes optional Pinyin tone digits before sentence punctuation/closing delimiters,
  with guards for decimals, time and grouped numeric forms. It does not add tone-sensitive ranking,
  accented-vowel Pinyin, broader vocabulary or a general mixed-text parser; see the
  [tone-boundary audit](bug-audit-pinyin-tone-punctuation-2026-09-24.md).
  N52 in 0.6.8 also preserves the exact known local-conversion prefix through model parsing and
  candidate merging, including literal padding. This does not make unknown mixed text lossless,
  change Japanese offline segmentation or improve real-model semantics; see the
  [model-prefix audit](bug-audit-model-prefix-spacing-2026-09-25.md).
- **Long native drafts:** automatic predictions stop beyond 256 Unicode code points; IBus keeps
  the complete literal draft. Companion text is limited to 8192 UTF-8 bytes, so longer native
  drafts are hidden from the floating panel, not truncated or automatically committed. Native
  editing/Enter still work, and shortening the draft restores its mirror. Oversized panel
  replacements are rejected without changing the existing draft. See the
  [length-boundary audit](bug-audit-draft-limits-2026-09-23.md).
  N53 in 0.6.8 fixes an earlier internal 128-round Pinyin cutoff below that public limit;
  exact conversions after long literal prefixes now finish within the same bounded search.
  This does not increase the maximum draft length for predictions or qualify arbitrary long-sentence
  conversion; see the [long-Pinyin audit](bug-audit-long-pinyin-continuation-2026-09-25.md).
  0.6.9 adds bounded local tails for English and adopted Chinese drafts up
  to the existing 8192-byte mirror limit. The earlier prefix stays byte-exact; the model limit
  remains 256 code points. Candidate counts shrink to fit the unchanged frame budget, and
  unbroken oversized readings / protected identifiers remain literal. Chinese IBus labels expose
  shared-prefix tail differences. This is not whole-document model context or arbitrary long-Pinyin
  conversion; see the [local-window audit](bug-audit-long-draft-window-2026-09-25.md).
  The 0.7.0 N54 follow-up retains the longest authored Han phrase after long-draft adoption,
  so local sentences remain available before/after Space. It preserves literal prefixes, protected
  tokens and model limits; it is not arbitrary paragraph continuation. See the
  [adopted-continuation and CI audit](bug-audit-adopted-continuation-2026-09-27.md).
  Its N55 follow-up uses the same suffix match in the ordinary IBus mix, preventing sentence loss
  when Pinyin adoption shrinks a draft back below the local-window threshold. It does not add
  vocabulary or enlarge model context; see the [threshold audit](bug-audit-continuation-threshold-2026-09-27.md).
- **External model quality:** offline fallback needs no model, but translation needs a configured
  provider. Language quality depends on that provider/model. Not every proprietary API is compatible.
  Local `llama3.2:3b` Q4_K_M runs on CPU on this machine (`size_vram: 0`). The round-33 baseline
  exceeded even 5 seconds in all seven candidate probes. The compact requests in 0.6.6 improve the
  final 5-second-budget run to seven valid responses in 0.763–1.700 seconds, and a strict model-only
  candidate adoption/undo/continuation/commit workflow passes alongside six safety checks.
  This is not reliable default-budget acceptance: a final 1200 ms English run still times out in
  two of five cases; output and timing vary. Offline input remains independent.
  Translation now restates the task and rejects missing source question marks without changing the
  draft, but semantic omissions/changes and mixed-language output still occur in Japanese/Korean.
  Transport/script/punctuation checks are not language-quality acceptance; no automatic model
  switch or longer foreground wait was added. See the [baseline](bug-audit-browser-model-2026-09-24.md)
  and [latency/output follow-up](bug-audit-model-latency-2026-09-24.md).
- **In-flight model cancellation:** 0.6.6 local HTTP candidate requests now stop obsolete
  connected I/O cooperatively (50 ms polling), including discovery; latest drafts no longer wait
  for the old generation's full deadline. This does not speed up a single inference or guarantee
  server-side compute cancellation. Connection setup/shared discovery-lock waits remain bounded
  by the existing operations; blocking cloud HTTPS and legacy custom providers still finish or
  time out before discarding results. Translation cancellation is unchanged. See the
  [cancellation audit](bug-audit-model-cancellation-2026-09-24.md).
- **Wayland/Fcitx:** the Linux no-focus companion currently uses X11/XWayland. Native Wayland focus,
  positioning and output permissions are not fully validated. Fcitx is not a complete native backend.
- **Desktop integration:** GNOME tray visibility requires desktop support. Container install checks
  do not prove login/logout behavior or compatibility with every GNOME extension.
  The 0.6.5 N43 fix keeps the registered host retrying every two seconds across a long
  IBus outage, without exhausting systemd's start quota. A real, isolated systemd user manager
  verifies recovery and explicit-stop behavior; it does not validate personal desktop startup or
  automatically restore the chosen engine/unfinished draft. Existing service files need explicit
  re-registration with the new tool; changing source alone does not update installations. See the
  [service recovery audit](bug-audit-service-recovery-2026-09-24.md).
  The first GNOME user-install check exposed missing input sources after host recovery and a
  password-probe cleanup race. N44/N45 now add same-bus, observed-host replacement recovery and
  reset the probe's own purpose before bounded, verified restoration. A subsequent explicitly
  authorized GNOME 46/X11 installation passes TERM/KILL recovery in roughly 2.1 seconds,
  recovery during an owned composition without replay, two password probes with stable Rime
  restoration, and tray activation/release/quit/reopen. These fixes are included in 0.6.5; the
  installed build was tested before the version bump. Prefer isolated sessions for routine
  password QA; this is not blanket desktop automation permission or login/logout/Wayland qualification.
  Recovery only runs while the panel owns the registered desktop service, preserves a valid
  current engine on read-back, and drops its history when IBus itself disconnects. It does not
  inspect application text/purpose or replace the existing native privacy checks. See the
  [input-source recovery audit](bug-audit-engine-recovery-2026-09-24.md).
- **Speech/handwriting:** Linux speech currently uses a simulated bridge, not production microphone
  transcription. Handwriting recognition is limited; the input tabs do not have equal maturity.
- **Other platforms:** macOS/Windows have compile checks, not equivalent native IME acceptance.
  Android, ARM64, other distributions and older glibc are not release-qualified here.
- **Build scope:** use `--all-features` for desktop checks. Strict Clippy for
  all feature-enabled targets remains enforced in Linux CI. The additional
  [GPU-free CLI and shared-library gates](development/testing.md#run-the-rust-gates)
  do not replace desktop, native input or package acceptance. Development/test profiles
  omit debug symbols and incremental caches; edits may rebuild more slowly. Release settings
  are unchanged. Debugger overrides and scoped cleanup are documented in
  [contributing](../CONTRIBUTING.md#keeping-local-disk-use-bounded).
- **Draft durability:** input and recovery drafts are in memory. Crash, exit or a change of native
  field/context can discard unfinished text; Suzaku is not an autosaving editor.
  The opt-in inline mode allows applications to confirm cached preedit on focus changes;
  engine cleanup cannot undo text the application already accepted.
  The 0.6.3 lifecycle tests cover 21 real GTK switching/reconnection workflows: a companion
  restart preserves the running host's draft, whereas host exit or a stock panel selecting a
  different engine discards it. Host recovery is explicitly launched/reactivated in this test,
  not proof of systemd automatic recovery. See the [input lifecycle audit](bug-audit-app-lifecycle-2026-09-23.md).
  The 0.6.5 source-tree tests cover 13 private IBus startup/daemon-loss cases, including forced
  exits and explicit recovery with the same GTK app/companion. Discarded drafts are not replayed;
  these tests still do not validate desktop systemd restart policy, login/logout or native Wayland.
  See the [private IBus restart audit](bug-audit-bus-restart-2026-09-24.md).
- **Unconfirmed sends:** no automatic replay. Check the target before retrying. Click the panel's
  input field to recover screen-keyboard text for local editing. Candidate/clear/submit actions
  pause while that draft is unconfirmed.

Report synthetic text, exact keys, version, OS/session, app and input language. Never attach real
input history, keys or unredacted settings. See [contributing](../CONTRIBUTING.md).

</details>
