# Optional offline lexicon packs

These project-authored, MIT-licensed packs contain finite collections of everyday words
and sentences for local fallback when a model is unavailable. Each JSON file is a data
pack. It does not execute scripts, load dynamic libraries, download models or read personal
input history. Bundled packs are available to choose from; they are not automatically
installed or enabled. Built-in vocabulary remains available.

## Choose a language and topic

The current source catalog contains **25 packs: 8 English, 8 Simplified Chinese and 9
Japanese**, all version `1.0.0`. Eight topics have collections in all three languages:
astronomy, study/writing, cooking, travel/lodging, work, family, shopping and everyday
internet use. Japanese also has a railway pack. Matching topics do not imply identical
vocabulary or conversion capabilities.

`outdoors` covers astronomy examples, not a general outdoor dictionary. `travel` matches
English/Chinese travel and lodging plus both Japanese railway and lodging packs; use
`lodging` for accommodation alone. `home` includes cooking and family life; use `cooking`
to select only meal preparation.

<!-- pack-catalog:start -->
| Language | Pack file | ID | Version | Topic tags | Scope |
| --- | --- | --- | --- | --- | --- |
| `en` | [en-outdoors.json](en-outdoors.json) | `org.suzaku.en.outdoors` | `1.0.0` | `outdoors`, `astronomy` | English stargazing and observation |
| `zh-Hans` | [zh-Hans-outdoors.json](zh-Hans-outdoors.json) | `org.suzaku.zh-hans.outdoors` | `1.0.0` | `outdoors`, `astronomy` | Chinese stargazing and observation |
| `ja` | [ja-rail.json](ja-rail.json) | `org.suzaku.ja.rail` | `1.0.0` | `travel`, `rail` | Japanese railway travel |
| `en` | [en-study.json](en-study.json) | `org.suzaku.en.study` | `1.0.0` | `study`, `writing` | English study and writing |
| `zh-Hans` | [zh-Hans-study.json](zh-Hans-study.json) | `org.suzaku.zh-hans.study` | `1.0.0` | `study`, `writing` | Chinese study and writing |
| `en` | [en-cooking.json](en-cooking.json) | `org.suzaku.en.cooking` | `1.0.0` | `cooking`, `home` | English cooking and meal preparation |
| `zh-Hans` | [zh-Hans-cooking.json](zh-Hans-cooking.json) | `org.suzaku.zh-hans.cooking` | `1.0.0` | `cooking`, `home` | Chinese cooking and meal preparation |
| `en` | [en-travel.json](en-travel.json) | `org.suzaku.en.travel` | `1.0.0` | `travel`, `lodging` | English travel and accommodation |
| `zh-Hans` | [zh-Hans-travel.json](zh-Hans-travel.json) | `org.suzaku.zh-hans.travel` | `1.0.0` | `travel`, `lodging` | Chinese travel and accommodation |
| `en` | [en-work.json](en-work.json) | `org.suzaku.en.work` | `1.0.0` | `work`, `collaboration` | English work and collaboration |
| `zh-Hans` | [zh-Hans-work.json](zh-Hans-work.json) | `org.suzaku.zh-hans.work` | `1.0.0` | `work`, `collaboration` | Chinese work and collaboration |
| `en` | [en-family.json](en-family.json) | `org.suzaku.en.family` | `1.0.0` | `family`, `home` | English family life and household tasks |
| `zh-Hans` | [zh-Hans-family.json](zh-Hans-family.json) | `org.suzaku.zh-hans.family` | `1.0.0` | `family`, `home` | Chinese family life and household tasks |
| `ja` | [ja-family.json](ja-family.json) | `org.suzaku.ja.family` | `1.0.0` | `family`, `home` | Japanese family life and household tasks |
| `en` | [en-shopping.json](en-shopping.json) | `org.suzaku.en.shopping` | `1.0.0` | `shopping`, `errands` | English shopping, fitting, receipts and exchanges |
| `zh-Hans` | [zh-Hans-shopping.json](zh-Hans-shopping.json) | `org.suzaku.zh-hans.shopping` | `1.0.0` | `shopping`, `errands` | Chinese shopping, fitting, receipts and exchanges |
| `en` | [en-internet.json](en-internet.json) | `org.suzaku.en.internet` | `1.0.0` | `internet`, `digital` | English browsing, transfer, login status and sharing |
| `zh-Hans` | [zh-Hans-internet.json](zh-Hans-internet.json) | `org.suzaku.zh-hans.internet` | `1.0.0` | `internet`, `digital` | Chinese browsing, transfer, login status and sharing |
| `ja` | [ja-internet.json](ja-internet.json) | `org.suzaku.ja.internet` | `1.0.0` | `internet`, `digital` | Japanese browsing, transfer, login status and sharing |
| `ja` | [ja-shopping.json](ja-shopping.json) | `org.suzaku.ja.shopping` | `1.0.0` | `shopping`, `errands` | Japanese shopping, sizes, colors, packaging and orders |
| `ja` | [ja-travel.json](ja-travel.json) | `org.suzaku.ja.travel` | `1.0.0` | `travel`, `lodging` | Japanese hotels, check-in/out, luggage and room facilities |
| `ja` | [ja-work.json](ja-work.json) | `org.suzaku.ja.work` | `1.0.0` | `work`, `collaboration` | Japanese meetings, documents, progress, approval and handover |
| `ja` | [ja-study.json](ja-study.json) | `org.suzaku.ja.study` | `1.0.0` | `study`, `writing` | Japanese classes, study and writing |
| `ja` | [ja-cooking.json](ja-cooking.json) | `org.suzaku.ja.cooking` | `1.0.0` | `cooking`, `home` | Japanese utensils, ingredients and meal preparation |
| `ja` | [ja-outdoors.json](ja-outdoors.json) | `org.suzaku.ja.outdoors` | `1.0.0` | `outdoors`, `astronomy` | Japanese night sky, stargazing and observing equipment |
<!-- pack-catalog:end -->

