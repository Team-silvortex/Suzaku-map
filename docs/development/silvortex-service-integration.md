# Silvortex shared service integration requirements

English source · [简体中文参考](../zh-CN/development/silvortex-service-integration.md) · [Developer handbook](README.md)

Suzaku submits these requirements to Team Silvortex shared services. The maintainer for both sides is chiharu-kiryu. The first phase targets unified login, optional cloud candidates, and explicit translation while preserving local input during cloud failures. Lexicon distribution is P1; personal lexicons, preferences, drafts, and settings are outside cloud synchronization scope.

The requirements baseline is 2026-12-02. P0 describes acceptance targets, not features already available in an installed release. The [application interface](silvortex-service-interface.md) prepares local access gates. The [LAN handoff](silvortex-lan-handoff.md) records the registered public client, exact issuer and callback, task OpenAPI, HTTPS checks, and remaining real-login dependencies. Production input is not wired to these preview interfaces.

## 1 Application information

| Item | Value |
| --- | --- |
| Product | Suzaku Map, also named 朱雀输入法; proposed application identifier `suzaku-map`, final product registration identifier pending |
| Purpose | Local-first continuous writing with English completion, Chinese pinyin, basic Japanese romaji candidates, and explicit text translation |
| Repository | [Team-silvortex/Suzaku-map](https://github.com/Team-silvortex/Suzaku-map) |
| Requirements baseline | 0.10.6, build 56, Linux Alpha; later source versions appear in the [release index](../releases/README.md) and do not replace published artifacts |
| Current source | [0.12.4, build 73](../releases/0.12.4.md). See the [release index](../releases/README.md) for accepted Linux downloads. Platform login, inference acceptance and production input wiring require separate verification. |
| Initial integration baseline | `5b5d292`; preparation interfaces were added after it |
| Owner | Team Silvortex / chiharu-kiryu, application and platform maintainer; coordination channel pending |

Existing model entry points are [PredictionProvider](../../src/prediction/mod.rs) and the independent [TranslationProvider](../../src/languages/translation.rs). Local/cloud HTTP adapters and explicit cloud consent already exist. The platform preview adds identity and protocol helpers, but normal application paths have no platform account session, refresh tokens, team permission integration, or server quota integration.

## 2 Client components

| Component | Platform and responsibility | Login requirement |
| --- | --- | --- |
| Desktop panel and settings | P0 targets Ubuntu 24.04 amd64, glibc 2.39, X11 / GNOME XWayland; login, cloud consent, candidates, and translation UI | Local use requires no login; platform cloud capabilities do |
| Linux IBus host | Native input, drafts, offline candidates, and background prediction | Opens no browser and collects no password; future integration consumes the same user's valid cloud session |
| System browser | Platform authorization only; Suzaku is not a web application | Credentials are entered on the platform page and are not stored by Suzaku |
| `suzaku_tool` CLI | Local configuration, packs, backups, and diagnostics | Existing commands need no login; P0 adds no unattended or machine-account login |
| Rust library and offline pack SDK | Shared engine and Python offline pack builder; no separate cloud SDK product | Local calls need no login; no embedded application secret |
| Suzaku backend | No separate public backend or new Agent control service | Shared services provide identity and inference |

Existing Windows, macOS, and Android code or build entry points do not establish supported native runtime behavior. First-phase login, callbacks, and native input acceptance cover Linux only. Browser SPAs and headless cloud SDKs are outside scope.

## 3 First phase workflow

A Linux user can start Suzaku and use local lexicons without signing in. The intended settings flow lets the user choose Connect to Silvortex and authorize in the system browser. Returning from login displays session status without sending drafts. The user separately enables cloud candidates after reviewing their data scope. Offline candidates appear first for synthetic text in a public input field; platform results join asynchronously. Selection edits the draft, and explicit commit writes to the application. Cloud translation has separate consent and an explicit request; the user reviews and adopts its output. Signing out leaves local input usable. Timeout, rejected authorization, or quota failure preserves the draft without automatic resend or provider switching.

| Priority | Scope |
| --- | --- |
| P0 required | Native public-client login; expiry, revocation, logout, and re-login; separate candidate and translation consent; explicit gateway configuration; server admission and limits; bounded requests, error classification, and local fallback; account/target invalidation; redacted diagnostics |
| P1 later | Signed offline lexicon catalog/downloads; model capability catalog; usage display; optional secure session persistence and refresh; team workspace selection and permission changes; interactive CLI login |
| Outside current scope | Cloud sync of preferences, personal lexicons, settings, or drafts; input history, microphone, or screenshot collection; cloud handwriting/ASR; payments, shared plans, refunds, offline licensing; machine identities or admin controls; code execution or downloaded library plugins |

P0 must preserve independently configured local and cloud providers. Choosing Silvortex must not migrate existing configuration, reuse another provider's credentials, or make platform failure disable the input method.

## 4 Shared capabilities

Initial capacity planning assumes 10 invited users, five typing concurrently, up to two candidate processes per user, and short peaks of two requests per second per process: approximately 20 requests per second. These are test planning assumptions, not user statistics, implemented rate limits, or an SLA. Quotas, concurrency, and sustained capacity require agreement.

### Unified identity and sessions P0

The platform must provide native public-client registration, explicit issuer/authorization/token/verification endpoints, PKCE, audience validation, session expiry/revocation rules, and distinct cancellation, denial, and disabled-account errors. The current registration requests only `openid`, with no resource/audience authorization parameter or background refresh. Users enter credentials only on the platform login page.

Suzaku owns the external-browser transaction and callback validation, then establishes a local session only after identity verification. Consent remains separate from login. Session invalidation stops new tasks and clears old work. Cross-process session distribution needs a controlled owner; tokens must not enter candidate snapshots, settings JSON, logs, or backups.

Minimum identity is platform environment plus verified `iss` and `sub`, permissions, and expiry. Display name is optional; email, phone, avatar, and contacts are unnecessary. The platform owns account records, accessible to the user and authorized Suzaku session. Input data is not shared across accounts or applications.

Acceptance requires binding results to the original authorization transaction and rejecting expired sessions. Account changes do not inherit consent, callbacks, or results. Failures preserve local input. The invited trial assumes 10 users, login/logout on explicit action, a 900-second session TTL, interactive login at expiry, and no account-file uploads or per-key identity requests.

### Model gateway P0

Candidates and explicit translation are separate tasks: English/Chinese/Japanese word and phrase suggestions for ordinary drafts, and user-submitted translation across eight languages. The platform must provide explicit HTTPS targets, capability and parameter profiles, access-token verification, schemas, compatibility rules, and limit errors. Upstream model credentials remain on the platform. The agreed API uses structured task endpoints rather than generic messages or client-selected models.

Suzaku retains its two provider contracts, language policies, budgets, cancellation, and stale-result barriers. Offline candidates are available first. Platform output grants no keys, system commits, tool execution, or direct application writes. Candidate input is limited to language, current draft, local conversion, and short commit context from that focused session. Translation sends only explicit source text and language choices, without collecting surrounding application text.

Users control their content. The platform and disclosed model processors must process it only for that authorization, without cross-application profiling, training, or default plaintext logs. Output rights require the platform's disclosed model terms. Invalid, late, failed, revoked, or mismatched account/target results preserve local candidates or translation source. There is no automatic retry, provider fallback, or queued upload after an outage. Planning uses the 20 requests/second peak above and 0–10 translations per user per day, without persisted plaintext.

| Item | Retained application limit |
| --- | --- |
| Candidate request | Draft 256 Unicode scalars; current-session commit context 160; local conversion 416 |
| Candidate response | At most six candidates; at most 160 added scalars; up to 416 total only under exact prefix rules; never truncate the input draft |
| Scheduling | One replaceable pending request and one result per worker. The platform keeps a 120 ms pause. [Direct model timing](../model-providers.md#choose-how-long-to-wait) adds no platform task or permission. |
| Candidate deadline | The platform defaults to 1200 ms total and accepts 20–5000 ms. Requests omit the token parameter. |
| Translation | Input 1000 and output 2000 Unicode scalars; 30 seconds; explicit source language, no auto-detection request |
| HTTP bodies | Complete JSON request 16 KiB; response 128 KiB; excess is rejected |
| Languages | Candidates `en`, `zh-Hans`, `ja`; translation `en`, `zh-Hans`, `ja`, `ko`, `es`, `fr`, `de`, `pt`, subject to actual model capability |

### Cloud admission and diagnostics P0

The platform owns account/resource permissions, quotas and limits, stable error codes and HTTP mappings, bounded correlation IDs, optional wait hints, authoritative admission, and usage records. This does not require commercial billing pages. Network timeout does not establish that a request was never executed.

Suzaku must distinguish authentication, permission, quota, rate limit, timeout, and unavailability; stop disallowed cloud requests; and preserve local input. Arbitrary error text cannot become a candidate, and errors must not trigger per-key login prompts or billing guesses based on retries. The existing `HttpStatus` does not parse platform quota, wait headers, or usage; the adapter needs dedicated checks.

Diagnostic metadata is limited to account reference, task type, time, result, and correlation ID, accessible to the user and authorized platform operators without plaintext or tokens. Missing usage is unknown, not zero. Local caches cannot bypass logout or disabled accounts, and client gates cannot replace server authentication or quotas. Metadata follows real gateway requests, not each key; seven-day retention is a proposal requiring platform agreement.

### Offline lexicon catalog and signed downloads P1

The platform should expose language/topic discovery, publisher/visibility, immutable IDs and versions, compatibility, length/digest/signature, trusted keys and rotation/withdrawal status, and HTTPS downloads. Endpoints and signature format remain pending. Users explicitly install or enable data packs for offline use.

Suzaku must verify origin, length, digest, signature, schema, and merge conflicts, then load an enabled pack at the next process start. It executes no downloaded scripts, SDKs, or libraries. Public packs retain author and license obligations; private packs and uploads are outside scope. An author declaration is not identity verification. Downloads upload no drafts or preferences.

Tampered, incompatible, untrusted, and newly withdrawn packs must be rejected. Withdrawal must not delete personal data or silently replace existing packs; future disabling policy needs visible behavior and agreement. The repository contains 25 samples totaling 112849 B, individually 1162–8034 B. The current tool permits 256 KiB per pack. Downloads are explicit and on demand, without background catalog traversal or automatic updates.

## 5 Accounts and identity

Suzaku has device configuration, packs, and preference files, but no existing local product accounts to merge. First login must not claim, upload, or delete them. Any future synchronization requires a separate migration and ownership flow.

The chosen native public-client design uses OIDC/OAuth authorization code with PKCE S256 in the system browser, without an embedded login WebView or packaged client secret. Verified `iss` and `sub` identify the user, not email or display name. Relevant standards are [native application authorization](https://www.rfc-editor.org/rfc/rfc8252), [OAuth security guidance](https://www.rfc-editor.org/rfc/rfc9700), and [OIDC claim stability](https://openid.net/specs/openid-connect-core-1_0.html#ClaimStability).

Only cloud capabilities need login. P0 requests no team lists, role management, admin or machine identity. Team Silvortex owns the service; users need not implicitly become organization members. If the initial gateway requires a workspace, explicit workspace selection and server validation become P0 rather than silently choosing a team.

The initial session is short-lived and memory-only. Remembered login and background refresh are P1, with secure storage such as Linux Secret Service after access/refresh lifetimes and revocation semantics are confirmed. Existing provider environment credentials remain separate. Platform access tokens must not be used as ID tokens, GitHub credentials, or long-lived model keys. Changes to account, workspace, environment, audience, or gateway require a new binding, revoked consent, and cleared workers, context, and presented results.

## 6 Integration addresses

A native application has no web origin; this does not permit arbitrary CORS origins. Pending values below cannot be used for registration or deployment. Do not substitute wildcards, invented domains, or unimplemented custom URI schemes.

| Environment | App origin | Login callback | Logout callback | Issuer and gateway |
| --- | --- | --- | --- | --- |
| LAN integration | Not applicable | Registered and implemented: `http://127.0.0.1:43821/oidc/callback`; public client `svx_client_suzaku_map_desktop` | None; local session cleanup first, platform SSO logout pending | `https://id.silvortex.test:3443`; see the handoff |
| Other team environments | Not applicable | Pending; register each complete URI | Pending; register each complete URI | Pending |
| Production | Not applicable | Pending; register each complete URI | Pending; register each complete URI | Pending |

LAN deployment is not trusted loopback inference. Cloud transport still requires HTTPS, certificate verification, and no redirects. Integration must not disable verification or classify LAN HTTP as Local. The public CA has been checked, and the preview CLI accepts an explicit CA for its process; system trust and browser acceptance still require administrator setup.

The authorization callback listens briefly on IPv4 loopback only, unlike the gateway's HTTPS endpoint. The implemented receiver uses the exact registered host, port, and path above. Port conflict fails instead of choosing another port. Normal startup and read-only probes do not start a login receiver.

## 7 Commercial capabilities

The first phase has no paid features, plans, payments, shared subscriptions, refunds, or offline licenses. Model quotas govern resource admission; Suzaku promises no spendable balance.

Technical limits may separately count admitted candidate/translation requests and actual platform token usage. Quotas, windows, and settlement after cancellation or timeout require platform rules. Key count, adoption count, and successful client callbacks cannot estimate upstream charges. Missing usage is not zero. Future pricing requires new requirements rather than inferring a paid plan from test access.

## 8 Files and resources

P0 needs no uploads, personal cloud storage, or executable resources. Model calls send bounded JSON text, without input history, preferences, backups, voice, screenshots, or local weights. Public pack downloads are P1.

| Resource | Schema and version | Current application limits |
| --- | --- | --- |
| Offline pack | JSON `format_version=1`, manifest and lexicon; MAJOR.MINOR.PATCH without leading zeroes | 256 KiB; depth 8; 2048 index units per pack; 4096 extension units per language; 16 installed packs including disabled ones |
| Pack registry | JSON `format_version=1`, installed packs and enabled state | 4 MiB; local management, not a cloud catalog schema |
| Settings backup | `format=suzaku-settings`, `schema_version=1` | 256 KiB, local and unencrypted; excludes preferences, packs, drafts, models, and secret values; restore disables cloud consent |
| Candidate preferences | `format=suzaku-preferences`, schema 1 | 2048 entries / 512 KiB; 24-hour half-life; fingerprint key in the same file; sensitive, non-anonymous, no cloud sync |
| Pack SDK | Python 3.10+ standard-library builder with explicit validation | Not a cloud SDK; clients execute no downloaded SDK code |

Pack content is platform-independent, but initial client acceptance covers Linux amd64. The P1 catalog must declare format version, minimum app version, and languages, and reject content beyond local limits. Publisher/pack ID/version must identify immutable bytes. Existing validation does not verify signatures; implementation awaits agreed algorithms, key distribution/rotation, withdrawal, and compatibility rules. Storage/CDN downloads must not carry gateway authentication headers or log authorized download URLs.

## 9 Availability and data lifecycle

| Condition | Required behavior |
| --- | --- |
| Offline or platform failure | Local lexicons, configured local models, and drafts continue; cloud failure is visible; no queued uploads or automatic resend |
| Logout or application exit | Stop new requests for that session, revoke consent, discard old results, and clear credentials; keep local lexicons/preferences |
| Expiry or disabled account | Server rejects access; client falls back locally with a clear state and no repeated per-key browser launch |
| Exhausted quota | No initial subscription product; resource exhaustion stops cloud features while preserving local input and data |
| Cancellation or unknown execution | No promise of data recall, stopped billing, or non-execution; only explicit user retry can resend |
| Export and deletion | Retain local backup and explicit preference clearing; no cloud draft/preference copies exist. Platform account/usage export, deletion, and receipts require platform support and future application wiring |
| Retention and other applications | Proposed no plaintext storage or training and seven-day minimal diagnostics; backup/accounting retention and deletion deadlines need agreement. Other apps must not read Suzaku input, preferences, or private configuration |

Cooperative candidate cancellation cannot recall sent data. Translation has no network cancellation parameter; it can discard stale results and wait for bounded I/O to finish. Session gates check before dispatch and after return, while workers retain an independent revision check before presentation. Login and consent boundaries must clear pending, result, and display state for both tasks.

Login does not assign local data to a platform account. Account deletion and local data deletion are separate actions. Preference clearing must wait for actual completion, not asynchronous acceptance. New cloud storage or cross-application sharing requires separate consent.

## 10 Integration acceptance

The [Linux Alpha](../releases/README.md#downloads) provides the local-input baseline. Source builds provide synthetic interface tests and public samples `hel`, `nihao`, `nihongo`, and eight-language translation. The platform preview remains unselected by production panel and IBus providers; package publication does not establish real account/login/inference acceptance. Those checks require separately scoped integration work and synthetic text.

The platform must supply cases for successful, denied, and cancelled login; expiry/revocation; account changes; wrong audience or permissions; disabled accounts; and gateway success, timeout, disconnect, unauthenticated, forbidden, quota, rate limit, unavailable, oversized/malformed responses, late results, and duplicate requests. Refresh failure is tested when P1 refresh is enabled. Test credentials belong in controlled channels; documentation records purpose and role only.

P0 is complete only when all of these pass:

1. A real Linux system-browser login completes the exact callback round trip; invalid state/nonce/PKCE, cancellation, and replay are rejected.
2. No session or no task consent means no gateway call. Login alone enables neither candidate nor translation sending.
3. EN/ZH/JA candidates and explicit eight-language translation pass their separate protocols and budgets while preserving adoption and commit semantics.
4. Logout, expiry, revocation, and account/target changes stop new sends and prevent old results reaching new contexts, consistently across processes.
5. Platform failures and permission/quota errors preserve local input and source text without automatic retry or provider switching.
6. Logs, configuration, backups, candidate IPC, and diagnostics contain no passwords, tokens, client secrets, or private keys. Server tests establish admission and quotas; local gate tests cannot substitute for them.

Remaining dependencies are system-browser DNS/CA setup, a dedicated account and task permissions, application session/task wiring, revocation acceptance, platform model configuration, and data/log retention rules. chiharu-kiryu will schedule invited Linux integration when those dependencies are ready; no platform launch date is committed.
