//! Real panel/settings window controls, driven only inside the opt-in Xvfb fixture.
use super::app_state::PersistedDisplaySettings;
use super::*;
use suzaku_map::ime::settings::ImeSettings;
use winit::dpi::PhysicalSize;
use winit::platform::x11::EventLoopBuilderExtX11;

#[path = "settings_handoff_native_test.rs"]
mod handoff;
use handoff::SettingsHandoffProbe;

#[test]
#[ignore = "requires isolated Xvfb and SUZAKU_PANEL_NATIVE_QA=1"]
fn native_tone_controls_follow_acknowledgements_and_reload() {
    assert_eq!(std::env::var("SUZAKU_PANEL_NATIVE_QA").as_deref(), Ok("1"));
    let config = std::env::var_os("XDG_CONFIG_HOME").expect("isolated config");
    assert!(std::path::Path::new(&config).starts_with(std::env::temp_dir()));
    assert!(std::env::var("DISPLAY").unwrap().split('.').next().unwrap() != ":0");
    super::appearance::tests::assert_portal_round_trip();
    let mut builder = EventLoop::<PanelUserEvent>::with_user_event();
    builder.with_x11().with_any_thread(true);
    let event_loop = builder.build().unwrap();
    let mut probe = SettingsProbe {
        proxy: event_loop.create_proxy(),
        completed: false,
        app: None,
        layout_step: 0,
        layout_expected: None,
        layout_changed: Instant::now(),
        handoff: None,
    };
    event_loop.run_app(&mut probe).unwrap();
    assert!(probe.completed);
}

struct SettingsProbe {
    proxy: EventLoopProxy<PanelUserEvent>,
    completed: bool,
    app: Option<PanelApp>,
    layout_step: usize,
    layout_expected: Option<PhysicalSize<u32>>,
    layout_changed: Instant,
    handoff: Option<SettingsHandoffProbe>,
}

fn assert_ui_language_preferences(app: &mut PanelApp, event_loop: &ActiveEventLoop) {
    use suzaku_map::ui::UiLanguage;
    let original = app.panel.as_ref().unwrap().chrome.ui_language;
    let draft = app.panel.as_ref().unwrap().chrome.seed_text.clone();
    let translation = app.panel.as_ref().unwrap().chrome.translation.clone();
    for language in UiLanguage::ALL.into_iter().chain([original]) {
        let settings = app.settings.as_mut().unwrap();
        settings.chrome.settings_search_query = "Interface".into();
        settings.chrome.settings_scroll_offset = 0.0;
        settings.last_interaction_action = None;
        let kind = InteractionKind::SetUiLanguage(language);
        crate::native_sync::present_test_frame(settings);
        let scene = settings.last_scene.as_ref().unwrap().clone();
        let rect = scene
            .interactive_targets
            .iter()
            .find(|t| t.kind == kind)
            .unwrap()
            .rect;
        let point = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
        assert_eq!(scene.hit_interaction(point.0, point.1), Some(kind));
        settings.cursor_position = Some(point);
        settings.last_scene = Some(scene);
        settings.begin_primary_press(false);
        settings.complete_primary_release(false);
        assert_eq!(settings.chrome.ui_language, language);
        let id = settings.window.id();
        app.window_event(event_loop, id, WindowEvent::RedrawRequested);
        assert_eq!(
            app.settings
                .as_ref()
                .unwrap()
                .font_atlas
                .uses_japanese_face(),
            language.resolved() == UiLanguage::Japanese,
            "settings font must follow {language:?}"
        );
        let panel = app.panel.as_ref().unwrap();
        assert_eq!(panel.chrome.ui_language, language);
        assert_eq!(panel.chrome.seed_text, draft);
        assert_eq!(panel.chrome.translation, translation);
        assert_eq!(load_display_settings().unwrap().ui_language, language);
        assert!(app.ime_settings_sync.next_patch(&panel.chrome).is_none());
    }
    println!(
        "PASS: eight UI languages switch live, persist, synchronize windows and leave draft, translation and model settings unchanged"
    );
}

fn assert_completion_preferences(
    app: &mut PanelApp,
    event_loop: &ActiveEventLoop,
    native: &mut ImeSettings,
) {
    use suzaku_map::prediction::PredictionOutput::{
        CompleteDraftReplacement as Standard, SentenceContinuation as Deep,
    };
    let panel = app.panel.as_ref().unwrap();
    let snapshot = panel.engine.snapshot();
    let translation = panel.chrome.translation.clone();
    let persisted = load_display_settings().unwrap();
    let initial = native.clone();
    assert_eq!(initial.completion_mode, Standard);
    for (mode, succeeds) in [(Deep, true), (Standard, false), (Standard, true)] {
        let settings = app.settings.as_mut().unwrap();
        settings.chrome.settings_search_query = "Completion".into();
        settings.chrome.settings_scroll_offset = 0.0;
        settings.last_interaction_action = None;
        settings.last_scene = None;
        crate::native_sync::present_test_frame(settings);
        let target = InteractionKind::SetCompletionMode(mode);
        let scene = settings.last_scene.as_ref().unwrap();
        let rect = scene
            .interactive_targets
            .iter()
            .find(|item| item.kind == target)
            .expect("the completion mode choice must be visible")
            .rect;
        let point = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
        assert_eq!(scene.hit_interaction(point.0, point.1), Some(target));
        settings.cursor_position = Some(point);
        settings.begin_primary_press(false);
        settings.complete_primary_release(false);
        let id = settings.window.id();
        app.window_event(event_loop, id, WindowEvent::RedrawRequested);
        for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
            assert_eq!(state.chrome.completion_mode, mode);
            assert!(state.chrome.completion_pending);
        }
        let panel = app.panel.as_ref().unwrap();
        let confirmed = native.completion_mode;
        assert_eq!(panel.confirmed_completion_mode, confirmed);
        assert_eq!(panel.engine.snapshot(), snapshot);
        let patch = app.ime_settings_sync.next_patch(&panel.chrome).unwrap();
        assert_eq!(
            patch.to_json(),
            serde_json::json!({"llm_completion_mode": mode.mode_id()})
        );
        if succeeds {
            patch.apply(native).unwrap();
        }
        // Even polling the exact saved state must not acknowledge our write.
        app.user_event(
            event_loop,
            PanelUserEvent::InputMethodSettingsChanged(native.clone()),
        );
        let panel = app.panel.as_ref().unwrap();
        assert_eq!(panel.confirmed_completion_mode, confirmed);
        assert!(panel.chrome.completion_pending);
        app.user_event(
            event_loop,
            PanelUserEvent::PanelImeSettingsFinished {
                settings: succeeds.then(|| native.clone()),
                acknowledged: succeeds,
            },
        );
        for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
            assert_eq!(state.chrome.completion_mode, native.completion_mode);
            assert!(!state.chrome.completion_pending);
            assert_eq!(state.chrome.llm_enabled, initial.llm_enabled);
            assert_eq!(state.chrome.translation, translation);
        }
        let panel = app.panel.as_ref().unwrap();
        assert_eq!(panel.confirmed_completion_mode, native.completion_mode);
        assert_eq!(panel.engine.snapshot(), snapshot);
        assert!(app.ime_settings_sync.is_idle(&panel.chrome));
        assert_eq!(load_display_settings().unwrap(), persisted);
    }
    assert_eq!(*native, initial);
    println!(
        "PASS: completion mode waits for host acknowledgement, rolls back on failure and preserves the current input and service settings"
    );
}

