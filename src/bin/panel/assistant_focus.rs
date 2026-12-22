//! F6 belongs to Suzaku's own editors. It never selects an external input
//! target, consumes a detached keyboard draft or acts on an assistant proposal.
use super::{PanelApp, PanelState};
use std::time::{Duration, Instant};
use winit::{
    event::{ElementState, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{Key, NamedKey},
    window::WindowId,
};

#[derive(Clone, Copy)]
pub(super) enum Switch {
    Held(WindowId),
    Mapping { assistant: WindowId, since: Instant },
}

/// Carry only the keyboard mode across an explicit F6 round trip. The
/// candidate owner retires this marker on a changed draft or card projection.
#[derive(Clone, Copy)]
pub(super) enum CardReturn {
    Leaving(Instant),
    InAssistant,
    Returning(Instant),
}

const HANDOFF_LIMIT: Duration = Duration::from_secs(1);

impl CardReturn {
    fn assistant_focus(self, focused: bool, now: Instant) -> Option<Self> {
        match (self, focused) {
            (Self::Leaving(start), true)
                if now.saturating_duration_since(start) < HANDOFF_LIMIT =>
            {
                Some(Self::InAssistant)
            }
            // A newly created inactive window can report Focused(false)
            // before its first FocusIn. It has not owned the keyboard yet.
            (Self::Leaving(_) | Self::Returning(_), false) | (Self::InAssistant, true) => {
                Some(self)
            }
            _ => None,
        }
    }
}

#[test]
fn card_return_waits_for_a_real_handoff_and_retires_on_a_detour() {
    let start = Instant::now();
    let leaving = CardReturn::Leaving(start);
    assert!(
        leaving
            .assistant_focus(true, start + HANDOFF_LIMIT)
            .is_none()
    );
    let active = leaving
        .assistant_focus(false, start)
        .unwrap()
        .assistant_focus(true, start)
        .unwrap();
    // Reading a long answer has no timeout. Leaving the assistant for a
    // different application without an explicit F6 return ends this trip.
    let later = start + Duration::from_secs(180);
    assert!(matches!(
        active.assistant_focus(true, later),
        Some(CardReturn::InAssistant)
    ));
    assert!(active.assistant_focus(false, later).is_none());
    assert!(matches!(
        CardReturn::Returning(later).assistant_focus(false, later),
        Some(CardReturn::Returning(_))
    ));
}

impl PanelState {
    pub(super) fn resume_standalone_focus(&mut self) {
        self.chrome.focus_input();
        if let Some(CardReturn::Returning(since)) = self.interaction.assistant_cards.take()
            && since.elapsed() < HANDOFF_LIMIT
            && !self.chrome.input_modes_expanded
            && self.can_enter_numbered_view()
        {
            // The usual presented-card check still owns the next digit.
            self.chrome.blur_input();
        }
    }
}

impl PanelApp {
    pub(super) fn insert_local_chat_draft(&mut self, events: &ActiveEventLoop) {
        if !self.local_panel_available() {
            return;
        }
        let (Some(panel), Some(chat)) = (&mut self.panel, &mut self.assistant) else {
            return;
        };
        let Some(view) = chat.assistant_view.as_mut() else {
            return;
        };
        if panel.native.showing || view.editing_model_settings() || view.is_composing() {
            return;
        }
        let inserted = view.append(&panel.chrome.seed_text);
        panel.assistant_control.status = Some(if inserted {
            "Added to chat draft"
        } else {
            "Chat draft is too long"
        });
        panel.window.request_redraw();
        self.open_assistant_from_home(events);
    }

    // This explicit toolbar action can focus a standalone composer. An IBus
    // popup may open the window, but must not take its application's focus.
    pub(super) fn open_assistant_from_home(&mut self, events: &ActiveEventLoop) {
        let standalone =
            self.local_panel_available() && self.panel.as_ref().is_some_and(|p| !p.native.showing);
        if self.assistant.is_none() {
            self.open_assistant(events);
        }
        if let Some(state) = self.assistant.as_mut() {
            if state.window.is_minimized() == Some(true) {
                state.window.set_minimized(false);
            }
            if standalone {
                state.focus_chat_from_home();
                self.assistant_switch = Some(Switch::Mapping {
                    assistant: state.window.id(),
                    since: Instant::now(),
                });
            }
            state.window.request_redraw();
        }
    }

    pub(super) fn sync_auxiliary_layer(&mut self, geometry_changed: bool) {
        // Use the final owner, including a window closed by a button or Esc.
        // No X11 work on unchanged ownership and geometry.
        if let Some(panel) = self.panel.as_mut()
            && panel.runs_without_window_focus
        {
            let auxiliary = self.assistant.iter().chain(self.settings.iter()).find(|s| {
                self.panel_visible && !panel.is_focused && s.is_focused && !s.native.occluded
            });
            panel.text_focus.sync_auxiliary(
                &panel.window,
                auxiliary.map(|s| s.window.as_ref()),
                geometry_changed,
            );
        }
    }

    pub(super) fn route_assistant_focus(
        &mut self,
        events: &ActiveEventLoop,
        id: WindowId,
        event: &WindowEvent,
    ) -> bool {
        if matches!(
            event,
            WindowEvent::Moved(_)
                | WindowEvent::Resized(_)
                | WindowEvent::ScaleFactorChanged { .. }
        ) {
            self.sync_auxiliary_layer(true);
        }
        if let Some(panel) = self.panel.as_mut() {
            let cards = &mut panel.interaction.assistant_cards;
            let assistant = self.assistant.as_ref().filter(|a| a.window.id() == id);
            match event {
                WindowEvent::Focused(focused) if assistant.is_some() => {
                    *cards = cards.and_then(|mode| mode.assistant_focus(*focused, Instant::now()));
                }
                WindowEvent::Focused(true) if id != panel.window.id() => *cards = None,
                // Input at the source supersedes a pending handoff. IME and
                // occlusion notifications alone can be part of a normal map.
                WindowEvent::KeyboardInput {
                    is_synthetic: false,
                    ..
                }
                | WindowEvent::MouseInput { .. }
                | WindowEvent::Touch(_)
                    if id == panel.window.id() && matches!(cards, Some(CardReturn::Leaving(_))) =>
                {
                    *cards = None;
                }
                _ => {}
            }
        }
        match event {
            WindowEvent::Focused(true) => {
                if !matches!(self.assistant_switch, Some(Switch::Held(source)) if source == id) {
                    self.assistant_switch = None;
                }
                // FocusIn can beat FocusOut. The first notification must revoke
                // the old editor before a delayed key or IME commit arrives.
                if let Some(assistant) = self.assistant.as_mut()
                    && assistant.window.id() != id
                {
                    assistant.set_assistant_focus(false);
                }
                for state in self.panel.iter_mut().chain(self.settings.iter_mut()) {
                    if state.window.id() == id || !state.is_focused {
                        continue;
                    }
                    if state.report_view.is_some() {
                        state.handle_report_window_event(events, WindowEvent::Focused(false));
                    } else {
                        state.set_window_focus(false);
                        state.sync_text_input_permission();
                        state.window.request_redraw();
                    }
                }
                false
            }
            WindowEvent::KeyboardInput {
                event: key,
                is_synthetic: false,
                ..
            } if key.logical_key == Key::Named(NamedKey::F6)
                && self.settings.as_ref().is_none_or(|s| s.window.id() != id) =>
            {
                self.switch_editor_key(events, id, key.state, key.repeat);
                true
            }
            WindowEvent::Focused(false)
            | WindowEvent::Occluded(true)
            | WindowEvent::KeyboardInput {
                is_synthetic: false,
                ..
            }
            | WindowEvent::Ime(_)
            | WindowEvent::ModifiersChanged(_)
            | WindowEvent::MouseInput { .. }
            | WindowEvent::Touch(_)
                if match self.assistant_switch {
                    Some(Switch::Held(source)) => source == id,
                    // Showing the destination can cover the source and start
                    // the new IME context before the WM sends FocusIn.
                    Some(Switch::Mapping { assistant, .. }) => {
                        id != assistant && !matches!(event, WindowEvent::Occluded(true))
                    }
                    None => false,
                } =>
            {
                self.assistant_switch = None;
                false
            }
            _ => false,
        }
    }

    // On X11, focus_window() silently skips a newly mapped or minimized
    // window. Visibility is published *after* the Occluded callback returns.
    // Give this one explicit request a bounded lifetime, without polling a
    // background window or raising it after a switch to another application.
    pub(super) fn focus_mapped_assistant(&mut self, now: Instant) {
        let Some(Switch::Mapping { assistant, since }) = self.assistant_switch else {
            return;
        };
        let Some(state) = self
            .assistant
            .as_ref()
            .filter(|s| s.window.id() == assistant)
        else {
            self.assistant_switch = None;
            return;
        };
        if now.saturating_duration_since(since) >= HANDOFF_LIMIT
            || state.is_focused
            || !self.local_panel_available()
            || !self
                .panel
                .as_ref()
                .is_some_and(|p| p.is_focused && p.modifiers.is_empty())
        {
            self.assistant_switch = None;
        } else if state.window.is_visible() != Some(false)
            && state.window.is_minimized() != Some(true)
        {
            self.assistant_switch = None;
            if let Some(panel) = &mut self.panel {
                panel.text_focus.focus_auxiliary(&state.window);
            }
        }
    }

    pub(super) fn local_panel_available(&self) -> bool {
        self.panel_visible
            && !self.native_auto_shown
            && self.settings.is_none()
            && self.panel.as_ref().is_some_and(|panel| {
                !panel.chrome.compact_mode
                    && !panel.chrome.settings_open
                    && (!panel.native.showing || panel.native_panel_idle())
                    && !panel.native_candidates_busy()
                    && !panel.input_dispatch_guard
                    && !panel.text_input.composing()
            })
    }

    fn can_switch_editor(&self, source: WindowId) -> bool {
        if !self.local_panel_available() {
            return false;
        }
        let ready = |state: &PanelState| {
            state.is_focused && !state.native.occluded && state.modifiers.is_empty()
        };
        if let Some(panel) = self
            .panel
            .as_ref()
            .filter(|panel| panel.window.id() == source)
        {
            return ready(panel) && !panel.native.showing;
        }
        self.assistant.as_ref().is_some_and(|state| {
            state.window.id() == source
                && ready(state)
                && state
                    .assistant_view
                    .as_ref()
                    .is_some_and(|view| !view.is_composing())
        })
    }

    // Act on a matching release so the receiving window never sees a held F6
    // as a command to switch straight back. Recheck the destination as well.
    pub(super) fn switch_editor_key(
        &mut self,
        events: &ActiveEventLoop,
        id: WindowId,
        edge: ElementState,
        repeat: bool,
    ) {
        if edge == ElementState::Pressed {
            if !repeat {
                self.assistant_switch = self.can_switch_editor(id).then_some(Switch::Held(id));
                if let Some(state) = &mut self.assistant {
                    state.assistant_escape_action = None;
                }
            }
            return;
        }
        if !matches!(self.assistant_switch.take(), Some(Switch::Held(source)) if source == id)
            || !self.can_switch_editor(id)
        {
            return;
        }
        let Some(panel) = self.panel.as_mut() else {
            return;
        };
        if id == panel.window.id() {
            let choices = !panel.chrome.input_focused
                && !panel.chrome.input_modes_expanded
                && panel
                    .chrome
                    .sentence_candidate_source_indices
                    .first()
                    .is_some_and(|&index| panel.local_keyboard_choice_presented(index));
            panel.interaction.assistant_cards = None;
            if self.assistant.is_none() {
                self.open_assistant(events);
            }
            if let (Some(state), Some(panel)) = (&self.assistant, &mut self.panel) {
                if state.window.is_minimized() == Some(true) {
                    state.window.set_minimized(false);
                }
                let since = Instant::now();
                panel.interaction.assistant_cards = choices.then_some(CardReturn::Leaving(since));
                self.assistant_switch = Some(Switch::Mapping {
                    assistant: state.window.id(),
                    since,
                });
                state.window.request_redraw();
            }
        } else if let Some(state) = self.assistant.as_ref() {
            let cards = panel.interaction.assistant_cards.take();
            // Only a subsequent Focused(true) may resume a keyboard mode.
            if panel
                .text_focus
                .request_from_auxiliary(
                    &panel.window,
                    &state.window,
                    panel.runs_without_window_focus,
                )
                .is_err()
            {
                panel.last_commit_feedback =
                    Some("Could not focus the input field. Click it to retry.".into());
                panel.commit_feedback_ticks = 180;
                panel.window.request_redraw();
            } else if matches!(cards, Some(CardReturn::InAssistant)) {
                panel.interaction.assistant_cards = Some(CardReturn::Returning(Instant::now()));
            }
        }
    }
}
