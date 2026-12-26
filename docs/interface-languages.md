# Interface languages

English source · [简体中文参考](zh-CN/interface-languages.md) · [Everyday use](users/README.md) · [Translation](translation.md)

This page covers the desktop interface. The [Android app](../android/README.md#personal-preview-and-model-credentials) offers English and Simplified Chinese.

Choose **Settings → Appearance → Interface** to change Suzaku's buttons, labels, and messages. Available languages are English, Simplified Chinese, Japanese, Korean, Spanish, French, German, and Portuguese. Language buttons keep their own language names so you can find your way back.

## Choose a language

The default **System** option uses the first nonempty environment value in this order: `LC_ALL`, `LC_MESSAGES`, `LANG`. Region and encoding suffixes are accepted. An unset or unrecognized locale falls back to English. System locale detection happens at startup; choosing a language manually takes effect immediately without restarting.

The panel, settings, tray, action hints, and translation statuses use static resources bundled with the program. Changing their language does not request a model or use the network. Paths, service names, key names, model names, endpoints, HTTP codes, and raw operating-system or external-service diagnostics retain their original text where needed for troubleshooting. Command-line output does not follow the interface language.

The `ui_language` panel setting survives save, restart, configuration backup, and restore. Older settings without the field use System. An unrecognized value in panel settings also falls back to System; backup import rejects unsupported language values. No model download or configuration migration is required.

## Keep language choices independent

| Choice | Changes | Where to choose it |
| --- | --- | --- |
| Interface language | Suzaku labels, explanations, and known diagnostics | Settings → Appearance → Interface |
| Input language | English, Chinese Pinyin, or Japanese input behavior | Tray → Input language; the English/Chinese shortcut is also available |
| Translation source and target | One explicitly requested draft translation | Translation tool |

Changing the interface language does not rewrite a draft, candidate, transcription, handwriting result, or model translation. It does not change the input language, selected model, or cloud consent. Eight interface languages do not imply eight native input engines; see [IBus input](ibus-candidates.md) and [Translation](translation.md).

## Search settings and read status

Settings search matches both the current translation and the original English label. Latin-script search uses Unicode case conversion. Layout uses measured font widths: narrow windows can place a setting name above its controls and wrap the options. Keyboard, voice, and handwriting headings and statuses similarly use rows or stacked text, with window height adjusted to fit.

Candidate style labels and badges, such as preferred, brief, natural, and polite, follow the interface language. Candidate text stays exactly as returned by the local engine or model.

Completed tray model checks can be redrawn after a language change without another model request. Known activation, release, recovery, preference-clear, and host-prediction failures use translated explanations while retaining their parameters. A missing acknowledgment is still unconfirmed, not success. If an upstream error supplies no HTTP status, localization does not invent one.

Data-directory and backup operations retain typed results. Changing language redraws a report without repeating the operation. Only the fixed outer explanation is translated; paths, system errors, unknown diagnostics, and escaped parameters are not recursively interpreted as interface labels, even if their contents happen to match a button name. Localization does not change IPC messages or CLI diagnostics.

## Maintain translations

Language types and fallback rules are in [src/ui.rs](../src/ui.rs). [src/ui/catalog.tsv](../src/ui/catalog.tsv) stores an English source key followed by seven translations in this order: Chinese, Japanese, Korean, Spanish, French, German, Portuguese.

Each dynamic message supports at most one `{}` slot. Insert the raw parameter without translating it again. Localize program-owned dynamic style labels before using them in explanations, but never pass candidate bodies or other user text to the localization API.

Use the explicit `UiLanguage::diagnostic` table for known errors rather than guessing from a generic interface-label match. Translate only the fixed outer layer of a data-operation report; do not pass an already rendered report back through `message`.

Tests cover resource completeness, duplicate keys, matching slots, language switching and persistence, search, tool headings, candidate badges, and rendering with actual fonts. The [Chinese migration reference](zh-CN/interface-languages.md) preserves the pre-migration guide.
