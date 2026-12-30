# LeseLang 0.5.2 on Linux

On 30 December 2026 we checked LeseLang 0.5.2 against 0.5.1 in the
Suzaku Map 0.12.5 development tree based on
[`da2a849`](https://github.com/Team-silvortex/Suzaku-map/commit/da2a8499f69a5ac2667fb108b7ff6ef5df6cb26a).
Suzaku still uses the scalar v4 protocol. A script that already selects a
trusted worker can switch by changing its explicit `--worker` path.
See the [build and run instructions](../../development/leselang-integration.md#build-and-run).

## What changed in a typing session

In a temporary Chinese draft, the example chose **你好** for `nihao`.
The [undo example](../../../examples/leselang/undo-adoption.lese) moved
to another candidate, adopted it and recovered the original spelling.
The [keyboard example](../../../examples/leselang/keyboard.lese) proposed
a right-hand layout, Baihu by day and Xuanwu at night. The preview ended
at revision 2, with `device_attached=false` and `persisted=false`.
No personal text, phone or model service took part.

All ten examples ran with both workers on each of two Linux CLI builds.
Five ran with three sets of inputs (`hel`, `nihao` and `nihongo`). The
other five ran once per pair. That gives 20 scenarios per pair. The
ordinary result bytes matched across all four combinations. This
comparison excludes optional timing data.

The first comparison also expected the two CLI builds to return identical
`coverage` output. That failed. This command describes the application
without starting a worker. Only `assistant_ui` and
`native_assistant_attachment` differed. We checked both flags explicitly
(false for the headless CLI and true for the desktop build), compared the
remaining fields and repeated the whole comparison.

## Distinguishing the builds

The [0.5.2 registration](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/project/version.json)
names [the preceding commit](https://github.com/Team-silvortex/leselang/blob/18e6d83c0eacebb96969839f1cd5e781ce6d22a5/hosts/registered/Cargo.toml)
as source. Its own registration still says 0.5.1. The
[worker manifest](../../../scripts/leselang-worker.json) records both
commits and the two lockfile digests. Rust 1.98.0 built the worker
and schema from the exported source with the locked offline profile.
Repeating the build with the headless CLI reproduced the worker and left
the existing executable and receipt in place. Suzaku's Cargo.lock did not
change.

| Artifact | Local x86_64 SHA-256 |
| --- | --- |
| [0.5.1 worker](leselang-051.md) | `ae80e121639d76947c45a80648b2b0a287683ad4de852431200b379f2239b624` |
| 0.5.2 worker | `7757adc3a689c3e2aedf455aae9321cd6723ee36d4e798f33b2ab178dab7cf42` |
| Scalar discovery, both workers | `be1067a9116e95bdabe5c2fdb66c3b949dac936508f2aee19b65f808079816c3` |
| Headless CLI | `8d59dbd99b9d0daf9a7865f22cfe2e778bc395b8cde697c0bd9bee6c5cb11ebc` |
| Desktop CLI | `294e70df02714c01e917856a72e0f05d0cf29cf6e9ce2b117e6ca69946fb88a5` |

Both executables identified themselves with `--version`. The identical
discovery bytes and identical `worker-check` reports establish compatibility
for the exercised operations. They cannot identify which version ran.

We pointed the setup example at a missing checkout with a working 0.5.2
executable already in place. Both `sh` and Bash reported a preparation
error, continued to the previous executable and returned success. The
revised command chain stopped at preparation with exit status 1 and
empty standard output in both shells. We supplied the path of the tested
desktop CLI in this comparison.

## Checks and boundaries

- The original 64 [integration cases](../../../scripts/test-leselang-integration.py)
  passed on 0.5.1. The new missing-label case also passed there, but the
  first expanded run exited with an error because the suite required
  exactly 64 cases. We verified the original names and added one to
  the required total. Fresh complete runs passed 65/65 on both workers
  with the desktop CLI. The headless CLI also passed 65/65 with 0.5.2.
  For the 0.5.1 comparison we ran the expanded suite while the
  [0.5.1 manifest](https://github.com/Team-silvortex/Suzaku-map/blob/da2a8499f69a5ac2667fb108b7ff6ef5df6cb26a/scripts/leselang-worker.json)
  was still beside it. The suite checks the worker version against
  that file. Changing only the executable path cannot reproduce this
  comparison after updating the manifest.
  We then ran just the compatibility and version checks with the new
  manifest on both CLI builds. Worker 0.5.1 passed the compatibility
  check and failed the version check on both, as expected. Worker
  0.5.2 passed both checks on both builds.
- Omitting `text:` in a request to append **明天见** produced
  `leselang_worker_rejected` with diagnostics omitted, v1 or v2. The
  error did not echo the text. No draft appeared on standard output.
  A separate valid request appended the phrase once at revision 1.
  An error alone cannot tell a caller whether an edit reached a host.
  The [new detailed syntax hint](https://github.com/Team-silvortex/leselang/blob/a39eaab423245a55cec7c47c9a933754d54819f8/docs/versioning.md#upgrade-from-051-to-052)
  is available to in-process GUI v3 callers.
- The [upstream schema check](../../../scripts/prepare-leselang.py)
  validated 21 task descriptions across four targets. Generated scripts
  and fixed reads agreed on values and effect counts for ten draft,
  two settings and one keyboard task. The eight native tasks were
  discovery only. All ten upstream nesting fixtures passed.
- The Linux build without default features passed 1,139 Rust tests with
  three ignored, including 25 controlled worker tests. The macOS target
  in that command ran zero cases on Linux. Independently, nine groups
  passed with a [private IBus engine](../../../scripts/test-leselang-native.py)
  and synthetic editors. They check native receipts without committing
  text. They do not run Lese scripts against a desktop session.

The change does not add operations, enable native scripts, install an
Android worker or publish a package.
