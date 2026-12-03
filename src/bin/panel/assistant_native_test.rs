//! Private Xvfb surfaces and production event routing. No native subscriptions,
//! tray, key injection, model requests or J edits are started by this fixture.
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

fn present(state: &mut PanelState, size: PhysicalSize<u32>) {
    let _ = state.window.request_inner_size(size);
    let actual = state.window.inner_size();
    assert_eq!(actual, size, "private no-WM viewport must be real");
    state.resize(actual.width, actual.height);
    state
        .render()
        .expect("present the actual assistant/main surface");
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
    assert!(app.assistant.as_ref().unwrap().assistant_composer_focused);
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
    let rect = panel
        .last_scene
        .as_ref()
        .unwrap()
        .text_sections
        .iter()
        .flat_map(|section| &section.layouts)
        .find(|layout| layout.lines.join(" ") == "Authorize once")
        .expect("presented authorization label")
        .bounds;
    [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5]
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
        app.open_assistant(events);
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
        for (command, expected) in [
            ("/revision", "41"),
            ("/count", "1"),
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
        app.close_assistant();
        assert!(app.assistant.is_none());
        assert!(!app.panel.as_ref().unwrap().assistant_control.enabled);
        assert_main(&app, &before);
        self.completed = true;
        println!(
            "PASS: private assistant surfaces isolate RAM composer, IME/AltGr/late commits, preparation, eight presented one-shot reads including indexed metadata, and close cancellation; no native subscription, J edit or model call"
        );
        events.exit();
    }
}
