//! Request-policy regressions through finite HTTP fixtures, never a real model.
use super::*;
use crate::languages::llm::LlmCompletionProvider;
use crate::prediction::PredictionOutput;
use std::{net::TcpListener, thread};

fn input(language: &str, seed: &str, phrase: &str) -> PredictionInput {
    PredictionInput {
        language_id: language.into(),
        seed_text: seed.into(),
        normalized_phrase: phrase.into(),
        context_before_cursor: String::new(),
        confidence: 1.0,
        degraded: false,
    }
}

#[test]
fn standard_readings_can_offer_a_second_conversion_without_rewriting_a_continuation() {
    for (draft, alternative) in [
        (
            input("zh-Hans", "mingtianxiawuqu", "明天下午去"),
            "明天下午取",
        ),
        (input("zh-Hans", "wyzg", "我要这个"), "我有资格"),
        (input("zh-Hans", "shi'jian", "时间"), "实践"),
        (input("ja", "ashitaha", "明日は"), "あしたは"),
        (input("ja", "hashi", "橋"), "箸"),
    ] {
        let reply = json!({"candidates":[draft.normalized_phrase, alternative]}).to_string();
        for ollama in [false, true] {
            let rows = fetch(&draft, body(&reply, ollama), false, ollama, None).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].text, alternative);
            let deep = Some(PredictionOutput::SentenceContinuation);
            assert_eq!(
                fetch_with_output(&draft, body(&reply, ollama), deep, ollama, None),
                Err(PredictionError::NoCandidates)
            );
        }
        let task = PredictionRequest::new(1, draft);
        let (prompt, _) = completion_prompt(
            &task,
            DEFAULT_IME_SYSTEM_PROMPT,
            None,
            ReplyFormat::Drafts,
            2,
            "",
        );
        assert!(prompt.contains("one possible reading"));
        assert!(prompt.contains("without extra words or punctuation"));
        assert!(!prompt.contains(DEFAULT_IME_SYSTEM_PROMPT));
        let (custom, data) = completion_prompt(
            &task,
            "Use a friendly tone.",
            None,
            ReplyFormat::Drafts,
            2,
            "",
        );
        assert!(custom.starts_with("Use a friendly tone."));
        assert!(custom.ends_with(prompt.as_str()));
        let input: Value = serde_json::from_str(&data).unwrap();
        assert_eq!(input["raw_composition"], task.input.seed_text);
        assert_eq!(input["local_conversion"], task.input.normalized_phrase);
        for invalid in [
            "",
            "!",
            "ABC",
            "result: 翻译",
            "日123",
            "😀漢",
            "我\n好",
            "別の文。",
        ] {
            assert!(!useful_candidate(invalid, &task.input), "{invalid:?}");
        }
    }
}

#[test]
fn standard_reading_alternatives_do_not_replace_literal_text_or_padding() {
    for draft in [
        input("en", "shu", "shut"),
        input("zh-Hans", "  nihao", "  你好"),
        input("zh-Hans", "nihao ", "你好"),
        input("zh-Hans", "nihao", "你好 "),
        input("zh-Hans", "ni hao", "你 好"),
        input("zh-Hans", "nihao", "你hao"),
        input("zh-Hans", "明天xiawuqu", "明天下午去"),
        input("zh-Hans", "nihao?", "你好？"),
        input("zh-Hans", "v1.0", "版本"),
        input("ja", "nihongo", " 日本語"),
        input("ja", "日本語", "日本語"),
        input("ja", "次のhashi", "次の橋"),
        input("ja", "hashi", "橋！"),
    ] {
        assert!(!useful_candidate("別", &draft), "{draft:?}");
        let task = PredictionRequest::new(1, draft);
        let (prompt, _) = completion_prompt(
            &task,
            DEFAULT_IME_SYSTEM_PROMPT,
            None,
            ReplyFormat::Drafts,
            2,
            "",
        );
        assert!(prompt.contains("Start both results with local_conversion exactly"));
    }
}

