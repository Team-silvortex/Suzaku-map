//! Private Xvfb surfaces and production event routing. No native subscriptions,
//! tray, key injection, external model requests or J edits are started here.
//! The assistant HTTP fixture serves only synthetic text on private loopback.
use super::*;
use crate::assistant_view::AssistantUiAction;
use crate::assistant_window::AssistantRequest;
use suzaku_map::ime::candidate_mix::{CandidateKind, CandidateSource};
use suzaku_map::ime::companion::{NativeCandidate, NativeComposition};
use suzaku_map::ime::gpu::{PanelLayoutMode, SettingsCategory};
use suzaku_map::ui::UiLanguage;
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    event::{DeviceId, ElementState, Ime, MouseButton, Touch, TouchPhase},
    keyboard::{KeyCode, PhysicalKey},
    platform::x11::EventLoopBuilderExtX11,
};

#[test]
#[ignore = "requires isolated Xvfb and SUZAKU_PANEL_NATIVE_QA=1"]
fn native_assistant_isolated_composer_and_single_use_proposals() {
    assert_eq!(std::env::var("SUZAKU_PANEL_NATIVE_QA").as_deref(), Ok("1"));
    for variable in [
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "SUZAKU_IME_CONFIG",
        "SUZAKU_LINUX_IME_SOCKET",
    ] {
        let path = std::path::PathBuf::from(std::env::var_os(variable).expect("private QA path"));
        assert!(
            path.starts_with(std::env::temp_dir()) && path != std::env::temp_dir(),
            "{variable}"
        );
    }
    let display = std::env::var("DISPLAY").expect("private Xvfb display");
    let number: u32 = display
        .strip_prefix(':')
        .unwrap()
        .split('.')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(number >= 90, "a dedicated Xvfb display is required");
    let bus = std::env::var("DBUS_SESSION_BUS_ADDRESS").expect("private dbus-run-session");
    assert!(bus.starts_with("unix:path=/tmp/") || bus.starts_with("unix:abstract=/tmp/"));
    let mut builder = EventLoop::<PanelUserEvent>::with_user_event();
    builder.with_x11().with_any_thread(true);
    let events = builder.build().unwrap();
    let mut probe = AssistantProbe {
        proxy: events.create_proxy(),
        initialized: false,
        completed: false,
    };
    events.run_app(&mut probe).unwrap();
    assert!(probe.completed);
}

struct AssistantProbe {
    proxy: EventLoopProxy<PanelUserEvent>,
    initialized: bool,
    completed: bool,
}

#[derive(Debug, PartialEq)]
struct MainEditing {
    seed: String,
    engine: suzaku_map::ime::Snapshot,
    search: String,
    category: SettingsCategory,
    settings_open: bool,
    saved: app_state::PersistedDisplaySettings,
}

impl From<&PanelState> for MainEditing {
    fn from(state: &PanelState) -> Self {
        Self {
            seed: state.chrome.seed_text.clone(),
            engine: state.engine.snapshot(),
            search: state.chrome.settings_search_query.clone(),
            category: state.chrome.settings_category,
            settings_open: state.chrome.settings_open,
            saved: app_state::PersistedDisplaySettings::from(&state.chrome),
        }
    }
}

fn assert_main(app: &PanelApp, before: &MainEditing) {
    assert_eq!(&MainEditing::from(app.panel.as_ref().unwrap()), before);
    assert!(
        app.settings.is_none(),
        "assistant must not occupy or edit Settings"
    );
    assert!(app.native_sync.is_none() && app.tray.is_none());
    assert!(!app.panel.as_ref().unwrap().assistant_control.pending());
}

#[track_caller]
fn present(state: &mut PanelState, size: PhysicalSize<u32>) {
    let _ = state.window.request_inner_size(size);
    let actual = state.window.inner_size();
    assert_eq!(actual, size, "private no-WM viewport must be real");
    state.resize(actual.width, actual.height);
    if let Err(error) = state.render() {
        let surface = if state.assistant_view.is_some() {
            "assistant"
        } else {
            "main"
        };
        panic!(
            "present the actual {surface} surface at {actual:?}: {error:?} ({})",
            state.gpu.presentation_diagnostics()
        );
    }
}

fn click(app: &mut PanelApp, events: &ActiveEventLoop, window: WindowId, point: [f32; 2]) {
    app.window_event(
        events,
        window,
        WindowEvent::CursorMoved {
            device_id: DeviceId::dummy(),
            position: PhysicalPosition::new(point[0] as f64, point[1] as f64),
        },
    );
    for state in [ElementState::Pressed, ElementState::Released] {
        app.window_event(
            events,
            window,
            WindowEvent::MouseInput {
                device_id: DeviceId::dummy(),
                state,
                button: MouseButton::Left,
            },
        );
    }
}

fn focus_composer(app: &mut PanelApp, events: &ActiveEventLoop) -> WindowId {
    let window = app.assistant.as_ref().unwrap().window.id();
    app.window_event(events, window, WindowEvent::Focused(true));
    let state = app.assistant.as_mut().unwrap();
    present(state, PhysicalSize::new(640, 520));
    let rect = state
        .assistant_view
        .as_ref()
        .unwrap()
        .test_action_rect(AssistantUiAction::FocusComposer)
        .unwrap();
    click(
        app,
        events,
        window,
        [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5],
    );
    assert!(app.assistant.as_ref().unwrap().assistant_editor_focused());
    window
}

fn composer(app: &PanelApp) -> &str {
    app.assistant
        .as_ref()
        .unwrap()
        .assistant_view
        .as_ref()
        .unwrap()
        .composer()
}

fn authorization_point(panel: &PanelState) -> [f32; 2] {
    strip_point(panel, "Authorize once")
}

fn strip_point(panel: &PanelState, label: &str) -> [f32; 2] {
    let rect = panel
        .last_scene
        .as_ref()
        .unwrap()
        .text_sections
        .iter()
        .flat_map(|section| &section.layouts)
        .find(|layout| layout.lines.join(" ") == label)
        .expect("presented assistant strip label")
        .bounds;
    [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5]
}

fn wait_settings(app: &mut PanelApp, before: &MainEditing) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while app.assistant_settings.as_ref().unwrap().is_busy() {
        app.poll_assistant();
        assert_main(app, before);
        assert!(
            Instant::now() < deadline,
            "assistant storage completion missing"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn settings_resolution_recovers_only_after_explicit_reload(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    before: &MainEditing,
) {
    use super::assistant_view::ModelField;
    use std::os::unix::fs::symlink;
    use suzaku_map::assistant::{AssistantConfig, AssistantConfigStore};
    use suzaku_map::model::{ModelConnection, ModelProtocol, ModelScope};

    let ime_path = std::path::PathBuf::from(std::env::var_os("SUZAKU_IME_CONFIG").unwrap());
    let parent = ime_path.parent().unwrap();
    let assistant_path = parent.join("assistant.json");
    let dangling_target = parent.join("assistant-recovery-missing-ime.json");
    let lock_path = parent.join(".suzaku-assistant-write.lock");
    for path in [&ime_path, &assistant_path, &dangling_target, &lock_path] {
        assert_eq!(
            std::fs::symlink_metadata(path).unwrap_err().kind(),
            std::io::ErrorKind::NotFound,
            "recovery fixture must never replace an existing file"
        );
    }
    let saved = AssistantConfig {
        enabled: true,
        connection: Some(ModelConnection {
            scope: ModelScope::Cloud,
            protocol: ModelProtocol::ChatCompletions,
            endpoint: "https://models.example/v1/chat/completions".into(),
            model: "synthetic-recovery-model".into(),
            api_key_env: Some("SYNTHETIC_ASSISTANT_RECOVERY_KEY".into()),
        }),
        cloud_consent: true,
        ..Default::default()
    };
    let store = AssistantConfigStore::new(assistant_path.clone()).unwrap();
    assert!(store.load().unwrap().is_none());
    store.save(&saved).unwrap();
    let saved_bytes = std::fs::read(&assistant_path).unwrap();

    // A final-component IME symlink is rejected by the actual profile resolver,
    // even when dangling. The assistant file itself is valid and private.
    symlink(&dangling_target, &ime_path).unwrap();
    app.open_assistant(events);
    wait_settings(app, before);
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings unavailable; changes are not saved"
    );
    assert!(app.assistant_model_config == AssistantConfig::default());
    assert!(app.assistant_model.is_none());
    assert_eq!(std::fs::read_link(&ime_path).unwrap(), dangling_target);
    // Remove only the precise symlink this fixture just created. No process
    // environment, user settings or target file is changed to repair the path.
    std::fs::remove_file(&ime_path).unwrap();
    for _ in 0..3 {
        assert!(!app.poll_assistant());
        assert!(app.assistant_model_config == AssistantConfig::default());
        assert!(app.assistant_model.is_none());
        assert_main(app, before);
    }

    // Applying a valid session-only edit must not silently establish a storage
    // baseline, overwrite the unread cloud choice, or grant its saved consent.
    let view = app
        .assistant
        .as_mut()
        .unwrap()
        .assistant_view
        .as_mut()
        .unwrap();
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Endpoint);
    while view.backspace() {}
    assert!(view.append("http://127.0.0.1:11434"));
    view.focus_model_field(ModelField::Model);
    while view.backspace() {}
    assert!(view.append("synthetic-session-only-model"));
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ApplyModelSettings,
    ));
    app.handle_assistant_request();
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Saving assistant settings"
    );
    // A local proposal does not depend on the file worker. Its status belongs
    // to the conversation even if the preceding write subsequently fails.
    app.assistant.as_mut().unwrap().assistant_request =
        Some(AssistantRequest::Prepare("/draft".into()));
    app.handle_assistant_request();
    wait_settings(app, before);
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings unavailable; changes are not saved"
    );
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.status,
        Some("Proposal ready")
    );
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.plan_label(),
        Some("Read draft")
    );
    assert!(!app.assistant_model_config.enabled && !app.assistant_model_config.cloud_consent);
    assert_eq!(
        app.assistant_model_config
            .connection
            .as_ref()
            .unwrap()
            .model,
        "synthetic-session-only-model"
    );
    assert_eq!(std::fs::read(&assistant_path).unwrap(), saved_bytes);
    assert!(app.assistant_model.is_none());

    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ClearModelSettings,
    ));
    app.handle_assistant_request();
    wait_settings(app, before);
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings clear unconfirmed; check before restarting"
    );
    assert!(app.assistant_model_config == AssistantConfig::default());
    assert_eq!(std::fs::read(&assistant_path).unwrap(), saved_bytes);

    // Retry the real resolver through the same still-open window/worker. Only
    // this acknowledged Load may restore the saved recipient and consent.
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ReloadModelSettings,
    ));
    app.handle_assistant_request();
    assert!(app.assistant_model_config == AssistantConfig::default());
    wait_settings(app, before);
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings loaded",
        "a repaired profile must recover on explicit Reload without restarting"
    );
    assert_eq!(app.panel.as_ref().unwrap().assistant_control.status, None);
    assert!(app.assistant_model_config == saved);
    assert!(
        app.assistant_model.is_none(),
        "loading must not create a model provider"
    );
    assert!(composer(app).is_empty());
    assert!(
        app.assistant
            .as_ref()
            .unwrap()
            .assistant_view
            .as_ref()
            .unwrap()
            .test_last_message()
            .is_none()
    );
    assert!(
        app.panel
            .as_ref()
            .unwrap()
            .assistant_control
            .plan_label()
            .is_none()
    );
    assert_main(app, before);

    // Once observed, the explicit Clear is permitted. Return the original test
    // to its pristine default/no-settings-file starting point.
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ClearModelSettings,
    ));
    app.handle_assistant_request();
    wait_settings(app, before);
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings cleared"
    );
    assert!(app.assistant_model_config == AssistantConfig::default());
    assert!(app.assistant_model.is_none());
    for path in [&ime_path, &assistant_path, &dangling_target] {
        assert_eq!(
            std::fs::symlink_metadata(path).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
    }
    app.close_assistant();
    app.assistant_settings = None;
    drop(store);
    assert!(std::fs::symlink_metadata(&lock_path).unwrap().is_file());
    std::fs::remove_file(lock_path).unwrap();
    assert_main(app, before);
}

