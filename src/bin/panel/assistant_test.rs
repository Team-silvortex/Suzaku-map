//! Pure proposal/gesture tests. No desktop, socket connection or edit dispatch.
use super::*;
use suzaku_map::ime::companion::NativeCandidate;
use winit::event::DeviceId;

const POINT: [f32; 2] = [20.0, 20.0];

fn frame() -> NativeComposition {
    NativeComposition {
        host: "b59c20b6-82a7-44a7-87c9-7254f9cfc5de".into(),
        context: 12,
        revision: 41,
        focused: true,
        private: false,
        cursor: None,
        language: "en".into(),
        seed: "hel".into(),
        selected: 0,
        candidates: ["hello", "help"]
            .map(|text| NativeCandidate {
                text: text.into(),
                label: text.into(),
                ..Default::default()
            })
            .into(),
    }
}

fn control() -> AssistantControl {
    AssistantControl {
        enabled: true,
        ..Default::default()
    }
}

fn geometry(frame: &NativeComposition, generation: u64) -> Geometry {
    Geometry {
        generation,
        local_draft: None,
        target: Some(Target::from(frame)),
        rectangles: vec![(Button::Execute, [10.0, 10.0, 100.0, 30.0])],
    }
}

fn presented(control: &mut AssistantControl, frame: &NativeComposition) {
    let geometry = geometry(frame, control.generation);
    control.strip.prepared = Some(geometry.clone());
    control.strip.presented = Some(geometry);
}

fn touch(id: u64) -> PointerSource {
    PointerSource::Touch(DeviceId::dummy(), id)
}

#[test]
fn settings_reviews_are_one_shot_and_cannot_grant_a_native_action() {
    let mut control = control();
    let mut chrome = PanelChromeState::default();
    let enabled = chrome.llm_enabled;
    for command in ["/completion", "/completion standard"] {
        control.prepare(command).unwrap();
        let review = control.settings_review(&chrome, true).unwrap();
        assert!(!control.eligible(&frame()));
        assert!(!control.confirm_settings(&mut chrome, review, true));
        assert_eq!(control.status, Some("Standard completion"));
        assert!(control.plan_label().is_none());
        assert!(!chrome.completion_pending);
        assert_eq!(chrome.completion_edit_generation, 0);
    }
    control.prepare("/completion deep").unwrap();
    let review = control.settings_review(&chrome, true).unwrap();
    assert!(!control.eligible(&frame()));
    assert!(!control.confirm_settings(&mut chrome, review, false));
    assert!(control.confirm_settings(&mut chrome, review, true));
    assert_eq!(control.status, Some("Saving completion mode"));
    assert!(chrome.completion_pending);
    assert!(!control.confirm_settings(&mut chrome, review, true));
    assert_eq!(chrome.completion_edit_generation, 1);
    assert_eq!(chrome.llm_enabled, enabled);
    control.finish_completion(Some(chrome.completion_mode));
    assert_eq!(control.status, Some("Deep completion"));
    control.finish_completion(None);
    assert_eq!(control.status, Some("Deep completion"));
}

#[test]
fn completion_receipts_and_reviews_cannot_replace_a_newer_proposal() {
    for response in [None, Some(PredictionOutput::default())] {
        let mut control = control();
        let mut chrome = PanelChromeState::default();
        control.prepare("/completion deep").unwrap();
        let first = control.settings_review(&chrome, true).unwrap();
        chrome.completion_edit_generation += 2;
        assert!(!control.confirm_settings(&mut chrome, first, true));
        let second = control.settings_review(&chrome, true).unwrap();
        control.cancel_proposal();
        control.prepare("/completion deep").unwrap();
        assert!(!control.confirm_settings(&mut chrome, second, true));
        let current = control.settings_review(&chrome, true).unwrap();
        assert!(control.confirm_settings(&mut chrome, current, true));
        control.finish_completion(response);
        assert_eq!(control.status, Some("Operation unconfirmed; prepare again"));
        chrome.completion_pending = false;
        control.prepare("/completion standard").unwrap();
        let valid = control.settings_review(&chrome, true).unwrap();
        assert!(control.confirm_settings(&mut chrome, valid, true));
        control.prepare("/draft").unwrap();
        control.finish_completion(response);
        assert_eq!(control.status, Some("Proposal ready"));
        assert_eq!(control.plan_label(), Some("Read draft"));
    }
}

