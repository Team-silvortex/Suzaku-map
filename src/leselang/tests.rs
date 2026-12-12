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
fn fenced_candidate_reads_match_legacy_values_and_preserve_the_draft() {
    for (language, seed) in [("en", "hel"), ("zh-Hans", "nihao"), ("ja", "nihongo")] {
        let mut state = host(&["suzaku.read"], language, seed);
        let before = state.engine.snapshot();
        for (legacy, fenced, arguments, fenced_arguments) in [
            (
                "suzaku.candidates.list",
                "suzaku.candidates.list_at",
                json!({}),
                json!({"revision":"0"}),
            ),
            (
                "suzaku.candidates.kind",
                "suzaku.candidates.kind_at",
                json!({"index":"0"}),
                json!({"index":"0","revision":"0"}),
            ),
            (
                "suzaku.candidates.source",
                "suzaku.candidates.source_at",
                json!({"index":"0"}),
                json!({"index":"0","revision":"0"}),
            ),
            (
                "suzaku.candidates.weight",
                "suzaku.candidates.weight_at",
                json!({"index":"0"}),
                json!({"index":"0","revision":"0"}),
            ),
        ] {
            let expected = state.dispatch(&request(legacy, arguments)).unwrap();
            assert_eq!(
                state.dispatch(&request(fenced, fenced_arguments)),
                Ok(expected)
            );
            assert_eq!(state.revision, 0);
            assert_eq!(state.engine.snapshot(), before);
        }
        assert_eq!(state.effects, 8);
    }
}

#[test]
fn fenced_candidate_reads_require_exact_read_grants_fields_and_canonical_revisions() {
    for (operation, arguments) in [
        ("suzaku.candidates.list_at", json!({"revision":"0"})),
        (
            "suzaku.candidates.kind_at",
            json!({"index":"0","revision":"0"}),
        ),
        (
            "suzaku.candidates.source_at",
            json!({"index":"0","revision":"0"}),
        ),
        (
            "suzaku.candidates.weight_at",
            json!({"index":"0","revision":"0"}),
        ),
    ] {
        for grants in [&[][..], &["suzaku.edit"][..], &["suzaku.language"][..]] {
            let mut denied = host(grants, "en", "hel");
            assert_eq!(
                denied.dispatch(&request(operation, arguments.clone())),
                Err("capability_denied")
            );
            assert_eq!((denied.effects, denied.revision), (0, 0));
        }
        let mut state = host(&["suzaku.read"], "en", "hel");
        let before = state.engine.snapshot();
        for revision in [
            json!(0),
            json!("00"),
            json!("+0"),
            json!("-1"),
            json!("1.0"),
            json!("18446744073709551616"),
        ] {
            let mut invalid = arguments.clone();
            invalid["revision"] = revision;
            assert_eq!(
                state.dispatch(&request(operation, invalid)),
                Err("invalid_integer")
            );
        }
        let mut missing = arguments.clone();
        missing.as_object_mut().unwrap().remove("revision");
        assert_eq!(
            state.dispatch(&request(operation, missing)),
            Err("invalid_fields")
        );
        let mut extra = arguments.clone();
        extra["grants"] = json!(["suzaku.read"]);
        assert_eq!(
            state.dispatch(&request(operation, extra)),
            Err("invalid_fields")
        );
        for revision in ["1", "18446744073709551615"] {
            let mut stale = arguments.clone();
            stale["revision"] = json!(revision);
            assert_eq!(
                state.dispatch(&request(operation, stale)),
                Err("stale_revision")
            );
        }
        assert_eq!(state.engine.snapshot(), before);
        assert_eq!((state.effects, state.revision), (0, 0));
    }
}