fn initial_settings_load_preserves_conversation_ime(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    before: &MainEditing,
) {
    use suzaku_map::assistant::{AssistantConfig, AssistantConfigStore};
    use suzaku_map::model::{ModelConnection, ModelProtocol, ModelScope};

    let ime_path = std::path::PathBuf::from(std::env::var_os("SUZAKU_IME_CONFIG").unwrap());
    let parent = ime_path.parent().unwrap();
    let assistant_path = parent.join("assistant.json");
    let lock_path = parent.join(".suzaku-assistant-write.lock");
    for path in [&ime_path, &assistant_path, &lock_path] {
        assert_eq!(
            std::fs::symlink_metadata(path).unwrap_err().kind(),
            std::io::ErrorKind::NotFound,
            "initial-load fixture must never replace an existing file"
        );
    }
    let saved = AssistantConfig {
        enabled: true,
        connection: Some(ModelConnection {
            scope: ModelScope::Local,
            protocol: ModelProtocol::Ollama,
            endpoint: "http://127.0.0.1:11434".into(),
            model: "synthetic-initial-load-model".into(),
            api_key_env: None,
        }),
        ..Default::default()
    };
    let store = AssistantConfigStore::new(assistant_path.clone()).unwrap();
    assert!(store.load().unwrap().is_none());
    store.save(&saved).unwrap();

    // Leave the real asynchronous Load unpolled until conversation IME owns
    // the editor, even if the file worker has already completed its read.
    app.open_assistant(events);
    assert!(app.assistant_settings.as_ref().unwrap().is_busy());
    assert!(app.assistant_model_config == AssistantConfig::default());
    let window = focus_composer(app, events);
    app.window_event(events, window, WindowEvent::Ime(Ime::Enabled));
    app.window_event(
        events,
        window,
        WindowEvent::Ime(Ime::Commit("Please ".into())),
    );
    // Even a stale queued Send cannot replace the storage notice, clear
    // the composer, open a provider or arrange an automatic retry.
    let control_status = app.panel.as_ref().unwrap().assistant_control.status;
    app.assistant.as_mut().unwrap().assistant_request =
        Some(AssistantRequest::Prepare("Please ".into()));
    app.handle_assistant_request();
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.status,
        control_status
    );
    assert!(app.assistant_model.is_none());
    app.window_event(
        events,
        window,
        WindowEvent::Ime(Ime::Preedit("拼".into(), Some((0, 3)))),
    );
    assert_eq!(composer(app), "Please ");
    wait_settings(app, before);
    assert!(app.assistant_model_config == saved);
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.status,
        control_status
    );
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings loaded"
    );
    assert!(
        app.assistant
            .as_ref()
            .unwrap()
            .assistant_view
            .as_ref()
            .unwrap()
            .is_composing(),
        "initial settings completion must preserve conversation preedit"
    );
    assert_eq!(composer(app), "Please ");
    assert!(app.assistant_model.is_none());
    assert!(app.assistant.as_ref().unwrap().assistant_request.is_none());
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.plan_label(),
        None
    );
    assert_main(app, before);

    let enter = PhysicalKey::Code(KeyCode::Enter);
    app.assistant
        .as_mut()
        .unwrap()
        .handle_assistant_key(enter, ElementState::Pressed, false, None);
    assert!(app.assistant.as_ref().unwrap().assistant_request.is_none());
    app.window_event(
        events,
        window,
        WindowEvent::Ime(Ime::Commit("拼音输入".into())),
    );
    app.assistant
        .as_mut()
        .unwrap()
        .handle_assistant_key(enter, ElementState::Pressed, true, None);
    assert!(app.assistant.as_ref().unwrap().assistant_request.is_none());
    app.assistant.as_mut().unwrap().handle_assistant_key(
        enter,
        ElementState::Released,
        false,
        None,
    );
    assert!(app.assistant.as_ref().unwrap().assistant_request.is_none());
    assert_eq!(composer(app), "Please 拼音输入");
    app.assistant
        .as_mut()
        .unwrap()
        .handle_assistant_key(enter, ElementState::Pressed, false, None);
    // Inspect and discard the request: this regression must never dispatch to
    // the enabled synthetic endpoint or create a provider/proposal.
    assert!(matches!(
        app.assistant.as_mut().unwrap().assistant_request.take(),
        Some(AssistantRequest::Prepare(text)) if text == "Please 拼音输入"
    ));
    assert!(app.assistant_model.is_none());
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.plan_label(),
        None
    );
    assert_main(app, before);

    app.close_assistant();
    app.assistant_settings = None;
    app.assistant_model_config = AssistantConfig::default();
    store.clear().unwrap();
    drop(store);
    for path in [&ime_path, &assistant_path] {
        assert_eq!(
            std::fs::symlink_metadata(path).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
    }
    assert!(std::fs::symlink_metadata(&lock_path).unwrap().is_file());
    std::fs::remove_file(lock_path).unwrap();
    assert_main(app, before);
}

fn clicking_the_active_composer_preserves_ime_until_commit(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    before: &MainEditing,
) {
    for rejected in [false, true] {
        app.open_assistant(events);
        wait_settings(app, before);
        let window = focus_composer(app, events);
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Commit("Keep this chat draft ".into())),
        );
        let preedit = if rejected {
            "x".repeat(513)
        } else {
            "拼".into()
        };
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Preedit(preedit, Some((3, 3)))),
        );
        let status = app.panel.as_ref().unwrap().assistant_control.status;
        let state = app.assistant.as_mut().unwrap();
        assert!(state.assistant_view.as_ref().unwrap().is_composing());
        present(state, PhysicalSize::new(640, 520));
        let rect = state
            .assistant_view
            .as_ref()
            .unwrap()
            .test_action_rect(AssistantUiAction::FocusComposer)
            .unwrap();
        // This is a click on the current editor, with no synthetic focus
        // transition and no IME Commit/Disabled event between press/release.
        click(
            app,
            events,
            window,
            [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0],
        );
        let composing_after_click = app
            .assistant
            .as_ref()
            .unwrap()
            .assistant_view
            .as_ref()
            .unwrap()
            .is_composing();
        let enter = PhysicalKey::Code(KeyCode::Enter);
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Pressed,
            false,
            None,
        );
        // Inspect and discard any unexpected request before owner dispatch;
        // the regression must never construct a provider or send chat text.
        let request = app.assistant.as_mut().unwrap().assistant_request.take();
        assert!(
            request.is_none(),
            "clicking the active composer must not turn an IME-owned Enter into Send; rejected={rejected}"
        );
        assert!(composing_after_click, "rejected={rejected}");
        assert_eq!(composer(app), "Keep this chat draft ");
        assert!(app.assistant_model.is_none());
        assert_eq!(app.panel.as_ref().unwrap().assistant_control.status, status);
        assert!(
            app.panel
                .as_ref()
                .unwrap()
                .assistant_control
                .plan_label()
                .is_none()
        );
        assert!(
            app.assistant
                .as_ref()
                .unwrap()
                .assistant_view
                .as_ref()
                .unwrap()
                .test_last_message()
                .is_none()
        );
        assert_main(app, before);

        app.window_event(events, window, WindowEvent::Ime(Ime::Commit("拼音".into())));
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Pressed,
            true,
            None,
        );
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Released,
            false,
            None,
        );
        assert!(app.assistant.as_ref().unwrap().assistant_request.is_none());
        assert_eq!(composer(app), "Keep this chat draft 拼音");
        assert!(app.assistant_model.is_none());
        assert_main(app, before);
        app.close_assistant();
    }
}

