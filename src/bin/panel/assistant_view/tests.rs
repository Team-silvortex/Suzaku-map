use super::history::{
    MAX_HISTORY_PAGE_SCALARS, MAX_MESSAGE_BYTES, MAX_MESSAGE_SCALARS, MAX_MESSAGES,
    MAX_NATIVE_RESULT_SCALARS, history_rows,
};
use super::*;
use suzaku_map::ime::gpu::TextRole;

#[test]
fn completion_confirmation_requires_the_exact_presented_review() {
    let mut control = super::super::assistant::AssistantControl::default();
    control.enabled = true;
    control.prepare("/completion deep").unwrap();
    let mut chrome = PanelChromeState::default();
    let mut view = AssistantView::new();
    view.set_plan(control.plan_preview().as_deref());
    let review = control.settings_review(&chrome, true).unwrap();
    let action = AssistantUiAction::ConfirmSettings(review);
    assert!(view.set_settings_review(Some(review)));
    view.scene([640, 560], &chrome);
    view.presented();
    let at = point(&view, action);
    assert!(view.press(at, PointerSource::Mouse));
    assert!(!view.set_settings_review(Some(review)));
    assert_eq!(view.release(at, PointerSource::Mouse), Some(action));
    assert!(view.press(at, PointerSource::Mouse));
    chrome.completion_edit_generation += 1;
    assert!(view.set_settings_review(control.settings_review(&chrome, true)));
    view.scene([640, 560], &chrome);
    view.presented();
    assert_eq!(view.release(at, PointerSource::Mouse), None);
    assert_eq!(view.confirm_action(action), None);
    let waiting = control.settings_review(&chrome, false).unwrap();
    view.set_settings_review(Some(waiting));
    view.scene([640, 560], &chrome);
    view.presented();
    let disabled = AssistantUiAction::ConfirmSettings(waiting);
    assert_eq!(view.test_action_rect(disabled), None);
    assert_eq!(view.confirm_action(disabled), None);
}

fn prepared() -> AssistantView {
    let mut view = AssistantView::new();
    assert!(view.append("/draft"));
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    view
}

fn point(view: &AssistantView, action: AssistantUiAction) -> [f32; 2] {
    let rect = view
        .visible
        .as_ref()
        .unwrap()
        .targets
        .iter()
        .find(|target| target.action == action)
        .unwrap()
        .rect;
    [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5]
}

#[test]
fn tab_resumes_only_presented_fields_and_preserves_each_unicode_caret() {
    let chrome = PanelChromeState::default();
    let mut view = AssistantView::new();
    view.toggle_model_settings();
    let step = |view: &mut AssistantView, backwards, expected| {
        assert_eq!(
            view.tab_target(backwards),
            Some(AssistantUiAction::FocusModelField(expected))
        );
        view.focus_model_field(expected);
    };
    assert_eq!(view.tab_target(false), None);
    view.scene([640, 560], &chrome);
    view.presented();
    step(&mut view, false, ModelField::Endpoint);
    assert!(view.edit_key(KeyCode::Home));
    step(&mut view, false, ModelField::Model);
    assert!(view.append("春日"));
    assert!(view.edit_key(KeyCode::ArrowLeft));
    step(&mut view, false, ModelField::ApiKeyEnv);
    step(&mut view, false, ModelField::Endpoint);
    assert_eq!(view.caret(), 0);
    step(&mut view, false, ModelField::Model);
    assert!(view.set_preedit("天", None));
    assert!(view.tab_target(false).is_none());
    view.blur_editor();
    assert!(!view.is_composing());
    assert!(!view.editor_focused());
    view.scene([640, 560], &chrome);
    view.presented();
    assert!(view.ime_cursor_rect().is_none());
    step(&mut view, true, ModelField::Model);
    assert!(view.append("和"));
    assert_eq!(view.model_draft.model, "春和日");
    view.set_storage_state("Saving assistant settings", true);
    assert!(view.tab_target(false).is_none());
    view.set_storage_state("Assistant settings saved", false);
    view.unpresent();
    assert!(view.tab_target(true).is_none());
}

#[test]
fn focus_loss_retires_press_and_clear_confirmation_without_discarding_draft() {
    let mut view = prepared();
    let send = point(&view, AssistantUiAction::Prepare);
    assert!(view.press(send, PointerSource::Mouse));
    view.blur_editor();
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert_eq!(view.release(send, PointerSource::Mouse), None);
    assert_eq!(
        view.tab_target(false),
        Some(AssistantUiAction::FocusComposer)
    );
    view.toggle_model_settings();
    let clear = AssistantUiAction::ClearModelSettings;
    assert_eq!(view.confirm_action(clear), None);
    view.blur_editor();
    assert_eq!(view.confirm_action(clear), None);
    view.toggle_model_settings();
    assert_eq!(view.composer(), "/draft");
    assert!(view.tab_target(false).is_none());
}

#[test]
fn cancelled_pointer_gesture_preserves_the_rendered_line_for_a_fresh_click() {
    let mut view = prepared();
    let rect = view.composer_rect().unwrap();
    let start = [rect[0] + 1.0, rect[1] + rect[3] * 0.5];
    assert!(view.press(start, PointerSource::Mouse));
    view.cancel_press();
    assert_eq!(view.release(start, PointerSource::Mouse), None);
    assert_eq!(view.caret(), view.composer().len());
    assert!(view.press(start, PointerSource::Mouse));
    assert_eq!(
        view.release(start, PointerSource::Mouse),
        Some(AssistantUiAction::FocusComposer)
    );
    assert_eq!(view.caret(), 0);
    assert_eq!(view.composer(), "/draft");
}

#[test]
fn middle_edits_keep_composition_and_carets_with_their_own_fields() {
    let mut view = AssistantView::new();
    assert!(view.append("A🙂日 Z"));
    assert!(view.edit_key(KeyCode::Home));
    assert!(!view.backspace());
    assert!(view.edit_key(KeyCode::ArrowRight));
    assert!(view.edit_key(KeyCode::Delete));
    assert_eq!(view.composer(), "A日 Z");
    assert!(view.set_preedit("拼音", Some((3, 3))));
    assert_eq!(view.preview(), ("A拼音日 Z".to_owned(), 2));
    assert!(!view.edit_key(KeyCode::End));
    assert!(!view.edit_key(KeyCode::Delete));
    let chrome = PanelChromeState::default();
    view.scene([640, 560], &chrome);
    view.presented();
    let point = point(&view, AssistantUiAction::FocusComposer);
    assert!(view.press(point, PointerSource::Mouse));
    assert_eq!(
        view.release(point, PointerSource::Mouse),
        Some(AssistantUiAction::FocusComposer)
    );
    assert_eq!(view.preview(), ("A拼音日 Z".to_owned(), 2));
    view.clear_preedit();
    assert!(view.append("字"));
    assert!(view.edit_key(KeyCode::ArrowRight));
    assert!(view.backspace());
    assert_eq!(view.composer(), "A字 Z");

    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    assert!(view.append("model-2"));
    assert!(view.edit_key(KeyCode::ArrowLeft));
    assert!(view.edit_key(KeyCode::Delete));
    assert!(view.append("3"));
    assert_eq!(view.model_draft.model, "model-3");
    view.focus_model_field(ModelField::Endpoint);
    assert!(view.edit_key(KeyCode::Home));
    assert!(view.edit_key(KeyCode::ArrowRight));
    view.reset_model_draft(None);
    assert!(view.append("/v1"));
    assert_eq!(
        view.model_draft.endpoint,
        format!("{DEFAULT_LOCAL_ENDPOINT}/v1")
    );
    view.toggle_model_settings();
    assert!(view.append("あ"));
    assert_eq!(view.composer(), "A字あ Z");
    assert!(view.edit_key(KeyCode::End));
    assert!(!view.edit_key(KeyCode::Delete));
    view.clear_composer_if_matches("A字あ Z");
    assert!(view.append("new"));
    assert_eq!(view.composer(), "new");
}

#[test]
fn pointer_edits_follow_visible_unicode_stops_and_retire_stale_presses() {
    let mut view = AssistantView::new();
    let chrome = PanelChromeState::default();
    let seed = "Hello 世界🙂  ".repeat(24);
    view.append(&seed);
    view.scene([420, 530], &chrome);
    view.presented();
    let line = view.visible.as_ref().unwrap().line.as_ref().unwrap();
    let index = seed.chars().count() - 3;
    let p = [line.stops[index], line.caret[1] + 1.0];
    assert!(line.stops[0] < 0.0, "long prefix must scroll");
    assert_eq!(line.stops.len(), seed.chars().count() + 1);
    assert!(view.press(p, PointerSource::Mouse));
    assert!(view.edit_key(KeyCode::ArrowLeft));
    assert!(view.release(p, PointerSource::Mouse).is_none());
    assert!(view.edit_key(KeyCode::End));
    view.scene([420, 530], &chrome);
    view.presented();
    let touch = PointerSource::Touch(DeviceId::dummy(), 7);
    assert!(view.press(p, touch));
    assert_eq!(
        view.release(p, touch),
        Some(AssistantUiAction::FocusComposer)
    );
    assert!(view.append("語"));
    assert_eq!(
        view.composer(),
        format!("{}語🙂  ", seed.strip_suffix("🙂  ").unwrap())
    );
    view.scene([420, 530], &chrome);
    view.presented();
    let caret = view.ime_cursor_rect().unwrap();
    let rect = view.composer_rect().unwrap();
    assert!(caret[0] > rect[0] && caret[0] + caret[2] < rect[0] + rect[2]);
    assert!(caret[2] < 4.0);
}

