//! The composer owns only its RAM buffer. It prepares proposals, never grants
//! execution. Native authorization lives on the non-focusing candidate strip.
use super::assistant_view::{AssistantUiAction, AssistantView, PointerSource};
use super::{PanelApp, PanelState};
use winit::{
    event::{ElementState, Ime, MouseButton, TouchPhase, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
};

pub(super) enum AssistantRequest {
    Prepare(String),
    Cancel,
    Close,
}

impl PanelApp {
    pub(super) fn open_assistant(&mut self, events: &ActiveEventLoop) {
        let Some(panel) = self.panel.as_mut() else {
            return;
        };
        panel.assistant_cancel_native();
        if self.assistant.is_none() {
            let chrome = assistant_chrome(&panel.chrome);
            let attrs = super::settings_window_attributes(&chrome)
                .with_active(false)
                .with_title(format!(
                    "Suzaku · {}",
                    panel.chrome.ui_language.tr("Local operation assistant")
                ));
            let created = events
                .create_window(attrs)
                .map_err(|_| ())
                .and_then(|window| {
                    pollster::block_on(PanelState::new_settings(
                        std::sync::Arc::new(window),
                        chrome,
                    ))
                    .map_err(|_| ())
                });
            let Ok(mut state) = created else {
                panel.assistant_control.status = Some("Operation unconfirmed; prepare again");
                return;
            };
            state.assistant_view = Some(AssistantView::new());
            state.chrome.settings_open = false;
            state.chrome.settings_search_focused = false;
            state.sync_text_input_permission();
            self.assistant = Some(state);
        }
        panel.assistant_control.enabled = true;
        panel.invalidate_pointer_scene();
        panel.fit_window_to_content();
        panel.window.request_redraw();
        let state = self.assistant.as_mut().unwrap();
        super::finish_settings_window_creation(&state.window, &panel.window, events);
        state.window.request_redraw();
        self.refresh_assistant_input_owner();
        self.sync_assistant_view();
    }

    pub(super) fn close_assistant(&mut self) {
        if self.assistant.is_none()
            && self
                .panel
                .as_ref()
                .is_none_or(|panel| !panel.assistant_control.enabled)
        {
            return;
        }
        if let Some(panel) = self.panel.as_mut() {
            panel.assistant_control.cancel_proposal();
            panel.assistant_control.enabled = false;
            panel.assistant_control.output = None;
            panel.assistant_pointer_capture = None;
            panel.invalidate_pointer_scene();
            panel.fit_window_to_content();
            panel.window.request_redraw();
        }
        // Drop the composer/history, never persist or copy them into the seed.
        self.assistant = None;
        self.refresh_assistant_input_owner();
    }

    pub(super) fn refresh_assistant_input_owner(&mut self) {
        let owned = self
            .assistant
            .as_ref()
            .is_some_and(|state| state.is_focused || state.assistant_composer_focused)
            || self.settings.as_ref().is_some_and(|state| state.is_focused)
            || self.panel.as_ref().is_some_and(|state| state.is_focused);
        if let Some(panel) = self.panel.as_mut() {
            panel
                .assistant_control
                .own_input(owned, panel.native.frame.as_ref());
        }
    }

    pub(super) fn sync_assistant_view(&mut self) {
        let (Some(panel), Some(state)) = (self.panel.as_mut(), self.assistant.as_mut()) else {
            return;
        };
        // Mirror display choices only, never the seed/settings editor state.
        let font_changed = state.chrome.font_face != panel.chrome.font_face
            || state.chrome.text_smoothing != panel.chrome.text_smoothing;
        let display_changed = font_changed
            || state.chrome.ui_language != panel.chrome.ui_language
            || state.chrome.theme_preset != panel.chrome.theme_preset
            || state.chrome.text_scale != panel.chrome.text_scale
            || state.chrome.hide_system_titlebar != panel.chrome.hide_system_titlebar;
        state.chrome.ui_language = panel.chrome.ui_language;
        state.chrome.theme_preset = panel.chrome.theme_preset;
        state.chrome.text_scale = panel.chrome.text_scale;
        state.chrome.font_face = panel.chrome.font_face;
        state.chrome.text_smoothing = panel.chrome.text_smoothing;
        state.chrome.hide_system_titlebar = panel.chrome.hide_system_titlebar;
        if font_changed {
            state.rebuild_font_atlas();
        }
        if display_changed {
            state.apply_window_decorations();
            state.invalidate_pointer_scene();
            state.window.request_redraw();
        }
        let view = state.assistant_view.as_mut().unwrap();
        view.set_plan(
            panel
                .assistant_control
                .plan_label()
                .map(|key| panel.chrome.ui_language.tr(key)),
        );
        if let Some(status) = panel.assistant_control.status {
            view.set_status(status);
        }
        if let Some(output) = panel.assistant_control.output.take() {
            view.add_message("assistant", &output);
        }
        // Setters are idempotent. A redraw is requested by actual window,
        // proposal, frame or completion events rather than a polling animation.
    }

    pub(super) fn handle_assistant_request(&mut self) {
        let request = self
            .assistant
            .as_mut()
            .and_then(|state| state.assistant_request.take());
        match request {
            Some(AssistantRequest::Close) => {
                self.close_assistant();
                return;
            }
            Some(AssistantRequest::Cancel) => {
                if let Some(panel) = self.panel.as_mut() {
                    panel.assistant_control.cancel_proposal();
                }
            }
            Some(AssistantRequest::Prepare(text)) => {
                if let (Some(panel), Some(state)) = (self.panel.as_mut(), self.assistant.as_mut()) {
                    let view = state.assistant_view.as_mut().unwrap();
                    view.add_message("user", &text);
                    match panel.assistant_control.prepare(&text) {
                        Ok(_) => view.set_status("Proposal ready"),
                        Err(status) => view.set_status(status),
                    }
                }
            }
            None => return,
        }
        self.sync_assistant_view();
        if let Some(state) = &self.assistant {
            state.window.request_redraw();
        }
        if let Some(panel) = &self.panel {
            panel.window.request_redraw();
        }
    }

    pub(super) fn poll_assistant(&mut self) -> bool {
        let Some(panel) = self.panel.as_mut() else {
            return false;
        };
        let before = panel.assistant_control.status;
        if let Some(frame) = panel.assistant_control.poll() {
            panel.receive_native_frame(Some(frame));
            panel.update_native_position();
        }
        let pending = panel.assistant_control.pending();
        let changed =
            before != panel.assistant_control.status || panel.assistant_control.output.is_some();
        if changed {
            panel.window.request_redraw();
        }
        self.sync_assistant_view();
        if changed && let Some(state) = &self.assistant {
            state.window.request_redraw();
        }
        pending
    }
}

fn assistant_chrome(source: &super::PanelChromeState) -> super::PanelChromeState {
    super::PanelChromeState {
        ui_language: source.ui_language,
        theme_preset: source.theme_preset,
        text_scale: source.text_scale,
        font_face: source.font_face,
        text_smoothing: source.text_smoothing,
        text_spacing: source.text_spacing,
        hide_system_titlebar: source.hide_system_titlebar,
        llm_enabled: false,
        input_focused: false,
        ..Default::default()
    }
}

impl PanelState {
    fn assistant_action(&mut self, action: AssistantUiAction) {
        let view = self.assistant_view.as_mut().unwrap();
        self.assistant_request = match action {
            AssistantUiAction::Prepare if !view.is_composing() => {
                Some(AssistantRequest::Prepare(view.composer().into()))
            }
            AssistantUiAction::Quick(command) => Some(AssistantRequest::Prepare(command.into())),
            AssistantUiAction::Cancel => Some(AssistantRequest::Cancel),
            AssistantUiAction::Close => Some(AssistantRequest::Close),
            AssistantUiAction::FocusComposer => {
                self.assistant_composer_focused = true;
                self.window.focus_window();
                self.sync_text_input_permission();
                self.sync_assistant_cursor();
                None
            }
            _ => None,
        };
        self.window.request_redraw();
    }

    fn sync_assistant_cursor(&self) {
        if self.is_focused
            && self.assistant_composer_focused
            && let Some(rect) = self
                .assistant_view
                .as_ref()
                .and_then(AssistantView::composer_rect)
        {
            self.window.set_ime_cursor_area(
                winit::dpi::PhysicalPosition::new(rect[0] as i32, rect[1] as i32),
                winit::dpi::PhysicalSize::new(rect[2].max(1.0) as u32, rect[3].max(1.0) as u32),
            );
        }
    }

    pub(super) fn handle_assistant_ime(&mut self, event: Ime) {
        if !self.is_focused || !self.assistant_composer_focused {
            return;
        }
        let view = self.assistant_view.as_mut().unwrap();
        match event {
            Ime::Preedit(text, cursor) => {
                view.set_preedit(&text, cursor);
            }
            Ime::Commit(text) => {
                view.clear_preedit();
                view.append(&text);
            }
            Ime::Disabled => view.clear_preedit(),
            Ime::Enabled => {}
        }
        self.window.request_redraw();
    }

    pub(super) fn handle_assistant_key(
        &mut self,
        key: PhysicalKey,
        state: ElementState,
        repeat: bool,
        text: Option<&str>,
    ) {
        if !self.is_focused {
            return;
        }
        if state == ElementState::Released {
            self.text_input.consume_owned_hold(key, false);
            if self.assistant_close_key == Some(key) {
                self.assistant_close_key = None;
                self.assistant_request = Some(AssistantRequest::Close);
            }
            return;
        }
        if self.text_input.consume_owned_hold(key, true) {
            return;
        }
        let view = self.assistant_view.as_mut().unwrap();
        if view.is_composing() {
            self.text_input.hold_owned_key(key);
            return;
        }
        if key == PhysicalKey::Code(KeyCode::Escape) {
            self.text_input.hold_owned_key(key);
            if !repeat {
                self.assistant_close_key = Some(key);
            }
        } else if self.assistant_composer_focused
            && super::keyboard::text_modifiers_allowed(self.modifiers)
        {
            if self.modifiers.control_key() || self.modifiers.alt_key() {
                // AltGr and macOS Option may produce real text, but modified
                // Enter/Backspace must not become assistant commands.
                if let Some(text) = text {
                    view.append(text);
                }
                self.window.request_redraw();
                return;
            }
            match key {
                PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                    self.text_input.hold_owned_key(key);
                    if !repeat {
                        self.assistant_action(AssistantUiAction::Prepare);
                    }
                }
                PhysicalKey::Code(KeyCode::Backspace) => {
                    view.backspace();
                }
                _ => {
                    if let Some(text) = text {
                        view.append(text);
                    }
                }
            }
        }
        self.window.request_redraw();
    }

    /// All editor events stay here; never enter settings-search or seed editing.
    pub(super) fn handle_assistant_window_event(
        &mut self,
        events: &ActiveEventLoop,
        event: WindowEvent,
    ) {
        if self.native.occluded && super::input::is_pointer_event(&event) {
            return;
        }
        match event {
            WindowEvent::CloseRequested => self.assistant_request = Some(AssistantRequest::Close),
            WindowEvent::Focused(focused) => {
                self.is_focused = focused;
                self.modifiers = Default::default();
                self.assistant_close_key = None;
                self.text_input.clear_shortcut_hold();
                if !focused {
                    self.assistant_composer_focused = false;
                    self.assistant_view.as_mut().unwrap().clear_preedit();
                }
                self.invalidate_pointer_scene();
                self.sync_text_input_permission();
                self.sync_assistant_cursor();
                self.window.request_redraw();
            }
            WindowEvent::Resized(size) => {
                self.resize(size.width, size.height);
                self.window.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.invalidate_pointer_scene();
                self.window.request_redraw();
            }
            WindowEvent::Occluded(value) => {
                self.native.occluded = value;
                self.invalidate_pointer_scene();
                if value {
                    self.assistant_view.as_mut().unwrap().clear_preedit();
                }
                self.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                super::input::handle_panel_window_event(
                    self,
                    events,
                    WindowEvent::RedrawRequested,
                    false,
                );
                self.sync_assistant_cursor();
            }
            WindowEvent::CursorMoved { position, .. }
            | WindowEvent::X11MouseButtonPosition { position, .. } => {
                self.cursor_position = Some((position.x as f32, position.y as f32));
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor_position = None;
                self.assistant_view.as_mut().unwrap().invalidate();
            }
            _ if !self.is_focused => {}
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::Ime(event) => self.handle_assistant_ime(event),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if let Some((x, y)) = self.cursor_position {
                    let view = self.assistant_view.as_mut().unwrap();
                    if state == ElementState::Pressed {
                        view.press([x, y], PointerSource::Mouse);
                    } else if let Some(action) = view.release([x, y], PointerSource::Mouse) {
                        self.assistant_action(action);
                    }
                } else {
                    self.assistant_view.as_mut().unwrap().invalidate();
                }
            }
            WindowEvent::Touch(touch) => {
                let view = self.assistant_view.as_mut().unwrap();
                let source = PointerSource::Touch(touch.device_id, touch.id);
                let point = [touch.location.x as f32, touch.location.y as f32];
                match touch.phase {
                    TouchPhase::Started => {
                        view.press(point, source);
                    }
                    TouchPhase::Ended => {
                        if let Some(action) = view.release(point, source) {
                            self.assistant_action(action);
                        }
                    }
                    TouchPhase::Cancelled => view.invalidate(),
                    TouchPhase::Moved => {}
                }
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                self.handle_assistant_key(
                    event.physical_key,
                    event.state,
                    event.repeat,
                    event.text.as_deref(),
                );
            }
            _ => {}
        }
    }

    /// Return whether the event belongs to the strip, even if authorization was
    /// invalidated between press and release; it must not fall into a key below.
    pub(super) fn handle_assistant_strip_event(
        &mut self,
        event: &WindowEvent,
    ) -> (bool, Option<super::assistant::StripAction>) {
        let (point, source, phase) = match event {
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => (
                self.cursor_position.map(|(x, y)| [x, y]),
                PointerSource::Mouse,
                if *state == ElementState::Pressed {
                    TouchPhase::Started
                } else {
                    TouchPhase::Ended
                },
            ),
            WindowEvent::Touch(touch) => (
                Some([touch.location.x as f32, touch.location.y as f32]),
                PointerSource::Touch(touch.device_id, touch.id),
                touch.phase,
            ),
            _ => return (false, None),
        };
        let captured = self.assistant_pointer_capture.is_some();
        // A gesture that began in the input scene keeps its real release. In
        // particular, a second touch on this strip must not strand that owner.
        if !captured
            && (self.interaction.touch_owner.is_some()
                || self.interaction.press_start_cursor.is_some())
        {
            self.assistant_strip_invalidate();
            return (false, None);
        }
        let inside = point.is_some_and(|point| self.assistant_strip_contains(point));
        if !captured && !inside {
            return (false, None);
        }
        if self.native.occluded {
            self.assistant_strip_invalidate();
            self.assistant_pointer_capture = None;
            return (true, None);
        }
        let mut action = None;
        match phase {
            TouchPhase::Started => {
                if captured
                    || self.interaction.touch_owner.is_some()
                    || self.interaction.press_start_cursor.is_some()
                {
                    self.assistant_strip_invalidate();
                } else if let Some(point) = point {
                    self.assistant_strip_press(point, source);
                }
                self.assistant_pointer_capture = Some(source);
            }
            TouchPhase::Ended => {
                if self.assistant_pointer_capture == Some(source) {
                    if let Some(point) = point {
                        action = self.assistant_strip_release(point, source);
                    }
                } else {
                    self.assistant_strip_invalidate();
                }
                self.assistant_pointer_capture = None;
            }
            TouchPhase::Cancelled => {
                self.assistant_strip_invalidate();
                self.assistant_pointer_capture = None;
            }
            TouchPhase::Moved => {}
        }
        self.window.request_redraw();
        (true, action)
    }
}
