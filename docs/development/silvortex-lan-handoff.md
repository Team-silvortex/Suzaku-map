# Silvortex LAN integration handoff

English source · [简体中文参考](../zh-CN/development/silvortex-lan-handoff.md) · [Developer handbook](README.md)

At 2026-12-02 20:22:32 Asia/Shanghai, the platform registered and activated public client `svx_client_suzaku_map_desktop` for profile `suzaku_map_desktop`. Its only callback is `http://127.0.0.1:43821/oidc/callback`. Suzaku binds that exact IPv4 loopback address and fails on port conflict, without random fallback ports or wildcard callbacks.

The public client ID is bound only to the exact LAN issuer below, not reused in other environments. The registration uses `openid` only, authorization code with PKCE S256, token endpoint authentication `none`, no client secret, and no refresh token. Registration creates no local session and enables no cloud candidates, translation, or assistant permissions. A dedicated test account remains pending. The application host continues to own Lese operations and grants; platform login cannot add local editing or commit authority.

## Version and environment

| Item | Recorded value |
| --- | --- |
| Recorded preview source | 0.10.7, build 57; `silvortex-preview-2`, not a release |
| Commit baseline | `2b927fe4b8709524d4af3e01f110e0cab1b36167`; preview interfaces are later uncommitted changes |
| Local system | Ubuntu 26.04.1 LTS, GNOME 50.1 |
| IBus | 1.5.34~rc2-1 |
| Platform | `https://id.silvortex.test:3443`, target IP `192.168.1.50` |
| Platform deployment | `790db4f01452ea9aed6d9e33fbf1911c36bf72a0`, as declared by the handoff bundle |
| Public client | `svx_client_suzaku_map_desktop`, registered active; real login awaits the dedicated account and system trust |

Public registration bundle SHA-256: `6b504794ca231ae0d5bd0579f74f11be5bf8a0d9bc12dd1b98c41d70c2d779cb`. Its CA, OpenAPI, and example bytes match the first bundle. The platform receipt records `login_required` for a correctly configured anonymous `prompt=none` request, and rejection of wrong callbacks and extra scopes. These are platform checks, not proof of a completed Suzaku browser login. Empty fields in the old identity-policy template do not override this registration.

The local build is not an Ubuntu 24.04 / glibc 2.39 release artifact. This integration did not install or replace the everyday input method or read keyrings, personal tokens, or other applications' credentials.

The first read-only preview was `suzaku-silvortex-preview-1-0.10.7-ubuntu26.04-amd64.tar.gz`, delivered under `/tmp/`, not as a GitHub Release. It contained only a diagnostic binary, public CA, instructions, manifest, and checksums. Extraction installed no service or system trust.

- Bundle SHA-256: `57ee55812e7ff85d8b677279d85aeca094451c11c6232a1809d1138d95d50ed7`.
- Binary SHA-256: `44b8525c21365fa7b8e079d9126664b26616ab5539ef9101d98cbc361b5e85ea`.
- Registered implementation/test source snapshot SHA-256: `91445cebd6da5dae9e17ebc1d2b1f72f7c2faf9f6fb5831467eb10594091dc13`, calculated by `scripts/functional-tensor.py`; it is neither a commit ID nor a full repository digest.

That older bundle still reports registration pending and lacks the later binding and login orchestration. Its hashes remain historical; the artifact was not overwritten. Its binary passed checksum verification, fixed callback binding, and the three anonymous GET checks described below.

## HTTPS and routing

Independent curl checks used the bundle's public CA, original hostname for SNI, and an explicit process-local address override. Certificate chain and hostname verification stayed enabled, redirects were disabled, and `-k` was not used.

| Check | Result |
| --- | --- |
| OIDC discovery | HTTP 200, verified certificate, connected to 192.168.1.50 |
| `/inference/v1/capabilities` | HTTP 200; disabled, upstream=false, both tasks=false, models=[] |
| Anonymous `/inference/v1/permissions` | HTTP 401, authentication_required, not_started / not_charged |
| Gateway response constraints | Both responses supplied X-Request-ID matching their bodies and Cache-Control: no-store |
| System CA only, negative control | Connection rejected with certificate error 20; root CA not trusted |
| Correct CA without address override, negative control | TLS handshake EOF; failed, establishing neither service shutdown nor valid TLS |
| System browser | Not accepted; Chrome is the local default, but this session's automation exposed only the in-app browser |