#[test]
fn standard_english_explains_the_existing_budget_without_limiting_long_continuations() {
    let draft = input("en", "we can meet", "we can meet");
    let short = "we can meet in person after work on Friday.";
    let long = "we can meet in person if that works for you.";
    let reply = json!({"candidates":[long, short]}).to_string();
    for ollama in [false, true] {
        let rows = fetch(&draft, body(&reply, ollama), false, ollama, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].text, short);
        let deep = Some(PredictionOutput::SentenceContinuation);
        let rows = fetch_with_output(&draft, body(&reply, ollama), deep, ollama, None).unwrap();
        assert_eq!(rows[0].text, long);
    }
    let mut task = PredictionRequest::new(1, draft);
    let instruction = |request: &PredictionRequest| {
        completion_prompt(
            request,
            DEFAULT_IME_SYSTEM_PROMPT,
            None,
            ReplyFormat::Drafts,
            2,
            "",
        )
        .0
    };
    assert!(instruction(&task).contains("at most six words"));
    task.output = PredictionOutput::SentenceContinuation;
    assert!(!instruction(&task).contains("at most six words"));
}

fn choice(content: &str) -> Value {
    json!({"message":{"content":content},"finish_reason":"stop"})
}

fn body(content: &str, ollama: bool) -> String {
    if ollama {
        json!({"done":true,"done_reason":"stop","message":{"content":content}}).to_string()
    } else {
        json!({"choices":[choice(content)]}).to_string()
    }
}

fn fetch(
    input: &PredictionInput,
    body: String,
    legacy: bool,
    ollama: bool,
    limits: Option<crate::prediction::PredictionLimits>,
) -> Result<Vec<PredictionCandidate>, PredictionError> {
    fetch_with_output(
        input,
        body,
        (!legacy).then_some(PredictionOutput::CompleteDraftReplacement),
        ollama,
        limits,
    )
}

