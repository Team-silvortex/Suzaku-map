# Linux packaging and data management

English source · [简体中文参考](zh-CN/linux-packaging-data.md) · [Advanced use](advanced/README.md) · [Developers](development/README.md)

| Task | Jump to |
| --- | --- |
| Manage the input method | [First install or upgrade](users/getting-started.md) · [Registration](#install-and-register-suzaku) · [Service lifetime](#understand-panel-and-service-lifetime) · [Uninstall](#unregister-and-uninstall) |
| Keep or move local data | [Backup](#locate-and-back-up-configuration) · [Preferences](#manage-candidate-preferences) · [Preview a restore](#preview-and-apply-a-restore) |
| Extend offline input | [Choose and install packs](#choose-and-manage-offline-packs) · [Format and limits](#pack-format-and-budgets) · [SDK](#author-packs-with-the-sdk) |
| Prepare a release | [Build](#build-distribution-packages) · [Verify](#verify-a-package-you-built) · [Publication requirements](#accept-and-publish-a-linux-release) |

The published download is
[0.12.0 / build 69](releases/0.12.0.md), a **Linux Alpha prerelease** for **Ubuntu 24.04
amd64, glibc 2.39 and IBus**, with the panel on X11 or GNOME/XWayland.
[0.11.0](releases/0.11.0.md) is the direct rollback. See the [release index](releases/README.md)
for older downloads.

A `.deb` targets compatible Debian/Ubuntu systems and the ABI used to build it; the tar
archive is not a universal static binary. Other distributions, ARM64 and fully native
Wayland sessions require their own acceptance. Fcitx is not a complete native backend.
The existing macOS and Windows build entry points remain available, but compile checks
do not establish native input or installation acceptance on those platforms.

<a id="从-080-开始的发布要求"></a>
<a id="release-policy"></a>
## Accept and publish a Linux release

For every explicitly selected public GitHub Release from **0.8.0 onward**, provide four
accepted assets: a Linux `.deb`, a binary `.tar.gz` and a SHA-256 file for each, together
with installation/upgrade instructions and known limitations. A commit, push, source tag,
version increment or expiring CI artifact is not a published download.

Ordinary vocabulary additions and small patches can accumulate into milestones. Select
a public release for major capabilities, reliability improvements, security hotfixes or
an explicit user request. This cadence policy changes how often releases happen, not
the acceptance required for a selected release.

1. Build from the exact clean commit referenced by an immutable tag. Start with Ubuntu 24.04 amd64; accept other platforms and architectures separately.
2. Require all eight checks for that commit to succeed: Linux core/native input, Linux application workflows, Linux package installation, secrets, formatting, Windows and macOS desktop compile checks, and the Linux artifact aggregate. Missing, skipped, neutral, stale-commit or local results do not substitute.
3. Use only the accepted artifact from that run. Validate a safe archive inventory, source/version binding, complete external/internal checksums and clean-container installation, upgrade and removal. The aggregate requires every upstream job result to be `success`, then binds exactly four assets and matching tar/deb manifests to that run's source.
4. Upload the four assets to a draft, download them again and compare actual bytes with the accepted files. Publish as a **Linux Alpha prerelease**, with `make_latest: false`, after verification.

The [CI workflow](../.github/workflows/ci.yml) and [release graph guard](../scripts/test-ci-release-graph.py)
define the checks. Publication is an explicit operation; this policy does not authorize
automatic upload or release creation, or retroactively assert 0.7.x package attachments.
The [0.12.0 publication receipt](releases/0.12.0.md#publication-receipt-2026-12-21)
lists the tagged commit, CI jobs and verified files. Documentation updates
leave those downloads unchanged.

### Retain or retire release downloads

Keep the newest release, a direct rollback, representative older minor releases and
explicitly pinned compatibility baselines. Every retained release keeps all four assets.
A tar-only remainder is not a complete retained release. Reassess representatives when
choosing a new release rather than permanently fixing a historical version list.

Before retiring anything, name the versions and reasons, export Release ID, notes, tag,
exact commit and asset IDs/names/sizes/hashes, and preserve a verified complete recovery
backup. Recheck remote IDs, tags and bytes before manually retiring each whole release
and its assets from the authorized list. Preserve Git tags, commits and documentation
history. Record retired links and backup locations; a retirement selection is not a receipt
that remote deletion succeeded.

Do not scan and bulk-delete releases automatically or restore canceled scheduled tasks.
Release retirement is separate from local cache maintenance and does not operate personal
installations, input services or user data. The
[2026-10-25 selection and earlier release history](zh-CN/linux-packaging-data.md#从-080-开始的发布要求)
remain preserved as historical records; their then-current release list is not the current
download baseline.

## Build distribution packages

Run from the source root:

```sh
bash scripts/package-linux.sh
# Build only the tar archive; dpkg-dev is not required.
bash scripts/package-linux.sh --format tar --output dist-tar
```

The script builds `panel`, `linux_ime_host`, `linux_ime_probe` and `suzaku_tool`, producing
`dist/suzaku-VERSION-TARGET.tar.gz`, `dist/suzaku_VERSION_ARCH.deb` and their `.sha256`
files. It does not install programs, connect to the user desktop or read/package personal
configuration, models, caches or input. Existing output names are never overwritten;
choose a new `--output` directory to rebuild. `--skip-build` is for CI after all four
release binaries have been built from that source, not for reusing stale binaries.

The packager removes unneeded symbols from each staged executable. Keep the matching
Cargo build for detailed stack traces. When building both formats, it archives the tar
first and moves the same files into the Debian layout, so only one unpacked copy is needed.

In addition to Linux build dependencies, packaging needs `jq`, `tar`, `gzip`, `binutils`
and `python3`; `.deb` generation also needs `dpkg-dev`. `dpkg-shlibdeps` derives ELF
dependencies and the package explicitly declares runtime-loaded graphics libraries,
IBus tools, fonts, Fontconfig, systemd user-service tools and X11 keyboard libraries.
Required fonts and keyboard libraries remain dependencies with `--no-install-recommends`.
Building on a newer system can require a newer glibc: inspect `manifest.json`'s
`build_libc` and the `.deb`'s `Depends`, rather than assuming the CI baseline applies.

The tar contains per-file `SHA256SUMS`, version/architecture/source revision/dirty-state
metadata, the project license, locked dependency license declarations and the
LICENSE/COPYING/NOTICE files supplied in dependency source directories. Checksums detect
changes; they are not signatures or evidence that an unknown source is trustworthy.
`SOURCE_DATE_EPOCH` controls archive timestamps, not cross-toolchain binary reproducibility.

### Find documentation in a package

For packages built from this source, the entry point is `share/doc/suzaku/README.md`, with full navigation at
`share/doc/suzaku/docs/README.md`; `.deb` installs these under `/usr/share/doc/suzaku/`.
English is the default. `share/doc/suzaku/README.zh-CN.md` opens the Chinese reference;
the [language index](languages.md) lists all source/reference pairs.
Packaging preserves regular `.md`, `.mmd` and `.json` files beneath `docs/`, including
manuals, archives and source-version notes, with paths intact. Bytes are preserved
except for payload-link relocation in the two Chinese pack/SDK references below. Source-version
notes alone do not establish that a version had public packages. The offline README
includes the four guardian emblems and their panel screenshots, the
[first draft still](users/first-draft.png) and the [recording](users/first-draft.webp).
Packaging rejects symlinks, special files and other extensions. It does not
traverse outside the repository or into personal data.

The launcher ships the [full Suzaku emblem](../src/assets/icons/suzaku-bird.svg)
and a simplified 32 px version in the hicolor theme. IBus prefers the smaller icon.
Per-user registration preserves an existing unrelated icon and falls back to
the keyboard symbol if it cannot use a Suzaku icon.

Five compatibility copies remain at the documentation root: installation/data, models,
IBus candidates, translation and interface languages. Their relative links are relocated
for the new path, including subdirectories and fragments. The main document tree and
archives retain their content. `data/lexicons/README.md` is also included in the same
relative position; built-in JSON, implementation and test links still require a source
checkout. English and Chinese optional-pack and SDK guides have documentation-root mirrors whose payload
links target existing `share/suzaku/` files rather than duplicate JSON/Python files.
The portable guides also accompany those runtime payloads. Changes to future package
layout do not change existing tags or published packages.

## Install and register Suzaku

For Debian/Ubuntu, [the first-run guide](users/getting-started.md) gives the
published filenames and upgrade steps. Replace `VERSION` and `ARCH` with the
values from your download. Run in the package directory.

```sh
sha256sum -c suzaku_VERSION_ARCH.deb.sha256 &&
  sudo apt install ./suzaku_VERSION_ARCH.deb
```

After installation, follow [Register and activate](users/getting-started.md#register-and-activate)
from your desktop session. Existing package registrations can skip directly to
[opening the panel](users/getting-started.md#open-the-panel).

Installing the `.deb` adds an application-menu entry. It does not register an input source,
start a user service, enable autostart or switch the active engine. Explicit registration
installs the user service and adds Suzaku while preserving the active input method.
The packaged service uses `/usr/lib/suzaku/linux_ime_host` directly so upgrades do not
leave a copied stale host. Before upgrading, finish or cancel composition and choose the
tray's full Quit action; reopen the panel after updating.

`linux-register` requires an explicit action. A bare command shows help; extra arguments
are rejected, with no implicit `--dry-run` option. Registration rejects root/sudo, invalid
HOME, missing hosts and unavailable user-service managers. It also rejects reinstall or
unregister while Suzaku is active: release back to the original engine first. Initial
registration enables host autostart; repeat registration preserves the existing preference.
Masked or symlink-provided user services are not overwritten or unmasked.

Host installation uses exclusive temporary files and atomic replacement. Generated launch
arguments support spaces, Chinese, quotes, `$` and `%` in user paths. Services execute an
absolute path through `/usr/bin/env --` without a shell, accounting for
[systemd executable-path parsing](https://github.com/systemd/systemd/blob/v255/src/core/load-fragment.c)
and the separate GLib parser used by IBus. A service-file marker lets a repeat install
finish an interrupted initial reload/enable; completed or unmarked old services retain
their preferences rather than having a half-install state guessed.

`status`, `verify` and its alias `diag` are read-only. Desktop/GNOME queries have a
2-second timeout; service operations have 10 seconds. Restoring the original engine
shares one 2-second query/switch/readback budget. Only the explicit IBus
`org.freedesktop.DBus.Error.Failed: No global engine.` reply is treated as an empty engine;
permissions, connection errors and ambiguous diagnostics fail. Diagnostic stderr is bounded
separately from stdout within a shared 64 KiB output cap. See the
[registration audit](bug-audit-packaging-2026-09-13.md) and [0.8.1 recovery fix](releases/0.8.1.md).

The system launcher points directly to packaged programs. If an old installation created
`~/.local/bin` links or user desktop entries, inspect them separately: the package manager
does not remove them. The absolute `/usr/bin/...` commands select the `.deb` installation.

### Run an extracted tar package

Use your archive's version and target below. Run in a fresh directory
containing only the archive and its matching checksum.

```sh
sha256sum -c suzaku-VERSION-TARGET.tar.gz.sha256 &&
  tar -xzf suzaku-VERSION-TARGET.tar.gz &&
  cd suzaku-VERSION-TARGET &&
  sha256sum --quiet -c SHA256SUMS &&
  ./bin/panel
```

Stop if either check fails. For IBus, run `./bin/suzaku_tool linux-register install`
separately from the verified directory as your desktop user. This copies the host
into your user libexec directory.

The tar needs no Cargo to run, but does not install menu entries or configure `PATH`.
Configure model services separately. Suzaku defaults to local LLaMA discovery and supports
other local models and explicitly authorized HTTPS cloud services; packages include no
models and do not download weights. See [model providers](model-providers.md).

### Understand panel and service lifetime

After one explicit registration, the panel manages the registered `suzaku-ibus.service`:

- Opening the panel starts the service in the background and waits for a real connection without switching engines.
- The tray's Activate action starts a stopped service before switching and reuses a running host.
- Release and restore returns to the original engine while leaving panel and service available.
- Full Quit, including the quit shortcut, confirms engine restoration, stops the managed host, then exits the panel.
- Hiding, closing to the tray or folding into a floating ball keeps the service running.

Startup, readiness and shutdown have deadlines and do not block the UI thread. Without
a tray extension, closing the only window performs full Quit. A restore/stop failure leaves
the interface visible with an error for retry. System-menu activation uses a safe original
engine actually observed during this run; if none exists, switch through the system menu
first rather than having Suzaku guess a default.

The controller manages only the current desktop user's registered Suzaku service. Custom
sockets, private D-Bus sessions and independently launched hosts remain their launcher's
responsibility. It does not install a missing registration, restart the IBus daemon or
change keyboard locks, layouts or existing autostart preferences. Normal Quit is distinct
from a crash or forced kill; check the service manager after abnormal termination.

Generated services disable the start-rate quota and retain a **2-second retry interval**
so temporary IBus loss does not permanently exhaust retries. Explicit stop cancels retries
and does not enable disabled autostart. Permanent configuration failures will still retry
until addressed. This policy is written only by explicit `linux-register install`, not by
building or replacing a binary. Finish input and release/quit before re-registering.

The managed panel can observe a replacement host on the same IBus and restore the most
recent observed engine only after the new host is ready and the global engine is truly
empty. A valid user/desktop selection wins. Full IBus disconnection clears recovery history;
Quit stops the observer. Host readiness does not prove that the engine or draft recovered,
and drafts are not replayed. See the [service audit](bug-audit-service-recovery-2026-09-24.md)
and [engine/password-probe audit](bug-audit-engine-recovery-2026-09-24.md).

## Locate and back up configuration

Existing user directories remain in place:

| Data | Default Linux location or lifetime |
| --- | --- |
| Input language and model settings | `~/.config/suzaku-ime/settings.json` |
| Panel appearance and controls | `~/.config/suzaku-panel/panel-settings.toml` |
| Configuration backups | `~/.local/share/suzaku/backups/` |
| Maintenance lock | `.suzaku-data.lock` beside the input-method settings |
| Input, candidates, voice/handwriting drafts | Memory only; excluded from backups |
| Candidate preferences | `~/.local/state/suzaku-ime/preferences-v1.json`; excluded from configuration backups |
| Built-in vocabulary | Embedded in binaries; always available as fallback |
| Optional packs | `~/.local/share/suzaku/lexicons/registry.json`; excluded from configuration backups |
| Model weights | Managed by the external Llama/Ollama service, not moved or cleaned by Suzaku |

Absolute `XDG_CONFIG_HOME` and `XDG_DATA_HOME` follow the
[XDG specification](https://specifications.freedesktop.org/basedir/latest/); empty or
relative values fall back to defaults. `SUZAKU_IME_CONFIG` can select the input-method
settings file. Candidate preferences use `XDG_STATE_HOME` and the isolation rules below.

The tray's Data management submenu backs up configuration and opens backup/configuration
directories in the background, showing results in the menu. Directory opening uses
[FileManager1](https://wiki.freedesktop.org/www/Specifications/file-manager-interface/).
Failure displays the path and error rather than restarting the file manager. Newly created
directories use 0700 and files use 0600; existing directory permissions are not changed.
Backups are unencrypted and can include service addresses and preferences.

```sh
suzaku-tool data status
suzaku-tool data backup
suzaku-tool data backup ./my-settings.json
suzaku-tool data validate ./my-settings.json
suzaku-tool data open backups
```

Tar users substitute `./bin/suzaku_tool`. Backups accept known settings fields only;
they do not scan directories or collect arbitrary files. Unknown input-method JSON fields
are not exported; unknown panel fields fail validation. Configurations allow **64 KiB**
and backups **256 KiB**. Backup/restore rejects special files and final-component symlinks
for backup or configuration paths. Missing settings can still be backed up; `null` means
that component uses defaults.

The assistant's separate `assistant.json` is **not included** in this IME/panel
backup format and is not modified by its restore operation. Manage it through
the Assistant window's save, reload and confirmed-clear controls; see
[assistant configuration](assistant.md#configure-and-save) for paths and privacy.

Runtime settings reads by the Linux host/model commands remain compatible with symlinks
to regular JSON. They open nonblocking and check the opened type, rejecting FIFOs,
directories and sockets. A reload error preserves in-memory configuration and the draft;
input continues without automatic retry or replacement of the problematic file.

Runtime maintenance locks cover each configuration-link alias and the final target's
directory for the process lifetime, including after a save replaces a link. Write locks
protect the same aliases. Cycles, unresolved target parents or unavailable locks reject
startup/writes. Stop Suzaku before manually changing links or parent targets, then restart;
these paths are not a runtime configuration switch. Backup/restore uses real paths and
does not follow final symlinks. See the [data and lock audit](bug-audit-data-2026-09-13.md).

<a id="候选偏好文件"></a>
## Manage candidate preferences

Linux/IBus restores and saves preferences by default from 0.8.8 onward. Earlier memory-only
learning cannot be recovered. The default is
`$XDG_STATE_HOME/suzaku-ime/preferences-v1.json`, falling back to
`$HOME/.local/state/suzaku-ime/preferences-v1.json` when the state directory is unset,
empty or relative. An explicitly absolute `SUZAKU_IME_CONFIG` instead selects
`candidate-preferences/preferences-v1.json` beside that configuration. Invalid isolation
paths report an error instead of falling back to personal state. Path changes do not
migrate or delete old files.

The file allows **2,048 entries and 512 KiB** and ranks existing local candidates without
a model. It contains stable fingerprints, decayed frequencies, timestamps and the fingerprint
key. The key is in the file: this is neither encrypted nor anonymous, and a reader can
guess common input. New directories/files use 0700/0600. Ownership/private-permission
checks reject unsafe directories/files, symlinks and hard links.

An exclusive lock and background atomic replacement keep disk work off the input thread.
Corruption, permissions and external-change conflicts are reported in the tray rather than
silently overwritten; memory learning remains available. Normal Quit gives saving a bounded
time. Forced termination, OOM or a stalled filesystem can lose recent preferences.

The tray shows count/status and offers refresh and Clear candidate preferences (memory and
local file). The CLI addresses the running host:

```sh
suzaku-tool preferences status
suzaku-tool preferences clear
```

Clear empties memory first and reports completion only after file deletion and parent-directory
synchronization succeed. Accepted does not mean complete. After a timeout/disconnection,
refresh the same host/task status rather than automatically sending another clear. Explicit
clear can reset corrupt data, but permission errors, external conflicts or another writer
can still fail. Failure or an unconfirmed response does not establish disk deletion. Old
queued saves cannot resurrect cleared entries; new confirmed selections can learn again.
Validated, bounded cleanup handles abandoned `.suzaku-preferences-PID-SEQUENCE.tmp` files
on later disk-mode startup or clear. This is not secure erasure and excludes external
backups/snapshots.

To avoid learning across restarts, set `SUZAKU_PREFERENCE_MODE=memory` in the **host startup
environment**, then restart the host. Setting it on an already running panel or status CLI
does not change the host. Memory mode neither reads/writes nor deletes the old file, and
Clear affects memory only. To delete persisted preferences, first confirm a completed clear
in default/`disk` mode. This is currently an environment choice, not a Settings switch.

Configuration backup/restore, `data status` and folder actions exclude preferences. Upgrades,
unregistration and uninstall retain them; Suzaku does not automatically migrate, back up or
clear them, although external backup software may copy them. See [privacy](privacy.md).

## Preview and apply a restore

```sh
# Preview both configuration changes without writing.
suzaku-tool data restore ./my-settings.json
# Finish input and fully Quit from the tray; also stop independently launched hosts normally.
# Apply only after the panel and hosts have stopped.
suzaku-tool data restore ./my-settings.json --apply
# Reopen the panel; managed startup also starts the host.
suzaku-panel
```

Applying a restore is Linux-only. Panel/host processes hold shared runtime locks; restore
requires an exclusive lock, preventing running or concurrently starting processes from
overwriting it. Old runtime endpoints also block restore. The tool does not stop services,
remove endpoints, take the active engine or force desktop programs to exit. After abnormal
termination, confirm the old process is gone, restart and quit normally, or log in again.

Restore validates first, stages old/new settings, creates `before-restore-*.json`, then
atomically replaces each configuration file. Ordinary I/O failures attempt rollback and
report the backup path. The two files are not a cross-file power-loss transaction; after
a crash, preview/restore the pre-restore backup. A `null` component explicitly deletes its
settings file to restore defaults; the preview shows this and other files are unaffected.
Corrupt/unreadable original settings block application to preserve the only copy.
Backups store secret environment-variable names, not secret values. Restore disables cloud
send authorization, which must be explicitly granted again.

<a id="离线词库包与制包-sdk"></a>
## Choose and manage offline packs

The [source catalog](../data/offline-packs/README.md) provides 25 optional collections:
8 English, 8 Simplified Chinese and 9 Japanese. In a tar package, its guide and JSON are
in `share/suzaku/offline-packs/`; `.deb` installs them in `/usr/share/suzaku/offline-packs/`.
Choose a language/topic there. The catalog can exceed the **16 installed-pack quota**;
disabled packs still occupy a slot, and nothing automatically evicts an old pack.

Packs are data-only plugins. They execute no third-party scripts, load no dynamic libraries,
access no model and download nothing. Management is through the CLI, with no Settings
import/enable list or runtime hot reload. Older binaries can have smaller bundled catalogs;
the source catalog does not prove a package has been rebuilt or published.

```sh
suzaku-tool pack catalog --language en --topic outdoors
suzaku-tool pack catalog --language en --topic outdoors --details
suzaku-tool pack export org.suzaku.en.outdoors ./en-outdoors.json
suzaku-tool pack inspect ./en-outdoors.json
suzaku-tool pack validate ./en-outdoors.json
suzaku-tool pack install ./en-outdoors.json
suzaku-tool pack list
suzaku-tool pack preview en "please bring your bino"
suzaku-tool pack disable org.suzaku.en.outdoors
suzaku-tool pack enable org.suzaku.en.outdoors
# Replace the same ID, keeping its position and enabled state; language cannot change.
suzaku-tool pack install ./en-outdoors.json --replace
suzaku-tool pack remove org.suzaku.en.outdoors
```

The `.deb` uses `suzaku-tool`; source/tar builds use `suzaku_tool`/`./bin/suzaku_tool`.
Run as the desktop user without sudo. `catalog` lists tool-bundled manifests; `--details`
adds `manifest` and `stats`, combinable with language/topic filters. `inspect FILE` reads
an uninstalled local JSON and returns `format_version`, `manifest`, `stats` and `validation`
without accessing the registry or writing/installing/uploading anything. Older tools can
use `validate`. `list` lists installed packs.

Statistics count declared layers, forms, word/sentence readings, next-word contexts/choices,
standalone sentences, continuation contexts/sentences and phrase contexts/endings without
deduplication. `indexing_units` is the existing conservative work budget, not unique words,
net additions or a quality score. Inspect/validate does not verify signatures, provenance,
licensing or compatibility with enabled packs; install/enable checks combination conflicts.

`export` does not overwrite and does not install. New packs are enabled by default; a
duplicate ID requires `--replace`. Versions use three nonnegative numeric components;
replacement is explicit, with no automatic upgrade, downgrade or network version check.
`list` and `preview` describe disk state for new processes. Finish/cancel the draft, fully
Quit and restart both panel and host to load changes. Restart independently launched hosts
through their launcher. The CLI does not stop services, and restarting only the panel
does not update a running host. Removed packs can be reinstalled from their original JSON.

The registry follows `XDG_DATA_HOME`. `SUZAKU_LEXICON_DIR` must be absolute; empty/relative
overrides fail. Host, panel and CLI must use the same path, including any custom systemd
environment. Changes use an independent write lock and single-file atomic replacement;
failure preserves the registry, without promising cross-file or power-loss transactions.
Startup isolates damaged individual records and logs them; an invalid whole JSON/format
falls back to built-in vocabulary. Management refuses to modify a corrupt registry: save a
copy and repair it explicitly. Packs/registry are outside `data backup` and survive uninstall;
retain original distribution JSON for recovery.

### Pack format and budgets

A UTF-8 JSON pack has `format_version: 1`, `manifest` and `lexicon`. The manifest requires
`id`, `version`, `name`, `description`, `language`, `topics`, `license` and `authors`.
The ID is a slug of at most 64 bytes, starting with a lowercase letter and containing only
lowercase letters, digits, dots and hyphens, ending in a letter or digit and containing
no `..`; it is not a path. Version components have
1–6 digits and no leading zeroes except `0`. Name/license allow 128 characters each,
description 512, authors 1–8 values of up to 80 characters, and topics 1–8 distinct slugs
of up to 32 bytes. Metadata rejects surrounding whitespace and control characters.
The manifest language must match `lexicon.language`: `en`, `zh-Hans` or `ja`.
Attribution and licensing are author declarations, not a trust or license audit.

`lexicon` uses the [built-in v1 resource format](development/lexicons.md):

- English uses `word_layers` with `id`, explicit letter/apostrophe `words`, `next_words: [[context, [choices]]]` and full `sentences`, plus optional `phrase_endings: [[context, [suffixes]]]`.
- Chinese uses `readings` with lowercase untoned Pinyin, ASCII-apostrophe syllable separators and `v` for ü. Each record has `text`, required `kind` (`word` or `sentence`) and optional `require_separators` defaulting to false.
- Japanese uses Hiragana readings and does not support the Chinese separator flag.
- Chinese/Japanese `continuations: [[context, [full sentences]]]` requires every sentence to begin with that context.

Extensions append rather than replace built-in vocabulary. Identical context values are
skipped; differing values fail with a request for a more specific context. The same
reading/text cannot conflict in kind or separator flag. Array order defines word/homophone
priority. Unknown fields, versions and decoder-incompatible fields fail explicitly.

| Object | Limit |
| --- | --- |
| One pack | 256 KiB, 8 layers, 1–2,048 indexing units |
| Enabled extensions per language | 4,096 indexing units |
| Installed packs | 16, including disabled packs |
| Registry | 4 MiB |
| Runtime aggregate per language | At most 192 layers: 64 source layers plus 16 packs of at most 8 layers |

Units conservatively count words, readings, contexts/continuations and English sentence
word projections; `validate` reports them. These budgets do not increase candidate windows,
mixed candidate counts or model budgets. Native GTK/IBus pack checks currently cover the
historical 14-pack subset; source/logic coverage of all 25 is not installation acceptance.

### Author packs with the SDK

The [SDK guide](../sdk/offline-packs/README.md) explains Python 3.10+ standard-library
authoring and the `PackBuilder` methods. Source tools are in `sdk/offline-packs/`; tar
packages use `share/suzaku/offline-pack-sdk/`, and `.deb` uses
`/usr/share/suzaku/offline-pack-sdk/`. Python is not bundled and is unnecessary for consuming
the JSON. Choose one command for your environment and a new output in a writable directory:

```sh
# Source checkout; the tool must already be built.
python3 sdk/offline-packs/example.py ./garden.json ./target/debug/suzaku_tool
# Extracted binary tar root.
python3 share/suzaku/offline-pack-sdk/example.py ./garden.json ./bin/suzaku_tool
# Installed .deb, from a writable working directory.
python3 /usr/share/suzaku/offline-pack-sdk/example.py ./garden.json /usr/bin/suzaku-tool
```

Pass the tool path explicitly; the SDK default is `suzaku_tool`, whereas `.deb` uses
`suzaku-tool`. It validates a private same-directory temporary file through `pack validate`,
then publishes atomically without overwriting. Missing/failed validators or timeouts do not
publish partial output. Parent directories must already exist. Creation does not install,
enable, sign or distribute a pack. Exclude personal history and unlicensed corpora.

<a id="原生候选分页与光标定位2026-10-03"></a>
## Understand native candidate paging and positioning

The native panel follows the IBus host's six-candidate page, preserving word/sentence
metadata and absolute candidate indices. Digits 1–6 adopt the corresponding page entry
without committing; adoption remains editable/undoable. Clicking commits. Page buttons,
wheel and application PageUp/PageDown share the host selection; pages do not wrap. Pending
acknowledgements prevent repeated paging, and a stale pointer release cannot select a
different candidate after the input changes.

The host supplies the public field's absolute caret rectangle. The panel prefers below,
flips above near the bottom and stays within the caret monitor's physical bounds. A short
last page keeps its side when it fits. Dragging temporarily pins position until caret
movement or a new input session. Position changes preserve draft version, candidates,
adoption/undo and display leases; Reset retains same-field coordinates, while focus,
deactivation and privacy boundaries clear them.

With no valid coordinates the panel keeps its position without reading the screen or
guessing another window. Some native Wayland clients send relative coordinates only to
the system candidate UI, so automatic following is not guaranteed. Monitor bounds do not
establish every dock/work-area or compositor behavior. Some GTK clients deduplicate an
unchanged relative caret after a top-level window move; follow waits for another reported
position. See [IBus GTK handling](https://github.com/ibus/ibus/blob/main/client/gtk2/ibusimcontext.c).

After drawing a public draft, the panel obtains a short display lease and hides IBus lookup
and auxiliary surfaces. A plain snapshot subscription does not take display ownership.
Hiding, folding, Settings/local editing, an unusable window or exit restores system
candidates; a crash falls back after the host's **1.2-second** lease timeout without a
new key. The handshake preserves draft/version/selection, application preedit and model
state. Update host and panel together.

The private `bash scripts/test-linux-apps.sh candidates` gate uses real GTK3/XTest events
to test cards, pages, clicks, adoption/undo, geometry and stale actions. Default and explicit
synchronous transport are separate checks. Calculation tests for negative coordinates,
physical scaling and extreme dimensions do not establish real multi-monitor or native
Wayland acceptance. Historical candidate and installation investigations remain in the
[complete Chinese migration reference](zh-CN/linux-packaging-data.md#原生候选分页与光标定位2026-10-03).

## Unregister and uninstall

To remove the input method, finish input and fully Quit the panel, then unregister from
each desktop user's session before removing the package:

```sh
suzaku-tool linux-register uninstall
sudo apt remove suzaku
```

Unregistration preserves configuration, backups, packs and candidate preferences. The
`.deb` owns no user-data directories, so `remove` and `purge` retain them too. Every user
who registered on a shared machine must unregister their own service. Tar users run
`./bin/suzaku_tool` before moving the extracted directory away. To forget preferences,
confirm a completed clear in default/`disk` mode before quitting and uninstalling.
There is no one-click deletion of all personal data, general cache cleaner, lexicon editor
or model-deletion command.

## Verify a package you built

Use a fresh task-owned output directory:

```sh
cargo test --locked --all-features -- --test-threads=1
suzaku_package_output=$(mktemp -d /tmp/suzaku-package-check.XXXXXX)
bash scripts/package-linux.sh --output "$suzaku_package_output"
bash scripts/test-linux-package.sh "$suzaku_package_output"
# Requires Docker; network access retrieves Ubuntu container dependencies.
bash scripts/test-linux-install.sh "$suzaku_package_output"
timeout --kill-after=3s 25s dbus-run-session -- env SUZAKU_DATA_QA=1 /usr/bin/python3 scripts/test-data-folders.py
```

Content checks pair each package with its checksum, inspect the extracted payload and
execute non-installing diagnostics. They require functional-network audit reports, verify
audit links in every compatibility copy, and compare the static documentation tree,
archives, navigation and relocated links. A checksum file without its package cannot pass.

Installation acceptance uses a clean Ubuntu 24.04 container: install without Recommends,
check libraries/fonts, upgrade from a synthetic older package, start the installed panel,
remove/purge and compare user settings/backups byte-for-byte. Synthetic upgrade coverage
does not establish all historical migrations. The container mounts no personal HOME,
session bus, GPU device or Docker socket and uses private X11/D-Bus. CLI isolation checks
cover registration, repeat installation, engine/autostart preservation, special paths and
dangerous-operation rejection. These checks do not install on the host or prove real
GNOME login/logout behavior through service-command substitutes.

Docker bridge is the default network. For a localhost-only proxy, explicitly select
`SUZAKU_PACKAGE_QA_NETWORK=host` and pass `http_proxy`/`https_proxy`; this changes the test
container network only. `SUZAKU_PACKAGE_QA_CACHE` can name an existing `.deb` download cache
mounted read-only to seed container downloads; APT still verifies packages. Each installation
run has a 15-minute limit and removes its test container afterward. Launchers follow the
[Desktop Entry specification](https://specifications.freedesktop.org/desktop-entry/latest/);
ELF dependency derivation follows [dpkg-shlibdeps](https://manpages.debian.org/bookworm/dpkg-dev/dpkg-shlibdeps.1.en.html).

See [build and test](development/testing.md) for the complete development workflow. Older
batch counts, local installation receipts and unresolved desktop-injection investigations
remain in the [complete Chinese migration reference](zh-CN/linux-packaging-data.md),
[installation audit](install-audit-0.8.6-2026-10-11.md) and [release records](releases/README.md).
Historical private-session results do not establish a new commit's CI, a physical-keyboard
trial, a native Wayland session or real-model quality.