System resolution returned Clash synthetic IPv6 `2001:2::1fe`; `/etc/hosts` had no target entry. Environment proxies pointed to local port 7890, with Meta TUN and policy routing enabled. `--noproxy` disables HTTP proxy use but does not prove a TUN bypass. The explicit-target check establishes HTTPS connectivity only under those conditions.

System DNS/CA changes required administrator authentication unavailable to local `sudo -n`. No hosts, root trust, Clash, or route settings were changed. The remaining administrator steps are:

1. Verify the DER fingerprint below and install the public CA in the controlled local trust store, without importing private keys.
2. Resolve `id.silvortex.test` exactly to `192.168.1.50` and exclude that domain from fake-IP/proxy interference through the existing Clash management process, preserving other application routes.
3. Recheck system resolution and curl without an address override, then open discovery in the system browser. Stop on security warnings without bypassing verification.

A check after registration still found the synthetic IPv6 address and interactive administrator authentication requirement. This is separate from OIDC registration. System passwords, test-account passwords, and tokens must not enter chat or source configuration.

Public CA DER SHA-256: `3d3d723226ba922249dfdf2b9d04a7b0eeb08861fa5221266f14ed3be0ca935e`. PEM file SHA-256: `6e4f09ce0e3501bfb8a9ef43dc580c11851c2cd6f9606f8fd7e1b7c73c3d48d6`. These hash different representations.

## OpenAPI differences

The independent wire layer implements handoff file `gateway-v1.openapi.json`, version `1.0.0-proposal.1`. File SHA-256: `1b1585f1b36b6aa1cddd379b02ffeb3b069cc6af051109da8a621686eeb48ce9`. ZIP SHA-256: `c1504925bcc2d78d7a17665fb4f51397b6d04c721e5b9d150896b5f695377bb5`.

| Difference or dependency | Application behavior |
| --- | --- |
| Local translation `source=None` means detection; gateway requires one of eight languages | Require an explicit source language on the platform path; do not guess or change the wire |
| Gateway candidates allow LF/TAB; local candidates prohibit controls | Retain the stricter local checks without repairing output through replacement |
| Local translation permits CR; gateway allows only LF/TAB | Reject CR before sending rather than silently changing source text |
| Empty gateway candidates are valid success; local provider uses NoCandidates | Preserve local candidates; do not report authentication or service failure |
| Long-candidate draft/conversion prefix rules differ from local budgets | Require both checks; do not relax local limits or truncate the draft |
| Capabilities uses tasks.translations; permissions uses translation | Parse the two existing contract names separately |
| Handoff capability summary has verified_subset but lacks full wire fields | Do not use the summary as a formal fixture; complete real responses were read |
| Old identity-policy issuer/client_id/redirect_uris fields are empty cross-environment templates | Use the effective LAN receipt's exact values; do not register again or borrow Leserpent identity |

These differences do not currently require larger platform budgets, generic messages, resource/audience parameters, or client secrets. The independently configured OpenAI-compatible provider is not reused for the platform task API.

## Implemented preview boundaries

The separate [platform module](../../src/shared_services/platform.rs) provides:

- Discovery bound to the configured issuer, requiring same-origin HTTPS, code, S256, RS256, openid, and public-client authentication `none`.
- A fixed loopback receiver and PKCE. Missing registration prevents transactions; binding precedes authorization URL creation. Validation covers state, nonce, signature, issuer, audience/azp, and expiry. Sessions remain in memory for at most 900 seconds, without refresh.
- Task JSON, scalar/byte limits, exact prefixes, correlation IDs, epochs, errors, and usage checks without retaining server error bodies.
- One monotonic total deadline, bounded HTTPS, cancellation, no inherited proxies, redirects, or automatic retries. Address overrides preserve the TLS hostname.
- CLI `platform callback-check` and `platform probe`. Probe performs only discovery, public capabilities, and anonymous permissions GETs, with no token, source text, generation, browser, or persistent configuration entry point.

The later login library connects discovery, fixed callback, one code exchange, same-origin JWKS, and signature verification through an external `BrowserLauncher` interface. One deadline and cancellation cover the whole transaction. Its result is only an in-memory `VerifiedSession`; it prints or persists no tokens and grants no cloud capability.

