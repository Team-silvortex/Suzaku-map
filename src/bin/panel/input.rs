use super::{PanelState, PanelWindowKind};
use suzaku_map::ime::gpu::{InputMode, VoiceCaptureState};
use wgpu::SurfaceError;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};

pub(super) fn wheel_vertical_delta(delta: MouseScrollDelta) -> f32 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) if y.is_finite() => y,
        MouseScrollDelta::LineDelta(..) => 0.0,
        MouseScrollDelta::PixelDelta(position) => gesture_direction(position.y),
    }
}

fn gesture_direction(delta: f64) -> f32 {
    // signum maps signed zero to a direction and infinity to a finite step.
    // Check the original precision before narrowing, including tiny deltas.
    if delta.is_finite() && delta != 0.0 {
        delta.signum() as f32
    } else {
        0.0
    }
}

pub(super) fn is_pointer_event(event: &WindowEvent) -> bool {
    matches!(
        event,
        WindowEvent::CursorMoved { .. }
            | WindowEvent::X11MouseButtonPosition { .. }
            | WindowEvent::CursorEntered { .. }
            | WindowEvent::CursorLeft { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::Touch(_)
            | WindowEvent::PinchGesture { .. }
            | WindowEvent::DoubleTapGesture { .. }
    )
}

pub(super) fn handle_panel_window_event(
    state: &mut PanelState,
    event_loop: &ActiveEventLoop,
    event: WindowEvent,
    allow_exit: bool,
) -> bool {
    let dispatched = state.dispatch_input(|state| {
        // A direct PanelState consumer may not have an app to handle the previous
        // request. Only a new dispatch may discard it; reentrant calls may not.
        state.settings_window_request = None;
        state.intro.requested = false;
        if !state.is_focused
            && !event_is_safe_while_unfocused(&event, state.runs_without_window_focus)
        {
            return;
        }
        // Rendering can continue while covered, but it cannot authorize new
        // pointer actions. Reject touch before it acquires an owner as well.
        if state.native.occluded && is_pointer_event(&event) {
            return;
        }

        if let WindowEvent::Touch(touch) = &event {
            let identity = (touch.device_id, touch.id);
            match touch.phase {
                TouchPhase::Started if state.interaction.touch_owner.is_none() => {
                    state.interaction.touch_owner = Some(identity);
                }
                TouchPhase::Started => return,
                _ if state.interaction.touch_owner != Some(identity) => return,
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    state.interaction.touch_owner = None;
                }
                TouchPhase::Moved => {}
            }
        } else if state.interaction.touch_owner.is_some()
            && matches!(
                event,
                WindowEvent::CursorMoved { .. }
                    | WindowEvent::X11MouseButtonPosition { .. }
                    | WindowEvent::CursorLeft { .. }
                    | WindowEvent::MouseInput { .. }
                    | WindowEvent::MouseWheel { .. }
            )
        {
            // Some backends also deliver mouse events during a touch gesture.
            return;
        }

        if dismisses_hover_tooltip(&event) && state.interaction.tooltip.dismiss() {
            state.window.request_redraw();
        }

        match event {
            WindowEvent::CloseRequested if allow_exit => {
                state.chrome.cancel_shortcut_recording();
                state.text_input.clear_shortcut_hold();
                state.cancel_primary_interaction();
                state.close_requested = true;
            }
            WindowEvent::Resized(size) => {
                state.resize(size.width, size.height);
                state.window.request_redraw();
            }
            WindowEvent::Moved(_) => state.constrain_expanded_window_position(),
            WindowEvent::ScaleFactorChanged { .. } => {
                state.invalidate_pointer_scene();
                state.window.request_redraw();
            }
            WindowEvent::Occluded(occluded) => {
                let changed = state.native.occluded != occluded;
                state.native.occluded = occluded;
                state.native.presented = None;
                if changed {
                    if occluded {
                        state.cancel_primary_interaction();
                        state.clear_pointer_hover();
                    }
                    // X11 partial and unobscured notifications both mean false.
                    // A duplicate false must not cancel a still-visible gesture.
                    state.invalidate_pointer_scene();
                }
                if !occluded {
                    state.window.request_redraw();
                }
            }
            WindowEvent::Focused(focused) => {
                let gained = focused && !state.is_focused;
                state.set_window_focus(focused);
                if focused {
                    if state.kind == PanelWindowKind::Main
                        && state.chrome.active_input_mode == InputMode::Dictation
                    {
                        state.refresh_voice_permission_state();
                    }
                    // Duplicate FocusIn must not turn a numbered choice into
                    // a literal digit after the handoff has been consumed.
                    if gained && state.kind == PanelWindowKind::Main && !state.chrome.compact_mode {
                        state.resume_standalone_focus();
                    }
                }
                state.window.request_redraw();
            }
            WindowEvent::X11MouseButtonPosition { position, .. } => {
                // Button-time coordinates are not a motion sample. In
                // particular, release must not advance a manual drag again.
                state.interaction.last_input_was_touch = false;
                state.cursor_position = Some((position.x as f32, position.y as f32));
            }
            WindowEvent::CursorMoved { position, .. } => {
                state.interaction.last_input_was_touch = false;
                state.cursor_position = Some((position.x as f32, position.y as f32));
                if state.track_candidate_drag(false) {
                    return;
                }
                let mut needs_redraw = false;
                if state.interaction.panel_dragging {
                    if let Some((x, y)) = state.cursor_position {
                        state.update_panel_drag_motion(x, y);
                    }
                    needs_redraw = true;
                } else if state.kind == PanelWindowKind::Main && state.chrome.compact_mode {
                    needs_redraw |= state.update_compact_hover();
                } else if state.interaction.scale_dragging {
                    state.update_window_scale_drag(position.x as f32);
                    needs_redraw = true;
                } else if state.interaction.settings_scroll_dragging {
                    state.update_settings_scroll_drag(position.y as f32);
                    needs_redraw = true;
                } else if state.kind == PanelWindowKind::Main {
                    needs_redraw |= state.interaction.handwriting_dragging;
                    state.extend_handwriting_stroke();
                }
                if !state.interaction.handwriting_dragging && !state.interaction.panel_dragging {
                    needs_redraw |= state.update_hovered_interaction();
                }
                if needs_redraw {
                    state.window.request_redraw();
                }
            }
            WindowEvent::CursorLeft { .. } if state.clear_pointer_hover() => {
                state.window.request_redraw();
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                state.modifiers = modifiers.state();
            }
            WindowEvent::Touch(touch) => {
                state.interaction.last_input_was_touch = true;
                state.cursor_position = Some((touch.location.x as f32, touch.location.y as f32));
                if !state.interaction.handwriting_dragging {
                    state.update_hovered_interaction();
                }
                match touch.phase {
                    TouchPhase::Started => state.begin_primary_press(true),
                    TouchPhase::Moved => state.update_touch_move_stability(),
                    TouchPhase::Ended => state.complete_primary_release(true),
                    TouchPhase::Cancelled => state.cancel_primary_interaction(),
                }
                state.window.request_redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                state.interaction.last_input_was_touch = false;
                state.begin_primary_press(false);
                state.window.request_redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                state.interaction.last_input_was_touch = false;
                state.complete_primary_release(false);
                state.update_hovered_interaction();
                state.window.request_redraw();
            }
            WindowEvent::Ime(event) => state.handle_ime_event(event),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } if !is_synthetic => {
                if state
                    .text_input
                    .consume_recorded_hold(event.physical_key, event.state == ElementState::Pressed)
                {
                    return;
                }
                if event.state != ElementState::Pressed {
                    return;
                }
                let recording_key = if matches!(event.physical_key, PhysicalKey::Code(_)) {
                    event.logical_key.clone()
                } else {
                    // Unknown physical identities cannot be safely held until release.
                    winit::keyboard::Key::Character("".into())
                };
                if super::keyboard::capture_shortcut_recording(
                    &mut state.chrome,
                    &recording_key,
                    state.modifiers,
                    event.repeat,
                    state.kind == PanelWindowKind::Settings && state.is_focused,
                    state.text_input.composing(),
                ) {
                    state.text_input.hold_recorded_key(event.physical_key);
                    state.last_scene = None;
                    state.reveal_settings_focus();
                    state.window.request_redraw();
                    return;
                }
                // IME preedit owns its editing keys; do not run panel shortcuts.
                if state.text_input.composing() {
                    return;
                }
                if event.logical_key == winit::keyboard::Key::Named(winit::keyboard::NamedKey::F1)
                    && state.modifiers == winit::keyboard::ModifiersState::SHIFT
                    && state.show_quick_start()
                {
                    if !event.repeat {
                        state.text_input.hold_panel_command_key(event.physical_key);
                        state.intro.requested = true;
                    }
                    return;
                }
                if let Some(show_reference) = super::keyboard::settings_shortcut(
                    &event.logical_key,
                    state.modifiers,
                    event.repeat,
                ) {
                    state.text_input.hold_panel_command_key(event.physical_key);
                    state.chrome.settings_open = true;
                    if state.kind == PanelWindowKind::Main {
                        state.settings_window_request = Some(true);
                    }
                    state.chrome.settings_keyboard_focus = None;
                    state.chrome.settings_search_focused = false;
                    if show_reference {
                        state.chrome.settings_category =
                            suzaku_map::ime::gpu::SettingsCategory::Shortcuts;
                        state.chrome.settings_search_query.clear();
                        state.chrome.settings_scroll_offset = 0.0;
                        state.chrome.settings_collapsed_sections.clear();
                    }
                    state.last_scene = None;
                    state.window.request_redraw();
                    return;
                }
                let scale_modifier = super::keyboard::primary_shortcut_modifier(state.modifiers);
                let scale_shortcut_handled = if scale_modifier {
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Equal) if state.modifiers.shift_key() => {
                            state.adjust_window_scale(1);
                            true
                        }
                        PhysicalKey::Code(KeyCode::Minus) => {
                            state.adjust_window_scale(-1);
                            true
                        }
                        PhysicalKey::Code(KeyCode::NumpadAdd) => {
                            state.adjust_window_scale(1);
                            true
                        }
                        PhysicalKey::Code(KeyCode::NumpadSubtract) => {
                            state.adjust_window_scale(-1);
                            true
                        }
                        PhysicalKey::Code(KeyCode::Digit0) => {
                            state.reset_window_scale();
                            true
                        }
                        _ => false,
                    }
                } else {
                    false
                };
                if scale_shortcut_handled {
                    state.window.request_redraw();
                    return;
                }

                if allow_exit && scale_modifier && state.is_quit_shortcut(&event.physical_key) {
                    state.quit_requested = true;
                    return;
                }
                // A focus-taking backend can keep focus after folding. The orb
                // has no editor; global shortcuts and open settings still work.
                if state.kind == PanelWindowKind::Main
                    && state.chrome.compact_mode
                    && !state.chrome.settings_open
                {
                    return;
                }
                if state.kind == PanelWindowKind::Main
                    && !state.chrome.settings_open
                    && state.chrome.input_focused
                {
                    state.handle_editing_key(
                        &event.logical_key,
                        event.text.as_deref(),
                        event.repeat,
                    );
                    // A held editor-to-candidates gesture must not start
                    // navigating the list as soon as editing ends.
                    if event.physical_key == PhysicalKey::Code(KeyCode::ArrowDown)
                        && !state.chrome.input_focused
                    {
                        state.text_input.hold_panel_command_key(event.physical_key);
                    }
                    state.window.request_redraw();
                    return;
                }
                if state.kind == PanelWindowKind::Settings || state.chrome.settings_open {
                    if super::settings_keyboard::search_shortcut(
                        &event.logical_key,
                        state.modifiers,
                    ) || super::settings_keyboard::activation_key(
                        &event.logical_key,
                        state.modifiers,
                        state.chrome.settings_search_focused,
                    ) {
                        state.text_input.hold_panel_command_key(event.physical_key);
                    }
                    state.handle_settings_key(
                        &event.logical_key,
                        event.text.as_deref(),
                        event.repeat,
                    );
                    state.last_scene = None;
                    state.window.request_redraw();
                    return;
                }
                if state.undo_numbered_completion(&event.logical_key, event.repeat) {
                    state.text_input.hold_panel_command_key(event.physical_key);
                    state.window.request_redraw();
                    return;
                }
                if !super::keyboard::text_modifiers_allowed(state.modifiers) {
                    return;
                }

                if event.repeat
                    && state.kind == PanelWindowKind::Main
                    && !state.chrome.settings_open
                    && matches!(
                        event.physical_key,
                        PhysicalKey::Code(KeyCode::Enter)
                            | PhysicalKey::Code(KeyCode::NumpadEnter)
                            | PhysicalKey::Code(KeyCode::Tab)
                            | PhysicalKey::Code(KeyCode::KeyV)
                            | PhysicalKey::Code(KeyCode::KeyN)
                            | PhysicalKey::Code(KeyCode::KeyI)
                            | PhysicalKey::Code(KeyCode::KeyR)
                            | PhysicalKey::Code(KeyCode::KeyD)
                    )
                {
                    state.window.request_redraw();
                    return;
                }

                {
                    // Chords such as AltGr are text only, never tab/voice commands.
                    if !state.modifiers.is_empty() {
                        return;
                    }
                    // A choice (including a retiring number) owns the press
                    // until release, even if a click reopens the text editor.
                    if matches!(
                        event.physical_key,
                        PhysicalKey::Code(
                            KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4
                        )
                    ) {
                        if event.repeat {
                            return;
                        }
                        state.text_input.hold_panel_command_key(event.physical_key);
                    }
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Escape) => state.finish_text_editing(),
                        PhysicalKey::Code(KeyCode::ArrowLeft) => state.chrome.move_caret_left(),
                        PhysicalKey::Code(KeyCode::ArrowRight) => state.chrome.move_caret_right(),
                        PhysicalKey::Code(KeyCode::ArrowDown) => {
                            if state.chrome.input_focused {
                                state.chrome.blur_input();
                            } else {
                                state.move_candidate_selection(1);
                            }
                        }
                        PhysicalKey::Code(KeyCode::ArrowUp) => {
                            state.move_candidate_selection(-1);
                        }
                        PhysicalKey::Code(KeyCode::Digit1) if !state.try_numbered_candidate(0) => {
                            state.last_scene = None;
                            state.stop_voice_capture_if_leaving(InputMode::VirtualKeyboard);
                            state.chrome.active_input_mode = InputMode::VirtualKeyboard;
                            state.chrome.input_modes_expanded = true;
                            state.chrome.focus_input();
                        }
                        PhysicalKey::Code(KeyCode::Digit2) if !state.try_numbered_candidate(1) => {
                            state.last_scene = None;
                            state.chrome.input_modes_expanded = true;
                            state.enter_voice_mode();
                        }
                        PhysicalKey::Code(KeyCode::Digit3) if !state.try_numbered_candidate(2) => {
                            state.last_scene = None;
                            state.stop_voice_capture_if_leaving(InputMode::Handwriting);
                            state.chrome.active_input_mode = InputMode::Handwriting;
                            state.chrome.input_modes_expanded = true;
                            state.chrome.blur_input();
                        }
                        PhysicalKey::Code(KeyCode::Digit4) => {
                            state.try_numbered_candidate(3);
                        }
                        PhysicalKey::Code(KeyCode::Tab) => state.toggle_tools_from_keyboard(),
                        PhysicalKey::Code(KeyCode::KeyD) if !state.chrome.input_focused => {
                            state.degrade_signal();
                        }
                        PhysicalKey::Code(KeyCode::KeyV)
                            if state.chrome.active_input_mode == InputMode::Dictation =>
                        {
                            if state.chrome.voice_state == VoiceCaptureState::Listening {
                                state.stop_voice_capture();
                            } else {
                                state.start_voice_capture();
                            }
                        }
                        PhysicalKey::Code(KeyCode::KeyN)
                            if state.chrome.active_input_mode == InputMode::Dictation =>
                        {
                            state.advance_voice_sample();
                        }
                        PhysicalKey::Code(KeyCode::KeyI)
                            if state.chrome.active_input_mode == InputMode::Dictation =>
                        {
                            state.text_input.hold_panel_command_key(event.physical_key);
                            state.insert_voice_transcript();
                        }
                        PhysicalKey::Code(KeyCode::KeyR) if !state.chrome.input_focused => {
                            state.reset_signal();
                        }
                        PhysicalKey::Code(KeyCode::KeyZ)
                            if state.chrome.active_input_mode == InputMode::Handwriting
                                && !state.chrome.input_focused =>
                        {
                            state.undo_handwriting_stroke();
                        }
                        PhysicalKey::Code(KeyCode::Backspace) => {
                            state.backspace_seed();
                        }
                        PhysicalKey::Code(KeyCode::Space) => {
                            state.continue_composition_with_space();
                        }
                        PhysicalKey::Code(KeyCode::Enter)
                        | PhysicalKey::Code(KeyCode::NumpadEnter) => {
                            state.commit_keyboard_candidate();
                        }
                        _ => {}
                    }
                }
                state.window.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let zoom_delta = wheel_vertical_delta(delta);
                // A horizontal/empty/nonfinite event has no vertical meaning
                // for paging, zoom or settings. In particular, do not let raw
                // NaN pixels propagate into the settings scroll position.
                if zoom_delta == 0.0 {
                    return;
                }
                if state.kind == PanelWindowKind::Main
                    && (state.modifiers.control_key() || state.modifiers.super_key())
                {
                    state.scale_window_by_wheel_delta(zoom_delta);
                } else if (state.kind == PanelWindowKind::Main && state.chrome.settings_open)
                    || state.kind == PanelWindowKind::Settings
                {
                    state.current_scene();
                    let scroll_delta = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y * 24.0,
                        MouseScrollDelta::PixelDelta(position) => {
                            (position.y as f32 * 0.85).clamp(-32.0, 32.0)
                        }
                    };
                    state.adjust_settings_scroll(scroll_delta);
                } else if state.kind == PanelWindowKind::Main {
                    let rows = match (delta, state.native_scroll_viewport()) {
                        (MouseScrollDelta::PixelDelta(p), Some(view)) => p.y as f32 / view.row_step,
                        _ => zoom_delta,
                    };
                    state.scroll_native_candidates(rows);
                }
                state.window.request_redraw();
            }
            WindowEvent::PinchGesture { delta, .. } => {
                if state.kind == PanelWindowKind::Main && !state.chrome.compact_mode {
                    let magnitude = gesture_direction(delta);
                    if magnitude > 0.0 {
                        state.adjust_window_scale(1);
                    } else if magnitude < 0.0 {
                        state.adjust_window_scale(-1);
                    }
                }
                state.window.request_redraw();
            }
            WindowEvent::DoubleTapGesture { .. } => {
                if state.kind == PanelWindowKind::Main && !state.chrome.compact_mode {
                    state.reset_window_scale();
                }
                state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let Err(err) = state.render() {
                    match err {
                        SurfaceError::Lost | SurfaceError::Outdated => {
                            state.recover_surface();
                        }
                        SurfaceError::OutOfMemory => {
                            if allow_exit {
                                event_loop.exit();
                            }
                        }
                        SurfaceError::Timeout | SurfaceError::Other => {}
                    }
                }
            }
            _ => {}
        }
    });
    if dispatched.is_none() {
        return false;
    }
    state.sync_text_input_after_dispatch();
    state.update_pointer_cursor();
    true
}