#[test]
fn composer_preserves_literal_spaces_and_unicode_with_scalar_backspace() {
    let mut view = AssistantView::new();
    assert!(view.append("  日本😀e\u{301}  "));
    assert_eq!(view.composer(), "  日本😀e\u{301}  ");
    assert!(view.backspace());
    assert!(view.backspace());
    assert!(view.backspace());
    assert_eq!(view.composer(), "  日本😀e");
    assert!(!view.append("\n"));
    assert!(!view.append("\r"));
    assert!(!view.append("\t"));
    assert!(!view.append("\0"));
    assert_eq!(view.composer(), "  日本😀e");
}

#[test]
fn composer_limits_are_atomic_in_bytes_and_scalars() {
    let mut view = AssistantView::new();
    assert!(view.append(&"😀".repeat(512)));
    assert_eq!(view.composer().len(), 2048);
    assert!(!view.append("x"));
    assert_eq!(view.composer().chars().count(), 512);
    let mut ascii = AssistantView::new();
    assert!(ascii.append(&"x".repeat(512)));
    assert!(!ascii.append("x"));
    assert!(!AssistantView::new().append(&"x".repeat(513)));
}

#[test]
fn preedit_is_render_only_and_byte_cursor_never_slices_a_scalar() {
    let mut view = AssistantView::new();
    view.append("literal ");
    assert!(view.set_preedit("😀日本", Some((1, usize::MAX))));
    assert_eq!(view.preedit_cursor, 0);
    assert_eq!(view.composer(), "literal ");
    assert!(view.is_composing());
    assert!(!view.append("duplicate"));
    assert!(!view.backspace());
    assert!(view.set_preedit("😀日本", Some((5, 5))));
    assert_eq!(view.preedit_cursor, 1);
    view.clear_preedit();
    assert!(!view.is_composing());
    assert!(view.append("😀日本"));
    assert_eq!(view.composer(), "literal 😀日本");
}

#[test]
fn refocusing_the_same_composer_preserves_preedit_and_rejected_ime_ownership() {
    for rejected in [false, true] {
        let mut view = AssistantView::new();
        view.focus_composer();
        assert!(view.append("Keep this chat draft "));
        let preedit = if rejected {
            "x".repeat(MAX_COMPOSER_SCALARS + 1)
        } else {
            "拼".into()
        };
        assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        let at = point(&view, AssistantUiAction::FocusComposer);
        assert!(view.press(at, PointerSource::Mouse));
        assert_eq!(
            view.release(at, PointerSource::Mouse),
            Some(AssistantUiAction::FocusComposer)
        );

        view.focus_composer();

        assert!(view.is_composing(), "rejected={rejected}");
        assert_eq!(view.preedit, if rejected { "" } else { "拼" });
        assert_eq!(view.preedit_cursor, usize::from(!rejected));
        assert_eq!(view.composer(), "Keep this chat draft ");
        assert!(!view.append("premature key text"));
        assert!(!view.backspace());
        assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
    }
}

#[test]
fn switching_from_a_model_field_to_the_composer_retires_field_owned_ime() {
    for rejected in [false, true] {
        let mut view = AssistantView::new();
        assert!(view.append("Keep this chat draft "));
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        assert!(view.append("synthetic-model"));
        let preedit = if rejected {
            "x".repeat(MAX_COMPOSER_SCALARS + 1)
        } else {
            "拼".into()
        };
        assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);

        view.focus_composer();

        assert!(!view.is_composing());
        assert!(view.preedit.is_empty());
        assert_eq!(view.preedit_cursor, 0);
        assert!(view.focused_model_field().is_none());
        assert_eq!(view.model_draft.model, "synthetic-model");
        assert_eq!(view.composer(), "Keep this chat draft ");
    }
}

#[test]
fn invalid_or_overbudget_preedit_cannot_leave_an_old_composition() {
    let mut view = AssistantView::new();
    view.set_preedit("pending", None);
    assert!(!view.set_preedit("\n", None));
    assert!(view.preedit.is_empty());
    assert!(view.is_composing());
    assert!(!view.append("must not become a physical-key duplicate"));
    assert!(!view.backspace());
    view.clear_preedit();
    assert!(!view.is_composing());
    view.append(&"x".repeat(511));
    assert!(!view.set_preedit("two", None));
    assert!(view.preedit.is_empty());
    assert!(view.is_composing());
    assert_eq!(view.composer().len(), 511);
    assert!(view.set_preedit("", None));
    assert!(!view.is_composing());
    assert_eq!(view.composer().len(), 511);
}

#[test]
fn rejected_nonempty_preedit_still_disables_prepare_and_retires_old_presses() {
    for invalid in ["\n".to_string(), "x".repeat(MAX_COMPOSER_SCALARS + 1)] {
        let mut view = prepared();
        let at = point(&view, AssistantUiAction::Prepare);
        assert!(view.press(at, PointerSource::Mouse));
        assert!(!view.set_preedit(&invalid, None));
        assert!(view.is_composing());
        assert!(view.preedit.is_empty());
        assert_eq!(view.composer(), "/draft");
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
        assert!(
            !view
                .visible
                .as_ref()
                .unwrap()
                .targets
                .iter()
                .any(|target| target.action == AssistantUiAction::Prepare)
        );
        view.clear_preedit();
        assert!(!view.is_composing());
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            view.visible
                .as_ref()
                .unwrap()
                .targets
                .iter()
                .any(|target| target.action == AssistantUiAction::Prepare)
        );
    }
}

#[test]
fn messages_and_plan_are_bounded_memory_not_grants_or_source_execution() {
    let mut view = AssistantView::new();
    let raw = "😀".repeat(5000);
    for _ in 0..100 {
        view.add_message("assistant", &raw);
    }
    view.set_plan(Some(&raw));
    assert_eq!(view.transcript.messages().len(), MAX_MESSAGES);
    assert!(
        view.transcript
            .messages()
            .iter()
            .all(|message| message.text.len() <= MAX_MESSAGE_BYTES
                && message.text.chars().count() <= MAX_MESSAGE_SCALARS)
    );
    assert_eq!(
        view.transcript.plan().unwrap().chars().count(),
        MAX_MESSAGE_SCALARS
    );
    assert!(view.composer().is_empty());
    view.add_message("unknown", "unsafe\0body");
    assert_eq!(view.transcript.messages().last().unwrap().role, "System");
    assert!(
        !view
            .transcript
            .messages()
            .last()
            .unwrap()
            .text
            .contains('\0')
    );
}

#[test]
fn gestures_need_presented_geometry_and_the_matching_pointer() {
    let mut view = prepared();
    let at = point(&view, AssistantUiAction::Prepare);
    view.unpresent();
    assert!(!view.press(at, PointerSource::Mouse));
    view.presented();
    assert!(view.press(at, PointerSource::Touch(DeviceId::dummy(), 7)));
    assert_eq!(
        view.release(at, PointerSource::Touch(DeviceId::dummy(), 8)),
        None
    );
    assert!(view.press(at, PointerSource::Mouse));
    assert_eq!(
        view.release(at, PointerSource::Mouse),
        Some(AssistantUiAction::Prepare)
    );
    assert_eq!(view.release(at, PointerSource::Mouse), None);
}

#[test]
fn content_resize_and_surface_failure_retire_pressed_intent() {
    for mutation in 0..5 {
        let mut view = prepared();
        let at = point(&view, AssistantUiAction::Prepare);
        assert!(view.press(at, PointerSource::Mouse));
        match mutation {
            0 => {
                view.append(" ");
            }
            1 => view.set_plan(Some("proposal")),
            2 => view.set_status("Proposal ready"),
            3 => {
                view.scene([650, 560], &PanelChromeState::default());
            }
            _ => view.invalidate(),
        }
        view.presented();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
    }
}

#[test]
fn ordinary_redraw_keeps_a_matching_press_but_unpresented_release_fails() {
    let mut view = prepared();
    let at = point(&view, AssistantUiAction::Prepare);
    assert!(view.press(at, PointerSource::Mouse));
    view.unpresent();
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert_eq!(
        view.release(at, PointerSource::Mouse),
        Some(AssistantUiAction::Prepare)
    );
    assert!(view.press(at, PointerSource::Mouse));
    view.unpresent();
    assert_eq!(view.release(at, PointerSource::Mouse), None);
    view.presented();
    assert_eq!(view.release(at, PointerSource::Mouse), None);
}

#[test]
fn quick_groups_keep_composition_and_prepare_exact_commands_in_all_languages() {
    for ui_language in UiLanguage::ALL {
        let chrome = PanelChromeState {
            ui_language,
            ..Default::default()
        };
        for size in [[420, 530], [640, 560], [960, 740]] {
            let mut view = AssistantView::new();
            assert!(view.append("draft 猫"));
            for (group, _) in QuickGroup::TABS {
                view.scene(size, &chrome);
                view.presented();
                let tab = AssistantUiAction::ChooseGroup(group);
                let at = point(&view, tab);
                assert!(view.press(at, PointerSource::Mouse));
                assert_eq!(view.release(at, PointerSource::Mouse), Some(tab));
                assert_eq!(view.confirm_action(tab), None);
                view.scene(size, &chrome);
                view.presented();
                for &(_, command) in group.commands() {
                    let action = AssistantUiAction::Quick(command);
                    let at = point(&view, action);
                    assert!(view.press(at, PointerSource::Mouse));
                    assert_eq!(view.release(at, PointerSource::Mouse), Some(action));
                    assert!(super::super::assistant_plan::parse(command).is_ok());
                }
            }
            assert_eq!(view.composer(), "draft 猫");
            view.set_preedit("かな", None);
            view.scene(size, &chrome);
            view.presented();
            assert!(
                view.test_action_rect(AssistantUiAction::Quick("/translate ja"))
                    .is_none()
            );
            assert!(view.is_composing());
        }
    }
}