// None exercises the legacy trait, which has no task selector.
fn fetch_with_output(
    input: &PredictionInput,
    body: String,
    output: Option<PredictionOutput>,
    ollama: bool,
    limits: Option<crate::prediction::PredictionLimits>,
) -> Result<Vec<PredictionCandidate>, PredictionError> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let path = if ollama {
        "/api/chat"
    } else {
        "/v1/chat/completions"
    };
    let endpoint = format!("http://{}{path}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        if ollama {
            let (mut stream, _) = test_server::accept(&listener);
            let wire = test_server::read_request(&mut stream).unwrap();
            assert!(wire.starts_with("GET /api/tags "));
            assert!(!wire.to_ascii_lowercase().contains("\r\nauthorization:"));
            let inventory = json!({"models":[{"name":"synthetic-choice-policy"}]}).to_string();
            test_server::respond(&mut stream, "200 OK", &inventory).unwrap();
        }
        let (mut stream, _) = test_server::accept(&listener);
        let wire = test_server::read_request(&mut stream).unwrap();
        assert!(wire.starts_with(&format!("POST {path} ")));
        assert!(!wire.to_ascii_lowercase().contains("\r\nauthorization:"));
        test_server::respond(&mut stream, "200 OK", &body).unwrap();
        serde_json::from_str::<Value>(wire.split_once("\r\n\r\n").unwrap().1).unwrap()
    });
    let provider = HttpModelProvider::new(ModelProviderConfig {
        protocol: if ollama {
            ModelProtocol::Ollama
        } else {
            ModelProtocol::ChatCompletions
        },
        endpoint,
        model: "synthetic-choice-policy".into(),
        ..Default::default()
    });
    let result = if let Some(output) = output {
        let mut request = PredictionRequest::new(23, input.clone());
        request.output = output;
        if let Some(limits) = limits {
            request.limits = limits;
        }
        provider
            .predict(&request, &PredictionCancellation::default())
            .map(|response| {
                response.validate_for(&request).unwrap();
                response.candidates
            })
    } else {
        assert!(limits.is_none());
        provider
            .generate_checked(input)
            .map(|rows| rows.into_iter().map(Into::into).collect())
    };
    let sent = server.join().unwrap();
    let continuation = output == Some(PredictionOutput::SentenceContinuation);
    assert_eq!(sent["model"], "synthetic-choice-policy");
    assert_eq!(sent["stream"], false);
    let fields: Value =
        serde_json::from_str(sent["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(fields["raw_composition"], input.seed_text);
    assert_eq!(fields["local_conversion"], input.normalized_phrase);
    if continuation {
        let system = sent["messages"][0]["content"].as_str().unwrap();
        assert!(system.contains("sentence continuation"));
        assert!(system.contains("Skip punctuation-only endings"));
        assert!(!system.contains("one short continuation"));
        if input.seed_text == "qzx" {
            assert_ne!(fields["suggestion_mode"], "complete_word");
        }
    }
    if ollama {
        let rows = &sent["format"]["properties"]["candidates"];
        assert_eq!(rows["minItems"], if continuation { 0 } else { 2 });
        let cap = if continuation {
            limits.unwrap_or_default().max_candidates.min(2)
        } else {
            2
        };
        assert_eq!(rows["maxItems"], cap);
        assert_eq!(rows["items"], json!({"type":"string"}));
        assert!(sent.get("reasoning_effort").is_none());
    } else {
        assert_eq!(sent["reasoning_effort"], "none");
        assert_eq!(sent["max_completion_tokens"], 256);
        assert!(sent.get("max_tokens").is_none());
        assert!(sent.get("format").is_none());
    }
    result
}

#[test]
fn only_explicit_chat_profiles_with_a_stable_long_boundary_request_endings() {
    let en = "  Keep  these exact spaces while you check the figures for ";
    let mut task = PredictionRequest::new(5, input("en", en, en));
    let provider = |protocol| {
        HttpModelProvider::new(ModelProviderConfig {
            protocol,
            model: "arbitrary-identity".into(),
            ..Default::default()
        })
    };
    let direct = provider(ModelProtocol::ChatCompletionsReasoning);
    assert_eq!(direct.reply_format(&task), ReplyFormat::Drafts);
    task.output = PredictionOutput::SentenceContinuation;
    for profile in [
        ModelProtocol::Auto,
        ModelProtocol::Ollama,
        ModelProtocol::OpenAiCompatible,
    ] {
        assert_eq!(provider(profile).reply_format(&task), ReplyFormat::Drafts);
    }
    for profile in [
        ModelProtocol::ChatCompletions,
        ModelProtocol::ChatCompletionsReasoning,
    ] {
        let mut p = provider(profile);
        assert_eq!(p.reply_format(&task), ReplyFormat::Endings);
        let sent: Value =
            serde_json::from_str(&p.prediction_body(&task, p.reply_format(&task))).unwrap();
        let instruction = sent["messages"][0]["content"].as_str().unwrap();
        assert!(
            instruction.contains("continuations") && instruction.contains("after raw_composition")
        );
        assert!(!instruction.contains("complete drafts"));
        p.config.handwriting_hint = Some("pen".into());
        assert_eq!(p.reply_format(&task), ReplyFormat::Drafts);
        p.config.handwriting_hint = None;
        p.config.system_prompt = "My own prompt".into();
        assert_eq!(p.reply_format(&task), ReplyFormat::Drafts);
    }
    for draft in [
        input("en", "hello ", "hello "),
        input("en", en.trim_end(), en),
        input("ja", &"q".repeat(45), ""),
        input("zh-Hans", &format!("{}fag", "报告".repeat(21)), ""),
        input("ja", &format!("{}kyo", "資料".repeat(21)), ""),
        input("zh-Hans", &format!("path/{}", "报告".repeat(21)), ""),
        input("ja", &"あ".repeat(39), ""),
        input("unknown", en, en),
    ] {
        task.input = draft;
        assert_eq!(direct.reply_format(&task), ReplyFormat::Drafts);
    }
    task.input = input("ja", &"あ".repeat(40), "");
    assert_eq!(direct.reply_format(&task), ReplyFormat::Endings);
    let head =
        "資料の内容はまだ確認中ですので、関係者全員の確認が終わるまでは、このファイルを社外に";
    task.input = input("ja", &format!("{head}kyouyuu"), &format!("{head}共有"));
    assert_eq!(direct.reply_format(&task), ReplyFormat::Endings);
    let sent: Value =
        serde_json::from_str(&direct.prediction_body(&task, direct.reply_format(&task))).unwrap();
    assert!(
        sent["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("after local_conversion")
    );
}

#[test]
fn endings_reconstruct_only_the_requested_anchor_before_validation_and_selection() {
    let en = "  Keep  these exact spaces while you check the figures for  ";
    let zh = "我们还在核对报告最后两列的数字。在双方确认数据完全一致之前，请先不要把这份材料";
    let ja = "資料の内容はまだ確認中ですので、関係者全員の確認が終わるまでは、このファイルを社外に";
    let output = Some(PredictionOutput::SentenceContinuation);
    for (draft, ending) in [
        (input("en", en, "different local completion"), "next week."),
        (
            input("zh-Hans", &format!("{zh}fagei"), &format!("{zh}发给")),
            "其他人。",
        ),
        (
            input("ja", &format!("{ja}kyouyuu"), &format!("{ja}共有")),
            "しないでください。",
        ),
    ] {
        let prefix = if draft.language_id == "en" {
            en
        } else {
            &draft.normalized_phrase
        };
        let expected = format!("{prefix}{ending}");
        let invalid = json!({"continuations":[expected], "candidates":[expected]}).to_string();
        let reply = json!({"continuations":[
            null, {"text":ending,"kind":"sentence"}, "", "…", "line\nbreak", expected,
            "長".repeat(161), r#"{"raw_composition":1,"local_conversion":2}"#,
            format!("{}{}", draft.seed_text.split_whitespace().collect::<Vec<_>>().join(" "), ending),
            ending, ending,
        ]}).to_string();
        let response = json!({"choices":[
            choice(&invalid),
            {"message":{"content":json!({"continuations":["incomplete"]}).to_string()},"finish_reason":"length"},
            choice(&reply),
        ]}).to_string();
        let result = fetch_with_output(&draft, response, output, false, None).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].text, expected);
        // The same suffix cannot be appended implicitly or via a full-draft
        // envelope. Older providers can still return the exact full text.
        let rows = json!({"candidates":[ending,expected]}).to_string();
        let legacy = fetch_with_output(&draft, body(&rows, false), output, false, None).unwrap();
        assert_eq!(legacy, result);
        assert_eq!(
            fetch_with_output(&draft, body(ending, false), output, false, None),
            Err(PredictionError::NoCandidates)
        );
        assert_eq!(
            fetch_with_output(&draft, body(&reply, false), None, false, None),
            Err(PredictionError::NoCandidates)
        );
    }
}

