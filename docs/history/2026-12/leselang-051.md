# LeseLang 0.5.1 worker comparison on Linux

On 2026-12-26 we tested the 0.5.1 candidate on the Suzaku 0.12.3 development
tree based on `e86b7bf4b7986e7532c371383406565eb0083e91`. The comparison
used the same headless CLI, synthetic text and example programs for both
workers. Each run checked its own registration and discovery digest.

## Build identity

| Input | Verified value |
| --- | --- |
| [Registration](https://github.com/Team-silvortex/leselang/blob/63c0223d32d64af430a1527d7ad850bbd96cd617/project/version.json) | `63c0223d32d64af430a1527d7ad850bbd96cd617` |
| [Designated source](https://github.com/Team-silvortex/leselang/blob/8452f423459db66140f47a055ff5073d23055693/hosts/registered/Cargo.toml) | `8452f423459db66140f47a055ff5073d23055693` |
| [Build inputs](../../../scripts/leselang-worker.json) | Rust 1.98.0, locked offline host and schema builds |
| Local x86_64 worker SHA-256 | `ae80e121639d76947c45a80648b2b0a287683ad4de852431200b379f2239b624` |
| Scalar discovery SHA-256 | `be1067a9116e95bdabe5c2fdb66c3b949dac936508f2aee19b65f808079816c3` |

The registration is the commit after the source. The source tree's own
version file still describes 0.5.0. The [offline builder](../../../scripts/prepare-leselang.py)
checks the registration and the two lockfiles separately. The executable
digest above identifies this local build.

## Results

- The [real worker suite](../../../scripts/test-leselang-integration.py)
  passed 64 of 64 cases on each version. The 0.5.0 run used its original
  pin from the base commit. The test driver and examples matched byte for byte.
  A full-feature CLI also passed all 64 cases with 0.5.1.
- The two executables returned identical bytes for `--describe`,
  `--describe-operations` and Suzaku's `worker-check`. Discovery granted
  no access and attached no native session. The scalar protocol remains v4.
- The 0.5.1 Rust schema verified 21 read tasks across four catalogs. For
  10 local, two settings and one keyboard task, generated code and invocation
  by ID agreed on results and effects. The eight native tasks were checked
  as descriptions only. All 10 upstream nesting cases passed.
- Running the [keyboard example](../../../examples/leselang/keyboard.lese)
  on both versions produced byte-identical reports for a right-hand layout,
  Baihu by day and Xuanwu at night. The isolated preview ended at revision
  2 with two proposals, `device_attached=false` and `persisted=false`.

The [upstream upgrade notes](https://github.com/Team-silvortex/leselang/blob/63c0223d32d64af430a1527d7ad850bbd96cd617/docs/versioning.md#upgrade-from-050-to-051)
call out task inputs and effects. Suzaku's [portable tasks](../../../src/leselang/interface.rs)
have no parameters and contain only fixed reads. The catalog exports each
operation's declared effect. Named `--arg` values belong to script execution.

## Host regressions

Both feature sets passed 127 library cases, 23 CLI cases and 25 controlled
worker tests. The first two attempts stopped at 16 local socket fixtures.
The initial temporary directory made their Unix socket paths too long.
With a shorter path, the restricted runner denied `bind`. The complete
runs used a short private temporary directory and a local runner with Unix
socket support. All assertions and deadlines stayed the same.

Another 113 tests covered assistant operations and Linux synchronization,
including the five [mobile adapter cases](../../../src/assistant/mobile.rs).
The [private IBus exercise](../../../scripts/test-leselang-native.py) passed
all nine groups for owned edits without committing text. It ran on an
isolated bus with synthetic peers, independently of the CLI worker.

The desktop Assistant filter passed 134 tests and reserved two for a
private display. Both ran in the [isolated Linux UI suite](../../../scripts/test-linux-ci.sh),
which passed 26 of 26 tests. The suite exercised single-use proposals,
late replies, numbered choices and Enter with a synthetic editor. These
are host checks. The desktop Assistant did not execute worker scripts.

The CLI still needs an explicitly selected worker. A keyboard preview does
not apply settings on a phone. Android reviews the requested changes
locally. These trials used no personal IBus session, model, microphone or
phone. See the [current setup](../../development/leselang-integration.md#prepare-the-051-worker)
and the [previous comparison](leselang-050.md).
