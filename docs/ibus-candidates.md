# IBus input and candidates

English source · [简体中文参考](zh-CN/ibus-candidates.md) · [Everyday use](users/README.md) · [Android typing](../android/typing.md)

[First draft](users/getting-started.md#write-a-first-draft) · [Keys](#write-and-choose-candidates) · [Long drafts](#continue-a-long-draft) · [Focus](#candidate-display-and-focus) · [Learned preferences](#learn-and-clear-candidate-preferences)

Suzaku provides continuous draft input through Linux IBus. Choose English, Chinese Pinyin, or Japanese from the tray's **Input language** menu. The default `Ctrl+Shift+Space` shortcut switches between English and Chinese while preserving the draft; see [Keyboard shortcuts](shortcuts.md).

English and Chinese are the main input paths. Japanese supports a small built-in vocabulary, romaji completion, kana conversion, and limited segmented kanji conversion. It is not a full Japanese morphological input method. The eight interface and translation languages do not imply eight input engines.

The behavior below describes the current source. Rebuilding or publishing source does not update an installed host or panel; update both together when a feature changes their protocol.

## Write and choose candidates

Typing builds an editable draft. Adopting a candidate replaces that draft with its complete text so you can continue writing. Committing sends the text to the target application and ends the draft. Spaces, punctuation, and number-key adoption do not commit.

| Action | Result in an active IBus draft |
| --- | --- |
| Tab, Down, or Right | Select the next candidate |
| Shift+Tab, Up, or Left | Select the previous candidate |
| Pull down on a suggestion or click the chevron beside the page count | Browse all the choices in Suzaku’s own panel |
| PageDown or PageUp | Move to the first candidate on the next or previous page |
| `1`–`6` | Adopt the corresponding candidate on the current page |
| Space or Shift+Space | Adopt an explicitly selected candidate, if any, then add a separator space; otherwise add a space |
| Shift+Enter, including keypad Enter | Adopt the current candidate without adding a space |
| Backspace immediately after adoption | Undo that adoption and restore the original spelling |
| Ctrl+Backspace in an English draft | Delete the last whitespace-delimited word and its trailing spaces |
| Enter, including keypad Enter, or left-click a candidate | Commit the selected text without adding a space |
| Esc | Cancel an unfinished Compose sequence first; otherwise clear the draft and candidates |

For example, type `hel`, adopt `hello`, press Space, and type `world!`. The full `hello world!` remains editable until Enter or a candidate click commits it. Selecting `hello` with Tab and pressing Space also produces `hello `. Japanese conversion consumes reading separators, while the complete romaji original remains available as a candidate.

If the panel suggests **AI sentence · Press 4 to adopt**, press `4` on that
page to try the sentence. Check it before pressing Enter. Immediate Backspace
can [restore the earlier choices](model-providers.md#try-a-suggestion-and-go-back).
After adopting Chinese or Japanese text, the next reading can still convert.
For example, choose `完了` and type `shitara` to get `完了したら`.

Adoption has one temporary undo step. Ordinary typing, another selection, clearing, a language or privacy change, and loss of focus retire that step. Ctrl+Backspace deletes a word; it does not restore an earlier adoption or change text already committed to the application. It includes contractions, attached punctuation, and Unicode characters in the deleted word. With an empty draft, in Chinese or Japanese, in a password field, or with extra Shift/Alt/AltGr/Super modifiers, Ctrl+Backspace passes to the application.

Navigation at the first or last candidate or page has no side effects: it does not create an explicit selection, discard adoption undo, freeze the list, or cancel a prediction. Suzaku still consumes these keys while a draft exists, so they do not move the application's cursor. Real movement to another candidate follows the normal selection rules. See [Keyboard shortcuts](shortcuts.md) for the optional home-row profile, custom bindings, and keypad navigation.

### Enter literal digits and whitespace

With an empty draft, ordinary digits and keypad digits pass directly to the application, so values such as `2026` or `12.5` do not start a composition. In a draft, main-row digits select candidates; digits with no corresponding row, including `0`, `7`, `8`, and `9` in the six-row layout, do not insert text. Use Alt+`0`–`9` or keypad digits for literal numbers. Alt+digit can also explicitly start an editable numeric draft. Shift+digit retains the symbol supplied by the keyboard layout.

An accepted draft containing only spaces retains a literal candidate. Enter or a candidate click commits those exact spaces and clears the draft. An ordinary physical Space on an empty draft still passes through. Whitespace-only drafts do not request model predictions.

Holding a physical adoption key, including a number, Shift+Enter, or Alt+semicolon, adopts only once until that key is released. Releasing a modifier first cannot turn the held Enter into a commit. Navigation, text, spaces, and deletion may repeat. This protection requires a nonzero physical keycode and release events; synthetic events with keycode `0` retain per-event behavior.

## Read candidate labels and order

A row such as `hello ᵂ₉₂` or `hello world again ˢᴬᴵ₈₅` uses these labels:

| Label | Meaning |
| --- | --- |
| `ᵂ` | Word completion or the next word |
| `ˢ` | Phrase or sentence |
| `ᴿ` | Literal original text |
| `ᴬᴵ` | A candidate added by a model |
| `₀`–`₁₀₀` | A bounded ranking weight, not accuracy or probability |
| `¹`–`⁶` at the start of a row | Selection number on the current page, unrelated to weight |

The list contains at most 12 candidates, with six rows per page. English keeps the original and best local word completion anchored; Chinese and Japanese keep the first local conversion anchored. When available, the first page reserves two word and two sentence positions. Anchors and type coverage take priority over strict weight order; missing types are not filled with unrelated text. A local/model duplicate keeps its local origin and receives only a weight adjustment, so a successful model response need not add an AI-marked row.

Explicit selection freezes the list until the next edit. Late model replies cannot replace newer input. Preference weighting occurs in a temporary merge pool of at most 24 items before the final 12-item limit; it does not enlarge the model or input budgets. Japanese readings that cannot be classified reliably show only a weight.

IBus previews contain at most 42 Unicode code points, including type and weight
labels but excluding the leading row number. An initial ellipsis hides only a
shared prefix. The English choices `…reconcile the discrepancies` and
`…review the numbers` show the new words first. Chinese and Japanese cards
keep a little context around the reading, such as `…を社外に共有しないでください。`.
Choosing a preview restores the complete text. The number, ellipsis and AI
marker stay on screen only.

In deep mode, English model sentences get a higher base weight than their
first-word shortcuts. You can still choose the word on its own. Check the
current number as local choices and learned preferences can affect the order.

The row number and text share one clickable row for IBus compatibility. Only an unmodified left click commits; right/middle clicks, wheel events, and release events do not. Unicode superscripts and subscripts use the desktop's fonts and candidate-window rendering; IBus does not supply arbitrary vertical text offsets. See the [ordinal click audit](bug-audit-ordinal-click-2026-09-23.md).

## Use each input language

| Mode | Example input | Local word | Local sentence |
| --- | --- | --- | --- |
| English | `hel` | `hello`, `help` | `hello, how are you?` |
| Chinese Pinyin | `nihao` or `ni hao` | `你好` | `你好，很高兴认识你。` |
| Japanese romaji | `nihongo` or `niho` | `日本語` | `日本語を勉強しています。` |

The original text remains selectable. Offline sentences are explicitly authored vocabulary entries, not model output. Unknown words, URLs, paths, and identifiers do not receive unrelated sentences to fill the list. Local input remains usable while a model is disabled, absent, waiting, timed out, or returning invalid results.

### English completion

English preserves the entered letters, case, apostrophes, and spaces. Longer known contexts take priority: `how can I ` prefers `help` over an isolated `I → am`, and `I would like to ` can offer `know`, `ask`, or `schedule`. Context affects ranking without copying previously committed text into the draft.

Word and sentence suggestions remain available across spaces, commas, and partial next words. For example, `please send ` offers `please send me` and `please send me the details.`; `please send me the d` can still complete the word or sentence. Straight and curly apostrophes retain their form: `we'` can complete to `we're`, and `we’` to `we’re`. Opening quotes such as `'hel` and `He said 'please sen` can begin completion; Suzaku does not add a closing quote or treat an apostrophe inside an identifier as a new word.

An effective model sentence can also supply its first additional word without another request. From `hello` and `hello sunshine today.`, the list can offer both `hello sunshine` and the sentence. A single next word is labeled `ᵂ`; a longer phrase or a sentence ending in punctuation is `ˢ`. Model-added horizontal whitespace is preserved, including repeated spaces, NBSP, and full-width spaces: `we need ` with `we need  reliable backups.` can yield `we need  reliable`.

Completion does not cross real line or paragraph boundaries, split URLs or hyphenated words, or rewrite protected tokens. `hello123 ` and `example.hello ` are not the context `hello `; `src/(please sen` is not a natural-language phrase opening. A normal `(please sen`, or a phrase beginning after whitespace following a path, can still match. The context window does not use a token that was cut off at its beginning. These are bounded vocabulary and prefix rules, not general grammar checking or forced correction.

### Chinese Pinyin

Known readings support continuous spelling, spaces, apostrophes, case variants, and optional tone digits. For example, `shurufa`, `shu ru fa`, and `shu'ru'fa` can produce `输入法`. Separators must occur at known syllable boundaries: `xi an` and `xi'an` distinguish `西安` from `xian → 先`; deleting arbitrary spaces from `bei j ing` does not create a valid reading.

Partial final syllables can complete known words and sentences: `woxihuanbei → 我喜欢北京`, `zhong w  → 中文`, and `shu ru f  → 输入法`. Trailing reading separators are consumed only when you adopt a conversion. The original remains available, and newlines, quotes, or incorrect separators inside a syllable are not removed to manufacture a match. A trailing apostrophe does not silently complete another syllable; a quote after a complete reading is retained.

After adopting Chinese text, continue with more Pinyin. `发音 ke yi` can offer `发音 可以再示范一下吗？`; after adopting `可以`, adding a space and `zai` can offer `发音 可以 再示范一下吗？`. Entered horizontal whitespace and adopted Han text remain intact, including repeated or full-width spaces. `你好  bei jing` becomes `你好  北京`, and non-Pinyin text such as `ΩΣ` retains its case. Newlines remain boundaries.

Known sentence continuation can follow an incomplete reading, as in `登录失败后可以zaishiyi → 登录失败后可以再试一次。`, even when the matching word is outside the first five conversions. This reuses bounded word completion rather than broadening decoding or generating arbitrary sentences; a result may be on the second page. The independent entries `hai → 还` and `hou → 后` also support continued composition after adopted text. Known homophones, such as `时间` and `世间`, retain their normal choices.

If whole-draft conversion fails, an existing Han or Chinese punctuation boundary can permit local Pinyin conversion after mixed text: `已确认 API。nihao` can offer `已确认 API。你好`. Existing English, digits, symbols, and frozen prefixes remain unchanged. ASCII punctuation or whitespace alone does not trigger automatic language detection or split an unknown token.

Tone digits end correctly before sentence punctuation and closing quotes or brackets: `ni3hao3，shi4jie4！ → 你好，世界！`. Literal numbers such as `3.5`, `3:30`, `3,000`, and `3/4` remain numbers. Use Alt+digit to enter tone numbers because ordinary number keys select candidates.

### Japanese romaji and kana

Japanese supports romaji completion, kana conversion, and a small segmented kanji vocabulary, for example `nihongo wo benkyoushitai → 日本語を勉強したい`. A partial final reading retains recognized earlier text: `watashihanihong → 私は日本語`. After adopting `日本語`, typing `wobenky` can continue as `日本語を勉強`.

An unfinished reading followed by a separator can still complete: `nihong ` offers `日本語` and `日本語を勉強しています。`; undo restores the original reading with its space. Known adopted forms are protected from later readings: adopting `同じ` then typing `kanji` keeps `同じ漢字` as the primary conversion while allowing `同じ感じ`. This protection applies to known vocabulary forms, not arbitrary text segmentation. Newlines remain boundaries, and internal spaces do not join a broken romaji syllable.

In Japanese mode, hiragana can start a draft: `ひかく` can offer `比較` and `比較してから決めたいです。`. Hiragana in English or Chinese, standalone katakana or Han starts, and digits or punctuation on an empty draft pass through. This is not a new JIS kana layout, arbitrary katakana reverse lookup, or full morphological analysis.

## Continue a long draft

Automatic model prediction accepts at most 256 Unicode code points in the full draft. Longer input stops new model requests; shortening it restores eligibility. English and Chinese local completion have separate bounded tail windows:

- English takes at most 256 code points from a complete word boundary. A long draft ending in `please sen` can still offer `please send` and `please send me the details.`.
- Chinese preserves the preceding Han or Chinese punctuation prefix and converts only a bounded trailing Pinyin segment. Known adopted phrases can continue into known sentences without requiring another Pinyin character. The longest validated sentence context takes priority, including when adoption shortens a draft back below 256 code points.
- Japanese retains its existing draft limit. Long unconverted continuous Pinyin, URLs, and identifiers are not cut apart to force completion.

The full earlier text is preserved exactly. Local Chinese sentence progress stays inside the existing 256-character window; it does not provide open-ended paragraph generation.

Each text item in the companion protocol is limited to 8,192 UTF-8 bytes, not characters. Long drafts reduce the number of transmitted local candidates rather than truncating a candidate or the original. Above the mirror limit, the native draft remains editable and can be committed in full with physical Enter; the panel mirror hides until the draft becomes short enough. A panel-originated oversized replacement is rejected and leaves the original draft intact. See the [draft limits audit](bug-audit-draft-limits-2026-09-23.md) and [local tail window audit](bug-audit-long-draft-window-2026-09-25.md).

## Candidate display and focus

On X11, a new public draft can bring an already open candidate panel above the
focused editor. Your keystrokes stay in the editor. Subsequent edits in the same
draft do not repeatedly raise the panel.

**Browse all suggestions.** In the 0.12.6 panel, try
`hel` in English. When there are more than six choices, pull down on a card
or click the chevron by the page count. Scroll with the wheel or drag the
list. The window stays the same size and the editor keeps focus. Click a
word to commit it, or click the up chevron to return to the numbered cards.
Browsing leaves the selection and number keys on the original page. A new
draft closes the list and cancels any held card.

A single page shows **1 / 1** without arrows. If you start to drag a
word and bring the pointer back, releasing it leaves the draft alone.
Click again to use the word. A slight wobble still counts as a click.
If only one word remains on page two, the previous arrow still works.

The system IBus window keeps its own controls. Suzaku ignores clicks and
navigation from that window while the lookup table is hidden, including
during Compose and while the Suzaku panel owns the display.

**Try the first row on page two.** Press `1` to keep writing from the seventh candidate. If that changes the draft, press Backspace immediately to undo the change. Clicking the row commits the full candidate to the application, even if the panel shortened its label. In [Assistant](assistant.md#quick-actions), `/adopt 7` counts from the start of the list and requires one confirmation in the input panel.

Suzaku's own IBus panel shows the number keys available on the current page. If the last page has two candidates, the hint reads `1–2`. With more space it also explains the click action and shows the available page shortcuts. While a new shortcut is being saved, the hint keeps the last key confirmed by the input method. During a pending draft edit, any remaining rows stay in place and cannot be clicked.

The current source prefers Suzaku's own candidate panel once it has actually drawn the public draft. While it owns display, Suzaku hides its IBus lookup table and auxiliary preview but keeps the IBus engine running. The system candidate window remains the fallback when the panel is absent, hidden, collapsed, obscured, in settings, or editing a local draft.

Display ownership uses a short lease renewed by a live UI thread. After the last valid renewal, IBus display resumes within about 1.2 seconds without another keypress. The UI heartbeat may be up to 600 ms old, so fallback from a UI stall can approach 1.8 seconds. Hiding or exiting first attempts to release ownership. Ordinary status subscription does not claim display, and a privacy or input-field change cannot inherit old ownership. Both panel and host must support this protocol; visibility still depends on the desktop, particularly under native Wayland.

By default, uncommitted text is shown in the candidate area and companion panel rather than the application's inline preedit buffer. This prevents clients such as Chrome or Qt from committing an old draft when fields change. The auxiliary preview shows at most the final 160 Unicode code points and 48 display columns, counting wide characters as two columns and zero-width characters as zero. These are display limits only; the draft, commit payload, and model budget are separate. Advanced hosts can set `SUZAKU_IBUS_INLINE_PREEDIT=1`, which restores inline display and its client-side commit risk. See the [native popup audit](bug-audit-native-popup-2026-09-23.md) and [cross-application fixes](bug-audit-cross-app-fixes-2026-09-23.md).

Suzaku does not install a new keyboard listener or move another application's focus. Password/PIN fields and fields explicitly marked for digits, numbers, or telephone input bypass the engine, including editing keys, signs, decimal points, phone symbols, and keypad input. Panel injection is rejected there. Fields marked private do not expose drafts or candidates to the companion or request models; a private hint may still allow physical local input. Applications that omit the appropriate purpose or privacy metadata cannot receive those protections automatically.

A new FocusIn creates an empty input session and clears prior draft, adoption undo, and model context even if FocusOut was delayed. Old engine objects cannot edit the new field through late keys, navigation, clicks, reset, disable, or destruction. Destruction of the current object immediately invalidates its target and late model replies. Normal commits within one focus session may still contribute to its bounded model context.

Clearing with Esc/Reset, a successful real language switch, or a successful external commit ends the old operation target. Late panel actions cannot clear or send a later draft, even when intervening snapshots were coalesced. Cancelling only Compose, ordinary deletion, and failed commits do not create that boundary. Repeating the same language, prediction toggle, or tone setting preserves draft and selection; actual tray language changes clear the composition, while the dedicated keyboard language switch preserves it. Configuration conflicts and save failures still report errors.

### Accents and Compose

Linux uses libxkbcommon Compose with the system locale and XCompose table. For example, `caf` followed by a dead acute key and `e` produces `café`; a configured Compose sequence can produce `é` or `½`. English can also start with a Latin character such as `é` or `É`.

While composing, `Compose…` replaces native candidates. Digits and spaces finish the sequence rather than select an old candidate. Esc or Backspace first cancels the unfinished sequence without deleting the draft. An unmatched sequence preserves its final printable character literally. Shift, Caps Lock, and releases do not consume a pending accent; application shortcuts cancel the sequence and pass through. Reset, language/privacy changes, focus changes, and panel replacement clear it.

The host loads the Compose table once; restart the host after changing it. A missing valid table disables this feature. Printable results must fit within 255 UTF-8 bytes, and the system library may impose a smaller limit; results are not truncated or executed as shortcuts. Unfinished sequences are never sent to models. Completed text follows the usual privacy and model-consent rules.

## Type through the mirrored screen keyboard

The panel retains fast local edits while allowing only one native replacement request at a time. It sends accumulated follow-up text only after both a success acknowledgment and its matching draft snapshot arrive, in either order. Candidate adoption, selection, commit, clear, and tool insertion use the confirmed resulting draft in the same way. After a confirmed commit or clear, follow-up typing starts from an empty draft.

Screen Backspace and Space use host semantics. Backspace first cancels Compose, then undoes a just-adopted candidate, then deletes a Unicode character; it does not guess that adopted `hello` should become `hell`. Space adopts only an explicitly selected candidate and never commits. These operations return an authoritative draft before later text continues.

The queue holds at most 64 operations and 8,192 bytes of unsent text. Further events report the limit while retaining the old queue. While a semantic Backspace or Space awaits confirmation, old candidates may remain gray and disabled to avoid keyboard layout jumps. Ordinary unconfirmed text does not expose old candidates. A weight-only refresh does not cancel a held stable letter key; host, field, language, or privacy changes cancel old presses and queued input.

Timeout, rejection, disconnection, or a physical-keyboard conflict stops the queue without replay or automatic overwrite. Click the panel's draft field to recover retained text into the independent editor. The caret moves to the end of the recovered text. Recovery itself does not commit. Disconnected recovery includes the last confirmed public prefix for the same field and unsent literal text. Unconfirmed semantic operations are not replayed during recovery. If physical input changes the selected candidate while adoption is pending, an old queued Space stops rather than adopting the new row.

Returning to an unchanged independent draft preserves its insertion point. [F6 switches between the standalone panel and Assistant](assistant.md#switch-windows-and-resume-a-draft). That shortcut cannot restore a detached keyboard draft or move focus to an external application.

If you switched from the numbered choices, F6 returns to those choices while
the draft and candidates are unchanged. The same digit in the editor inserts
literal text.

An unsupported older host rejects semantic operations instead of guessing an equivalent whole-draft replacement. A semantic operation may already have succeeded even if its result exceeds the 8,192-byte mirror limit and only a hidden snapshot can be returned. The queue then stops; use physical Backspace to shorten the native draft. Missing confirmation does not prove an action was unapplied. Check the application before manually retrying. Draft recovery is in memory only and does not survive a crash.

An automatically opened panel does not collapse merely because deletion or commit briefly produces an empty snapshot when more keyboard text is queued. With no follow-up draft, normal hiding still applies. Manual hide, privacy, focus, and disconnection rules remain in force. See the [native actions audit](bug-audit-native-actions-2026-09-23.md).

## Send from the independent panel

Outside native mirroring, the panel sends the candidate text it actually displays, not another engine's candidate or accumulated history. It clears the draft and records local context only after delivery is acknowledged. A rejection or lost acknowledgment preserves the draft without retrying. Check the application before a manual retry, because a missing acknowledgment does not prove nondelivery.

The panel cannot send to itself or to a field declared private. A change to privacy or numeric bypass policy invalidates an old send even if the field later becomes ordinary again; sending requires a new explicit action. Late updates from another engine cannot modify the current field. Panel candidate shortcuts adopt full text into the draft, while its draft editor and settings search continue to treat digits as text. See [independent panel keyboard controls](shortcuts.md#independent-panel-candidates).

## Learn and clear candidate preferences

<a id="偏好频率缓存"></a>
<a id="偏好文件持久化088"></a>

The Linux native host learns bounded preferences from explicit choices that survive into a confirmed commit. It reorders candidates already returned by the vocabulary or model; it does not create new words, edit the bundled vocabulary, or import a personal dictionary. The independent panel and other hosts do not automatically use the IBus preference policy.

A preference key combines language, the complete normalized spelling, and candidate text in a salted fingerprint. Different spellings and contexts do not automatically share learning. The cache holds at most 2,048 entries; spellings or candidates above 1,024 UTF-8 bytes are excluded. Each confirmed choice adds one effective use, capped at eight, with a 24-hour half-life and at most 24 ranking points. Sorting happens before displayed weights are clamped to 0–100; weights remain scores rather than probabilities.

English retains the original first; a preferred word may become its first completion. Chinese homophone preferences can become the primary conversion. Sentence preferences do not displace word anchors or first-page quotas. Async responses preserve anchors and explicit selection; refresh alone never learns.

Numbers, Shift+Enter, selected-candidate Space, and panel adoption stage feedback only. Final Enter or click learns only choices still present in the committed text. Immediate undo, Escape, editing away a chosen ending, clearing, field changes, and language/model-identity/privacy changes discard obsolete feedback. Browsing and an unselected default commit do not reinforce themselves. A draft stages at most 32 adoptions; the shared engine can roll back feedback for its latest 64 commits in the same context through internal undo. It does not intercept the application's Ctrl+Z or retract an IBus commit.

### Choose file or memory storage

Current Linux hosts default to local persistence. Startup restores preferences before accepting input; after a confirmed commit, one background writer merges the newest snapshot. The input thread does no disk I/O. The tray reports local persistence, memory-only mode, saving, clearing, file errors, and the entry count.

The normal path is `$XDG_STATE_HOME/suzaku-ime/preferences-v1.json`, falling back to `$HOME/.local/state/suzaku-ime/preferences-v1.json`. With an absolute `SUZAKU_IME_CONFIG`, storage instead uses `candidate-preferences/preferences-v1.json` under that configuration's parent; it does not fall back to personal state. Start the host with `SUZAKU_PREFERENCE_MODE=memory` to disable file reads and writes. This leaves an existing file in place, and the clear action explicitly reports memory-only scope. Default or `disk` mode includes the file when clearing. The legacy `SUZAKU_NATIVE_SYNC_QA=1` fixture selects memory mode unless explicitly overridden with `disk`.

The v1 file is limited to 2,048 entries and 512 KiB. It stores HMAC-SHA256-128 fingerprints, effective frequencies, save time, and a random 32-byte fingerprint key. It omits raw text, drafts, pending choices, and undo history. Because the key is in the same file, fingerprints are not encryption or anonymization: a reader can guess common inputs. Treat the file as sensitive local data; it is excluded from automatic backup and export.

Time while the host is stopped counts toward decay; a backward system clock does not increase frequencies. Invalid versions, fields, algorithms, duplicate fingerprints, frequencies, and oversized files are rejected as a whole. A restore taking more than 500 ms, or an unsafe or damaged file, leaves basic memory input available and reports an error. A late restore cannot overwrite new input or learning. Old undo credentials cannot mutate a newly restored cache.

Linux storage requires an absolute path, owned private directories, and a single-link regular file. Directories are created with mode `0700`, files with `0600`. Visible symbolic links, hard links, FIFOs, public permissions, and concurrent writers are rejected. Writes use a nonwaiting exclusive lock, private temporary files, file synchronization, atomic replacement, and parent-directory synchronization. Detected external edits and damaged documents are preserved rather than overwritten. This protects cooperating writers; it does not defend against malicious directory replacement by the same user.

Only one operation runs at a time, with one latest save and one priority clear queued. Privacy fields neither read nor learn preferences and cancel unpublished ordinary saves. An explicit global clear remains available in a private field using only an empty snapshot. Normal shutdown has a bounded flush; forced exit, OOM, or a stalled filesystem can lose the latest unconfirmed save.

Interrupted saves can leave a `.suzaku-preferences-<pid>-<sequence>.tmp` file. The next file-mode startup or explicit clear safely reclaims this dedicated namespace under the exclusive lock; it never restores an incomplete snapshot or touches general settings/backup temporary files. It validates ownership, privacy, file type, and link count, scans at most 128 entries, and reclaims at most 64. Unsafe entries or exceeded bounds fail before deletion; cleanup is not recursive.

### Clear preferences and confirm completion

Use the tray's clear action, or query and clear through the installed CLI:

```sh
suzaku-tool preferences status
suzaku-tool preferences clear
```

`status` returns counts and storage state, not text or fingerprints. Clearing discards pending feedback while preserving the current selection, Compose sequence, and one-step adoption undo; the next candidate rebuild uses the base order. New confirmed choices can learn again afterward.

File clearing succeeds only after the empty snapshot is accepted, the exact file is deleted, and the parent directory is synchronized. An obsolete save, including an old empty snapshot at the same revision, cannot recreate the file. Explicitly clearing a damaged document is allowed only after private-file and lock validation; permission errors, external conflicts, or another writer still fail. Deletion is not secure erasure of storage media or backups.

The host first acknowledges acceptance, not completion. The client queries the same host instance and operation ID within one 700 ms budget and never resends the clear. A timeout or disconnect is **unconfirmed**; an already accepted deletion may finish afterward. Refresh tray status to reconcile that same operation. A restarted host, another clear, or missing/invalid status cannot impersonate its success. Refreshing runs in the background on demand, coalesces requests, and does not continuously poll. Repeat clearing is disabled while a known clear is pending; new learning restores the current cache status.

The [persistence integration tests](../tests/preference_persistence.rs) and [private-host workflows](../scripts/test-preference-host.py) cover storage, decay, restart, failure, clearing, and responsiveness. Earlier memory-only records remain in the [Chinese migration reference](zh-CN/ibus-candidates.md#偏好频率缓存); they do not describe the current disk default.

## Maintain the bundled vocabulary

<a id="词库数据与实现分层"></a>
<a id="模型不可用时的本地兜底词库"></a>

English, Chinese, and Japanese words and authored continuations live in versioned JSON under [data/lexicons](../data/lexicons/README.md). The [data interface](../src/lexicon.rs) is independent of language plugins, hosts, panels, and models. Language implementations own decoding, case/whitespace fidelity, indexing, and ranking. English uses ordered additive layers; Chinese data declares word/sentence types and required syllable boundaries.

Resources are compiled into the program, validated and cached on first use of a language, and require a rebuild and reinstall after modification. There is no runtime vocabulary import, hot reload, corpus download, or reading of personal input history. Authored fallback phrases remain available before and after model failure. Search width, candidate counts, the 256-character local window, and the 6,144-entry English index budget remain bounded. Vocabulary coverage is not a general language accuracy score.

Representative offline tasks include `please acknowledge rece`, `the battery needs rech`, `hui yi ji yao`, `chong dian bao`, `please save a co`, `bei yong yao shi`, and `xu jie tu shu`. A phrase about an account, verification code, delivery, or library service is preset text; it does not read credentials, track a delivery, or perform an online transaction.

## Validation and historical evidence

The private IBus gate checks candidate types, paging, adoption/undo/continuation, complete commits, long drafts, modifiers, Compose, focus, privacy, model failures, and host restart. The UI gate checks independent-panel delivery acknowledgment and draft retention. Tests use isolated configuration, synthetic text, and fixed local test services, not personal input or a real model.

```sh
cargo fmt --all -- --check
cargo test --locked --all-features -- --test-threads=1
cargo clippy --locked --all-features --all-targets -- -D warnings
bash scripts/test-linux-ci.sh ibus
SUZAKU_IBUS_INLINE_PREEDIT=1 bash scripts/test-linux-ci.sh ibus
bash scripts/test-linux-ci.sh ui
bash scripts/test-linux-apps.sh vocabulary
```

Use the resource limits and private-session requirements in [Contributing](../CONTRIBUTING.md#build-and-test). These gates do not establish arbitrary application, desktop, native Wayland, independent performance, or model semantic quality. See the [GTK audit](bug-audit-gtk-apps-2026-09-23.md), [Chrome and Qt audit](bug-audit-cross-apps-2026-09-23.md), [English next-word audit](bug-audit-english-next-word-2026-09-24.md), [literal boundary audit](bug-audit-chinese-literal-boundaries-2026-09-24.md), and [known limitations](known-limitations.md).

<a id="中英日常写作词库"></a>
<a id="中英词库扩充0692026-09-27"></a>
<a id="本机实装词库验收"></a>
<a id="数字生活兜底词库未发布2026-10-02"></a>
<a id="居家生活兜底词库未发布2026-10-02"></a>
<a id="日常办事兜底词库未发布2026-10-02"></a>

The full [Chinese migration reference](zh-CN/ibus-candidates.md) preserves dated vocabulary inventories, failures, reruns, and installation observations. Specific records include [daily writing expansion](zh-CN/ibus-candidates.md#中英日常写作词库), [0.6.9 expansion](zh-CN/ibus-candidates.md#中英词库扩充0692026-09-27), [the local installation audit](zh-CN/ibus-candidates.md#本机实装词库验收), and the [digital](zh-CN/ibus-candidates.md#数字生活兜底词库未发布2026-10-02), [home](zh-CN/ibus-candidates.md#居家生活兜底词库未发布2026-10-02), and [errands](zh-CN/ibus-candidates.md#日常办事兜底词库未发布2026-10-02) batches. Their counts and installation claims apply to those dated runs. Release scope is recorded separately in the [0.7.3](releases/0.7.3.md), [0.7.4](releases/0.7.4.md), and later [release notes](releases/README.md).