fn dismisses_hover_tooltip(event: &WindowEvent) -> bool {
    matches!(
        event,
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            ..
        } | WindowEvent::KeyboardInput { .. }
            | WindowEvent::Ime(_)
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::Touch(_)
            | WindowEvent::PinchGesture { .. }
            | WindowEvent::DoubleTapGesture { .. }
            | WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. }
    )
}

fn event_is_safe_while_unfocused(event: &WindowEvent, non_focusing_panel: bool) -> bool {
    matches!(
        event,
        WindowEvent::Focused(_)
            | WindowEvent::CursorLeft { .. }
            | WindowEvent::CloseRequested
            | WindowEvent::Resized(_)
            | WindowEvent::Moved(_)
            | WindowEvent::ScaleFactorChanged { .. }
            | WindowEvent::RedrawRequested
            | WindowEvent::Occluded(_)
    ) || (non_focusing_panel
        && matches!(
            event,
            WindowEvent::CursorMoved { .. }
                | WindowEvent::X11MouseButtonPosition { .. }
                | WindowEvent::CursorEntered { .. }
                | WindowEvent::CursorLeft { .. }
                | WindowEvent::MouseInput { .. }
                | WindowEvent::MouseWheel { .. }
                | WindowEvent::Touch(_)
                | WindowEvent::PinchGesture { .. }
                | WindowEvent::DoubleTapGesture { .. }
        ))
}

