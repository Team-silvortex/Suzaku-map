//! Draft handoff tests with real panel state, synthetic acknowledgements and no host connection.
use super::*;
use crate::{PanelChromeState, panel_window_attributes};
use std::time::{Duration, Instant};
use suzaku_map::ime::gpu::{InputMode, VoiceCaptureState};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    platform::x11::EventLoopBuilderExtX11,
    window::WindowId,
};

#[test]
fn continued_deletion_never_postpones_the_first_paint_deadline() {
    let start = Instant::now();
    let mut paint = DeletionPaint::default();
    assert!(!paint.defer(start));
    let due = start + crate::UI_FRAME_INTERVAL / 2;
    for elapsed in [1, 3, 6, 7] {
        assert!(paint.defer(start + Duration::from_millis(elapsed)));
        assert_eq!(paint.next, Some(due));
    }
    assert!(!paint.defer(due));
    assert!(!paint.pending);
    assert!(!paint.defer(due + Duration::from_secs(1)));
}

/// A finite private listener exercises the actual NativeSync Drop path. Its
/// failsafe closes every socket even if a future regression makes join block.
pub(crate) fn assert_workers_cancel_on_shutdown(proxy: EventLoopProxy<PanelUserEvent>) {
    use std::os::{fd::AsRawFd, unix::net::UnixListener};
    use suzaku_map::platform::linux_ipc::Deadline;
    let path = suzaku_map::platform::linux_ime_sync::socket_path().unwrap();
    assert!(path.starts_with(std::env::temp_dir()));
    assert!(!path.exists(), "must not replace an existing host socket");
    {
        let listener = UnixListener::bind(&path).unwrap();
        let sync = start(proxy.clone()).unwrap();
        // The view can outlive the worker. A missing shutdown wake should
        // fail the elapsed-time check rather than hang the fixture.
        let mut view = NativeView::default();
        sync.attach_actions(&mut view);
        let writer = view.action_worker.as_ref().unwrap().clone();
        let (finish, done) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let fixture = std::thread::spawn(move || {
            let (mut peer, _) = listener.accept().unwrap();
            assert_eq!(
                Deadline::new(Duration::from_millis(200))
                    .read_to_end(&mut peer, 1)
                    .unwrap(),
                b"W"
            );
            ready.send(()).unwrap();
            if done.recv_timeout(Duration::from_secs(1)).is_err() {
                writer.unpark();
            }
        });
        started.recv_timeout(Duration::from_secs(1)).unwrap();
        let before = Instant::now();
        drop(sync);
        let elapsed = before.elapsed();
        assert!(!view.enqueue(ActionRequest {
            command: "Q".into(),
            host: "synthetic".into(),
            revision: 0,
        }));
        let _ = finish.send(());
        fixture.join().unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(
            elapsed < Duration::from_millis(250),
            "idle workers failed to exit: {elapsed:?}"
        );
    }
    for full_queue in [true, false] {
        let listener = UnixListener::bind(&path).unwrap();
        listener.set_nonblocking(true).unwrap();
        let queued = if full_queue {
            // SAFETY: this descriptor belongs to the fresh private test listener.
            assert_eq!(unsafe { libc::listen(listener.as_raw_fd(), 0) }, 0);
            Some(
                Deadline::new(Duration::from_millis(200))
                    .connect(&path)
                    .unwrap(),
            )
        } else {
            None
        };
        let (finish, done) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let fixture = std::thread::spawn(move || {
            let mut peers = Vec::new();
            if !full_queue {
                let until = Instant::now() + Duration::from_millis(500);
                while peers.len() < 2 && Instant::now() < until {
                    match listener.accept() {
                        Ok((mut peer, _)) => {
                            let request = Deadline::new(Duration::from_millis(100))
                                .read_to_end(&mut peer, 1)
                                .unwrap();
                            assert!(request == b"W" || request == b"Q");
                            peers.push(peer); // Deliberately withhold both frame and ack.
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(2))
                        }
                        Err(e) => panic!("private accept: {e}"),
                    }
                }
                assert_eq!(peers.len(), 2);
            }
            let _ = ready.send(());
            let _ = done.recv_timeout(Duration::from_millis(500));
            drop(peers);
            drop(listener);
        });
        let sync = start(proxy.clone()).unwrap();
        let mut view = NativeView::default();
        sync.attach_actions(&mut view);
        assert!(view.enqueue(ActionRequest {
            command: "Q".into(),
            host: "synthetic".into(),
            revision: 0,
        }));
        started.recv_timeout(Duration::from_secs(1)).unwrap();
        if full_queue {
            std::thread::sleep(Duration::from_millis(30));
        }
        let before = Instant::now();
        drop(sync);
        let elapsed = before.elapsed();
        let _ = finish.send(());
        fixture.join().unwrap();
        drop(queued);
        std::fs::remove_file(&path).unwrap();
        assert!(
            elapsed < Duration::from_millis(250),
            "shutdown stalled: {elapsed:?}, full_queue={full_queue}"
        );
        println!(
            "PASS: native reader/action workers cancel and join in {elapsed:?}, full_queue={full_queue}"
        );
    }
}

#[test]
#[ignore = "requires isolated Xvfb and SUZAKU_PANEL_NATIVE_QA=1"]
fn native_source_insertions_preserve_drafts_until_acknowledged() {
    assert_eq!(std::env::var("SUZAKU_PANEL_NATIVE_QA").as_deref(), Ok("1"));
    let config = std::env::var_os("XDG_CONFIG_HOME").expect("isolated config");
    assert!(std::path::Path::new(&config).starts_with(std::env::temp_dir()));
    assert!(std::env::var("DISPLAY").unwrap().split('.').next().unwrap() != ":0");
    let mut builder = EventLoop::builder();
    builder.with_x11().with_any_thread(true);
    let event_loop = builder.build().unwrap();
    let mut probe = SourceProbe { completed: false };
    event_loop.run_app(&mut probe).unwrap();
    assert!(probe.completed);
}

struct SourceProbe {
    completed: bool,
}

#[test]
#[ignore = "requires private Xvfb/D-Bus/XDG; run by scripts/test-linux-ci.sh ui"]
fn hidden_panel_wakes_for_new_contexts_after_coalesced_updates() {
    assert_eq!(std::env::var("SUZAKU_PANEL_NATIVE_QA").as_deref(), Ok("1"));
    for key in ["XDG_RUNTIME_DIR", "XDG_CONFIG_HOME", "XDG_DATA_HOME"] {
        assert!(
            std::path::Path::new(&std::env::var_os(key).unwrap()).starts_with(std::env::temp_dir())
        );
    }
    assert_ne!(
        std::env::var("DISPLAY").unwrap().split('.').next().unwrap(),
        ":0"
    );
    let mut builder = EventLoop::<PanelUserEvent>::with_user_event();
    builder.with_x11().with_any_thread(true);
    let events = builder.build().unwrap();
    struct WakeProbe {
        proxy: EventLoopProxy<PanelUserEvent>,
        completed: bool,
    }
    impl ApplicationHandler<PanelUserEvent> for WakeProbe {
        fn resumed(&mut self, events: &ActiveEventLoop) {
            let window = Arc::new(events.create_window(panel_window_attributes()).unwrap());
            let mut panel = pollster::block_on(PanelState::new(window)).unwrap();
            panel.runs_without_window_focus = true;
            panel.is_focused = false;
            panel.chrome.blur_input();
            let mut app = crate::PanelApp::new(self.proxy.clone(), None);
            app.panel = Some(panel);
            app.panel_visible = true;
            let (sender, receiver) = mpsc::sync_channel(1);
            app.panel.as_mut().unwrap().native.sender = Some(sender.clone());
            // Use the real mailbox and event handler, but no desktop/service or
            // action workers. Only the last update survives until the UI wake.
            app.native_sync = Some(NativeSync {
                mailbox: Arc::new(Mutex::new(Mailbox::default())),
                sender,
                stop: Arc::new(AtomicBool::new(false)),
                workers: None,
            });
            let mut frame = keyboard_frame("hel", 1);
            publish_wake_frames(&mut app, events, [Some(frame.clone())]);
            assert!(app.panel.as_ref().unwrap().native.showing);
            app.user_event(events, PanelUserEvent::HidePanel);
            assert_panel_visibility(&app, false);
            frame.revision += 1;
            publish_wake_frames(&mut app, events, [Some(frame.clone())]);
            assert_panel_visibility(&app, false); // Same manually hidden field.

            for restart in [false, true] {
                if restart {
                    frame.host = "22222222-2222-4222-8222-222222222222".into();
                    frame.revision = 1;
                } else {
                    frame.context += 1;
                    frame.revision += 1;
                }
                publish_wake_frames(&mut app, events, [None, Some(frame.clone())]);
                assert!(
                    app.panel_visible,
                    "N22: coalesced new context stayed hidden; restart={restart}"
                );
                assert_panel_visibility(&app, true);
                assert!(app.native_auto_shown);
                assert_eq!(app.panel.as_ref().unwrap().chrome.seed_text, frame.seed);
                assert!(app.native_hidden_context.is_none());
                app.user_event(events, PanelUserEvent::HidePanel);
                assert_panel_visibility(&app, false);
            }

            // A new field is not permission to steal panel/settings focus or to
            // bypass privacy, empty/unfocused input or a focus-taking backend.
            for guard in [
                "panel focus",
                "settings",
                "backend",
                "private",
                "unfocused",
                "empty",
            ] {
                frame.context += 1;
                frame.revision += 1;
                let mut blocked = frame.clone();
                let panel = app.panel.as_mut().unwrap();
                match guard {
                    "panel focus" => panel.is_focused = true,
                    "settings" => panel.chrome.settings_open = true,
                    "backend" => panel.runs_without_window_focus = false,
                    "private" => {
                        blocked.private = true;
                        blocked.seed.clear();
                        blocked.candidates.clear();
                    }
                    "unfocused" => {
                        blocked.focused = false;
                        blocked.seed.clear();
                        blocked.candidates.clear();
                    }
                    "empty" => {
                        blocked.seed.clear();
                        blocked.candidates.clear();
                    }
                    _ => unreachable!(),
                }
                publish_wake_frames(&mut app, events, [Some(blocked)]);
                assert!(!app.panel_visible, "visibility guard bypassed: {guard}");
                let panel = app.panel.as_mut().unwrap();
                panel.is_focused = false;
                panel.chrome.blur_input();
                panel.chrome.settings_open = false;
                panel.runs_without_window_focus = true;
                frame.revision += 1;
                publish_wake_frames(&mut app, events, [Some(frame.clone())]);
                assert_panel_visibility(&app, true);
                assert!(app.native_auto_shown);
                app.user_event(events, PanelUserEvent::HidePanel);
            }

            // Explicit Show clears manual suppression and remains visible after
            // composition ends; automatic visibility still follows composition.
            app.user_event(events, PanelUserEvent::ShowPanel);
            publish_wake_frames(&mut app, events, [None]);
            assert_panel_visibility(&app, true);
            assert!(!app.native_auto_shown);
            app.user_event(events, PanelUserEvent::HidePanel);
            frame.context += 1;
            frame.revision += 1;
            publish_wake_frames(&mut app, events, [Some(frame.clone())]);
            assert_panel_visibility(&app, true);
            assert!(app.native_auto_shown);

            // The last backspace can hide the window after a redraw for an
            // earlier edit was queued. Re-typing must start without old hits.
            let id = app.panel.as_ref().unwrap().window.id();
            app.window_event(events, id, WindowEvent::RedrawRequested);
            assert!(app.native_presentation_target().is_some());
            let mut empty = frame.clone();
            empty.revision += 1;
            empty.seed.clear();
            empty.candidates.clear();
            publish_wake_frames(&mut app, events, [Some(empty)]);
            assert_panel_visibility(&app, false);
            app.window_event(events, id, WindowEvent::RedrawRequested);
            let hidden = app.panel.as_ref().unwrap();
            assert!(
                hidden.last_scene.is_none() && hidden.presented_pointer_scene.is_none(),
                "a queued redraw revived a hidden candidate scene"
            );
            frame.revision += 2;
            publish_wake_frames(&mut app, events, [Some(frame.clone())]);
            assert_panel_visibility(&app, true);
            assert!(app.native_presentation_target().is_none());
            app.window_event(events, id, WindowEvent::RedrawRequested);
            assert_eq!(
                app.native_presentation_target().unwrap().revision,
                frame.revision
            );
            publish_wake_frames(&mut app, events, [None]);
            assert_panel_visibility(&app, false);
            assert_activation_visibility(&mut app, events);
            assert_explicit_interaction_visibility(&mut app, events);
            assert_presentation_requires_visible_rendered_candidates(&mut app, events);
            assert!(
                receiver.try_recv().is_err(),
                "visibility must not send input actions"
            );
            assert_reconnect_retires_native_edits(&mut app, events);
            assert_native_candidate_pages(app.panel.as_mut().unwrap());
            assert_native_list_reflow(app.panel.as_mut().unwrap(), events);
            assert_reading_across_reflow(app.panel.as_mut().unwrap());
            self.completed = true;
            events.exit();
        }

        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    }
    let mut probe = WakeProbe {
        proxy: events.create_proxy(),
        completed: false,
    };
    events.run_app(&mut probe).unwrap();
    assert!(probe.completed);
    println!(
        "PASS: coalesced context/restart wakeups, manual hiding, focus/privacy guards and auto-hide"
    );
    println!(
        "PASS: activation preparation preserves first drafts, manual visibility and focus/privacy guards"
    );
    println!(
        "PASS: explicit gear/settings and seed editing retain visibility across native empty/focus/disconnect updates"
    );
}