fn assert_shortcut_preferences(
    app: &mut PanelApp,
    event_loop: &ActiveEventLoop,
    native: &mut ImeSettings,
) {
    use suzaku_map::ime::shortcuts::ShortcutProfile;
    let draft = app.panel.as_ref().unwrap().chrome.seed_text.clone();
    let translation = app.panel.as_ref().unwrap().chrome.translation.clone();
    for (profile, succeeds) in [
        (ShortcutProfile::HomeRow, true),
        (ShortcutProfile::Standard, false),
        (ShortcutProfile::Standard, true),
    ] {
        let settings = app.settings.as_mut().unwrap();
        settings.chrome.settings_search_query = "Key layout".into();
        settings.chrome.settings_scroll_offset = 0.0;
        let target = InteractionKind::SetShortcutProfile(profile);
        let scene = settings.current_scene();
        let rect = scene
            .interactive_targets
            .iter()
            .find(|item| item.kind == target)
            .unwrap()
            .rect;
        settings.cursor_position = Some((rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0));
        settings.last_scene = Some(scene);
        settings.chrome.settings_keyboard_focus = Some(target);
        settings.chrome.settings_search_focused = false;
        let generation = settings.chrome.shortcut_edit_generation;
        settings.handle_settings_key(
            &winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter),
            None,
            true,
        );
        assert_eq!(settings.chrome.shortcut_edit_generation, generation);
        settings.handle_settings_key(
            &winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter),
            None,
            false,
        );
        assert_eq!(settings.chrome.shortcut_profile, profile);
        let id = settings.window.id();
        app.window_event(event_loop, id, WindowEvent::RedrawRequested);
        let patch = app
            .ime_settings_sync
            .next_patch(&app.panel.as_ref().unwrap().chrome)
            .unwrap();
        assert_eq!(
            patch.to_json(),
            serde_json::json!({"shortcut_profile": profile.id()})
        );
        if succeeds {
            patch.apply(native).unwrap();
        }
        app.user_event(
            event_loop,
            PanelUserEvent::PanelImeSettingsFinished {
                settings: Some(native.clone()),
                acknowledged: succeeds,
            },
        );
        for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
            assert_eq!(state.chrome.shortcut_profile, native.shortcut_profile);
            assert_eq!(state.chrome.seed_text, draft);
            assert_eq!(state.chrome.translation, translation);
        }
        assert!(
            app.ime_settings_sync
                .next_patch(&app.panel.as_ref().unwrap().chrome)
                .is_none()
        );
    }
    println!(
        "PASS: keyboard profile confirmation synchronizes both windows, ignores key repeats, acknowledges success and rolls back failure without touching drafts or translations"
    );
}

fn assert_settings_keyboard(settings: &mut PanelState) {
    use suzaku_map::ime::gpu::SettingsCategory;
    use suzaku_map::ui::UiLanguage;
    use winit::{
        event::Ime,
        keyboard::{Key, ModifiersState, NamedKey},
    };
    let original = settings.chrome.clone();
    let original_size = settings.size;
    let original_focus = settings.is_focused;
    settings.set_window_focus(true);
    let _ = settings
        .window
        .request_inner_size(PhysicalSize::new(400, 270));
    let actual = settings.window.inner_size();
    assert_eq!(actual, PhysicalSize::new(400, 270));
    settings.resize(actual.width, actual.height);
    for ui_language in UiLanguage::ALL {
        settings.chrome = original.clone();
        settings.chrome.ui_language = ui_language;
        settings.chrome.settings_category = SettingsCategory::Appearance;
        settings.chrome.settings_search_query.clear();
        settings.chrome.settings_search_focused = false;
        settings.chrome.settings_keyboard_focus = None;
        settings.chrome.settings_scroll_offset = 0.0;
        let preferences = PersistedDisplaySettings::from(&settings.chrome);
        let targets = settings.current_scene().settings_focus_targets;
        let cursor = settings.cursor_position;
        for target in &targets {
            settings.handle_settings_key(&Key::Named(NamedKey::Tab), None, false);
            assert_eq!(settings.chrome.settings_keyboard_focus, Some(target.kind));
            assert_eq!(
                PersistedDisplaySettings::from(&settings.chrome),
                preferences
            );
            let scene = settings.current_scene();
            let visible = scene
                .interactive_targets
                .iter()
                .find(|item| item.kind == target.kind)
                .expect("focused control is scrolled into view");
            assert!(visible.rect[2] > 0.0 && visible.rect[3] > 0.0);
        }
        assert_eq!(
            settings.cursor_position, cursor,
            "keyboard navigation must not move the pointer"
        );
        assert!(settings.chrome.settings_scroll_offset > 0.0);
        settings.handle_settings_key(&Key::Named(NamedKey::Tab), None, false);
        assert_eq!(
            settings.chrome.settings_keyboard_focus,
            Some(targets[0].kind)
        );
        settings.modifiers = ModifiersState::SHIFT;
        settings.handle_settings_key(&Key::Named(NamedKey::Tab), None, false);
        assert_eq!(
            settings.chrome.settings_keyboard_focus,
            Some(targets.last().unwrap().kind)
        );
        settings.modifiers = ModifiersState::empty();
        settings.handle_settings_key(&Key::Named(NamedKey::Tab), None, false);
        settings.handle_settings_key(&Key::Named(NamedKey::ArrowRight), None, false);
        assert_eq!(
            settings.chrome.settings_category,
            SettingsCategory::Appearance
        );
        settings.handle_settings_key(&Key::Named(NamedKey::Enter), None, true);
        assert_eq!(
            settings.chrome.settings_category,
            SettingsCategory::Appearance
        );
        settings.handle_settings_key(&Key::Named(NamedKey::Enter), None, false);
        assert_eq!(settings.chrome.settings_category, SettingsCategory::Input);
        settings.handle_settings_key(&Key::Named(NamedKey::Space), Some(" "), false);
        assert!(settings.chrome.settings_search_query.is_empty());

        settings.modifiers = ModifiersState::CONTROL;
        settings.handle_settings_key(&Key::Character("f".into()), Some("f"), false);
        settings.modifiers = ModifiersState::empty();
        assert!(settings.chrome.settings_search_focused);
        settings.handle_settings_key(&Key::Character("Font".into()), Some("Font"), false);
        settings.handle_settings_key(&Key::Named(NamedKey::Space), Some(" "), false);
        assert_eq!(settings.chrome.settings_search_query, "Font ");
        settings.handle_settings_key(&Key::Named(NamedKey::Enter), Some("\r"), false);
        assert_eq!(
            PersistedDisplaySettings::from(&settings.chrome),
            preferences
        );
        settings.handle_settings_key(&Key::Named(NamedKey::Backspace), None, true);
        assert_eq!(settings.chrome.settings_search_query, "Font");
        settings.sync_text_input_state();
        settings.handle_ime_event(Ime::Preedit("拼".into(), None));
        assert!(settings.text_input.composing());
        let focus = settings.chrome.settings_keyboard_focus;
        settings.handle_settings_key(&Key::Named(NamedKey::Tab), None, false);
        assert_eq!(settings.chrome.settings_keyboard_focus, focus);
        settings.handle_ime_event(Ime::Preedit(String::new(), None));
        settings.handle_settings_key(&Key::Named(NamedKey::Tab), None, false);
        assert_eq!(
            settings.chrome.settings_keyboard_focus,
            Some(InteractionKind::SettingsSearchClear)
        );
        settings.handle_settings_key(&Key::Named(NamedKey::Space), Some(" "), false);
        assert!(settings.chrome.settings_search_query.is_empty());
        assert!(settings.chrome.settings_search_focused);
        settings.chrome.settings_keyboard_focus =
            Some(InteractionKind::SetTextScale(DisplayTextScale::Large));
        settings.chrome.settings_search_focused = false;
        settings.chrome.settings_search_query = "no-such-setting".into();
        settings.handle_settings_key(&Key::Named(NamedKey::Enter), None, false);
        assert_eq!(
            PersistedDisplaySettings::from(&settings.chrome),
            preferences,
            "filtered-out controls cannot activate"
        );
    }
    settings.chrome = original;
    settings.set_window_focus(original_focus);
    let _ = settings.window.request_inner_size(original_size);
    let actual = settings.window.inner_size();
    assert_eq!(actual, original_size);
    settings.resize(actual.width, actual.height);
    settings.last_scene = None;
    println!(
        "PASS: keyboard focus wraps, scrolls across eight languages, never edits while navigating, owns search/IME text and rejects stale or repeated activation"
    );
}