#[cfg(test)]
mod tests {
    use super::{
        dismisses_hover_tooltip, event_is_safe_while_unfocused, gesture_direction,
        wheel_vertical_delta,
    };
    use winit::dpi::PhysicalPosition;
    use winit::event::{DeviceId, MouseScrollDelta, WindowEvent};

    #[test]
    fn occlusion_pointer_gate_keeps_lifecycle_and_text_events_separate() {
        use winit::event::{ElementState, Ime, MouseButton, Touch, TouchPhase};
        let device_id = DeviceId::dummy();
        let position = PhysicalPosition::new(20.0, 30.0);
        for event in [
            WindowEvent::CursorMoved {
                device_id,
                position,
            },
            WindowEvent::X11MouseButtonPosition {
                device_id,
                position,
            },
            WindowEvent::CursorEntered { device_id },
            WindowEvent::CursorLeft { device_id },
            WindowEvent::MouseInput {
                device_id,
                state: ElementState::Pressed,
                button: MouseButton::Left,
            },
            WindowEvent::MouseInput {
                device_id,
                state: ElementState::Released,
                button: MouseButton::Left,
            },
            WindowEvent::MouseWheel {
                device_id,
                delta: MouseScrollDelta::LineDelta(0.0, 1.0),
                phase: TouchPhase::Moved,
            },
            WindowEvent::Touch(Touch {
                device_id,
                phase: TouchPhase::Started,
                location: position,
                force: None,
                id: 11,
            }),
            WindowEvent::PinchGesture {
                device_id,
                delta: 0.25,
                phase: TouchPhase::Moved,
            },
            WindowEvent::DoubleTapGesture { device_id },
        ] {
            assert!(super::is_pointer_event(&event), "{event:?}");
        }
        for event in [
            WindowEvent::Occluded(true),
            WindowEvent::Occluded(false),
            WindowEvent::Focused(false),
            WindowEvent::CloseRequested,
            WindowEvent::RedrawRequested,
            WindowEvent::Resized(winit::dpi::PhysicalSize::new(900, 400)),
            WindowEvent::ModifiersChanged(Default::default()),
            WindowEvent::Ime(Ime::Commit("synthetic text".into())),
            WindowEvent::Ime(Ime::Disabled),
        ] {
            assert!(!super::is_pointer_event(&event), "{event:?}");
        }
    }