End-to-end cloud input is still pending: production browser launcher/UI, session ownership, platform task provider factories, two consent controls, task permission admission, UUID idempotency keys, and worker generations. The [memory gate](silvortex-service-interface.md) remains disabled by default, and the network preview is not selected by panel or IBus factories. Real login awaits system DNS/CA and a dedicated account. Cloud calls, three-language candidates, eight-language translation, revocation, and latency acceptance also require task permissions and enabled platform models. The gateway has no assistant task protocol; registration does not extend it.

## Reproducible checks

```sh
cargo test --offline --lib shared_services::platform -- --test-threads=1
cargo test --offline --bin suzaku_tool platform::tests
cargo build --offline --bin suzaku_tool
target/debug/suzaku_tool platform callback-check
target/debug/suzaku_tool platform probe --ca /absolute/path/root-ca.crt --connect-ip 192.168.1.50
```

Loopback TLS fixtures and callback tests require local sockets. Skipping them cannot count as passing. Probe's CA and IP override apply to that process only; they install no system trust and modify no browser. Local failure, timeout, and protocol tests cannot replace real-account, cross-process IBus, or model acceptance.

## First preview verification record

Final focused checks each exited 0: platform module 43 passed / 0 failed / 0 ignored, with 667 other tests filtered out; two CLI tests and 11 existing gate tests passed. Strict all-target/all-feature Clippy passed in 43.39 seconds. Formatting, 25 documentation guards, 32 tensor guards, and documentation links passed. These were not a new full-project regression run.

Platform tests covered synthetic RS256 signatures and invalid claims, standard PKCE vectors, fixed-port conflict, callback replay, timeout/cancellation, TLS hostname mismatch, redirects, truncated/oversized responses, the 16 KiB request boundary, structured success, and 16 error types. Gate tests covered zero calls by default, independent consent, and late success/error after account replacement, logout, or revocation. They did not establish real IBus fallback during platform outage, real OIDC, or server revocation.

The first run had 30 passed / 9 failed: seven failures came from prohibited sockets; two exposed missing required-but-nullable fields accepted by serde. The fields now must exist while permitting null, retaining the assertions. With sockets permitted, the next run had 39 passed / 2 failed and exposed connection drivers left on an undriven current-thread runtime after timeout/cancellation. Each request now owns and cleans up its client/runtime and asynchronous tasks; deadline and connection-close assertions were retained without sleeps masking behavior. Cross-review also corrected subsecond ID-token expiry and the transaction deadline check before publishing. The final 43-test module run passed independently, without combining partial retries.

Per-request client/runtime creation makes no throughput or TLS-reuse performance claim. Cancellation cannot recall sent text, stop remote processing/billing, or cancel OS DNS already started. Production workers still need bounded concurrency and pending work. Original logs were under temporary directory `/tmp/suzaku-platform-handoff.Zo9shX/` and may disappear during system cleanup.

## Registration binding and login orchestration checks

`silvortex-preview-2` adds the [login library](../../src/shared_services/platform/login.rs) and rebuilt diagnostic CLI. It creates no formal version, commit, installation package, or Release. Its source snapshot is `9326210da3d7293b35428cc0bdfc373ec53d5a0827409d44d1b105fd57b84b7f`, distinct from the first bundle above. Ordinary input and existing provider factories retain their earlier wiring.

Final focused checks each exited 0: module 61 passed / 0 failed / 0 ignored, with 667 others filtered out; three CLI tests and 11 gate tests passed. Strict all-target/all-feature Clippy passed in 42.02 seconds. Formatting, 25 documentation guards, 32 tensor guards, and source sensitive-data scanning passed. These were independent focused groups, not full-project regression or real identity acceptance.

New tests cover exact LAN registration isolation; zero browser calls without registration, with wrong origin, or after precancellation; one absolute deadline; five-field token form and encoding; separation of OIDC and gateway errors; and cancellation during callback wait/read/write. `BrowserLauncher` remains a caller interface without a production system-browser implementation. This round performed no account login, real token POST, complete synthetic TLS code-exchange flow, GUI/IBus session, or task-provider integration. The future session owner must check local login generation to reject old results after logout or account changes.

The rebuilt CLI bound and released the fixed callback. With explicit CA/IP, discovery and capabilities returned 200 and anonymous permissions 401. It displayed the registered client ID, authenticated=false, disabled status, and zero generation calls. Probe explicitly reports `registration_verified_by_probe=false`: diagnostic GETs do not prove registration. System DNS/CA/Chrome setup, the dedicated account, and task permissions remain pending; models remain disabled.