fn local_panel_and_assistant_keep_separate_carets(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    before: &MainEditing,
) {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use x11rb::protocol::xproto::{ConnectionExt, InputFocus, MapState};

    let panel = app.panel.as_mut().unwrap();
    let main = panel.window.id();
    let original = (panel.chrome.caret_index, panel.runs_without_window_focus);
    panel.chrome.caret_index = 3;
    panel.runs_without_window_focus = true;
    panel.window.set_visible(true);
    let RawWindowHandle::Xlib(handle) = panel.window.window_handle().unwrap().as_raw() else {
        panic!("requires the private X11 surface");
    };
    let (connection, _) = x11rb::connect(None).unwrap();
    let xid = handle.window as u32;
    let wait_mapped = |window| {
        let deadline = Instant::now() + Duration::from_secs(1);
        while connection
            .get_window_attributes(window)
            .unwrap()
            .reply()
            .unwrap()
            .map_state
            != MapState::VIEWABLE
        {
            assert!(Instant::now() < deadline, "window did not map");
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    wait_mapped(xid);
    app.panel_visible = true;
    app.window_event(events, main, WindowEvent::Focused(true));
    let switch = |app: &mut PanelApp, id: WindowId| {
        for edge in [ElementState::Pressed, ElementState::Released] {
            app.switch_editor_key(events, id, edge, false);
        }
    };
    app.window_event(
        events,
        main,
        WindowEvent::Ime(Ime::Preedit("字".into(), None)),
    );
    switch(app, main);
    assert!(app.assistant.is_none());
    app.window_event(events, main, WindowEvent::Ime(Ime::Disabled));
    app.switch_editor_key(events, main, ElementState::Pressed, true);
    app.switch_editor_key(events, main, ElementState::Released, false);
    assert!(app.assistant.is_none());
    app.switch_editor_key(events, main, ElementState::Pressed, false);
    app.window_event(events, main, WindowEvent::Focused(false));
    app.window_event(events, main, WindowEvent::Focused(true));
    app.switch_editor_key(events, main, ElementState::Released, false);
    assert!(app.assistant.is_none());

    switch(app, main);
    assert!(app.assistant_switch.is_some());
    app.focus_mapped_assistant(Instant::now() + Duration::from_secs(2));
    assert!(
        app.assistant_switch.is_none(),
        "late map must not raise a window"
    );
    wait_settings(app, before);
    // Deliberately reverse the two WM notifications in both directions.
    let assistant = focus_composer(app, events);
    assert!(!app.panel.as_ref().unwrap().text_input.ime_allowed());
    app.window_event(
        events,
        main,
        WindowEvent::Ime(Ime::Commit("late main".into())),
    );
    app.window_event(events, main, WindowEvent::Focused(false));
    app.window_event(
        events,
        assistant,
        WindowEvent::Ime(Ime::Commit("助手🙂".into())),
    );
    assert_main(app, before);
    app.window_event(
        events,
        assistant,
        WindowEvent::Ime(Ime::Preedit("旧".into(), None)),
    );
    app.switch_editor_key(events, assistant, ElementState::Pressed, false);
    assert!(app.assistant_switch.is_none());
    app.window_event(events, assistant, WindowEvent::Ime(Ime::Disabled));
    // The assistant's IME can publish its own composition before committing
    // it. A subscription must observe that frame without replacing the local
    // seed or turning the independent panel into a native candidate popup.
    let panel = app.panel.as_mut().unwrap();
    let mut frame = NativeComposition {
        host: "00000000-0000-0000-0000-000000000092".into(),
        context: 90,
        revision: 1,
        focused: true,
        private: false,
        cursor: None,
        language: "zh".into(),
        seed: "zhushou".into(),
        selected: 0,
        candidates: vec![],
    };
    panel.receive_native_frame(Some(frame.clone()));
    assert!(
        !panel.native.showing,
        "assistant preedit took over the local draft"
    );
    assert_eq!(panel.native.frame.as_ref().unwrap().revision, 1);
    frame.revision += 1;
    frame.seed.clear();
    panel.receive_native_frame(Some(frame.clone()));
    assert!(!panel.native.showing);
    assert_main(app, before);
    for gate in ["native", "compact", "hidden", "auto"] {
        app.panel.as_mut().unwrap().native.showing = gate == "native";
        app.panel.as_mut().unwrap().chrome.compact_mode = gate == "compact";
        app.panel_visible = gate != "hidden";
        app.native_auto_shown = gate == "auto";
        app.switch_editor_key(events, assistant, ElementState::Pressed, false);
        assert!(app.assistant_switch.is_none(), "{gate}");
    }
    app.native_auto_shown = false;
    // A delayed Focused notification alone must not authorize taking the
    // keyboard back. Xvfb has no WM, so give the source real server focus.
    let source = &app.assistant.as_ref().unwrap().window;
    let RawWindowHandle::Xlib(handle) = source.window_handle().unwrap().as_raw() else {
        panic!("expected the private X11 assistant");
    };
    let aux = handle.window as u32;
    wait_mapped(aux);
    let focus = || connection.get_input_focus().unwrap().reply().unwrap().focus;
    let original_focus = focus();
    assert_ne!(original_focus, aux);
    let panel = app.panel.as_mut().unwrap();
    assert!(
        panel
            .text_focus
            .request_from_auxiliary(&panel.window, source, true)
            .is_err()
    );
    assert_eq!(focus(), original_focus);
    let give_focus = |window| {
        connection
            .set_input_focus(InputFocus::PARENT, window, x11rb::CURRENT_TIME)
            .unwrap()
            .check()
            .unwrap();
    };
    give_focus(aux);
    let panel_above = || {
        let root = connection.query_tree(xid).unwrap().reply().unwrap().root;
        let children = connection
            .query_tree(root)
            .unwrap()
            .reply()
            .unwrap()
            .children;
        let index = |id| children.iter().position(|window| *window == id).unwrap();
        index(xid) > index(aux)
    };
    switch(app, assistant);
    assert!(panel_above(), "an overlapping assistant hid the panel");
    assert_eq!(
        connection.get_input_focus().unwrap().reply().unwrap().focus,
        xid
    );
    app.window_event(events, main, WindowEvent::Focused(true));
    assert!(!app.assistant.as_ref().unwrap().text_input.ime_allowed());
    app.window_event(
        events,
        assistant,
        WindowEvent::Ime(Ime::Commit("late assistant".into())),
    );
    app.window_event(events, assistant, WindowEvent::Focused(false));
    assert_eq!(composer(app), "助手🙂");
    assert_eq!(app.panel.as_ref().unwrap().chrome.caret_index, 3);
    assert!(app.panel.as_ref().unwrap().text_input.ime_allowed());
    assert_main(app, before);
    app.panel
        .as_mut()
        .unwrap()
        .text_focus
        .focus_auxiliary(&app.assistant.as_ref().unwrap().window);
    assert_eq!(focus(), aux);
    app.switch_editor_key(events, main, ElementState::Pressed, false);
    app.window_event(events, assistant, WindowEvent::Focused(true));
    assert!(!panel_above(), "a second handoff hid the assistant");
    app.window_event(events, main, WindowEvent::Focused(true));
    app.switch_editor_key(events, main, ElementState::Released, false);
    assert!(
        app.assistant_switch.is_none(),
        "old key release survived a round trip"
    );
    for changed in [false, true] {
        give_focus(xid);
        let panel = app.panel.as_mut().unwrap();
        panel.chrome.input_modes_expanded = false;
        panel.chrome.blur_input();
        panel.refresh_composition_candidates();
        present(panel, PhysicalSize::new(900, 480));
        assert!(panel.local_keyboard_choice_presented(0));
        switch(app, main);
        // A new surface may report initial inactivity before its first FocusIn.
        app.window_event(events, assistant, WindowEvent::Focused(false));
        give_focus(aux);
        app.window_event(events, main, WindowEvent::Focused(false));
        app.window_event(events, assistant, WindowEvent::Focused(true));
        if changed {
            // Even returning to identical labels must not revive a stale mode.
            let panel = app.panel.as_mut().unwrap();
            panel.chrome.seed_text.push('x');
            panel.refresh_composition_candidates();
            panel.chrome.seed_text.pop();
            panel.refresh_composition_candidates();
        }
        switch(app, assistant);
        assert_eq!(focus(), xid);
        app.window_event(events, assistant, WindowEvent::Focused(false));
        for _ in 0..2 {
            app.window_event(events, main, WindowEvent::Focused(true));
            let panel = app.panel.as_ref().unwrap();
            assert_eq!(panel.chrome.input_focused, changed, "changed={changed}");
            assert_eq!(panel.text_input.ime_allowed(), changed);
            assert_eq!(panel.chrome.caret_index, 3);
            assert_main(app, before);
        }
    }
    switch(app, main);
    assert_eq!(app.assistant.as_ref().unwrap().window.id(), assistant);
    assert_eq!(composer(app), "助手🙂");
    app.close_assistant();

    // Open from the same visible toolbar target a touchscreen uses. Merely
    // opening must not transfer any panel text or start a conversation.
    let panel = app.panel.as_mut().unwrap();
    present(panel, PhysicalSize::new(900, 480));
    let button = panel
        .last_scene
        .as_ref()
        .unwrap()
        .interactive_targets
        .iter()
        .find(|target| target.kind == InteractionKind::OpenAssistant)
        .unwrap()
        .rect;
    click(
        app,
        events,
        main,
        [button[0] + button[2] / 2., button[1] + button[3] / 2.],
    );
    wait_settings(app, before);
    assert_eq!(composer(app), "");
    assert!(app.assistant.as_ref().unwrap().assistant_editor_focused());
    let panel = app.panel.as_mut().unwrap();
    present(panel, PhysicalSize::new(900, 480));
    let insert = strip_point(panel, "Insert into chat");
    let mouse = crate::assistant_view::PointerSource::Mouse;
    assert!(panel.assistant_strip_press(insert, mouse));
    panel.chrome.seed_text.push('x');
    assert!(panel.assistant_strip_release(insert, mouse).is_none());
    panel.chrome.seed_text.pop();
    assert!(composer(app).is_empty());
    click(app, events, main, insert);
    assert_eq!(composer(app), before.seed);
    assert!(app.assistant.as_ref().unwrap().assistant_request.is_none());
    assert!(app.assistant_model.is_none());
    assert_main(app, before);
    app.close_assistant();

    let panel = app.panel.as_mut().unwrap();
    panel.finish_text_editing();
    panel.set_window_focus(false);
    panel
        .assistant_control
        .own_input(false, panel.native.frame.as_ref());
    frame.revision += 1;
    frame.seed = "late".into();
    panel.receive_native_frame(Some(frame.clone()));
    assert!(!panel.native.showing);
    frame.context += 1;
    frame.revision += 1;
    frame.seed = "external".into();
    panel.receive_native_frame(Some(frame.clone()));
    assert!(
        panel.native.showing,
        "a fresh external context must still wake"
    );
    assert!(
        !app.local_panel_available(),
        "the external draft owns its keys"
    );
    frame.revision += 1;
    frame.seed.clear();
    app.panel
        .as_mut()
        .unwrap()
        .receive_native_frame(Some(frame.clone()));
    assert!(
        app.local_panel_available(),
        "Enter left a parked standalone draft"
    );
    app.native_auto_shown = true;
    assert!(
        !app.local_panel_available(),
        "a popup is not a standalone window"
    );
    app.native_auto_shown = false;
    frame.revision += 1;
    frame.private = true;
    app.panel
        .as_mut()
        .unwrap()
        .receive_native_frame(Some(frame));
    assert!(
        !app.local_panel_available(),
        "private context cannot resume a panel"
    );
    let panel = app.panel.as_mut().unwrap();
    panel.receive_native_frame(None);
    assert!(
        !panel.native_panel_idle(),
        "a disconnect is not a completed edit"
    );
    panel.leave_native_view();
    assert_eq!(panel.chrome.caret_index, 3);
    panel.receive_native_frame(None);
    (panel.chrome.caret_index, panel.runs_without_window_focus) = original;
    panel.window.set_visible(false);
    app.panel_visible = false;
    assert_main(app, before);
}

fn assistant_keyboard_focus_round_trip(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    before: &MainEditing,
) {
    use super::assistant_view::ModelField::{ApiKeyEnv, Endpoint, Model};

    // None of these keys may send chat, save settings or close the window.
    // Inspect each edge before dispatch so a regression cannot contact a model.
    fn tap(state: &mut PanelState, code: KeyCode, modifiers: ModifiersState) {
        state.modifiers = modifiers;
        for edge in [ElementState::Pressed, ElementState::Released] {
            state.handle_assistant_key(PhysicalKey::Code(code), edge, false, None);
            assert!(
                state.assistant_request.is_none(),
                "unexpected request on {modifiers:?} {code:?} {edge:?}"
            );
        }
        state.modifiers = ModifiersState::empty();
    }

    let plain = ModifiersState::empty();
    let shift = ModifiersState::SHIFT;
    let control = ModifiersState::CONTROL;
    let escape = PhysicalKey::Code(KeyCode::Escape);
    let size = PhysicalSize::new(640, 560);
    app.open_assistant(events);
    wait_settings(app, before);
    let window = focus_composer(app, events);
    let state = app.assistant.as_mut().unwrap();
    state.handle_assistant_ime(Ime::Commit("你！".into()));
    tap(state, KeyCode::ArrowLeft, plain);
    tap(state, KeyCode::Enter, shift);
    tap(state, KeyCode::NumpadEnter, shift);
    tap(state, KeyCode::Escape, control);
    tap(state, KeyCode::Escape, shift);

    // Neither half of an Escape gesture can close a different focus session.
    state.handle_assistant_key(escape, ElementState::Pressed, false, None);
    assert!(state.assistant_request.is_none());
    app.window_event(events, window, WindowEvent::Focused(false));
    app.window_event(events, window, WindowEvent::Focused(true));
    let state = app.assistant.as_mut().unwrap();
    state.handle_assistant_key(escape, ElementState::Released, false, None);
    assert!(state.assistant_request.is_none());
    present(state, size);
    tap(state, KeyCode::Tab, control);
    tap(state, KeyCode::Tab, ModifiersState::ALT);
    assert!(!state.assistant_editor_focused());
    assert!(!state.text_input.ime_allowed());
    app.window_event(events, window, WindowEvent::Ime(Ime::Commit("late".into())));
    assert_eq!(composer(app), "你！");
    let state = app.assistant.as_mut().unwrap();
    tap(state, KeyCode::Tab, plain);
    assert!(state.assistant_editor_focused());
    assert!(state.text_input.ime_allowed());
    app.window_event(events, window, WindowEvent::Ime(Ime::Commit("好".into())));
    assert_eq!(composer(app), "你好！");

    click_assistant_action(app, events, AssistantUiAction::ToggleModelSettings);
    let state = app.assistant.as_mut().unwrap();
    present(state, size);
    let field = |state: &PanelState| state.assistant_view.as_ref().unwrap().focused_model_field();
    for (modifier, expected) in [
        (shift, ApiKeyEnv),
        (plain, Endpoint),
        (shift, ApiKeyEnv),
        (shift, Model),
    ] {
        tap(state, KeyCode::Tab, modifier);
        assert_eq!(field(state), Some(expected));
    }
    let backspace = PhysicalKey::Code(KeyCode::Backspace);
    state.handle_assistant_ime(Ime::Commit("xy".into()));
    state.handle_assistant_key(backspace, ElementState::Pressed, false, None);
    state.handle_assistant_key(backspace, ElementState::Pressed, true, None);
    tap(state, KeyCode::Tab, shift);
    assert_eq!(field(state), Some(Endpoint));
    state.handle_assistant_key(backspace, ElementState::Pressed, true, None);
    state.handle_assistant_key(backspace, ElementState::Released, false, None);
    tap(state, KeyCode::Tab, plain);
    state.handle_assistant_ime(Ime::Commit("ab".into()));
    assert_eq!(
        state
            .assistant_view
            .as_ref()
            .unwrap()
            .model_connection_draft()
            .unwrap()
            .endpoint,
        suzaku_map::model::DEFAULT_LOCAL_ENDPOINT,
        "held Backspace crossed fields"
    );
    tap(state, KeyCode::ArrowLeft, plain);
    for expected in [ApiKeyEnv, Endpoint, Model] {
        tap(state, KeyCode::Tab, plain);
        assert_eq!(field(state), Some(expected));
    }
    state.handle_assistant_ime(Ime::Commit("X".into()));
    present(state, size);
    app.window_event(events, window, WindowEvent::Focused(false));
    app.window_event(events, window, WindowEvent::Focused(true));
    let state = app.assistant.as_mut().unwrap();
    present(state, size);
    assert!(!state.assistant_editor_focused());
    state.handle_assistant_ime(Ime::Commit("late".into()));
    tap(state, KeyCode::Tab, plain);
    assert_eq!(field(state), Some(Model));
    state.handle_assistant_ime(Ime::Commit("Y".into()));
    let model = |state: &PanelState| {
        state
            .assistant_view
            .as_ref()
            .unwrap()
            .model_connection_draft()
            .unwrap()
            .model
    };
    assert_eq!(model(state), "aXYb");
    tap(state, KeyCode::Enter, shift);
    for preedit in ["拼".to_owned(), "x".repeat(257)] {
        state.handle_assistant_ime(Ime::Preedit(preedit, Some((3, 3))));
        for key in [KeyCode::Tab, KeyCode::Enter, KeyCode::Escape] {
            tap(state, key, plain);
            assert!(state.assistant_view.as_ref().unwrap().is_composing());
            assert_eq!(field(state), Some(Model));
        }
        state.handle_assistant_ime(Ime::Disabled);
        assert_eq!(model(state), "aXYb");
    }
    tap(state, KeyCode::Escape, shift);
    tap(state, KeyCode::Escape, control);
    assert!(state.assistant_view.as_ref().unwrap().model_settings_open());
    tap(state, KeyCode::Escape, plain);
    assert!(!state.assistant_view.as_ref().unwrap().model_settings_open());
    present(state, size);
    tap(state, KeyCode::Tab, plain);
    state.handle_assistant_ime(Ime::Commit("呀".into()));
    assert_eq!(composer(app), "你好呀！");
    assert!(app.assistant_model.is_none());
    assert!(!app.assistant_settings.as_ref().unwrap().is_busy());
    assert_main(app, before);

    let state = app.assistant.as_mut().unwrap();
    state.handle_assistant_key(escape, ElementState::Pressed, false, None);
    assert!(state.assistant_request.is_none());
    state.handle_assistant_key(escape, ElementState::Released, false, None);
    assert!(matches!(
        state.assistant_request,
        Some(AssistantRequest::Close)
    ));
    app.handle_assistant_request();
    assert!(app.assistant.is_none());
    assert_main(app, before);
}

fn hidden_assistant_editors_preserve_drafts_until_visible(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    before: &MainEditing,
) {
    use super::assistant_view::ModelField;

    fn tap(state: &mut PanelState, code: KeyCode, text: Option<&str>) {
        let key = PhysicalKey::Code(code);
        state.handle_assistant_key(key, ElementState::Pressed, false, text);
        state.handle_assistant_key(key, ElementState::Released, false, None);
    }

    app.open_assistant(events);
    wait_settings(app, before);
    focus_composer(app, events);
    for (editor, submit) in [
        (AssistantUiAction::FocusComposer, AssistantUiAction::Prepare),
        (
            AssistantUiAction::FocusModelField(ModelField::Model),
            AssistantUiAction::ApplyModelSettings,
        ),
    ] {
        let chat = editor == AssistantUiAction::FocusComposer;
        if !chat {
            click_assistant_action(app, events, AssistantUiAction::ToggleModelSettings);
            click_assistant_action(app, events, editor);
        }
        let state = app.assistant.as_mut().unwrap();
        state.handle_assistant_ime(Ime::Commit("dr🙂ft".into()));
        tap(state, KeyCode::Home, None);
        tap(state, KeyCode::ArrowRight, None);
        tap(state, KeyCode::ArrowRight, None);
        tap(state, KeyCode::Delete, None);
        state.handle_assistant_ime(Ime::Preedit("あ".into(), Some((3, 3))));
        tap(state, KeyCode::End, None);
        state.handle_assistant_ime(Ime::Commit("a".into()));
        tap(state, KeyCode::End, None);
        tap(state, KeyCode::ArrowLeft, None);
        tap(state, KeyCode::Backspace, None);
        tap(state, KeyCode::KeyF, Some("f"));
        tap(state, KeyCode::End, None);
        present(state, PhysicalSize::new(640, 560));
        let view = state.assistant_view.as_ref().unwrap();
        assert!(view.test_action_rect(submit).is_some());
        assert!(state.assistant_editor_focused());
        assert!(state.text_input.ime_allowed());
        assert!(view.ime_cursor_rect().unwrap()[2] < 4.0);
        if chat {
            assert_eq!(view.composer(), "draft");
        } else {
            assert_eq!(view.model_connection_draft().unwrap().model, "draft");
        }

        state.handle_assistant_ime(Ime::Preedit("拼".into(), Some((3, 3))));
        assert!(state.assistant_view.as_ref().unwrap().is_composing());
        present(state, PhysicalSize::new(960, 220));
        assert!(!state.text_input.ime_allowed());
        let view = state.assistant_view.as_ref().unwrap();
        assert!(!view.is_composing());
        assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
        assert!(view.composer_rect().is_none());
        assert!(view.test_action_rect(editor).is_none());
        assert!(view.test_action_rect(submit).is_none());
        for enter in [KeyCode::Enter, KeyCode::NumpadEnter] {
            tap(state, enter, None);
            assert!(state.assistant_request.is_none(), "hidden {editor:?}");
        }
        tap(state, KeyCode::Backspace, None);
        tap(state, KeyCode::KeyX, Some("x"));
        state.handle_assistant_ime(Ime::Preedit("拼".into(), Some((3, 3))));
        assert!(!state.assistant_view.as_ref().unwrap().is_composing());
        state.handle_assistant_ime(Ime::Commit("拼音".into()));

        // Reopen the same editor and type without any intervening render.
        // Inspect requests locally, without sending chat or saving settings.
        click_assistant_action(app, events, editor);
        let state = app.assistant.as_mut().unwrap();
        tap(state, KeyCode::KeyA, Some("a"));
        tap(state, KeyCode::KeyB, Some("b"));
        tap(state, KeyCode::Enter, None);
        let request = state.assistant_request.take();
        let view = state.assistant_view.as_ref().unwrap();
        assert_eq!(view.composer(), "draftab");
        if chat {
            assert!(matches!(request, Some(AssistantRequest::Prepare(text)) if text == "draftab"));
        } else {
            assert_eq!(view.model_connection_draft().unwrap().model, "draftab");
            assert!(matches!(
                request,
                Some(AssistantRequest::ModelSettings(
                    AssistantUiAction::ApplyModelSettings
                ))
            ));
        }
        assert!(app.assistant_model.is_none());
        assert_main(app, before);
    }
    app.close_assistant();
}

fn explicit_settings_actions_replace_unapplied_model_fields(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    before: &MainEditing,
) {
    use super::assistant_view::ModelField;
    use suzaku_map::assistant::AssistantConfig;
    use suzaku_map::model::{ModelConnection, ModelProviderConfig};

    let ime_path = std::path::PathBuf::from(std::env::var_os("SUZAKU_IME_CONFIG").unwrap());
    let parent = ime_path.parent().unwrap();
    let assistant_path = parent.join("assistant.json");
    let lock_path = parent.join(".suzaku-assistant-write.lock");
    for path in [&ime_path, &assistant_path, &lock_path] {
        assert_eq!(
            std::fs::symlink_metadata(path).unwrap_err().kind(),
            std::io::ErrorKind::NotFound,
            "explicit-reset fixture must never replace an existing file"
        );
    }
    let input = ModelProviderConfig {
        model: "synthetic-input-model".into(),
        ..Default::default()
    };
    let expected = ModelConnection::from(&input);
    let original_input = app
        .panel
        .as_mut()
        .unwrap()
        .confirmed_model_config
        .replace(input);
    app.open_assistant(events);
    wait_settings(app, before);
    let window = focus_composer(app, events);
    app.window_event(
        events,
        window,
        WindowEvent::Ime(Ime::Commit("Keep this chat draft ".into())),
    );
    let activate = |app: &mut PanelApp, action: AssistantUiAction| {
        let state = app.assistant.as_mut().unwrap();
        present(state, PhysicalSize::new(640, 800));
        let rect = state
            .assistant_view
            .as_ref()
            .unwrap()
            .test_action_rect(action)
            .expect("explicit settings action must be presented");
        click(
            app,
            events,
            window,
            [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0],
        );
    };
    activate(app, AssistantUiAction::UseInputConnection);
    wait_settings(app, before);
    assert!(app.assistant_model_config.connection.as_ref() == Some(&expected));
    activate(app, AssistantUiAction::ToggleModelSettings);
    activate(app, AssistantUiAction::FocusModelField(ModelField::Model));
    app.window_event(
        events,
        window,
        WindowEvent::Ime(Ime::Commit("-unapplied".into())),
    );
    app.window_event(
        events,
        window,
        WindowEvent::Ime(Ime::Preedit("拼".into(), Some((0, 3)))),
    );
    // Copying the same applied identity still replaces the unapplied form.
    activate(app, AssistantUiAction::UseInputConnection);
    wait_settings(app, before);
    let view = app
        .assistant
        .as_ref()
        .unwrap()
        .assistant_view
        .as_ref()
        .unwrap();
    assert!(!view.is_composing());
    assert!(
        view.model_connection_draft().unwrap() == expected,
        "explicit identity copy must replace unapplied fields even when config is unchanged"
    );
    assert_eq!(composer(app), "Keep this chat draft ");
    assert!(!app.assistant_model_config.enabled && !app.assistant_model_config.cloud_consent);
    assert!(app.assistant_model.is_none());
    assert_main(app, before);

    // The same explicit copy must preserve composition owned by the chat.
    activate(app, AssistantUiAction::ToggleModelSettings);
    focus_composer(app, events);
    app.window_event(
        events,
        window,
        WindowEvent::Ime(Ime::Preedit("拼".into(), Some((0, 3)))),
    );
    activate(app, AssistantUiAction::UseInputConnection);
    wait_settings(app, before);
    assert!(
        app.assistant
            .as_ref()
            .unwrap()
            .assistant_view
            .as_ref()
            .unwrap()
            .is_composing()
    );
    assert_eq!(composer(app), "Keep this chat draft ");
    app.window_event(events, window, WindowEvent::Ime(Ime::Commit("拼音".into())));
    activate(app, AssistantUiAction::ToggleModelSettings);
    activate(app, AssistantUiAction::ClearModelSettings);
    activate(app, AssistantUiAction::ClearModelSettings);
    wait_settings(app, before);
    assert!(app.assistant_model_config == AssistantConfig::default());

    for action in [
        AssistantUiAction::ReloadModelSettings,
        AssistantUiAction::ClearModelSettings,
    ] {
        activate(app, AssistantUiAction::FocusModelField(ModelField::Model));
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Commit("never-applied-model".into())),
        );
        assert!(
            app.assistant
                .as_ref()
                .unwrap()
                .assistant_view
                .as_ref()
                .unwrap()
                .model_connection_draft()
                .is_ok()
        );
        activate(app, action);
        if action == AssistantUiAction::ClearModelSettings {
            activate(app, action);
        }
        wait_settings(app, before);
        let view = app
            .assistant
            .as_ref()
            .unwrap()
            .assistant_view
            .as_ref()
            .unwrap();
        assert!(!view.is_composing());
        assert!(
            view.model_connection_draft().is_err(),
            "default reload/clear must restore the empty model field"
        );
        assert!(app.assistant_model_config == AssistantConfig::default());
        assert_eq!(composer(app), "Keep this chat draft 拼音");
        assert!(app.assistant_model.is_none());
        assert_main(app, before);
    }

    app.panel.as_mut().unwrap().confirmed_model_config = original_input;
    app.close_assistant();
    app.assistant_settings = None;
    for path in [&ime_path, &assistant_path] {
        assert_eq!(
            std::fs::symlink_metadata(path).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
    }
    assert!(std::fs::symlink_metadata(&lock_path).unwrap().is_file());
    std::fs::remove_file(lock_path).unwrap();
    assert_main(app, before);
}

fn retired_worker_retries_preserve_conversation_and_status(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    before: &MainEditing,
) {
    use std::sync::{Mutex, mpsc};
    use suzaku_map::assistant::{AssistantConfig, AssistantError, AssistantRuntime};
    use suzaku_map::model::{ModelConnection, ModelProtocol, ModelScope};

    for retirement in ["cancel", "reopen", "timeout"] {
        let reopen = retirement == "reopen";
        let timeout = retirement == "timeout";
        app.open_assistant(events);
        wait_settings(app, before);
        let mut config = AssistantConfig {
            enabled: true,
            connection: Some(ModelConnection {
                scope: ModelScope::Local,
                protocol: ModelProtocol::Ollama,
                endpoint: "http://127.0.0.1:11434".into(),
                model: "synthetic-retired-worker-model".into(),
                api_key_env: None,
            }),
            ..Default::default()
        };
        if timeout {
            config.policy.timeout_ms = 100;
        }
        let (started, entered) = mpsc::sync_channel(1);
        let (release, blocked) = mpsc::sync_channel(1);
        let blocked = Mutex::new(blocked);
        // Block only an injected factory. No provider, socket or model service
        // is constructed, and cancellation cannot free its physical worker.
        app.assistant_model = Some(
            AssistantRuntime::new(
                config.clone(),
                Arc::new(move |_| {
                    started
                        .send(())
                        .map_err(|_| AssistantError::ProviderUnavailable)?;
                    blocked
                        .lock()
                        .unwrap()
                        .recv_timeout(Duration::from_secs(5))
                        .map_err(|_| AssistantError::ProviderUnavailable)?;
                    Err(AssistantError::ProviderUnavailable)
                }),
            )
            .unwrap(),
        );
        app.assistant_model_config = config;
        app.assistant.as_mut().unwrap().assistant_request =
            Some(AssistantRequest::Prepare("Original request".into()));
        app.handle_assistant_request();
        entered.recv_timeout(Duration::from_secs(3)).unwrap();
        assert!(app.assistant_model.as_ref().unwrap().is_pending());

        if timeout {
            let deadline = Instant::now() + Duration::from_secs(3);
            while app.assistant_model.as_ref().unwrap().is_pending() {
                app.poll_assistant();
                assert_main(app, before);
                assert!(Instant::now() < deadline, "model timeout was not reported");
                std::thread::sleep(Duration::from_millis(2));
            }
        } else if reopen {
            app.close_assistant();
            app.open_assistant(events);
        } else {
            app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::Cancel);
            app.handle_assistant_request();
        }
        let status = app.panel.as_ref().unwrap().assistant_control.status;
        assert_eq!(
            status,
            Some(if timeout {
                "Assistant request timed out; execution or billing is unknown"
            } else {
                "Assistant request cancelled; execution or billing is unknown"
            })
        );
        assert!(!app.assistant_model.as_ref().unwrap().is_pending());
        assert!(app.assistant_model.as_ref().unwrap().is_busy());
        let window = focus_composer(app, events);
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Commit("Retry after cancellation".into())),
        );
        let enter = PhysicalKey::Code(KeyCode::Enter);
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Pressed,
            false,
            None,
        );
        app.handle_assistant_request();
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Released,
            false,
            None,
        );
        let retry_status = app.panel.as_ref().unwrap().assistant_control.status;
        let retry_composer = composer(app).to_owned();
        // Release the synthetic blocker before checking the regression so its
        // expected red result never depends on a background cleanup timeout.
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while app.assistant_model.as_ref().unwrap().is_busy() {
            app.poll_assistant();
            assert_main(app, before);
            assert!(Instant::now() < deadline, "retired factory did not drain");
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(
            retry_status, status,
            "a disabled Send shortcut must not replace the retirement status"
        );
        assert_eq!(retry_composer, "Retry after cancellation");
        assert_eq!(app.panel.as_ref().unwrap().assistant_control.status, status);
        assert_eq!(composer(app), "Retry after cancellation");
        assert!(app.assistant_model.as_ref().unwrap().history().is_empty());
        assert!(matches!(entered.try_recv(), Err(mpsc::TryRecvError::Empty)));
        assert_eq!(
            app.panel.as_ref().unwrap().assistant_control.plan_label(),
            None
        );
        assert_main(app, before);
        app.close_assistant();
        app.assistant_model = None;
        app.assistant_model_config = AssistantConfig::default();
    }
}