#[test]
fn language_reviews_require_a_fresh_host_setting_and_do_not_change_native_drafts() {
    let mut control = control();
    let mut chrome = PanelChromeState::default();
    control.prepare("/input ja").unwrap();
    assert!(!control.settings_review(&chrome, true).unwrap().ready);
    control.observe_input_language(BuiltinLanguage::English);
    let old = control.settings_review(&chrome, true).unwrap();
    assert!(!control.eligible(&frame()));
    use suzaku_map::ime::gpu::TranslationPhase;
    for phase in [TranslationPhase::Pending, TranslationPhase::Ready] {
        chrome.translation.phase = phase;
        let blocked = control.settings_review(&chrome, true).unwrap();
        assert!(blocked.translation_active && !blocked.ready);
        assert!(!control.confirm_settings(&mut chrome, old, true));
        assert_eq!(chrome.translation.phase, phase);
    }
    chrome.translation.phase = TranslationPhase::Idle;
    control.observe_input_language(BuiltinLanguage::ChineseSimplified);
    control.observe_input_language(BuiltinLanguage::English);
    assert!(!control.confirm_settings(&mut chrome, old, true));
    let current = control.settings_review(&chrome, true).unwrap();
    assert!(control.confirm_settings(&mut chrome, current, true));
    assert!(!control.confirm_settings(&mut chrome, current, true));
    control.prepare("/draft").unwrap();
    control.observe_input_language(BuiltinLanguage::Japanese);
    control.finish_language(BuiltinLanguage::Japanese, true);
    assert_eq!(control.status, Some("Proposal ready"));
    control.prepare("/input ja").unwrap();
    let current = control.settings_review(&chrome, true).unwrap();
    assert!(!control.confirm_settings(&mut chrome, current, true));
    assert_eq!(control.status, Some("Input language already selected"));
    assert!(!chrome.completion_pending);
}

#[test]
fn preparing_a_local_proposal_never_enables_authority_or_starts_a_session() {
    let initial = frame();
    let mut control = AssistantControl::default();
    assert_eq!(control.prepare("/clear").unwrap(), "Clear draft");
    assert_eq!(control.plan_label(), Some("Clear draft"));
    assert_eq!(control.status, Some("Proposal ready"));
    assert!(!control.enabled);
    assert!(!control.eligible(&initial));
    assert!(!control.pending());
    assert!(control.output.is_none());
    #[cfg(target_os = "linux")]
    assert!(control.session.is_none());
}

#[test]
#[cfg(target_os = "linux")]
fn undo_waits_for_an_existing_draft_and_does_not_borrow_backspace_semantics() {
    let mut control = control();
    let mut empty = frame();
    empty.seed.clear();
    empty.candidates.clear();
    control.prepare("/undo").unwrap();
    assert_eq!(control.execute(&empty), Err("No active draft"));
    assert_eq!(control.plan_label(), Some("Undo adoption"));
    assert!(control.session.is_none());
    assert!(control.eligible(&frame()));
    control.prepare("/backspace").unwrap();
    // Backspace can still cancel Compose with no visible seed.
    assert!(control.eligible(&empty));
}

#[test]
#[cfg(target_os = "linux")]
fn unavailable_indices_wait_for_a_new_public_frame_before_single_use_authorization() {
    use suzaku_map::assistant::AssistantProposal;
    use suzaku_map::leselang::registry::{self, Target};

    let mut control = control();
    for spec in registry::OPERATIONS.iter().filter(|spec| {
        spec.available_for(Target::Native) && spec.parameters.contains(&("index", "integer"))
    }) {
        let mut target = frame();
        control
            .prepare_model(&AssistantProposal {
                operation: spec.name.into(),
                arguments: serde_json::json!({"index":"2"}),
            })
            .unwrap();
        let generation = control.generation;
        assert_eq!(control.plan.as_ref().unwrap().candidate_index(), Some(2));
        target.private = true;
        assert_eq!(control.check_target(&target), Err(RETURN_TO_TARGET));
        target.private = false;
        assert_eq!(control.check_target(&target), Err("Candidate unavailable"));
        assert_eq!(control.execute(&target), Err("Candidate unavailable"));
        assert_eq!(control.generation, generation);
        assert!(control.session.is_none() && control.output.is_none());
        let plan = control.plan.as_ref().unwrap();
        assert_eq!(plan.operation(), spec.name);
        target.revision += 1;
        target.candidates.push(target.candidates[0].clone());
        assert!(control.eligible(&target), "{}", spec.name);
        assert_eq!(plan.arguments(target.revision)["index"], "2");
        if spec.requires_revision() {
            assert_eq!(plan.arguments(target.revision)["revision"], "42");
        }
        target.seed.clear();
        assert_eq!(control.check_target(&target), Err("Candidate unavailable"));
    }

    for command in ["/select", "/adopt", "/kind", "/source", "/weight"] {
        control.prepare(&format!("{command} 3")).unwrap();
        assert!(!control.eligible(&frame()));
        control.prepare(&format!("{command} 2")).unwrap();
        assert!(control.eligible(&frame()));
    }
}

