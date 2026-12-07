# Suzaku Map

English source · [简体中文参考](README.zh-CN.md)

A local-first input method for continuous writing, with word and sentence candidates,
optional language models, and a compact companion panel. Suzaku (朱雀) currently
focuses on Linux and IBus.

## Download

[0.11.0 Linux Alpha](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.11.0)
provides a Debian package, a binary tar archive, and matching SHA-256 files.
The package baseline is **Ubuntu 24.04 amd64, glibc 2.39, IBus,
X11 or GNOME/XWayland**. This is a prerelease, not a stable release.
Other native platforms and full native Wayland remain experimental.

Download the package and checksum from the same release, then verify before installing:

```sh
sha256sum -c suzaku_0.11.0_amd64.deb.sha256
sudo apt install ./suzaku_0.11.0_amd64.deb
```

Installation does not activate the input method or start a personal service.
Finish active composition and fully quit Suzaku before upgrading.
Follow [Getting started](docs/users/getting-started.md) for registration and first use.
[0.10.6](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.10.6)
is the direct rollback release;
[0.10.2](https://github.com/Team-silvortex/Suzaku-map/releases/tag/v0.10.2)
remains an older reference. Always use the selected version's matching assets.

## Write continuously

- Complete English words, compose Chinese Pinyin, or use basic Japanese Romaji/Kana fallback.
- Keep word and sentence candidates available together, with paging.
- Adopt a candidate and continue editing; submit only through an explicit action.
- Use authored local vocabulary without a model, or opt into a separate local/cloud provider.
- Choose a floating panel, bottom layout, tray controls and configurable shortcuts.
- Extend language and topic data with optional offline packs and a small authoring SDK.
- Configure an independent assistant model for conversation and reviewable, one-operation Suzaku proposals.

In an ordinary active draft, **1–6** adopt a candidate without submitting;
**Alt+0–9 / numeric keypad** enter literal digits.
Space and punctuation continue the draft; Enter or an unmodified candidate click submits it.
**Ctrl+Shift+Space** switches English ↔ Chinese while preserving the draft.
See [input behavior](docs/ibus-candidates.md) and [shortcuts](docs/shortcuts.md)
for selection, privacy-field and focus boundaries.

## Models and privacy

Model suggestions are opt-in. Discovery checks already-running local services;
Suzaku does not install or start a model server. Cloud suggestions require explicit consent.
Linux candidate preferences persist locally by default and can be cleared from the tray.
They are sensitive learned data, not anonymized input.

Read [model configuration](docs/model-providers.md), [privacy](docs/privacy.md)
and [limitations](docs/known-limitations.md) before enabling a provider.

## Documentation

English is the maintained source language. Chinese references have a separate entry;
historical records retain their original language and verification scope.

- [Documentation](docs/README.md) — choose a guide by task
- [User guide](docs/users/README.md) — installation, input, shortcuts, models and settings
- [Developer handbook](docs/development/README.md) — architecture, testing and data contracts
- [Integrations](docs/development/README.md#integrations) — model providers, Silvortex and LeseLang
- [Functional network](docs/functional-network.md) — implementation ownership and maturity evidence
- [Releases](docs/releases/README.md) — source versions, downloads and publication receipts

The separately configured [Assistant](docs/assistant.md), included in 0.11.0,
keeps dialogue in memory and requires explicit one-time
grants for application operations; it is not unrestricted desktop automation.

## Build and contribute

```sh
cargo build --locked --all-features --bin panel --bin linux_ime_host --bin linux_ime_probe --bin suzaku_tool
cargo test --locked --all-features -- --test-threads=1
```

See [development setup](DEVELOPMENT.md), [testing](docs/development/testing.md)
and [contributing](CONTRIBUTING.md). Keep batch logs in [history](docs/history/README.md),
not in current guides; follow the [documentation policy](docs/development/documentation.md).

MIT licensed; see [LICENSE](LICENSE). Dependency notices ship with packages.
External model weights have their own licenses. Report vulnerabilities through the
[security policy](SECURITY.md).
