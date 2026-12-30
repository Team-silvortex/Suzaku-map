//! Real GPU surfaces in the opt-in private Xvfb fixture; no keyboard or model I/O.
use super::*;
use std::sync::{Mutex, mpsc};
use suzaku_map::{
    ime::{
        PredictionStatus,
        candidate_mix::{CandidateKind, CandidateSource},
        companion::{NativeCandidate, NativeComposition, NativeDisplayFrame, NativePrediction},
        gpu::{PanelLayoutMode, RenderScene, TextLayout, TextRole, ThemePreset},
    },
    prediction::{
        PredictionCancellation, PredictionCandidate, PredictionError, PredictionOutput,
        PredictionProvider, PredictionRequest, PredictionResponse,
    },
    ui::{PredictionNotice, UiLanguage},
};
use winit::{dpi::PhysicalSize, platform::x11::EventLoopBuilderExtX11};

#[test]
#[ignore = "requires isolated Xvfb and SUZAKU_PANEL_NATIVE_QA=1"]
fn native_prediction_feedback_is_render_local_and_preserves_draft_and_delivery_feedback() {
    assert_eq!(std::env::var("SUZAKU_PANEL_NATIVE_QA").as_deref(), Ok("1"));
    let temporary = std::env::temp_dir();
    for name in [
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "SUZAKU_IME_CONFIG",
    ] {
        let path = std::path::PathBuf::from(std::env::var_os(name).expect("private test path"));
        assert!(path.is_absolute() && path.starts_with(&temporary), "{name}");
        assert_ne!(path, temporary, "a dedicated fixture path is required");
        assert!(
            !path
                .components()
                .any(|part| matches!(part, std::path::Component::ParentDir)),
            "private paths cannot escape the fixture"
        );
        for ancestor in path
            .ancestors()
            .take_while(|ancestor| *ancestor != temporary.as_path())
        {
            match std::fs::symlink_metadata(ancestor) {
                Ok(metadata) => assert!(!metadata.file_type().is_symlink(), "{name}"),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => panic!("cannot inspect the private fixture path: {error}"),
            }
        }
    }
    let display = std::env::var("DISPLAY").expect("isolated X11 display");
    let number = display.split('.').next().unwrap();
    assert!(
        number.starts_with(':'),
        "a local private Xvfb display is required"
    );
    assert_ne!(number, ":0", "the normal desktop is never in scope");
    let mut builder = EventLoop::<PanelUserEvent>::with_user_event();
    builder.with_x11().with_any_thread(true);
    let events = builder.build().unwrap();
    let mut probe = PredictionFeedbackProbe {
        proxy: events.create_proxy(),
        completed: false,
    };
    events.run_app(&mut probe).unwrap();
    assert!(probe.completed);
}

struct PredictionFeedbackProbe {
    proxy: EventLoopProxy<PanelUserEvent>,
    completed: bool,
}

struct ControlledProvider {
    entered: mpsc::Sender<()>,
    reply: Mutex<mpsc::Receiver<PredictionError>>,
}

impl PredictionProvider for ControlledProvider {
    fn predict(
        &self,
        _: &PredictionRequest,
        _: &PredictionCancellation,
    ) -> Result<PredictionResponse, PredictionError> {
        self.entered.send(()).unwrap();
        Err(self
            .reply
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(2))
            .unwrap())
    }
}

fn input_layouts(scene: &RenderScene) -> &[TextLayout] {
    &scene
        .text_sections
        .iter()
        .find(|section| section.role == TextRole::InputLabel)
        .expect("the expanded input panel has its original two-layout header")
        .layouts
}

fn frame(state: &mut PanelState) -> (RenderScene, Vec<render::PanelOverlay>) {
    let snapshot = state.view_snapshot();
    state.current_frame_with_snapshot(&snapshot)
}

fn assert_title(scene: &RenderScene, expected: &str) {
    let layouts = input_layouts(scene);
    assert_eq!(layouts.len(), 2);
    assert!(
        !layouts[0].truncated,
        "the private viewport must show the complete notice"
    );
    assert_eq!(layouts[0].lines.join(""), expected);
    assert!(layouts[0].lines.len() <= 1);
}