fn assert_custom_shortcut_controls(
    app: &mut PanelApp,
    event_loop: &ActiveEventLoop,
    native: &mut ImeSettings,
) {
    use suzaku_map::ime::shortcuts::{ShortcutAction, ShortcutBindings};
    use winit::keyboard::{Key, ModifiersState};

    fn click(settings: &mut PanelState, kind: InteractionKind, search: &str) {
        settings.chrome.settings_search_query = search.into();
        settings.chrome.settings_scroll_offset = 0.0;
        settings.last_scene = None;
        crate::native_sync::present_test_frame(settings);
        let scene = settings.last_scene.as_ref().unwrap();
        let rect = scene
            .interactive_targets
            .iter()
            .find(|target| target.kind == kind)
            .expect("custom shortcut control is visible")
            .rect;
        settings.cursor_position = Some((rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0));
        settings.begin_primary_press(false);
        settings.complete_primary_release(false);
    }

    fn acknowledge(app: &mut PanelApp, event_loop: &ActiveEventLoop, native: &mut ImeSettings) {
        let id = app.settings.as_ref().unwrap().window.id();
        app.window_event(event_loop, id, WindowEvent::RedrawRequested);
        let patch = app
            .ime_settings_sync
            .next_patch(&app.panel.as_ref().unwrap().chrome)
            .expect("confirmed UI edit requests a native settings patch");
        patch.apply(native).unwrap();
        app.user_event(
            event_loop,
            PanelUserEvent::PanelImeSettingsFinished {
                settings: Some(native.clone()),
                acknowledged: true,
            },
        );
        for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
            assert_eq!(state.chrome.shortcut_bindings, native.shortcut_bindings);
            assert_eq!(state.chrome.shortcut_profile, native.shortcut_profile);
        }
    }

    let draft = app.panel.as_ref().unwrap().chrome.seed_text.clone();
    let original_focus = app.settings.as_ref().unwrap().is_focused;
    app.settings.as_mut().unwrap().set_window_focus(true);
    for (action, key) in ShortcutAction::ALL
        .into_iter()
        .zip(['k', 'j', 'h', 'l', 'a', 'g'])
    {
        let settings = app.settings.as_mut().unwrap();
        click(
            settings,
            InteractionKind::RecordShortcut(action),
            action.label(),
        );
        assert_eq!(settings.chrome.shortcut_recording, Some(action));
        let generation = settings.chrome.shortcut_edit_generation;
        // A redraw/mirror before accepting a key must retain this window's recording,
        // while the main panel must never inherit the temporary state.
        let id = settings.window.id();
        app.window_event(event_loop, id, WindowEvent::RedrawRequested);
        assert_eq!(app.panel.as_ref().unwrap().chrome.shortcut_recording, None);
        let settings = app.settings.as_mut().unwrap();
        assert_eq!(settings.chrome.shortcut_recording, Some(action));
        settings.modifiers = ModifiersState::CONTROL;
        settings.handle_settings_key(&Key::Character(key.to_string().into()), None, false);
        assert_eq!(settings.chrome.shortcut_edit_generation, generation + 1);
        assert_eq!(settings.chrome.shortcut_recording, None);
        settings.modifiers = ModifiersState::empty();
        acknowledge(app, event_loop, native);
    }
    let settings = app.settings.as_mut().unwrap();
    click(
        settings,
        InteractionKind::ClearShortcutBinding(ShortcutAction::Previous),
        "Previous",
    );
    assert_eq!(
        settings
            .chrome
            .shortcut_bindings
            .get(ShortcutAction::Previous),
        None
    );
    assert!(
        settings
            .chrome
            .shortcut_bindings
            .get(ShortcutAction::Next)
            .is_some()
    );
    acknowledge(app, event_loop, native);
    let settings = app.settings.as_mut().unwrap();
    click(
        settings,
        InteractionKind::ResetCustomShortcuts,
        "Custom keys",
    );
    assert_eq!(
        settings.chrome.shortcut_bindings,
        ShortcutBindings::default()
    );
    acknowledge(app, event_loop, native);
    assert_eq!(app.panel.as_ref().unwrap().chrome.seed_text, draft);
    app.settings
        .as_mut()
        .unwrap()
        .set_window_focus(original_focus);
    println!(
        "PASS: all six custom-key controls record, mirror acknowledged bindings without recording state, restore one action and reset aliases without changing drafts"
    );
}

fn assert_single_language_rebuild(app: &mut PanelApp, original: &ImeSettings) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use suzaku_map::ime::{Candidate, LanguagePlugin};
    use suzaku_map::languages::japanese::JapaneseLanguagePlugin;

    struct CountJapanese(Arc<AtomicUsize>);
    impl LanguagePlugin for CountJapanese {
        fn id(&self) -> &str {
            "ja"
        }
        fn direct_candidates(&self, seed: &str, confidence: f32) -> Option<Vec<Candidate>> {
            self.0.fetch_add(1, Ordering::Relaxed);
            JapaneseLanguagePlugin.direct_candidates(seed, confidence)
        }
        fn expand_token(&self, _: &str, _: bool) -> Vec<String> {
            unreachable!()
        }
        fn build_candidates(&self, _: &[String], _: &str, _: f32) -> Vec<Candidate> {
            unreachable!()
        }
    }

    let panel = app.panel.as_mut().unwrap();
    let saved = panel.chrome.seed_text.clone();
    let caret = panel.chrome.caret_index;
    let conversions = Arc::new(AtomicUsize::new(0));
    panel
        .engine
        .register_language_plugin(CountJapanese(conversions.clone()));
    panel.chrome.set_seed_text("nihon".into());
    panel.refresh_seed();
    let mut japanese = original.clone();
    japanese.language = BuiltinLanguage::Japanese;
    for _ in 0..2 {
        app.apply_native_settings(japanese.clone(), false);
        let panel = app.panel.as_ref().unwrap();
        assert_eq!(panel.engine.active_language(), "ja");
        assert_eq!(panel.engine.marked_text(), "nihon");
        assert!(
            panel
                .engine
                .candidates()
                .iter()
                .any(|row| row.text == "日本")
        );
        assert_eq!(conversions.load(Ordering::Relaxed), 1);
    }
    app.apply_native_settings(original.clone(), false);
    let panel = app.panel.as_mut().unwrap();
    panel
        .engine
        .register_language_plugin(JapaneseLanguagePlugin);
    panel.chrome.set_seed_text(saved);
    panel.chrome.caret_index = caret;
    panel.refresh_seed();
}

impl ApplicationHandler<PanelUserEvent> for SettingsProbe {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(event_loop.create_window(panel_window_attributes()).unwrap());
        let mut panel = pollster::block_on(PanelState::new(window)).unwrap();
        assert_first_overlay_uses_current_font_metrics(&mut panel);
        let mut app = PanelApp::new(self.proxy.clone(), None);
        app.panel = Some(panel);
        let mut native = ImeSettings::default();
        native.provider.temperature_tenths = 7;
        app.user_event(
            event_loop,
            PanelUserEvent::InputMethodSettingsChanged(native.clone()),
        );
        assert_single_language_rebuild(&mut app, &native);
        app.open_settings(event_loop);
        assert_auxiliary_gpu(&app);
        assert_controls(&app, LlmTemperaturePreset::Expressive);
        assert_settings_keyboard(app.settings.as_mut().unwrap());

