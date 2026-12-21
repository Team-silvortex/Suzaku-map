# Preparing Suzaku Map 0.12.0

The [0.12.0 release notes](../../releases/0.12.0.md) describe build 69.
The source baseline on 2026-12-21 was
`e010a78a0c5e6b840fe8142beaf10e5de6fdf1af` (0.11.9, build 68).
The last published Linux Alpha at preparation time was
[0.11.0](../../releases/0.11.0.md).

## Before the version change

| Study | Scope |
| --- | --- |
| [Long sentences](long-completion-0.11.9.md) | Six synthetic live requests on two development builds. Offline replays checked both endings, undo and exact insertion in three languages. |
| [LeseLang 0.5.0](leselang-050.md) | Registered worker source, scalar discovery, task projection and compiler diagnostics. |
| [Assistant handoff](assistant-window-handoff.md) | Real applications with synthetic input. The study covers 144 field cases, 270 rapid round trips, six controlled model timings and the cost of separating presentation from input. |

The timing measurements apply to those development builds. Five successive
English backspaces took slightly longer with the separate XCB connection.
The tests do not measure physical display latency or establish a general
improvement in model speed or quality.

## Checks on the first versioned tree

The Cargo manifest, root lockfile package, Android application and both
macOS bundles agree on 0.12.0. The Android version code and both macOS
bundle builds are 69. Only those eight values changed in the five files
during the version step. The CLI printed `suzaku-map 0.12.0`.

The locked all-feature Rust suite passed 3,888 tests in 200 result groups
including doctests. There were 42 explicitly ignored tests, no failures
and no filtered tests. A separate run with default features disabled
covered the library, CLI, macOS host target and LeseLang worker integration
on Linux. It passed 1,094 tests with two ignored. The suites overlap.
After rebuilding with all features, the four development binaries matched
the copies used for desktop checks byte for byte.

The same registered LeseLang worker passed 61 integration checks. Nine
private IBus protocol groups passed separately. These suites used synthetic
input and did not call a cloud model.

The two CLI discovery views agreed on IDs, summaries and steps for all
20 read tasks. The task catalog also declares the read grant, effect and
result type. Invoking `preview_candidates` with `nihao` returned `你好`
first. Invoking `read_completion_mode` on a fresh settings preview returned
`standard`. Neither operation needed a live desktop session.

### Linux input

The following checks used the build 69 development binaries on Ubuntu
26.04.1. They ran in private sessions with synthetic documents. The Linux
download has a separate Ubuntu 24.04 acceptance job.

| Check | Result |
| --- | --- |
| Isolated UI | All 26 checks passed. The separate focused runs passed four settings, three tool and two data checks. |
| IBus | Core, recovery, custom shortcuts, offline packs, inline preedit and slow settings I/O passed. Both the default and inline runs covered 53 simulated HTTP 503 responses and 53 timeouts each. |
| GTK3 and candidates | In each IBus mode, 24 GTK3 workflows and 30 candidate paging and caret workflows passed. |
| Independent panel and Assistant | JWM on Xvfb and headless Mutter with Xwayland both passed in the default and synchronous modes. These include the first Tab or number press after a rapid F6 return and the saved GTK text. |
| Slow replies | Both modes passed the panel and GTK3 loopback tests. Each language selected a long sentence, undid it and committed the alternative once. The independent panel reused a single reply across repeated choices. |

The desktop checks used temporary JWM and Mutter packages verified against
the Ubuntu package index. A network-restricted first download could not
resolve the mirror. The normal networked download succeeded. Neither
window manager was installed into the personal desktop.

### Build and documentation

Strict all-target Clippy passed with all features and with default features
disabled. The GPU build also passed a separate all-target compile check.
The Android library passed strict Clippy in development and test profiles
for ARM64, ARMv7, x86 and x86-64 with API 29 and NDK 28.0.13004108.

The first Android Gradle attempts hit an unavailable cache lock and a
Java runtime without a compiler. With the project's JDK 17, all 22 Gradle
tasks ran offline with `--rerun-tasks`. All 68 JVM tests in 14 suites
passed and the merged debug manifest contained 0.12.0 and version code 69.
Gradle 9.5.1 reported Android build plugin deprecations for Gradle 10.
Android device behavior and the Windows and macOS runtimes remain untested
in this local pass.