#[test]
fn compact_endings_keep_editor_spacing_and_honor_scalar_and_row_budgets() {
    let prefix = "  We will review the figures together before sharing them with  ";
    let draft = input("en", prefix, prefix);
    let content = json!({"continuations":["例".repeat(5),"   Jo.","Jo.","B.","C."]}).to_string();
    let limits = crate::prediction::PredictionLimits {
        max_candidates: 2,
        max_generated_chars: 3,
    };
    let rows = fetch_with_output(
        &draft,
        body(&content, false),
        Some(PredictionOutput::SentenceContinuation),
        false,
        Some(limits),
    )
    .unwrap();
    assert_eq!(
        rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
        [format!("{prefix}Jo."), format!("{prefix}B.")]
    );
}

#[test]
fn continuation_budgets_the_actual_prefix_before_selecting_and_capping_http_rows() {
    let draft = input("en", "hel", "hello");
    let output = Some(PredictionOutput::SentenceContinuation);
    for ollama in [false, true] {
        let content = json!({"candidates":["hello!", "help", "held", "hell"]}).to_string();
        for max_candidates in [1, 6] {
            let limits = crate::prediction::PredictionLimits {
                max_candidates,
                max_generated_chars: 1,
            };
            let rows =
                fetch_with_output(&draft, body(&content, ollama), output, ollama, Some(limits))
                    .unwrap();
            let texts = rows.iter().map(|row| row.text.as_str()).collect::<Vec<_>>();
            assert_eq!(texts, &["help", "held"][..max_candidates.min(2)]);
        }
    }
}

#[test]
fn sentence_continuation_keeps_english_draft_and_allows_longer_and_uncommon_text() {
    let constrained = "  Review  only this project and do not modify ";
    let suffix = "any files until I have checked the proposed changes.";
    assert!(suffix.split_whitespace().count() > 6);
    for (draft, text) in [
        (
            input("en", constrained, constrained),
            format!("{constrained}{suffix}"),
        ),
        (input("en", "qzx", "qzx"), "qzx is still pending.".into()),
        (
            input("en", "  hel", "  hello"),
            "  help me review it.".into(),
        ),
    ] {
        for ollama in [false, true] {
            let content = json!({"candidates":[text]}).to_string();
            let response = body(&content, ollama);
            assert_eq!(
                fetch(&draft, response.clone(), false, ollama, None),
                Err(PredictionError::NoCandidates)
            );
            let rows = fetch_with_output(
                &draft,
                response,
                Some(PredictionOutput::SentenceContinuation),
                ollama,
                None,
            )
            .unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].text, text);
        }
    }
}

