# Configure model services

English source · [简体中文参考](zh-CN/model-providers.md) · [Advanced use](advanced/README.md) · [Privacy](privacy.md)

| Goal | Start here |
| --- | --- |
| Set up Linux typing | [Local discovery](#use-a-local-service) · [Interactive setup](#configure-interactively) · [Cloud checks](#check-and-test-a-cloud-target) |
| Adjust an existing Linux connection | [Pause and deadline](#choose-how-long-to-wait) · [VPN or TUN](#using-a-vpn-or-tun) · [Prediction status](#read-prediction-status) |
| Use the Android keyboard | [Set up smart completion](../android/smart-mode.md) · [Choose a source](../android/smart-mode.md#try-a-sentence) · [Write](../android/smart-mode.md#write-a-longer-draft) |
| Configure a separate assistant | [Desktop](assistant.md#configure-and-save) · [Android](../android/assistant.md#enable-chat-in-suzaku-map) |
| Maintain an adapter | [Prediction protocol](#prediction-protocol-and-adapter-development) · [Android request context](#android-smart-mode) |

**Linux** shows local choices first and can add model predictions for English, Chinese and Japanese.
Discovery defaults to local services. Cloud input requires authorization. If the request fails,
local choices remain available. [Translation](translation.md) shares the input connection and
its consent. It requires an explicit request and has a separate deadline.

**Android** keeps Local and AI separate by default. The 0.12.6 online trial also
offers [Hybrid](../android/smart-mode.md#hybrid-suggestions) with the same
provider and request limits. Choosing Local preserves the spelling.
The commands below run on the desktop. Use [Smart mode](#android-smart-mode) for a phone.

## Find the configuration

Open **Settings → Model → Provider → Configuration path and guide**, or run:

```bash
suzaku-tool model guide
suzaku-tool model paths
```

The settings guide is read-only: it displays the current process's resolved path and instructions, without reading secrets, changing configuration, or making requests. It is not an endpoint/model editing form. The guide and path query remain available if the settings file is damaged.

Commands here use the `.deb` entry point `suzaku-tool`. From the source repository, substitute `./target/debug/suzaku_tool`; from an extracted tar package root, use `./bin/suzaku_tool`. Their `model` arguments are the same. A source build is not automatically on PATH.

On Linux the default file is `${XDG_CONFIG_HOME:-$HOME/.config}/suzaku-ime/settings.json`. Empty or relative `XDG_CONFIG_HOME` values fall back to `$HOME/.config`. `SUZAKU_IME_CONFIG` overrides the file; an explicitly empty value is an error, and a relative path resolves against that process's working directory. Prefer an absolute path for a personal deployment.

`paths` reports only the calling process. It does not establish that an already running panel, IBus process, or systemd host uses the same path. The tray's **Data management → Open input method configuration directory** can create the directory before opening it; the guide and `paths` do not create it.

## Configure interactively

```bash
suzaku-tool model setup
```

The terminal wizard shows the destination path, then asks for deployment scope, address type, protocol, endpoint/base URL, model ID, credential reference, and timeout. Enter the service's address and model ID, never the secret value. Protocol is explicit rather than inferred from a model name. Full-endpoint mode initially retains the configured protocol; base-URL mode offers only the three compatible protocols described below. Switching between local and cloud does not reuse the other deployment's address.

The wizard previews the configuration and saves only after a complete line containing exactly `save`. Both stdin and stdout must be terminals; piped answers are rejected. `:cancel`, end of input, validation failure, or an unterminated confirmation line leaves the file unchanged. An external edit during the wizard causes a save conflict; rerun it against the latest settings.

Setup always turns cloud consent off and preserves the input language, prediction toggle, completion mode, temperature, and shortcut settings. It does not read secret values, test a connection, or reload a running host. The noninteractive `configure` command remains available for scripts with explicit arguments.

## Use a local service

```bash
suzaku-tool model configure
suzaku-tool model discover
suzaku-tool model status
```

`configure` without overrides restores local automatic configuration while retaining language, prediction enablement, timeout, and temperature. It does not turn prediction on. With prediction enabled, the first request that needs a model can discover one in the background.

Default discovery checks only these loopback services:

| Service | Generation endpoint | Model list |
| --- | --- | --- |
| Ollama | `http://127.0.0.1:11434/api/chat` | `/api/tags` |
| llama.cpp | `http://127.0.0.1:8080/v1/chat/completions` | `/v1/models` |
| Other compatible desktop service | `http://127.0.0.1:1234/v1/chat/completions` | `/v1/models` |

Discovery prefers an installed model identified as LLaMA by its name or metadata, then other local models. It does not choose a version, download weights, start services, automatically warm a model, scan files or other ports, or contact cloud services. Local requests allow only literal loopback IPs or `localhost`, which is pinned to loopback; they do not use DNS, proxies, or redirects.

Discovery is limited to 800 ms and also counts toward the generation deadline. Success is cached for 60 seconds, failure for five seconds; reloading configuration creates a new cache. A missing model/endpoint (`404`) or unavailable local service invalidates its success cache for the next input request, without retrying the failed generation. Timeout, rate limiting, and cloud failures do not trigger rediscovery.

To select another local endpoint or model:

```bash
suzaku-tool model configure --model my-local-model --endpoint http://127.0.0.1:8080/v1/chat/completions --protocol openai-compatible
```

A custom endpoint does not scan other services. Automatic model selection requires a model list; an explicitly named compatible model can use a generation-only endpoint. Before Ollama generation, Suzaku checks the local model list and rejects models marked remote, including aliases. The list is cached, so also consider the service's `OLLAMA_NO_CLOUD=1` setting. A loopback endpoint establishes where Suzaku connects; an arbitrary gateway can still forward internally to another service. Local authentication headers are not supported, and secrets must not go in URLs.

Use explicit diagnostics when needed:

```bash
suzaku-tool model warmup
suzaku-tool model probe all
suzaku-tool model probe en
suzaku-tool model probe zh-Hans
suzaku-tool model probe ja
```

`warmup` supports local Ollama only, sends empty messages, and lets the model unload after five idle minutes. `probe` runs fixed synthetic samples through a real configured model, without reading personal input. A cloud probe requires authorization, sends those samples, and may incur charges. `status` displays cloud configuration without an online check. A probe without `--once` retains the seven samples across three languages; local Ollama may first check its list or warm up.

## Continue a sentence after a pause

Use **standard** (the default) for frequent word and short phrase suggestions. Try **deep** when a whole sentence could save several selections, for example when drafting “Preview only the changes in this project and wait for my confirmation.” The local candidates appear immediately in both modes.

On Linux, open **Settings → Model → Completion** and select **Standard** or
**Deep**. Search for “completion” to jump to the controls. An ellipsis beside
the label means the change is waiting for the input host. The [Assistant](assistant.md#review-input-completion-on-linux)
can also prepare this change. Both paths preserve your choice of automatic or fixed timing.

If you already chose a candidate with the arrow keys, switching only the
completion mode preserves the choice and the displayed list. You can still
use Space to continue from that candidate. The next edit uses the new mode.
Changing provider, language or prediction access can invalidate the old list.

Deep completion requires wording beyond the preserved prefix. The added text
must include a Unicode letter or number, including Han or kana. If the only
reply adds punctuation, spaces or emoji, the local list stays available.
Check the wording yourself, especially when completing a quotation.

For example, type `请先不要把这份报告` followed by `fagei`. The local list can
still offer `发给你了`. When the dictionary confirms the two syllables, deep
completion can continue from `发给`, leaving the recipient open. A longer
spelling such as `fageini` keeps `你`. A partial syllable or an uncertain
alignment leaves the original conversion alone.

### Try a suggestion and go back

When a model sentence is visible, the title can show **AI sentence · Press 4
to adopt**. Use the number on the current page. The choice stays editable.
For example, after choosing `確認したい`, typing `desu` gives `確認したいです`.
The input method converts the new reading and keeps the spelling you chose.
Press Enter to commit after reviewing it.

In IBus, press **Backspace** immediately after adoption to return to the
previous spelling. In the [independent panel](shortcuts.md#independent-panel-candidates),
press **↓** in the editor to focus the choices and fold the on-screen keyboard.
After returning from Settings, press **↓** even if the keyboard is already
folded. Digits type into the draft while the editor has focus. Choose a
visible number, then press **Ctrl+Z** in that view to undo. If the previous prediction
had settled, Suzaku can restore its ranked choices without requesting that
draft again. A new draft can start its own request. Undo cannot recall data
already sent to a provider or reverse a charge.

The independent panel requests its own suggestions. The platform's copy
of the draft for marked text uses local conversion only. To stop automatic
suggestions, turn **LLM** off in **Settings → Model** or use the tray.
You can keep editing the draft while the panel discards any late reply.
If you changed only the running IBus host from another client, choose
**Reload model settings** in the tray to update an open panel.

This shortcut reuses at most one list in memory, with a 64 KiB limit on its
spelling and candidate buffers. Another edit, a field change or a provider
change discards the saved list. Typing the same text again starts a fresh edit.
An empty answer can restore a local-only list. A pending request, timeout
or service failure supplies no reusable page.

### Choose how long to wait

Local choices are available while you type. With automatic timing, the input
method waits for a pause before sending the draft. It shows an accepted
suggestion as soon as it arrives. The budget is an upper limit after the pause.

| Direct model configuration | Pause before sending | Budget after the pause |
| --- | ---: | ---: |
| Standard, local | 120 ms | 1200 ms |
| Standard, cloud | 280 ms initially, then 200–320 ms while typing | 4000 ms |
| Deep, local or cloud | 400 ms | 5000 ms |

For standard cloud completion, an edit that replaces a queued draft sets the
next pause to 1.5 times the last gap, bounded as above. After dispatch the next
edit starts at 280 ms again. Suzaku keeps no typing history for this calculation.

Run `suzaku-tool model check` to see the current budget without connecting.
An existing numeric `llm_timeout_ms`, including 1200, stays fixed in both modes.
To enable automatic timing for your current mode, run
`suzaku-tool model configure --timeout-ms auto`. To switch to deep completion
at the same time, preview and then save both changes.

```bash
suzaku-tool model check --completion-mode deep --timeout-ms auto
suzaku-tool model configure --completion-mode deep --timeout-ms auto
```

Choose **Reload model settings** in the tray. Enable **LLM suggestions** if desired. The mode alone keeps the selected provider, HTTP protocol, reasoning options, prediction switch and cloud authorization unchanged. The terminal wizard displays and preserves it. Translation and the assistant have separate tasks.

For a fixed budget, use `--timeout-ms 2500` or another integer from 20 to 5000.
Fixed timing keeps the original 120 ms standard and 400 ms deep pauses. The
setup wizard accepts `auto` or a number. Automatic timing omits `llm_timeout_ms`
from the file and backups. The CLI probe skips the pause.

Deep mode can suggest up to two sentences or abstain. Editing again retires
the previous result. A timeout or empty reply leaves local choices available.
Check quotations, names and instructions before adopting them.

To return to standard completion with the same timing policy, use the command below and reload. Older builds may reject a backup containing the optional `llm_completion_mode` field. Saving standard mode omits that field.

```bash
suzaku-tool model configure --completion-mode standard
```

## Choose an HTTP protocol

Scope, wire protocol, and model selection are independent:

| Setting | Values | Default |
| --- | --- | --- |
| `llm_scope` | `local`, `cloud` | `local` |
| `llm_protocol` | `auto`, `ollama`, `openai-compatible`, `chat-completions`, `chat-completions-low` | `auto` |
| `llm_model` | Service model ID; local discovery also accepts `auto` | `auto` |

`auto` recognizes `/api/chat` as Ollama and otherwise uses the compatible chat-completions format. Choose a protocol explicitly for a custom generation path. Compatible services use `messages`, `model`, and nonstreaming `choices[].message.content`; proprietary APIs may require another adapter or a compatible gateway.

| Compatible profile | Output-budget field | Reasoning and sampling |
| --- | --- | --- |
| `openai-compatible`, including compatible `auto` | `max_tokens` | Sends temperature |
| `chat-completions` | `max_completion_tokens` | Sends `reasoning_effort: "none"` and temperature |
| `chat-completions-low` | `max_completion_tokens` | Sends `reasoning_effort: "low"` and omits temperature/sampling parameters |

Select a profile only when the service and model support its parameters. Suzaku does not infer this from names, domains, or keys, switch formats after failure, retry, or enlarge a token budget. Candidate output is bounded to 16–512 tokens, default 256; reasoning and visible output share the low-reasoning budget, so a response is not guaranteed. Translation retains its separate 512/4,096-token budgets. See the provider's documentation and the [Chat Completions parameter reference](https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create) and [reasoning compatibility guidance](https://developers.openai.com/api/docs/guides/latest-model).

`--endpoint` accepts an exact generation URL. `--base-url` instead trims trailing slashes and adds `/chat/completions`; it does **not** add `/v1`. For example, `https://models.example/v1/` becomes `https://models.example/v1/chat/completions`, while a bare domain gets `/chat/completions`. These options are mutually exclusive. Complete `/chat/completions`, `/api/chat`, and `/responses` paths are not base URLs; the Responses-specific protocol is not supported by choosing a base URL.

## Check and test a cloud target

For a first cloud setup, establish the target, run an offline check, make an explicitly authorized synthetic test, save the same configuration, provide credentials to the actual host and panel, then reload and enable prediction. Configuration syntax, credential format, API success, and a usable daily host are separate checks. `auto` model selection is local only; cloud configuration does not enumerate an account or choose a service.

All domains and model IDs below are placeholders. First inspect the proposed configuration without saving, networking, or reading a secret:

```bash
suzaku-tool model help
suzaku-tool model check \
  --scope cloud \
  --base-url https://models.example/v1 \
  --model your-model-id \
  --api-key-env SUZAKU_MODEL_API_KEY
```

`check` without overrides checks the existing configuration rather than restoring local defaults. It reports the final endpoint, configured/effective protocol, model, timeout, consent, and credential reference. It validates syntax, not connectivity or credential availability. With `--base-url`, the default protocol is `openai-compatible`; explicit `chat-completions` and `chat-completions-low` also work, but `auto` and `ollama` are rejected. Help remains usable when settings cannot be read.

`model check --credentials` explicitly checks the selected environment variable or Linux keyring slot. It reports presence and format without revealing the value, contacting a model or inspecting another process. A missing, locked or invalid entry fails. An empty reference sends no authentication header. A service can still reject the request.

After securely providing the key to the test process, make one explicit synthetic request:

```bash
suzaku-tool model probe en --once \
  --scope cloud \
  --base-url https://models.example/v1 \
  --model your-model-id \
  --api-key-env SUZAKU_MODEL_API_KEY \
  --cloud-consent true \
  --timeout-ms 5000
```

This may incur service charges. Overrides remain in this process; they do not save settings, switch the input method, or enable prediction. A target change revokes old consent, so consent must be explicit in the same invocation. `--once` defaults to English and can use `zh-Hans` or `ja`, but not `all`. It skips warmup and uses the first fixed sample for that language. An explicitly named compatible model needs no list request and makes at most one generation request without retries.

The probe validates model candidates through the prediction v1 path; offline fallback does not count as model success. HTTP errors expose only a safe summary and status code, not the response body. Success checks the interface and candidate structure, not overall language quality, UI behavior, or the installed host. Add `--protocol chat-completions` if the target requires the modern token field with reasoning disabled, or `--protocol chat-completions-low` if it requires low reasoning. Do not add temperature for the low-reasoning profile.

For a separate end-to-end check of deep completion in the candidate engine,
see [cloud completion with fixed drafts](history/2026-12/cloud-completion-0.11.8.md).
The opt-in test checks exact prefixes and selectable sentences. Its
`SUZAKU_MODEL_CLOUD_QA_MODE` setting applies only to that test. Select
`deep` with `SUZAKU_MODEL_CLOUD_QA_SCENARIO=long` to exercise one
[fixed long draft](history/2026-12/long-completion-0.11.9.md) per invocation.

### Save and authorize

Save the same protocol, endpoint, and model that passed the probe. Add `--dry-run` to preview without writing or networking. This example uses `openai-compatible`; retain `chat-completions` or `chat-completions-low` instead if that was the tested profile.

```bash
suzaku-tool model configure \
  --scope cloud \
  --protocol openai-compatible \
  --endpoint https://models.example/v1/chat/completions \
  --model your-model-id \
  --api-key-env SUZAKU_MODEL_API_KEY
```

This does not yet authorize sending input. After securely providing credentials to the running host, explicitly authorize the target:

```bash
suzaku-tool model configure --cloud-consent true
```

In this environment-based example, configuration stores only the variable name `SUZAKU_MODEL_API_KEY`; requests read its value from the process environment. There is no `--api-key` value argument. The value is excluded from settings, backups, tray text, and errors. An unauthenticated service can use `--api-key-env none`. Do not put a secret in command arguments, an issue, or the repository.

For an already saved target with that credential reference and explicit cloud consent, Bash can provide a key to a single test process without adding it to command history or the parent shell's environment:

```bash
(
  IFS= read -r -s -p 'Model API key: ' SUZAKU_MODEL_API_KEY || exit 1
  printf '\n'
  export SUZAKU_MODEL_API_KEY
  suzaku-tool model check --credentials &&
    suzaku-tool model probe en --once
)
```

Stop after `check --credentials` for a format-only check. Do not use this secret-input example for an unauthenticated service. A probe can incur charges; avoid automatic repetition.

### Provide credentials to the actual host

With `--api-key-env NAME`, Suzaku reads the named **process environment variable**. To use the desktop keyring instead, see [Ubuntu keyring](#ubuntu-keyring).

The independent panel, systemd user service, and direct IBus launch are separate entry points. A trusted launch mechanism must provide the variable to each process that needs it. An `export` in a terminal cannot change an already running host's environment; restarting a service or reloading JSON does not transfer that terminal's variable. Configure secure injection for the actual launch path and restart as needed. Plaintext secret files, globally importing a terminal environment, and reading `/proc` environments are not setup requirements. Until injection is configured, use offline input or the explicit terminal test rather than treating a missing credential as a vocabulary or service failure.

From the tray, choose **Reload model settings**, then enable **LLM suggestions** when wanted. Automatic cloud generation requires prediction enabled, explicit cloud consent, valid configuration, available credentials, and a nonprivate field. Saving alone does not reload an existing process.

### Ubuntu keyring

These commands require the new source build. The published 0.12.0 package
predates this feature. Replace `suzaku-tool` with `./target/debug/suzaku_tool`
when running from the repository.

```bash
suzaku-tool model configure --scope cloud --model your-model-id \
  --base-url https://models.example/v1 --keyring personal --cloud-consent false
suzaku-tool model credential set
suzaku-tool model credential status
suzaku-tool model check --credentials
```

Choose the actual service and model first. The hidden terminal prompt uses
`systemd-ask-password`. Repeat `set` to replace the entry. Only an explicitly
selected `--stdin` accepts a single line from a trusted pipe. Keep tokens out
of command arguments, URLs, JSON and shell history. The IME and Assistant
settings store a public reference such as `keyring:personal` in the existing
credential field. The setup wizard accepts that spelling. Slot names start
with a lowercase letter and contain up to 32 lowercase ASCII letters, digits
or underscores. Never use a key as the name.

Requests read the exact endpoint and slot from the unlocked default
[Secret Service](https://specifications.freedesktop.org/secret-service/latest/)
collection on the desktop bus. Access requires cloud consent and shares the
request deadline. A missing or locked entry stops the request. There is no
fallback to an environment value, plaintext file, another endpoint or an
arbitrary Seahorse label. Keep offline typing enabled while troubleshooting.
Changing the endpoint or slot clears prior consent unless you explicitly set
it again. Rotating a key in the same slot affects subsequent requests.

Remove the local copy with `suzaku-tool model credential clear --yes`.
To manage another connection or an old entry, append
`--endpoint FULL_HTTPS_GENERATION_URL --keyring NAME` to a set, status, clear
or share command. This leaves the active IME and Assistant settings unchanged.

### Android smart mode

The [phone setup guide](../android/smart-mode.md#smart-mode-with-your-own-api-key)
walks through saving a key, trying one fixed completion and authorizing
automatic or tap-only typing suggestions and explicit chat separately.
The online build supports [up to eight services](../android/smart-mode.md#use-different-services-for-typing-and-chat).
Each task can use its own key, destination, model and wire format. The
[three typing levels](../android/smart-mode.md#choose-a-typing-level) affect
the wait, number of endings and optional reasoning effort. OpenAI and
DeepSeek are editable examples. Any other compatible service needs an
HTTPS endpoint and model ID. Desktop profiles and permissions do not
transfer to the phone. See [what gets sent](privacy.md#keyboard-assistant-on-android).

In [Write](../android/smart-mode.md#choose-how-much-to-share), the phone can send
the author's earlier words as `workspace_before` in the request data. This
optional field is separate from `raw_composition`. The two together fit
within 256 Unicode code points by default or 4,096 when the user selects
the whole draft. The provider should use the earlier text to resolve
meaning and return candidates for the active suffix alone. Quick typing
and the setup example omit the field. The host's `committed_context`
stays empty on Android.

### Offline pairing

Use this only for a credential the operator explicitly allows you to provision
on a trusted device. The [OpenAI guidance](https://help.openai.com/en/articles/5112595-best-practices-for-api-key-safety)
and [DeepSeek terms, section 2.4](https://cdn.deepseek.com/policies/zh-CN/deepseek-open-platform-terms-of-service.html)
restrict sharing API keys with others. Suzaku disables transfer on those official
domains. A self-hosted model has the rules of its actual operator. An unfamiliar
address cannot establish authorization.

| Action | Ubuntu | Android |
| --- | --- | --- |
| Receive | `suzaku-tool model credential receive --keyring guest` | Advanced → Receive |
| Share the configured entry | `suzaku-tool model credential share` | Advanced → Share by QR |
| Review codes issued | `suzaku-tool model credential history` | Advanced → Sharing history |

On Android, select the intended service first. The offline build shows
these tools directly under credential settings.

Ubuntu uses Python 3, PyGObject, GTK 3 and a local GStreamer V4L2 camera
source. Use an unlocked desktop. Close screen sharing and recordings.
Android requests camera access only when scanning. No pairing data is sent
to a provider or platform.

1. The recipient accepts the warning and shows the pairing QR. The sender
   reads the warning and scans that QR. Compare the first code in person.
2. Only if the codes, service and authorization match, the sender checks
   the box and generates an encrypted reply. Compare the second code on
   both screens after the recipient scans it.
3. The recipient checks the complete HTTPS address and confirms import.
   Ubuntu requires an unused slot for that endpoint. Select it with
   `--keyring guest` when configuring that exact target. Android explicitly
   warns before replacing its single entry. Replacement disables online
   chat and requires [fresh consent](../android/assistant.md#enable-chat-in-suzaku-map).
   Import never grants permission to send text.

The [pairing implementation](../src/model/pairing.rs) uses
[HPKE](https://www.rfc-editor.org/rfc/rfc9180.html) with an ephemeral
recipient key and a three-minute window. Both comparison steps matter.
The two devices need reasonably synchronized clocks. Keep the screen open.
An invalid reply consumes the session. Restart both sides after cancellation
or expiry. The ASCII URL and token together must fit 1,023 bytes. Larger
entries can be stored locally but cannot be transferred by this single QR.

An imported copy has no reveal, copy or reshare action in Suzaku. A recipient
with control of a modified client could still recover it. The copy has its
own lifetime once imported. QR expiry, clearing history and local deletion
cannot revoke it. Rotate or revoke at the provider. The last 50 local records
show code generation only. See [storage and retention](privacy.md#model-credentials-and-offline-transfer).

## Requests and privacy

Automatic candidates use the configuration confirmed at startup or by the host. Temperature or handwriting-hint refreshes do not silently adopt a new target from disk. An initially damaged settings file leaves offline input available instead of choosing a default service; an appearance cache showing predictions on cannot override input-method settings that disable them.

Reloading preserves the current IBus draft. Changing model, endpoint, protocol, scope, or credential reference clears the old service's committed context and undo history, and new predictions receive the current draft. It also invalidates unused translations. A real input-language change clears the composition, except for the dedicated draft-preserving keyboard shortcut. Translation separately verifies the disk target and consent before sending; a conflict or read failure requires reload and sends nothing.

Candidate requests include the exact current composition, local conversion, and at most the latest 160 Unicode characters committed during the current focus session. They do not collect surrounding desktop text or save input history. A provider's own retention and processing depend on that provider. See [Privacy](privacy.md) and [known limitations](known-limitations.md).

HTTPS uses Rustls certificate validation. Requests never follow redirects or retry automatically. Response bodies are limited to 128 KiB. The [prediction budget](#choose-how-long-to-wait) covers time waiting behind an older job after the typing pause, discovery, client preparation and the HTTP exchange. An expired queued draft is discarded without sending. The adapter checks cancellation and remaining time again immediately before sending.

Compatible responses accept `stop`, or a missing/`null` finish status for older services. Tool handoffs, unknown statuses, invalid field types, truncation, and filtered replies cannot become candidates or translations. Model tool calls are never executed. Missing consent, network/credential/certificate failures, and invalid or empty results retain local candidates.

Editing, committing, changing fields, disabling predictions, or reloading invalidates old results and requests cancellation. The connected local HTTP path checks approximately every 50 ms, including model-list reads; cancellation closes the old connection without recording a discovery failure. Cloud HTTPS checks approximately every 25 ms while awaiting headers and reading the body, using the same worker rather than a detached request thread per edit.

The next input host poll reports a timeout even if a provider has yet to return. A slow provider still occupies its worker slot until it exits. No second worker or retry starts to compensate. Cancellation cannot retract text already received by a service or guarantee that computation or billing stops. Translation uses its own deadline. See the [cancellation audit](bug-audit-model-cancellation-2026-09-24.md).

To return to local discovery, or revoke cloud consent:

```bash
suzaku-tool model configure
suzaku-tool model configure --cloud-consent false
```

Use the command matching your intent, then reload from the tray. CLI changes to endpoint, model, protocol, scope, or credential reference revoke previous consent; authorize the new target explicitly. When editing JSON directly, also review `llm_cloud_consent`.

### Using a VPN or TUN

Keep the provider's HTTPS address. When your VPN or proxy app routes traffic
through a TUN interface, the operating system chooses the route. Suzaku does
not add an HTTP proxy hop, read proxy environment variables or change system
routes. A listening proxy port alone does not route requests. If traffic must
stop when the tunnel drops, enforce that rule in the VPN. Local model calls
stay on loopback.

For direct cloud candidates, translation and the assistant, each worker can
reuse one idle HTTPS connection per host for up to 15 seconds. After a longer
pause the next request opens a fresh connection. A route can change sooner.
If a request stalls, its original deadline still applies. Cancelling an
incomplete exchange or hitting a transport error retires that connection,
even if you stop typing. The next edit or explicit action can connect again.
Suzaku never resends the previous draft to test a route.

If name resolution slows down during a route change, each Suzaku process
allows up to four concurrent system lookups for direct cloud models. Waiting
for a slot uses the same request deadline. A lookup already running in the OS
can finish after cancellation. An expired draft waiting for a slot is dropped.

## Read prediction status

**Deep completion · Keep typing** means you can keep editing or choose a local candidate while the model works. The title shortens in a narrow window. A timeout changes the title even if every candidate stays the same. It does not move the list or interrupt a click.

The title favors a visible model sentence over a suggested word. It omits the
number while the independent panel is editing text or showing tools. If the
response only confirms a local choice, that choice keeps its local label.

The independent panel reads its own engine. Suzaku's IBus candidate window reads the current input host, which reports only a short status for a visible public draft. An older host can still display candidates without this hint. Neither window saves the notice. Private fields, settings, reports and the floating ball omit it.

For IBus, the tray's **Input host snapshot** is fetched when opening the menu or explicitly refreshing. It is not a live progress view of the independent panel or every field. Disabled, inactive context, unauthorized, waiting, and idle are distinct; idle does not promise that the next input will request a model, since draft-length and other guards still apply.

A received response may only reweight a duplicate local candidate. Diagnostics translate application-owned explanations while leaving parameters intact; a hint alone does not prove transmission, a retry, or a longer deadline.

## Prediction protocol and adapter development

The engine calls a bounded async worker, then the model-independent `prediction::PredictionProvider`, then a backend adapter. Linux and the independent panel share this path. Prediction v1 is a serializable in-process task contract, not a new network listener or a packet that the language model must generate. It is separate from the `llm_protocol` HTTP format.

Public types are defined in [src/prediction/mod.rs](../src/prediction/mod.rs):

| Type | Contract |
| --- | --- |
| `PredictionRequest` | Version, request ID, input, output, and limits |
| `PredictionInput` | Language ID, exact raw composition, local conversion, session committed context, confidence, and degradation state |
| `PredictionOutput` | `complete_draft_replacement` (default) or `sentence_continuation` (opt-in). Both return complete editable drafts. |
| `PredictionResponse` | Matching version and request ID plus candidates; the adapter supplies the ID |
| `PredictionCandidate` | Plain text, a relative ranking hint, and optional `word`/`sentence` kind; no UI labels or literal-original kind |
| `PredictionCancellation`, `PredictionError` | Cooperative cancellation and structural/backend failures that retain offline input |

`PredictionRequest::new(id, input)` allows at most six candidates, 256 Unicode scalars of raw draft, 160 of committed context, and 416 of local conversion. A candidate can retain the task's exact prefix of at most 256 scalars and add at most 160, for a maximum total of 416. Without an eligible exact prefix, the entire replacement is limited to 160. Callers may reduce the candidate count or added-text budget. Oversized items are filtered, never truncated.

Standard mode budgets against the local conversion. For deep mode, install a provider with `configure_prediction_provider_with_output` and `PredictionOutput::SentenceContinuation`. English keeps the exact typed prefix, so `hel` can become `help` even if the first local suggestion is `hello`. Written Chinese and Japanese can continue literal text. A phonetic tail can continue its local conversion. For a plain reading with no conversion, the provider can supply the target script while retaining indentation. Check the local reading first for ambiguous names. The HTTP adapter asks for zero to two continuations and omits the short English word hint. The legacy input-only adapter returns `UnsupportedProtocol` for this opt-in task.

For deep completion, the direct `chat-completions` and `chat-completions-low`
profiles can ask for just the ending in `{"continuations":["…"]}`. The default
prompt, no handwriting hint and at least 40 Unicode scalars in the trimmed
prefix are required. English needs a trailing space or other whitespace.
Chinese and Japanese need a written ending. An unfinished reading keeps
the full-draft format. The adapter joins each ending to the exact prefix,
then checks the complete candidate. It can still accept a valid full
`candidates` response. A bare fragment cannot trigger a join.
The input fields, prediction v1 contract and gateway API stay the same.

Hosts can use `configure_input_prediction_with_wait` with `config.prediction_wait()`
to share one deadline between queue and provider. Resolve the effective budget
with `config.prediction_wait().timeout_ms(output)`. In Rust only,
`ModelProviderConfig::AUTO_TIMEOUT_MS` (0) selects automatic timing. A numeric
zero in the settings file is invalid. Bindings without scheduling metadata keep
the original pauses and a 5000 ms worker ceiling. The provider can end earlier.

Serde JSON round trips preserve Unicode, indentation, and repeated spaces. The worker validates requests and response version, ID, count, character/control limits, and finite weights, while independently enforcing its local revision barrier. Structural validity is not language-quality certification.

The shared [prediction policy](../src/prediction/policy.rs) then removes candidates that lose English prefix/indentation, merely echo the draft, or reproduce request fields. One bad item does not hide valid peers; all-invalid results report `NoCandidates` and retain local candidates. English uses the raw draft, not a forced local word choice. A known partial `hel` cannot become `hel there`, but a missing vocabulary entry alone does not forbid an independent backend's prediction. Chinese/Japanese conversion is not subject to English prefix rules. Request-field echo detection examines the generated portion only, preserving user-entered JSON and Unicode prefixes.

In desktop **Standard**, the HTTP adapter can offer another conversion of
a bare Pinyin or Romaji reading. For example, `mingtianxiawuqu` can give
both **明天下午去** and **明天下午取**. The local choice stays available.
One request asks for a plausible alternative on its own, followed by a
short continuation of the local reading. The model can repeat the local
choice when no alternative fits. The adapter drops that duplicate.

When a local conversion exists, this exception requires a complete
conversion in Han for Chinese or Han and kana for Japanese. A literal
prefix, a selected word, digits, punctuation or padding at either end
keeps the existing prefix rule. Spaces and apostrophes between syllables
can separate a reading. **Deep** still extends its original anchor.

For standard English, the default HTTP prompt asks for a word completion
and a short continuation. Both must keep the exact prefix. Each can add
up to six whitespace-separated words, including a partial word's ending.
Deep continuations keep their own character budget. See the
[input comparison](history/2026-12/android-hybrid.md#standard-prediction-on-desktop).

```json
{"candidates":["hello","hello world"]}
```

Ollama uses a small two-string schema; compatible services receive the equivalent prompt. Parsing also accepts the older list of up to six `{text, kind}` objects, up to three strings, and compatible line-separated plain text. It rejects truncated JSON, unknown kinds, and controls. Classification, word extraction, and mixed local/model ranking remain language policy, so both types are not guaranteed on every reply.

Standard English prompts distinguish `complete_word`, `next_word`, and ambiguous `complete_or_continue` through `suggestion_mode`. Both modes retain `raw_composition`, `local_conversion`, and `committed_context`. Default confidence and empty handwriting hints are omitted, while nondefault confidence, degradation, and explicit hints remain. Candidates must replace the whole draft. Custom system prompts, temperature, and output budgets remain caller-owned.

English candidate text preserves the exact entered prefix through parsing, merging, and commit, including indentation, repeated spaces, and list markers. Only response whitespace outside the prefix is trimmed; missing prefix text is not reconstructed. A generated portion with at least two different quoted request keys followed by colons, such as `local_conversion` and `raw_composition`, is rejected as request-data echo. This is a narrow guard, not general semantic validation.

Untyped Japanese model results can receive conservative word classification for known stems with noun suffixes and input-domain compounds. The whole form must contain two to eight Han characters; stems must be existing Japanese Word candidates, multi-character heads must also be known Words, and stems are limited to language, writing, number, or sound objects. The rule does not recursively segment text or treat particles, spaces, or punctuation as a word. Local duplicates and explicit model kinds retain their classification.

Implement a new backend with `PredictionProvider::predict` and install it with `configure_prediction_provider`. Check cancellation and request validity, bound I/O, and return complete results with `PredictionResponse::new`. Endpoint, model ID, authentication, sampling, and discovery caches are outside the input protocol. The contract does not add surrounding-text collection, streaming display, arbitrary edit ranges, or tool calls.

The canonical model entry point is [src/model.rs](../src/model.rs), with discovery, transport, translation, and tests under `src/model/`. [languages::model](../src/languages/model.rs) re-exports it. `LlmCompletionProvider`, `languages::llm`, `languages::llama`, and `suzaku-tool llama` remain compatibility entries, backed by [model/legacy.rs](../src/model/legacy.rs) and `LegacyPredictionAdapter`, not a second model service. Older trait calls, struct literals, and per-item candidate filtering remain supported.

The model core uses `PredictionError` and `PredictionCancellation` directly; the old aliases refer to those same types. [prediction/prompt.rs](../src/prediction/prompt.rs) owns chat prompts and parsing while HTTP adapters own envelopes and completion checks. The legacy bridge still depends on the former English completion interface, prediction policy still includes language strategy, and the translation trait remains in `languages::translation`. This is not a separate dependency-free crate. [model/translation.rs](../src/model/translation.rs) adapts the shared transport and maps errors to the independent translation contract, whose total deadline is 30 seconds and which does not require automatic predictions enabled.

## Backup and migration

Older settings without deployment/protocol fields use local behavior and retain explicit model names; new installations use discovery. Backups contain a credential reference and exclude its value. An older version or another platform may reject an unsupported keyring reference. Both restore preview and apply turn cloud consent off so authorization from another machine is not carried over. Offline settings and panel preferences restore normally.

The [Chinese migration reference](zh-CN/model-providers.md) preserves the earlier wording and dated development context. See also the [model configuration audit](bug-audit-model-2026-09-13.md), [Ollama model-list reference](https://docs.ollama.com/api/tags), and [llama.cpp server documentation](https://github.com/ggml-org/llama.cpp/tree/master/tools/server).