The table matches file manifests; row order is neither automatic installation order nor
a recommendation ranking. Phrases are input examples, not live travel/account information
or professional guidance. Shopping packs do not buy, return or exchange goods or establish
prices, stock or merchant policies. Internet packs do not make network requests, operate
accounts or access browsing history, files, messages or account content.

Japanese packs use the existing Romaji/Kana input path, not complete morphological analysis
or arbitrary long-sentence conversion. Current source supports `thi → てぃ`: enter
`amenithi` or partial `amenith` for `アメニティ`; `amenitexi`/`ameniteli` still work and
`ti → ち` is unchanged. Preset sentences can complete a trailing partial syllable such as
`引用sh` or `引用shit`. `引用n` can suggest `引用の出典をもう一度確かめます。` while retaining
`引用ん` as the primary candidate. Explicit `nn`, `xn` and `n'` stay nasal, and separated
`s h` is not joined into `sh`. These examples do not promise arbitrary sentence prediction
or first-page placement for every sentence.

The registry allows **16 installed packs**, including disabled packs. At capacity, retain
the original JSON and explicitly remove an unwanted pack before installing a new ID.
This source catalog does not establish what an older tool or published package contains.

## Inspect and install a pack

These examples use the `.deb` executable. Manage personal packs as the desktop user,
without `sudo`. For source builds, use `./target/debug/suzaku_tool`; from an extracted tar
package, use `./bin/suzaku_tool`. Keep the user and lexicon directory consistent.

```sh
/usr/bin/suzaku-tool pack catalog --language ja --topic family
/usr/bin/suzaku-tool pack catalog --details --language en --topic study
/usr/bin/suzaku-tool pack catalog --details --language zh-Hans --topic internet
/usr/bin/suzaku-tool pack catalog --details --language ja --topic lodging
/usr/bin/suzaku-tool pack export org.suzaku.en.study ./en-study.json
/usr/bin/suzaku-tool pack inspect ./en-study.json
/usr/bin/suzaku-tool pack validate ./en-study.json
/usr/bin/suzaku-tool pack install ./en-study.json
/usr/bin/suzaku-tool pack list
/usr/bin/suzaku-tool pack preview en "please annotate this para"
```

`catalog` lists packs embedded in that tool, not installed packs. `--details` returns
`manifest` and `stats`; default output remains a manifest array. `inspect FILE` checks a
local, uninstalled JSON and returns `format_version`, `manifest`, `stats` and `validation`
without accessing the registry, installing or uploading it. Older tools can use `validate`.
Statistics count declared records without deduplication. `indexing_units` is a resource
budget, not a unique-word count or quality score.

Successful inspection/validation does not verify signatures, provenance, licensing or
compatibility with enabled packs. Installation and enabling check combination conflicts.
New packs are enabled by default; replacing the same ID requires `--replace`. `export`
never overwrites a file. The sibling JSON files can be inspected/installed directly;
retain distribution originals for recovery.

```sh
/usr/bin/suzaku-tool pack disable org.suzaku.en.study
/usr/bin/suzaku-tool pack enable org.suzaku.en.study
/usr/bin/suzaku-tool pack install ./en-study.json --replace
/usr/bin/suzaku-tool pack remove org.suzaku.en.study
```

`list` and `preview` show disk state for the **next process startup**. Finish or cancel
the current draft, choose the tray's full Quit action, then reopen the panel so the managed
host starts with it. Closing a window, reopening Settings or restarting only the panel
does not reload an old host. Restart independently launched hosts through their launcher;
pack changes do not require forcibly killing an input service.

Pack management follows `XDG_DATA_HOME`; the default registry is
`~/.local/share/suzaku/lexicons/registry.json`. `SUZAKU_LEXICON_DIR` must be absolute and
must match across the host, panel and CLI. Personal packs are excluded from configuration
backups and survive application removal. This directory contains distribution examples,
not a personal registry.