fn check_native_prediction(panel: &mut PanelState, brand: &str) {
    let mut display = NativeDisplayFrame {
        composition: NativeComposition {
            host: "00000000-0000-0000-0000-000000000001".into(),
            context: 2,
            revision: 10,
            focused: true,
            private: false,
            cursor: None,
            language: "en".into(),
            seed: "hel".into(),
            selected: 0,
            candidates: vec![NativeCandidate {
                text: "hello".into(),
                label: "hello".into(),
                ..Default::default()
            }],
        },
        prediction: Some(NativePrediction::DeepPending),
    };
    panel.is_focused = false;
    panel.chrome.blur_input();
    panel.receive_native_display(Some(display.clone()));
    assert!(panel.native.showing);
    let ui = panel.chrome.ui_language;
    let (pending, _) = frame(panel);
    assert_title(&pending, &PredictionNotice::DeepWaiting.render(ui));
    assert_eq!(pending.hit_targets.len(), 1);
    assert!(!panel.native_candidates_busy());
    let press = Some(InteractionKind::Candidate(0));
    panel.interaction.pressed_interaction = press;
    display.prediction = Some(NativePrediction::Timeout);
    panel.receive_native_display(Some(display.clone()));
    let (finished, _) = frame(panel);
    assert_title(
        &finished,
        &PredictionNotice::Error(PredictionError::Timeout).render(ui),
    );
    assert_eq!(finished.hit_targets, pending.hit_targets);
    assert_eq!(finished.interactive_targets, pending.interactive_targets);
    assert_eq!(panel.interaction.pressed_interaction, press);
    // Neither a stale update nor a different payload at the same revision
    // may replace this status. A bare ACK must not erase it either.
    for stale in [true, false] {
        let mut old = display.clone();
        old.prediction = Some(NativePrediction::Received);
        if stale {
            old.composition.revision -= 1;
        } else {
            old.composition.candidates[0].text = "help".into();
        }
        panel.receive_native_display(Some(old));
        assert_eq!(panel.native_prediction(), Some(NativePrediction::Timeout));
    }
    panel.receive_native_frame(Some(display.composition.clone()));
    assert_eq!(panel.native_prediction(), Some(NativePrediction::Timeout));
    display.prediction = None;
    panel.receive_native_display(Some(display.clone()));
    assert_title(&frame(panel).0, brand);
    display.prediction = Some(NativePrediction::NoCandidates);
    panel.receive_native_display(Some(display.clone()));
    assert_eq!(
        panel.prediction_notice_for_frame(&panel.chrome),
        Some(PredictionNotice::Error(PredictionError::NoCandidates))
    );
    check_page_numbers(panel, display);
    panel.receive_native_frame(None);
    assert!(panel.native_prediction().is_none());
    assert!(panel.interaction.pressed_interaction.is_none());
}