Formatting, ShellCheck, the functional tensor, 408 Python tests and 300
audit links passed. An initial documentation command used `verify` in place
of `check` and stopped at argument parsing. Repeating the full set with
the supported command checked 264 static documents in the tar layout and
259 in the Debian layout. The five extra tar files are top-level guides.

The 372 locked dependencies and 370 registry checksums match 0.11.9.
The three built-in lexicons, 25 optional JSON packs, pack guides and SDK
are unchanged. Package verification must compare the shipped files with
the exact release commit.

## Registration fixture correction

The [first CI run](https://github.com/Team-silvortex/Suzaku-map/actions/runs/50734462955)
for `03d27d8285f02cb284406046059bddb9dfa52a14` failed in the
[Linux regression suite](https://github.com/Team-silvortex/Suzaku-map/actions/runs/50734462955/job/156555545621).
The registration CLI target passed 19 tests and failed
`engine_restoration_has_one_deadline_for_queries_switches_and_retries`.
The fixture reader at `tests/linux_registration_cli.rs:64` reported
`EOF while parsing a value` at line 1, column 0. Cargo exited with 101.
Six jobs succeeded. The [aggregate](https://github.com/Team-silvortex/Suzaku-map/actions/runs/50734462955/job/156565540305)
correctly rejected that run. No files from it were used for publication.

The simulated desktop command wrote its state directly to `desktop.json`.
If its deadline expired between truncation and the first write, the test
lost the last valid snapshot. A new regression limits the private Python
process to a zero-byte file. It checks that the write really failed with
`EFBIG` and that the previous state is still readable. The old fixture
reproduced the same EOF. A separate comparison covered ordinary writes,
the one-shot failure and the blocking branch. All three left an empty
file before the change.

The fixture now closes a temporary file in the same directory and replaces
the snapshot atomically. The three interrupted writes preserved the
previous bytes and a later successful command updated them. The two-second
restoration budget, independent four-second test deadline, original
assertions and application code are unchanged.

The initial local rerun passed the new test and the original restoration
test. Sandbox restrictions on socket options blocked `systemd-analyze`
in the separate special-path test. All 21 registration tests passed
together with a disposable home and simulated desktop commands when
systemd could verify the temporary unit.

## Corrected source

A fresh local run verified all 1,033 non-document inputs against
`b3cdd1eec03988772aaab3fbbb14071a406c2b1f`. The locked all-feature suite, including
doctests, passed 3,889 tests across 200 result groups in
1,180 seconds, with 42 explicitly ignored, zero failed and
zero filtered. Both the original deadline case and the interrupted-write
regression passed. Strict Clippy covered the updated integration target
with all features and with default features disabled. All 408 Python
checks, formatting and documentation checks passed again. Application
code and the CI workflow match the first versioned source.

## Publication

The [publication receipt](../../releases/0.12.0.md#publication-receipt-2026-12-21)
binds the eight jobs, accepted artifact, manifests and four public downloads
to [the release commit](https://github.com/Team-silvortex/Suzaku-map/commit/b3cdd1eec03988772aaab3fbbb14071a406c2b1f). The
[CI run](https://github.com/Team-silvortex/Suzaku-map/actions/runs/50738199319) checked that exact commit on `main`.
The download links in the repository changed only after public verification.

The initial GitHub CLI authorization returned HTTP 401. The repository's
existing organization authorization worked without changing global Git
or CLI settings. The push used the organization's canonical repository.

The first Actions ZIP request used the release asset media type. GitHub
returned HTTP 415 and a JSON error. The corrected request used the
Actions endpoint's JSON media type for the same artifact ID. The received
ZIP matched GitHub's reported size and SHA-256. The failed response
remained outside the accepted file set.

Package inspection used bounded reads of the tar archive and Debian
control and data streams. It checked member types, paths, ownership,
permissions, duplicates, the two expected command links and the absence
of install scripts. The manifest SHA-256 was
`f39e1ffe96f7e566912e1126a7d5c3157fea3ecf47131d7677c450ea13f202e7` for both
formats. All 373 package records, including Suzaku, matched the release
lockfile. The independent checks did not install or execute the downloaded
binaries.

The local compilation, private desktop and model replay results above
have their own scope. No new paid provider requests, personal installation
or change to the user's IBus configuration was part of publication.
