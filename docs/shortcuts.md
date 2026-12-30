# Keyboard shortcuts

English source · [简体中文参考](zh-CN/shortcuts.md) · [Everyday use](users/README.md) · [Advanced use](advanced/README.md)

[Switch languages](#switch-between-english-and-chinese) · [Change a binding](#customize-a-binding) · [Panel numbers](#independent-panel-candidates) · [Return to your draft](#return-to-the-original-draft)

Suzaku's Linux IBus shortcuts keep text editable until you explicitly commit it. Candidate adoption, a separator space, and punctuation continue the draft; Enter or a candidate click commits it to the application. See [IBus input and candidates](ibus-candidates.md) for the complete input rules.

Shortcuts act inside the active IBus context or Suzaku's own focused window. They do not install global key grabs, take another application's focus, or change desktop bindings, keyboard mappings, Caps Lock, or Num Lock. Source changes require an updated native host to affect an existing installation.

## Open Quick start

In 0.12.0, press `Shift+F1` when the standalone main panel has
keyboard focus and composition is finished. This shortcut is local to the panel.
On XWayland, prefer **Quick start** (`?` in a narrow window) in the expanded
keyboard tools. Use `PageUp` and `PageDown` to browse the
[standalone exercise](users/getting-started.md#try-the-standalone-panel) and
`Esc` to close the guide. The 0.11.0 package predates this guide and shortcut.

## Return to the original draft

In the expanded standalone panel, press **F6** to open Assistant, then **Tab** to edit the message. Press **F6** again to continue the panel draft at its original caret. Finish composing a word first. The shortcut stays inside Suzaku and leaves other applications alone.

Use **Esc** in model settings to return to the conversation. In the conversation, **Esc** closes Assistant and discards its unsent message and chat history. See [Switch windows and resume a draft](assistant.md#switch-windows-and-resume-a-draft).

## Choose a shortcut profile

With the panel focused, press `F1` to open **Settings → Shortcuts**, or `Ctrl+,` to open settings. These commands are ignored while text composition is unfinished. The page offers two profiles:

- **Standard**, the default for new and older configurations, keeps additional Alt combinations available to the application.
- **Home row (Alt)** adds the QWERTY logical-key aliases below. All standard candidate keys remain available.

The native input service must be running and support the setting. The page can be searched and is available in all eight interface languages.

| Action | Standard keys | Additional home-row keys |
| --- | --- | --- |
| Previous or next candidate | Shift+Tab or Tab; arrow keys | Alt+K or Alt+J |
| Previous or next page, six items per page | PageUp or PageDown | Alt+H or Alt+L |
| Adopt the current candidate and keep editing | Shift+Enter; `1`–`6` adopt the corresponding page item | Alt+semicolon |
| Undo the last adoption | Backspace immediately after adoption | — |
| Continue writing | Space | — |
| Commit to the application | Enter or candidate click | — |
| Cancel the draft | Esc | — |
| Enter literal digits | Alt+`0`–`9` or keypad digits; ordinary digits pass through on an empty draft | — |
| Switch English and Chinese while retaining the draft | Ctrl+Shift+Space, including on an empty draft | — |

For example, type `hel`, select `hello`, and press Alt+semicolon, then Space. The draft becomes `hello ` and remains editable. Chinese `nihao → 你好` works the same way. An immediate Backspace restores the spelling before adoption. Further text, another selection, or the end of input retires that undo step.

When the title suggests an AI choice, its number refers to the visible page.
Undo can restore the [settled candidate list](model-providers.md#try-a-suggestion-and-go-back)
in its original order. Enter or a candidate click commits to the application.

### Navigate without changing the draft

Paging selects the first item on the adjacent page. At the first or last page, an outward page key leaves selection, undo, and pending predictions untouched. Likewise, an outward arrow, Tab, Shift+Tab, or home-row navigation key at the first or last candidate does not make the default candidate explicitly selected, freeze the list, clear adoption undo, or cancel prediction. A one-item list has a boundary in both directions. These keys are still consumed while a draft exists so that they do not scroll the application or move its cursor. Actual movement and explicit adoption retain their normal effects.

With Num Lock off, keypad arrows and keypad PageUp/PageDown have the same candidate-navigation meaning. Suzaku uses the delivered logical key symbol, including changes caused by Shift; it does not force a lock state or rewrite physical keycodes. With Num Lock on, keypad digits and operators stay literal. Keypad Home, End, Insert, and Delete have no added navigation aliases. These aliases are recognized after Compose processing.

Holding a physical number selection key, Shift+Enter including keypad Enter, or Alt+semicolon adopts once until that key itself is released. Releasing modifiers, changing language, or paging does not release a still-held adoption key; releasing a modifier first cannot turn held Enter into a commit. Quick separate taps remain separate actions. Navigation, letters, spaces, and deletion can repeat normally. This guard requires nonzero physical keycodes and release events; synthetic keycode-`0` input retains per-event semantics. Focus, privacy, and clear boundaries discard old held-key state.

## Switch between English and Chinese

The default `Ctrl+Shift+Space` switches English ↔ Chinese Pinyin in an ordinary field with Suzaku active, including an empty draft. In Japanese it switches to English; Japanese remains available from the tray's **Input language** menu. This changes Suzaku's input language, not the system input method, interface language, or translation target.

The shortcut preserves the latest uncommitted draft. An asynchronous save runs while you continue typing, and the candidate hint shows the current mode and save progress. After success, Suzaku regenerates candidates with the new language and retires the old language's selection, adoption undo, and model context. On failure it keeps the old language, current draft, and still-valid latest adoption undo. Selecting, undoing, or typing while the save is pending does not prematurely remove the switching notice. Clearing a completed notice only refreshes display; it does not invalidate a valid panel action.

Holding the shortcut switches once. Releasing Ctrl or Shift first does not turn a held Space into repeated draft spaces. Release Space before switching again. Another switch is not queued while the previous save is pending; wait for the result. After cancellation, a background write may still occupy the save channel until it finishes, but new text remains editable and a late result cannot rewrite the new draft.

Leaving the field, Esc/Reset cancellation, explicit commit, disable, destruction, entering a private field, or starting Compose abandons an unfinished switch. An incomplete Compose sequence does not trigger it. Password/numeric fields and unfocused targets pass it through. Only the exact Ctrl+Shift+Space chord is recognized by default; Caps Lock and Num Lock are allowed, while extra Alt, AltGr, or Super modifiers are not.

This keyboard entry point shares the tray's bounded asynchronous saving, but only the keyboard switch retains the draft. Explicitly choosing a different language in the tray retains its established clear-draft behavior. If a desktop or application intercepts the chord before IBus receives it, use the tray or configure another binding.

## Customize a binding

In **Settings → Shortcuts**, click an action's binding button and press a supported chord. The six actions are previous/next candidate, previous/next page, adopt, and switch English/Chinese. Esc cancels recording. Losing focus, closing settings, or starting IME preedit also cancels it; recording does not type into search or the draft. Reset an action to its preset, or use **Reset custom keys** to clear all custom bindings while retaining the selected profile.

Supported chords use **Ctrl or Alt, optionally Shift, plus A–Z or Space**. Matching follows logical letters rather than fixed physical positions and ignores Caps Lock/Num Lock. Plain letters, Shift-only, Ctrl+Alt/AltGr, Super, Alt+Space, and other keys are rejected. Alt+Space is reserved for desktop window actions. A chord cannot be assigned to two actions or conflict with another action's effective preset. Changing profiles revalidates conflicts rather than silently replacing a binding. Desktop and application conflicts cannot be detected completely.

Custom candidate chords add aliases: they do not remove Tab, arrows, PageUp/PageDown, Shift+Enter, number adoption, or home-row aliases. A custom language-switch chord instead **replaces** Ctrl+Shift+Space; clearing that binding restores the default. Candidate chords require a valid, nonprivate, nonempty IBus draft. The language switch also allows an empty draft. These bindings do not change the independent panel editor's key handling.

Bindings take effect only after the native host confirms saving. Invalid configuration is rejected as a whole. An older host that lacks the patch reports a save error. Configuration backups include saved bindings, not recorded keystrokes or input text.

The `shortcut_bindings` settings object maps action IDs to chord strings:

```json
{
  "shortcut_profile": "standard",
  "shortcut_bindings": {
    "previous": "Ctrl+K",
    "next": "Ctrl+J",
    "previous-page": "Ctrl+H",
    "next-page": "Ctrl+L",
    "adopt": "Ctrl+Shift+A",
    "switch-language": "Alt+Shift+L"
  }
}
```

An omitted action uses its preset. An empty object `{}` clears all custom bindings. Older settings without this field keep the original keys.

## Operate settings with the keyboard

| Key | Action in Suzaku settings |
| --- | --- |
| Tab or Shift+Tab | Move forward/backward through categories, search, interactive settings, close, and save retry; offscreen focus scrolls into view |
| Arrow keys | Move focus within or between rows without changing a value |
| Enter or Space | Activate the focused button or choice once per press |
| Ctrl+F, or Command+F on macOS | Focus search |
| PageUp/PageDown, Home/End outside search | Scroll the settings page |
| Esc | Close settings |

Read-only shortcut descriptions, collapsed items, and filtered options are skipped. Typing can search directly; Space in the search field is search text. During IME preedit, keys go to the input method. Selecting a profile still needs host confirmation and can roll back after a failed save. These controls apply only in Suzaku's window and do not alter the draft's Tab, Space, or digit behavior. They are not a claim of complete screen-reader accessibility or verified comfort for every keyboard layout.

## Independent panel candidates

<a id="独立面板候选键盘操作"></a>

While typing in the independent panel, press **↓** when candidates are available.
This leaves the editor and folds the on-screen keyboard in one step. Release
the arrow, then press **1–4** for a visible choice. For example, **↓**, **2**
puts the second suggestion in the draft. Holding that number while clicking
back into the editor won't insert extra digits. **Shift+↓** always stays in
the editor, as does **↓** when no choices are available. Digits type normally there.
Folding the keyboard with the mouse keeps the current editing or selection
mode for a nonempty draft.

In this editor, **Esc** finishes editing and keeps the draft. Suggestions
for that draft can still arrive. In an IBus field, **Esc** cancels the draft.

If the candidates or window layout are changing, wait for the new view before
choosing again. A number still visible while the tools open only requests a
redraw. It cannot select an unseen word, switch tools or replay later.

Press **Ctrl+Z** (**Command+Z** on macOS) once per choice to undo a number,
word chip or an explicit arrow selection adopted with Space. The shortcut
requires focus in this candidate view. It leaves text editors and other apps
alone. Hover over **Back** to see the shortcut when available. Without an
explicit selection, Space inserts a separator at the caret and ends the
previous undo sequence.

If arrow keys explicitly selected a candidate, Enter sends that item; otherwise it retains the panel's primary-candidate behavior. A stale frame cannot send. Rejection or missing acknowledgment preserves the draft without choosing the first item instead or retrying. The panel's protection against submitting to itself remains active. While editing text, digits remain characters and Enter first exits editing. Native mirrored input retains its own acknowledgment rules.

Outside editing, debug keys `D` and `R` lower the signal or restore its baseline. They update only the independent panel's candidates and hints, without replaying the draft, moving the cursor, or discarding adoption undo or translation. A real signal change requires a new candidate frame; reapplying an already calibrated value does not rebuild candidates or cancel an in-flight prediction/translation. With a native context active they do not modify the external draft, and during editing they remain letters.

Backspace at the editor's beginning or on an empty draft is also a no-op: it does not regenerate candidates or clear adoption undo or translation. A real deletion updates normally.

## Conflicts and saving

Home-row aliases apply only to an exact Alt chord in a valid nonprivate IBus draft. Extra Shift, Ctrl, Super, AltGr, release events, or unfinished Compose do not trigger them. With an empty draft they pass to the application. If an application needs the same Alt chord during composition, select Standard. A desktop can intercept a key before Suzaku sees it. QWERTY home row is an optional logical-key preset, not a general ergonomic guarantee; there are no per-application or dedicated left/right-hand presets.

Candidate aliases do not directly commit, change languages, toggle models, or use the clipboard. An adoption can trigger prediction under existing settings, but never bypasses model enablement or cloud consent.

In `suzaku-ime/settings.json`, `shortcut_profile` is `standard` or `home-row`, defaulting to `standard`; invalid values reject loading. The panel saves through a narrow native-host patch so it does not replace model, language, or consent settings. Unreloaded external changes cause a conflict instead of an overwrite. A failed save rolls back an option only if it has not been edited again, and late acknowledgments cannot replace a newer choice.

Changing the profile itself preserves the draft, selected candidate, undo, Compose, and active prediction. Backups include the settings without input content. Interface-language selection is independent of the three input engines; see [Interface languages](interface-languages.md).

## Validation and historical evidence

The [shortcut implementation](../src/ime/shortcuts.rs), [settings validation](../src/ime/settings.rs), and [async settings coordinator](../src/bin/panel/prediction_settings.rs) define these rules. The [native input gate](../scripts/test-native-sync.py) checks navigation, adoption, undo, spaces, modifiers, Compose, focus, privacy, save failure, and reload. The [GTK keyboard gate](../scripts/test-linux-keyboard.py) exercises repeat/release behavior through a private X server. [UI localization tests](../tests/panel_layout/ui_localization.rs), [settings controls](../src/bin/panel/settings_native_test.rs), [panel keyboard tests](../src/bin/panel/keyboard_native_test.rs), and [backup tests](../src/data/backup_tests.rs) cover their respective paths.

These tests use isolated settings, private IBus, and synthetic text; they do not switch the user's active input method or reinstall services. Actual hardware, GNOME Shell/native Wayland, and arbitrary application menu conflicts need their own checks.

Dated test totals and failures remain in the [Chinese migration reference](zh-CN/shortcuts.md), [repeat-key audit](bug-audit-shortcut-repeat-2026-09-24.md), [cross-window release audit](bug-audit-shortcut-focus-2026-09-24.md), [ergonomics audit](ergonomics-audit-2026-09-25.md), and [0.8.6 installation record](install-audit-0.8.6-2026-10-11.md). Those records describe their specific source snapshots and installations, not automatic upgrades of a current installation.