        // Real Chinese labels, pointer hit testing, persistence and window-to-window sync.
        for theme in [
            suzaku_map::ime::gpu::ThemePreset::Baihu,
            suzaku_map::ime::gpu::ThemePreset::Qinglong,
            suzaku_map::ime::gpu::ThemePreset::Xuanwu,
            suzaku_map::ime::gpu::ThemePreset::Suzaku,
        ] {
            let settings = app.settings.as_mut().unwrap();
            settings.chrome.settings_search_query = theme.label().into();
            settings.chrome.settings_scroll_offset = 0.0;
            settings.last_interaction_action = None;
            let target = InteractionKind::SetThemePreset(theme);
            crate::native_sync::present_test_frame(settings);
            let scene = settings.last_scene.as_ref().unwrap().clone();
            assert!(!scene.settings_option_truncated.contains(&target));
            let rect = scene
                .interactive_targets
                .iter()
                .find(|item| item.kind == target)
                .unwrap()
                .rect;
            let point = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
            assert_eq!(scene.hit_interaction(point.0, point.1), Some(target));
            settings.cursor_position = Some(point);
            settings.last_scene = Some(scene);
            settings.begin_primary_press(false);
            settings.complete_primary_release(false);
            assert_eq!(settings.chrome.theme_preset, theme);
            let settings_id = settings.window.id();
            app.window_event(event_loop, settings_id, WindowEvent::RedrawRequested);
            assert_eq!(app.panel.as_ref().unwrap().chrome.theme_preset, theme);
            assert_eq!(app.settings.as_ref().unwrap().chrome.theme_preset, theme);
            assert_eq!(load_display_settings().unwrap().theme_preset, theme);
            // A style choice must not enqueue model configuration or alter the draft.
            assert!(
                app.ime_settings_sync
                    .next_patch(&app.panel.as_ref().unwrap().chrome)
                    .is_none()
            );
        }
        println!(
            "PASS: guardian theme clicks synchronize panel/settings and survive settings reload"
        );
        assert_appearance_slots(&mut app, event_loop);
        assert_native_titlebar_preference(&mut app, event_loop);
        assert_ui_language_preferences(&mut app, event_loop);
        assert_shortcut_preferences(&mut app, event_loop, &mut native);
        assert_custom_shortcut_controls(&mut app, event_loop, &mut native);
        assert_completion_preferences(&mut app, event_loop, &mut native);

        for (selected, succeeds) in [
            (LlmTemperaturePreset::Focused, true),
            (LlmTemperaturePreset::Expressive, false),
        ] {
            let settings = app.settings.as_mut().unwrap();
            settings.chrome.settings_search_query = "Tone".into();
            settings.chrome.settings_scroll_offset = 0.0;
            settings.last_interaction_action = None;
            let target = InteractionKind::SetLlmTemperature(selected);
            crate::native_sync::present_test_frame(settings);
            let scene = settings.last_scene.as_ref().unwrap().clone();
            let rect = scene
                .interactive_targets
                .iter()
                .find(|item| item.kind == target)
                .expect("Tone control")
                .rect;
            let point = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
            assert_eq!(scene.hit_interaction(point.0, point.1), Some(target));
            settings.cursor_position = Some(point);
            settings.last_scene = Some(scene);
            settings.begin_primary_press(false);
            settings.complete_primary_release(false);
            assert_eq!(settings.chrome.llm_temperature, selected);
            let settings_id = settings.window.id();
            // Use the application's real settings-window -> main-window event path.
            app.window_event(event_loop, settings_id, WindowEvent::RedrawRequested);
            assert_controls(&app, selected);
            let patch = app
                .ime_settings_sync
                .next_patch(&app.panel.as_ref().unwrap().chrome)
                .unwrap();
            assert_eq!(patch.temperature_tenths, Some(selected.tenths()));
            assert_eq!(patch.enabled, None);
            if succeeds {
                patch.apply(&mut native).unwrap();
            }
            app.user_event(
                event_loop,
                PanelUserEvent::PanelImeSettingsFinished {
                    settings: Some(native.clone()),
                    acknowledged: succeeds,
                },
            );
            assert_controls(
                &app,
                LlmTemperaturePreset::from_tenths(native.provider.temperature_tenths),
            );
            assert!(
                app.ime_settings_sync
                    .next_patch(&app.panel.as_ref().unwrap().chrome)
                    .is_none()
            );
        }
        native.provider.temperature_tenths = 3;
        app.user_event(
            event_loop,
            PanelUserEvent::InputMethodSettingsChanged(native),
        );
        assert_controls(&app, LlmTemperaturePreset::Custom(3));
        let scene = app.settings.as_mut().unwrap().current_scene();
        assert!(
            scene.interactive_targets.iter().any(|item| item.kind
                == InteractionKind::SetLlmTemperature(LlmTemperaturePreset::Custom(3)))
        );
        println!(
            "PASS: Tone clicks synchronize both windows, acknowledge success, roll back failure and preserve custom reload values"
        );
        self.app = Some(app);
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(app) = self.app.as_mut() {
            if let Some(handoff) = self.handoff.as_mut() {
                handoff.observe(app, id, &event);
            }
            app.window_event(event_loop, id, event);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        use suzaku_map::ime::gpu::SettingsCategory;
        let Some(app) = self.app.as_mut() else {
            return;
        };
        if let Some(handoff) = self.handoff.as_mut() {
            if handoff.advance(app) {
                self.completed = true;
                event_loop.exit();
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + Duration::from_millis(15),
            ));
            return;
        }
        let categories = [
            SettingsCategory::Appearance,
            SettingsCategory::Input,
            SettingsCategory::Model,
            SettingsCategory::Shortcuts,
            SettingsCategory::Appearance,
        ];
        if self.layout_step == categories.len() {
            println!(
                "PASS: category clicks clear global search, synchronize both windows and resize native settings to content without oscillation"
            );
            assert_reordered_settings_focus(app, event_loop);
            self.handoff = Some(SettingsHandoffProbe::new(app, event_loop));
            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + Duration::from_millis(15),
            ));
            return;
        }
        if self.layout_expected.is_none() {
            let category = categories[self.layout_step];
            let settings = app.settings.as_mut().unwrap();
            let saved_settings = PersistedDisplaySettings::from(&settings.chrome);
            let draft = settings.chrome.seed_text.clone();
            settings.last_interaction_action = None;
            crate::native_sync::present_test_frame(settings);
            let scene = settings.last_scene.as_ref().unwrap().clone();
            let kind = InteractionKind::SetSettingsCategory(category);
            let rect = scene
                .interactive_targets
                .iter()
                .find(|t| t.kind == kind)
                .unwrap()
                .rect;
            settings.cursor_position = Some((rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0));
            settings.last_scene = Some(scene);
            settings.begin_primary_press(false);
            settings.complete_primary_release(false);
            assert!(settings.chrome.settings_search_query.is_empty());
            assert_eq!(settings.chrome.settings_scroll_offset, 0.0);
            let id = settings.window.id();
            app.window_event(event_loop, id, WindowEvent::RedrawRequested);
            assert_eq!(
                app.panel.as_ref().unwrap().chrome.settings_category,
                category
            );
            for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
                assert_eq!(
                    PersistedDisplaySettings::from(&state.chrome),
                    saved_settings
                );
                assert_eq!(state.chrome.seed_text, draft);
            }
            assert_eq!(load_display_settings().unwrap(), saved_settings);
            assert!(
                app.ime_settings_sync
                    .next_patch(&app.panel.as_ref().unwrap().chrome)
                    .is_none()
            );
            let settings = app.settings.as_ref().unwrap();
            let height = settings
                .last_scene
                .as_ref()
                .unwrap()
                .settings_scroll_metadata
                .unwrap()
                .preferred_window_height;
            self.layout_expected = Some(PhysicalSize::new(
                settings.window.inner_size().width,
                (height.ceil() as u32).clamp(220, 680),
            ));
            self.layout_changed = Instant::now();
        }
        app.about_to_wait(event_loop);
        assert!(
            self.layout_changed.elapsed() < Duration::from_secs(5),
            "settings height did not settle"
        );
        let settings = app.settings.as_ref().unwrap();
        if self.layout_changed.elapsed() >= Duration::from_millis(120)
            && Some(settings.window.inner_size()) == self.layout_expected
        {
            assert_eq!(Some(settings.size), self.layout_expected);
            self.layout_step += 1;
            self.layout_expected = None;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(16),
        ));
    }
}