fn completion_settings_round_trip(app: &mut PanelApp, events: &ActiveEventLoop) {
    use suzaku_map::{ime::settings::ImeSettings, prediction::PredictionOutput};
    let (tray, take_patch) = SystemTray::settings_fixture();
    let mut confirmed = ImeSettings {
        llm_enabled: false,
        ..Default::default()
    };
    app.apply_native_settings(confirmed.clone(), false);
    app.open_assistant(events);
    let before = MainEditing::from(app.panel.as_ref().unwrap());
    wait_settings(app, &before);
    let window = focus_composer(app, events);
    app.tray = Some(tray);
    for (command, choice, readback_after_error) in [
        ("/completion", None, false),
        ("/completion deep", Some("deep"), false),
        ("/completion standard", Some("standard"), false),
        ("/completion standard", Some("standard"), true),
    ] {
        app.assistant.as_mut().unwrap().assistant_request =
            Some(AssistantRequest::Prepare(command.into()));
        app.handle_assistant_request();
        let panel = app.panel.as_mut().unwrap();
        present(panel, PhysicalSize::new(900, 480));
        let point = strip_point(panel, "Review in Assistant");
        let source = crate::assistant_view::PointerSource::Mouse;
        assert!(panel.assistant_strip_press(point, source));
        assert!(matches!(
            panel.assistant_strip_release(point, source),
            Some(crate::assistant::StripAction::Open)
        ));
        let review = panel
            .assistant_control
            .settings_review(&panel.chrome, true)
            .unwrap();
        let state = app.assistant.as_mut().unwrap();
        present(state, PhysicalSize::new(640, 520));
        let [x, y, w, h] = state
            .assistant_view
            .as_ref()
            .unwrap()
            .test_action_rect(AssistantUiAction::ConfirmSettings(review))
            .unwrap();
        assert!(take_patch().is_none());
        click(app, events, window, [x + w / 2., y + h / 2.]);
        let panel = app.panel.as_ref().unwrap();
        assert_eq!(panel.confirmed_completion_mode, confirmed.completion_mode);
        assert!(panel.assistant_control.plan_label().is_none());
        if let Some(mode) = choice {
            assert_eq!(
                take_patch().unwrap().to_json(),
                serde_json::json!({"llm_completion_mode": mode})
            );
            assert_eq!(
                panel.assistant_control.status,
                Some("Saving completion mode")
            );
            if mode == "deep" {
                confirmed.completion_mode = PredictionOutput::SentenceContinuation;
                app.finish_panel_ime_settings(Some(confirmed.clone()), true);
                assert_eq!(
                    app.panel.as_ref().unwrap().assistant_control.status,
                    Some("Deep completion")
                );
            } else {
                // A lost reply can be followed by either no host state or a
                // matching readback. Neither is evidence of a successful write.
                if readback_after_error {
                    confirmed.completion_mode = PredictionOutput::CompleteDraftReplacement;
                }
                app.user_event(
                    events,
                    PanelUserEvent::PanelImeSettingsFinished {
                        settings: readback_after_error.then(|| confirmed.clone()),
                        acknowledged: false,
                    },
                );
                assert_eq!(
                    app.panel.as_ref().unwrap().assistant_control.status,
                    Some("Operation unconfirmed; prepare again")
                );
            }
        } else {
            assert_eq!(panel.assistant_control.status, Some("Standard completion"));
        }
        let panel = app.panel.as_ref().unwrap();
        assert_eq!(panel.chrome.completion_mode, confirmed.completion_mode);
        assert_eq!(panel.confirmed_completion_mode, confirmed.completion_mode);
        assert!(!panel.chrome.completion_pending);
        assert!(!panel.chrome.llm_enabled);
        assert_eq!(MainEditing::from(panel), before);
        app.push_panel_ime_settings();
        assert!(take_patch().is_none());
    }
    app.tray = None;
    language_and_translation_round_trip(app, events, confirmed);
    app.close_assistant();
}