#[test]
fn quick_buttons_only_return_fixed_prepare_intents() {
    let mut view = prepared();
    for (_, command) in QUICK {
        let action = AssistantUiAction::Quick(command);
        let at = point(&view, action);
        assert!(view.press(at, PointerSource::Mouse));
        assert_eq!(view.release(at, PointerSource::Mouse), Some(action));
        assert_eq!(view.composer(), "/draft");
    }
    assert!(!view.press([f32::NAN, 0.0], PointerSource::Mouse));
}

#[test]
fn prepare_is_disabled_for_empty_or_pending_ime_text() {
    let mut view = AssistantView::new();
    view.append("  ");
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(
        !view
            .visible
            .as_ref()
            .unwrap()
            .targets
            .iter()
            .any(|target| target.action == AssistantUiAction::Prepare)
    );
    view.append("/draft");
    view.set_preedit("未確定", None);
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(
        !view
            .visible
            .as_ref()
            .unwrap()
            .targets
            .iter()
            .any(|target| target.action == AssistantUiAction::Prepare)
    );
}

#[test]
fn scenes_clip_multilingual_content_and_targets_to_the_viewport() {
    for language in UiLanguage::ALL.into_iter().skip(1) {
        for size in [[400, 220], [480, 420], [640, 560], [960, 800]] {
            for scale in [
                DisplayTextScale::Small,
                DisplayTextScale::Medium,
                DisplayTextScale::Large,
            ] {
                let mut view = AssistantView::new();
                view.add_message("user", "中文 日本語 한국어 français português e\u{301}");
                view.add_message("assistant", "Local text only");
                view.set_plan(Some("suzaku.candidates.next(revision: 7)"));
                view.append("  日本😀  ");
                let chrome = PanelChromeState {
                    ui_language: language,
                    text_scale: scale,
                    ..Default::default()
                };
                let scene = view.scene(size, &chrome);
                view.presented();
                assert!(
                    view.visible
                        .as_ref()
                        .unwrap()
                        .targets
                        .iter()
                        .any(|target| target.action == AssistantUiAction::Close)
                );
                for target in &view.visible.as_ref().unwrap().targets {
                    assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
                    assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
                    assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
                }
                for glyph in scene.atlas_glyphs {
                    let clip = glyph
                        .clip_rect
                        .expect("every assistant glyph has a viewport");
                    assert!(clip.iter().all(|value| value.is_finite()));
                    assert!(clip[0] >= 0.0 && clip[1] >= 0.0);
                    assert!(clip[0] + clip[2] <= size[0] as f32 + 0.001);
                    assert!(clip[1] + clip[3] <= size[1] as f32 + 0.001);
                }
            }
        }
    }
}

#[test]
fn zero_size_has_no_prepared_or_presented_action() {
    let mut view = prepared();
    let scene = view.scene([0, 0], &PanelChromeState::default());
    view.presented();
    assert!(scene.quads.is_empty());
    assert!(view.visible.is_none());
    assert!(view.composer_rect().is_none());
}

#[test]
fn composer_scene_keeps_spaces_and_ime_preview_without_mutating_committed_text() {
    let mut view = AssistantView::new();
    view.append("  日本  ");
    view.set_preedit("😀", Some((4, 4)));
    let scene = view.scene([640, 560], &PanelChromeState::default());
    let input = scene
        .text_sections
        .iter()
        .find(|section| section.role == TextRole::InputValue)
        .unwrap();
    assert_eq!(input.layouts[0].lines, ["  日本  😀"]);
    assert_eq!(view.composer(), "  日本  ");
    assert!(scene.atlas_glyphs.iter().any(|glyph| glyph.ch == '日'));
    assert!(scene.atlas_glyphs.iter().any(|glyph| glyph.ch == '😀'));
}

fn local_config() -> AssistantConfig {
    AssistantConfig {
        enabled: true,
        connection: Some(ModelConnection {
            scope: ModelScope::Local,
            protocol: ModelProtocol::Ollama,
            endpoint: DEFAULT_LOCAL_ENDPOINT.into(),
            model: "synthetic-assistant-model".into(),
            api_key_env: None,
        }),
        ..Default::default()
    }
}

#[test]
fn model_status_reports_configuration_consent_and_pending_without_claiming_authentication() {
    let mut view = AssistantView::new();
    assert_eq!(view.model_status(), MODEL_UNCONFIGURED);
    let mut config = local_config();
    config.enabled = false;
    view.set_model_state(&config, false);
    assert_eq!(view.model_status(), MODEL_DISABLED);
    config.enabled = true;
    view.set_model_state(&config, false);
    assert_eq!(view.model_status(), MODEL_READY);
    let connection = config.connection.as_mut().unwrap();
    connection.scope = ModelScope::Cloud;
    connection.endpoint = "https://models.example/v1/chat/completions".into();
    view.set_model_state(&config, false);
    assert_eq!(view.model_status(), MODEL_CONSENT);
    config.cloud_consent = true;
    view.set_model_state(&config, false);
    assert_eq!(view.model_status(), MODEL_READY);
    view.set_model_state(&config, true);
    assert_eq!(view.model_status(), MODEL_PENDING);
}

#[test]
fn model_fields_edit_connection_identity_separately_from_the_chat_draft() {
    let mut view = AssistantView::new();
    view.append("Keep this conversation draft");
    view.toggle_model_settings();
    assert!(view.editing_model_settings());
    assert!(!view.append("unfocused settings input"));
    view.focus_model_field(ModelField::Model);
    assert!(view.append("synthetic-assistant-model"));
    let connection = view.model_connection_draft().unwrap();
    assert_eq!(connection.scope, ModelScope::Local);
    assert_eq!(connection.endpoint, DEFAULT_LOCAL_ENDPOINT);
    assert_eq!(connection.model, "synthetic-assistant-model");
    assert!(connection.api_key_env.is_none());
    view.cycle_model_scope();
    assert!(view.model_connection_draft().is_err());
    assert_eq!(view.model_draft.endpoint, DEFAULT_LOCAL_ENDPOINT);
    view.cycle_model_scope();
    view.cycle_model_protocol();
    assert_eq!(view.model_draft.protocol, ModelProtocol::OpenAiCompatible);
    assert_eq!(view.composer(), "Keep this conversation draft");
    view.toggle_model_settings();
    assert!(!view.model_settings_open());
    assert!(view.focused_model_field().is_none());
    assert_eq!(view.composer(), "Keep this conversation draft");
}

#[test]
fn repeated_model_sync_preserves_field_edits_until_identity_changes_or_editor_reopens() {
    let mut view = AssistantView::new();
    let mut config = local_config();
    view.set_model_state(&config, false);
    assert!(view.append("Keep this conversation draft"));
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    view.append("-draft");
    assert!(view.set_preedit("拼", Some((3, 3))));
    view.set_model_state(&config, false);
    view.set_model_state(&config, true);
    config.enabled = false;
    view.set_model_state(&config, false);
    assert_eq!(view.model_draft.model, "synthetic-assistant-model-draft");
    assert!(view.is_composing());
    assert_eq!(view.preedit, "拼");
    assert_eq!(view.preedit_cursor, 1);
    assert_eq!(view.composer(), "Keep this conversation draft");
    config.connection.as_mut().unwrap().model = "different-applied-model".into();
    view.set_model_state(&config, false);
    assert!(!view.is_composing());
    assert_eq!(view.model_draft.model, "different-applied-model");
    view.append("-discarded");
    view.toggle_model_settings();
    view.toggle_model_settings();
    assert_eq!(view.model_draft.model, "different-applied-model");
}

#[test]
fn explicit_model_draft_reset_replaces_unapplied_fields_and_field_owned_ime() {
    for config in [local_config(), AssistantConfig::default()] {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            view.set_model_state(&config, false);
            assert!(view.append("Keep this conversation draft"));
            view.toggle_model_settings();
            view.cycle_model_scope();
            view.cycle_model_protocol();
            for field in [
                ModelField::Endpoint,
                ModelField::ApiKeyEnv,
                ModelField::Model,
            ] {
                view.focus_model_field(field);
                assert!(view.append("unapplied"));
            }
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
            assert!(view.is_composing());

            view.reset_model_draft(config.connection.as_ref());

            let expected = ModelDraft::from_connection(config.connection.as_ref());
            assert_eq!(view.model_draft.scope, expected.scope);
            assert_eq!(view.model_draft.protocol, expected.protocol);
            assert_eq!(view.model_draft.endpoint, expected.endpoint);
            assert_eq!(view.model_draft.model, expected.model);
            assert_eq!(view.model_draft.api_key_env, expected.api_key_env);
            assert!(!view.is_composing());
            assert!(view.preedit.is_empty());
            assert_eq!(view.preedit_cursor, 0);
            assert!(view.model_config == config);
            assert_eq!(view.composer(), "Keep this conversation draft");
        }
    }
}

