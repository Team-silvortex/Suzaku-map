//! Assistant completion presentation on private Xvfb surfaces and a synthetic
//! Unix J endpoint. No desktop host, subscription, tray, key injection, model
//! request or system commit is started. The production 350 ms edit deadline is
//! unchanged; GPU presentation happens only outside the pending edit window.
use super::*;
use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::mpsc;
use suzaku_map::ime::companion::{NativeCandidate, NativeComposition, NativeOperation};
use suzaku_map::ime::gpu::{InputMode, InteractionKind, PanelLayoutMode};
use suzaku_map::ui::UiLanguage;
use winit::{dpi::PhysicalSize, event::WindowEvent, platform::x11::EventLoopBuilderExtX11};

#[test]
#[ignore = "requires isolated Xvfb and SUZAKU_PANEL_NATIVE_QA=1"]
fn native_assistant_completion_reconciles_candidate_busy_without_newer_frames() {
    assert_eq!(std::env::var("SUZAKU_PANEL_NATIVE_QA").as_deref(), Ok("1"));
    for variable in [
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "SUZAKU_IME_CONFIG",
        "SUZAKU_LINUX_IME_SOCKET",
    ] {
        let path = PathBuf::from(std::env::var_os(variable).expect("private QA path"));
        assert!(path.starts_with(std::env::temp_dir()) && path != std::env::temp_dir());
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
    let bus = std::env::var("DBUS_SESSION_BUS_ADDRESS").expect("private session bus");
    assert!(bus.starts_with("unix:path=/tmp/") || bus.starts_with("unix:abstract=/tmp/"));
    let mut builder = EventLoop::<PanelUserEvent>::with_user_event();
    builder.with_x11().with_any_thread(true);
    let events = builder.build().unwrap();
    let mut probe = CompletionProbe {
        proxy: events.create_proxy(),
        initialized: false,
        completed: false,
    };
    events.run_app(&mut probe).unwrap();
    assert!(probe.completed);
}

struct CompletionProbe {
    proxy: EventLoopProxy<PanelUserEvent>,
    initialized: bool,
    completed: bool,
}

struct Endpoint {
    path: PathBuf,
    listener: UnixListener,
}

impl Endpoint {
    fn new() -> Self {
        let path = suzaku_map::platform::linux_ime_sync::socket_path().unwrap();
        let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap());
        assert_eq!(path.parent(), Some(runtime.as_path()));
        assert!(!path.exists(), "never replace an existing host socket");
        let listener = UnixListener::bind(&path).unwrap();
        listener.set_nonblocking(true).unwrap();
        Self { path, listener }
    }

    fn accept(&self) -> std::os::unix::net::UnixStream {
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    stream
                        .set_read_timeout(Some(Duration::from_millis(500)))
                        .unwrap();
                    stream
                        .set_write_timeout(Some(Duration::from_millis(500)))
                        .unwrap();
                    return stream;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < until, "private J request missing");
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(error) => panic!("private endpoint failed: {error}"),
            }
        }
    }

    fn assert_no_extra_connection(&self) {
        assert_eq!(
            self.listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock,
            "a logical action must send exactly once"
        );
    }
}

impl Drop for Endpoint {
    fn drop(&mut self) {
        std::fs::remove_file(&self.path).unwrap();
    }
}

fn frame(context: u64) -> NativeComposition {
    NativeComposition {
        host: "b59c20b6-82a7-44a7-87c9-7254f9cfc5de".into(),
        context,
        revision: context * 10,
        focused: true,
        private: false,
        cursor: None,
        language: "en".into(),
        seed: "synthetic".into(),
        selected: 0,
        candidates: (0..13)
            .map(|index| NativeCandidate {
                text: format!("synthetic candidate {index}"),
                label: format!("synthetic candidate {index}"),
                ..Default::default()
            })
            .collect(),
    }
}