fn click_assistant_action(app: &mut PanelApp, events: &ActiveEventLoop, action: AssistantUiAction) {
    let state = app.assistant.as_mut().unwrap();
    present(state, PhysicalSize::new(640, 560));
    let window = state.window.id();
    let [x, y, w, h] = state
        .assistant_view
        .as_ref()
        .unwrap()
        .test_action_rect(action)
        .unwrap_or_else(|| panic!("expected a visible {action:?}"));
    click(app, events, window, [x + w / 2., y + h / 2.]);
}

fn language_and_translation_round_trip(
    app: &mut PanelApp,
    events: &ActiveEventLoop,
    mut settings: suzaku_map::ime::settings::ImeSettings,
) {
    use crate::assistant_view::QuickGroup;
    use suzaku_map::{
        ime::gpu::{InputMode, TranslationPhase},
        languages::{BuiltinLanguage, translation::TranslationLanguage},
    };
    let (tray, take_language) = SystemTray::language_fixture();
    app.tray = Some(tray);
    let panel = app.panel.as_mut().unwrap();
    panel.native = Default::default();
    let seed = panel.chrome.seed_text.clone();
    let current = settings.language;
    let new = if current == BuiltinLanguage::Japanese {
        BuiltinLanguage::English
    } else {
        BuiltinLanguage::Japanese
    };
    let command = if new == BuiltinLanguage::English {
        "/input en"
    } else {
        "/input ja"
    };
    let composer_before = composer(app).to_owned();
    click_assistant_action(
        app,
        events,
        AssistantUiAction::ChooseGroup(QuickGroup::Input),
    );
    for acknowledged in [false, true] {
        click_assistant_action(app, events, AssistantUiAction::Quick(command));
        let panel = app.panel.as_ref().unwrap();
        let review = panel
            .assistant_control
            .settings_review(&panel.chrome, true)
            .unwrap();
        assert!(take_language().is_none());
        click_assistant_action(app, events, AssistantUiAction::ConfirmSettings(review));
        assert_eq!(take_language(), Some(new));
        assert!(take_language().is_none());
        assert!(app.assistant_language_pending());
        assert_eq!(
            app.panel
                .as_ref()
                .unwrap()
                .engine
                .snapshot()
                .active_language,
            current.id()
        );
        // Unrelated status updates cannot acknowledge a write.
        app.apply_native_settings(settings.clone(), false);
        assert!(app.assistant_language_pending());
        if acknowledged {
            settings.language = new;
        }
        app.finish_assistant_language(new, acknowledged.then_some(settings.clone()), acknowledged);
        assert!(!app.assistant_language_pending());
        let panel = app.panel.as_ref().unwrap();
        assert_eq!(
            panel.assistant_control.status,
            Some(if acknowledged {
                "Input language switched"
            } else {
                "Operation unconfirmed; prepare again"
            })
        );
        assert_eq!(
            panel.engine.snapshot().active_language,
            settings.language.id()
        );
        assert_eq!(panel.chrome.seed_text, seed);
        assert!(!panel.chrome.llm_enabled);
        assert!(take_language().is_none());
    }
    app.tray = None;
    click_assistant_action(
        app,
        events,
        AssistantUiAction::ChooseGroup(QuickGroup::Translation),
    );
    click_assistant_action(app, events, AssistantUiAction::Quick("/translate fr"));
    let panel = app.panel.as_ref().unwrap();
    let review = panel
        .assistant_control
        .settings_review(&panel.chrome, true)
        .unwrap();
    let snapshot = panel.engine.snapshot();
    click_assistant_action(app, events, AssistantUiAction::ConfirmSettings(review));
    let panel = app.panel.as_ref().unwrap();
    assert_eq!(
        panel.assistant_control.status,
        Some("Review the draft in the panel, then choose Translate")
    );
    assert!(app.panel_visible);
    assert_eq!(panel.chrome.active_input_mode, InputMode::Translation);
    assert_eq!(panel.chrome.translation.target, TranslationLanguage::French);
    assert_eq!(panel.chrome.translation.phase, TranslationPhase::Idle);
    assert_eq!(panel.engine.snapshot(), snapshot);
    assert_eq!(panel.chrome.seed_text, seed);
    assert_eq!(composer(app), composer_before);
    println!(
        "PASS: presented language review waits for its own receipt, translation opens without sending"
    );
}

