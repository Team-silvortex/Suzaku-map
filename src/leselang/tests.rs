use super::*;

fn host(grants: &[&str], language: &str, draft: &str) -> LocalHost {
    LocalHost::new(&RunOptions {
        language: language.into(),
        draft: draft.into(),
        grants: grants.iter().map(|s| (*s).into()).collect(),
        ..RunOptions::default()
    })
    .unwrap()
}

fn request(operation: &str, arguments: Value) -> Value {
    json!({"operation":operation,"arguments":arguments})
}

#[test]
fn discovery_preserves_the_original_seven_and_adds_only_local_scalar_operations() {
    let description = catalog();
    assert_eq!(description["schema_version"], 1);
    assert_eq!(description["profile"], PROFILE);
    let operations = description["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 18);
    assert_eq!(
        operations[..7]
            .iter()
            .map(|operation| operation["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "suzaku.revision",
            "suzaku.draft.read",
            "suzaku.draft.replace",
            "suzaku.candidates.list",
            "suzaku.candidates.select",
            "suzaku.language.read",
            "suzaku.language.set",
        ]
    );
    for operation in operations {
        exact(operation, &["name", "parameters", "result", "capability"]).unwrap();
        assert!(GRANTS.contains(&operation["capability"].as_str().unwrap()));
        assert!(!operation["name"].as_str().unwrap().contains("commit"));
    }
    let mut denied = host(&[], "en", "hel");
    for operation in operations {
        assert_eq!(
            denied.dispatch(&request(operation["name"].as_str().unwrap(), json!({}))),
            Err("capability_denied")
        );
    }
    assert_eq!((denied.effects, denied.revision), (0, 0));
}

#[test]
fn independent_grants_cannot_escalate_through_arguments_or_unknown_operations() {
    let mut reader = host(&["suzaku.read"], "en", "hel");
    assert_eq!(
        reader.dispatch(&request("suzaku.language.read", json!({}))),
        Ok(json!("en"))
    );
    assert_eq!(
        reader.dispatch(&request(
            "suzaku.draft.replace",
            json!({"text":"world","revision":"0"})
        )),
        Err("capability_denied")
    );
    assert_eq!(
        reader.dispatch(&request(
            "suzaku.language.set",
            json!({"language":"ja","revision":"0"})
        )),
        Err("capability_denied")
    );
    assert_eq!(
        reader.dispatch(&request("system.shell", json!({}))),
        Err("unknown_operation")
    );
    assert_eq!(
        reader.dispatch(&request(
            "suzaku.revision",
            json!({"grants":["suzaku.edit"]})
        )),
        Err("invalid_fields")
    );
    assert_eq!(reader.revision, 0);
    for grants in [
        vec!["suzaku.edit".into(), "suzaku.edit".into()],
        vec!["all".into()],
    ] {
        assert!(
            LocalHost::new(&RunOptions {
                grants,
                ..RunOptions::default()
            })
            .is_err()
        );
    }
}

#[test]
fn writes_are_revision_checked_before_mutation_and_never_commit() {
    let mut state = host(&GRANTS, "en", "hel");
    let before = state.engine.snapshot();
    assert_eq!(
        state.dispatch(&request(
            "suzaku.draft.replace",
            json!({"text":"world","revision":"1"})
        )),
        Err("stale_revision")
    );
    assert_eq!(state.engine.snapshot(), before);
    assert_eq!(
        state.dispatch(&request(
            "suzaku.draft.replace",
            json!({"text":"world","revision":"0"})
        )),
        Ok(json!("1"))
    );
    assert_eq!(state.engine.snapshot().seed_text, "world");
    assert_eq!(
        state.dispatch(&request(
            "suzaku.language.set",
            json!({"language":"ja-JP","revision":"1"})
        )),
        Ok(json!("2"))
    );
    assert_eq!(state.engine.snapshot().active_language, "ja");
    assert!(state.engine.snapshot().committed_text.is_empty());
    assert_eq!(state.revision, 2);
    assert_eq!(state.effects, 2);
    state.revision = u64::MAX;
    let snapshot = state.engine.snapshot();
    assert_eq!(
        state.dispatch(&request(
            "suzaku.draft.replace",
            json!({"text":"","revision":u64::MAX.to_string()})
        )),
        Err("revision_exhausted")
    );
    assert_eq!(state.engine.snapshot(), snapshot);
}

#[test]
fn built_in_english_chinese_and_japanese_candidates_use_actual_text() {
    for (language, seed, expected) in [
        ("en", "hel", "hello"),
        ("zh-Hans", "nihao", "你好"),
        ("ja", "nihongo", "日本語"),
    ] {
        let mut state = host(&GRANTS, language, seed);
        let candidates = state
            .dispatch(&request("suzaku.candidates.list", json!({})))
            .unwrap();
        let index = candidates
            .as_array()
            .unwrap()
            .iter()
            .position(|v| v == expected)
            .unwrap_or_else(|| panic!("{language}: {candidates}"));
        assert_eq!(
            state.dispatch(&request(
                "suzaku.candidates.select",
                json!({"index":index.to_string(),"revision":"0"})
            )),
            Ok(json!("1"))
        );
        assert_eq!(
            state.dispatch(&request("suzaku.draft.read", json!({}))),
            Ok(json!(expected))
        );
        assert!(state.engine.snapshot().committed_text.is_empty());
    }
}

#[test]
fn candidate_indices_languages_and_drafts_fail_explicitly_without_silent_noops() {
    let mut state = host(&GRANTS, "en", "hel");
    let before = state.engine.snapshot();
    for call in [
        request(
            "suzaku.candidates.select",
            json!({"index":"9999","revision":"0"}),
        ),
        request(
            "suzaku.candidates.select",
            json!({"index":-1,"revision":"0"}),
        ),
        request(
            "suzaku.language.set",
            json!({"language":"unknown","revision":"0"}),
        ),
        request(
            "suzaku.draft.replace",
            json!({"text":"\nsecret","revision":"0"}),
        ),
        request(
            "suzaku.draft.replace",
            json!({"text":"x".repeat(257),"revision":"0"}),
        ),
        request(
            "suzaku.draft.replace",
            json!({"text":"x","revision":"0","force":true}),
        ),
    ] {
        assert!(state.dispatch(&call).is_err());
        assert_eq!(state.engine.snapshot(), before);
        assert_eq!((state.effects, state.revision), (0, 0));
    }
    assert!(
        LocalHost::new(&RunOptions {
            language: "ko".into(),
            ..RunOptions::default()
        })
        .is_err()
    );
    assert!(valid_draft(&"界".repeat(256)).is_ok());
    assert!(valid_draft(&"😀".repeat(256)).is_ok());
    assert!(valid_draft(&"😀".repeat(257)).is_err());
}

#[test]
fn integer_scalars_never_round_or_accept_noncanonical_encodings() {
    for raw in [
        json!(0),
        json!(-1),
        json!(1.0),
        json!(null),
        json!(true),
        json!(""),
        json!("01"),
        json!("+1"),
        json!("-1"),
        json!("1e3"),
        json!("18446744073709551616"),
    ] {
        assert!(integer(&raw).is_err(), "{raw}");
    }
    for n in [0, 1, 9007199254740993, u64::MAX] {
        assert_eq!(integer(&json!(n.to_string())), Ok(n));
    }
}

#[test]
fn duplicate_keys_in_envelopes_nested_arguments_reports_and_arrays_are_rejected() {
    for raw in [
        r#"{"kind":"request","kind":"report"}"#,
        r#"{"request":{"arguments":{"revision":"0","revision":"1"}}}"#,
        r#"[{"type":"integer","type":"string"}]"#,
        r#"{"result":{"value":"1","value":"2"}}"#,
        r#"{} {}"#,
    ] {
        assert!(strict_json::parse(raw.as_bytes()).is_err());
    }
    assert_eq!(
        strict_json::parse(br#"{"list":[null,true,1,-1,1.5,"ok"]}"#).unwrap(),
        json!({"list":[null,true,1,-1,1.5,"ok"]})
    );
}

#[test]
fn request_scope_sequence_version_and_budgets_precede_dispatch() {
    let scope = json!({"window":"suzaku_local","epoch":"boot","session":"run"});
    let valid = json!({"transport_version":1,"window":"suzaku_local","epoch":"boot","session":"run","request_id":1,"budget_ms":1000,"operation":"suzaku.revision","arguments":{}});
    validate_request(&valid, &scope, 1).unwrap();
    for (key, value) in [
        ("transport_version", json!(2)),
        ("window", json!("foreign")),
        ("epoch", json!("old")),
        ("session", json!("other")),
        ("request_id", json!(0)),
        ("request_id", json!(1.0)),
        ("budget_ms", json!(0)),
        ("budget_ms", json!(5001)),
        ("budget_ms", json!("1")),
    ] {
        let mut wrong = valid.clone();
        wrong[key] = value;
        assert!(validate_request(&wrong, &scope, 1).is_err());
    }
    assert!(validate_request(&valid, &scope, 2).is_err());
    assert!(validate_request(&valid, &scope, MAX_EFFECTS + 1).is_err());
    let mut extra = valid;
    extra["force"] = json!(true);
    assert!(validate_request(&extra, &scope, 1).is_err());
}

#[test]
fn reports_require_exact_profile_effect_accounting_and_bounded_typed_values() {
    let valid = json!({"schema_version":1,"kind":"operation_task_run","profile":PROFILE,"result":{"type":"integer","value":"42"},"effects":2,"fuel_remaining":9994});
    validate_report(&valid, 2).unwrap();
    for (key, value) in [
        ("schema_version", json!(2)),
        ("kind", json!("other")),
        ("profile", json!("javascript.operations")),
        ("effects", json!(1)),
        ("effects", json!(2.0)),
        ("fuel_remaining", json!(10001)),
        ("result", json!({"type":"integer","value":42})),
        ("result", json!({"type":"string","value":"x".repeat(4097)})),
        ("result", json!({"type":"string_list","value":vec!["x";65]})),
        (
            "result",
            json!({"type":"string_list","value":["x".repeat(4096),"x".to_owned()]}),
        ),
    ] {
        let mut wrong = valid.clone();
        wrong[key] = value;
        assert!(validate_report(&wrong, 2).is_err());
    }
    for result in [
        json!({"type":"string","value":"界"}),
        json!({"type":"boolean","value":true}),
        json!({"type":"none","value":null}),
        json!({"type":"optional_string","value":null}),
        json!({"type":"string_list","value":["hello","你好","日本語"]}),
    ] {
        let mut report = valid.clone();
        report["result"] = result;
        validate_report(&report, 2).unwrap();
    }
}

#[test]
fn runs_are_isolated_and_input_data_does_not_become_language_source() {
    let input = r#"fn main() = system.shell(command: "no")"#;
    let mut first = host(&GRANTS, "en", input);
    let second = host(&GRANTS, "ja", "nihongo");
    first
        .dispatch(&request(
            "suzaku.draft.replace",
            json!({"text":"hello","revision":"0"}),
        ))
        .unwrap();
    assert_eq!(second.revision, 0);
    assert_eq!(second.engine.snapshot().seed_text, "nihongo");
    assert!(first.engine.snapshot().committed_text.is_empty());
    assert!(second.engine.snapshot().committed_text.is_empty());
}

#[test]
fn invalid_public_options_fail_before_even_looking_up_a_worker() {
    let nonexistent = Path::new("/not/a/leselang/worker");
    for timeout in [
        Duration::ZERO,
        Duration::from_millis(99),
        Duration::from_millis(10001),
    ] {
        assert_eq!(
            run(
                nonexistent,
                "fn main() = 42",
                RunOptions {
                    timeout,
                    ..RunOptions::default()
                }
            ),
            Err("invalid_timeout".into())
        );
    }
    assert_eq!(
        run(
            nonexistent,
            &"x".repeat(MAX_SOURCE_BYTES + 1),
            RunOptions::default()
        ),
        Err("invalid_source".into())
    );
    assert_eq!(
        run(nonexistent, "\0", RunOptions::default()),
        Err("invalid_source".into())
    );
    assert_eq!(
        run(
            nonexistent,
            "fn main() = 42",
            RunOptions {
                draft: "\n".into(),
                ..RunOptions::default()
            }
        ),
        Err("invalid_draft".into())
    );
    assert_eq!(
        run(
            nonexistent,
            "fn main() = 42",
            RunOptions {
                grants: vec!["all".into()],
                ..RunOptions::default()
            }
        ),
        Err("invalid_grant".into())
    );
}

#[test]
fn seed_read_and_raw_append_do_not_use_the_selected_preview_as_input() {
    let mut state = host(&GRANTS, "en", "hel");
    let index = state
        .engine
        .candidates()
        .iter()
        .position(|candidate| candidate.text == "hello")
        .unwrap();
    state
        .dispatch(&request(
            "suzaku.candidates.select",
            json!({"index":index.to_string(),"revision":"0"}),
        ))
        .unwrap();
    assert_eq!(
        state.dispatch(&request("suzaku.draft.read", json!({}))),
        Ok(json!("hello"))
    );
    assert_eq!(
        state.dispatch(&request("suzaku.seed.read", json!({}))),
        Ok(json!("hel"))
    );
    assert_eq!(
        state.dispatch(&request(
            "suzaku.draft.append",
            json!({"text":"lo  ","revision":"1"})
        )),
        Ok(json!("2"))
    );
    assert_eq!(state.engine.snapshot().seed_text, "hello  ");
    assert!(state.engine.snapshot().committed_text.is_empty());
}

#[test]
fn new_read_only_operations_share_the_registry_without_changing_revision() {
    let mut state = host(&["suzaku.read"], "en", "hel");
    assert_eq!(
        state.dispatch(&request("suzaku.candidates.count", json!({}))),
        Ok(json!(state.engine.candidates().len().to_string()))
    );
    assert_eq!(
        state.dispatch(&request("suzaku.candidates.selected", json!({}))),
        Ok(json!("0"))
    );
    assert_eq!(
        state.dispatch(&request("suzaku.composition.mode", json!({}))),
        Ok(json!("composing"))
    );
    assert_eq!(
        state.dispatch(&request("suzaku.prediction.status", json!({}))),
        Ok(json!("disabled"))
    );
    let languages = state
        .dispatch(&request("suzaku.languages.list", json!({})))
        .unwrap();
    for language in ["en", "zh-Hans", "ja"] {
        assert!(languages.as_array().unwrap().contains(&json!(language)));
    }
    assert_eq!(state.revision, 0);
}

#[test]
fn delete_last_is_a_unicode_scalar_edit_and_clear_only_clears_this_draft() {
    for language in ["en", "zh-Hans", "ja"] {
        let mut state = host(&GRANTS, language, "A界😀e\u{301}");
        assert_eq!(
            state.dispatch(&request(
                "suzaku.draft.delete_last",
                json!({"revision":"0"})
            )),
            Ok(json!("1"))
        );
        assert_eq!(state.engine.snapshot().seed_text, "A界😀e");
        assert_eq!(
            state.dispatch(&request("suzaku.draft.clear", json!({"revision":"1"}))),
            Ok(json!("2"))
        );
        assert!(state.engine.snapshot().seed_text.is_empty());
        assert_eq!(
            state.dispatch(&request("suzaku.composition.mode", json!({}))),
            Ok(json!("idle"))
        );
        let before = state.engine.snapshot();
        assert_eq!(
            state.dispatch(&request(
                "suzaku.draft.delete_last",
                json!({"revision":"2"})
            )),
            Err("empty_draft")
        );
        assert_eq!(state.engine.snapshot(), before);
        assert_eq!(state.revision, 2);
    }
    // A plain clear must not be silently upgraded to clearing session context.
    let mut state = host(&GRANTS, "en", "hello");
    state
        .engine
        .commit(crate::ime::CommitOptions { force: true });
    let context = state.engine.snapshot().committed_text;
    assert!(!context.is_empty());
    state.engine.seed("wo");
    state
        .dispatch(&request("suzaku.draft.clear", json!({"revision":"0"})))
        .unwrap();
    assert_eq!(state.engine.snapshot().committed_text, context);
}

#[test]
fn appended_combined_budget_stale_revision_and_native_only_actions_fail_before_edit() {
    let mut state = host(&GRANTS, "en", &"😀".repeat(256));
    let before = state.engine.snapshot();
    for call in [
        request("suzaku.draft.append", json!({"text":"x","revision":"0"})),
        request("suzaku.draft.append", json!({"text":"\n","revision":"0"})),
        request("suzaku.draft.clear", json!({"revision":"1"})),
        request("suzaku.draft.delete_last", json!({"revision":"00"})),
        request("suzaku.draft.clear", json!({"revision":"0","force":true})),
        request("suzaku.draft.backspace", json!({"revision":"0"})),
        request("suzaku.composition.continue", json!({"revision":"0"})),
        request(
            "suzaku.candidates.adopt",
            json!({"index":"0","revision":"0"}),
        ),
    ] {
        assert!(state.dispatch(&call).is_err());
        assert_eq!(state.engine.snapshot(), before);
        assert_eq!((state.effects, state.revision), (0, 0));
    }
}

#[test]
fn candidate_navigation_has_explicit_boundaries_without_hidden_commits() {
    let mut state = host(&GRANTS, "en", "hel");
    assert!(state.engine.candidates().len() > 1);
    assert_eq!(
        state.dispatch(&request(
            "suzaku.candidates.previous",
            json!({"revision":"0"})
        )),
        Err("selection_boundary")
    );
    assert_eq!(
        state.dispatch(&request("suzaku.candidates.next", json!({"revision":"0"}))),
        Ok(json!("1"))
    );
    assert_eq!(state.engine.snapshot().selected_index, 1);
    assert_eq!(
        state.dispatch(&request(
            "suzaku.candidates.previous",
            json!({"revision":"1"})
        )),
        Ok(json!("2"))
    );
    assert_eq!(state.engine.snapshot().selected_index, 0);
    assert!(state.engine.snapshot().committed_text.is_empty());
    let mut empty = host(&GRANTS, "en", "");
    for name in ["suzaku.candidates.next", "suzaku.candidates.previous"] {
        assert_eq!(
            empty.dispatch(&request(name, json!({"revision":"0"}))),
            Err("no_candidates")
        );
    }
    assert_eq!(
        empty.dispatch(&request("suzaku.candidates.selected", json!({}))),
        Err("no_candidates")
    );
}