fn assert_native_candidate_pages(panel: &mut PanelState) {
    use suzaku_map::ime::companion::{MAX_CANDIDATES, NativeCandidate};
    let receiver = prepare_keyboard(panel);
    let mut frame = keyboard_frame(&format!("{}hel", "earlier text ".repeat(24)), 10);
    frame.candidates = (0..MAX_CANDIDATES)
        .map(|index| {
            let text = format!("{}lo {index}", frame.seed);
            NativeCandidate {
                label: text.clone(),
                text,
                ..Default::default()
            }
        })
        .collect();
    for selected in [0, 5, 6, 17, MAX_CANDIDATES - 1, 1] {
        frame.selected = selected;
        frame.revision += 1;
        let raw = serde_json::to_vec(&frame.to_json()).unwrap();
        panel.receive_native_frame(Some(NativeComposition::parse(&raw).unwrap()));
        let start = selected / 6 * 6;
        let indices = (start..(start + 6).min(MAX_CANDIDATES)).collect::<Vec<_>>();
        assert_eq!(panel.chrome.sentence_candidate_source_indices, indices);
        assert_eq!(panel.chrome.seed_text, frame.seed);
        assert_eq!(panel.chrome.sentence_candidates.len(), indices.len());
        for (index, label) in indices.iter().zip(&panel.chrome.sentence_candidates) {
            assert!(label.ends_with(&format!("hello {index}")), "{label}");
        }
    }
    assert!(receiver.try_recv().is_err());
    // A local pull never selects or commits, even if a previous field had
    // exactly the same draft and labels at the same screen coordinates.
    for (cancel, change_target) in [(true, false), (false, true), (false, false)] {
        present_test_frame(panel);
        let rect = panel
            .interaction_rect(InteractionKind::Candidate(0))
            .unwrap();
        let (x, y) = (rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5);
        panel.cursor_position = Some((x, y));
        panel.begin_primary_press(true);
        panel.cursor_position = Some((x, y + 44.0));
        panel.update_touch_move_stability();
        if cancel {
            panel.cancel_primary_interaction();
        }
        if change_target {
            frame.context += 1;
            frame.revision += 1;
            panel.receive_native_frame(Some(frame.clone()));
            present_test_frame(panel);
        }
        panel.complete_primary_release(true);
        assert_eq!(
            panel.chrome.native_candidate_list.is_some(),
            !cancel && !change_target
        );
        assert!(receiver.try_recv().is_err());
    }
    present_test_frame(panel);
    let view = panel
        .last_scene
        .as_ref()
        .unwrap()
        .candidate_viewport
        .unwrap();
    assert_eq!(view.offset_rows, 0.0);
    assert!(view.max_rows >= 1.0);
    let [x, y, w, h] = panel
        .interaction_rect(InteractionKind::Candidate(0))
        .unwrap();
    panel.cursor_position = Some((x + w * 0.5, y + h * 0.5));
    panel.begin_primary_press(false);
    assert_eq!(
        panel.interaction.pressed_interaction,
        Some(InteractionKind::Candidate(0))
    );
    // A touchpad can deliver a burst before a redraw. Keep the fractions,
    // but neither the original press nor the old cards can survive scrolling.
    for quarter in 1..=3 {
        assert!(panel.scroll_native_candidates(-0.25));
        assert_eq!(
            panel.native_scroll_viewport().unwrap().offset_rows,
            quarter as f32 / 4.0
        );
        assert!(panel.last_scene.is_none());
        assert!(panel.interaction.pressed_interaction.is_none());
    }
    present_test_frame(panel);
    panel.complete_primary_release(false);
    assert!(receiver.try_recv().is_err());
    assert_eq!(panel.chrome.seed_text, frame.seed);
    panel.native_keyboard_edit(Some("p"));
    assert!(panel.chrome.native_candidate_list.is_none());
    assert_eq!(panel.chrome.seed_text, format!("{}p", frame.seed));
    assert!(panel.chrome.sentence_candidates.is_empty());
    assert!(panel.chrome.sentence_candidate_source_indices.is_empty());
    assert!(panel.chrome.native_candidate_page.unwrap().busy);
}

fn assert_native_list_reflow(panel: &mut PanelState, events: &ActiveEventLoop) {
    use suzaku_map::ime::{
        companion::{MAX_CANDIDATES, NativeCandidate},
        gpu::{PANEL_SCALE_MIN, TextRole},
    };
    use winit::event::{DeviceId, TouchPhase};
    let mut frame = keyboard_frame("hel", 11);
    // Short labels share a line. A single full-width line guarantees that
    // even the wider layout needs scrolling, independently of the font.
    frame.candidates = (0..MAX_CANDIDATES)
        .map(|index| NativeCandidate {
            label: if index == 11 {
                "hello class ".repeat(20)
            } else {
                format!("Q{index:02}")
            },
            text: format!("hello class, here is question {index}."),
            ..Default::default()
        })
        .collect();
    let endpoint = |panel: &PanelState, index: usize| {
        let scene = panel.last_scene.as_ref().unwrap();
        let mut labels = scene
            .text_sections
            .iter()
            .filter(|section| section.role == TextRole::CandidatePrimary)
            .flat_map(|s| &s.layouts);
        let (hit, label) = if index == 0 {
            (scene.hit_targets.first(), labels.next())
        } else {
            (scene.hit_targets.last(), labels.next_back())
        };
        let hit = hit.unwrap();
        assert_eq!(hit.index, index);
        assert_eq!(
            label.unwrap().lines,
            [frame.candidates[index].label.as_str()]
        );
        let [x, y, w, h] = hit.rect;
        let center = (x + w * 0.5, y + h * 0.5);
        assert_eq!(
            scene.hit_interaction(center.0, center.1),
            Some(InteractionKind::Candidate(index))
        );
        center
    };
    for mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
        for (index, touch) in [(MAX_CANDIDATES - 1, false), (0, true)] {
            let receiver = prepare_keyboard(panel);
            panel.chrome.panel_layout_mode = mode;
            panel.receive_native_frame(Some(frame.clone()));
            panel.set_window_scale_continuous(1.0);
            present_test_frame(panel);
            panel.toggle_native_candidate_list();
            present_test_frame(panel);
            let wide = panel.size.width;
            let max = panel.native_scroll_viewport().unwrap().max_rows;
            assert!(max > 0.0);
            if index != 0 {
                panel.cursor_position = Some(endpoint(panel, 0));
                assert!(panel.scroll_native_candidates(-max));
                present_test_frame(panel);
            }
            // A pinch must cancel the press even when the dock would
            // otherwise postpone its size change until button release.
            panel.cursor_position = Some(endpoint(panel, index));
            panel.interaction.last_input_was_touch = touch;
            panel.begin_primary_press(touch);
            assert_eq!(
                panel.interaction.pressed_interaction,
                Some(InteractionKind::Candidate(index))
            );
            crate::input::handle_panel_window_event(
                panel,
                events,
                WindowEvent::PinchGesture {
                    device_id: DeviceId::dummy(),
                    delta: -1.0,
                    phase: TouchPhase::Moved,
                },
                false,
            );
            assert!(panel.interaction.pressed_interaction.is_none());
            present_test_frame(panel);
            assert!(panel.size.width < wide);
            panel.complete_primary_release(touch);
            assert!(receiver.try_recv().is_err());

            panel.set_window_scale_continuous(PANEL_SCALE_MIN);
            present_test_frame(panel);
            let view = panel
                .last_scene
                .as_ref()
                .unwrap()
                .candidate_viewport
                .unwrap();
            assert!(view.max_rows > max, "{mode:?} must reflow onto more rows");
            assert_eq!(
                view.offset_rows,
                if index == 0 { 0.0 } else { view.max_rows }
            );
            panel.cursor_position = Some(endpoint(panel, index));
            if index != 0 {
                // After reflow one small reverse scroll must immediately
                // leave the end, even between two presented frames.
                assert!(panel.scroll_native_candidates(0.25));
                assert_eq!(
                    panel.native_scroll_viewport().unwrap().offset_rows,
                    view.max_rows - 0.25
                );
                assert!(panel.scroll_native_candidates(-0.25));
                present_test_frame(panel);
            }
            assert_eq!(panel.native.frame.as_ref(), Some(&frame));
            assert!(receiver.try_recv().is_err());
            panel.begin_primary_press(touch);
            panel.complete_primary_release(touch);
            assert_eq!(
                receiver.try_recv().unwrap().command,
                suzaku_map::platform::linux_ime_sync::action_command(
                    &frame,
                    &NativeOperation::Commit(index)
                )
                .unwrap()
            );
            assert!(receiver.try_recv().is_err());
            println!(
                "PASS: {mode:?} retained choice {index} at {wide} -> {} with a fresh click only",
                panel.size.width
            );
        }
    }
}

fn assert_reading_across_reflow(panel: &mut PanelState) {
    use suzaku_map::ime::{companion::NativeCandidate, gpu::PANEL_SCALE_MIN};
    let mut frame = keyboard_frame("qingwashuwu", 12);
    frame.language = "zh".into();
    frame.candidates = (0..18)
        .map(|i| {
            let label = format!("周五下午三点请到图书馆一楼大厅集合再一起去看第{i:02}场展览");
            NativeCandidate {
                text: format!("{label}。"),
                label,
                ..Default::default()
            }
        })
        .collect();
    let center = |panel: &PanelState, index| {
        let scene = panel.last_scene.as_ref().unwrap();
        let [x, y, w, h] = scene
            .hit_targets
            .iter()
            .find(|hit| hit.index == index)
            .unwrap_or_else(|| panic!("lost {index} from {:?}", scene.hit_targets))
            .rect;
        (x + w * 0.5, y + h * 0.5)
    };
    let top = |panel: &PanelState| panel.last_scene.as_ref().unwrap().hit_targets[0].index;
    for mode in [PanelLayoutMode::FollowCaret, PanelLayoutMode::BottomDock] {
        for (from, to, rows) in [(1.0, PANEL_SCALE_MIN, 3.0), (PANEL_SCALE_MIN, 1.0, 7.0)] {
            let receiver = prepare_keyboard(panel);
            panel.chrome.panel_layout_mode = mode;
            panel.receive_native_frame(Some(frame.clone()));
            panel.set_window_scale_continuous(from);
            present_test_frame(panel);
            panel.toggle_native_candidate_list();
            present_test_frame(panel);
            let origin = top(panel);
            panel.cursor_position = Some(center(panel, origin));
            assert!(panel.scroll_native_candidates(-rows));
            present_test_frame(panel);
            let reading = top(panel);
            assert!(reading > origin);
            panel.set_window_scale_continuous(to);
            present_test_frame(panel);
            println!(
                "Reading {mode:?} {from} -> {to}, first was {reading}, now {}",
                top(panel)
            );
            assert_eq!(center(panel, top(panel)).1, center(panel, reading).1);
            // Sharing a row in the wider view must not replace the original
            // anchor with its neighbour on the way back.
            panel.set_window_scale_continuous(from);
            present_test_frame(panel);
            assert_eq!(top(panel), reading);
            assert_eq!(panel.native.frame.as_ref(), Some(&frame));
            assert!(receiver.try_recv().is_err());
            panel.cursor_position = Some(center(panel, reading));
            panel.begin_primary_press(false);
            panel.complete_primary_release(false);
            assert_eq!(
                receiver.try_recv().unwrap().command,
                suzaku_map::platform::linux_ime_sync::action_command(
                    &frame,
                    &NativeOperation::Commit(reading)
                )
                .unwrap()
            );
            assert!(receiver.try_recv().is_err());
        }
    }
}

