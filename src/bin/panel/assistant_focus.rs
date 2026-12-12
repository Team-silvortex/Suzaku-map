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

impl PanelApp {
    pub(super) fn route_assistant_focus(
        &mut self,
        events: &ActiveEventLoop,
        id: WindowId,
        event: &WindowEvent,
    ) -> bool {
        match event {
            WindowEvent::Focused(true) => {
                if !matches!(self.assistant_switch, Some(Switch::Held(source)) if source == id) {
                    self.assistant_switch = None;
                }
                // FocusIn can beat FocusOut. The first notification must revoke
                // the old editor before a delayed key or IME commit arrives.
                if let Some(assistant) = self.assistant.as_mut() {
                    if assistant.window.id() != id {
                        assistant.set_assistant_focus(false);
                    } else {
                        for state in self.panel.iter_mut().chain(self.settings.iter_mut()) {
                            if !state.is_focused {
                                continue;
                            }
                            if state.report_view.is_some() {
                                state.handle_report_window_event(
                                    events,
                                    WindowEvent::Focused(false),
                                );
                            } else {
                                state.set_window_focus(false);
                                state.sync_text_input_permission();
                                state.window.request_redraw();
                            }
                        }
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
        if now.saturating_duration_since(since) >= Duration::from_secs(1)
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
            state.window.focus_window();
        }
    }

    pub(super) fn local_panel_available(&self) -> bool {
        self.panel_visible
            && !self.native_auto_shown
            && self.settings.is_none()
            && self.panel.as_ref().is_some_and(|panel| {
                !panel.chrome.compact_mode
                    && !panel.chrome.settings_open
                    && !panel.native.showing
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
            return ready(panel);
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
            if self.assistant.is_none() {
                self.open_assistant(events);
            }
            if let Some(state) = &self.assistant {
                if state.window.is_minimized() == Some(true) {
                    state.window.set_minimized(false);
                }
                self.assistant_switch = Some(Switch::Mapping {
                    assistant: state.window.id(),
                    since: Instant::now(),
                });
                state.window.request_redraw();
            }
        } else {
            // Unlike clicking the seed, this requests focus only. The normal
            // Focused(true) event enables typing in the unchanged local editor.
            if panel
                .text_focus
                .request(&panel.window, panel.runs_without_window_focus)
                .is_err()
            {
                panel.last_commit_feedback =
                    Some("Could not focus the input field. Click it to retry.".into());
                panel.commit_feedback_ticks = 180;
                panel.window.request_redraw();
            }
        }
    }
}