#[test]
fn fenced_candidate_reads_reject_old_revisions_after_an_edit_and_accept_fresh_ones() {
    let mut state = host(&["suzaku.read", "suzaku.edit"], "en", "hel");
    assert_eq!(
        state.dispatch(&request(
            "suzaku.candidates.list_at",
            json!({"revision":"0"})
        )),
        state.candidates()
    );
    state
        .dispatch(&request(
            "suzaku.draft.append",
            json!({"text":"lo","revision":"0"}),
        ))
        .unwrap();
    let before = state.engine.snapshot();
    for (fenced, legacy) in [
        ("suzaku.candidates.list_at", "suzaku.candidates.list"),
        ("suzaku.candidates.kind_at", "suzaku.candidates.kind"),
        ("suzaku.candidates.source_at", "suzaku.candidates.source"),
        ("suzaku.candidates.weight_at", "suzaku.candidates.weight"),
    ] {
        let mut arguments = if fenced.ends_with("list_at") {
            json!({})
        } else {
            json!({"index":"0"})
        };
        let expected = state.dispatch(&request(legacy, arguments.clone())).unwrap();
        arguments["revision"] = json!("0");
        let effects = state.effects;
        assert_eq!(
            state.dispatch(&request(fenced, arguments.clone())),
            Err("stale_revision")
        );
        assert_eq!(state.effects, effects);
        arguments["revision"] = json!("1");
        assert_eq!(state.dispatch(&request(fenced, arguments)), Ok(expected));
        assert_eq!(state.revision, 1);
        assert_eq!(state.engine.snapshot(), before);
    }
}

#[test]
fn fenced_candidate_reads_at_max_revision_and_empty_pool_never_become_writes() {
    let mut state = host(&["suzaku.read", "suzaku.edit"], "en", "hel");
    state.revision = u64::MAX;
    let before = state.engine.snapshot();
    assert_eq!(
        state.dispatch(&request(
            "suzaku.candidates.list_at",
            json!({"revision":u64::MAX.to_string()})
        )),
        state.candidates()
    );
    for (fenced, legacy) in [
        ("suzaku.candidates.kind_at", "suzaku.candidates.kind"),
        ("suzaku.candidates.source_at", "suzaku.candidates.source"),
        ("suzaku.candidates.weight_at", "suzaku.candidates.weight"),
    ] {
        let expected = state
            .dispatch(&request(legacy, json!({"index":"0"})))
            .unwrap();
        assert_eq!(
            state.dispatch(&request(
                fenced,
                json!({"index":"0","revision":u64::MAX.to_string()})
            )),
            Ok(expected)
        );
        assert_eq!(
            state.dispatch(&request(
                fenced,
                json!({"index":"18446744073709551615","revision":u64::MAX.to_string()})
            )),
            Err("invalid_candidate_index")
        );
        assert_eq!(state.revision, u64::MAX);
    }
    assert_eq!(
        state.dispatch(&request(
            "suzaku.draft.clear",
            json!({"revision":u64::MAX.to_string()})
        )),
        Err("revision_exhausted")
    );
    assert_eq!(state.engine.snapshot(), before);
    let mut empty = host(&["suzaku.read"], "en", "");
    assert_eq!(
        empty.dispatch(&request(
            "suzaku.candidates.list_at",
            json!({"revision":"0"})
        )),
        Ok(json!([]))
    );
    for operation in [
        "suzaku.candidates.kind_at",
        "suzaku.candidates.source_at",
        "suzaku.candidates.weight_at",
    ] {
        assert_eq!(
            empty.dispatch(&request(operation, json!({"index":"0","revision":"0"}))),
            Err("invalid_candidate_index")
        );
    }
}

#[test]
fn adopt_selected_keeps_the_full_replacement_editable_and_rejects_old_selections() {
    let action = "suzaku.candidates.adopt_selected";
    for (language, seed) in [("en", "say hel"), ("zh-Hans", "nihao"), ("ja", "nihongo")] {
        let mut state = host(&["suzaku.edit"], language, seed);
        let index = state
            .engine
            .candidates()
            .iter()
            .position(|c| c.text != seed)
            .unwrap();
        let replacement = state.engine.candidates()[index].text.clone();
        assert_eq!(
            state.dispatch(&request(
                "suzaku.candidates.select",
                json!({"index":index.to_string(),"revision":"0"})
            )),
            Ok(json!("1"))
        );
        assert_eq!(
            state.dispatch(&request(action, json!({"revision":"0"}))),
            Err("stale_revision")
        );
        assert_eq!(
            state.dispatch(&request(action, json!({"revision":"1","index":"0"}))),
            Err("invalid_fields")
        );
        assert_eq!(state.engine.snapshot().seed_text, seed);
        assert_eq!((state.revision, state.effects), (1, 1));
        assert_eq!(
            state.dispatch(&request(action, json!({"revision":"1"}))),
            Ok(json!("2"))
        );
        assert_eq!(state.engine.snapshot().seed_text, replacement);
        assert_eq!(
            state.dispatch(&request(
                "suzaku.draft.append",
                json!({"text":"!","revision":"2"})
            )),
            Ok(json!("3"))
        );
        let snapshot = state.engine.snapshot();
        assert_eq!(snapshot.seed_text, format!("{replacement}!"));
        assert!(snapshot.committed_text.is_empty());
    }
    let mut empty = host(&["suzaku.edit"], "en", "");
    assert_eq!(
        empty.dispatch(&request(action, json!({"revision":"0"}))),
        Err("no_candidates")
    );
    assert_eq!((empty.revision, empty.effects), (0, 0));
}