    #[test]
    fn horizontal_zero_and_nonfinite_scroll_have_no_vertical_action() {
        for y in [0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for x in [0.0, 60.0, -60.0] {
                assert_eq!(
                    wheel_vertical_delta(MouseScrollDelta::PixelDelta(PhysicalPosition::new(x, y))),
                    0.0,
                    "pixel delta ({x}, {y}) must not navigate or zoom"
                );
            }
            assert_eq!(
                wheel_vertical_delta(MouseScrollDelta::LineDelta(1.0, y as f32)),
                0.0,
                "line delta y={y} must not navigate or zoom"
            );
        }
    }

    #[test]
    fn zero_and_nonfinite_pinch_do_not_choose_a_zoom_direction() {
        for delta in [0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(gesture_direction(delta), 0.0, "pinch delta={delta}");
        }
    }

    #[test]
    fn finite_vertical_scroll_and_pinch_keep_their_existing_direction() {
        for (delta, expected) in [
            (0.25, 1.0),
            (-0.25, -1.0),
            (80.0, 1.0),
            (-80.0, -1.0),
            (f64::from_bits(1), 1.0),
            (-f64::from_bits(1), -1.0),
            (f64::MAX, 1.0),
            (-f64::MAX, -1.0),
        ] {
            assert_eq!(
                wheel_vertical_delta(MouseScrollDelta::PixelDelta(PhysicalPosition::new(
                    60.0, delta
                ))),
                expected
            );
            assert_eq!(gesture_direction(delta), expected);
        }
        assert_eq!(
            wheel_vertical_delta(MouseScrollDelta::LineDelta(5.0, 2.0)),
            2.0
        );
        assert_eq!(
            wheel_vertical_delta(MouseScrollDelta::LineDelta(5.0, -2.0)),
            -2.0
        );
    }