fn assert_reordered_settings_focus(app: &mut PanelApp, events: &ActiveEventLoop) {
    use winit::event::Ime;

    let main = app.panel.as_ref().unwrap().window.id();
    let draft = app.panel.as_ref().unwrap().chrome.seed_text.clone();
    let settings = app.settings.as_mut().unwrap();
    let search = settings.window.id();
    settings.chrome.settings_search_focused = true;
    settings.chrome.settings_search_query = "Font".into();
    app.window_event(events, search, WindowEvent::Focused(true));
    let preedit = || WindowEvent::Ime(Ime::Preedit("字".into(), None));
    app.window_event(events, search, preedit());
    assert!(app.settings.as_ref().unwrap().text_input.composing());

    // The destination can receive FocusIn before the source gets FocusOut.
    app.window_event(events, main, WindowEvent::Focused(true));
    app.window_event(events, search, WindowEvent::Ime(Ime::Commit("late".into())));
    let old = app.settings.as_ref().unwrap();
    assert_eq!(old.chrome.settings_search_query, "Font");
    assert!(!old.is_focused && !old.text_input.ime_allowed() && !old.text_input.composing());
    app.window_event(events, search, WindowEvent::Focused(false));
    assert!(app.panel.as_ref().unwrap().is_focused);

    // The reverse handoff must preserve the newly focused search composition.
    app.window_event(events, search, WindowEvent::Focused(true));
    assert!(!app.panel.as_ref().unwrap().is_focused);
    app.window_event(events, search, preedit());
    app.window_event(events, main, WindowEvent::Focused(false));
    assert!(app.settings.as_ref().unwrap().text_input.composing());
    app.window_event(events, search, WindowEvent::Ime(Ime::Commit("字".into())));
    for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
        assert_eq!(state.chrome.settings_search_query, "Font字");
        assert_eq!(state.chrome.seed_text, draft);
    }
}

fn assert_reordered_report_focus(app: &mut PanelApp, events: &ActiveEventLoop) {
    use winit::event::Ime;

    let main = app.panel.as_ref().unwrap().window.id();
    let draft = app.panel.as_ref().unwrap().chrome.seed_text.clone();
    app.window_event(events, main, WindowEvent::Focused(true));
    let preedit = || WindowEvent::Ime(Ime::Preedit("仮".into(), None));
    app.window_event(events, main, preedit());
    app.show_report_details(events, report_view::ReportSnapshot::QuickStart);
    let report = app.settings.as_ref().unwrap().window.id();
    // Opening a passive report alone must leave the local composition intact.
    assert!(app.panel.as_ref().unwrap().text_input.composing());
    app.window_event(events, report, WindowEvent::Focused(true));
    app.window_event(events, main, preedit());
    app.window_event(events, main, WindowEvent::Ime(Ime::Commit("late".into())));
    let panel = app.panel.as_ref().unwrap();
    assert_eq!(panel.chrome.seed_text, draft);
    assert!(!panel.text_input.ime_allowed() && !panel.text_input.composing());
    app.window_event(events, main, WindowEvent::Focused(false));
    assert!(app.settings.as_ref().unwrap().is_focused);
    app.window_event(events, main, WindowEvent::Focused(true));
    assert!(!app.settings.as_ref().unwrap().is_focused);
    app.window_event(events, report, WindowEvent::Focused(false));
    app.window_event(events, report, WindowEvent::CloseRequested);
    assert!(app.panel.as_ref().unwrap().text_input.ime_allowed());
}

fn assert_controls(app: &PanelApp, expected: LlmTemperaturePreset) {
    assert_eq!(app.panel.as_ref().unwrap().chrome.llm_temperature, expected);
    assert_eq!(
        app.settings.as_ref().unwrap().chrome.llm_temperature,
        expected
    );
    assert_eq!(load_display_settings().unwrap().llm_temperature, expected);
}

fn assert_appearance_slots(app: &mut PanelApp, events: &ActiveEventLoop) {
    use suzaku_map::ime::gpu::ThemePreset::{Baihu, Qinglong, Suzaku, Xuanwu};
    fn click(app: &mut PanelApp, events: &ActiveEventLoop, query: &str, kind: InteractionKind) {
        let settings = app.settings.as_mut().unwrap();
        settings.chrome.settings_search_query = query.into();
        settings.chrome.settings_scroll_offset = 0.;
        settings.last_interaction_action = None;
        settings.last_scene = None;
        crate::native_sync::present_test_frame(settings);
        let scene = settings.last_scene.as_ref().unwrap();
        let target = scene
            .interactive_targets
            .iter()
            .find(|item| item.kind == kind)
            .unwrap();
        let [x, y, width, height] = target.rect;
        // Include the badge side of the chip in hit testing.
        let point = (x + width.min(22.) / 2., y + height / 2.);
        assert_eq!(scene.hit_interaction(point.0, point.1), Some(kind));
        settings.cursor_position = Some(point);
        settings.begin_primary_press(false);
        settings.complete_primary_release(false);
        let id = settings.window.id();
        app.window_event(events, id, WindowEvent::RedrawRequested);
    }
    let snapshot = app.panel.as_ref().unwrap().engine.snapshot();
    click(
        app,
        events,
        "Theme mode",
        InteractionKind::FollowSystemTheme(true),
    );
    click(
        app,
        events,
        "Light theme",
        InteractionKind::SetLightTheme(Baihu),
    );
    click(
        app,
        events,
        "Dark theme",
        InteractionKind::SetDarkTheme(Qinglong),
    );
    let saved = load_display_settings().unwrap();
    assert_eq!(saved.theme_preset, Suzaku);
    assert!(saved.system_themes.follow);
    assert_eq!(saved.system_themes.light, Baihu);
    assert_eq!(saved.system_themes.dark, Qinglong);
    for (dark, expected) in [(false, Baihu), (true, Qinglong), (false, Baihu)] {
        app.apply_system_appearance(dark);
        for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
            assert_eq!(state.chrome.active_theme(), expected);
            assert_eq!(state.chrome.theme_preset, Suzaku);
        }
        assert_eq!(load_display_settings().unwrap(), saved);
        assert_eq!(app.panel.as_ref().unwrap().engine.snapshot(), snapshot);
    }
    click(
        app,
        events,
        "Dark theme",
        InteractionKind::SetDarkTheme(Xuanwu),
    );
    click(
        app,
        events,
        "Theme mode",
        InteractionKind::FollowSystemTheme(false),
    );
    app.apply_system_appearance(true);
    assert_eq!(app.panel.as_ref().unwrap().chrome.active_theme(), Suzaku);
    app.apply_system_appearance(false);
    let manual = load_display_settings().unwrap();
    assert!(!manual.system_themes.follow);
    assert_eq!(manual.system_themes.light, Baihu);
    assert_eq!(manual.system_themes.dark, Xuanwu);
    println!(
        "PASS: portal initial value, notification, shutdown, both theme slots and manual return"
    );
}