#[test]
fn explicit_model_draft_reset_preserves_conversation_ime_ownership() {
    for config in [local_config(), AssistantConfig::default()] {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            view.set_model_state(&config, false);
            view.focus_composer();
            assert!(view.append("Keep this conversation draft"));
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);

            view.reset_model_draft(config.connection.as_ref());

            assert!(view.is_composing());
            assert_eq!(view.preedit, if rejected { "" } else { "拼" });
            assert_eq!(view.preedit_cursor, usize::from(!rejected));
            assert!(!view.append("premature text"));
            assert!(!view.backspace());
            assert!(view.model_config == config);
            assert_eq!(view.composer(), "Keep this conversation draft");
        }
    }
}

#[test]
fn explicit_model_draft_reset_retires_clear_confirmation_and_pressed_targets() {
    let mut view = AssistantView::new();
    let config = local_config();
    view.set_model_state(&config, false);
    view.toggle_model_settings();
    let clear = AssistantUiAction::ClearModelSettings;
    assert_eq!(view.confirm_action(clear), None);
    assert!(view.clear_confirmation);
    view.scene([640, 800], &PanelChromeState::default());
    view.presented();
    let at = point(&view, clear);
    assert!(view.press(at, PointerSource::Mouse));

    view.reset_model_draft(config.connection.as_ref());

    assert!(!view.clear_confirmation);
    view.presented();
    assert_eq!(view.release(at, PointerSource::Mouse), None);
    view.scene([640, 800], &PanelChromeState::default());
    view.presented();
    let at = point(&view, clear);
    assert!(view.press(at, PointerSource::Mouse));
    assert_eq!(view.release(at, PointerSource::Mouse), Some(clear));
    assert_eq!(view.confirm_action(clear), None);
    assert!(view.clear_confirmation);
}

#[test]
fn loaded_connection_preserves_conversation_preedit_and_rejected_ime_ownership() {
    for rejected in [false, true] {
        let mut view = AssistantView::new();
        view.set_storage_state("Loading assistant settings", true);
        view.focus_composer();
        assert!(view.append("Send after composition: "));
        let preedit = if rejected {
            "x".repeat(MAX_COMPOSER_SCALARS + 1)
        } else {
            "拼".into()
        };
        assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
        assert!(view.is_composing());

        // A Load completion replaces settings and accepted dialogue while
        // the independently owned conversation draft may still be composing.
        view.clear_messages();
        view.set_model_state(&local_config(), false);
        view.set_storage_state("Assistant settings saved", false);

        assert!(view.is_composing(), "rejected={rejected}");
        assert_eq!(view.preedit, if rejected { "" } else { "拼" });
        assert_eq!(view.preedit_cursor, usize::from(!rejected));
        assert_eq!(view.composer(), "Send after composition: ");
        assert_eq!(view.model_draft.model, "synthetic-assistant-model");
        assert!(!view.append("premature text"));
        assert!(!view.backspace());
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());

        view.clear_preedit();
        assert!(view.append("拼音"));
        assert_eq!(view.composer(), "Send after composition: 拼音");
    }
}

#[test]
fn connection_replacement_clears_preedit_owned_by_the_replaced_model_field() {
    for rejected in [false, true] {
        let mut view = AssistantView::new();
        let mut config = local_config();
        view.set_model_state(&config, false);
        assert!(view.append("Keep this conversation draft"));
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        let preedit = if rejected {
            "x".repeat(MAX_COMPOSER_SCALARS + 1)
        } else {
            "拼".into()
        };
        assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
        assert!(view.is_composing());

        config.connection.as_mut().unwrap().model = "replacement-model".into();
        view.set_model_state(&config, false);

        assert!(!view.is_composing());
        assert!(view.preedit.is_empty());
        assert_eq!(view.preedit_cursor, 0);
        assert_eq!(
            view.model_connection_draft().unwrap().model,
            "replacement-model"
        );
        assert_eq!(view.composer(), "Keep this conversation draft");
    }
}

#[test]
fn background_busy_and_status_changes_preserve_conversation_ime_ownership() {
    for rejected in [false, true] {
        let mut view = AssistantView::new();
        let config = local_config();
        view.set_model_state(&config, false);
        assert!(view.append("Unsent draft: "));
        let preedit = if rejected {
            "x".repeat(MAX_COMPOSER_SCALARS + 1)
        } else {
            "拼".into()
        };
        assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);

        for (model_busy, storage_status, storage_busy) in [
            (true, "Saving assistant settings", true),
            (true, "Assistant settings saved", false),
            (false, "Loading assistant settings", true),
            (false, "Assistant settings saved", false),
        ] {
            view.set_model_state(&config, model_busy);
            view.set_storage_state(storage_status, storage_busy);
            view.set_status("Assistant reply ready");
            assert!(view.is_composing(), "rejected={rejected}");
            assert_eq!(view.preedit, if rejected { "" } else { "拼" });
            assert_eq!(view.preedit_cursor, usize::from(!rejected));
            assert_eq!(view.composer(), "Unsent draft: ");
            assert!(!view.backspace());
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
        }
    }
}

#[test]
fn storage_busy_clears_model_field_preedit_and_blocks_edits_until_idle() {
    for rejected in [false, true] {
        let mut view = AssistantView::new();
        let config = local_config();
        view.set_model_state(&config, false);
        assert!(view.append("Keep this conversation draft"));
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        assert!(view.append("-unsaved"));
        let draft = view.model_connection_draft().unwrap();
        let preedit = if rejected {
            "x".repeat(MAX_COMPOSER_SCALARS + 1)
        } else {
            "拼".into()
        };
        assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
        assert!(view.is_composing());

        view.set_storage_state("Saving assistant settings", true);

        assert!(!view.is_composing());
        assert!(view.preedit.is_empty());
        assert_eq!(view.preedit_cursor, 0);
        assert!(!view.append("blocked"));
        assert!(!view.backspace());
        assert!(view.model_connection_draft().unwrap() == draft);
        assert!(view.model_config == config);
        assert_eq!(view.composer(), "Keep this conversation draft");

        view.set_storage_state("Assistant settings saved", false);
        assert!(view.append("-editable"));
        assert_eq!(
            view.model_draft.model,
            "synthetic-assistant-model-unsaved-editable"
        );
        assert!(view.model_config == config);
        assert_eq!(view.composer(), "Keep this conversation draft");
    }
}

#[test]
fn setting_fields_enforce_their_limits_and_ime_ownership_without_mutating_chat() {
    let mut view = AssistantView::new();
    view.append("chat");
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    assert!(view.append(&"😀".repeat(64)));
    assert!(!view.append("x"));
    assert!(!view.set_preedit("x", None));
    assert!(view.is_composing());
    assert!(view.model_connection_draft().is_err());
    assert!(!view.backspace());
    view.clear_preedit();
    assert!(view.backspace());
    assert!(view.set_preedit("日", Some((1, 1))));
    assert_eq!(view.preedit_cursor, 0);
    view.focus_model_field(ModelField::ApiKeyEnv);
    assert!(!view.is_composing());
    assert!(view.append(&"X".repeat(128)));
    assert!(!view.append("X"));
    assert!(!view.append("\n"));
    assert_eq!(view.composer(), "chat");
}

#[test]
fn pending_disables_natural_language_send_but_keeps_cancel_and_fixed_local_commands() {
    let mut view = AssistantView::new();
    view.append("Explain this draft");
    view.set_model_state(&local_config(), true);
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
    assert!(view.test_action_rect(AssistantUiAction::Cancel).is_some());
    assert!(
        view.test_action_rect(AssistantUiAction::Quick("/draft"))
            .is_some()
    );
    view.clear_composer_if_matches("Explain this draft");
    view.append("/draft");
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(view.test_action_rect(AssistantUiAction::Prepare).is_some());
}

#[test]
fn prepare_eligibility_blocks_busy_chat_retries_without_mutating_status_or_composer() {
    let mut view = AssistantView::new();
    let config = local_config();
    view.set_model_state(&config, true);
    view.set_status("Assistant request cancelled; execution or billing is unknown");
    assert!(view.append("Retry when the retired worker is free"));
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());

    assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
    assert_eq!(view.composer(), "Retry when the retired worker is free");
    assert_eq!(
        view.status,
        "Assistant request cancelled; execution or billing is unknown"
    );

    view.set_model_state(&config, false);
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(view.test_action_rect(AssistantUiAction::Prepare).is_some());
    assert_eq!(
        view.confirm_action(AssistantUiAction::Prepare),
        Some(AssistantUiAction::Prepare)
    );
    assert_eq!(view.composer(), "Retry when the retired worker is free");
    assert_eq!(
        view.status,
        "Assistant request cancelled; execution or billing is unknown"
    );
}

#[test]
fn prepare_eligibility_rejects_empty_and_composing_chat_for_both_input_paths() {
    for draft in ["", "  "] {
        let mut view = AssistantView::new();
        view.append(draft);
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
        assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
        assert_eq!(view.composer(), draft);
    }
    for draft in ["Explain this", "/draft"] {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            assert!(view.append(draft));
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, None), !rejected);
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
            assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
            assert!(view.is_composing());
            assert_eq!(view.composer(), draft);
        }
    }
}

