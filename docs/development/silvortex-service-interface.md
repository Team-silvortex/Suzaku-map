# Application interfaces for shared cloud services

English source · [简体中文参考](../zh-CN/development/silvortex-service-interface.md) · [Developer handbook](README.md)

[`shared_services`](../../src/shared_services.rs) provides an in-process session gate and two provider wrappers for Silvortex integration. The gate creates no account, verifies no OAuth/OIDC identity, reads no tokens, and performs no network or disk I/O. It is not connected to the existing panel or IBus host. A separate [platform preview](silvortex-lan-handoff.md) supplies identity helpers, task wire formats, bounded HTTPS, and read-only CLI diagnostics. The LAN public client is registered and bound, while a dedicated account, system trust, real login, and cloud input remain pending.

Installed application paths continue to use the existing local or independently configured cloud providers. The [integration requirements](silvortex-service-integration.md) define platform responsibilities, data scope, and pending decisions.

## Interface boundaries

```text
Platform identity adapter                 Platform task adapter
Verify identity and permissions;          Hold credentials; bounded HTTPS;
manage a short session                    map platform errors
               │                                      │
               ▼                                      ▼
      CloudAccessGate ── Session and consent ── SharedPredictionProvider
               │                               SharedTranslationProvider
               │                                      │
               └─ No account data or tokens            ├─ PredictionProvider v1
                                                       └─ TranslationProvider
```

Both adapters require real integration acceptance and explicit application wiring before cloud input is complete. `PredictionRequest` remains an internal contract, not the platform HTTP API. The preview independently encodes the task OpenAPI supplied on 2026-12-02. It uses the exact registered client ID and does not send the existing chat-model envelope to task endpoints.

## Sessions and separate consent

| API | Behavior |
| --- | --- |
| `CloudAccessGate::default()` | No session; both cloud capabilities disabled |
| `replace_verified_session(valid_until: Instant)` | Called after identity verification; creates a new process-local binding and clears both consents |
| `set_consent(&handle, CloudCapability, enabled)` | Changes one capability after explicit user action; UI actions for an old session cannot authorize a new one |
| `logout(&handle)` | Clears the current binding, including after expiry; an old binding cannot log out a newer account |
| `CloudCapability::Prediction` / `Translation` | Independent capabilities; login grants neither |
| `SharedSessionHandle` | Cloneable process-local handle with no identity strings, tokens, serialization, or persistent format |

The name `replace_verified_session` states a caller precondition; it does not prove authentication. An identity adapter must first validate the trusted issuer, audience, authorization transaction, and account/workspace validity, then conservatively derive a monotonic deadline from trusted expiry information. Unverified JSON, model output, or local settings cannot establish login. An already expired deadline is rejected without replacing the current binding. The initial design requires interactive login at expiry; replacing a binding is not a refresh API.

Each successful session replacement creates a new handle, even for the same account. Instance identity also separates gates. Old handles, handles from another instance, and logout followed by login cannot revive earlier consent or results. A real consent change updates that capability's lease. Setting the same value again does not invalidate in-flight work. Changing translation consent does not revoke authorized prediction, or vice versa.

Expired sessions reject requests and consent changes. A poisoned state lock closes access rather than restoring old permissions. Account disablement, refresh failure, and remote revocation notifications require the identity owner to log out and clear workers. This module does not poll a server or discover remote revocation of unexpired credentials.

## Existing task contracts

`SharedPredictionProvider::new(gate, handle, backend)` wraps an `Arc<dyn PredictionProvider>`; `SharedTranslationProvider::new` wraps an independent `Arc<dyn TranslationProvider>`. Each wrapper binds a fixed handle. Construction grants no permission. A platform adapter factory must bind the backend to the same account, environment, audience, and target, without retaining another account's credentials or silently changing recipients through environment variables.

Calls follow: validate the original request → check the current session, deadline, and task consent → call the backend → validate the original result and recheck the session lease. Prediction retains the caller's cancellation signal. Translation retains its source-text, length, script, and question protections. The gate lock is not held across backend calls. Wrappers add no threads or retries.

The wrappers change no task types, candidate weights, language mixing, scalar/token/body budgets, or HTTP behavior. Structural errors retain `PredictionError` / `TranslationError`; cloud integration cannot admit otherwise invalid candidates. The existing worker and engine still own final input protection and the draft/focus/language revision barrier.

| Condition | Task-layer result |
| --- | --- |
| No session or expired session | `MissingCredentials`; translation wraps it in `TranslationError::Provider` |
| Required capability lacks consent | `CloudConsentRequired`, with zero backend calls |
| Old or cross-instance handle while another binding is current; revocation, logout, or replacement during a call | `Cancelled`; late success and errors cannot carry into the new session |
| State lock unavailable | `Unavailable`; access stays closed |
| Backend error with unchanged permission | Original error, with no retry or provider switch |

Gate methods return payload-free `CloudAccessError` values. They carry no URL, account, source text, token, or response body. These errors do not represent server permissions, quotas, or billing outcomes.

## Remaining integration sequence

1. Confirm each environment's issuer, native client/callback registration, gateway, and TLS trust. Keep unconfigured environments disabled; do not discover LAN services or treat them as trusted Local models.
2. Complete the external-browser identity adapter and define the cross-process session owner, revocation, and future refresh behavior. Begin with short memory-only sessions, keeping tokens out of candidate IPC, backups, and settings.
3. Create a dedicated task adapter. The task API is incompatible with `HttpModelProvider` chat envelopes and needs its own wire/HTTPS layer and short-token source. Static environment credentials are not account sessions and must not be rewritten per key.
4. Add an explicit platform choice to host, standalone-panel, and translation provider factories, retaining local and independently configured providers. OAuth and quotas do not belong in the input engine.
5. On account, workspace, environment, or target change or logout, close the old gate, clear prediction/translation pending, result, context, and display state, then install a new binding and providers. Starting an account-switch login must already invalidate the old context; do not wait for the new login to succeed.
6. Complete synthetic protocol, private IBus/UI, and real-platform acceptance separately. Local tests cannot establish browser callbacks, token signature verification against the real service, server permissions, or quotas.

Gate checks and actual network sends are not an atomic cross-thread transaction. Revocation does not stop backend I/O, recall text, or guarantee stopped server execution or billing. The translation trait has no cancellation parameter; discarding a late result does not cancel its network request. Workers still need an independent check before presentation.

## Synthetic verification

```sh
cargo test --locked --offline --all-features -j 2 --lib shared_services:: -- --test-threads=1
cargo test --locked --offline --all-features -j 2 --test shared_cloud_access -- --test-threads=1
```

Injected synchronous backends cover default denial, independent consent, stale/cross-instance handles, re-login, revocation followed by reauthorization, late success/error, expiry, poisoned locks, request/response constraints, and cancellation. Reentrant backend callbacks verify that no gate lock spans the call. These checks use no real credentials, HTTP, browser, input-method service, platform storage, or billing.

They establish preparation-interface behavior, not a complete P0 workflow, real cross-thread ordering, or platform performance.