#[test]
#[cfg(target_os = "linux")]
fn highlighted_adoption_waits_for_a_valid_public_selection_without_consuming_the_plan() {
    let mut control = control();
    let mut target = frame();
    control.prepare("/adopt").unwrap();
    target.seed.clear();
    assert!(!control.eligible(&target));
    target = frame();
    target.selected = target.candidates.len();
    assert!(!control.eligible(&target));
    target.private = true;
    assert_eq!(control.check_target(&target), Err(RETURN_TO_TARGET));
    target.private = false;
    target.candidates.clear();
    target.selected = 0;
    assert_eq!(control.execute(&target), Err("Highlight a candidate first"));
    assert!(control.session.is_none());
    assert_eq!(control.plan_label(), Some("Adopt highlighted candidate"));

    target = frame();
    target.revision += 1;
    target.selected = 1;
    assert!(control.eligible(&target));
    assert!(control.session.is_none());
    presented(&mut control, &target);
    assert!(control.strip.press(POINT, PointerSource::Mouse));
    control.prepare("/adopt 1").unwrap();
    assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
    assert_eq!(control.plan_label(), Some("Adopt candidate"));
}

#[test]
fn model_proposals_replace_old_gestures_without_granting_execution() {
    let mut control = control();
    let frame = frame();
    control.prepare("/clear").unwrap();
    presented(&mut control, &frame);
    assert!(control.strip.press(POINT, PointerSource::Mouse));
    control
        .prepare_model(&suzaku_map::assistant::AssistantProposal {
            operation: "suzaku.draft.append".into(),
            arguments: serde_json::json!({"text":"model supplied literal"}),
        })
        .unwrap();
    assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
    assert_eq!(control.plan_label(), Some("Append text"));
    assert!(
        control
            .plan_preview()
            .unwrap()
            .contains("model supplied literal")
    );
    assert!(!control.pending());
    assert!(control.output.is_none());
    #[cfg(target_os = "linux")]
    assert!(control.session.is_none());
}