fn assert_reconnect_retires_native_edits(app: &mut crate::PanelApp, events: &ActiveEventLoop) {
    app.user_event(events, PanelUserEvent::ShowPanel);
    for ack_first in [true, false] {
        let panel = app.panel.as_mut().unwrap();
        let receiver = prepare_keyboard(panel);
        let local = panel.engine.marked_text().to_owned();
        panel.native_keyboard_edit(Some("l"));
        let first = receiver.try_recv().unwrap();
        assert!(first.command.ends_with(" 10 Thell"));
        panel.native_keyboard_edit(Some("o"));
        panel.native_keyboard_edit(Some(" "));
        panel.native_keyboard_edit(Some("!"));
        assert!(receiver.try_recv().is_err());
        let ack = |app: &mut crate::PanelApp| {
            app.user_event(
                events,
                PanelUserEvent::NativeActionFinished {
                    host: first.host.clone(),
                    revision: first.revision,
                    result: Ok(true),
                },
            );
        };
        if ack_first {
            ack(app);
        }
        // A stalled UI can receive the disconnect and the matching new
        // subscription frame in a single wake, even with the same host.
        publish_wake_frames(app, events, [None, Some(keyboard_frame("hell", 11))]);
        if !ack_first {
            ack(app);
        }
        assert!(
            receiver.try_recv().is_err(),
            "reconnection sent the queued suffix, ack_first={ack_first}"
        );
        let panel = app.panel.as_mut().unwrap();
        assert!(panel.native.pending.is_none());
        assert_eq!(panel.engine.marked_text(), local);
        panel.begin_text_editing();
        assert_eq!(panel.chrome.seed_text, "hello!");
        assert_eq!(panel.engine.marked_text(), "hello!");
        assert!(!panel.native.showing);
        assert!(receiver.try_recv().is_err(), "recovery must stay local");
        panel.finish_text_editing();
    }

    // A semantic key returns its own authoritative frame over a separate
    // channel. Even a matching late reply cannot release queued text.
    let panel = app.panel.as_mut().unwrap();
    let receiver = prepare_keyboard(panel);
    panel.native_keyboard_edit(None);
    let deletion = receiver.try_recv().unwrap();
    assert!(deletion.command.ends_with(" 10 B"));
    panel.native_keyboard_edit(Some("x"));
    let applied = keyboard_frame("he", 11);
    publish_wake_frames(app, events, [None, Some(applied.clone())]);
    app.user_event(
        events,
        PanelUserEvent::NativeKeyboardFinished {
            host: deletion.host,
            revision: deletion.revision,
            result: Ok(applied),
        },
    );
    let panel = app.panel.as_mut().unwrap();
    assert_eq!(panel.chrome.seed_text, "he");
    panel.begin_text_editing();
    assert_eq!(panel.chrome.seed_text, "hex");
    assert!(receiver.try_recv().is_err());
    panel.finish_text_editing();

    // Even a byte-identical subscription snapshot requires a fresh press
    // and a newly presented frame before resuming the popup lease.
    let panel = app.panel.as_mut().unwrap();
    let receiver = prepare_keyboard(panel);
    let frame = panel.native.frame.clone().unwrap();
    assert!(frame.cursor.is_none());
    // Reproduce a reconnect from a folded view without depending on
    // whichever viewport the preceding test left behind.
    panel.chrome.input_modes_expanded = false;
    panel.fit_window_to_content();
    let short = panel.window.inner_size();
    panel.chrome.input_modes_expanded = true;
    let target = panel.fitted_size_for_width(short.width);
    assert!(short.height < target.height);
    panel.resize(short.width, short.height);
    panel.render().unwrap();
    assert!(panel.native.presented.is_none());
    assert!(panel.last_scene.is_none() && panel.presented_pointer_scene.is_none());
    assert_eq!(panel.window.inner_size(), target);
    present_test_frame(panel);
    let action = InteractionKind::Candidate(0);
    let rect = panel.interaction_rect(action).unwrap();
    assert!(rect[2] > 0.0 && rect[3] > 0.0);
    panel.cursor_position = Some((rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0));
    panel.begin_primary_press(true);
    assert_eq!(panel.interaction.pressed_interaction, Some(action));
    assert!(panel.interaction.touch_start_position.is_some());
    assert!(panel.presented_pointer_scene.is_some());
    assert!(app.native_presentation_target().is_some());
    publish_wake_frames(app, events, [None, Some(frame)]);
    assert!(app.native_presentation_target().is_none());
    let panel = app.panel.as_mut().unwrap();
    assert!(panel.interaction.pressed_interaction.is_none());
    assert!(!panel.interaction.touch_tap_pending);
    assert!(panel.interaction.touch_start_position.is_none());
    assert!(panel.presented_pointer_scene.is_none());
    panel.complete_primary_release(true);
    assert!(receiver.try_recv().is_err());
    present_test_frame(panel);
    assert!(app.native_presentation_target().is_some());
}

fn assert_presentation_requires_visible_rendered_candidates(
    app: &mut crate::PanelApp,
    events: &ActiveEventLoop,
) {
    app.settings = None;
    let panel = app.panel.as_mut().unwrap();
    panel.finish_text_editing();
    panel.set_window_focus(false);
    panel.native = NativeView::default();
    panel.chrome.settings_open = false;
    panel.chrome.compact_mode = false;
    panel.runs_without_window_focus = true;
    app.user_event(events, PanelUserEvent::ShowPanel);
    let mut frame = keyboard_frame("hel", 1);
    publish_wake_frames(app, events, [Some(frame.clone())]);
    assert!(
        app.native_presentation_target().is_none(),
        "not yet rendered"
    );
    let window = app.panel.as_ref().unwrap().window.id();
    let redraw = |app: &mut crate::PanelApp| {
        app.window_event(events, window, WindowEvent::RedrawRequested);
    };
    redraw(app);
    let target = app
        .native_presentation_target()
        .expect("presented native frame");
    assert_eq!(
        (target.host.as_str(), target.context, target.revision),
        (frame.host.as_str(), frame.context, frame.revision)
    );

    // Preserve the old painted identity until the next frame really presents.
    frame.revision += 1;
    frame.seed = "hello".into();
    publish_wake_frames(app, events, [Some(frame.clone())]);
    assert_eq!(app.native_presentation_target().unwrap(), target);
    redraw(app);
    assert_eq!(
        app.native_presentation_target().unwrap().revision,
        frame.revision
    );

    // A shorter follow-caret page must not publish a fresh target or leave
    // pointer hits at the previous height while X11 processes the resize.
    let panel = app.panel.as_mut().unwrap();
    panel.fit_window_to_content();
    let full = panel.window.inner_size();
    app.window_event(events, window, WindowEvent::Resized(full));
    redraw(app);
    let painted = app.native_presentation_target().unwrap();
    let mut short = frame.clone();
    short.revision += 1;
    short.cursor = suzaku_map::ime::companion::NativeCursorRect::new(200, 100, 1, 20);
    short.candidates.truncate(1);
    publish_wake_frames(app, events, [Some(short.clone())]);
    let panel = app.panel.as_ref().unwrap();
    assert!(panel.native_position_active());
    let fitted = panel.fitted_size_for_width(full.width);
    assert!(fitted.height < full.height);
    redraw(app);
    assert_eq!(
        app.native_presentation_target(),
        Some(painted),
        "do not release the same field or claim an unpainted revision during resize"
    );
    let panel = app.panel.as_ref().unwrap();
    assert!(panel.last_scene.is_none() && panel.presented_pointer_scene.is_none());
    assert_eq!(panel.window.inner_size(), fitted);
    app.window_event(events, window, WindowEvent::Resized(fitted));
    redraw(app);
    assert_eq!(
        app.native_presentation_target().unwrap().revision,
        short.revision
    );

    // A display accepting only a few pixels of the row cannot justify
    // hiding the IBus table. Hand the actual presentation policy a
    // constrained scene, then repaint the unchanged, full-size window.
    {
        let panel = app.panel.as_mut().unwrap();
        let snapshot = panel.view_snapshot();
        let mut chrome = panel.chrome.clone();
        chrome.input_modes_expanded = true;
        chrome.active_input_mode = InputMode::VirtualKeyboard;
        chrome.panel_layout_mode = PanelLayoutMode::FollowCaret;
        let mut renderer = suzaku_map::ime::gpu::WgpuCandidateRenderer::new(900.0, 1.0);
        renderer.scene_height = renderer.preferred_input_panel_height(&chrome);
        let usable = renderer.build_panel_scene(&snapshot, &chrome, None, None, None, None);
        assert_eq!(usable.hit_targets.len(), 1);
        renderer.scene_height -= usable.hit_targets[0].rect[3] - 1.0;
        let clamped = renderer.build_panel_scene(&snapshot, &chrome, None, None, None, None);
        assert!(clamped.hit_targets.is_empty());
        panel.note_native_frame_presented(&clamped);
    }
    assert!(app.native_presentation_target().is_none());
    redraw(app);
    assert_eq!(
        app.native_presentation_target().unwrap().revision,
        short.revision
    );

    // Simulate a busy renderer with an explicit clock, without depending on
    // the GPU or this test thread finishing within a particular interval.
    let now = Instant::now();
    let due = now + Duration::from_secs(1);
    app.panel.as_mut().unwrap().native.deletion_paint.next = Some(due);
    for text in ["hell", "hel"] {
        short.seed = text.into();
        short.revision += 1;
        publish_wake_frames(app, events, [Some(short.clone())]);
        let panel = app.panel.as_mut().unwrap();
        assert_eq!(panel.chrome.seed_text, text);
        assert!(panel.presented_pointer_scene.is_none());
        assert_eq!(panel.poll_deletion_paint(now), Some(due));
    }
    let panel = app.panel.as_mut().unwrap();
    assert_eq!(panel.poll_deletion_paint(due), None);
    assert!(!panel.native.deletion_paint.pending);
    redraw(app);
    assert_eq!(
        app.native_presentation_target().unwrap().revision,
        short.revision
    );

    short.revision += 1;
    short.seed.pop();
    publish_wake_frames(app, events, [Some(short.clone())]);
    assert!(app.panel.as_ref().unwrap().native.deletion_paint.pending);
    // A page without caret geometry is still rendered immediately.
    frame.revision = short.revision + 1;
    publish_wake_frames(app, events, [Some(frame.clone())]);
    assert_eq!(app.panel.as_mut().unwrap().poll_deletion_paint(now), None);
    redraw(app);
    let panel = app.panel.as_ref().unwrap();
    let restored = panel
        .last_scene
        .as_ref()
        .expect("rendered page without a caret");
    assert_eq!(
        restored.hit_targets.len(),
        panel.chrome.sentence_candidates.len(),
        "the first full page must remain selectable in the last short viewport {:?}, expanded={}, text={:?}",
        panel.size,
        panel.chrome.input_modes_expanded,
        panel.chrome.text_scale,
    );
    assert_eq!(
        app.native_presentation_target().unwrap().revision,
        frame.revision
    );

    for boundary in [
        "hidden",
        "compact",
        "settings",
        "local edit",
        "occluded",
        "backend",
    ] {
        match boundary {
            "hidden" => app.user_event(events, PanelUserEvent::HidePanel),
            "compact" => app.panel.as_mut().unwrap().chrome.compact_mode = true,
            "settings" => app.panel.as_mut().unwrap().chrome.settings_open = true,
            "local edit" => app.panel.as_mut().unwrap().is_focused = true,
            "occluded" => app.window_event(events, window, WindowEvent::Occluded(true)),
            "backend" => app.panel.as_mut().unwrap().runs_without_window_focus = false,
            _ => unreachable!(),
        }
        assert!(
            app.native_presentation_target().is_none(),
            "must relinquish: {boundary}"
        );
        let panel = app.panel.as_mut().unwrap();
        panel.chrome.compact_mode = false;
        panel.chrome.settings_open = false;
        panel.is_focused = false;
        panel.chrome.blur_input();
        panel.runs_without_window_focus = true;
        app.window_event(events, window, WindowEvent::Occluded(false));
        app.user_event(events, PanelUserEvent::ShowPanel);
        assert!(
            app.native_presentation_target().is_none(),
            "reopen needs a new render"
        );
        redraw(app);
        assert!(
            app.native_presentation_target().is_some(),
            "reacquire: {boundary}"
        );
    }
    frame.context += 1;
    frame.revision += 1;
    publish_wake_frames(app, events, [Some(frame.clone())]);
    assert!(
        app.native_presentation_target().is_none(),
        "old field was painted"
    );
    redraw(app);
    assert!(app.native_presentation_target().is_some());
    frame.private = true;
    frame.seed.clear();
    frame.candidates.clear();
    frame.revision += 1;
    publish_wake_frames(app, events, [Some(frame)]);
    assert!(app.native_presentation_target().is_none());
    redraw(app);
    assert!(app.native_presentation_target().is_none());
    publish_wake_frames(app, events, [None]);
    assert!(app.native_presentation_target().is_none());
    println!(
        "PASS: default custom popup ownership requires rendered candidates and releases at visibility/focus/privacy boundaries"
    );
}