fn assert_native_titlebar_preference(app: &mut PanelApp, event_loop: &ActiveEventLoop) {
    let draft = "title bar draft stays editable";
    app.panel
        .as_mut()
        .unwrap()
        .chrome
        .set_seed_text(draft.into());
    app.open_settings(event_loop);
    assert!(settings_window_attributes(&app.panel.as_ref().unwrap().chrome).transparent);
    for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
        assert_native_transparent_surface(state);
    }
    assert!(!load_display_settings().unwrap().hide_system_titlebar);
    for hide in [true, false, true] {
        let settings = app.settings.as_mut().unwrap();
        let mut expected = PersistedDisplaySettings::from(&settings.chrome);
        expected.hide_system_titlebar = hide;
        settings.chrome.settings_search_query = "Title Bar".into();
        settings.chrome.settings_scroll_offset = 0.0;
        settings.last_interaction_action = None;
        let kind = InteractionKind::SetHideSystemTitlebar(hide);
        crate::native_sync::present_test_frame(settings);
        let scene = settings.last_scene.as_ref().unwrap().clone();
        assert!(!scene.settings_option_truncated.contains(&kind));
        let rect = scene
            .interactive_targets
            .iter()
            .find(|target| target.kind == kind)
            .unwrap()
            .rect;
        let point = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
        assert_eq!(scene.hit_interaction(point.0, point.1), Some(kind));
        settings.cursor_position = Some(point);
        settings.last_scene = Some(scene);
        settings.begin_primary_press(false);
        settings.complete_primary_release(false);
        assert_eq!(settings.window.is_decorated(), !hide);
        let settings_id = settings.window.id();
        app.window_event(event_loop, settings_id, WindowEvent::RedrawRequested);
        for state in [app.panel.as_ref().unwrap(), app.settings.as_ref().unwrap()] {
            assert_eq!(state.window.is_decorated(), !hide);
            assert_eq!(PersistedDisplaySettings::from(&state.chrome), expected);
            assert_eq!(state.chrome.seed_text, draft);
        }
        assert_eq!(load_display_settings().unwrap(), expected);
        assert_eq!(panel_window_attributes().decorations, !hide);
        assert_eq!(
            settings_window_attributes(&app.panel.as_ref().unwrap().chrome).decorations,
            !hide
        );
        assert!(
            app.ime_settings_sync
                .next_patch(&app.panel.as_ref().unwrap().chrome)
                .is_none()
        );

        // Reopening creates a new native settings window with the saved preference.
        app.window_event(event_loop, settings_id, WindowEvent::CloseRequested);
        app.open_settings(event_loop);
        assert_auxiliary_gpu(app);
        assert_eq!(app.settings.as_ref().unwrap().window.is_decorated(), !hide);
        assert_native_transparent_surface(app.settings.as_ref().unwrap());
    }

    // Exercise the reverse main -> settings synchronization as well.
    let panel = app.panel.as_mut().unwrap();
    let mut updated = panel.chrome.clone();
    updated.hide_system_titlebar = false;
    assert!(panel.adopt_settings_from(&updated));
    let panel_id = panel.window.id();
    app.window_event(event_loop, panel_id, WindowEvent::RedrawRequested);
    assert!(app.settings.as_ref().unwrap().window.is_decorated());
    let settings_id = app.settings.as_ref().unwrap().window.id();
    app.window_event(event_loop, settings_id, WindowEvent::CloseRequested);

    for hide in [true, false] {
        let panel = app.panel.as_mut().unwrap();
        panel.last_compact_toggle = None;
        panel.apply_compact_mode(true);
        assert!(!panel.window.is_decorated());
        let mut updated = panel.chrome.clone();
        updated.hide_system_titlebar = hide;
        panel.adopt_settings_from(&updated);
        assert!(
            !panel.window.is_decorated(),
            "preference must not decorate the orb"
        );
        panel.last_compact_toggle = None;
        panel.apply_compact_mode(false);
        assert_eq!(panel.window.is_decorated(), !hide);
        assert_eq!(panel.chrome.seed_text, draft);
        assert_eq!(load_display_settings().unwrap().hide_system_titlebar, hide);
    }
    assert_reordered_report_focus(app, event_loop);
    app.open_settings(event_loop);
    println!(
        "PASS: system title bar toggles both native windows, persists, reopens and restores from the orb without changing the draft"
    );
}

fn assert_auxiliary_gpu(app: &PanelApp) {
    let main = app.panel.as_ref().unwrap();
    let settings = app.settings.as_ref().unwrap();
    if main.gpu.shared_capabilities(&settings.surface).is_some() {
        assert!(Arc::ptr_eq(&main.gpu, &settings.gpu));
    }
    assert_ne!(main.shape_vertex_buffer, settings.shape_vertex_buffer);
    assert_ne!(main.text_vertex_buffer, settings.text_vertex_buffer);
    assert_ne!(main.font_atlas.bind_group, settings.font_atlas.bind_group);
    assert_eq!(settings.chrome.seed_text, main.chrome.seed_text);
    assert!(settings.engine.snapshot().seed_text.is_empty());
    assert!(settings.engine.candidates().is_empty());
}

fn assert_native_transparent_surface(state: &PanelState) {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use x11rb::protocol::xproto::ConnectionExt;
    let RawWindowHandle::Xlib(handle) = state.window.window_handle().unwrap().as_raw() else {
        panic!("isolated X11 fixture");
    };
    let (connection, _) = x11rb::connect(None).unwrap();
    let geometry = connection
        .get_geometry(handle.window as u32)
        .unwrap()
        .reply()
        .unwrap();
    assert_eq!(
        geometry.depth, 32,
        "both windows need an alpha-capable native visual"
    );
    // Xvfb can expose only an opaque GLES swapchain even with a 32-bit native
    // visual. It must remain readable; Vulkan/XWayland alpha selection and GPU
    // pixel coverage are tested separately.
    let clear =
        crate::render::surface_clear_color(state.config.alpha_mode, true, wgpu::Color::WHITE);
    assert_eq!(
        clear.a,
        if matches!(
            state.config.alpha_mode,
            wgpu::CompositeAlphaMode::PreMultiplied | wgpu::CompositeAlphaMode::Inherit
        ) {
            0.0
        } else {
            1.0
        }
    );
}

fn assert_first_overlay_uses_current_font_metrics(panel: &mut PanelState) {
    for face in [
        suzaku_map::ime::gpu::FontFaceChoice::Auto,
        suzaku_map::ime::gpu::FontFaceChoice::Monaco,
    ] {
        panel.chrome.font_face = face;
        panel.rebuild_font_atlas();
        panel.last_commit_feedback = Some("ΩλΨЖ  ççç  WWW iii — saved".into());
        panel.commit_feedback_ticks = 180;
        let snapshot = panel.engine.snapshot();
        let (_, first) = panel.current_frame_with_snapshot(&snapshot);
        assert_eq!(first.len(), 1);
        assert!(!first[0].atlas_glyphs.is_empty());
        for glyph in &first[0].atlas_glyphs {
            let measured = panel
                .font_atlas
                .layout_metrics
                .get(&glyph.ch)
                .expect("system glyph metrics");
            assert!(
                (glyph.rect[2] - measured * glyph.rect[3] / 7.0).abs() < 0.001,
                "first-frame overlay stretched {:?} after switching to {face:?}",
                glyph.ch
            );
        }
        let (_, second) = panel.current_frame_with_snapshot(&snapshot);
        assert_eq!(
            first[0].quads, second[0].quads,
            "tooltip surface jumped on its second frame"
        );
        assert_eq!(first[0].atlas_glyphs, second[0].atlas_glyphs);
        let metrics = panel.font_atlas.layout_metrics.clone();
        let revision = panel.font_atlas.layout_revision;
        let glyph = &first[0].atlas_glyphs[0];
        let quad = panel.font_atlas.quad_for(glyph);
        let binding = panel.font_atlas.bind_group.clone();
        panel.rebuild_font_atlas();
        assert_eq!(binding, panel.font_atlas.bind_group);
        use suzaku_map::ime::gpu::TextSmoothing;
        let original = panel.chrome.text_smoothing;
        panel.chrome.text_smoothing = match original {
            TextSmoothing::Sharp => TextSmoothing::Smooth,
            TextSmoothing::Smooth => TextSmoothing::Sharp,
        };
        panel.rebuild_font_atlas();
        assert_ne!(binding, panel.font_atlas.bind_group);
        assert!(std::sync::Arc::ptr_eq(
            &metrics,
            &panel.font_atlas.layout_metrics
        ));
        assert_eq!(panel.font_atlas.layout_revision, revision);
        assert_eq!(panel.font_atlas.quad_for(glyph), quad);
        panel.chrome.text_smoothing = original;
        panel.rebuild_font_atlas();
    }
    panel.last_commit_feedback = None;
    panel.commit_feedback_ticks = 0;
    panel.chrome.font_face = suzaku_map::ime::gpu::FontFaceChoice::Auto;
    panel.rebuild_font_atlas();
}