fn conversation_round_trip(app: &mut PanelApp, events: &ActiveEventLoop, before: &MainEditing) {
    use super::assistant_view::ModelField;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use suzaku_map::model::{ModelProtocol, ModelScope};
    app.assistant.as_mut().unwrap().assistant_request =
        Some(AssistantRequest::Prepare(" /draft".into()));
    app.handle_assistant_request();
    assert!(
        app.assistant_model.is_none(),
        "whitespace-prefixed commands must stay local"
    );
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!(
        "http://{}/v1/chat/completions",
        listener.local_addr().unwrap()
    );
    let reply = format!(
        "Review this append proposal.\n{}\nEnd of reply.",
        "English 中文 日常 ".repeat(80)
    );
    let expected_reply = reply.clone();
    let server = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut socket = loop {
            if let Ok((socket, _)) = listener.accept() {
                break socket;
            }
            assert!(
                Instant::now() < deadline,
                "synthetic assistant request missing"
            );
            std::thread::sleep(Duration::from_millis(5));
        };
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        socket
            .set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut wire = Vec::new();
        let mut chunk = [0; 2048];
        let body = loop {
            let count = socket.read(&mut chunk).unwrap();
            assert_ne!(count, 0);
            wire.extend_from_slice(&chunk[..count]);
            assert!(wire.len() < 40 * 1024);
            if let Some(start) = wire.windows(4).position(|w| w == b"\r\n\r\n") {
                let header = std::str::from_utf8(&wire[..start]).unwrap();
                let length: usize = header
                    .lines()
                    .find_map(|line| {
                        line.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|n| n.trim().parse().unwrap())
                    })
                    .unwrap();
                if wire.len() >= start + 4 + length {
                    break wire[start + 4..start + 4 + length].to_vec();
                }
            }
        };
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[1]["content"], "Please prepare an append proposal.");
        assert!(!body.to_string().contains("assistant main draft"));
        assert!(!body.to_string().contains("synthetic preview"));
        let content = serde_json::json!({"message":reply,"proposal":{
            "operation":"suzaku.draft.append", "arguments":{"text":"日常のテスト"}
        }})
        .to_string();
        let response = serde_json::json!({"choices":[{"finish_reason":"stop","message":{
            "role":"assistant","content":content
        }}]})
        .to_string();
        write!(
            socket,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response.len(),
            response
        )
        .unwrap();
    });
    let view = app
        .assistant
        .as_mut()
        .unwrap()
        .assistant_view
        .as_mut()
        .unwrap();
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Endpoint);
    while view.backspace() {}
    assert!(view.append(&endpoint));
    view.cycle_model_protocol(); // Ollama -> OpenAI compatible.
    view.focus_model_field(ModelField::Model);
    assert!(view.append("synthetic-ui-model"));
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ApplyModelSettings,
    ));
    app.handle_assistant_request();
    assert!(!app.assistant_model_config.enabled);
    wait_settings(app, before);
    let connection = app.assistant_model_config.connection.as_ref().unwrap();
    assert_eq!(connection.endpoint, endpoint);
    assert_eq!(connection.scope, ModelScope::Local);
    assert_eq!(connection.protocol, ModelProtocol::OpenAiCompatible);
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ToggleModelEnabled,
    ));
    app.handle_assistant_request();
    assert!(app.assistant_model_config.enabled);
    wait_settings(app, before);
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings saved"
    );
    app.assistant
        .as_mut()
        .unwrap()
        .assistant_view
        .as_mut()
        .unwrap()
        .toggle_model_settings();
    let view = app
        .assistant
        .as_mut()
        .unwrap()
        .assistant_view
        .as_mut()
        .unwrap();
    view.clear_composer_if_matches("/clear");
    let previous = view.composer().to_owned();
    view.clear_composer_if_matches(&previous);
    view.append("Please prepare an append proposal.");
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::Prepare(
        "Please prepare an append proposal.".into(),
    ));
    app.handle_assistant_request();
    assert!(app.assistant_model.as_ref().unwrap().is_pending());
    assert!(
        app.assistant
            .as_ref()
            .unwrap()
            .assistant_view
            .as_ref()
            .unwrap()
            .composer()
            .is_empty()
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.assistant_model.as_ref().unwrap().is_busy() {
        app.poll_assistant();
        assert_main(app, before);
        assert!(Instant::now() < deadline, "assistant completion missing");
        std::thread::sleep(Duration::from_millis(5));
    }
    server.join().unwrap();
    assert_eq!(
        app.assistant
            .as_ref()
            .unwrap()
            .assistant_view
            .as_ref()
            .unwrap()
            .test_last_message(),
        Some(("Assistant", expected_reply.as_str()))
    );
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.plan_label(),
        Some("Append text")
    );
    assert!(
        app.panel
            .as_ref()
            .unwrap()
            .assistant_control
            .plan_preview()
            .unwrap()
            .contains("日常のテスト")
    );
    assert_eq!(app.assistant_model.as_ref().unwrap().history().len(), 2);
    assert_main(app, before);
    // Long accepted replies remain navigable through actual presented controls
    // and keyboard routing, without changing the composer or native draft.
    let window = app.assistant.as_ref().unwrap().window.id();
    app.window_event(events, window, WindowEvent::Focused(true));
    let state = app.assistant.as_mut().unwrap();
    present(state, PhysicalSize::new(640, 520));
    let view = state.assistant_view.as_ref().unwrap();
    assert!(view.page_count() > 2);
    let page = view.page_index();
    assert!(page > 0, "new proposal opens at its own content");
    let previous = view
        .test_action_rect(AssistantUiAction::PreviousPage)
        .unwrap();
    click(
        app,
        events,
        window,
        [
            previous[0] + previous[2] / 2.0,
            previous[1] + previous[3] / 2.0,
        ],
    );
    let state = app.assistant.as_mut().unwrap();
    assert_eq!(
        state.assistant_view.as_ref().unwrap().page_index(),
        page - 1
    );
    present(state, PhysicalSize::new(640, 520));
    state.handle_assistant_key(
        PhysicalKey::Code(KeyCode::PageDown),
        ElementState::Pressed,
        false,
        None,
    );
    state.handle_assistant_key(
        PhysicalKey::Code(KeyCode::PageDown),
        ElementState::Released,
        false,
        None,
    );
    assert_eq!(state.assistant_view.as_ref().unwrap().page_index(), page);
    assert!(state.assistant_view.as_ref().unwrap().composer().is_empty());
    assert_main(app, before);
    // Reloading the identical saved identity retires both dialogue and grants;
    // it never resends the preceding message or changes the IME draft.
    let saved = app.assistant_model_config.clone();
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ReloadModelSettings,
    ));
    app.handle_assistant_request();
    assert!(!app.assistant_model_config.enabled);
    assert!(app.assistant_model.as_ref().unwrap().history().is_empty());
    assert!(
        app.panel
            .as_ref()
            .unwrap()
            .assistant_control
            .plan_label()
            .is_none()
    );
    // The old model proposal was retired synchronously. This new local
    // command belongs to the current window before the read is acknowledged.
    assert!(app.assistant_settings.as_ref().unwrap().is_busy());
    app.assistant.as_mut().unwrap().assistant_request =
        Some(AssistantRequest::Prepare("/draft".into()));
    app.handle_assistant_request();
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.plan_label(),
        Some("Read draft")
    );
    wait_settings(app, before);
    assert!(app.assistant_model_config == saved);
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings loaded"
    );
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.plan_label(),
        Some("Read draft")
    );
    assert_eq!(
        app.panel.as_ref().unwrap().assistant_control.status,
        Some("Proposal ready")
    );
    assert_eq!(
        app.assistant
            .as_ref()
            .unwrap()
            .assistant_view
            .as_ref()
            .unwrap()
            .test_last_message(),
        Some(("You", "/draft"))
    );
    assert!(app.assistant_model.as_ref().unwrap().history().is_empty());
    // The old recipient can be disabled even when a different, unapplied
    // model is visible. That action must save only the applied connection.
    let view = app
        .assistant
        .as_mut()
        .unwrap()
        .assistant_view
        .as_mut()
        .unwrap();
    view.toggle_model_settings();
    view.focus_model_field(ModelField::Model);
    assert!(view.append("-not-applied"));
    assert!(view.can_toggle_model());
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ToggleModelEnabled,
    ));
    app.handle_assistant_request();
    assert!(!app.assistant_model_config.enabled);
    assert!(app.assistant_model.as_ref().unwrap().history().is_empty());
    assert!(
        app.panel
            .as_ref()
            .unwrap()
            .assistant_control
            .plan_label()
            .is_none()
    );
    assert_main(app, before);
    wait_settings(app, before);
    // Inject a stale toggle directly at the owner boundary. Neither the
    // unapplied model nor the previously configured one may be enabled.
    app.assistant.as_mut().unwrap().assistant_request = Some(AssistantRequest::ModelSettings(
        AssistantUiAction::ToggleModelEnabled,
    ));
    app.handle_assistant_request();
    assert!(!app.assistant_model_config.enabled);
    assert!(app.assistant_model_config.connection == saved.connection);
    assert!(!app.assistant_settings.as_ref().unwrap().is_busy());
    let view = app
        .assistant
        .as_mut()
        .unwrap()
        .assistant_view
        .as_mut()
        .unwrap();
    assert!(!view.can_toggle_model());
    assert!(
        view.model_connection_draft()
            .unwrap()
            .model
            .ends_with("-not-applied")
    );
    view.toggle_model_settings();
    assert!(
        view.can_toggle_model(),
        "the conversation controls the applied recipient"
    );
    let store = suzaku_map::assistant::AssistantConfigStore::current().unwrap();
    let config = store.load().unwrap().unwrap();
    assert!(config == app.assistant_model_config);
    let bytes = std::fs::read_to_string(store.path()).unwrap();
    assert!(!bytes.contains("assistant main draft"));
    assert!(!bytes.contains("Please prepare an append proposal"));
    assert!(!bytes.contains("日常のテスト"));

    // Recreate the process-owned model/storage state to exercise persisted
    // restoration through the real window owner, using only the private profile.
    app.close_assistant();
    app.assistant_model = None;
    app.assistant_settings = None;
    app.assistant_model_config = Default::default();
    app.open_assistant(events);
    wait_settings(app, before);
    assert!(app.assistant_model_config == config);
    assert!(composer(app).is_empty());
    assert!(app.assistant_model.is_none());
    let window = app.assistant.as_ref().unwrap().window.id();
    app.window_event(events, window, WindowEvent::Focused(true));
    let state = app.assistant.as_mut().unwrap();
    state
        .assistant_view
        .as_mut()
        .unwrap()
        .toggle_model_settings();
    present(state, PhysicalSize::new(720, 640));
    let window = state.window.id();
    let clear = state
        .assistant_view
        .as_ref()
        .unwrap()
        .test_action_rect(AssistantUiAction::ClearModelSettings)
        .unwrap();
    let point = [clear[0] + clear[2] / 2.0, clear[1] + clear[3] / 2.0];
    click(app, events, window, point);
    assert!(
        store.path().exists(),
        "first clear click must only ask for confirmation"
    );
    present(app.assistant.as_mut().unwrap(), PhysicalSize::new(720, 640));
    assert!(
        app.assistant
            .as_ref()
            .unwrap()
            .last_scene
            .as_ref()
            .unwrap()
            .text_sections
            .iter()
            .flat_map(|section| &section.layouts)
            .any(|layout| layout
                .lines
                .join(" ")
                .contains("Clear assistant configuration?"))
    );
    // A second click in a new focus session must ask again, even if the
    // confirmation had already been drawn at this exact location.
    app.window_event(events, window, WindowEvent::Focused(false));
    app.window_event(events, window, WindowEvent::Focused(true));
    present(app.assistant.as_mut().unwrap(), PhysicalSize::new(720, 640));
    click(app, events, window, point);
    assert!(!app.assistant_settings.as_ref().unwrap().is_busy());
    assert!(app.assistant_model_config == config);
    assert!(std::fs::read_to_string(store.path()).unwrap() == bytes);
    present(app.assistant.as_mut().unwrap(), PhysicalSize::new(720, 640));
    click(app, events, window, point);
    wait_settings(app, before);
    assert_eq!(
        app.assistant_settings.as_ref().unwrap().status(),
        "Assistant settings cleared"
    );
    assert!(!store.path().exists());
    assert!(app.assistant_model_config == Default::default());
    assert_main(app, before);
}

