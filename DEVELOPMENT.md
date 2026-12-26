# Developing Suzaku

English source · [简体中文参考](docs/zh-CN/DEVELOPMENT.md)

Start here to build from a checkout. Use the [developer handbook](docs/development/README.md)
to locate the component that owns an edit. The Linux panel, IBus host and Android keyboard
share Rust code and have separate tests for focus, delivery and settings.

## Find the right guide

| Task | Guide |
| --- | --- |
| Build, lint and run tests | [Testing](docs/development/testing.md) |
| Find the Rust suite for a change | [Integration test index](tests/README.md) |
| Build or test the Android keyboard | [Android development](android/development.md) |
| Trace input, prediction or panel state | [Architecture](docs/development/architecture.md) |
| Add vocabulary without changing the decoder | [Lexicon maintenance](docs/development/lexicons.md) |
| Author an optional language or topic pack | [Pack SDK](sdk/offline-packs/README.md) |
| Integrate application operations or shared services | [Integration index](docs/development/README.md#integrations) |
| Inspect functional coverage and evidence | [Functional network](docs/functional-network.md) |
| Build and validate Linux packages | [Packaging and data](docs/linux-packaging-data.md) |
| Change documentation | [Documentation policy](docs/development/documentation.md) |

## Build from the repository root

The checked-in CI configuration uses Rust 1.95.0 and the committed lockfile.
Use the [CI dependency list](.github/workflows/ci.yml) for Linux native build
requirements and the testing guide for complete commands.

```sh
cargo build --locked --all-features --bin panel --bin linux_ime_host --bin linux_ime_probe --bin suzaku_tool
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features -- --test-threads=1
```

Add `--offline` only when dependencies are cached; do not remove `--locked`
to work around missing downloads. Keep shared-state FFI tests single-threaded.
Limit compiler jobs and run builds serially on a memory-constrained desktop.

These commands do not register or activate a personal input method.
Use the testing guide's private sessions for native/UI checks. Real model requests,
personal installation and publication are separate, explicitly scoped workflows.

## Maintain clear boundaries

- Write current instructions in English. Link Chinese references rather than mixing
  translated prose into the source page.
- Keep behavior and contracts in the owning guide, changes in release notes, and
  dated failures or acceptance logs in history.
- Preserve source versions, exact failures and evidence scope; compilation,
  synthetic providers and isolated tests do not prove real-model or desktop quality.
- Update links, packaged documentation and evidence paths together when moving files.
  Do not rewrite published tags, packages or immutable historical source records.

See [contributing](CONTRIBUTING.md) and [security reporting](SECURITY.md).
The [pre-reorganization development record](docs/history/2026-10/pre-reorganization/development.md)
preserves earlier investigations; it is not the current build guide.
