# User guide

English source · [简体中文参考](../zh-CN/users/README.md)

Start with [Getting started](getting-started.md), then choose a task below.
Linux and IBus are the primary verified native path; shared cross-platform code
does not establish equivalent support elsewhere.

| Task | Guide |
| --- | --- |
| Install, upgrade, back up settings or manage offline packs | [Linux packaging and data](../linux-packaging-data.md) |
| Compose, adopt, page, submit and manage learned preferences | [IBus input and candidates](../ibus-candidates.md) |
| Switch languages or customize key combinations | [Shortcuts](../shortcuts.md) |
| Discover local services or configure cloud providers | [Model providers](../model-providers.md) |
| Configure a separate conversation model and review operation proposals | [Assistant](../assistant.md) |
| Translate a draft explicitly | [Translation](../translation.md) |
| Change the application's interface language | [Interface languages](../interface-languages.md) |
| Review local data and text-sending boundaries | [Privacy](../privacy.md) |
| Check platform and feature limitations | [Limitations](../known-limitations.md) |

## Panel and tray

Choose **Settings → Appearance → Panel layout**: Auto, Follow caret or Bottom layout.
The bottom layout is a floating overlay; it does not reserve space for other applications.
Placement depends on the window system and the caret information reported by the application.
The tray provides show/hide, activate/release, input-language and quit actions.

Tooltips and feedback follow the text-size setting. Input-method errors appear
near the active settings window, or reveal the main panel and unfold the orb if needed.
Long feedback may be shortened. The tray's input-method error details and last
data-operation details open a read-only paged report.

Reports support buttons, the wheel, PageUp/PageDown and Escape. Reading them does
not rerun an operation or copy its text. Closing preserves settings navigation;
content above 2 MiB is explicitly presented as a bounded preview.

## Versions and package scope

Use the [release index](../releases/README.md) for downloads and the
[history index](../history/README.md) for old investigations.
The [assistant window](../assistant.md) is included in 0.11.0 with independent
model configuration and one-operation proposals. Older installed packages do
not gain these features automatically; publication does not establish real-model quality.

Existing guide addresses stay valid for bookmarks and package documentation.