#[test]
fn prepare_eligibility_keeps_local_commands_and_respects_the_settings_lock() {
    let mut view = AssistantView::new();
    view.set_model_state(&local_config(), true);
    assert!(view.append("/draft"));
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(view.test_action_rect(AssistantUiAction::Prepare).is_some());
    assert_eq!(
        view.confirm_action(AssistantUiAction::Prepare),
        Some(AssistantUiAction::Prepare)
    );

    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    view.set_storage_state("Saving assistant settings", true);
    view.scene([640, 800], &PanelChromeState::default());
    view.presented();
    assert!(
        view.test_action_rect(AssistantUiAction::ApplyModelSettings)
            .is_none()
    );
    assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
    assert_eq!(view.composer(), "/draft");

    view.set_storage_state("Assistant settings saved", false);
    view.scene([640, 800], &PanelChromeState::default());
    view.presented();
    assert!(
        view.test_action_rect(AssistantUiAction::ApplyModelSettings)
            .is_some()
    );
    assert_eq!(
        view.confirm_action(AssistantUiAction::Prepare),
        Some(AssistantUiAction::Prepare)
    );
    assert!(view.set_preedit("拼", None));
    assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
    assert!(view.is_composing());
    assert_eq!(view.composer(), "/draft");
    view.clear_preedit();
    while view.backspace() {}
    assert!(view.model_connection_draft().is_err());
    assert_eq!(
        view.confirm_action(AssistantUiAction::ClearModelSettings),
        None
    );
    assert!(view.clear_confirmation);
    view.scene([640, 800], &PanelChromeState::default());
    view.presented();
    assert!(
        view.test_action_rect(AssistantUiAction::ApplyModelSettings)
            .is_none()
    );
    assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
    assert!(!view.clear_confirmation);
}

#[test]
fn sent_text_clearing_preserves_changed_chat_and_settings_and_full_accepted_replies() {
    let mut view = AssistantView::new();
    view.append("sent");
    view.clear_composer_if_matches("old");
    assert_eq!(view.composer(), "sent");
    view.clear_composer_if_matches("sent");
    assert!(view.composer().is_empty());
    view.append("new draft");
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    view.append("synthetic-model");
    view.clear_composer_if_matches("new draft");
    assert_eq!(view.model_draft.model, "synthetic-model");
    let reply = format!("{}\n\tOK", "😀".repeat(1996));
    view.add_message("assistant", &reply);
    assert_eq!(view.transcript.messages().last().unwrap().text, reply);
    view.set_plan(Some("append_text(text: \"literal operation argument\")"));
    view.clear_messages();
    assert!(view.transcript.messages().is_empty());
    assert!(view.transcript.plan().is_none());
    assert_eq!(view.model_draft.model, "synthetic-model");
}

#[test]
fn settings_controls_obey_presented_geometry_and_transitions_retire_pressed_intent() {
    let mut view = prepared();
    let at = point(&view, AssistantUiAction::ToggleModelSettings);
    assert!(view.press(at, PointerSource::Mouse));
    view.toggle_model_settings();
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert_eq!(view.release(at, PointerSource::Mouse), None);
    assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
    let field = AssistantUiAction::FocusModelField(ModelField::Model);
    let at = point(&view, field);
    assert!(view.press(at, PointerSource::Mouse));
    assert_eq!(view.release(at, PointerSource::Mouse), Some(field));
    view.focus_model_field(ModelField::Model);
    view.append("synthetic-model");
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(view.composer_rect().is_some());
    assert!(
        view.test_action_rect(AssistantUiAction::ApplyModelSettings)
            .is_some()
    );
    assert!(
        view.test_action_rect(AssistantUiAction::ToggleCloudConsent)
            .is_none()
    );
}

#[test]
fn cloud_consent_grants_only_the_visible_applied_recipient_but_revocation_stays_available() {
    let mut view = AssistantView::new();
    let mut config = local_config();
    let connection = config.connection.as_mut().unwrap();
    connection.scope = ModelScope::Cloud;
    connection.endpoint = "https://models.example/v1/chat/completions".into();
    view.set_model_state(&config, false);
    view.toggle_model_settings();
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(
        view.test_action_rect(AssistantUiAction::ToggleCloudConsent)
            .is_some()
    );
    view.focus_model_field(ModelField::Model);
    view.append("-other-recipient");
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(
        view.test_action_rect(AssistantUiAction::ToggleCloudConsent)
            .is_none()
    );
    config.cloud_consent = true;
    view.set_model_state(&config, false);
    view.cycle_model_scope();
    assert!(view.model_connection_draft().is_err());
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(
        view.test_action_rect(AssistantUiAction::ToggleCloudConsent)
            .is_some()
    );
}

fn history_page_text(view: &AssistantView) -> &str {
    let pages = view.transcript.pages();
    let start = pages.starts[view.page_index()];
    let end = pages
        .starts
        .get(view.page_index() + 1)
        .copied()
        .unwrap_or(pages.text.len());
    &pages.text[start..end]
}

fn history_chrome() -> PanelChromeState {
    PanelChromeState {
        ui_language: UiLanguage::English,
        ..Default::default()
    }
}

#[test]
fn native_read_pages_keep_the_last_numbered_candidate_without_expanding_chat() {
    let mut view = AssistantView::new();
    let rows = (1..=32)
        .map(|i| format!("{i}. {}", "x".repeat(128)))
        .collect::<Vec<_>>()
        .join("\n");
    view.add_message("assistant", &rows);
    assert_eq!(
        view.transcript.messages()[0].text.len(),
        MAX_MESSAGE_SCALARS
    );
    view.clear_messages();
    view.add_native_result(&rows);
    assert_eq!(view.transcript.messages()[0].text, rows);
    let mut shown = String::new();
    loop {
        view.scene([420, 530], &history_chrome());
        shown.push_str(history_page_text(&view));
        if !view.next_page() {
            break;
        }
    }
    assert!(shown.contains(&rows));
    view.add_native_result(&"界".repeat(MAX_NATIVE_RESULT_SCALARS));
    assert!(view.transcript.messages().last().unwrap().text.len() <= MAX_MESSAGE_BYTES);
}

#[test]
fn history_pages_retain_every_record_and_full_multilingual_reply_and_proposal() {
    let mut view = AssistantView::new();
    for index in 0..MAX_MESSAGES + 1 {
        view.add_message("user", &format!("record{index:02}"));
    }
    let reply = format!(
        "{}\nSecond line\n\tcombining e\u{301}\nReply end",
        "中文日本語한국어😀".repeat(130)
    );
    view.add_message("assistant", &reply);
    let literal = "日😀\\\"".repeat(64);
    assert_eq!(literal.chars().count(), 256);
    let proposal = serde_json::json!({"text": literal});
    let plan = format!("suzaku.draft.append {proposal}");
    view.set_plan(Some(&plan));
    let expected = view.transcript.history_text(UiLanguage::English).0;
    assert!(expected.contains("Reply end"));
    assert!(expected.contains(&plan));
    assert!(expected.contains("\\tcombining e\\u{301}"));
    assert!(!expected.contains("record00"));
    assert!(!expected.contains("record01"));
    for index in 2..=MAX_MESSAGES {
        assert!(expected.contains(&format!("record{index:02}")));
    }
    view.scene([640, 560], &history_chrome());
    assert!(view.page_count() > 3);
    while view.previous_page() {}
    let mut reconstructed = String::new();
    loop {
        let scene = view.scene([640, 560], &history_chrome());
        let page = history_page_text(&view);
        assert!(page.chars().count() <= MAX_HISTORY_PAGE_SCALARS);
        reconstructed.push_str(page);
        let body = scene
            .text_sections
            .iter()
            .filter(|section| section.role == TextRole::VoiceTranscript)
            .flat_map(|section| &section.layouts)
            .collect::<Vec<_>>();
        assert_eq!(body.len(), 1);
        assert!(!body[0].truncated);
        assert!(body[0].atlas_glyphs.len() <= MAX_HISTORY_PAGE_SCALARS);
        if !view.next_page() {
            break;
        }
    }
    assert_eq!(reconstructed, expected);
    assert_eq!(view.page_index() + 1, view.page_count());
    assert!(!view.next_page());
    assert_eq!(view.transcript.messages().len(), MAX_MESSAGES);
    assert_eq!(view.transcript.messages().last().unwrap().text, reply);
    assert_eq!(view.transcript.plan(), Some(plan.as_str()));
}

#[test]
fn default_window_opens_a_proposal_on_the_action_and_a_reply_on_the_answer() {
    for ui_language in UiLanguage::ALL {
        let chrome = PanelChromeState {
            ui_language,
            ..history_chrome()
        };
        for (width, height) in [(620, 460), (480, 420), (640, 560)] {
            let mut view = AssistantView::new();
            view.add_message("user", "/draft");
            view.set_plan(Some("suzaku.draft.read {}"));
            view.scene([width, height], &chrome);
            assert!(
                history_page_text(&view).contains("suzaku.draft.read {}"),
                "{ui_language:?} {width}x{height} opened the proposal on a page without its action"
            );
            view.set_plan(None);
            view.add_message("assistant", "Here is the reply.");
            view.scene([width, height], &chrome);
            assert!(
                history_page_text(&view).contains("Here is the reply."),
                "{ui_language:?} {width}x{height} opened a reply on a page without its text"
            );
            view.add_message("assistant", "\n\n  返信です。\n\nSecond paragraph");
            view.scene([width, height], &chrome);
            assert!(history_page_text(&view).contains("返信です。"));
            assert!(
                view.transcript
                    .pages()
                    .text
                    .contains("\n\n  返信です。\n\nSecond paragraph")
            );
        }
    }
}