fn assert_explicit_interaction_visibility(app: &mut crate::PanelApp, events: &ActiveEventLoop) {
    for case in [
        "untouched",
        "screen keyboard",
        "tray settings",
        "gear settings",
        "seed editor",
    ] {
        let explicitly_visible = !matches!(case, "untouched" | "screen keyboard");
        app.settings = None;
        let panel = app.panel.as_mut().unwrap();
        panel.finish_text_editing();
        panel.set_window_focus(false);
        panel.native = NativeView {
            sender: Some(app.native_sync.as_ref().unwrap().sender.clone()),
            ..Default::default()
        };
        panel.chrome.settings_open = false;
        panel.chrome.llm_enabled = false;
        panel.engine.configure_prediction(None);
        panel.chrome.set_seed_text(String::new());
        panel.refresh_seed();
        app.user_event(events, PanelUserEvent::ShowPanel);
        app.user_event(events, PanelUserEvent::HidePanel);
        let mut frame = keyboard_frame("hel", 1);
        publish_wake_frames(app, events, [Some(frame.clone())]);
        assert!(app.panel.as_ref().unwrap().native.showing);
        assert_panel_visibility(app, true);
        assert!(
            app.native_auto_shown,
            "fixture must wake automatically: {case}"
        );

        match case {
            "untouched" => {}
            "screen keyboard" => {
                let panel = app.panel.as_mut().unwrap();
                panel.chrome.active_input_mode = InputMode::VirtualKeyboard;
                panel.chrome.input_modes_expanded = true;
                click_visible_panel_interaction(app, events, InteractionKind::InputModesToggle);
                let panel = app.panel.as_ref().unwrap();
                assert!(!panel.is_focused);
                assert!(panel.chrome.input_focused);
                assert!(panel.native.showing);
                assert!(app.native_auto_shown);
                // Collapsing a native keyboard tab focuses its seed in chrome,
                // but is not a request to edit locally or pin the companion.
                frame.revision += 1;
                frame.seed = "native follow-up".into();
                publish_wake_frames(app, events, [Some(frame.clone())]);
                assert_eq!(app.panel.as_ref().unwrap().chrome.seed_text, frame.seed);
                assert!(app.panel.as_ref().unwrap().native.showing);
                assert!(app.native_auto_shown);
            }
            "tray settings" => app.user_event(events, PanelUserEvent::OpenSettings),
            "gear settings" => {
                click_visible_panel_interaction(app, events, InteractionKind::SettingsToggle)
            }
            "seed editor" => {
                click_visible_panel_interaction(app, events, InteractionKind::SeedInput);
                let panel = app.panel.as_mut().unwrap();
                assert!(!panel.is_focused);
                assert!(panel.chrome.input_focused);
                assert!(!panel.native.showing);
                panel.handle_text_input("local editing draft");
                panel.chrome.caret_index = 5;
                // A native reader wake can overtake the asynchronous Focused
                // event even after the real click entered local editing.
                frame.revision += 1;
                frame.seed = "late external draft".into();
                publish_wake_frames(app, events, [Some(frame.clone())]);
                let panel = app.panel.as_ref().unwrap();
                assert!(!panel.is_focused);
                assert!(panel.chrome.input_focused);
                assert!(!panel.native.showing);
                assert_eq!(panel.chrome.seed_text, "local editing draft");
                assert_eq!(panel.engine.snapshot().seed_text, "local editing draft");
                assert_eq!(panel.chrome.caret_index, 5);
                assert_owned_panel_has_x11_focus(app);
                // This bounded UI callback has not dispatched X11 FocusIn yet.
                // Deliver only the transition already verified on the private server.
                let panel = app.panel.as_ref().unwrap();
                app.window_event(events, panel.window.id(), WindowEvent::Focused(true));
                let panel = app.panel.as_mut().unwrap();
                assert!(panel.is_focused);
                assert!(panel.chrome.input_focused);
                assert!(!panel.native.showing);
                assert_eq!(panel.chrome.seed_text, "local editing draft");
            }
            _ => unreachable!(),
        }
        let settings_window = app.settings.as_ref().map(|settings| settings.window.id());
        if case.ends_with("settings") {
            assert!(
                settings_window.is_some(),
                "settings window was not created: {case}"
            );
            assert!(app.panel.as_ref().unwrap().chrome.settings_open);
            assert_eq!(app.panel.as_ref().unwrap().chrome.seed_text, "hel");
        }

        for update in [
            "private empty",
            "unfocused empty",
            "focused empty",
            "disconnect",
        ] {
            frame.revision += 1;
            frame.seed.clear();
            frame.candidates.clear();
            frame.focused = matches!(update, "focused empty" | "private empty");
            frame.private = update == "private empty";
            publish_wake_frames(
                app,
                events,
                [(update != "disconnect").then(|| frame.clone())],
            );
            assert_eq!(
                app.panel_visible, explicitly_visible,
                "lost visibility ownership: {case}, {update}"
            );
            assert_panel_visibility(app, explicitly_visible);
            assert!(
                !app.native_auto_shown,
                "explicit visibility must not expire: {case}, {update}"
            );
            assert_eq!(
                app.settings.as_ref().map(|settings| settings.window.id()),
                settings_window
            );
            if case.ends_with("settings") {
                let panel = app.panel.as_ref().unwrap();
                assert!(panel.chrome.settings_open);
                // Keeping an explicitly opened window is not permission to keep
                // mirroring the preceding external field's text or candidates.
                assert!(
                    panel.chrome.seed_text.is_empty(),
                    "stale mirror: {case}, {update}"
                );
                assert!(panel.chrome.next_token_candidates.is_empty());
                assert!(panel.chrome.sentence_candidates.is_empty());
                assert!(panel.view_snapshot().seed_text.is_empty());
                assert!(panel.view_snapshot().candidate_labels.is_empty());
            } else if case == "seed editor" {
                let panel = app.panel.as_ref().unwrap();
                assert!(panel.is_focused);
                assert!(
                    panel.chrome.input_focused,
                    "native update ended local editing: {update}"
                );
                assert_eq!(panel.chrome.seed_text, "local editing draft");
                assert_eq!(panel.engine.snapshot().seed_text, "local editing draft");
                assert_eq!(panel.chrome.caret_index, 5);
            }
        }

        if let Some(settings_window) = settings_window {
            app.window_event(events, settings_window, WindowEvent::CloseRequested);
            assert!(app.settings.is_none());
            assert!(!app.panel.as_ref().unwrap().chrome.settings_open);
        } else if case == "seed editor" {
            let panel = app.panel.as_mut().unwrap();
            panel.finish_text_editing();
            let window = panel.window.id();
            app.window_event(events, window, WindowEvent::Focused(false));
            assert!(!app.panel.as_ref().unwrap().chrome.input_focused);
        }
        // Ownership survives finishing the explicit interaction; merely skipping
        // auto-hide while settings/focus is active would fail this later update.
        frame.revision += 1;
        frame.focused = false;
        publish_wake_frames(app, events, [Some(frame)]);
        assert_panel_visibility(app, explicitly_visible);
        assert!(!app.native_auto_shown);
        if case == "seed editor" {
            assert_eq!(
                app.panel.as_ref().unwrap().chrome.seed_text,
                "local editing draft"
            );
        }
        app.user_event(events, PanelUserEvent::HidePanel);
    }
}

#[track_caller]
pub(crate) fn present_test_frame(state: &mut PanelState) {
    // Direct pointer fixtures skip the event loop's size acknowledgement.
    // Run the normal content fit for an expanded native keyboard even
    // when the host has not yet supplied a caret position.
    if state.bottom_layout_enabled()
        || state.native_position_active()
        || (state.native.showing && state.chrome.input_modes_expanded)
    {
        state.fit_window_to_content();
    }
    let actual = state.window.inner_size();
    state.resize(actual.width, actual.height);
    if let Err(error) = state.render() {
        panic!(
            "present the actual pointer fixture viewport at {actual:?}: {error:?} ({})",
            state.gpu.presentation_diagnostics()
        );
    }
    assert!(state.last_scene.is_some(), "interaction must be presented");
}

fn click_visible_panel_interaction(
    app: &mut crate::PanelApp,
    events: &ActiveEventLoop,
    action: InteractionKind,
) {
    let panel = app.panel.as_mut().unwrap();
    // A measured layout is not an input surface. Present the actual private
    // window viewport before acquiring a pointer gesture through this helper.
    present_test_frame(panel);
    let rect = panel.interaction_rect(action).expect("visible interaction");
    let mut point = None;
    for x in [0.5, 0.25, 0.75, 0.1, 0.9] {
        for y in [0.5, 0.25, 0.75, 0.1, 0.9] {
            let candidate = (rect[0] + rect[2] * x, rect[1] + rect[3] * y);
            if panel.hit_interaction_at(candidate.0, candidate.1) == Some(action) {
                point = Some(candidate);
                break;
            }
        }
        if point.is_some() {
            break;
        }
    }
    panel.cursor_position = Some(point.expect("visible interaction must have a hittable point"));
    panel.begin_primary_press(false);
    assert_eq!(panel.interaction.pressed_interaction, Some(action));
    panel.complete_primary_release(false);
    let window = panel.window.id();
    app.window_event(events, window, WindowEvent::RedrawRequested);
}