fn present(panel: &mut PanelState) {
    let size = PhysicalSize::new(900, 480);
    let _ = panel.window.request_inner_size(size);
    assert_eq!(panel.window.inner_size(), size);
    panel.resize(size.width, size.height);
    panel.render().expect("present private completion surface");
}

fn assert_targets(panel: &mut PanelState, busy: bool) {
    present(panel);
    let scene = panel.last_scene.as_ref().unwrap();
    assert_eq!(
        scene
            .interactive_targets
            .iter()
            .any(|target| matches!(target.kind, InteractionKind::Candidate(_))),
        !busy
    );
    assert_eq!(
        scene
            .interactive_targets
            .iter()
            .any(|target| target.kind == InteractionKind::NativeCandidatePage(true)),
        !busy
    );
    assert!(panel.presented_pointer_scene.is_some());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scenario {
    SubscriptionFirst,
    ReceiptFirst,
    Error,
    Cancel,
    Timeout,
    AlreadyUnconfirmed,
    StaleReceipt,
}

fn exercise(app: &mut PanelApp, endpoint: &Endpoint, scenario: Scenario, context: u64) {
    let original = frame(context);
    let mut receipt = original.clone();
    receipt.revision += 1;
    receipt.selected = 1;
    let mut newer = receipt.clone();
    newer.revision += 1;
    newer.selected = 2;
    let payload = if matches!(scenario, Scenario::Error | Scenario::AlreadyUnconfirmed) {
        b"0".to_vec()
    } else {
        format!("1{}\n", receipt.to_json()).into_bytes()
    };
    let panel = app.panel.as_mut().unwrap();
    panel.receive_native_frame(Some(original.clone()));
    assert!(panel.native.showing);
    assert!(!panel.native_candidates_busy());
    assert_eq!(panel.native.frame.as_ref(), Some(&original));
    assert_targets(panel, false);
    panel.assistant_control.prepare("/select 2").unwrap();
    let before_labels = panel.chrome.sentence_candidates.clone();
    let before_seed = panel.chrome.seed_text.clone();
    let (seen, requests) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    std::thread::scope(|scope| {
        let server = scope.spawn(move || {
            let mut peer = endpoint.accept();
            let mut command = Vec::new();
            Read::by_ref(&mut peer)
                .take(1025)
                .read_to_end(&mut command)
                .unwrap();
            assert!(command.len() <= 1024);
            seen.send(command).unwrap();
            wait.recv_timeout(Duration::from_secs(2)).unwrap();
            let result = peer.write_all(&payload);
            if !matches!(scenario, Scenario::Cancel | Scenario::Timeout) {
                result.unwrap();
            }
        });
        // Enter through the existing owner entry point, without forging a
        // receipt or directly changing the assistant's private session state.
        app.panel.as_mut().unwrap().execute_assistant_proposal();
        assert!(app.panel.as_ref().unwrap().assistant_control.pending());
        let command = requests.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(
            command,
            format!(
                "J{} {} {} N1",
                original.host, original.context, original.revision
            )
            .as_bytes()
        );
        let panel = app.panel.as_mut().unwrap();
        if scenario != Scenario::SubscriptionFirst {
            assert!(panel.chrome.native_candidate_page.unwrap().busy);
            assert!(panel.presented_pointer_scene.is_none());
            assert_eq!(panel.chrome.sentence_candidates, before_labels);
            assert_eq!(panel.chrome.seed_text, before_seed);
        }
        match scenario {
            Scenario::SubscriptionFirst => {
                panel.receive_native_frame(Some(receipt.clone()));
                assert!(panel.chrome.native_candidate_page.unwrap().busy);
            }
            Scenario::StaleReceipt => panel.receive_native_frame(Some(newer.clone())),
            Scenario::Cancel => {
                panel.assistant_control.cancel_proposal();
                assert!(panel.assistant_control.pending(), "cancel must drain first");
                assert!(panel.chrome.native_candidate_page.unwrap().busy);
            }
            Scenario::Timeout => {
                // The fixture withholds the reply beyond the unchanged 350 ms
                // production deadline. Expiration does not retire owner state
                // until its completion is polled, nor prove no edit happened.
                std::thread::sleep(Duration::from_millis(400));
                assert!(
                    panel.assistant_control.pending(),
                    "timeout must drain first"
                );
                assert!(panel.chrome.native_candidate_page.unwrap().busy);
            }
            Scenario::AlreadyUnconfirmed => {
                // A prior poll may already display this exact error while its
                // bounded worker is still occupied. Draining must still repaint.
                panel.assistant_control.status = Some("Operation unconfirmed; prepare again");
            }
            Scenario::ReceiptFirst | Scenario::Error => {}
        }
        release.send(()).unwrap();
        let until = Instant::now() + Duration::from_secs(2);
        while app.panel.as_ref().unwrap().assistant_control.pending() {
            app.poll_assistant();
            assert!(Instant::now() < until, "assistant completion must drain");
            if app.panel.as_ref().unwrap().assistant_control.pending() {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        server.join().unwrap();
    });
    let panel = app.panel.as_mut().unwrap();
    assert!(!panel.native_candidates_busy());
    // The first scenario's decisive pre-fix failure: an equal-revision receipt
    // retires the worker but must also retire the cached presentation barrier.
    assert!(
        !panel.chrome.native_candidate_page.unwrap().busy,
        "{scenario:?}: drained assistant left native candidates disabled"
    );
    let succeeded = matches!(
        scenario,
        Scenario::SubscriptionFirst | Scenario::ReceiptFirst
    );
    assert_eq!(
        panel.assistant_control.status,
        Some(if succeeded {
            "Operation confirmed"
        } else {
            "Operation unconfirmed; prepare again"
        })
    );
    let expected = match scenario {
        Scenario::SubscriptionFirst | Scenario::ReceiptFirst => &receipt,
        Scenario::StaleReceipt => &newer,
        _ => &original,
    };
    assert_eq!(panel.native.frame.as_ref(), Some(expected));
    assert_eq!(panel.chrome.seed_text, expected.seed);
    assert_eq!(panel.chrome.native_candidate_page.unwrap().start, 0);
    assert_eq!(panel.chrome.native_candidate_page.unwrap().total, 13);
    assert_targets(panel, false);
    let status = panel.assistant_control.status;
    let page = panel.chrome.native_candidate_page;
    let labels = panel.chrome.sentence_candidates.clone();
    // An idle poll is idempotent, including the newly presented pointer scene.
    for _ in 0..3 {
        assert!(!app.poll_assistant());
        let panel = app.panel.as_ref().unwrap();
        assert!(panel.presented_pointer_scene.is_some());
        assert_eq!(panel.assistant_control.status, status);
        assert_eq!(panel.chrome.native_candidate_page, page);
        assert_eq!(panel.chrome.sentence_candidates, labels);
        assert_eq!(panel.native.frame.as_ref(), Some(expected));
    }
    endpoint.assert_no_extra_connection();
}

fn other_native_barrier_remains_busy(app: &mut PanelApp, endpoint: &Endpoint) {
    let panel = app.panel.as_mut().unwrap();
    let original = frame(200);
    panel.receive_native_frame(Some(original.clone()));
    let (sender, receiver) = mpsc::sync_channel(1);
    panel.native.sender = Some(sender);
    assert!(panel.native_action(NativeOperation::Select(1)));
    assert!(receiver.try_recv().is_ok());
    assert!(panel.native_candidates_busy());
    assert!(panel.chrome.native_candidate_page.unwrap().busy);
    assert_targets(panel, true);
    for _ in 0..3 {
        app.poll_assistant();
        let panel = app.panel.as_ref().unwrap();
        assert!(!panel.assistant_control.pending());
        assert!(panel.native_candidates_busy());
        assert!(panel.chrome.native_candidate_page.unwrap().busy);
    }
    let panel = app.panel.as_mut().unwrap();
    panel.native_action_finished(
        original.host.clone(),
        original.revision,
        Err("synthetic legacy rejection".into()),
    );
    panel.native.sender = None;
    assert!(!panel.native_candidates_busy());
    assert_targets(panel, false);
    assert_eq!(panel.native.frame.as_ref(), Some(&original));
    assert!(receiver.try_recv().is_err());
    endpoint.assert_no_extra_connection();
}

fn busy_only_refresh_preserves_ink_but_retires_candidate_presses(
    app: &mut PanelApp,
    endpoint: &Endpoint,
) {
    let panel = app.panel.as_mut().unwrap();
    let original = frame(210);
    panel.receive_native_frame(Some(original.clone()));
    assert_targets(panel, false);
    let previous_mode = panel.chrome.active_input_mode;
    panel.chrome.active_input_mode = InputMode::Handwriting;
    panel.chrome.handwriting_strokes = vec![vec![[0.2, 0.3], [0.4, 0.5]]];
    panel.chrome.handwriting_candidates = vec!["retained synthetic ink candidate".into()];
    panel.chrome.handwriting_hint = "retained synthetic ink hint".into();
    panel.last_handwriting_summary = Some("retained synthetic ink summary".into());
    let sampled_at = Instant::now();
    let touch = (winit::event::DeviceId::dummy(), 41);
    panel.interaction.handwriting_dragging = true;
    panel.interaction.handwriting_last_sample = Some(sampled_at);
    panel.interaction.handwriting_last_sample_position = Some([0.4, 0.5]);
    panel.interaction.pressed_interaction = Some(InteractionKind::HandwritingCanvas);
    panel.interaction.press_target_rect = Some([10.0, 20.0, 100.0, 80.0]);
    panel.interaction.press_start_cursor = Some((30.0, 40.0));
    panel.interaction.press_start_instant = Some(sampled_at);
    panel.interaction.touch_owner = Some(touch);
    panel.interaction.last_input_was_touch = true;
    let strokes = panel.chrome.handwriting_strokes.clone();
    let candidates = panel.chrome.handwriting_candidates.clone();
    let hint = panel.chrome.handwriting_hint.clone();
    let summary = panel.last_handwriting_summary.clone();
    let generation = panel.handwriting_generation;
    let seed = panel.chrome.seed_text.clone();
    let page = panel.chrome.native_candidate_page.unwrap();
    // Model the cached busy bit left behind by a just-drained owner. This is a
    // presentation-only transition, not a resize, pointer release or ink action.
    panel.chrome.native_candidate_page.as_mut().unwrap().busy = true;
    assert!(!panel.native_candidates_busy());
    assert!(panel.sync_native_candidate_busy());
    assert!(
        panel.interaction.handwriting_dragging,
        "busy-only candidate refresh must not finish an active handwriting stroke"
    );
    assert_eq!(panel.interaction.handwriting_last_sample, Some(sampled_at));
    assert_eq!(
        panel.interaction.handwriting_last_sample_position,
        Some([0.4, 0.5])
    );
    assert_eq!(
        panel.interaction.pressed_interaction,
        Some(InteractionKind::HandwritingCanvas)
    );
    assert_eq!(panel.interaction.touch_owner, Some(touch));
    assert_eq!(panel.interaction.press_start_instant, Some(sampled_at));
    assert_eq!(panel.interaction.press_start_cursor, Some((30.0, 40.0)));
    assert_eq!(
        panel.interaction.press_target_rect,
        Some([10.0, 20.0, 100.0, 80.0])
    );
    assert_eq!(panel.chrome.handwriting_strokes, strokes);
    assert_eq!(panel.chrome.handwriting_candidates, candidates);
    assert_eq!(panel.chrome.handwriting_hint, hint);
    assert_eq!(panel.last_handwriting_summary, summary);
    assert_eq!(panel.handwriting_generation, generation);
    assert_eq!(panel.chrome.seed_text, seed);
    assert_eq!(panel.chrome.native_candidate_page, Some(page));
    assert_eq!(panel.native.frame.as_ref(), Some(&original));
    assert!(panel.last_scene.is_none() && panel.presented_pointer_scene.is_none());

    // Remove only the synthetic in-progress fixture, without dispatching its
    // release into recognition or starting a model request.
    panel.interaction.handwriting_dragging = false;
    panel.clear_pressed_interaction();
    panel.interaction.touch_owner = None;
    panel.interaction.last_input_was_touch = false;
    panel.chrome.active_input_mode = previous_mode;
    let (sender, receiver) = mpsc::sync_channel(1);
    panel.native.sender = Some(sender);
    for is_touch in [false, true] {
        for kind in [
            InteractionKind::Candidate(1),
            InteractionKind::NativeCandidatePage(true),
        ] {
            assert_targets(panel, false);
            let rect = panel.interaction_rect(kind).unwrap();
            panel.cursor_position = Some((rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0));
            panel.begin_primary_press(is_touch);
            assert_eq!(panel.interaction.pressed_interaction, Some(kind));
            panel.chrome.native_candidate_page.as_mut().unwrap().busy = true;
            assert!(panel.sync_native_candidate_busy());
            assert!(panel.interaction.pressed_interaction.is_none());
            assert!(panel.interaction.press_target_rect.is_none());
            assert!(!panel.interaction.touch_tap_pending);
            assert!(panel.interaction.touch_start_position.is_none());
            assert!(panel.last_scene.is_none() && panel.presented_pointer_scene.is_none());
            panel.complete_primary_release(is_touch);
            assert!(
                receiver.try_recv().is_err(),
                "a retired press must not send"
            );
            assert!(!panel.native_candidates_busy());
            assert_eq!(panel.native.frame.as_ref(), Some(&original));
            assert_eq!(panel.chrome.seed_text, seed);
            assert_eq!(panel.handwriting_generation, generation);
        }
    }
    panel.native.sender = None;
    endpoint.assert_no_extra_connection();
}

impl ApplicationHandler<PanelUserEvent> for CompletionProbe {
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {
        // The fixture drives only its explicit owner entry points. Ambient
        // backend focus/pointer events are not treated as user authorization.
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
        panel.chrome.compact_mode = false;
        panel.chrome.settings_open = false;
        panel.chrome.blur_input();
        panel.is_focused = false;
        assert!(panel.runs_without_window_focus);
        panel.assistant_control.enabled = true;
        panel.window.set_visible(true);
        let mut app = PanelApp::new(self.proxy.clone(), None);
        app.panel = Some(panel);
        // Never call PanelApp::resumed: no live host/subscription/tray setup.
        let endpoint = Endpoint::new();
        for (index, scenario) in [
            Scenario::SubscriptionFirst,
            Scenario::ReceiptFirst,
            Scenario::Error,
            Scenario::Cancel,
            Scenario::Timeout,
            Scenario::AlreadyUnconfirmed,
            Scenario::StaleReceipt,
        ]
        .into_iter()
        .enumerate()
        {
            exercise(&mut app, &endpoint, scenario, 100 + index as u64);
        }
        other_native_barrier_remains_busy(&mut app, &endpoint);
        busy_only_refresh_preserves_ink_but_retires_candidate_presses(&mut app, &endpoint);
        assert!(app.native_sync.is_none() && app.tray.is_none());
        assert!(app.assistant_model.is_none() && app.assistant_settings.is_none());
        drop(app);
        endpoint.assert_no_extra_connection();
        drop(endpoint);
        self.completed = true;
        println!(
            "PASS: seven assistant J completion orders restore candidates, preserve stale-frame rejection, other busy barriers and active ink, and retire old candidate presses; only private synthetic IPC"
        );
        events.exit();
    }
}