impl ApplicationHandler<PanelUserEvent> for AssistantProbe {
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {
        // This synchronous fixture routes its controlled events explicitly
        // through PanelApp, then exits; backend queue events are not inputs.
    }

    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        let window = Arc::new(events.create_window(panel_window_attributes()).unwrap());
        let mut panel = pollster::block_on(PanelState::new(window)).unwrap();
        panel.chrome.llm_enabled = false;
        panel.engine.configure_prediction(None);
        panel.chrome.ui_language = UiLanguage::English;
        panel.chrome.panel_layout_mode = PanelLayoutMode::FollowCaret;
        panel.chrome.set_seed_text("assistant main draft 猫".into());
        panel.engine.seed("assistant main draft 猫");
        panel.chrome.settings_search_query = "retained settings query".into();
        panel.chrome.settings_category = SettingsCategory::Appearance;
        panel.chrome.settings_open = false;
        panel.chrome.blur_input();
        panel.is_focused = false;
        panel.window.set_visible(false);
        let before = MainEditing::from(&panel);
        let mut app = PanelApp::new(self.proxy.clone(), None);
        app.panel = Some(panel);
        // Never call PanelApp::resumed: it owns tray/service/subscription setup.
        settings_resolution_recovers_only_after_explicit_reload(&mut app, events, &before);
        initial_settings_load_preserves_conversation_ime(&mut app, events, &before);
        clicking_the_active_composer_preserves_ime_until_commit(&mut app, events, &before);
        assistant_keyboard_focus_round_trip(&mut app, events, &before);
        local_panel_and_assistant_keep_separate_carets(&mut app, events, &before);
        hidden_assistant_editors_preserve_drafts_until_visible(&mut app, events, &before);
        explicit_settings_actions_replace_unapplied_model_fields(&mut app, events, &before);
        retired_worker_retries_preserve_conversation_and_status(&mut app, events, &before);
        app.open_assistant(events);
        wait_settings(&mut app, &before);
        assert_main(&app, &before);
        assert!(app.panel.as_ref().unwrap().assistant_control.enabled);
        assert_eq!(
            app.panel.as_ref().unwrap().assistant_control.plan_label(),
            None
        );
        assert!(
            app.assistant.as_ref().unwrap().chrome.seed_text.is_empty(),
            "the auxiliary assistant must not clone the main draft"
        );
        assert!(composer(&app).is_empty());