fn assert_owned_panel_has_x11_focus(app: &crate::PanelApp) {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use x11rb::protocol::xproto::ConnectionExt;
    let RawWindowHandle::Xlib(handle) = app
        .panel
        .as_ref()
        .unwrap()
        .window
        .window_handle()
        .unwrap()
        .as_raw()
    else {
        panic!("private X11 fixture required");
    };
    let (connection, _) = x11rb::connect(None).unwrap();
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        let focus = connection.get_input_focus().unwrap().reply().unwrap().focus;
        if focus == handle.window as u32 {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "SeedInput did not acquire private X11 focus: {focus:#x}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn assert_activation_visibility(app: &mut crate::PanelApp, events: &ActiveEventLoop) {
    let reset = |app: &mut crate::PanelApp| {
        app.settings = None;
        let panel = app.panel.as_mut().unwrap();
        panel.native = NativeView {
            sender: Some(app.native_sync.as_ref().unwrap().sender.clone()),
            ..Default::default()
        };
        panel.runs_without_window_focus = true;
        panel.is_focused = false;
        panel.chrome.blur_input();
        panel.chrome.settings_open = false;
        app.user_event(events, PanelUserEvent::ShowPanel);
        assert_panel_visibility(app, true);
    };

    // Activation requests and the native snapshot reader enqueue independently. A first
    // draft already displayed when preparation runs is not a manual-hide request.
    for frame_first in [false, true] {
        reset(app);
        let mut frame = keyboard_frame("first draft", 1);
        if frame_first {
            publish_wake_frames(app, events, [Some(frame.clone())]);
        }
        app.user_event(events, PanelUserEvent::PrepareInputMethodActivation);
        if !frame_first {
            assert_panel_visibility(app, false);
            assert!(app.native_hidden_context.is_none());
            publish_wake_frames(app, events, [Some(frame.clone())]);
        }
        assert!(
            app.panel_visible,
            "activation hid first draft: frame_first={frame_first}"
        );
        assert_panel_visibility(app, true);
        assert!(app.native_auto_shown);
        assert!(app.native_hidden_context.is_none());
        assert_eq!(app.panel.as_ref().unwrap().chrome.seed_text, frame.seed);

        // Committing the first draft must still retire the automatic companion.
        frame.revision += 1;
        frame.seed.clear();
        frame.candidates.clear();
        publish_wake_frames(app, events, [Some(frame)]);
        assert_panel_visibility(app, false);
        assert!(!app.native_auto_shown);
        assert!(app.native_hidden_context.is_none());
    }

    // Once preparation has happened, a later user gesture owns visibility.
    // Completing the engine switch must not emit a second automatic hide.
    for manually_show in [false, true] {
        reset(app);
        let mut frame = keyboard_frame("manual visibility", 1);
        app.user_event(events, PanelUserEvent::PrepareInputMethodActivation);
        publish_wake_frames(app, events, [Some(frame.clone())]);
        app.user_event(
            events,
            if manually_show {
                PanelUserEvent::ShowPanel
            } else {
                PanelUserEvent::HidePanel
            },
        );
        let suppression = app.native_hidden_context.clone();
        frame.revision += 1;
        publish_wake_frames(app, events, [Some(frame.clone())]);
        assert_panel_visibility(app, manually_show);
        assert!(!app.native_auto_shown);
        assert_eq!(app.native_hidden_context, suppression);
        assert_eq!(
            suppression,
            (!manually_show).then(|| (frame.host.clone(), frame.context))
        );
        frame.revision += 1;
        frame.seed.clear();
        frame.candidates.clear();
        publish_wake_frames(app, events, [Some(frame)]);
        assert_panel_visibility(app, manually_show);
    }

    // A hide already requested by the user also wins over queued preparation.
    reset(app);
    let mut frame = keyboard_frame("already hidden", 1);
    publish_wake_frames(app, events, [Some(frame.clone())]);
    app.user_event(events, PanelUserEvent::HidePanel);
    let suppression = app.native_hidden_context.clone();
    app.user_event(events, PanelUserEvent::PrepareInputMethodActivation);
    assert_panel_visibility(app, false);
    frame.revision += 1;
    publish_wake_frames(app, events, [Some(frame)]);
    assert_panel_visibility(app, false);
    assert!(!app.native_auto_shown);
    assert_eq!(app.native_hidden_context, suppression);

    // Activation preparation is not permission to expose a private/stale draft,
    // show a focusing companion, or dismiss an actively edited panel/settings.
    for guard in [
        "panel focus",
        "settings",
        "backend",
        "private",
        "unfocused",
        "empty",
    ] {
        reset(app);
        let mut frame = keyboard_frame("guarded draft", 1);
        let mut settings_window = None;
        if guard == "settings" {
            app.open_settings(events);
            settings_window = app.settings.as_ref().map(|settings| settings.window.id());
            assert!(settings_window.is_some());
        }
        let panel = app.panel.as_mut().unwrap();
        match guard {
            "panel focus" => panel.is_focused = true,
            "settings" => assert!(panel.chrome.settings_open),
            "backend" => panel.runs_without_window_focus = false,
            "private" => {
                frame.private = true;
                frame.seed.clear();
                frame.candidates.clear();
            }
            "unfocused" => {
                frame.focused = false;
                frame.seed.clear();
                frame.candidates.clear();
            }
            "empty" => {
                frame.seed.clear();
                frame.candidates.clear();
            }
            _ => unreachable!(),
        }
        publish_wake_frames(app, events, [Some(frame)]);
        app.user_event(events, PanelUserEvent::PrepareInputMethodActivation);
        let editing = matches!(guard, "panel focus" | "settings");
        assert_eq!(
            app.panel_visible, editing,
            "activation bypassed {guard} guard"
        );
        assert_panel_visibility(app, editing);
        assert!(!app.native_auto_shown);
        assert!(app.native_hidden_context.is_none());
        assert_eq!(
            app.panel.as_ref().unwrap().is_focused,
            guard == "panel focus"
        );
        assert_eq!(
            app.panel.as_ref().unwrap().chrome.settings_open,
            guard == "settings"
        );
        assert_eq!(
            app.settings.as_ref().map(|settings| settings.window.id()),
            settings_window
        );
    }
    reset(app);
}

pub(super) fn publish_wake_frames(
    app: &mut crate::PanelApp,
    events: &ActiveEventLoop,
    frames: impl IntoIterator<Item = Option<NativeComposition>>,
) {
    for frame in frames {
        app.native_sync
            .as_ref()
            .unwrap()
            .mailbox
            .lock()
            .unwrap()
            .publish(frame.map(|composition| NativeDisplayFrame {
                composition,
                prediction: None,
            }));
    }
    app.user_event(events, PanelUserEvent::NativeCompositionReady);
    assert!(app.native_sync.as_ref().unwrap().take_update().is_none());
}

pub(super) fn assert_panel_visibility(app: &crate::PanelApp, visible: bool) {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use x11rb::protocol::xproto::{ConnectionExt, MapState};
    assert_eq!(app.panel_visible, visible);
    let RawWindowHandle::Xlib(handle) = app
        .panel
        .as_ref()
        .unwrap()
        .window
        .window_handle()
        .unwrap()
        .as_raw()
    else {
        panic!("isolated X11 fixture required");
    };
    // winit's cached visibility stays in YesWait until MapNotify is dispatched.
    // This batch runs inside one UI callback: read the actual test window on the
    // private X server, allowing its asynchronous map/unmap request to settle.
    let (connection, _) = x11rb::connect(None).unwrap();
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        let state = connection
            .get_window_attributes(handle.window as u32)
            .unwrap()
            .reply()
            .unwrap()
            .map_state;
        if (state == MapState::VIEWABLE) == visible {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "native visibility never became {visible}: {state:?}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

impl ApplicationHandler for SourceProbe {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(event_loop.create_window(panel_window_attributes()).unwrap());
        let mut state = pollster::block_on(PanelState::new(window)).unwrap();
        // Never start a microphone or connect an action writer in this fixture.
        let voice_bridge = state.voice.bridge.take();
        assert_screen_keyboard_handoffs(&mut state);
        for source in [InputMode::Dictation, InputMode::Handwriting] {
            for frame_first in [false, true] {
                seed_source(&mut state, source);
                let frame = state.native.frame.clone().unwrap();
                let (sender, receiver) = mpsc::sync_channel(8);
                state.native.sender = Some(sender);
                insert(&mut state, source);
                let request = receiver.try_recv().unwrap();
                assert_insertion_keyboard_followup(
                    &mut state,
                    &receiver,
                    request,
                    frame,
                    "hello world",
                    frame_first,
                );
                assert_source_cleared(&state, source);
            }
            assert_insertion_followup_boundaries(&mut state, source);
            for blocked in [
                "no sender",
                "panel focused",
                "settings open",
                "queue full",
                "disconnected",
                "private",
            ] {
                seed_source(&mut state, source);
                let (sender, receiver) = mpsc::sync_channel(0);
                match blocked {
                    "no sender" => {}
                    "panel focused" => state.is_focused = true,
                    "settings open" => state.chrome.settings_open = true,
                    "private" => state.native.frame.as_mut().unwrap().private = true,
                    _ => state.native.sender = Some(sender),
                }
                if blocked == "disconnected" {
                    drop(receiver);
                }
                insert(&mut state, source);
                assert_source_retained(&state, source);
                assert_eq!(state.chrome.seed_text, "hello", "{blocked}");
                assert!(state.native.pending.is_none(), "{blocked}");
                assert!(state.last_commit_feedback.is_some(), "{blocked}");
                assert!(state.engine.snapshot().seed_text.is_empty());
            }

            for result in [
                Ok(false),
                Err("disconnected".into()),
                Err("timeout".into()),
                Ok(true),
            ] {
                seed_source(&mut state, source);
                let (sender, receiver) = mpsc::sync_channel(1);
                state.native.sender = Some(sender);
                insert(&mut state, source);
                let request = receiver.try_recv().unwrap();
                assert!(request.command.ends_with(" 10 Thello world"));
                assert_source_retained(&state, source);
                // A double click must neither enqueue nor clear the pending source.
                insert(&mut state, source);
                assert!(receiver.try_recv().is_err());
                assert_source_retained(&state, source);
                state.native_action_finished(request.host.clone(), request.revision + 1, Ok(true));
                assert_source_retained(&state, source);
                if result == Ok(true) {
                    let mut frame = state.native.frame.clone().unwrap();
                    frame.revision += 1;
                    frame.seed = "hello world".into();
                    state.receive_native_frame(Some(frame));
                    assert_source_retained(&state, source);
                }
                state.native_action_finished(request.host, request.revision, result.clone());
                assert!(state.native.pending.is_none());
                if result == Ok(true) {
                    assert_source_cleared(&state, source);
                    assert_eq!(state.chrome.active_input_mode, InputMode::VirtualKeyboard);
                    assert_eq!(state.chrome.seed_text, "hello world");
                } else {
                    assert_source_retained(&state, source);
                    assert!(
                        state
                            .last_commit_feedback
                            .as_ref()
                            .unwrap()
                            .contains("retained")
                    );
                    assert!(receiver.try_recv().is_err(), "never replay a failed action");
                }
            }

            seed_source(&mut state, source);
            let (sender, receiver) = mpsc::sync_channel(1);
            state.native.sender = Some(sender);
            insert(&mut state, source);
            let request = receiver.try_recv().unwrap();
            // Later work must survive an earlier successful acknowledgement.
            match source {
                InputMode::Dictation => state.chrome.voice_transcript = "new transcript".into(),
                InputMode::Handwriting => state.chrome.handwriting_strokes.push(vec![[3.0, 4.0]]),
                _ => unreachable!(),
            }
            state.native_action_finished(request.host, request.revision, Ok(true));
            assert_eq!(state.chrome.active_input_mode, source);
            assert!(state.chrome.input_modes_expanded);
            match source {
                InputMode::Dictation => assert_eq!(state.chrome.voice_transcript, "new transcript"),
                InputMode::Handwriting => assert_eq!(state.chrome.handwriting_strokes.len(), 2),
                _ => unreachable!(),
            }

            // Even identical content belongs to a new draft after Clear/restart.
            seed_source(&mut state, source);
            let (sender, receiver) = mpsc::sync_channel(1);
            state.native.sender = Some(sender);
            insert(&mut state, source);
            let request = receiver.try_recv().unwrap();
            match source {
                InputMode::Dictation => {
                    state.clear_voice_transcript();
                    state.chrome.voice_transcript = "world".into();
                }
                InputMode::Handwriting => {
                    let strokes = state.chrome.handwriting_strokes.clone();
                    state.clear_handwriting();
                    state.chrome.handwriting_strokes = strokes;
                    state.chrome.handwriting_candidates = vec!["world".into()];
                }
                _ => unreachable!(),
            }
            state.native_action_finished(request.host, request.revision, Ok(true));
            assert_source_retained(&state, source);

            seed_source(&mut state, source);
            let (sender, receiver) = mpsc::sync_channel(1);
            state.native.sender = Some(sender);
            insert(&mut state, source);
            let request = receiver.try_recv().unwrap();
            let other_mode = if source == InputMode::Dictation {
                InputMode::Handwriting
            } else {
                InputMode::Dictation
            };
            state.chrome.active_input_mode = other_mode;
            state.native_action_finished(request.host, request.revision, Ok(true));
            assert_source_cleared(&state, source);
            assert_eq!(state.chrome.active_input_mode, other_mode);
            assert!(state.chrome.input_modes_expanded);

            // A disconnect/context change followed by rejection retains the input without replay.
            seed_source(&mut state, source);
            let (sender, receiver) = mpsc::sync_channel(1);
            state.native.sender = Some(sender);
            insert(&mut state, source);
            let request = receiver.try_recv().unwrap();
            state.receive_native_frame(None);
            state.native_action_finished(request.host, request.revision, Ok(false));
            assert_source_retained(&state, source);
            assert!(receiver.try_recv().is_err());

            // The standalone editor still inserts locally and cleans up immediately.
            seed_source(&mut state, source);
            state.native = Default::default();
            insert(&mut state, source);
            assert_eq!(state.engine.snapshot().seed_text, "hello world");
            assert_source_cleared(&state, source);
        }
        assert_pending_translation_keyboard_target_boundaries(&mut state);
        assert_settings_suspend_retains_native_literal_drafts(&mut state);
        state.voice.bridge = voice_bridge;
        assert_consume_once_voice(&mut state);
        println!(
            "PASS: voice and handwriting drafts survive blocked, busy, stale, rejected and timed-out handoffs; only acknowledged, unchanged drafts are cleared"
        );
        self.completed = true;
        event_loop.exit();
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}

pub(super) fn keyboard_frame(seed: &str, revision: u64) -> NativeComposition {
    use suzaku_map::ime::{EngineConfig, XRTabletImeEngine, companion::NativeCandidate};
    let mut engine = XRTabletImeEngine::new(EngineConfig::default());
    engine.enable_ibus_candidate_mix();
    engine.seed(seed);
    NativeComposition {
        host: "11111111-1111-1111-1111-111111111111".into(),
        context: 1,
        revision,
        focused: true,
        private: false,
        cursor: None,
        language: "en".into(),
        seed: seed.into(),
        selected: 0,
        candidates: engine
            .candidates()
            .iter()
            .map(|candidate| NativeCandidate {
                text: candidate.text.clone(),
                label: candidate.label.clone(),
                kind: candidate.kind,
                source: candidate.source,
                weight: candidate.score.round() as u8,
            })
            .collect(),
    }
}

fn prepare_keyboard(state: &mut PanelState) -> mpsc::Receiver<ActionRequest> {
    state.native = Default::default();
    state.is_focused = false;
    state.chrome = PanelChromeState::default();
    state.chrome.blur_input();
    state.chrome.llm_enabled = false;
    state.clear_pressed_interaction();
    state.interaction.touch_tap_pending = false;
    state.receive_native_frame(Some(keyboard_frame("hel", 10)));
    assert!(state.native.showing);
    state.chrome.active_input_mode = InputMode::VirtualKeyboard;
    state.chrome.input_modes_expanded = true;
    state.last_scene = None;
    let (sender, receiver) = mpsc::sync_channel(8);
    state.native.sender = Some(sender);
    receiver
}

struct FixedHandoffTranslation;

impl suzaku_map::languages::translation::TranslationProvider for FixedHandoffTranslation {
    fn translate(
        &self,
        _: &suzaku_map::languages::translation::TranslationRequest,
    ) -> Result<String, suzaku_map::languages::translation::TranslationError> {
        Ok("translated A".into())
    }
}

fn pending_translation_insertion(
    state: &mut PanelState,
) -> (
    mpsc::Receiver<ActionRequest>,
    ActionRequest,
    NativeComposition,
) {
    use suzaku_map::ime::gpu::TranslationPhase;
    state.cancel_translation();
    let receiver = prepare_keyboard(state);
    state.activate_interaction(
        InteractionKind::InputModeButton(InputMode::Translation),
        false,
    );
    let frame = state.native.frame.clone().unwrap();
    state.start_translation_fixture(Arc::new(FixedHandoffTranslation));
    let started = Instant::now();
    while state.chrome.translation.phase == TranslationPhase::Pending {
        state.poll_translation();
        assert!(started.elapsed() < Duration::from_secs(3));
        std::thread::yield_now();
    }
    assert_eq!(state.chrome.translation.phase, TranslationPhase::Ready);
    assert_eq!(state.chrome.translation.text, "translated A");
    state.apply_translation();
    let request = receiver
        .try_recv()
        .expect("synthetic translation insertion");
    assert!(request.command.ends_with(" Ttranslated A"));
    assert_eq!(state.chrome.seed_text, frame.seed);
    assert!(state.native.pending.is_some());
    assert!(state.native.typing.is_none());
    (receiver, request, frame)
}

fn changed_translation_keyboard_target(
    frame: &NativeComposition,
    boundary: &str,
) -> NativeComposition {
    let mut next = keyboard_frame("new field", frame.revision + 1);
    match boundary {
        "context" => next.context = frame.context + 1,
        "host" => next.host = "22222222-2222-2222-2222-222222222222".into(),
        "language" => next.language = "ja".into(),
        _ => unreachable!(),
    }
    next
}

fn assert_pending_translation_keyboard_target_boundaries(state: &mut PanelState) {
    // Keep the existing same-target ACK-before-frame behavior as a positive:
    // the next edit must continue the confirmed translation, not the old seed.
    for frame_first in [false, true] {
        let (receiver, request, frame) = pending_translation_insertion(state);
        assert_insertion_keyboard_followup(
            state,
            &receiver,
            request,
            frame,
            "translated A",
            frame_first,
        );
    }

    for boundary in ["context", "host", "language"] {
        for backspace in [false, true] {
            for outcome in ["recover before ack", "accepted", "rejected", "disconnected"] {
                let (receiver, request, frame) = pending_translation_insertion(state);
                let mut next = changed_translation_keyboard_target(&frame, boundary);
                state.receive_native_frame(Some(next.clone()));
                assert_eq!(state.chrome.seed_text, "new field");
                assert_eq!(
                    state.chrome.translation.phase,
                    suzaku_map::ime::gpu::TranslationPhase::Idle
                );
                assert!(state.native.pending.is_some());
                assert!(state.native.typing.is_none());
                state.activate_interaction(
                    InteractionKind::InputModeButton(InputMode::VirtualKeyboard),
                    false,
                );
                assert!(state.native_keyboard_edit(if backspace { None } else { Some(" ") }));
                assert!(state.native_keyboard_edit(Some("x")));
                assert!(
                    receiver.try_recv().is_err(),
                    "one native action at a time: {outcome}, backspace={backspace}"
                );
                assert_eq!(state.chrome.seed_text, "new field");

                if matches!(outcome, "recover before ack" | "disconnected") {
                    if outcome == "disconnected" {
                        state.receive_native_frame(None);
                        state.native_action_finished(
                            request.host.clone(),
                            request.revision,
                            Err("synthetic disconnect".into()),
                        );
                    }
                    state.begin_text_editing();
                    // Unknown semantic keys are never guessed during recovery.
                    // Only B's base and B's literal suffix may be restored locally.
                    assert_eq!(
                        state.chrome.seed_text, "new fieldx",
                        "old translation replacement crossed targets: {outcome}, backspace={backspace}"
                    );
                    assert_eq!(state.engine.snapshot().seed_text, "new fieldx");
                    assert!(!state.native.showing);
                    state.native_action_finished(request.host, request.revision, Ok(true));
                    assert_eq!(state.chrome.seed_text, "new fieldx");
                    assert!(receiver.try_recv().is_err(), "local recovery never replays");
                } else {
                    state.native_action_finished(
                        request.host,
                        request.revision,
                        Ok(outcome == "accepted"),
                    );
                    let semantic = receiver.try_recv().unwrap_or_else(|_| {
                    panic!(
                        "old translation blocked B's first key: {outcome}, backspace={backspace}"
                    )
                });
                    let operation = if backspace {
                        NativeOperation::Backspace
                    } else {
                        NativeOperation::Continue
                    };
                    assert_eq!(
                        semantic.command,
                        suzaku_map::platform::linux_ime_sync::action_command(&next, &operation)
                            .unwrap()
                    );
                    assert_eq!(semantic.host, next.host);
                    assert_eq!(semantic.revision, next.revision);
                    // The semantic result comes from the synthetic B host reply,
                    // not a panel-side prediction of Backspace or Space semantics.
                    next.revision += 1;
                    next.seed = "B host result".into();
                    next.candidates.clear();
                    next.selected = 0;
                    state.native_keyboard_finished(
                        semantic.host,
                        semantic.revision,
                        Ok(next.clone()),
                    );
                    let literal = receiver.try_recv().expect("B's literal follow-up resumes");
                    assert_eq!(
                        literal.command,
                        suzaku_map::platform::linux_ime_sync::action_command(
                            &next,
                            &NativeOperation::Replace("B host resultx".into()),
                        )
                        .unwrap()
                    );
                    state.native_action_finished(literal.host, literal.revision, Ok(true));
                    next.revision += 1;
                    next.seed = "B host resultx".into();
                    state.receive_native_frame(Some(next));
                    assert_eq!(state.chrome.seed_text, "B host resultx");
                    assert!(state.native.typing.is_none());
                    assert!(state.native.keyboard.is_none());
                    assert!(receiver.try_recv().is_err(), "no replay after B confirms");
                }
                assert!(state.engine.snapshot().committed_text.is_empty());
            }
        }
    }
    assert_pending_translation_literal_target_boundaries(state);
}

fn assert_pending_translation_literal_target_boundaries(state: &mut PanelState) {
    for boundary in ["context", "host", "language"] {
        for outcome in ["recover before ack", "accepted", "rejected", "disconnected"] {
            let (receiver, request, frame) = pending_translation_insertion(state);
            let mut next = changed_translation_keyboard_target(&frame, boundary);
            state.receive_native_frame(Some(next.clone()));
            assert_eq!(state.chrome.seed_text, "new field");
            assert_eq!(
                state.chrome.translation.phase,
                suzaku_map::ime::gpu::TranslationPhase::Idle
            );
            assert!(state.native.pending.is_some());
            assert!(state.native.typing.is_none());
            state.activate_interaction(
                InteractionKind::InputModeButton(InputMode::VirtualKeyboard),
                false,
            );
            // This is the production literal-edit callee. It must queue B's
            // source while A is pending, not treat A's uncertainty as B's own.
            assert!(state.native_keyboard_edit(Some("x")));
            assert_eq!(state.chrome.seed_text, "new fieldx");
            assert!(state.native_keyboard_edit(Some("y")));
            assert_eq!(state.chrome.seed_text, "new fieldxy");
            assert!(
                receiver.try_recv().is_err(),
                "literal edits must wait for the old action barrier: {boundary}, {outcome}"
            );

            if matches!(outcome, "recover before ack" | "disconnected") {
                if outcome == "disconnected" {
                    state.receive_native_frame(None);
                    state.native_action_finished(
                        request.host.clone(),
                        request.revision,
                        Err("synthetic disconnect".into()),
                    );
                }
                state.begin_text_editing();
                assert_eq!(
                    state.chrome.seed_text, "new fieldxy",
                    "literal recovery borrowed another target: {boundary}, {outcome}"
                );
                assert_eq!(state.engine.snapshot().seed_text, "new fieldxy");
                assert!(!state.native.showing);
                state.native_action_finished(request.host, request.revision, Ok(true));
                assert_eq!(state.chrome.seed_text, "new fieldxy");
                assert!(receiver.try_recv().is_err(), "literal recovery stays local");
            } else {
                state.native_action_finished(
                    request.host,
                    request.revision,
                    Ok(outcome == "accepted"),
                );
                let literal = receiver.try_recv().unwrap_or_else(|_| {
                    panic!("old translation blocked B's literal draft: {boundary}, {outcome}")
                });
                assert_eq!(
                    literal.command,
                    suzaku_map::platform::linux_ime_sync::action_command(
                        &next,
                        &NativeOperation::Replace("new fieldxy".into()),
                    )
                    .unwrap()
                );
                assert_eq!(literal.host, next.host);
                assert_eq!(literal.revision, next.revision);
                state.native_action_finished(literal.host, literal.revision, Ok(true));
                next.revision += 1;
                next.seed = "new fieldxy".into();
                next.candidates.clear();
                next.selected = 0;
                state.receive_native_frame(Some(next));
                assert_eq!(state.chrome.seed_text, "new fieldxy");
                assert!(state.native.typing.is_none());
                assert!(state.native.keyboard.is_none());
                assert!(receiver.try_recv().is_err(), "B's literal draft sends once");
            }
            assert!(state.engine.snapshot().committed_text.is_empty());
        }
    }
}

fn assert_settings_suspend_retains_native_literal_drafts(state: &mut PanelState) {
    for semantic_queue in [false, true] {
        for suspended in [true, false] {
            for frame_first in [false, true] {
                let receiver = prepare_keyboard(state);
                assert!(state.native_keyboard_edit(Some("l")));
                let first = receiver.try_recv().expect("initial literal write");
                assert!(first.command.ends_with(" 10 Thell"));
                assert!(state.native_keyboard_edit(Some("o")));
                if semantic_queue {
                    assert!(state.native_keyboard_edit(Some(" ")));
                }
                assert_eq!(state.chrome.seed_text, "hello");
                assert_eq!(state.native.keyboard.is_some(), semantic_queue);
                assert!(receiver.try_recv().is_err());

                state.chrome.settings_open = true;
                if suspended {
                    // This is the callee used after successful auxiliary settings
                    // creation. The control models rollback without suspension,
                    // not a real window-manager or settings-constructor test.
                    state.suspend_native_keyboard();
                }
                let applied = keyboard_frame("hell", 11);
                if frame_first {
                    state.receive_native_frame(Some(applied.clone()));
                } else {
                    state.native_action_finished(first.host.clone(), first.revision, Ok(true));
                }
                assert!(receiver.try_recv().is_err());
                state.chrome.settings_open = false;
                if frame_first {
                    state.native_action_finished(first.host.clone(), first.revision, Ok(true));
                } else {
                    state.receive_native_frame(Some(applied.clone()));
                }
                assert_eq!(state.chrome.seed_text, "hello");

                let followup = if suspended {
                    assert!(
                        receiver.try_recv().is_err(),
                        "settings suspension resumed an unsent literal: semantic_queue={semantic_queue}, frame_first={frame_first}"
                    );
                    None
                } else {
                    let next = receiver.try_recv().unwrap_or_else(|_| {
                        panic!(
                            "normal unsuspended literal stopped: semantic_queue={semantic_queue}, frame_first={frame_first}"
                        )
                    });
                    assert_eq!(
                        next.command,
                        suzaku_map::platform::linux_ime_sync::action_command(
                            &applied,
                            &NativeOperation::Replace("hello".into()),
                        )
                        .unwrap()
                    );
                    Some(next)
                };
                assert!(
                    receiver.try_recv().is_err(),
                    "at most one literal follow-up"
                );
                state.begin_text_editing();
                assert_eq!(state.chrome.seed_text, "hello");
                assert_eq!(state.engine.snapshot().seed_text, "hello");
                assert!(!state.native.showing);
                assert!(
                    receiver.try_recv().is_err(),
                    "explicit recovery stays local"
                );
                if let Some(next) = followup {
                    state.native_action_finished(next.host, next.revision, Ok(true));
                } else {
                    state.native_action_finished(first.host, first.revision, Ok(true));
                }
                assert_eq!(state.chrome.seed_text, "hello");
                assert!(
                    receiver.try_recv().is_err(),
                    "late ACK cannot replay recovery"
                );
                assert!(state.engine.snapshot().committed_text.is_empty());
            }
        }
    }
}

fn point_key(state: &mut PanelState, ch: char) {
    use suzaku_map::ime::gpu::{InteractionKind, VirtualKeyboardKey};
    present_test_frame(state);
    let key = InteractionKind::VirtualKeyboardKey(VirtualKeyboardKey::Character(ch));
    let rect = state.interaction_rect(key).unwrap();
    state.cursor_position = Some((rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0));
}

pub(crate) fn assert_insertion_keyboard_followup(
    state: &mut PanelState,
    receiver: &mpsc::Receiver<ActionRequest>,
    request: ActionRequest,
    mut frame: NativeComposition,
    replacement: &str,
    frame_first: bool,
) {
    assert!(request.command.ends_with(&format!(" T{replacement}")));
    frame.revision += 1;
    frame.seed = replacement.into();
    if frame_first {
        state.receive_native_frame(Some(frame.clone()));
    }
    state.native_action_finished(request.host, request.revision, Ok(true));
    state.chrome.active_input_mode = InputMode::VirtualKeyboard;
    state.chrome.input_modes_expanded = true;
    state.last_scene = None;
    point_key(state, 'x');
    state.select_at_cursor();
    let next = receiver.try_recv().ok();
    if !frame_first && let Some(action) = &next {
        println!(
            "AUDIT: N25 early keyboard write after {replacement:?}: {}",
            action.command
        );
    }
    assert_eq!(
        state.chrome.seed_text,
        format!("{replacement}x"),
        "N25: keyboard must continue the acknowledged insertion"
    );
    if frame_first {
        let next = next.expect("a matching snapshot permits the next edit");
        assert!(
            next.command
                .ends_with(&format!(" {} T{replacement}x", frame.revision))
        );
        point_key(state, 'y');
        state.select_at_cursor();
        state.native_action_finished(next.host, next.revision, Ok(true));
        frame.revision += 1;
        frame.seed.push('x');
    } else {
        assert!(
            next.is_none(),
            "N25: ack alone must not reuse the old revision"
        );
        point_key(state, 'y');
        state.select_at_cursor();
    }
    assert!(
        receiver.try_recv().is_err(),
        "wait for the matching snapshot"
    );
    state.receive_native_frame(Some(frame.clone()));
    let next = receiver.try_recv().unwrap();
    assert!(
        next.command
            .ends_with(&format!(" {} T{replacement}xy", frame.revision))
    );
    state.native_action_finished(next.host, next.revision, Ok(true));
    frame.revision += 1;
    frame.seed = format!("{replacement}xy");
    state.receive_native_frame(Some(frame));
    assert!(state.native.typing.is_none());
    assert!(
        receiver.try_recv().is_err(),
        "confirmed text is never replayed"
    );
    assert_eq!(state.chrome.seed_text, format!("{replacement}xy"));
}

fn confirmed_source_insertion(
    state: &mut PanelState,
    source: InputMode,
) -> (mpsc::Receiver<ActionRequest>, NativeComposition) {
    seed_source(state, source);
    let frame = state.native.frame.clone().unwrap();
    let (sender, receiver) = mpsc::sync_channel(8);
    state.native.sender = Some(sender);
    insert(state, source);
    let request = receiver.try_recv().unwrap();
    state.native_action_finished(request.host, request.revision, Ok(true));
    assert_source_cleared(state, source);
    assert!(state.native.confirmed_action.is_some());
    assert!(state.native.pending.is_none());
    // Duplicate snapshots and ACKs must not release the revision barrier.
    state.receive_native_frame(Some(frame.clone()));
    state.native_action_finished(frame.host.clone(), frame.revision, Ok(true));
    assert!(state.native.confirmed_action.is_some());
    state.native_action(NativeOperation::Clear);
    assert!(
        receiver.try_recv().is_err(),
        "no action may reuse the old revision"
    );
    (receiver, frame)
}

fn assert_insertion_followup_boundaries(state: &mut PanelState, source: InputMode) {
    // Without new local edits, even a coalesced physical edit back to the old
    // seed is authoritative. It must not leave a stale recovery overlay behind.
    for latest in ["hello world", "physical edit", "hello"] {
        let (receiver, mut frame) = confirmed_source_insertion(state, source);
        frame.revision += 2;
        frame.seed = latest.into();
        state.receive_native_frame(Some(frame.clone()));
        assert!(state.native.confirmed_action.is_none());
        assert!(state.native.typing.is_none());
        assert_eq!(state.chrome.seed_text, latest);
        assert!(receiver.try_recv().is_err(), "never replay the insertion");
        state.native_keyboard_edit(Some("x"));
        assert!(
            receiver
                .try_recv()
                .unwrap()
                .command
                .ends_with(&format!(" {} T{latest}x", frame.revision))
        );
    }

    // Once a follow-up edit exists, a conflict or disconnect keeps recovery
    // text instead of replaying over a physical edit (including same-value ABA).
    for change in ["physical edit", "hello", "disconnect"] {
        let (receiver, mut frame) = confirmed_source_insertion(state, source);
        state.native_keyboard_edit(Some(" 日本😀"));
        state.backspace_seed();
        assert_eq!(state.chrome.seed_text, "hello world 日本");
        assert!(receiver.try_recv().is_err());
        if change == "disconnect" {
            state.receive_native_frame(None);
            frame.seed = "hello world".into();
        } else {
            frame.seed = change.into();
        }
        frame.revision += 2;
        state.receive_native_frame(Some(frame));
        assert!(state.native.typing.as_ref().unwrap().blocked);
        assert!(receiver.try_recv().is_err(), "no replay after {change}");
        state.begin_text_editing();
        assert!(!state.native.showing);
        assert_eq!(state.chrome.seed_text, "hello world 日本");
        assert_eq!(state.engine.snapshot().seed_text, "hello world 日本");
    }

    for change in ["context", "host", "language", "private", "focus"] {
        let (receiver, mut frame) = confirmed_source_insertion(state, source);
        frame.revision += 1;
        frame.seed = "new field".into();
        match change {
            "context" => frame.context += 1,
            "host" => frame.host = "22222222-2222-2222-2222-222222222222".into(),
            "language" => frame.language = "ja".into(),
            "private" => {
                frame.private = true;
                frame.seed.clear();
            }
            "focus" => {
                frame.focused = false;
                frame.seed.clear();
            }
            _ => unreachable!(),
        }
        state.receive_native_frame(Some(frame.clone()));
        assert!(state.native.confirmed_action.is_none(), "{change}");
        assert!(state.native.typing.is_none(), "{change}");
        assert!(receiver.try_recv().is_err());
        state.native_keyboard_edit(Some("x"));
        if matches!(change, "private" | "focus") {
            assert!(receiver.try_recv().is_err());
            assert!(state.native.typing.is_none());
        } else {
            let request = receiver.try_recv().unwrap();
            assert_eq!(request.host, frame.host);
            assert!(
                request
                    .command
                    .ends_with(&format!(" {} Tnew fieldx", frame.revision))
            );
        }
    }

    let (receiver, mut frame) = confirmed_source_insertion(state, source);
    state.receive_native_frame(None);
    assert!(state.native.confirmed_action.is_none());
    state.native_keyboard_edit(Some("x"));
    assert!(receiver.try_recv().is_err());
    frame.revision += 1;
    frame.seed = "hello world".into();
    state.receive_native_frame(Some(frame));
    assert!(receiver.try_recv().is_err());
    state.native_keyboard_edit(Some("x"));
    assert!(
        receiver
            .try_recv()
            .unwrap()
            .command
            .ends_with(" 11 Thello worldx")
    );

    let (receiver, _) = confirmed_source_insertion(state, source);
    state.begin_text_editing();
    assert!(!state.native.showing);
    assert!(state.native.confirmed_action.is_none());
    assert_eq!(state.chrome.seed_text, "hello world");
    assert_eq!(state.engine.snapshot().seed_text, "hello world");
    assert!(
        receiver.try_recv().is_err(),
        "explicit recovery stays local"
    );

    for local in [false, true] {
        seed_source(state, source);
        let mut frame = state.native.frame.clone().unwrap();
        let (sender, receiver) = mpsc::sync_channel(8);
        state.native.sender = Some(sender);
        insert(state, source);
        let request = receiver.try_recv().unwrap();
        if local {
            state.begin_text_editing();
            state.chrome.set_seed_text("local work".into());
            state.refresh_seed();
        } else {
            state.native_keyboard_edit(Some("x"));
            assert!(state.native.typing.as_ref().unwrap().blocked);
        }
        state.native_action_finished(request.host, request.revision, Ok(true));
        assert!(
            state.native.confirmed_action.is_none(),
            "late ACK must not overwrite newer work"
        );
        if local {
            assert_eq!(state.chrome.seed_text, "local work");
            assert_eq!(state.engine.snapshot().seed_text, "local work");
        } else {
            frame.revision += 1;
            frame.seed = "hello world".into();
            state.receive_native_frame(Some(frame));
            assert!(state.native.typing.as_ref().unwrap().blocked);
            assert_eq!(state.chrome.seed_text, "hellox");
        }
        assert!(receiver.try_recv().is_err());
    }
    println!(
        "PASS: N25 {source:?} follow-up conflicts, coalesced snapshots, target/privacy changes and local recovery"
    );
}

fn assert_screen_keyboard_handoffs(state: &mut PanelState) {
    for frame_first in [true, false] {
        let receiver = prepare_keyboard(state);
        point_key(state, 'l');
        state.select_at_cursor();
        let first = receiver.try_recv().unwrap();
        assert!(first.command.ends_with(" 10 Thell"));
        point_key(state, 'o');
        state.select_at_cursor();
        assert_eq!(state.chrome.seed_text, "hello");
        assert!(state.chrome.sentence_candidates.is_empty());
        assert!(receiver.try_recv().is_err(), "one write at a time");
        // Neither a stale reply nor another action may consume the retained draft.
        state.native_action_finished(first.host.clone(), 9, Ok(true));
        state.native_action(NativeOperation::Clear);
        assert_eq!(state.native.typing.as_ref().unwrap().draft, "hello");
        assert!(receiver.try_recv().is_err());
        if frame_first {
            state.receive_native_frame(Some(keyboard_frame("hell", 11)));
            assert!(receiver.try_recv().is_err());
        }
        state.native_action_finished(first.host, first.revision, Ok(true));
        if !frame_first {
            assert!(
                receiver.try_recv().is_err(),
                "ack alone cannot advance the revision"
            );
            state.receive_native_frame(Some(keyboard_frame("hell", 11)));
        }
        let second = receiver.try_recv().unwrap();
        assert!(second.command.ends_with(" 11 Thello"));
        state.native_action_finished(second.host, second.revision, Ok(true));
        state.receive_native_frame(Some(keyboard_frame("hello", 12)));
        assert!(state.native.typing.is_none());
        assert_eq!(state.chrome.seed_text, "hello");
        assert!(!state.chrome.sentence_candidates.is_empty());
        assert!(receiver.try_recv().is_err());
    }

    // N04: the reader can coalesce away our applied frame when physical
    // Backspace restores the old base before the panel observes either update.
    for frame_first in [true, false] {
        let receiver = prepare_keyboard(state);
        state.last_commit_feedback = None;
        state.native_keyboard_edit(Some("l"));
        let first = receiver.try_recv().unwrap();
        state.native_keyboard_edit(Some("o"));
        if frame_first {
            state.receive_native_frame(Some(keyboard_frame("hel", 12)));
        }
        state.native_action_finished(first.host, first.revision, Ok(true));
        if !frame_first {
            state.receive_native_frame(Some(keyboard_frame("hel", 12)));
        }
        assert!(state.native.pending.is_none());
        assert!(state.native.typing.as_ref().unwrap().blocked);
        assert_eq!(state.chrome.seed_text, "hello");
        assert!(
            state
                .last_commit_feedback
                .as_deref()
                .unwrap()
                .contains("recover")
        );
        assert!(
            receiver.try_recv().is_err(),
            "a coalesced frame must not replay an external edit"
        );
        state.begin_text_editing();
        assert!(!state.native.showing);
        assert_eq!(state.chrome.seed_text, "hello");
        assert_eq!(state.engine.snapshot().seed_text, "hello");
        assert!(
            receiver.try_recv().is_err(),
            "explicit recovery is local editing, not automatic replay"
        );
    }

    // Backspace coalesces with a known text write. Once settled, host-owned
    // deletion stays ordered and waits for each authoritative Unicode result.
    let receiver = prepare_keyboard(state);
    state.native_keyboard_edit(Some("日本😀"));
    let first = receiver.try_recv().unwrap();
    state.backspace_seed();
    assert_eq!(state.chrome.seed_text, "hel日本");
    state.native_action_finished(first.host, first.revision, Ok(true));
    state.receive_native_frame(Some(keyboard_frame("hel日本😀", 11)));
    let second = receiver.try_recv().unwrap();
    assert!(second.command.ends_with(" 11 Thel日本"));
    state.native_action_finished(second.host, second.revision, Ok(true));
    state.receive_native_frame(Some(keyboard_frame("hel日本", 12)));
    for _ in 0..5 {
        state.backspace_seed();
    }
    assert_eq!(
        state.chrome.seed_text, "hel日本",
        "no speculative host undo"
    );
    for (offset, remaining) in ["hel日", "hel", "he", "h", ""].into_iter().enumerate() {
        let revision = 12 + offset as u64;
        let deletion = receiver.try_recv().unwrap();
        assert!(
            deletion.command.starts_with('E')
                && deletion.command.ends_with(&format!(" {revision} B"))
        );
        assert!(receiver.try_recv().is_err(), "one semantic edit in flight");
        state.native_keyboard_finished(
            deletion.host,
            deletion.revision,
            Ok(keyboard_frame(remaining, revision + 1)),
        );
        assert_eq!(state.chrome.seed_text, remaining);
    }
    assert_eq!(state.view_snapshot().mode, Mode::Idle);
    assert!(state.native.typing.is_none());
    assert!(!state.native_candidates_busy());

    for result in [Ok(false), Err("timeout".into()), Err("disconnected".into())] {
        let receiver = prepare_keyboard(state);
        state.native_keyboard_edit(Some("l"));
        let first = receiver.try_recv().unwrap();
        state.native_keyboard_edit(Some("o"));
        state.native_action_finished(first.host, first.revision, result);
        state.receive_native_frame(Some(keyboard_frame("hell", 11)));
        state.native_keyboard_edit(Some("!"));
        assert!(
            receiver.try_recv().is_err(),
            "never replay uncertain writes"
        );
        assert_eq!(state.take_native_typing_draft().as_deref(), Some("hello!"));
    }
    let receiver = prepare_keyboard(state);
    state.native_keyboard_edit(Some("l"));
    let first = receiver.try_recv().unwrap();
    state.native_keyboard_edit(Some("o"));
    state.receive_native_frame(Some(keyboard_frame("physical edit", 11)));
    state.native_action_finished(first.host, first.revision, Ok(true));
    assert!(
        receiver.try_recv().is_err(),
        "never overwrite physical edits"
    );
    assert_eq!(state.take_native_typing_draft().as_deref(), Some("hello"));

    let receiver = prepare_keyboard(state);
    state.native_keyboard_edit(Some("l"));
    let first = receiver.try_recv().unwrap();
    state.native_keyboard_edit(Some("o"));
    state.receive_native_frame(None);
    state.native_action_finished(first.host, first.revision, Err("disconnected".into()));
    state.receive_native_frame(Some(keyboard_frame("hell", 11)));
    assert!(receiver.try_recv().is_err());
    state.begin_text_editing(); // Explicit recovery edits locally, never replays to the host.
    assert!(!state.native.showing);
    assert_eq!(state.chrome.seed_text, "hello");
    assert_eq!(state.engine.snapshot().seed_text, "hello");
    assert!(receiver.try_recv().is_err());

    for change in ["context", "host", "private", "focus", "language"] {
        let receiver = prepare_keyboard(state);
        state.native_keyboard_edit(Some("l"));
        let first = receiver.try_recv().unwrap();
        state.native_keyboard_edit(Some("o"));
        let mut next = keyboard_frame("", 11);
        match change {
            "context" => next.context += 1,
            "host" => next.host = "22222222-2222-2222-2222-222222222222".into(),
            "private" => next.private = true,
            "focus" => next.focused = false,
            "language" => next.language = "ja".into(),
            _ => unreachable!(),
        }
        state.receive_native_frame(Some(next));
        state.native_action_finished(first.host, first.revision, Ok(true));
        assert!(state.native.typing.is_none(), "{change}");
        assert!(
            receiver.try_recv().is_err(),
            "must not replay across {change}"
        );
    }

    // A metadata refresh may invalidate candidate presses, but not a stable key.
    for touch in [false, true] {
        for new_context in [false, true] {
            let receiver = prepare_keyboard(state);
            point_key(state, 'l');
            state.begin_primary_press(touch);
            assert!(state.interaction.pressed_interaction.is_some());
            let mut next = keyboard_frame("hel", 11);
            next.candidates[1].weight = next.candidates[1].weight.saturating_add(1);
            if new_context {
                next.context += 1;
            }
            state.receive_native_frame(Some(next));
            state.complete_primary_release(touch);
            if new_context {
                assert!(receiver.try_recv().is_err());
            } else {
                assert!(receiver.try_recv().unwrap().command.ends_with(" 11 Thell"));
            }
        }
    }
    state.native = Default::default();
    println!(
        "PASS: screen-keyboard edits survive delayed replies and candidate refreshes; uncertain writes retain recovery text and never replay across fields"
    );
}

fn assert_consume_once_voice(state: &mut PanelState) {
    assert_eq!(
        std::env::var("SUZAKU_LINUX_VOICE_FORCE_READY").as_deref(),
        Ok("1")
    );
    assert_eq!(
        std::env::var("SUZAKU_LINUX_VOICE_SAMPLE").as_deref(),
        Ok("hello world")
    );
    assert!(!state.voice.bridge.as_ref().unwrap().supports_live_capture());
    state.native = Default::default();
    state.chrome = PanelChromeState::default();
    state.chrome.active_input_mode = InputMode::Dictation;
    state.engine.seed("");
    state.start_voice_capture();
    assert_eq!(state.chrome.voice_state, VoiceCaptureState::Listening);
    let now = Instant::now();
    state.poll_voice_bridge_at(now);
    assert_eq!(state.chrome.voice_transcript, "hello world");
    assert!(
        state
            .voice
            .bridge
            .as_ref()
            .unwrap()
            .poll_transcript()
            .is_none(),
        "Linux consumes each update once"
    );
    for ms in [1, 16, 48, 500, 899] {
        state.poll_voice_bridge_at(now + Duration::from_millis(ms));
        assert!(
            state.engine.snapshot().seed_text.is_empty(),
            "not stable yet"
        );
    }
    state.poll_voice_bridge_at(now + Duration::from_millis(900));
    assert_eq!(state.engine.snapshot().seed_text, "hello world");
    assert!(state.chrome.voice_transcript.is_empty());
    assert_eq!(state.chrome.voice_state, VoiceCaptureState::Idle);
    state.poll_voice_bridge_at(now + Duration::from_secs(2));
    assert_eq!(
        state.engine.snapshot().seed_text,
        "hello world",
        "insert exactly once"
    );

    // A later partial resets the timer, even though intermediate polls return None.
    state.chrome.active_input_mode = InputMode::Dictation;
    state.chrome.set_seed_text(String::new());
    state.engine.seed("");
    state.start_voice_capture();
    state.poll_voice_bridge_at(now);
    unsafe extern "C" {
        fn suzaku_linux_speech_debug_seed_transcript(text: *const std::ffi::c_char);
    }
    unsafe {
        suzaku_linux_speech_debug_seed_transcript(c"hello world again".as_ptr());
    }
    state.poll_voice_bridge_at(now + Duration::from_millis(800));
    state.poll_voice_bridge_at(now + Duration::from_millis(1699));
    assert!(state.engine.snapshot().seed_text.is_empty());
    state.poll_voice_bridge_at(now + Duration::from_millis(1700));
    assert_eq!(state.engine.snapshot().seed_text, "hello world again");

    // A failed native auto-insert must not become an automatic retry after recovery.
    seed_source(state, InputMode::Dictation);
    state.start_voice_capture();
    state.poll_voice_bridge_at(now);
    state.poll_voice_bridge_at(now + Duration::from_millis(900));
    assert_eq!(state.chrome.voice_transcript, "hello world");
    assert_eq!(state.chrome.voice_state, VoiceCaptureState::Idle);
    let (sender, receiver) = mpsc::sync_channel(1);
    state.native.sender = Some(sender);
    state.poll_voice_bridge_at(now + Duration::from_secs(3));
    assert!(receiver.try_recv().is_err());
    state.insert_voice_transcript();
    let request = receiver.try_recv().unwrap();
    state.native_action_finished(request.host, request.revision, Ok(true));
    assert!(state.chrome.voice_transcript.is_empty());

    // Disabling automatic insertion retains the captured text for manual use.
    state.chrome.active_input_mode = InputMode::Dictation;
    state.chrome.voice_auto_insert = false;
    state.start_voice_capture();
    state.poll_voice_bridge_at(now);
    state.poll_voice_bridge_at(now + Duration::from_secs(3));
    assert_eq!(state.chrome.voice_state, VoiceCaptureState::Listening);
    assert_eq!(state.chrome.voice_transcript, "hello world");
    assert!(receiver.try_recv().is_err());
    // Losing the bridge stops capture and retains the draft, regardless of elapsed time.
    let bridge = state.voice.bridge.take();
    state.poll_voice_bridge_at(now + Duration::from_secs(4));
    assert_eq!(state.chrome.voice_state, VoiceCaptureState::Idle);
    assert_eq!(state.chrome.voice_transcript, "hello world");
    state.voice.bridge = bridge;
    state.stop_voice_capture();
    state.clear_voice_transcript();
    // A stale backend update cannot refill an explicitly cleared, idle transcript.
    unsafe {
        suzaku_linux_speech_debug_seed_transcript(c"stale transcript".as_ptr());
    }
    state.poll_voice_bridge_at(now + Duration::from_secs(5));
    assert!(state.chrome.voice_transcript.is_empty());
    unsafe {
        suzaku_linux_speech_debug_seed_transcript(c"".as_ptr());
    }
    println!(
        "PASS: consume-once voice capture waits 900 ms, resets on partial updates, inserts once, respects opt-out and never retries rejected handoffs"
    );
}

fn seed_source(state: &mut PanelState, source: InputMode) {
    state.native = Default::default();
    state.is_focused = false;
    state.chrome = PanelChromeState::default();
    state.chrome.blur_input();
    state.last_commit_feedback = None;
    state.engine.seed("");
    state.receive_native_frame(Some(NativeComposition {
        host: "00000000-0000-0000-0000-000000000001".into(),
        context: 1,
        revision: 10,
        focused: true,
        private: false,
        cursor: None,
        language: "en".into(),
        seed: "hello".into(),
        selected: 0,
        candidates: vec![],
    }));
    assert!(state.native.showing);
    state.chrome.active_input_mode = source;
    state.chrome.input_modes_expanded = true;
    state.chrome.voice_transcript = "world".into();
    state.chrome.voice_state = VoiceCaptureState::Idle;
    state.chrome.handwriting_strokes = vec![vec![[1.0, 2.0], [2.0, 3.0]]];
    state.chrome.handwriting_candidates = vec!["world".into()];
}

fn insert(state: &mut PanelState, source: InputMode) {
    match source {
        InputMode::Dictation => state.insert_voice_transcript(),
        InputMode::Handwriting => state.insert_handwriting_candidate(0),
        _ => unreachable!(),
    }
}

fn assert_source_retained(state: &PanelState, source: InputMode) {
    assert_eq!(state.chrome.active_input_mode, source);
    assert!(state.chrome.input_modes_expanded);
    match source {
        InputMode::Dictation => assert_eq!(state.chrome.voice_transcript, "world"),
        InputMode::Handwriting => {
            assert_eq!(
                state.chrome.handwriting_strokes,
                [vec![[1.0, 2.0], [2.0, 3.0]]]
            );
            assert_eq!(state.chrome.handwriting_candidates, ["world"]);
        }
        _ => unreachable!(),
    }
}

fn assert_source_cleared(state: &PanelState, source: InputMode) {
    match source {
        InputMode::Dictation => assert!(state.chrome.voice_transcript.is_empty()),
        InputMode::Handwriting => {
            assert!(state.chrome.handwriting_strokes.is_empty());
            assert!(state.chrome.handwriting_candidates.is_empty());
        }
        _ => unreachable!(),
    }
}
