# Translate a draft

English source · [简体中文参考](zh-CN/translation.md) · [Advanced use](advanced/README.md) · [Model setup](model-providers.md) · [Privacy](privacy.md#optional-providers)

On Linux, open the panel's tool area and select the **文** icon to enter Translation. Translation uses the editable draft above the tools. With IBus active, this is the composition from the current nonprivate field. Suzaku does not read the clipboard, a text selection, or surrounding input history for this action.

## Request and use a translation

1. Set **From** to **Auto** for detection, or choose the source language explicitly.
2. Choose **To**: English, Simplified Chinese, Japanese, Korean, Spanish, French, German, or Portuguese. Hover over an abbreviated button for its full name.
3. Click **Translate** to make a request. Automatic candidate predictions can remain off; translation does not enable them.
4. Use the left/right arrows to page through a long result. Check the text, then select **Use draft** to replace the draft with the complete translation. This does not commit to the application; Enter or an explicit send is still required.

In IBus mode, replacement requires acknowledgment from the current host, context, and revision. A refusal or missing acknowledgment preserves the source without automatic retry. A confirmed replacement closes Translation and restores candidates. A late acknowledgment cannot close a tool or a newer translation opened afterward. Clicking an already selected source or target language does not cancel an active request or clear its result.

A Translate press belongs to the original field and source. If the field or source changes, or the action is cancelled before release, releasing the button cannot send the new draft; click again explicitly. A state-only refresh in the same field does not cancel it. See the [translation request audit](bug-audit-translation-2026-09-23.md).

After a confirmed replacement, immediate screen-keyboard input continues from the confirmed translation even if its matching snapshot arrives later. Follow-up text waits for that version before sending. A field change discards the old target; disconnection or conflicting physical input retains recovery text rather than overwriting or retrying. See the [insertion follow-up audit](bug-audit-insertion-followup-2026-09-23.md).

## Configure the model and consent

Translation shares the model, protocol, endpoint, credential reference, and cloud consent from [Model services](model-providers.md). Local discovery considers installed models and prefers LLaMA; it does not download weights, enable cloud access, or change the input language. Supported HTTP adapters include Ollama `/api/chat` and the configured compatible chat-completions profiles.

Translation uses a separate prompt and `TranslationProvider`. It does not use candidate-completion prompts, handwriting hints, or committed context. Cloud translation still requires explicit cloud consent and credentials.

Only the confirmed model target is used. After saving a change, reload from the tray. Before sending, the panel compares the disk target and consent with its confirmed configuration. A conflict or read failure requests a reload and sends the draft to neither target. Disk revocation can stop a later request, but cannot retract data already sent.

## Limits and result checks

A request accepts at most 1,000 source characters and 2,000 translated characters. The complete operation, including model discovery, has a 30-second deadline. A response must contain the complete translation: empty, truncated, oversized, and unsupported-control-character results are rejected. Compatible tool handoffs, unknown finish states, and incorrectly typed fields are not complete translations. `stop` and older missing/`null` finish states are supported; model tools are never executed.

Generation uses ordinary text rather than the candidate JSON schema, which can damage non-Latin output on small models. Obvious Latin-only output for a Chinese, Japanese, or Korean target is rejected, but script detection cannot establish meaning or completeness.

The prompt asks the model to preserve questions, negation, numbers, and paragraphs. If the number of `?` and `？` characters decreases, Suzaku rejects the result and keeps the source rather than adding question marks to an answer. This is a conservative punctuation check, not semantic validation: a wrong translation may still contain the expected marks, and a valid translation that omits one may be rejected. Errors in a question without a question mark can escape this check.

| Request size | Output-token limit | Ollama context |
| --- | ---: | ---: |
| Source at most 512 UTF-8 bytes, with system and user messages totaling at most 1,280 bytes | 512 | 2,048 |
| Larger request within the source limit | 4,096 | 8,192 |

Translation uses temperature `0` where the chosen protocol supports sampling. The explicit `chat-completions-low` profile omits temperature. The shorter Ollama context matches candidate requests to avoid repeated context-size changes and model reloads. The translation deadline remains 30 seconds, independent of candidate temperature and [prediction timing](model-providers.md#choose-how-long-to-wait).

The current composition editor is single-line. Result paging preserves paragraphs for preview; replacing the draft converts newlines and tabs to spaces. Eight translation targets are request capabilities, not eight Pinyin/romaji engines: input remains English, Chinese, and Japanese.

## Cancel or recover from failure

Editing the source, changing a language, leaving Translation, hiding the panel, changing IBus context, or reloading configuration invalidates unused results. **Cancel** discards the result and work that has not been sent. It cannot retract text already received by a service; started calls remain bounded by timeout without blocking the UI.

A failure leaves the draft unchanged. Suzaku does not retry secretly or switch to a cloud service. Source and translation remain in memory and are excluded from settings, backups, and logs. Check the target application before manually retrying an unconfirmed replacement, because lack of acknowledgment is not proof that the action was unapplied.

## Check translation quality

Quality depends on the chosen model's language ability, especially with small local models. Local `llama3.2:3b` synthetic testing returned text in all eight languages, but also found omissions and mistranslations in Japanese and untranslated English fragments in Korean. Preserving a greeting's question form and rejecting one malformed Japanese question did not resolve those semantic problems. See the [real-model audit](bug-audit-model-latency-2026-09-24.md).

Review a translation before replacing the draft. Script and punctuation checks, ordinary regression tests, and successful HTTP calls are not language-quality assessments. Choose a more capable multilingual model when needed; this feature will not replace or download one automatically. The earlier full account remains in the [Chinese migration reference](zh-CN/translation.md).