#[test]
#[ignore = "requires isolated Xvfb and SUZAKU_PANEL_NATIVE_QA=1"]
fn native_input_errors_are_visible_in_settings_and_compact_panel() {
    assert_eq!(std::env::var("SUZAKU_PANEL_NATIVE_QA").as_deref(), Ok("1"));
    let config = std::env::var_os("XDG_CONFIG_HOME").expect("isolated config");
    assert!(std::path::Path::new(&config).starts_with(std::env::temp_dir()));
    assert!(std::env::var("DISPLAY").unwrap().split('.').next().unwrap() != ":0");
    let mut builder = EventLoop::<PanelUserEvent>::with_user_event();
    builder.with_x11().with_any_thread(true);
    let event_loop = builder.build().unwrap();
    let mut probe = InputErrorProbe {
        proxy: event_loop.create_proxy(),
        completed: false,
    };
    event_loop.run_app(&mut probe).unwrap();
    assert!(probe.completed);
}

struct InputErrorProbe {
    proxy: EventLoopProxy<PanelUserEvent>,
    completed: bool,
}

fn input_error_test_viewport(state: &mut PanelState, width: u32) {
    let requested = PhysicalSize::new(width, 540);
    let _ = state.window.request_inner_size(requested);
    let actual = state.window.inner_size();
    assert_eq!(
        actual,
        requested,
        "the private X11 test viewport must be real: kind={:?} language={:?} text_scale={:?} renderer={}x{}",
        state.kind,
        state.chrome.ui_language,
        state.chrome.text_scale,
        state.renderer.scene_width,
        state.renderer.scene_height
    );
    state.resize(actual.width, actual.height);
}

