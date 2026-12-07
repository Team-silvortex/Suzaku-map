# Independent assistant task contract

Recorded 2026-12-07 on base `4d6ea2fa4b793f65e801eadca7b294ea405126b7`,
retaining the preceding uncommitted architecture/disk work. This increment
implements a provider-neutral assistant foundation with its own configuration,
RAM conversation and untrusted operation proposals. It does not connect a model
to the current assistant window.

## Connection identity and separate task policy

The [shared connection](../../../src/model/connection.rs) contains only scope,
protocol, endpoint, model ID and credential-variable reference. Conversion from
the existing prediction configuration copies no system prompt, consent or
sampling/deadline budget. The old provider's configuration validation delegates
to the same pure rules with unchanged errors and precedence; its identity and
generation tests keep their existing expectations. Neither conversion nor
validation reads credential values or performs network/discovery operations.

[Assistant configuration](../../../src/assistant/config.rs) defaults to disabled,
no connection and no cloud consent. It has independent timeout, token and
sampling settings, with a 30-second/1024-token default. Strict versioned JSON is
bounded at 16 KiB and rejects duplicate/unknown fields, wrong types, invalid
connections and raw-key fields. Changing connection identity revokes previous
assistant consent, including when a cloned cloud configuration becomes local.
Invalid configuration changes preserve the previous state.

The new [offline CLI](../../../src/bin/suzaku_tool/assistant.rs) offers
`assistant template` and `assistant check FILE`. The former reads no files; the
latter reads only an explicitly selected bounded UTF-8 regular file. Linux
fixtures reject final symlinks and FIFOs without waiting. Successful output
reports syntax/configuration flags, `gui_connected=false` and zero model requests,
not endpoint details, authorization, provider availability or applied settings.
Failures do not echo paths, configuration contents or credential references.
No default assistant file, settings migration, keyring access or save is added.

## Provider and owner boundaries

The [task API](../../../src/assistant.rs) is separate from `PredictionProvider`.
`AssistantSession::begin` creates one owned task from explicitly supplied text
and this session's accepted RAM history. `AssistantTask::run` invokes one
explicit provider; `finish` accepts only a matching completion. The task is
single-use, and opaque per-task leases distinguish sessions even when recipient
identity and numerical request IDs match. No input draft, candidate context,
surrounding application text or account state is imported automatically.

Tasks are synchronous adapter calls for a future dedicated background owner,
not a new scheduling worker. No production `AssistantProvider` or model HTTP
adapter is connected. The original absolute deadline includes queue delay;
pre-provider, post-provider and final acceptance checks reject cancellation or
expiry. Clear/drop, configuration changes and consent revocation invalidate old
work. Foreign/replayed/late completions cannot clear a newer pending task.
There is no automatic retry. The contract cannot forcibly stop noncooperative
provider code or establish that cancellation prevented execution or billing.

Requests permit 16 messages and 16 KiB of text. User messages are limited to
1024 Unicode scalars/4096 bytes; replies to 2000 scalars/8192 bytes. Accepted
history fits the request plus one reply, at most 24 KiB. The next request trims
complete old turns rather than splitting messages. Reply-sized assistant turns
remain valid follow-up context; invalid requests/responses do not change
accepted history.

An `AssistantProposal` contains a registered native read/edit operation and its
data arguments only. It has no grant, host, context or revision field. Static
validation checks exact fields, canonical integer strings and draft-text
budgets; it neither confirms target-specific availability nor runs anything.
The future UI owner still needs target checks, explicit authority, revision
injection and the existing native execution/receipt path. The current
slash-command UI and Lese declarations are unchanged, with
`assistant_model=false` and `native_cli_scripts=false`.

Silvortex's candidate/translation permission gates do not authorize an assistant
gateway request. Provider transport, service-side assistant permissions,
background scheduling, configuration selectors, natural-language GUI routing
and proposal adoption remain subsequent integration work. Current instructions
belong to the [English architecture guide](../../development/architecture.md#assistant-conversation-and-model-configuration).

## Verification

The first focused run passed all 37 assistant configuration/session tests and
all eight CLI tests, with 862 and 43 unrelated tests filtered respectively.
These are 16 configuration, 21 conversation/proposal and eight CLI tests; four
additional shared-connection tests run in the complete library selection below.
The providers are synthetic in-process fixtures, not real language models.

The complete selected-target all-feature run exited 0 in 100.778 seconds using
Rust 1.95.0, locked offline dependencies, at most two build jobs and serial tests:

| Target | Passed | Failed | Explicitly ignored | Filtered |
| --- | --- | --- | --- | --- |
| Library | 897 | 0 | 2 | 0 |
| Panel | 375 | 0 | 29 | 0 |
| CLI | 51 | 0 | 0 | 0 |
| Controlled Lese worker fixtures | 9 | 0 | 0 | 0 |

The total is 1,332 passes and 31 existing explicit ignores in four selected
targets, not a whole-project regression. The 49 new tests are included once;
focused runs are not added to this total. Strict all-target/all-feature Clippy
with warnings denied exited 0 in 43.103 seconds.

The separate GPU-free selection used `--no-default-features` and exited 0 in
73.339 seconds: library 844 passed/two ignored, CLI 51 passed, controlled worker
fixtures nine passed, all with zero failures and zero filtering. Its 904 passes
and two existing ignores are a separate configuration, not additional unique
tests. Strict no-default-feature/all-target Clippy exited 0 in 26.613 seconds.
Both configurations built successfully; the final all-feature desktop build
restored the four development binaries without installing or starting them.

The pinned official Lese worker integration suite passed all 44 checks with
each CLI build (8.105 and 7.986 seconds). The worker is upstream commit
`1122a926b1aa80973dc526dc17180d39ff1fa577`, with SHA-256
`ae7d95973736569e539d85df15456c474008c7da6d3bf0668080dfd4b2c2365f`.
These are evaluator interoperability checks, not model or native GUI acceptance.

The functional tensor adds only F71 and its `assistant_tasks` association, with
`[I,T,V,O]=[1,2,null,1]`. An initial validation correctly rejected the new O1
association without a delivery-contract citation. The correction adds the
documented public API/offline CLI contract; no validator or maturity rule is
weakened. The earlier 222 evidence entries and 80 maturity vectors/limitations
are preserved, alongside two new evidence entries and this one low-maturity
association. No existing feature is promoted to model-backed assistant support.

The 52 documentation, 21 package-documentation and 34 tensor-validator tests
passed separately. Current documentation checks resolved 492 local links,
581 moved-page backlinks and 1224 language-page links; all 300 packaged audit
links resolved. Formatting and whitespace checks passed. A read-only CLI smoke
confirmed disabled template/help, an explicit synthetic configuration check,
zero model requests, unchanged `assistant_model=false`/`native_cli_scripts=false`
and the 28/25/25 operation catalogs. Cargo metadata and lockfile are unchanged.
The tensor's current registered-source digest is
`2991b0cd7312a02052bedbd38f8d4cb61e5f61d7118ca9bfd425dd48db7550a1`;
the digest is not a whole-worktree or release artifact checksum.

Receipts are under `/tmp/suzaku-assistant-contract.0IUzK2/` and may disappear.
The earlier architecture/disk record and its failed temporary audit check are
preserved separately. No GUI/native-input acceptance from an earlier record is
promoted to this API change. No real model, credential, account, personal input
service, installed package, dependency, version metadata, commit, push, release
or recurring task is changed.