#[test]
fn new_replies_and_proposals_select_the_page_containing_their_beginning() {
    let mut view = AssistantView::new();
    view.add_message("assistant", &"old history ".repeat(130));
    view.scene([640, 560], &history_chrome());
    while view.next_page() {}
    view.add_message(
        "assistant",
        &format!("Newest reply\n{}", "日本語".repeat(400)),
    );
    let (_, newest, _) = view.transcript.history_text(UiLanguage::English);
    view.scene([640, 560], &history_chrome());
    let pages = view.transcript.pages();
    assert!(pages.starts[view.page_index()] <= newest);
    assert!(
        pages
            .starts
            .get(view.page_index() + 1)
            .is_none_or(|end| newest < *end)
    );
    assert!(pages.text[newest..].starts_with("Assistant\nNewest reply"));
    view.set_plan(Some(&format!(
        "suzaku.draft.replace {}",
        serde_json::json!({"text": "😀".repeat(256)})
    )));
    let (_, _, proposal) = view.transcript.history_text(UiLanguage::English);
    let proposal = proposal.unwrap();
    view.scene([640, 560], &history_chrome());
    let pages = view.transcript.pages();
    assert!(pages.starts[view.page_index()] <= proposal);
    assert!(
        pages
            .starts
            .get(view.page_index() + 1)
            .is_none_or(|end| proposal < *end)
    );
    assert!(pages.text[proposal..].starts_with("Proposed local operation"));
}

#[test]
fn resizing_history_preserves_the_current_character_anchor() {
    let mut view = AssistantView::new();
    view.add_message("assistant", &"中文日本語 한국어\n".repeat(170));
    view.scene([640, 560], &PanelChromeState::default());
    assert!(view.next_page());
    assert!(view.next_page());
    let anchor = view.transcript.pages().starts[view.page_index()];
    view.scene([480, 420], &PanelChromeState::default());
    let pages = view.transcript.pages();
    assert!(pages.starts[view.page_index()] <= anchor);
    assert!(
        pages
            .starts
            .get(view.page_index() + 1)
            .is_none_or(|end| anchor < *end)
    );
}

#[test]
fn history_paging_retires_old_gestures_and_keeps_all_controls_out_of_the_composer() {
    let mut view = prepared();
    view.add_message("assistant", &"多言語long reply\n".repeat(110));
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    let next = point(&view, AssistantUiAction::NextPage);
    assert!(view.press(next, PointerSource::Mouse));
    assert!(view.next_page());
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert_eq!(view.release(next, PointerSource::Mouse), None);
    for target in &view.visible.as_ref().unwrap().targets {
        if matches!(
            target.action,
            AssistantUiAction::PreviousPage | AssistantUiAction::NextPage
        ) {
            let composer = view.composer_rect().unwrap();
            assert!(target.rect[1] + target.rect[3] < composer[1]);
        }
    }
    assert_eq!(view.composer(), "/draft");
    let page = view.page_index();
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    view.append("synthetic-model");
    view.scene([640, 560], &PanelChromeState::default());
    view.presented();
    assert!(
        view.test_action_rect(AssistantUiAction::PreviousPage)
            .is_none()
    );
    assert!(view.test_action_rect(AssistantUiAction::NextPage).is_none());
    view.toggle_model_settings();
    view.scene([640, 560], &PanelChromeState::default());
    assert_eq!(view.page_index(), page);
    assert_eq!(view.composer(), "/draft");
}

#[test]
fn growing_the_window_never_loses_a_readable_history_row_to_quick_actions() {
    for text_scale in [
        DisplayTextScale::Small,
        DisplayTextScale::Medium,
        DisplayTextScale::Large,
    ] {
        let chrome = PanelChromeState {
            text_scale,
            ..Default::default()
        };
        let mut view = AssistantView::new();
        view.add_message("assistant", &"reply 中文 ".repeat(60));
        let mut readable = false;
        for height in (220..620).step_by(4) {
            let scene = view.scene([640, height], &chrome);
            view.presented();
            let shown = scene
                .text_sections
                .iter()
                .any(|section| section.role == TextRole::VoiceTranscript);
            assert!(
                !readable || shown,
                "history disappeared at {height} for {text_scale:?}"
            );
            if shown {
                assert!(
                    view.test_action_rect(AssistantUiAction::PreviousPage)
                        .is_some()
                        || view.test_action_rect(AssistantUiAction::NextPage).is_some()
                );
            }
            readable |= shown;
        }
        assert!(readable);
    }
}