#[test]
fn undo_adoption_restores_only_the_last_replaced_spelling_and_preserves_unrelated_input() {
    let undo = "suzaku.candidates.undo_adoption";
    let adopt = "suzaku.candidates.adopt_selected";
    let at = |name, revision: u64| request(name, json!({"revision":revision.to_string()}));
    for (lang, seed, target) in [
        ("en", "say hel", "say hello"),
        ("zh-Hans", "nihao", "你好"),
        ("ja", "nihongo", "日本語"),
    ] {
        let mut state = host(&["suzaku.edit", "suzaku.read"], lang, seed);
        let index = state
            .engine
            .candidates()
            .iter()
            .position(|c| c.text == target)
            .unwrap();
        assert_eq!(state.dispatch(&at(undo, 0)), Err("no_adoption"));
        assert_eq!(
            state.dispatch(&request(
                "suzaku.candidates.select",
                json!({"revision":"0","index":index.to_string()})
            )),
            Ok(json!("1"))
        );
        assert_eq!(state.dispatch(&at(adopt, 1)), Ok(json!("2")));
        assert_eq!(
            state.dispatch(&request("suzaku.seed.read", json!({}))),
            Ok(json!(target))
        );
        assert_eq!(state.dispatch(&at(undo, 1)), Err("stale_revision"));
        assert_eq!(
            state.dispatch(&request(undo, json!({"revision":"2","text":"injected"}))),
            Err("invalid_fields")
        );
        assert_eq!(state.engine.snapshot().seed_text, target);
        assert_eq!(state.dispatch(&at(undo, 2)), Ok(json!("3")));
        assert_eq!(state.dispatch(&at(undo, 3)), Err("no_adoption"));
        assert_eq!((state.effects, state.revision), (4, 3));
        let snapshot = state.engine.snapshot();
        assert_eq!(snapshot.seed_text, seed);
        assert!(snapshot.committed_text.is_empty());
    }
}

#[test]
fn unchanged_adoption_preserves_undo_but_a_new_edit_or_selection_retires_it() {
    let undo = "suzaku.candidates.undo_adoption";
    let adopt = "suzaku.candidates.adopt_selected";
    for (operation, arguments, expected) in [
        (adopt, json!({"revision":"2"}), Some("hel")),
        (
            "suzaku.draft.append",
            json!({"revision":"2","text":"!"}),
            None,
        ),
        (
            "suzaku.draft.replace",
            json!({"revision":"2","text":"hello"}),
            None,
        ),
        ("suzaku.candidates.next", json!({"revision":"2"}), None),
        (
            "suzaku.language.set",
            json!({"revision":"2","language":"ja"}),
            None,
        ),
        ("suzaku.draft.clear", json!({"revision":"2"}), None),
    ] {
        let mut state = host(&["suzaku.edit", "suzaku.language"], "en", "hel");
        state
            .dispatch(&request("suzaku.candidates.next", json!({"revision":"0"})))
            .unwrap();
        state
            .dispatch(&request(adopt, json!({"revision":"1"})))
            .unwrap();
        assert_eq!(state.engine.snapshot().seed_text, "hello");
        assert_eq!(state.engine.selected_completion_text(false), Some("hello"));
        state.dispatch(&request(operation, arguments)).unwrap();
        let before = state.engine.snapshot();
        let result = state.dispatch(&request(undo, json!({"revision":"3"})));
        if let Some(seed) = expected {
            assert_eq!(result, Ok(json!("4")));
            assert_eq!(state.engine.snapshot().seed_text, seed);
        } else {
            assert_eq!(result, Err("no_adoption"), "{operation}");
            assert_eq!(state.engine.snapshot().seed_text, before.seed_text);
            assert_eq!((state.effects, state.revision), (3, 3));
        }
    }
}