    #[test]
    fn scroll_or_press_hides_tooltips_but_redraw_does_not_cancel_pending_hints() {
        use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase};
        for event in [
            WindowEvent::MouseInput {
                device_id: DeviceId::dummy(),
                state: ElementState::Pressed,
                button: MouseButton::Left,
            },
            WindowEvent::MouseWheel {
                device_id: DeviceId::dummy(),
                delta: MouseScrollDelta::LineDelta(0.0, -1.0),
                phase: TouchPhase::Moved,
            },
            WindowEvent::Resized(winit::dpi::PhysicalSize::new(420, 300)),
        ] {
            assert!(dismisses_hover_tooltip(&event));
        }
        assert!(!dismisses_hover_tooltip(&WindowEvent::RedrawRequested));
    }

    #[test]
    fn pointer_exit_always_clears_stale_hover_when_unfocused() {
        let pointer_event = WindowEvent::CursorLeft {
            device_id: DeviceId::dummy(),
        };

        assert!(event_is_safe_while_unfocused(&pointer_event, true));
        assert!(event_is_safe_while_unfocused(&pointer_event, false));
        let press = WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state: winit::event::ElementState::Pressed,
            button: winit::event::MouseButton::Left,
        };
        assert!(event_is_safe_while_unfocused(&press, true));
        assert!(!event_is_safe_while_unfocused(&press, false));
        let button_position = WindowEvent::X11MouseButtonPosition {
            device_id: DeviceId::dummy(),
            position: PhysicalPosition::new(914.0, 402.0),
        };
        assert!(event_is_safe_while_unfocused(&button_position, true));
        assert!(!event_is_safe_while_unfocused(&button_position, false));
    }

    #[test]
    fn lifecycle_and_redraw_events_remain_safe_while_unfocused() {
        assert!(event_is_safe_while_unfocused(
            &WindowEvent::RedrawRequested,
            false,
        ));
        assert!(event_is_safe_while_unfocused(
            &WindowEvent::RedrawRequested,
            true,
        ));
        assert!(event_is_safe_while_unfocused(
            &WindowEvent::Moved(PhysicalPosition::new(240, 160)),
            false,
        ));
    }

    #[test]
    fn non_focusing_mode_never_treats_unfocused_ime_events_as_panel_text() {
        for non_focusing in [false, true] {
            for event in [
                WindowEvent::Ime(winit::event::Ime::Commit("日本語".into())),
                WindowEvent::Ime(winit::event::Ime::Preedit("中文".into(), None)),
                WindowEvent::ModifiersChanged(Default::default()),
            ] {
                assert!(!event_is_safe_while_unfocused(&event, non_focusing));
            }
        }
    }
}