fn assert_native_error_overlay(state: &mut PanelState, raw: &str) -> f32 {
    let case = format!(
        "kind={:?} language={:?} text_scale={:?} viewport={}x{} native_size={:?} raw={raw:?}",
        state.kind,
        state.chrome.ui_language,
        state.chrome.text_scale,
        state.renderer.scene_width,
        state.renderer.scene_height,
        state.window.inner_size()
    );
    let expected = state
        .chrome
        .ui_language
        .tr("Input method error: {}")
        .replace("{}", raw);
    assert_eq!(
        state.last_commit_feedback.as_deref(),
        Some(format!("Input method error: {raw}").as_str()),
        "stored error changed: {case}"
    );
    let snapshot = state.engine.snapshot();
    let (scene, first) = state.current_frame_with_snapshot(&snapshot);
    let case = format!(
        "{case} body={:?} overlay_rects={:?} glyph_counts={:?} font_revision={} font_advance_F={:?}",
        scene.settings_scroll_metadata,
        first
            .iter()
            .map(|overlay| overlay
                .quads
                .iter()
                .map(|quad| quad.rect)
                .collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        first
            .iter()
            .map(|overlay| overlay.atlas_glyphs.len())
            .collect::<Vec<_>>(),
        state.font_atlas.layout_revision,
        state.font_atlas.layout_metrics.get(&'F')
    );
    assert_eq!(
        first.len(),
        1,
        "the selected window must expose its error: {case}"
    );
    let overlay = &first[0];
    assert!(!overlay.quads.is_empty(), "missing error surface: {case}");
    assert!(
        !overlay.atlas_glyphs.is_empty(),
        "missing error glyphs: {case}"
    );
    let visible: String = overlay.atlas_glyphs.iter().map(|glyph| glyph.ch).collect();
    let expected_visible: String = expected.chars().filter(|ch| !ch.is_whitespace()).collect();
    assert_eq!(
        visible, expected_visible,
        "unknown external error text must remain untranslated and visible: {case}"
    );
    let viewport = [state.renderer.scene_width, state.renderer.scene_height];
    let bounds = overlay.quads[0].rect;
    if state.kind == PanelWindowKind::Settings {
        let content = scene
            .settings_scroll_metadata
            .expect("settings content viewport");
        assert!(
            bounds[1] >= content.track_rect[1] - 0.01,
            "error overlaps settings header: {case}"
        );
        assert!(
            bounds[1] + bounds[3]
                <= (content.track_rect[1] + content.visible_height).min(viewport[1]) + 0.01,
            "the error must stay below the settings header and within its content: {case}"
        );
    }
    for rect in overlay
        .quads
        .iter()
        .map(|quad| quad.rect)
        .chain(overlay.atlas_glyphs.iter().map(|glyph| glyph.rect))
    {
        assert!(
            rect.iter().all(|value| value.is_finite()),
            "nonfinite rect={rect:?}: {case}"
        );
        assert!(
            rect[2] > 0.0 && rect[3] > 0.0,
            "empty rect={rect:?}: {case}"
        );
        assert!(
            rect[0] >= 0.0 && rect[1] >= 0.0,
            "negative origin rect={rect:?}: {case}"
        );
        assert!(
            rect[0] + rect[2] <= viewport[0] + 0.01,
            "horizontal overflow rect={rect:?}: {case}"
        );
        assert!(
            rect[1] + rect[3] <= viewport[1] + 0.01,
            "vertical overflow rect={rect:?}: {case}"
        );
    }
    for glyph in &overlay.atlas_glyphs {
        assert!(
            glyph.rect[0] >= bounds[0] - 0.01,
            "glyph left overflow {glyph:?}: {case}"
        );
        assert!(
            glyph.rect[1] >= bounds[1] - 0.01,
            "glyph top overflow {glyph:?}: {case}"
        );
        assert!(
            glyph.rect[0] + glyph.rect[2] <= bounds[0] + bounds[2] + 0.01,
            "glyph right overflow {glyph:?}: {case}"
        );
        assert!(
            glyph.rect[1] + glyph.rect[3] <= bounds[1] + bounds[3] + 0.01,
            "glyph bottom overflow {glyph:?}: {case}"
        );
    }
    let glyph_height = overlay
        .atlas_glyphs
        .iter()
        .find(|glyph| glyph.ch == 'F')
        .expect("the unchanged Font parameter is present")
        .rect[3];
    let (_, second) = state.current_frame_with_snapshot(&snapshot);
    assert_eq!(second.len(), 1, "second-frame error disappeared: {case}");
    assert_eq!(
        first[0].quads, second[0].quads,
        "second-frame surface moved: {case}"
    );
    assert_eq!(
        first[0].atlas_glyphs, second[0].atlas_glyphs,
        "the first error frame must already use the current font metrics: {case}"
    );
    state
        .render()
        .expect("present the private error fixture frame");
    glyph_height
}

impl ApplicationHandler<PanelUserEvent> for InputErrorProbe {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        use suzaku_map::ime::gpu::DisplayTextScale;
        use suzaku_map::ui::UiLanguage;
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use x11rb::protocol::xproto::{ConnectionExt, InputFocus};

        let started = Instant::now();
        let persisted_before = load_display_settings();
        let window = Arc::new(event_loop.create_window(panel_window_attributes()).unwrap());
        let mut panel = pollster::block_on(PanelState::new(window)).unwrap();
        panel.chrome.seed_text = "preserve the working draft 日常".into();
        panel.chrome.translation.text = "preserve translated output 日本語".into();
        panel.chrome.translation.message = "preserve translation status".into();
        let mut app = PanelApp::new(self.proxy.clone(), None);
        app.panel = Some(panel);
        app.open_settings(event_loop);
        assert!(
            app.tray.is_none(),
            "the fixture must never start a real tray backend"
        );

        let focus_guard = event_loop
            .create_window(
                Window::default_attributes()
                    .with_title("Suzaku isolated input-error focus guard")
                    .with_inner_size(PhysicalSize::new(120, 80)),
            )
            .unwrap();
        let RawWindowHandle::Xlib(focus_handle) = focus_guard.window_handle().unwrap().as_raw()
        else {
            panic!("the opt-in fixture must use its private X11 server")
        };
        let focus_id = focus_handle.window as u32;
        let (connection, _) = x11rb::connect(None).unwrap();
        connection.map_window(focus_id).unwrap().check().unwrap();
        connection
            .set_input_focus(InputFocus::PARENT, focus_id, x11rb::CURRENT_TIME)
            .unwrap()
            .check()
            .unwrap();
        assert_eq!(
            connection.get_input_focus().unwrap().reply().unwrap().focus,
            focus_id
        );

        // A settings failure must not reveal or unfold a different, hidden window.
        let panel = app.panel.as_mut().unwrap();
        panel.last_compact_toggle = None;
        panel.apply_compact_mode(true);
        panel.last_commit_feedback = Some("Sent to active app: unrelated confirmation".into());
        panel.is_focused = false;
        panel.window.set_visible(false);
        app.panel_visible = false;
        let languages = UiLanguage::ALL
            .into_iter()
            .filter(|language| *language != UiLanguage::System);
        for language in languages {
            for (scale, width) in [
                (DisplayTextScale::Small, 420),
                (DisplayTextScale::Medium, 520),
                (DisplayTextScale::Large, 900),
            ] {
                assert!(started.elapsed() < Duration::from_secs(90));
                let settings = app.settings.as_mut().unwrap();
                settings.is_focused = true;
                settings.chrome.ui_language = language;
                settings.chrome.text_scale = scale;
                input_error_test_viewport(settings, width);
                let case = format!(
                    "focused-settings language={language:?} text_scale={scale:?} width={width}"
                );
                let draft = settings.chrome.seed_text.clone();
                let translation = settings.chrome.translation.clone();
                let preferences = PersistedDisplaySettings::from(&settings.chrome);
                let main = app.panel.as_ref().unwrap();
                let main_draft = main.chrome.seed_text.clone();
                let main_translation = main.chrome.translation.clone();
                let main_preferences = PersistedDisplaySettings::from(&main.chrome);
                let main_feedback = main.last_commit_feedback.clone();
                app.user_event(
                    event_loop,
                    PanelUserEvent::InputMethodError("Font: Settings".into()),
                );
                let settings = app.settings.as_mut().unwrap();
                assert_native_error_overlay(settings, "Font: Settings");
                assert_eq!(settings.chrome.seed_text, draft, "draft changed: {case}");
                assert_eq!(
                    settings.chrome.translation, translation,
                    "translation changed: {case}"
                );
                assert_eq!(
                    PersistedDisplaySettings::from(&settings.chrome),
                    preferences,
                    "preferences changed: {case}"
                );
                let main = app.panel.as_ref().unwrap();
                assert!(
                    main.chrome.compact_mode,
                    "unrelated main window expanded: {case}"
                );
                assert!(
                    !app.panel_visible,
                    "unrelated main window became visible: {case}"
                );
                assert_eq!(
                    main.last_commit_feedback, main_feedback,
                    "main feedback changed: {case}"
                );
                assert_eq!(
                    main.chrome.seed_text, main_draft,
                    "main draft changed: {case}"
                );
                assert_eq!(
                    main.chrome.translation, main_translation,
                    "main translation changed: {case}"
                );
                assert_eq!(
                    PersistedDisplaySettings::from(&main.chrome),
                    main_preferences,
                    "main preferences changed: {case}"
                );
                assert_eq!(
                    connection.get_input_focus().unwrap().reply().unwrap().focus,
                    focus_id,
                    "native focus changed: {case}"
                );
            }
        }

        // Compare the same actual glyph at a fixed viewport: width scaling must
        // not disguise a text-size preference that has stopped affecting errors.
        let mut previous_height = 0.0;
        for scale in [
            DisplayTextScale::Small,
            DisplayTextScale::Medium,
            DisplayTextScale::Large,
        ] {
            let settings = app.settings.as_mut().unwrap();
            settings.chrome.ui_language = UiLanguage::English;
            settings.chrome.text_scale = scale;
            input_error_test_viewport(settings, 520);
            let height = assert_native_error_overlay(settings, "Font: Settings");
            assert!(
                height > previous_height,
                "error glyph size must follow the text preference: language=English text_scale={scale:?} width=520 previous_height={previous_height} height={height}"
            );
            previous_height = height;
        }

        // An ordinary delivery notice is neither an input-service error nor a
        // reason to open the orb or show submitted text in the settings window.
        let settings = app.settings.as_mut().unwrap();
        settings.last_commit_feedback = Some("Sent to active app: private success text".into());
        let scene = settings.current_scene();
        assert!(settings.build_commit_feedback(&scene).is_none());
        let panel = app.panel.as_mut().unwrap();
        let snapshot = panel.engine.snapshot();
        let (_, ordinary_feedback) = panel.current_frame_with_snapshot(&snapshot);
        assert!(ordinary_feedback.is_empty());
        assert!(panel.chrome.compact_mode);

        for settings_present in [true, false] {
            if settings_present {
                app.settings.as_mut().unwrap().is_focused = false;
            } else {
                app.settings = None;
            }
            for (index, language) in UiLanguage::ALL
                .into_iter()
                .filter(|language| *language != UiLanguage::System)
                .enumerate()
            {
                assert!(started.elapsed() < Duration::from_secs(90));
                let panel = app.panel.as_mut().unwrap();
                if !panel.chrome.compact_mode {
                    panel.last_compact_toggle = None;
                    panel.apply_compact_mode(true);
                }
                panel.last_compact_toggle = Some(Instant::now());
                panel.is_focused = false;
                panel.chrome.ui_language = language;
                panel.chrome.text_scale = [
                    DisplayTextScale::Small,
                    DisplayTextScale::Medium,
                    DisplayTextScale::Large,
                ][index % 3];
                let case = format!(
                    "main-fallback settings_present={settings_present} language={language:?} text_scale={:?} width={}",
                    panel.chrome.text_scale,
                    [420, 520, 900][index % 3]
                );
                let before = (
                    panel.chrome.seed_text.clone(),
                    panel.chrome.translation.clone(),
                    PersistedDisplaySettings::from(&panel.chrome),
                );
                let settings_feedback = app
                    .settings
                    .as_ref()
                    .map(|settings| settings.last_commit_feedback.clone());
                app.user_event(
                    event_loop,
                    PanelUserEvent::InputMethodError("Font: Settings".into()),
                );
                let panel = app.panel.as_mut().unwrap();
                assert!(
                    !panel.chrome.compact_mode,
                    "an error must bypass the 180 ms toggle debounce: {case}"
                );
                assert!(
                    app.panel_visible,
                    "main error destination stayed hidden: {case}"
                );
                input_error_test_viewport(panel, [420, 520, 900][index % 3]);
                assert_native_error_overlay(panel, "Font: Settings");
                assert_eq!(panel.chrome.seed_text, before.0, "draft changed: {case}");
                assert_eq!(
                    panel.chrome.translation, before.1,
                    "translation changed: {case}"
                );
                assert_eq!(
                    PersistedDisplaySettings::from(&panel.chrome),
                    before.2,
                    "preferences changed: {case}"
                );
                assert!(
                    !panel.is_focused,
                    "displaying a failure must not claim keyboard focus: {case}"
                );
                assert_eq!(
                    app.settings
                        .as_ref()
                        .map(|settings| settings.last_commit_feedback.clone()),
                    settings_feedback,
                    "main-window fallback must not change an unfocused settings report: {case}"
                );
                assert_eq!(
                    connection.get_input_focus().unwrap().reply().unwrap().focus,
                    focus_id,
                    "native focus changed: {case}"
                );
            }
        }
        assert_eq!(
            load_display_settings(),
            persisted_before,
            "errors must not persist preferences"
        );
        assert!(app.tray.is_none());
        assert!(started.elapsed() < Duration::from_secs(90));
        println!(
            "PASS: eight-language input failures stay in focused settings, retain opaque text and drafts, render stable bounded GPU frames in three text sizes, and reveal the orb without stealing focus or repeating I/O"
        );
        self.completed = true;
        event_loop.exit();
    }

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, _event: WindowEvent) {}
}