#[test]
fn introspection_and_metadata_proposals_do_not_grant_or_connect_and_old_gestures_expire() {
    let initial = frame();
    for command in [
        "/revision",
        "/count",
        "/selected",
        "/mode",
        "/kind 1",
        "/source 1",
        "/weight 1",
    ] {
        let mut control = AssistantControl::default();
        control.prepare(command).unwrap();
        let plan = control.plan.as_ref().unwrap();
        assert_eq!(plan.capability(), "suzaku.read");
        assert!(plan.arguments(initial.revision).get("revision").is_none());
        assert!(!control.enabled);
        assert!(!control.eligible(&initial));
        assert!(!control.pending());
        assert!(control.output.is_none());
        #[cfg(target_os = "linux")]
        assert!(control.session.is_none());

        control.enabled = true;
        assert_eq!(control.eligible(&initial), cfg!(target_os = "linux"));
        assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
        presented(&mut control, &initial);
        assert!(control.strip.press(POINT, PointerSource::Mouse));
        control.prepare(command).unwrap();
        assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());

        for boundary in ["disconnect", "owned_input", "cancel"] {
            control.prepare(command).unwrap();
            presented(&mut control, &initial);
            assert!(control.strip.press(POINT, PointerSource::Mouse));
            match boundary {
                "disconnect" => control.observe(None),
                "owned_input" => control.own_input(true, Some(&initial)),
                _ => control.cancel_proposal(),
            }
            assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
            assert!(!control.pending());
            assert!(control.output.is_none());
            #[cfg(target_os = "linux")]
            assert!(control.session.is_none());
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn assistant_candidate_numbers_are_one_based_without_changing_text_or_selected_index() {
    let rows: Vec<_> = (0..32).map(|i| format!(" 候補 {i} ")).collect();
    let expected = rows
        .iter()
        .enumerate()
        .map(|(index, text)| format!("{}. {text}", index + 1))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(display_result(serde_json::json!(rows)), expected);
    assert_eq!(display_result(serde_json::json!([])), "");
    assert_eq!(display_result(serde_json::json!("0")), "0");
}

#[cfg(target_os = "linux")]
#[test]
fn canonical_integer_read_results_preserve_zero_and_maximum_ranking_weight_as_text() {
    for value in ["0", "1", "31", "32", "100", "18446744073709551615"] {
        assert_eq!(display_result(serde_json::json!(value)), value);
    }
    for value in ["unknown", "literal", "word", "sentence", "local", "model"] {
        assert_eq!(display_result(serde_json::json!(value)), value);
    }
}

#[test]
fn preparing_changes_plan_identity_and_retires_a_previously_pressed_authorization() {
    let initial = frame();
    let mut control = control();
    control.prepare("/clear").unwrap();
    let before = control.generation;
    presented(&mut control, &initial);
    assert!(control.strip.press(POINT, PointerSource::Mouse));
    control.prepare("/next").unwrap();
    assert_ne!(control.generation, before);
    assert_eq!(control.plan_label(), Some("Next candidate"));
    assert!(control.strip.prepared.is_none());
    assert!(control.strip.presented.is_none());
    assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
    assert!(!control.pending());
}

#[test]
fn a_failed_new_proposal_cannot_leave_the_old_operation_authorizable() {
    let initial = frame();
    let mut control = control();
    control.prepare("/clear").unwrap();
    presented(&mut control, &initial);
    assert!(control.strip.press(POINT, PointerSource::Mouse));
    assert!(control.prepare("/commit").is_err());
    assert!(control.plan.is_none());
    assert!(control.strip.presented.is_none());
    assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
    #[cfg(target_os = "linux")]
    assert!(control.session.is_none());
}

#[test]
fn assistant_input_ownership_blocks_every_target_even_before_a_frame_arrives() {
    let initial = frame();
    let mut control = control();
    control.prepare("/seed").unwrap();
    presented(&mut control, &initial);
    assert!(control.strip.press(POINT, PointerSource::Mouse));
    control.own_input(true, None);
    assert!(control.owned_input);
    assert!(!control.eligible(&initial));
    let mut another = initial.clone();
    another.context += 1;
    assert!(!control.eligible(&another));
    assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
}

#[test]
fn own_context_and_all_older_contexts_stay_ineligible_after_assistant_input_blurs() {
    let initial = frame();
    let mut control = control();
    control.own_input(true, Some(&initial));
    control.own_input(false, Some(&initial));
    assert!(!control.owned_input);
    for context in [0, 1, initial.context - 1, initial.context] {
        let mut previous = initial.clone();
        previous.context = context;
        assert!(!control.eligible(&previous));
    }
    let mut new_target = initial.clone();
    new_target.context += 1;
    assert_eq!(control.eligible(&new_target), cfg!(target_os = "linux"));
}

#[test]
fn a_frame_first_known_at_assistant_blur_is_still_owned_and_cannot_be_authorized() {
    let initial = frame();
    let mut control = control();
    control.own_input(true, None);
    control.own_input(false, Some(&initial));
    assert!(!control.owned_input);
    assert!(!control.eligible(&initial));
    assert!(
        control
            .owned_context
            .as_ref()
            .is_some_and(|(host, context)| host == &initial.host && *context == initial.context)
    );
}

#[test]
fn owned_context_high_water_mark_does_not_regress_with_reordered_owner_frames() {
    let initial = frame();
    let mut control = control();
    control.own_input(true, Some(&initial));
    let mut latest = initial.clone();
    latest.context = 25;
    control.observe(Some(&latest));
    let mut older = initial.clone();
    older.context = 19;
    control.observe(Some(&older));
    control.own_input(false, Some(&older));
    assert!(
        control
            .owned_context
            .as_ref()
            .is_some_and(|(host, context)| host == &initial.host && *context == 25)
    );
    for context in [12, 19, 24, 25] {
        let mut target = initial.clone();
        target.context = context;
        assert!(!control.eligible(&target));
    }
}

#[test]
fn new_public_context_still_requires_an_explicit_presented_authorization_gesture() {
    let initial = frame();
    let mut control = control();
    control.prepare("/next").unwrap();
    control.own_input(true, Some(&initial));
    control.own_input(false, Some(&initial));
    let mut fresh = initial.clone();
    fresh.context += 1;
    assert_eq!(control.eligible(&fresh), cfg!(target_os = "linux"));
    assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
    assert!(!control.strip.press(POINT, PointerSource::Mouse));
    presented(&mut control, &fresh);
    assert!(control.strip.press(POINT, PointerSource::Mouse));
    let accepted = control.strip.release(POINT, PointerSource::Mouse);
    assert!(
        accepted
            .as_ref()
            .is_some_and(|(button, target)| *button == Button::Execute
                && target.as_ref() == Some(&Target::from(&fresh)))
    );
    // A valid gesture is still not transport execution or a success receipt.
    assert!(!control.pending());
    assert!(control.output.is_none());
    #[cfg(target_os = "linux")]
    assert!(control.session.is_none());
}

#[test]
fn disabled_unfocused_and_private_frames_never_qualify_as_execution_targets() {
    let initial = frame();
    let mut control = control();
    control.enabled = false;
    assert!(!control.eligible(&initial));
    control.enabled = true;
    let mut invalid = initial.clone();
    invalid.focused = false;
    assert!(!control.eligible(&invalid));
    invalid = initial;
    invalid.private = true;
    assert!(!control.eligible(&invalid));
}

#[test]
fn strip_shows_the_last_result_instead_of_an_inert_prepare_button() {
    let mut control = control();
    let chrome = PanelChromeState {
        ui_language: suzaku_map::ui::UiLanguage::English,
        ..Default::default()
    };
    for status in [
        None,
        Some("Operation confirmed"),
        Some("Operation unconfirmed; prepare again"),
    ] {
        control.status = status;
        let (geometry, labels) = control.strip_layout(&chrome, [0.0, 0.0, 320.0, 27.3], None, true);
        assert_eq!(geometry.rectangles.len(), 1);
        assert!(geometry.rectangles[0].0 == Button::Open);
        assert_eq!(labels.len(), 2);
        assert_eq!(labels[1].role, TextRole::ToolLabel);
        assert!(!labels[1].truncated);
        if let Some(status) = status {
            assert_eq!(labels[1].lines.join(" "), status);
        }
    }
    control.prepare("/completion deep").unwrap();
    let (geometry, labels) = control.strip_layout(&chrome, [0.0, 0.0, 420.0, 42.0], None, true);
    assert!(geometry.rectangles[1].0 == Button::Review);
    assert_eq!(labels[2].lines.join(" "), "Review in Assistant");
}

#[test]
#[cfg(target_os = "linux")]
fn strip_keeps_the_number_and_one_time_grant_readable_at_small_sizes() {
    use suzaku_map::{ime::gpu::DisplayTextScale, ui::UiLanguage};
    let mut control = control();
    control.prepare("/adopt 2").unwrap();
    let target = frame();
    for ui_language in UiLanguage::ALL
        .into_iter()
        .filter(|ui| *ui != UiLanguage::System)
    {
        for (width, height) in [(320.0, 27.3), (420.0, 42.0), (900.0, 65.1)] {
            let chrome = PanelChromeState {
                ui_language,
                text_scale: DisplayTextScale::Large,
                ..Default::default()
            };
            let (geometry, labels) =
                control.strip_layout(&chrome, [0.0, 0.0, width, height], Some(&target), true);
            assert!(
                geometry
                    .rectangles
                    .iter()
                    .any(|(button, _)| *button == Button::Execute),
                "{ui_language:?} {width}"
            );
            assert_eq!(labels.len(), 3);
            assert_eq!(labels[1].role, TextRole::ToolLabel);
            assert!(labels[1].lines[0].starts_with("#2"));
            assert_eq!(labels[2].role, TextRole::ToolButton);
            assert_eq!(labels[2].lines.join(" "), ui_language.tr("Authorize once"));
            for label in labels {
                assert!(
                    !label.truncated,
                    "{ui_language:?} {width} {:?}",
                    label.lines
                );
                assert!(
                    label.bounds[0] >= 0.0 && label.bounds[0] + label.bounds[2] <= width + 0.001
                );
                assert!(
                    label.bounds[1] >= 0.0 && label.bounds[1] + label.bounds[3] <= height + 0.001
                );
            }
        }
    }
}

#[test]
#[cfg(target_os = "linux")]
fn strip_never_paints_or_accepts_a_grant_on_a_blocked_or_clipped_action() {
    use suzaku_map::{ime::gpu::with_font_metrics, ui::UiLanguage};
    let mut control = control();
    control.prepare("/adopt 2").unwrap();
    let chrome = PanelChromeState {
        ui_language: UiLanguage::English,
        ..Default::default()
    };
    let bounds = [0.0, 0.0, 420.0, 42.0];
    let target = frame();
    let (active, _) = control.strip_layout(&chrome, bounds, Some(&target), true);
    let rect = active.rectangles[1].1;
    let point = [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5];
    let mut missing = target.clone();
    missing.candidates.truncate(1);
    let mut private = target.clone();
    private.private = true;
    let mut strip = Strip::default();
    let wide = "Authorize once".chars().map(|ch| (ch, 14.0)).collect();
    for (geometry, labels) in [
        control.strip_layout(&chrome, bounds, None, true),
        control.strip_layout(&chrome, bounds, Some(&missing), true),
        control.strip_layout(&chrome, bounds, Some(&private), true),
        control.strip_layout(&chrome, bounds, Some(&target), false),
        with_font_metrics(std::sync::Arc::new(wide), || {
            control.strip_layout(&chrome, bounds, Some(&target), true)
        }),
    ] {
        assert_eq!(geometry.rectangles.len(), 1);
        assert_eq!(labels[2].role, TextRole::ToolLabel);
        strip.presented = Some(active.clone());
        assert!(strip.press(point, PointerSource::Mouse));
        strip.presented = Some(geometry);
        assert!(strip.release(point, PointerSource::Mouse).is_none());
        assert!(!strip.press(point, PointerSource::Mouse));
    }
}

#[test]
fn strip_requires_presentation_and_a_matching_press_before_release() {
    let initial = frame();
    let mut strip = Strip {
        prepared: Some(geometry(&initial, 1)),
        ..Default::default()
    };
    assert!(!strip.press(POINT, PointerSource::Mouse));
    assert!(strip.release(POINT, PointerSource::Mouse).is_none());
    strip.presented = strip.prepared.clone();
    assert!(strip.release(POINT, PointerSource::Mouse).is_none());
    assert!(strip.press(POINT, PointerSource::Mouse));
    assert!(strip.release(POINT, PointerSource::Mouse).is_some());
    assert!(strip.release(POINT, PointerSource::Mouse).is_none());
}

#[test]
fn generation_host_context_revision_and_geometry_changes_reject_old_presses() {
    let initial = frame();
    for changed_field in [
        "generation",
        "host",
        "context",
        "revision",
        "rectangle",
        "button",
    ] {
        let original = geometry(&initial, 1);
        let mut changed = original.clone();
        match changed_field {
            "generation" => changed.generation += 1,
            "host" => {
                changed.target.as_mut().unwrap().host =
                    "798c2c9f-c508-428a-baa9-be39b0721b2c".into();
            }
            "context" => changed.target.as_mut().unwrap().context += 1,
            "revision" => changed.target.as_mut().unwrap().revision += 1,
            "rectangle" => changed.rectangles[0].1[0] += 1.0,
            _ => changed.rectangles[0].0 = Button::Cancel,
        }
        let mut strip = Strip {
            prepared: Some(original.clone()),
            presented: Some(original),
            ..Default::default()
        };
        assert!(strip.press(POINT, PointerSource::Mouse));
        strip.prepared = Some(changed.clone());
        strip.presented = Some(changed);
        assert!(strip.release(POINT, PointerSource::Mouse).is_none());
    }
}

#[test]
fn unpresent_or_invalidate_retires_a_previously_pressed_button() {
    let initial = frame();
    for invalidate in [false, true] {
        let mut control = control();
        presented(&mut control, &initial);
        assert!(control.strip.press(POINT, PointerSource::Mouse));
        if invalidate {
            control.strip.invalidate();
        } else {
            control.strip.presented = None;
        }
        assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
    }
}

#[test]
fn mouse_and_touch_sources_cannot_complete_each_others_authorization() {
    let initial = frame();
    for (press, release) in [
        (PointerSource::Mouse, touch(1)),
        (touch(1), PointerSource::Mouse),
        (touch(1), touch(2)),
    ] {
        let mut control = control();
        presented(&mut control, &initial);
        assert!(control.strip.press(POINT, press));
        assert!(control.strip.release(POINT, release).is_none());
        assert!(control.strip.release(POINT, press).is_none());
    }
}

#[test]
fn a_second_press_never_steals_an_authorization_gesture_from_another_source() {
    let initial = frame();
    for (first, second) in [
        (PointerSource::Mouse, touch(1)),
        (touch(1), PointerSource::Mouse),
        (touch(1), touch(2)),
    ] {
        let mut control = control();
        presented(&mut control, &initial);
        assert!(control.strip.press(POINT, first));
        assert!(!control.strip.press(POINT, second));
        assert!(control.strip.release(POINT, second).is_none());
        assert!(control.strip.release(POINT, first).is_none());
    }
}

#[test]
fn release_outside_the_presented_target_and_nonfinite_points_do_not_authorize() {
    let initial = frame();
    for point in [
        [110.0, 20.0],
        [20.0, 40.0],
        [f32::NAN, 20.0],
        [20.0, f32::INFINITY],
    ] {
        let mut control = control();
        presented(&mut control, &initial);
        assert!(control.strip.press(POINT, PointerSource::Mouse));
        assert!(control.strip.release(point, PointerSource::Mouse).is_none());
        assert!(!control.strip.press(point, PointerSource::Mouse));
    }
}

#[test]
fn cancelling_or_closing_the_proposal_clears_one_shot_authorization_and_plan() {
    let initial = frame();
    let mut control = control();
    control.prepare("/clear").unwrap();
    let generation = control.generation;
    presented(&mut control, &initial);
    assert!(control.strip.press(POINT, PointerSource::Mouse));
    control.cancel_proposal();
    assert!(control.plan.is_none());
    assert_ne!(control.generation, generation);
    assert_eq!(control.status, Some("Proposal cancelled"));
    assert!(control.strip.prepared.is_none());
    assert!(control.strip.presented.is_none());
    assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
    assert!(!control.pending());
    #[cfg(target_os = "linux")]
    assert!(control.session.is_none());
}

#[test]
fn disconnect_retires_presented_authorization_without_publishing_success() {
    let initial = frame();
    let mut control = control();
    control.prepare("/seed").unwrap();
    presented(&mut control, &initial);
    assert!(control.strip.press(POINT, PointerSource::Mouse));
    control.observe(None);
    assert!(control.strip.prepared.is_none());
    assert!(control.strip.presented.is_none());
    assert!(control.strip.release(POINT, PointerSource::Mouse).is_none());
    assert!(control.output.is_none());
    assert!(!control.pending());
    assert_ne!(control.status, Some("Operation confirmed"));
}

#[cfg(target_os = "linux")]
#[test]
fn disconnect_and_close_revoke_an_idle_real_session_without_connecting_or_editing() {
    use std::path::Path;
    use suzaku_map::leselang::native_session::NativeSession;

    let initial = frame();
    for disconnect in [false, true] {
        let mut control = control();
        control.prepare("/clear").unwrap();
        // Construction starts an idle owner thread only. This test never
        // dispatches a transport request or connects to a socket, existing or
        // otherwise, and does not manufacture an execution acknowledgement.
        control.session = Some(
            NativeSession::new_at(
                Path::new("/tmp/suzaku-assistant-no-transport-tests/host.sock"),
                &initial,
                &["suzaku.read".into(), "suzaku.edit".into()],
            )
            .unwrap(),
        );
        assert!(!control.pending());
        if disconnect {
            control.observe(None);
            assert_eq!(control.status, Some("Native target changed"));
        } else {
            control.cancel_proposal();
            assert!(control.plan.is_none());
        }
        let session = control.session.as_ref().unwrap();
        assert!(session.is_uncertain());
        assert!(!session.is_pending());
        assert!(control.output.is_none());
        assert_ne!(control.status, Some("Operation confirmed"));
    }
}
