# LeseLang 0.3.7 and continuing from a highlighted candidate

Checked on 2026-12-12 in the Suzaku Map working tree based on
`1dbfcc6635d05c8d4344e7556ec691601c9f0415` (0.11.3, build 62).
See the [integration guide](../../development/leselang-integration.md)
and [Assistant quick actions](../../assistant.md#quick-actions).

## Worker identity and compatibility

The [upstream 0.3.7 registration](https://github.com/Team-silvortex/leselang/blob/44935320c39014c1539dbe724053b4e7dcb72a0d/project/version.json)
specifies [source revision 14b6ff2](https://github.com/Team-silvortex/leselang/tree/14b6ff25f3d7e17f66d82c6cc6b9c324f09cc94d).
The build used a clean detached checkout of that revision, Rust 1.98.0,
the upstream lockfile and the registered host's lean profile. The local worker
reported `leselang-agent-worker 0.3.7`. Its SHA-256 was
`46a1c84d18caf24e2345eea7dcaae7ada24b802a7ab9987cb9f93db5717281b1`.
This digest identifies the executable used here. Other builds can differ.

Suzaku still selects the scalar `lese.operations` profile explicitly over
worker v4. Discovery reported both optional v1 features. The session sends no
diagnostic or profiling request. Older v4 fixtures with neither announcement
continue to work. Each target has its own 32-entry limit.

| Catalog | Operations | Free entries |
| --- | ---: | ---: |
| Isolated draft | 26 | 6 |
| Native bridge | 28 | 4 |
| Settings preview | 5 | 27 |

The two draft targets share 23 operations. The registry contains 36 distinct
operations, of which 32 can be proposed in Assistant. This count measures
proposal coverage within the registry. It says nothing about application-wide
automation or model accuracy.

## Evidence for R08 through R11

- **R08**. The Candidates shortcut prepares `/adopt` without sending an
  unsent message. The owner supplies the revision at approval. A proposal
  carrying its own index or revision is rejected. The numbered `/adopt N`
  command still selects by one-based position.
- **R09**. A controlled native session changed the highlight from position 5
  to 6 using zero-based indices. An old revision opened no connection. The
  current revision sent one absolute `D6` adoption. A separate receipt test
  rejected text from the wrong row. The first fixture could not bind its
  private socket in the restricted environment. All four adoption tests passed
  with a private socket available. Seven private IBus groups separately
  exercised the real host protocol, including adoption, undo and no commit.
- **R10**. All 50 previous interoperability tests passed on 0.3.7 before
  adding the operation. The updated suite passed 52 tests, including the
  worker version and [example](../../../examples/leselang/adopt-selected.lese)
  on English, Chinese and Japanese input. The expected result comes from
  an independent candidate list for each draft.
- **R11**. The official worker and controlled fixtures exercised capacity,
  optional feature flags, invalid descriptors and output filtering. The
  check leaves worker origin unverified and grants no access.

## Regression scope

The all-feature Rust run covered the library, panel, tool, worker fixtures,
model setup, auxiliary and surface recovery, and prediction protocol.
Across those eight targets, 1,502 tests passed and 32 were explicitly ignored.
The separate build without default features covered the library, tool, macOS
host and worker fixtures. It passed 986 tests with two ignored. Both runs had
zero failures or filtered tests. These sets overlap. Strict Clippy passed on
all targets with all features and on the library, tool and worker fixtures
without default features.

The first Xvfb UI run stopped in the report window after Vulkan returned
`Device(Lost)` during device creation. A full run using Mesa llvmpipe passed
all 26 checks, including the report and assistant windows. A separate full run
with the original adapter selection also passed all 26. Its font test reported
the NVIDIA GeForce RTX 4050 Laptop GPU. The first device loss remains
unexplained. The original assertions and deadlines were retained.

The worker ran on isolated drafts. Private UI events, native bridge fixtures
and the IBus protocol tests exercise separate boundaries. No personal input
session, live model, public release or end-to-end desktop automation was tested.