        let window = focus_composer(&mut app, events);
        app.window_event(events, window, WindowEvent::Ime(Ime::Enabled));
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Preedit("拼".into(), Some((0, 3)))),
        );
        let enter = PhysicalKey::Code(KeyCode::Enter);
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Pressed,
            false,
            None,
        );
        assert!(app.assistant.as_ref().unwrap().assistant_request.is_none());
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Commit("local text".into())),
        );
        // The genuine helper retains Enter until release; an auto-repeat after
        // Commit cannot turn the IME completion into a prepared operation.
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Pressed,
            true,
            None,
        );
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Released,
            false,
            None,
        );
        assert!(app.assistant.as_ref().unwrap().assistant_request.is_none());
        assert_eq!(
            app.panel.as_ref().unwrap().assistant_control.plan_label(),
            None
        );
        assert_eq!(composer(&app), "local text");
        let state = app.assistant.as_mut().unwrap();
        state.modifiers = ModifiersState::CONTROL | ModifiersState::ALT;
        state.handle_assistant_key(
            PhysicalKey::Code(KeyCode::KeyQ),
            ElementState::Pressed,
            false,
            Some("@"),
        );
        state.modifiers = ModifiersState::CONTROL;
        state.handle_assistant_key(
            PhysicalKey::Code(KeyCode::KeyV),
            ElementState::Pressed,
            false,
            Some("not inserted"),
        );
        state.modifiers = ModifiersState::empty();
        assert_eq!(composer(&app), "local text@");
        app.window_event(events, window, WindowEvent::Focused(false));
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Commit("late commit".into())),
        );
        assert_eq!(composer(&app), "local text@");
        app.window_event(events, window, WindowEvent::Focused(true));
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Commit("late before explicit field focus".into())),
        );
        assert_eq!(composer(&app), "local text@");
        assert_main(&app, &before);

        // A candidate shortcut prepares a proposal without taking the
        // unfinished conversation text or editing the main draft.
        click_assistant_action(
            &mut app,
            events,
            AssistantUiAction::ChooseGroup(crate::assistant_view::QuickGroup::Candidates),
        );
        click_assistant_action(&mut app, events, AssistantUiAction::Quick("/adopt"));
        let control = &app.panel.as_ref().unwrap().assistant_control;
        assert_eq!(control.plan_label(), Some("Adopt highlighted candidate"));
        assert_eq!(control.status, Some("Proposal ready"));
        assert!(!control.pending());
        assert_eq!(composer(&app), "local text@");
        assert_main(&app, &before);

        app.close_assistant();
        assert!(app.assistant.is_none());
        assert!(!app.panel.as_ref().unwrap().assistant_control.enabled);
        app.open_assistant(events);
        assert!(composer(&app).is_empty(), "close drops the RAM composer");
        let window = focus_composer(&mut app, events);
        app.window_event(
            events,
            window,
            WindowEvent::Ime(Ime::Commit("/clear".into())),
        );
        app.assistant.as_mut().unwrap().handle_assistant_key(
            enter,
            ElementState::Pressed,
            false,
            None,
        );
        assert!(
            matches!(app.assistant.as_ref().unwrap().assistant_request.as_ref(), Some(AssistantRequest::Prepare(text)) if text == "/clear")
        );
        app.handle_assistant_request();
        assert_eq!(
            app.panel.as_ref().unwrap().assistant_control.plan_label(),
            Some("Clear draft")
        );
        assert_main(&app, &before);
        app.close_assistant();
        assert!(
            app.panel
                .as_ref()
                .unwrap()
                .assistant_control
                .plan_label()
                .is_none()
        );

        // A real presented strip authorizes one READ from a synthetic frame in
        // this private process. The production read path never sends J/IPC.
        app.open_assistant(events);
        app.assistant.as_mut().unwrap().is_focused = false;
        app.refresh_assistant_input_owner();
        let panel = app.panel.as_mut().unwrap();
        panel.is_focused = false;
        let synthetic_frame = NativeComposition {
            host: "b59c20b6-82a7-44a7-87c9-7254f9cfc5de".into(),
            context: 123,
            revision: 41,
            focused: true,
            private: false,
            cursor: None,
            language: "en".into(),
            seed: "synthetic".into(),
            selected: 0,
            candidates: vec![NativeCandidate {
                text: "synthetic preview".into(),
                label: "synthetic preview".into(),
                kind: CandidateKind::Sentence,
                source: CandidateSource::Model,
                weight: 100,
            }],
        };
        panel.assistant_observe_native(Some(&synthetic_frame));
        panel.native.frame = Some(synthetic_frame.clone());
        panel.assistant_control.prepare("/draft").unwrap();
        panel.window.set_visible(true);
        present(panel, PhysicalSize::new(900, 480));
        let point = authorization_point(panel);
        let first = (DeviceId::dummy(), 11);
        panel.interaction.touch_owner = Some(first);
        let second = WindowEvent::Touch(Touch {
            device_id: DeviceId::dummy(),
            phase: TouchPhase::Started,
            location: PhysicalPosition::new(point[0] as f64, point[1] as f64),
            force: None,
            id: 22,
        });
        let (consumed, action) = panel.handle_assistant_strip_event(&second);
        assert!(
            !consumed && action.is_none(),
            "a second contact cannot capture the strip over a base gesture"
        );
        assert!(panel.assistant_pointer_capture.is_none());
        assert_eq!(panel.interaction.touch_owner, Some(first));
        panel.interaction.touch_owner = None;
        let main_window = panel.window.id();
        // Retired geometry cannot authorize the old press, even after the
        // other contact ends. This rejection precedes a new presentation.
        click(&mut app, events, main_window, point);
        assert_eq!(
            app.panel.as_ref().unwrap().assistant_control.plan_label(),
            Some("Read draft")
        );
        assert_ne!(
            app.panel.as_ref().unwrap().assistant_control.status,
            Some("Operation confirmed")
        );
        assert_main(&app, &before);
        let panel = app.panel.as_mut().unwrap();
        present(panel, PhysicalSize::new(900, 480));
        let current_point = authorization_point(panel);
        click(&mut app, events, main_window, current_point);
        assert_eq!(
            app.panel.as_ref().unwrap().assistant_control.status,
            Some("Operation confirmed")
        );
        assert!(
            app.panel
                .as_ref()
                .unwrap()
                .assistant_control
                .plan_label()
                .is_none()
        );
        assert_main(&app, &before);
        // There is just one candidate. The user sees the requested number,
        // while the missing row has no actionable approval rectangle.
        let panel = app.panel.as_mut().unwrap();
        panel.assistant_control.prepare("/adopt 2").unwrap();
        present(panel, PhysicalSize::new(900, 480));
        strip_point(panel, "#2 Adopt candidate");
        let disabled = strip_point(panel, "Candidate unavailable");
        assert!(
            !panel.assistant_strip_press(disabled, crate::assistant_view::PointerSource::Mouse)
        );
        assert_eq!(
            panel.assistant_control.plan_label(),
            Some("Adopt candidate")
        );
        panel.assistant_control.prepare("/adopt").unwrap();
        present(panel, PhysicalSize::new(900, 480));
        strip_point(panel, "#1 Adopt highlighted candidate");
        authorization_point(panel);
        assert!(!panel.assistant_control.pending());
        assert_main(&app, &before);

        for (command, expected) in [
            ("/revision", "41"),
            ("/count", "1"),
            ("/candidates", "1. synthetic preview"),
            ("/selected", "0"),
            ("/mode", "composing"),
            ("/kind 1", "sentence"),
            ("/source 1", "model"),
            ("/weight 1", "100"),
        ] {
            let panel = app.panel.as_mut().unwrap();
            panel.assistant_control.prepare(command).unwrap();
            present(panel, PhysicalSize::new(900, 480));
            let point = authorization_point(panel);
            click(&mut app, events, main_window, point);
            let panel = app.panel.as_ref().unwrap();
            assert_eq!(
                panel.assistant_control.status,
                Some("Operation confirmed"),
                "{command}"
            );
            assert!(panel.assistant_control.plan_label().is_none(), "{command}");
            assert_eq!(
                panel.native.frame.as_ref(),
                Some(&synthetic_frame),
                "{command}"
            );
            assert_eq!(
                app.assistant
                    .as_ref()
                    .unwrap()
                    .assistant_view
                    .as_ref()
                    .unwrap()
                    .test_last_message(),
                Some(("Assistant", expected)),
                "{command}: canonical read result must reach the assistant conversation"
            );
            assert_main(&app, &before);
        }
        conversation_round_trip(&mut app, events, &before);
        app.close_assistant();
        assert!(app.assistant.is_none());
        assert!(!app.panel.as_ref().unwrap().assistant_control.enabled);
        assert_main(&app, &before);
        completion_settings_round_trip(&mut app, events);
        self.completed = true;
        println!(
            "PASS: private assistant surfaces isolate RAM composer, IME/AltGr/late commits, nine one-shot reads, synthetic HTTP conversation/proposals and model revocation; no native subscription, J edit or external model call"
        );
        events.exit();
    }
}