#[test]
fn continuation_filters_rewrites_and_echoes_before_selecting_siblings_and_choices() {
    for (draft, bad, good) in [
        (
            input("zh-Hans", "mingtiankaihui", "明天开会"),
            "明天开会。",
            "明天开会前再确认一下。",
        ),
        (
            input("ja", "ashitanokaigi", "明日の会議"),
            "明日の会議…",
            "明日の会議について。",
        ),
        (
            input("en", "Version ", "Version "),
            "Version …",
            "Version ２",
        ),
        (
            input("en", "  hel", "  hel"),
            "  hel there.",
            "  help me review it.",
        ),
        (
            input("en", "  Preview  only ", "  Preview  only "),
            "Preview only these files.",
            "  Preview  only these files.",
        ),
        (
            input("zh-Hans", "乾，元亨", "乾，元亨"),
            "坤，元亨，利牝马之贞。",
            "乾，元亨，利贞。",
        ),
        (
            input("zh-Hans", "nihao", "你好"),
            "您好，请稍等。",
            "你好，请稍等。",
        ),
        (
            input("ja", "この文だけ", "この文だけ"),
            "この段落を確認します。",
            "この文だけ確認します。",
        ),
        (
            input("ja", "nihongo", "日本語"),
            "英語を練習します。",
            "日本語を練習します。",
        ),
        (
            input("zh-Hans", "  2026-12-12 ", "  2026-12-12 "),
            "明天开会。",
            "  2026-12-12 开会。",
        ),
        (
            input("ja", "https://example.org/", "https://example.org/"),
            "こちらです。",
            "https://example.org/ を参照してください。",
        ),
        (input("zh-Hans", "  qian", ""), "乾，元亨。", "  乾，元亨。"),
        (
            input("ja", "kotoba", ""),
            "more words",
            "言葉の意味を調べます。",
        ),
    ] {
        for ollama in [false, true] {
            let invalid = json!({"candidates":[bad, draft.normalized_phrase]}).to_string();
            let valid = json!({"candidates":[bad, good]}).to_string();
            let output = Some(PredictionOutput::SentenceContinuation);
            let mut replies = vec![body(&valid, ollama)];
            if !ollama {
                // A structured choice containing only rewrites or the unchanged
                // draft must not win over a later useful choice.
                replies.push(json!({"choices":[choice(&invalid),choice(&valid)]}).to_string());
            }
            for reply in replies {
                let rows = fetch_with_output(&draft, reply, output, ollama, None).unwrap();
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].text, good);
            }
            for content in [invalid.as_str(), r#"{"candidates":[]}"#] {
                assert_eq!(
                    fetch_with_output(&draft, body(content, ollama), output, ollama, None),
                    Err(PredictionError::NoCandidates)
                );
            }
        }
    }
}

fn cases() -> [PredictionInput; 3] {
    [
        input("en", "hel", "hel"),
        input("zh-Hans", "nihao", "你好"),
        input("ja", "nihongo", "日本語"),
    ]
}

fn rejected(input: &PredictionInput) -> Vec<String> {
    vec![
        input.normalized_phrase.clone(),
        "unrelated response".into(),
        format!(
            "{}{{\"local_conversion\":1,\"raw_composition\":2}}",
            input.normalized_phrase
        ),
    ]
}

fn expected(input: &PredictionInput) -> Vec<String> {
    match input.language_id.as_str() {
        "en" => [
            "hello",
            "help",
            "helmet",
            "hello world",
            "hello there",
            "hello friend",
        ],
        "zh-Hans" => [
            "你好呀",
            "你好啊",
            "你好吗",
            "你好，很高兴认识你。",
            "你好，请多指教。",
            "你好，我们开始吧。",
        ],
        "ja" => [
            "日本語入力",
            "日本語変換",
            "日本語学習",
            "日本語で入力しています。",
            "日本語を勉強しています。",
            "日本語で確認します。",
        ],
        _ => unreachable!(),
    }
    .map(String::from)
    .to_vec()
}