fn check_page_numbers(panel: &mut PanelState, mut display: NativeDisplayFrame) {
    let ui = panel.chrome.ui_language;
    display.prediction = Some(NativePrediction::Received);
    display.composition.candidates = (0..11)
        .map(|index| NativeCandidate {
            text: format!("hello {index}"),
            // Captions are untrusted. The first local caption even says AI.
            label: format!("hello {index} · AI"),
            source: match index {
                1 | 5 | 9 => CandidateSource::Model,
                _ => CandidateSource::Local,
            },
            kind: if index == 1 {
                CandidateKind::Word
            } else {
                CandidateKind::Sentence
            },
            weight: 90 - index,
        })
        .collect();
    for (selected, number) in [(0, 6), (6, 4), (0, 6)] {
        display.composition.revision += 1;
        display.composition.selected = selected;
        panel.receive_native_display(Some(display.clone()));
        let current = panel.engine.snapshot();
        let (shown, _) = frame(panel);
        assert_title(&shown, &format!("AI 续写 · 按 {number} 采纳"));
        let index = selected + number - 1;
        assert!(
            shown
                .interactive_targets
                .iter()
                .any(|t| t.kind == InteractionKind::Candidate(index))
        );
        assert_eq!(
            panel.chrome.sentence_candidate_source_indices[number - 1],
            index
        );
        assert_eq!(panel.engine.snapshot(), current);
        panel.chrome.native_candidate_list = Some(suzaku_map::ime::gpu::NativeCandidateList::new(
            display
                .composition
                .candidates
                .iter()
                .map(|c| c.label.clone())
                .collect(),
        ));
        let (expanded, _) = frame(panel);
        assert!(expanded.candidate_viewport.is_some());
        assert_title(&expanded, &PredictionNotice::Received.render(ui));
        panel.chrome.native_candidate_list = None;
        assert_title(&frame(panel).0, &format!("AI 续写 · 按 {number} 采纳"));
        let mut stale = panel.chrome.clone();
        stale.sentence_candidate_source_indices.reverse();
        assert_eq!(
            panel.prediction_notice_for_frame(&stale),
            Some(PredictionNotice::Received)
        );
        stale = panel.chrome.clone();
        stale.native_candidate_page.as_mut().unwrap().busy = true;
        assert_eq!(
            panel.prediction_notice_for_frame(&stale),
            Some(PredictionNotice::Received)
        );
        stale = panel.chrome.clone();
        stale.input_modes_expanded = true;
        stale.active_input_mode = suzaku_map::ime::gpu::InputMode::Translation;
        assert_eq!(
            panel.prediction_notice_for_frame(&stale),
            Some(PredictionNotice::Received)
        );
    }
    display.composition.revision += 1;
    display.composition.candidates[5].source = CandidateSource::Local;
    panel.receive_native_display(Some(display.clone()));
    assert_title(&frame(panel).0, "AI 候选 · 按 2 采纳");
    display.composition.revision += 1;
    display.composition.candidates[1].source = CandidateSource::Local;
    panel.receive_native_display(Some(display));
    assert_eq!(
        panel.prediction_notice_for_frame(&panel.chrome),
        Some(PredictionNotice::Received)
    );
    assert!(
        !input_layouts(&frame(panel).0)[0]
            .lines
            .join("")
            .contains("AI")
    );
    assert_eq!(ui, UiLanguage::ChineseSimplified);
}

struct SyntheticContinuation(mpsc::Sender<()>);

impl PredictionProvider for SyntheticContinuation {
    fn predict(
        &self,
        request: &PredictionRequest,
        _: &PredictionCancellation,
    ) -> Result<PredictionResponse, PredictionError> {
        self.0.send(()).unwrap();
        Ok(PredictionResponse::new(
            request,
            vec![PredictionCandidate {
                text: "Please don't publish this until I've approved it.".into(),
                kind: None,
                score_bias: 0.55,
            }],
        ))
    }
}