#[test]
fn discovery_preserves_the_original_seven_and_adds_only_local_scalar_operations() {
    let description = catalog();
    assert_eq!(description["schema_version"], 1);
    assert_eq!(description["profile"], PROFILE);
    let operations = description["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 27);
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
fn named_task_arguments_fail_admission_before_worker_lookup_without_echoing_data() {
    let nonexistent = Path::new("/not/a/leselang/worker");
    let marker = "SYNTHETIC_TASK_INPUT_NEVER_IN_ERRORS";
    let mut invalid = Vec::new();
    for name in [
        "",
        "1name",
        "hy-phen",
        "with.dot",
        "with space",
        "日本語",
        "fn",
        "true",
        "false",
        "none",
        "body",
        "_lese_internal",
        "line\nname",
        "nul\0name",
    ] {
        invalid.push(vec![(name.to_owned(), marker.to_owned())]);
    }
    invalid.push(vec![("x".repeat(65), marker.into())]);
    invalid.push(vec![
        ("same".into(), "first".into()),
        ("same".into(), marker.into()),
    ]);
    invalid.push(vec![("content".into(), format!("{marker}\0"))]);
    invalid.push(vec![("content".into(), "x".repeat(4097))]);
    invalid.push(vec![("content".into(), "文".repeat(1366))]);
    invalid.push(
        (0..9)
            .map(|index| (format!("p{index}"), marker.into()))
            .collect(),
    );
    invalid.push(
        (0..5)
            .map(|index| (format!("p{index}"), "x".repeat(4096)))
            .collect(),
    );
    let mut over_total = (0..4)
        .map(|index| (format!("p{index}"), "x".repeat(4096)))
        .collect::<Vec<_>>();
    over_total.push(("extra".into(), "x".into()));
    invalid.push(over_total);
    for arguments in invalid {
        let error = run_with_arguments(
            nonexistent,
            "fn main() = 42",
            RunOptions::default(),
            arguments,
        )
        .unwrap_err();
        assert_eq!(error, "invalid_task_arguments");
        assert!(!error.contains(marker));
    }
}

#[test]
fn named_task_argument_exact_bounds_and_literal_values_pass_local_admission() {
    let nonexistent = Path::new("/not/a/leselang/worker");
    let cases = [
        vec![],
        vec![("_".into(), String::new())],
        vec![(
            "_lese".into(),
            "prefix without reserved underscore is valid".into(),
        )],
        vec![(
            "Name_1".into(),
            "--allow=suzaku.edit\nfn main() = 42\t=😀".into(),
        )],
        vec![("x".repeat(64), "文".repeat(1365) + "x")],
        (0..8)
            .map(|index| (format!("p{index}"), String::new()))
            .collect(),
        (0..4)
            .map(|index| (format!("p{index}"), "x".repeat(4096)))
            .collect(),
    ];
    for arguments in cases {
        assert_eq!(
            run_with_arguments(
                nonexistent,
                "fn main() = 42",
                RunOptions::default(),
                arguments
            ),
            Err(if cfg!(target_os = "linux") {
                "LeseLang worker executable is unavailable".into()
            } else {
                "LeseLang worker transport is unsupported on this platform".into()
            })
        );
    }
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

#[test]
fn candidate_metadata_reads_match_the_engine_and_never_edit_or_reorder() {
    for (language, seed) in [("en", "hel"), ("zh-Hans", "nihao"), ("ja", "nihongo")] {
        let mut state = host(&["suzaku.read"], language, seed);
        let before = state.engine.snapshot();
        let candidates = state.engine.candidates().to_vec();
        assert!(!candidates.is_empty());
        for (index, candidate) in candidates.iter().enumerate() {
            for (name, expected) in [
                ("suzaku.candidates.kind", json!(candidate.kind.id())),
                ("suzaku.candidates.source", json!(candidate.source.id())),
                (
                    "suzaku.candidates.weight",
                    json!((candidate.score.clamp(0.0, 100.0).round() as u8).to_string()),
                ),
            ] {
                assert_eq!(
                    state.dispatch(&request(name, json!({"index": index.to_string()}))),
                    Ok(expected),
                    "{language}: {name}[{index}]"
                );
            }
        }
        assert_eq!(state.engine.snapshot(), before);
        assert_eq!(state.engine.candidates(), candidates.as_slice());
        assert_eq!(state.revision, 0);
        assert_eq!(state.effects, 3 * candidates.len() as u64);
        assert!(state.engine.snapshot().committed_text.is_empty());
    }
}

#[test]
fn candidate_metadata_indices_and_grants_fail_without_editing() {
    for name in [
        "suzaku.candidates.kind",
        "suzaku.candidates.source",
        "suzaku.candidates.weight",
    ] {
        for grants in [&[][..], &["suzaku.edit"][..], &["suzaku.language"][..]] {
            let mut denied = host(grants, "en", "hel");
            assert_eq!(
                denied.dispatch(&request(name, json!({"index": "0"}))),
                Err("capability_denied")
            );
            assert_eq!((denied.effects, denied.revision), (0, 0));
        }
        let mut state = host(&["suzaku.read"], "en", "hel");
        let before = state.engine.snapshot();
        for arguments in [
            json!({}),
            json!({"index": "0", "revision": "0"}),
            json!({"index": "0", "grants": ["suzaku.edit"]}),
            json!({"index": "00"}),
            json!({"index": "-1"}),
            json!({"index": -1}),
            json!({"index": 0}),
            json!({"index": "18446744073709551616"}),
        ] {
            assert!(state.dispatch(&request(name, arguments)).is_err());
            assert_eq!(state.engine.snapshot(), before);
            assert_eq!((state.effects, state.revision), (0, 0));
        }
        for index in [state.engine.candidates().len() as u64, u64::MAX] {
            assert_eq!(
                state.dispatch(&request(name, json!({"index": index.to_string()}))),
                Err("invalid_candidate_index")
            );
            assert_eq!((state.effects, state.revision), (0, 0));
        }
        let mut empty = host(&["suzaku.read"], "en", "");
        assert_eq!(
            empty.dispatch(&request(name, json!({"index": "0"}))),
            Err("invalid_candidate_index")
        );
        assert_eq!((empty.effects, empty.revision), (0, 0));
    }
}

#[test]
fn candidate_metadata_remains_bound_to_the_current_candidates_after_edits() {
    let mut state = host(&GRANTS, "en", "hel");
    state
        .dispatch(&request(
            "suzaku.candidates.select",
            json!({"index": "1", "revision": "0"}),
        ))
        .unwrap();
    for (language, seed) in [("en", "world"), ("zh-Hans", "henqiang"), ("ja", "arigatou")] {
        let revision = state.revision;
        state
            .dispatch(&request(
                "suzaku.language.set",
                json!({"language": language, "revision": revision.to_string()}),
            ))
            .unwrap();
        let revision = state.revision;
        state
            .dispatch(&request(
                "suzaku.draft.replace",
                json!({"text": seed, "revision": revision.to_string()}),
            ))
            .unwrap();
        let before = state.engine.snapshot();
        let candidates = state.engine.candidates().to_vec();
        let revision = state.revision;
        for (index, candidate) in candidates.iter().enumerate() {
            let arguments = json!({"index": index.to_string()});
            assert_eq!(
                state.dispatch(&request("suzaku.candidates.kind", arguments.clone())),
                Ok(json!(candidate.kind.id()))
            );
            assert_eq!(
                state.dispatch(&request("suzaku.candidates.source", arguments.clone())),
                Ok(json!(candidate.source.id()))
            );
            assert_eq!(
                state.dispatch(&request("suzaku.candidates.weight", arguments)),
                Ok(json!(
                    (candidate.score.clamp(0.0, 100.0).round() as u8).to_string()
                ))
            );
        }
        assert_eq!(state.engine.snapshot(), before);
        assert_eq!(state.revision, revision);
    }
}