#[test]
fn unusable_structured_choices_do_not_hide_valid_siblings_after_request_filtering() {
    for input in cases() {
        let text = expected(&input).remove(0);
        assert!(useful_candidate(&text, &input));
        assert!(
            rejected(&input)
                .iter()
                .all(|text| !useful_candidate(text, &input))
        );
        let bad = json!({"candidates":rejected(&input)}).to_string();
        for typed in [false, true] {
            let good = if typed {
                json!({"candidates":[{"text":text,"kind":"word"}]}).to_string()
            } else {
                text.clone()
            };
            for bad_first in [false, true] {
                let bad = format!("```json\n{bad}\n```");
                let choices = if bad_first {
                    vec![choice(&bad), choice(&good)]
                } else {
                    vec![choice(&good), choice(&bad)]
                };
                for legacy in [false, true] {
                    let rows = fetch(
                        &input,
                        json!({"choices":choices}).to_string(),
                        legacy,
                        false,
                        None,
                    )
                    .expect("unusable structured choice must not hide a valid sibling");
                    assert_eq!(rows.len(), 1);
                    assert_eq!(rows[0].text, text);
                    assert_eq!(rows[0].kind, typed.then_some(PredictionKind::Word));
                }
            }
        }
    }
}

#[test]
fn rejected_structured_rows_do_not_consume_usable_output_slots() {
    for input in cases() {
        let expected = expected(&input);
        assert!(expected.iter().all(|text| useful_candidate(text, &input)));
        for typed in [false, true] {
            let values: Vec<_> = rejected(&input)
                .into_iter()
                .chain(expected.iter().cloned())
                .map(|text| {
                    if typed {
                        json!({"text":text,"kind":"word"})
                    } else {
                        json!(text)
                    }
                })
                .collect();
            let content = json!({"candidates":values}).to_string();
            for ollama in [false, true] {
                for legacy in [false, true] {
                    let rows = fetch(&input, body(&content, ollama), legacy, ollama, None).unwrap();
                    let limit = if typed { 6 } else { 3 };
                    assert_eq!(
                        rows.iter().map(|row| &row.text).collect::<Vec<_>>(),
                        expected[..limit].iter().collect::<Vec<_>>()
                    );
                    assert!(
                        rows.iter()
                            .all(|row| row.kind == typed.then_some(PredictionKind::Word))
                    );
                }
            }
        }
    }
}

#[test]
fn rejected_plain_lines_do_not_hide_later_valid_lines_or_consume_the_three_row_cap() {
    let input = input("en", "hel", "hel");
    let content = "hel\nunrelated response\nhel there\nhel now\nhel later\nhel again\nhello\nhelp\nhelmet\nhello friend";
    for legacy in [false, true] {
        let rows = fetch(&input, body(content, false), legacy, false, None).unwrap();
        assert_eq!(
            rows.iter().map(|row| row.text.as_str()).collect::<Vec<_>>(),
            ["hello", "help", "helmet"]
        );
        assert!(rows.iter().all(|row| row.kind.is_none()));
    }
}

#[test]
fn request_filtering_keeps_scan_bounds_priority_empty_errors_and_dynamic_budgets() {
    let input = input("en", "hel", "hel");
    for ollama in [false, true] {
        let mut values: Vec<_> = (0..12).map(|i| json!(format!("unrelated {i}"))).collect();
        values.push(json!("hello"));
        for legacy in [false, true] {
            assert_eq!(
                fetch(
                    &input,
                    body(&json!({"candidates":values}).to_string(), ollama),
                    legacy,
                    ollama,
                    None
                ),
                Err(PredictionError::NoCandidates)
            );
            assert_eq!(
                fetch(
                    &input,
                    body(&json!({"candidates":rejected(&input)}).to_string(), ollama),
                    legacy,
                    ollama,
                    None
                ),
                Err(PredictionError::NoCandidates)
            );
        }
        let content = json!({"candidates":["hel", "hello", "help"]}).to_string();
        let rows = fetch(
            &input,
            body(&content, ollama),
            false,
            ollama,
            Some(crate::prediction::PredictionLimits {
                max_candidates: 1,
                max_generated_chars: 1,
            }),
        )
        .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].text, "help");
    }
    let selected = json!({"candidates":[{"text":"hello world","kind":"sentence"}]}).to_string();
    let later = json!({"candidates":[{"text":"helmet","kind":"word"}]}).to_string();
    for legacy in [false, true] {
        let choices = vec![choice("hello plainly"), choice(&selected), choice(&later)];
        let rows = fetch(
            &input,
            json!({"choices":choices}).to_string(),
            legacy,
            false,
            None,
        )
        .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].text, "hello world");
        assert_eq!(rows[0].kind, Some(PredictionKind::Sentence));
    }
}