#[test]
fn tiny_history_viewports_keep_paging_text_and_targets_before_other_controls() {
    for size in [[80, 80], [400, 220], [480, 420], [640, 560]] {
        let mut view = AssistantView::new();
        view.append("/draft");
        view.add_message("assistant", &"中文\n日本語\n한국어\n".repeat(120));
        view.set_plan(Some(&format!(
            "suzaku.draft.append {}",
            serde_json::json!({"text": "界".repeat(256)})
        )));
        let scene = view.scene(size, &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
        for target in &view.visible.as_ref().unwrap().targets {
            assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
            assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
            assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
        }
        for section in scene
            .text_sections
            .iter()
            .filter(|section| section.role == TextRole::VoiceTranscript)
        {
            for layout in &section.layouts {
                assert!(layout.atlas_glyphs.len() <= MAX_HISTORY_PAGE_SCALARS);
                if let Some(composer) = view.composer_rect() {
                    assert!(layout.bounds[1] + layout.bounds[3] < composer[1]);
                }
                for glyph in &layout.atlas_glyphs {
                    let clip = glyph.clip_rect.unwrap();
                    assert!(glyph.rect[0] >= clip[0] - 0.001);
                    assert!(glyph.rect[0] + glyph.rect[2] <= clip[0] + clip[2] + 0.001);
                    assert!(glyph.rect[1] + glyph.rect[3] <= clip[1] + clip[3] + 0.001);
                }
            }
        }
    }
}

#[test]
fn storage_status_is_separate_from_model_and_conversation_status_and_redacts_unknown_text() {
    let mut view = AssistantView::new();
    assert_eq!(view.storage_status, STORAGE_NOT_LOADED);
    assert!(!view.storage_busy);
    view.set_model_state(&local_config(), true);
    view.set_status("Assistant reply ready");
    view.add_message("user", "SYNTHETIC_PRIVATE_CONVERSATION");
    view.set_plan(Some("SYNTHETIC_PRIVATE_PROPOSAL"));
    view.toggle_model_settings();
    view.set_storage_state("SYNTHETIC_PRIVATE_PATH_OR_CONFIG_BODY", false);
    let scene = view.scene([640, 560], &history_chrome());
    let visible = scene
        .text_sections
        .iter()
        .flat_map(|section| &section.layouts)
        .flat_map(|layout| &layout.lines)
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(visible.contains(STORAGE_UNAVAILABLE));
    assert!(!visible.contains("SYNTHETIC_PRIVATE"));
    assert!(!visible.contains("This session only"));
    assert_eq!(view.model_status(), MODEL_PENDING);
    assert_eq!(view.status, "Assistant reply ready");
    assert_eq!(
        view.transcript.messages()[0].text,
        "SYNTHETIC_PRIVATE_CONVERSATION"
    );
}

#[test]
fn conversation_home_shows_unconfirmed_storage_and_disables_busy_setting_shortcuts() {
    let mut view = AssistantView::new();
    view.set_model_state(&local_config(), false);
    view.set_status("Proposal ready");
    view.set_storage_state(
        "Assistant settings I/O failed; saved state is unconfirmed",
        false,
    );
    let scene = view.scene([640, 560], &history_chrome());
    let visible = scene
        .text_sections
        .iter()
        .flat_map(|section| &section.layouts)
        .flat_map(|layout| &layout.lines)
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(visible.contains("Assistant settings I/O failed; saved state is unconfirmed"));
    assert!(visible.contains("Proposal ready"));
    assert_eq!(view.model_status(), MODEL_READY);
    view.set_storage_state("Saving assistant settings", true);
    let scene = view.scene([640, 560], &history_chrome());
    view.presented();
    assert!(
        scene
            .text_sections
            .iter()
            .flat_map(|section| &section.layouts)
            .flat_map(|layout| &layout.lines)
            .any(|line| line == "Saving assistant settings")
    );
    assert!(
        view.test_action_rect(AssistantUiAction::UseInputConnection)
            .is_none()
    );
    assert!(
        view.test_action_rect(AssistantUiAction::ToggleModelEnabled)
            .is_none()
    );
    assert!(
        view.test_action_rect(AssistantUiAction::ToggleModelSettings)
            .is_some()
    );
    assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
}

#[test]
fn clearing_saved_settings_needs_two_fresh_presented_clicks() {
    let mut view = AssistantView::new();
    view.toggle_model_settings();
    view.scene([640, 560], &history_chrome());
    view.presented();
    let at = point(&view, AssistantUiAction::ClearModelSettings);
    assert!(view.press(at, PointerSource::Mouse));
    let intent = view.release(at, PointerSource::Mouse).unwrap();
    assert_eq!(view.confirm_action(intent), None);
    assert!(view.clear_confirmation);
    assert!(!view.press(at, PointerSource::Mouse));
    let scene = view.scene([640, 560], &history_chrome());
    view.presented();
    assert!(
        scene
            .text_sections
            .iter()
            .flat_map(|section| &section.layouts)
            .flat_map(|layout| &layout.lines)
            .any(|line| line == "Clear assistant configuration?")
    );
    let at = point(&view, AssistantUiAction::ClearModelSettings);
    assert!(view.press(at, PointerSource::Touch(DeviceId::dummy(), 11)));
    let intent = view
        .release(at, PointerSource::Touch(DeviceId::dummy(), 11))
        .unwrap();
    assert_eq!(
        view.confirm_action(intent),
        Some(AssistantUiAction::ClearModelSettings)
    );
    assert!(!view.clear_confirmation);
}

#[test]
fn other_actions_and_configuration_changes_cancel_clear_confirmation() {
    let mut view = AssistantView::new();
    view.set_model_state(
        &AssistantConfig {
            enabled: false,
            ..local_config()
        },
        false,
    );
    view.toggle_model_settings();
    // The toggle requires an applied connection matching the form.
    view.focus_model_field(ModelField::Model);
    for action in [
        AssistantUiAction::ReloadModelSettings,
        AssistantUiAction::ToggleModelEnabled,
        AssistantUiAction::FocusModelField(ModelField::Model),
        AssistantUiAction::Prepare,
        AssistantUiAction::NextPage,
        AssistantUiAction::Close,
    ] {
        assert_eq!(
            view.confirm_action(AssistantUiAction::ClearModelSettings),
            None
        );
        assert!(view.clear_confirmation);
        assert_eq!(view.confirm_action(action), Some(action));
        assert!(!view.clear_confirmation);
    }
    assert_eq!(
        view.confirm_action(AssistantUiAction::ClearModelSettings),
        None
    );
    view.set_model_state(&local_config(), false);
    assert!(!view.clear_confirmation);
    assert_eq!(
        view.confirm_action(AssistantUiAction::ClearModelSettings),
        None
    );
    view.set_storage_state("Assistant settings saved", false);
    assert!(!view.clear_confirmation);
    assert_eq!(
        view.confirm_action(AssistantUiAction::ClearModelSettings),
        None
    );
    view.focus_model_field(ModelField::Model);
    assert!(!view.clear_confirmation);
    assert_eq!(
        view.confirm_action(AssistantUiAction::ClearModelSettings),
        None
    );
    view.append("-draft");
    assert!(!view.clear_confirmation);
}

#[test]
fn short_completion_review_fits_one_page_and_shows_only_confirmed_mode_transitions() {
    let mut chrome = history_chrome();
    chrome.ui_language = UiLanguage::English;
    let mut control = super::super::assistant::AssistantControl::default();
    control.enabled = true;
    control.prepare("/completion deep").unwrap();
    let mut view = AssistantView::new();
    view.add_message("user", "/completion deep");
    view.set_plan(control.plan_preview().as_deref());
    view.set_status("Proposal ready");
    for ready in [false, true, false] {
        let review = control.settings_review(&chrome, ready).unwrap();
        view.set_settings_review(Some(review));
        let scene = view.scene([640, 560], &chrome);
        view.presented();
        let shown = scene
            .text_sections
            .iter()
            .flat_map(|s| &s.layouts)
            .flat_map(|l| &l.lines)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(
            shown.contains("Standard completion → Deep completion"),
            ready
        );
        assert_eq!(
            view.test_action_rect(AssistantUiAction::ConfirmSettings(review))
                .is_some(),
            ready
        );
        assert_eq!(view.page_count(), 1);
        assert!(!shown.contains("1 / 1"));
        assert!(shown.contains("/completion deep"));
        assert!(shown.contains("suzaku.completion.set"));
    }
}

#[test]
fn history_uses_natural_advances_and_keeps_whitespace_and_page_anchors() {
    use suzaku_map::ime::gpu::with_font_metrics;
    let mut view = AssistantView::new();
    let sample = "ii  W 字";
    view.add_message(
        "assistant",
        &format!("{sample}\n{}", "日本 語 abc".repeat(120)),
    );
    let chrome = history_chrome();
    let render = |view: &mut AssistantView, width: f32| {
        with_font_metrics(
            std::sync::Arc::new([('i', width), ('W', 14.0)].into()),
            || view.scene([640, 560], &chrome),
        )
    };
    let scene = render(&mut view, 1.6);
    let starts = view.transcript.pages().starts.clone();
    let body = &scene
        .text_sections
        .iter()
        .find(|s| s.role == TextRole::VoiceTranscript)
        .unwrap()
        .layouts[0];
    assert!(body.lines.iter().any(|row| row == sample));
    let pair = body
        .atlas_glyphs
        .windows(2)
        .find(|w| w[0].ch == 'i' && w[1].ch == 'i')
        .unwrap();
    assert!(pair[1].rect[0] - pair[0].rect[0] < 6.0);
    let wide = render(&mut view, 14.0);
    assert_eq!(view.transcript.pages().starts, starts);
    let body = &wide
        .text_sections
        .iter()
        .find(|s| s.role == TextRole::VoiceTranscript)
        .unwrap()
        .layouts[0];
    for glyph in &body.atlas_glyphs {
        assert!(glyph.rect[0] + glyph.rect[2] <= body.bounds[0] + body.bounds[2] + 0.001);
    }
    let text = "a日b  文\n\nx";
    assert_eq!(
        history_rows(text, 2).collect::<Vec<_>>(),
        ["a", "日", "b ", " ", "文\n", "\n", "x"]
    );
}

#[test]
fn settings_receipts_only_describe_the_applied_recipient() {
    let mut view = AssistantView::new();
    let mut config = AssistantConfig {
        enabled: false,
        ..local_config()
    };
    view.set_model_state(&config, false);
    view.set_storage_state("Assistant settings loaded", false);
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    let status = |v: &AssistantView| v.form_status(v.model_connection_draft().ok().as_ref());
    assert_eq!(status(&view), "Assistant settings loaded");
    assert!(view.can_toggle_model());
    assert!(view.append("-new"));
    assert_eq!(status(&view), UNAPPLIED);
    assert_eq!(
        view.confirm_action(AssistantUiAction::ToggleModelEnabled),
        None
    );
    let scene = view.scene([640, 560], &history_chrome());
    view.presented();
    let toggle = AssistantUiAction::ToggleModelEnabled;
    assert!(view.test_action_rect(toggle).is_none());
    assert!(
        view.test_action_rect(AssistantUiAction::ApplyModelSettings)
            .is_some()
    );
    assert!(
        scene
            .text_sections
            .iter()
            .flat_map(|s| &s.layouts)
            .any(|layout| layout.lines == [UNAPPLIED])
    );
    config.enabled = true;
    view.set_model_state(&config, false);
    assert_eq!(
        view.confirm_action(toggle),
        Some(toggle),
        "disable remains available"
    );
    view.cycle_model_scope();
    assert_eq!(status(&view), CHECK_CONNECTION);
    assert!(!view.can_prepare());
    view.cycle_model_scope();
    config.connection = Some(view.model_connection_draft().unwrap());
    view.set_model_state(&config, false);
    view.set_storage_state("Saving assistant settings", true);
    assert_eq!(status(&view), "Saving assistant settings");
    view.set_storage_state("Assistant settings saved", false);
    assert_eq!(status(&view), "Assistant settings saved");
    assert!(view.set_preedit("拼", None));
    assert_eq!(status(&view), UNAPPLIED);
    view.clear_preedit();
    while view.backspace() {}
    assert_eq!(status(&view), "Select an explicit assistant model");
    let failure = "Assistant settings I/O failed; saved state is unconfirmed";
    view.set_storage_state(failure, false);
    assert_eq!(status(&view), failure, "an edit cannot mask a failed save");
}

#[test]
fn settings_in_flight_keep_chat_editable_and_local_commands_available_without_replay() {
    let mut view = AssistantView::new();
    view.set_model_state(&local_config(), false);
    view.append("keep this message");
    let send = AssistantUiAction::Prepare;
    for busy in [
        "Loading assistant settings",
        "Saving assistant settings",
        "Clearing assistant settings",
    ] {
        view.set_storage_state(busy, true);
        view.scene([640, 560], &history_chrome());
        view.presented();
        assert!(view.test_action_rect(send).is_none());
        assert_eq!(view.confirm_action(send), None);
        assert!(view.append("!"));
        assert!(view.backspace());
        let quick = AssistantUiAction::Quick("/draft");
        assert_eq!(view.confirm_action(quick), Some(quick));
        view.set_storage_state("Assistant settings loaded", false);
        assert_eq!(view.composer(), "keep this message");
        assert!(view.transcript.messages().is_empty());
        assert_eq!(view.confirm_action(send), Some(send));
    }
    view.clear_composer_if_matches("keep this message");
    view.append("/draft");
    view.set_storage_state("Loading assistant settings", true);
    assert_eq!(view.confirm_action(send), Some(send));
}

#[test]
fn narrow_assistant_preserves_complete_receipts_and_request_outcomes() {
    for ui_language in UiLanguage::ALL
        .into_iter()
        .filter(|l| *l != UiLanguage::System)
    {
        for text_scale in [
            DisplayTextScale::Small,
            DisplayTextScale::Medium,
            DisplayTextScale::Large,
        ] {
            let chrome = PanelChromeState {
                ui_language,
                text_scale,
                ..Default::default()
            };
            let mut view = AssistantView::new();
            view.set_model_state(&local_config(), false);
            view.add_message("user", "keep the draft");
            let failure = "Assistant settings I/O failed; saved state is unconfirmed";
            view.set_storage_state(failure, false);
            for outcome in [
                "Assistant request timed out; execution or billing is unknown",
                "Assistant request cancelled; execution or billing is unknown",
            ] {
                view.set_status(outcome);
                let scene = view.scene([400, 460], &chrome);
                view.presented();
                let composer = view.composer_rect().unwrap();
                let compact = |s: &str| s.split_whitespace().collect::<String>();
                for key in [failure, outcome] {
                    let layout = scene
                        .text_sections
                        .iter()
                        .filter(|s| s.role == TextRole::HeaderStatus)
                        .flat_map(|s| &s.layouts)
                        .find(|l| {
                            !l.truncated
                                && compact(&l.lines.concat()) == compact(ui_language.tr(key))
                        })
                        .unwrap_or_else(|| {
                            panic!("{key} clipped for {ui_language:?} {text_scale:?}")
                        });
                    let [_, y, _, height] = layout.bounds;
                    assert!(y + height <= composer[1] || y >= composer[1] + composer[3]);
                }
            }
        }
    }
}

#[test]
fn storage_busy_blocks_setting_controls_and_editor_mutations_but_preserves_close_and_chat() {
    let mut view = AssistantView::new();
    view.append("retained chat");
    view.set_model_state(&local_config(), false);
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    let draft = view.model_draft.model.clone();
    view.set_storage_state("Saving assistant settings", true);
    view.scene([640, 560], &history_chrome());
    view.presented();
    for target in &view.visible.as_ref().unwrap().targets {
        assert!(!settings_mutation(target.action));
    }
    for action in [
        AssistantUiAction::UseInputConnection,
        AssistantUiAction::ToggleModelEnabled,
        AssistantUiAction::ToggleCloudConsent,
        AssistantUiAction::CycleModelScope,
        AssistantUiAction::CycleModelProtocol,
        AssistantUiAction::FocusModelField(ModelField::Endpoint),
        AssistantUiAction::ApplyModelSettings,
        AssistantUiAction::ReloadModelSettings,
        AssistantUiAction::ClearModelSettings,
    ] {
        assert_eq!(view.confirm_action(action), None);
    }
    assert!(!view.append("not saved"));
    assert!(!view.backspace());
    view.cycle_model_scope();
    view.cycle_model_protocol();
    assert_eq!(view.model_draft.scope, ModelScope::Local);
    assert_eq!(view.model_draft.protocol, ModelProtocol::Ollama);
    assert_eq!(view.model_draft.model, draft);
    assert_eq!(
        view.confirm_action(AssistantUiAction::Close),
        Some(AssistantUiAction::Close)
    );
    assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
    view.toggle_model_settings();
    assert!(view.append(" still editable"));
    assert_eq!(view.composer(), "retained chat still editable");
}

#[test]
fn storage_settings_remain_closable_and_nonoverlapping_in_all_languages_and_short_windows() {
    for language in UiLanguage::ALL {
        for size in [[80, 80], [400, 220], [480, 420], [640, 560]] {
            for status in [
                STORAGE_NOT_LOADED,
                "Invalid saved assistant settings; clear or repair the file",
                "Assistant settings clear unconfirmed; check before restarting",
            ] {
                let mut view = AssistantView::new();
                view.toggle_model_settings();
                view.set_storage_state(status, false);
                view.scene(
                    size,
                    &PanelChromeState {
                        ui_language: language,
                        text_scale: DisplayTextScale::Large,
                        ..Default::default()
                    },
                );
                view.presented();
                let targets = &view.visible.as_ref().unwrap().targets;
                assert!(
                    targets
                        .iter()
                        .any(|target| target.action == AssistantUiAction::Close)
                );
                for (index, target) in targets.iter().enumerate() {
                    assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
                    assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
                    assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
                    for other in &targets[index + 1..] {
                        assert!(
                            target.rect[0] + target.rect[2] <= other.rect[0] + 0.001
                                || other.rect[0] + other.rect[2] <= target.rect[0] + 0.001
                                || target.rect[1] + target.rect[3] <= other.rect[1] + 0.001
                                || other.rect[1] + other.rect[3] <= target.rect[1] + 0.001,
                            "setting targets must not overlap"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn settings_fields_and_targets_remain_within_short_and_multilingual_viewports() {
    for language in UiLanguage::ALL.into_iter().skip(1) {
        for size in [[80, 80], [400, 220], [480, 420], [640, 560], [960, 800]] {
            let mut view = AssistantView::new();
            view.toggle_model_settings();
            view.focus_model_field(ModelField::Endpoint);
            let chrome = PanelChromeState {
                ui_language: language,
                text_scale: DisplayTextScale::Large,
                ..Default::default()
            };
            let scene = view.scene(size, &chrome);
            view.presented();
            assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
            for target in &view.visible.as_ref().unwrap().targets {
                assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
                assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
                assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
            }
            for glyph in scene.atlas_glyphs {
                let clip = glyph.clip_rect.unwrap();
                assert!(clip.iter().all(|value| value.is_finite()));
                assert!(clip[0] >= 0.0 && clip[1] >= 0.0);
                assert!(clip[0] + clip[2] <= size[0] as f32 + 0.001);
                assert!(clip[1] + clip[3] <= size[1] as f32 + 0.001);
            }
        }
    }
}

#[test]
fn every_assistant_owned_label_has_seven_translations() {
    let catalog = include_str!("../../../ui/catalog.tsv");
    for key in [
        TITLE,
        MODEL_UNCONFIGURED,
        MODEL_DISABLED,
        MODEL_READY,
        MODEL_CONSENT,
        MODEL_PENDING,
        BOUNDARY,
        READY,
        UNAPPLIED,
        TAB_EDIT,
        RESUME,
        RETURN_PANEL,
        DISCARD_CHAT,
        FIELD_KEYS,
        CHECK_CONNECTION,
        "Assistant input",
        "Model settings",
        "Back to conversation",
        "Use input connection",
        "Disable assistant model",
        "Enable assistant model",
        "Reload saved settings",
        "Clear saved settings",
        "Clear assistant configuration?",
        "Scope: Local",
        "Scope: Cloud",
        "Protocol: Auto",
        "Protocol: Ollama",
        "Protocol: OpenAI compatible",
        "Protocol: Chat completions",
        "Protocol: Chat completions low",
        "Endpoint URL",
        "Model name",
        "Credential reference (env or keyring:name)",
        "Revoke assistant cloud consent",
        "Allow assistant cloud requests",
        "Enlarge this window to edit model settings",
        "Apply and save settings",
        "Send",
        "Previous page",
        "Next page",
        "Page {}",
        "Prepare proposal",
        "Close assistant",
        "Try /completion or /completion deep",
        "Show completion mode",
        "Edit",
        "Candidates",
        "Previous candidate page",
        "Next candidate page",
        "Switch input language",
        "Finish translation before switching input",
        "Open translation tool",
        "Switch input to {}",
        "Open translator for {}",
        "Input language already selected",
        "Switching input language",
        "Input language switched",
        "Review the draft in the panel, then choose Translate",
        "Finish the active task and reopen the translator",
        "Use standard completion",
        "Use deep completion",
        "Waiting for input settings",
        "Saving completion mode",
        "Standard completion",
        "Deep completion",
        "Review in Assistant",
        "Proposed local operation",
        "You",
        "Assistant",
        "Authorize once",
        "Cancel assistant action",
        "Proposal ready",
        "Unsupported local command",
        "Return to a public target field",
        "Native operation pending",
        "Operation confirmed",
        "Operation unconfirmed; prepare again",
        "Proposal cancelled",
        "Native target changed",
        "Native assistant unavailable on this platform",
        "Read draft",
        "Read seed",
        "List candidates",
        "Next candidate",
        "Previous candidate",
        "Select candidate",
        "Adopt candidate",
        "Adopt highlighted candidate",
        "Undo adoption",
        "No active draft",
        "Undo choice",
        "Delete last character",
        "Candidate unavailable",
        "Highlight a candidate first",
        "List",
        "Count",
        "Original input",
        "Append text",
        "Replace draft",
        "Clear draft",
        "Backspace",
        "Continue input",
        "Read language",
        "Read revision",
        "Count candidates",
        "Read selected candidate index",
        "Read composition mode",
        "Read candidate kind",
        "Read candidate source",
        "Read candidate ranking weight",
    ]
    .into_iter()
    .chain(STORAGE_STATUSES)
    {
        let rows = catalog
            .lines()
            .filter(|row| row.split('\t').next() == Some(key))
            .collect::<Vec<_>>();
        assert_eq!(
            rows.len(),
            1,
            "missing or duplicate assistant resource: {key}"
        );
        let fields = rows[0].split('\t').collect::<Vec<_>>();
        assert_eq!(
            fields.len(),
            8,
            "assistant resource needs seven translations: {key}"
        );
        for (index, language) in UiLanguage::ALL.into_iter().skip(2).enumerate() {
            assert!(!fields[index + 1].trim().is_empty());
            assert_eq!(
                language.tr(key),
                fields[index + 1],
                "assistant lookup failed: {} / {key}",
                language.id()
            );
        }
    }
    let mut view = AssistantView::new();
    view.add_message("user", "Model not connected");
    assert_eq!(
        view.transcript.messages()[0].text,
        "Model not connected",
        "user text must never be localized"
    );
}