fn check_standalone_undo(panel: &mut PanelState) {
    use suzaku_map::ime::gpu::InputMode;
    use winit::keyboard::{Key, ModifiersState, NamedKey};
    // The end of the subscription alone never grants the panel ownership.
    panel.leave_native_view();
    assert!(!panel.native.showing && panel.native.frame.is_none());
    let seed = "Please don't publish this until ";
    let (requests, calls) = mpsc::channel();
    panel.chrome.set_seed_text(seed.into());
    panel.chrome.move_caret_to_end();
    panel.chrome.input_modes_expanded = false;
    panel.chrome.blur_input();
    panel.is_focused = true;
    panel.engine.configure_input_prediction(
        None,
        Some(seed),
        Some(Arc::new(SyntheticContinuation(requests))),
        PredictionOutput::SentenceContinuation,
    );
    panel.refresh_composition_candidates();
    calls.recv_timeout(Duration::from_secs(2)).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while panel.engine.prediction_pending() {
        panel.engine.poll_prediction();
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    let ranked = panel.engine.candidates().to_vec();
    let index = ranked
        .iter()
        .position(|c| c.source == CandidateSource::Model)
        .unwrap();
    // A received reply is not an action until the new cards are projected.
    assert_eq!(
        panel.prediction_notice_for_frame(&panel.chrome),
        Some(PredictionNotice::Received)
    );
    panel.refresh_composition_candidates();
    let slot = panel
        .current_sentence_sources()
        .unwrap()
        .iter()
        .position(|&i| i == index)
        .unwrap();
    let title = format!("AI 续写 · 按 {} 采纳", slot + 1);
    panel.chrome.focus_input();
    assert_title(&frame(panel).0, "AI 续写已就绪");
    panel.chrome.blur_input();
    panel.chrome.input_modes_expanded = true;
    assert_title(&frame(panel).0, "AI 续写已就绪");
    let down = Key::Named(NamedKey::ArrowDown);
    panel.chrome.focus_input();
    panel.chrome.active_input_mode = InputMode::Translation;
    assert!(!panel.can_enter_numbered_view());
    panel.handle_editing_key(&down, None, false);
    assert!(panel.chrome.input_focused && panel.chrome.input_modes_expanded);
    panel.chrome.active_input_mode = InputMode::VirtualKeyboard;
    assert_eq!(
        panel
            .interaction_hint(InteractionKind::SeedInput)
            .as_deref(),
        Some("按向下键，再按数字选词。")
    );
    panel.handle_editing_key(&down, None, true);
    assert!(panel.chrome.input_focused && panel.chrome.input_modes_expanded);
    panel.modifiers = ModifiersState::SHIFT;
    panel.handle_editing_key(&down, None, false);
    assert!(panel.chrome.input_focused && panel.chrome.input_modes_expanded);
    panel.modifiers = ModifiersState::empty();
    panel.handle_editing_key(&down, None, false);
    assert!(!panel.chrome.input_focused && !panel.chrome.input_modes_expanded);
    assert_eq!(panel.chrome.seed_text, seed);
    assert!(!panel.local_keyboard_choice_presented(slot));
    native_sync::present_test_frame(panel);
    assert_title(panel.last_scene.as_ref().unwrap(), &title);
    assert!(panel.try_numbered_candidate(slot));
    assert_eq!(panel.chrome.seed_text, ranked[index].text);
    let back = suzaku_map::ime::gpu::InteractionKind::RewindNextToken;
    assert_eq!(
        panel.interaction_hint(back).as_deref(),
        Some("撤回上次补全 · Ctrl+Z")
    );
    let key = Key::Character("z".into());
    panel.modifiers = ModifiersState::CONTROL | ModifiersState::SHIFT;
    assert!(!panel.undo_numbered_completion(&key, false));
    panel.modifiers = ModifiersState::CONTROL;
    assert!(!panel.undo_numbered_completion(&key, true));
    panel.chrome.focus_input();
    assert_eq!(
        panel.interaction_hint(back).as_deref(),
        Some("撤回上次补全")
    );
    assert!(!panel.undo_numbered_completion(&key, false));
    panel.chrome.blur_input();
    panel.is_focused = false;
    assert!(!panel.undo_numbered_completion(&key, false));
    panel.is_focused = true;
    assert!(panel.undo_numbered_completion(&key, false));
    assert!(!panel.undo_numbered_completion(&key, false));
    assert_eq!(panel.engine.candidates(), ranked);
    assert_eq!(panel.engine.prediction_status(), PredictionStatus::Ready);
    assert_eq!(panel.chrome.seed_text, seed);
    assert_eq!(panel.chrome.caret_index, seed.chars().count());
    assert!(panel.engine.snapshot().committed_text.is_empty());
    assert_title(&frame(panel).0, &title);
    assert!(calls.try_recv().is_err());
    panel.engine.configure_prediction(None);
    panel.modifiers = ModifiersState::empty();
}

fn assert_render_only_state(state: &PanelState, feedback: &str, ticks: u8) {
    assert!(state.chrome.prediction_notice.is_none());
    assert_eq!(state.last_commit_feedback.as_deref(), Some(feedback));
    assert_eq!(state.commit_feedback_ticks, ticks);
    let mut settings = state.chrome.clone();
    assert!(!mirror_settings_chrome(&mut settings, &state.chrome));
    assert!(!mirror_settings_chrome(&mut settings, &state.chrome));
    assert!(settings.prediction_notice.is_none());
}

fn assert_notice_ignored_in_surface(state: &mut PanelState) {
    assert!(state.chrome.prediction_notice.is_none());
    let (baseline, overlays) = frame(state);
    assert!(overlays.is_empty());
    state.chrome.prediction_notice =
        Some(PredictionNotice::Error(PredictionError::MissingCredentials));
    let (with_notice, overlays) = frame(state);
    // Settings also uses InputLabel for its search box. Compare the whole
    // surface instead of confusing that shared role with the main title.
    assert_eq!(with_notice, baseline);
    assert!(overlays.is_empty());
    state.chrome.prediction_notice = None;
    state
        .render()
        .expect("present the isolated auxiliary surface");
    assert!(state.chrome.prediction_notice.is_none());
}

impl ApplicationHandler<PanelUserEvent> for PredictionFeedbackProbe {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        let window = Arc::new(
            events
                .create_window(
                    panel_window_attributes().with_inner_size(PhysicalSize::new(900, 500)),
                )
                .unwrap(),
        );
        let mut panel = pollster::block_on(PanelState::new(window)).unwrap();
        panel.engine.configure_prediction(None);
        panel.engine.set_preferences_enabled(false);
        panel.chrome.ui_language = UiLanguage::ChineseSimplified;
        panel.chrome.theme_preset = ThemePreset::Suzaku;
        panel.chrome.panel_layout_mode = PanelLayoutMode::FollowCaret;
        panel.chrome.detected_panel_layout = PanelLayoutMode::FollowCaret;
        panel.chrome.compact_mode = false;
        panel.chrome.settings_open = false;
        panel.chrome.llm_enabled = true;
        panel.chrome.set_seed_text("hel".into());
        panel.chrome.move_caret_to_end();
        panel.native.showing = false;
        panel.native.frame = None;
        panel.is_focused = true;
        panel.chrome.input_focused = true;
        panel.resize(900, 500);
        assert_eq!(panel.window.inner_size(), PhysicalSize::new(900, 500));
        let feedback = "Sent to active app: synthetic retained delivery";
        let ticks = 17;
        panel.last_commit_feedback = Some(feedback.into());
        panel.commit_feedback_ticks = ticks;
        let mut app = PanelApp::new(self.proxy.clone(), None);
        // Never call PanelApp::resumed: that would start tray/native ownership.
        app.panel = Some(panel);
        app.panel_visible = true;
        assert!(app.tray.is_none() && app.native_sync.is_none());

        // Initialize cold GPU/font/dictionary resources before starting the
        // controlled provider's unchanged two-second wait. This fixture checks
        // state transitions, not cold-start rendering performance.
        {
            let panel = app.panel.as_mut().unwrap();
            panel.engine.seed("hel");
            panel.refresh_composition_candidates();
            panel.render().expect("initialize the isolated GPU surface");
            assert_render_only_state(panel, feedback, ticks);
        }

        for error in [
            PredictionError::Timeout,
            PredictionError::MissingCredentials,
        ] {
            let (entered, entered_rx) = mpsc::channel();
            let (reply, reply_rx) = mpsc::channel();
            let panel = app.panel.as_mut().unwrap();
            panel.engine.configure_prediction(None);
            panel.engine.seed("");
            panel
                .engine
                .configure_prediction_provider(Some(Arc::new(ControlledProvider {
                    entered,
                    reply: Mutex::new(reply_rx),
                })));
            panel.engine.seed("hel");
            panel.refresh_composition_candidates();
            entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
            assert_eq!(panel.engine.prediction_status(), PredictionStatus::Pending);
            let snapshot = panel.engine.snapshot();
            let candidates = panel.engine.candidates().to_vec();
            let persisted = app_state::PersistedDisplaySettings::from(&panel.chrome);
            let (pending, pending_overlays) = frame(panel);
            let waiting = PredictionNotice::Waiting.render(panel.chrome.ui_language);
            assert_title(&pending, &waiting);
            assert_eq!(
                pending_overlays.len(),
                1,
                "the delivery overlay retains precedence"
            );
            assert!(!pending_overlays[0].atlas_glyphs.is_empty());
            assert_render_only_state(panel, feedback, ticks);
            panel
                .render()
                .expect("present the actual Pending GPU surface");
            assert_title(panel.last_scene.as_ref().unwrap(), &waiting);

            reply.send(error.clone()).unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            let update = loop {
                let update = prediction_feedback::poll(&mut panel.engine);
                if update.changed() {
                    break update;
                }
                assert!(
                    Instant::now() < deadline,
                    "no failed request feedback update"
                );
                std::thread::sleep(Duration::from_millis(2));
            };
            assert!(update.state_changed && !update.candidates_changed);
            assert_eq!(panel.engine.prediction_error(), Some(&error));
            assert_eq!(
                panel.engine.prediction_status(),
                PredictionStatus::Unavailable
            );
            assert_eq!(panel.engine.snapshot(), snapshot);
            assert_eq!(panel.engine.candidates(), candidates);
            let expected = PredictionNotice::Error(error.clone()).render(panel.chrome.ui_language);
            let (failed, failed_overlays) = frame(panel);
            assert_title(&failed, &expected);
            assert_ne!(expected, waiting);
            assert_eq!(input_layouts(&failed)[1], input_layouts(&pending)[1]);
            assert_eq!(failed.interactive_targets, pending.interactive_targets);
            assert_eq!(failed.hit_targets, pending.hit_targets);
            assert_eq!(failed.labels, pending.labels);
            assert_eq!(failed_overlays.len(), 1);
            assert_eq!(failed_overlays[0].quads, pending_overlays[0].quads);
            assert_eq!(
                failed_overlays[0].atlas_glyphs,
                pending_overlays[0].atlas_glyphs
            );
            assert_eq!(
                app_state::PersistedDisplaySettings::from(&panel.chrome),
                persisted
            );
            assert_render_only_state(panel, feedback, ticks);
            assert!(!prediction_feedback::poll(&mut panel.engine).changed());
            panel
                .render()
                .expect("present the actual failed-request GPU surface");
            assert_title(panel.last_scene.as_ref().unwrap(), &expected);
            assert_render_only_state(panel, feedback, ticks);
        }

        let panel = app.panel.as_mut().unwrap();
        let brand = panel.chrome.ui_language.tr("Suzaku · Input").to_owned();
        panel.native.showing = true;
        let (native, _) = frame(panel);
        assert_title(&native, &brand);
        panel.native.showing = false;
        let private_frame = NativeComposition {
            host: "00000000-0000-0000-0000-000000000001".into(),
            context: 1,
            revision: 1,
            focused: true,
            private: true,
            cursor: None,
            language: "en".into(),
            seed: String::new(),
            selected: 0,
            candidates: Vec::new(),
        };
        // Real frame parsing/receiving, not an invented IPC service or a bool
        // standing in for the focused private context in production rendering.
        let parsed =
            NativeComposition::parse(private_frame.to_json().to_string().as_bytes()).unwrap();
        panel.receive_native_frame(Some(parsed));
        assert!(
            panel
                .native
                .frame
                .as_ref()
                .is_some_and(|frame| frame.focused && frame.private)
        );
        assert!(!panel.native.showing);
        let (private, _) = frame(panel);
        assert_title(&private, &brand);
        panel.receive_native_frame(None);
        assert!(panel.native.frame.is_none());
        check_native_prediction(panel, &brand);
        for (kind, native, report, compact) in [
            (PanelWindowKind::Main, true, false, false),
            (PanelWindowKind::Settings, false, false, false),
            (PanelWindowKind::Main, false, true, false),
            (PanelWindowKind::Main, false, false, true),
        ] {
            assert_eq!(
                prediction_feedback::notice(kind, native, report, compact, &panel.engine),
                None
            );
        }
        panel.chrome.compact_mode = true;
        let (compact, compact_overlays) = frame(panel);
        assert!(compact.text_sections.is_empty());
        assert!(compact_overlays.is_empty());
        panel.chrome.compact_mode = false;
        assert_render_only_state(panel, feedback, ticks);

        let settings_window = Arc::new(
            events
                .create_window(settings_window_attributes(&panel.chrome))
                .unwrap(),
        );
        let mut settings = pollster::block_on(PanelState::new_settings(
            settings_window,
            panel.chrome.clone(),
        ))
        .unwrap();
        assert_notice_ignored_in_surface(&mut settings);
        settings.begin_report_details(
            report_view::ReportSnapshot::InputMethodError("synthetic read-only fixture".into()),
            true,
        );
        assert_notice_ignored_in_surface(&mut settings);
        assert_render_only_state(app.panel.as_ref().unwrap(), feedback, ticks);
        check_standalone_undo(app.panel.as_mut().unwrap());
        println!(
            "PASS: private GPU Pending/error titles stay render-local, retain input/candidates/delivery overlays and respect native/private/settings/report/orb boundaries"
        );
        self.completed = true;
        events.exit();
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}
