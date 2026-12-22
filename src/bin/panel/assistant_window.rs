//! Native edits require the candidate strip. Settings and translation
//! preparation use a separate, explicitly reviewed action in this window.
use super::assistant::SettingsReview;
use super::assistant_plan::SettingsTask;
use super::assistant_settings::{
    AssistantSettings, Kind as SettingsKind, Operation as SettingsOperation,
};
use super::assistant_view::{AssistantUiAction, AssistantView, PointerSource, READY};
use super::{PanelApp, PanelState};
use suzaku_map::assistant::{AssistantError, AssistantRuntime};
use suzaku_map::languages::BuiltinLanguage;
use suzaku_map::model::{HttpAssistantProvider, ModelConnection, ModelScope};
use winit::{
    event::{ElementState, Ime, MouseButton, TouchPhase, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
};

pub(super) enum AssistantRequest {
    Prepare(String),
    ConfirmSettings(SettingsReview),
    Cancel,
    Close,
    ModelSettings(AssistantUiAction),
}

impl PanelApp {
    pub(super) fn open_assistant(&mut self, events: &ActiveEventLoop) {
        if self.panel.is_none() {
            return;
        }
        // Reopening from the panel or tray can bring the assistant forward
        // after Enter. An application still editing a draft keeps the keyboard.
        let revisit = self.assistant.is_some()
            && self.local_panel_available()
            && self.panel.as_ref().is_some_and(|panel| {
                panel.is_focused
                    || (panel.native_panel_idle()
                        && panel
                            .native
                            .frame
                            .as_ref()
                            .is_some_and(|frame| frame.focused))
            });
        if self.assistant_settings.is_none() {
            self.assistant_settings = AssistantSettings::start().ok();
        }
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
                    panel.chrome.ui_language.tr("Assistant")
                ));
            let created = events
                .create_window(attrs)
                .map_err(|_| ())
                .and_then(|window| {
                    pollster::block_on(panel.new_auxiliary(std::sync::Arc::new(window), chrome))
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
        if revisit {
            panel.text_focus.focus_auxiliary(&state.window);
        }
        state.window.request_redraw();
        self.refresh_assistant_input_owner();
        self.sync_assistant_view();
    }

    pub(super) fn close_assistant(&mut self) {
        self.assistant_switch = None;
        if self.assistant.is_none()
            && self
                .panel
                .as_ref()
                .is_none_or(|panel| !panel.assistant_control.enabled)
        {
            return;
        }
        self.retire_assistant_conversation();
        if let Some(panel) = self.panel.as_mut() {
            panel.interaction.assistant_cards = None;
            panel.assistant_control.enabled = false;
            panel.assistant_pointer_capture = None;
            panel.invalidate_pointer_scene();
            panel.fit_window_to_content();
            panel.window.request_redraw();
        }
        // Drop the composer/history, never persist or copy them into the seed.
        self.assistant = None;
        self.refresh_assistant_input_owner();
    }

    /// Retire the previous conversation at the user's action, never again on
    /// the file worker's receipt. A local command can be prepared during Load.
    fn retire_assistant_conversation(&mut self) {
        let model_pending = self
            .assistant_model
            .as_ref()
            .is_some_and(AssistantRuntime::is_pending);
        if let Some(runtime) = &mut self.assistant_model {
            runtime.clear();
        }
        if let Some(panel) = &mut self.panel {
            let control = &mut panel.assistant_control;
            control.status = None;
            control.cancel_proposal();
            control.output = None;
            if model_pending {
                control.status = Some(assistant_error_status(AssistantError::Cancelled));
            }
        }
        if let Some(state) = &mut self.assistant {
            state.assistant_view.as_mut().unwrap().clear_messages();
        }
    }

    pub(super) fn refresh_assistant_input_owner(&mut self) {
        self.sync_auxiliary_layer(false);
        let owned = self
            .assistant
            .as_ref()
            .is_some_and(|state| state.is_focused || state.assistant_editor_focused())
            || self.settings.as_ref().is_some_and(|state| state.is_focused)
            || self.panel.as_ref().is_some_and(|state| state.is_focused);
        if let Some(panel) = self.panel.as_mut() {
            panel
                .assistant_control
                .own_input(owned, panel.native.frame.as_ref());
        }
    }

    fn can_review_settings(&self) -> bool {
        if self.assistant_language_pending() {
            return false;
        }
        if self.panel.as_ref().is_some_and(|panel| {
            matches!(
                panel.assistant_control.settings_task(),
                Some(SettingsTask::Translation(_))
            )
        }) {
            // A tool choice never needs access to the host or model.
            return true;
        }
        cfg!(target_os = "linux")
            && self.tray.is_some()
            && self.last_native_ime_settings.is_some()
            && self.panel.as_ref().is_some_and(|panel| {
                self.ime_settings_sync.is_idle(&panel.chrome)
                    && panel.chrome.completion_mode == panel.confirmed_completion_mode
            })
    }

    fn confirm_assistant_settings(&mut self, review: SettingsReview) {
        let ready = self.can_review_settings();
        let Some(panel) = &mut self.panel else { return };
        if !panel
            .assistant_control
            .confirm_settings(&mut panel.chrome, review, ready)
        {
            return;
        }
        match review.task {
            SettingsTask::InputLanguage(language) => {
                self.request_assistant_language(language);
                return;
            }
            SettingsTask::Translation(target) => {
                let prepared = self.settings.is_none()
                    && self.native_hidden_context.is_none()
                    && panel.prepare_assistant_translation(target);
                panel.assistant_control.status = Some(if prepared {
                    "Review the draft in the panel, then choose Translate"
                } else {
                    "Finish the active task and reopen the translator"
                });
                if prepared {
                    if !self.panel_visible {
                        self.apply_panel_visibility(true);
                    }
                    self.native_auto_shown = false;
                }
                return;
            }
            SettingsTask::ReadCompletion => return,
            SettingsTask::SetCompletion(_) => {}
        }
        if let Some(settings) = &mut self.settings {
            settings.chrome.completion_mode = panel.chrome.completion_mode;
            settings.chrome.completion_pending = panel.chrome.completion_pending;
            settings.chrome.completion_edit_generation = panel.chrome.completion_edit_generation;
            settings.last_scene = None;
            settings.window.request_redraw();
        }
        self.push_panel_ime_settings();
    }

    pub(super) fn assistant_language_finished(&mut self, language: BuiltinLanguage, success: bool) {
        if let Some(panel) = &mut self.panel {
            panel.assistant_control.finish_language(language, success);
            panel.window.request_redraw();
        }
        self.sync_assistant_view();
        if let Some(state) = &self.assistant {
            state.window.request_redraw();
        }
    }

    pub(super) fn assistant_completion_unconfirmed(&mut self) {
        if let Some(panel) = &mut self.panel {
            panel.assistant_control.finish_completion(None);
        }
    }

    pub(super) fn observe_assistant_input_settings(&mut self, write_finished: bool) {
        if let (Some(panel), Some(settings)) = (&mut self.panel, &self.last_native_ime_settings) {
            panel
                .assistant_control
                .observe_input_language(settings.language);
        }
        if write_finished && let Some(panel) = &mut self.panel {
            // A newer manual choice may already be waiting for the next write.
            // Do not present the older receipt as the user's current choice.
            let confirmed =
                (!panel.chrome.completion_pending).then_some(panel.confirmed_completion_mode);
            panel.assistant_control.finish_completion(confirmed);
        }
        self.sync_assistant_view();
        if write_finished && let Some(state) = &self.assistant {
            state.window.request_redraw();
        }
    }

    pub(super) fn sync_assistant_view(&mut self) {
        let ready = self.can_review_settings();
        let panel_available = self.local_panel_available();
        let (Some(panel), Some(state)) = (self.panel.as_mut(), self.assistant.as_mut()) else {
            return;
        };
        // Mirror display choices only, never the seed/settings editor state.
        let font_changed = state.chrome.font_face != panel.chrome.font_face
            || state.chrome.text_smoothing != panel.chrome.text_smoothing;
        let display_changed = font_changed
            || state.chrome.ui_language != panel.chrome.ui_language
            || state.chrome.theme_preset != panel.chrome.active_theme()
            || state.chrome.text_scale != panel.chrome.text_scale
            || state.chrome.hide_system_titlebar != panel.chrome.hide_system_titlebar;
        state.chrome.ui_language = panel.chrome.ui_language;
        state.chrome.theme_preset = panel.chrome.active_theme();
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
        if view.set_panel_available(panel_available) {
            state.window.request_redraw();
        }
        view.set_plan(panel.assistant_control.plan_preview().as_deref());
        if view.set_settings_review(
            panel
                .assistant_control
                .settings_review(&panel.chrome, ready),
        ) {
            state.window.request_redraw();
        }
        view.set_model_state(
            &self.assistant_model_config,
            self.assistant_model
                .as_ref()
                .is_some_and(AssistantRuntime::is_busy),
        );
        view.set_storage_state(
            self.assistant_settings.as_ref().map_or(
                "Assistant settings unavailable; changes are not saved",
                AssistantSettings::status,
            ),
            self.assistant_settings
                .as_ref()
                .is_some_and(AssistantSettings::is_busy),
        );
        view.set_status(panel.assistant_control.status.unwrap_or(READY));
        if let Some(output) = panel.assistant_control.output.take() {
            view.add_native_result(&output);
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
                let model_pending = self
                    .assistant_model
                    .as_ref()
                    .is_some_and(AssistantRuntime::is_pending);
                if let Some(runtime) = &mut self.assistant_model {
                    runtime.cancel();
                }
                if let Some(panel) = self.panel.as_mut() {
                    panel.assistant_control.cancel_proposal();
                    if model_pending {
                        panel.assistant_control.status =
                            Some(assistant_error_status(AssistantError::Cancelled));
                    }
                }
            }
            Some(AssistantRequest::Prepare(text)) => {
                if text.trim_start().starts_with('/') {
                    if let Some(runtime) = &mut self.assistant_model {
                        runtime.cancel();
                    }
                    if let (Some(panel), Some(state)) =
                        (self.panel.as_mut(), self.assistant.as_mut())
                    {
                        let view = state.assistant_view.as_mut().unwrap();
                        view.add_message("user", &text);
                        match panel.assistant_control.prepare(&text) {
                            Ok(_) => view.set_status("Proposal ready"),
                            Err(status) => view.set_status(status),
                        }
                    }
                } else if !self
                    .assistant_settings
                    .as_ref()
                    .is_some_and(AssistantSettings::is_busy)
                    && let Err(error) = self.send_assistant_message(&text)
                    && let Some(panel) = &mut self.panel
                {
                    panel.assistant_control.status = Some(assistant_error_status(error));
                }
            }
            Some(AssistantRequest::ConfirmSettings(review)) => {
                self.confirm_assistant_settings(review);
            }
            Some(AssistantRequest::ModelSettings(action)) => {
                if let Err(error) = self.change_assistant_model_settings(action)
                    && let Some(panel) = &mut self.panel
                {
                    panel.assistant_control.status = Some(assistant_error_status(error));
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
        let storage_completion = self
            .assistant_settings
            .as_mut()
            .and_then(AssistantSettings::poll);
        let storage_changed = storage_completion.is_some();
        if let Some(completion) = storage_completion
            && completion.kind == SettingsKind::Load
        {
            // Loading never sends a request or recovers any previous proposal.
            // A failed load keeps the fail-closed default selected at reload.
            if let Ok(config) = completion.result {
                let _ = self.apply_assistant_config(config.unwrap_or_default(), true);
            }
        }
        let storage_busy = self
            .assistant_settings
            .as_ref()
            .is_some_and(AssistantSettings::is_busy);
        let model_was_busy = self
            .assistant_model
            .as_ref()
            .is_some_and(AssistantRuntime::is_busy);
        let model_completion = self
            .assistant_model
            .as_mut()
            .and_then(AssistantRuntime::poll);
        let model_busy = self
            .assistant_model
            .as_ref()
            .is_some_and(AssistantRuntime::is_busy);
        let Some(panel) = self.panel.as_mut() else {
            return model_busy || storage_busy;
        };
        let before = panel.assistant_control.status;
        let model_changed = model_completion.is_some() || model_was_busy != model_busy;
        if let Some(completion) = model_completion
            && let Some(state) = self.assistant.as_mut()
        {
            match completion {
                Ok(response) => {
                    state
                        .assistant_view
                        .as_mut()
                        .unwrap()
                        .add_message("assistant", &response.message);
                    panel.assistant_control.status = Some("Assistant reply ready");
                    if let Some(proposal) = response.proposal
                        && let Err(status) = panel.assistant_control.prepare_model(&proposal)
                    {
                        panel.assistant_control.status = Some(status);
                    }
                }
                Err(error) => panel.assistant_control.status = Some(assistant_error_status(error)),
            }
        }
        let native_changed = panel.poll_assistant_native();
        let pending = panel.assistant_control.pending() || model_busy || storage_busy;
        let changed = storage_changed
            || model_changed
            || native_changed
            || before != panel.assistant_control.status
            || panel.assistant_control.output.is_some();
        if changed {
            panel.window.request_redraw();
        }
        self.sync_assistant_view();
        if changed && let Some(state) = &self.assistant {
            state.window.request_redraw();
        }
        pending
    }

    fn send_assistant_message(&mut self, text: &str) -> Result<(), AssistantError> {
        if self
            .panel
            .as_ref()
            .is_some_and(|panel| panel.assistant_control.pending())
        {
            return Err(AssistantError::Busy);
        }
        if self.assistant_model.is_none() {
            self.assistant_model = Some(AssistantRuntime::new(
                self.assistant_model_config.clone(),
                std::sync::Arc::new(|config| {
                    Ok(Box::new(HttpAssistantProvider::new(config.clone())?))
                }),
            )?);
        }
        self.assistant_model.as_mut().unwrap().begin(text)?;
        if let Some(panel) = &mut self.panel {
            panel.assistant_control.cancel_proposal();
            panel.assistant_control.output = None;
            panel.assistant_control.status = Some("Assistant request pending");
        }
        if let Some(state) = &mut self.assistant {
            let view = state.assistant_view.as_mut().unwrap();
            view.add_message("user", text);
            view.clear_composer_if_matches(text);
        }
        Ok(())
    }

    fn change_assistant_model_settings(
        &mut self,
        action: AssistantUiAction,
    ) -> Result<(), AssistantError> {
        if self
            .assistant_settings
            .as_ref()
            .is_some_and(AssistantSettings::is_busy)
        {
            return Ok(());
        }
        if matches!(
            action,
            AssistantUiAction::ReloadModelSettings | AssistantUiAction::ClearModelSettings
        ) {
            // Even reloading identical settings must retire in-flight replies.
            self.retire_assistant_conversation();
            self.apply_assistant_config(Default::default(), false)?;
            if let Some(state) = &mut self.assistant {
                state
                    .assistant_view
                    .as_mut()
                    .unwrap()
                    .reset_model_draft(None);
            }
            if let Some(settings) = &mut self.assistant_settings {
                let operation = if action == AssistantUiAction::ReloadModelSettings {
                    SettingsOperation::Load
                } else {
                    SettingsOperation::Clear
                };
                let _ = settings.submit(operation);
            }
            return Ok(());
        }
        let mut config = self.assistant_model_config.clone();
        match action {
            AssistantUiAction::UseInputConnection => {
                let source = self
                    .panel
                    .as_ref()
                    .and_then(|panel| panel.confirmed_model_config.clone())
                    .unwrap_or_default();
                config.set_connection(Some(ModelConnection::from(&source)))?;
            }
            AssistantUiAction::ToggleModelEnabled => {
                // Recheck a queued click against the current settings editor.
                // An unapplied recipient must not silently enable the old one.
                if !config.enabled
                    && !self
                        .assistant
                        .as_ref()
                        .and_then(|state| state.assistant_view.as_ref())
                        .is_some_and(AssistantView::can_toggle_model)
                {
                    return Ok(());
                }
                config.enabled = !config.enabled;
            }
            AssistantUiAction::ToggleCloudConsent => {
                if !config.cloud_consent {
                    let displayed = self
                        .assistant
                        .as_ref()
                        .and_then(|state| state.assistant_view.as_ref())
                        .ok_or(AssistantError::InvalidConfiguration)?
                        .model_connection_draft()?;
                    if config.connection.as_ref() != Some(&displayed) {
                        return Err(AssistantError::InvalidConfiguration);
                    }
                }
                if config
                    .connection
                    .as_ref()
                    .is_none_or(|connection| connection.scope != ModelScope::Cloud)
                {
                    return Err(AssistantError::InvalidConfiguration);
                }
                config.cloud_consent = !config.cloud_consent;
            }
            AssistantUiAction::ApplyModelSettings => {
                let connection = self
                    .assistant
                    .as_ref()
                    .and_then(|state| state.assistant_view.as_ref())
                    .ok_or(AssistantError::InvalidConfiguration)?
                    .model_connection_draft()?;
                config.set_connection(Some(connection))?;
            }
            _ => return Ok(()),
        }
        config.validate()?;
        if config != self.assistant_model_config {
            self.retire_assistant_conversation();
        }
        self.apply_assistant_config(config, false)?;
        if action == AssistantUiAction::UseInputConnection
            && let Some(state) = &mut self.assistant
        {
            state
                .assistant_view
                .as_mut()
                .unwrap()
                .reset_model_draft(self.assistant_model_config.connection.as_ref());
        }
        // Persist even when unchanged: Apply is also an explicit retry after a
        // transient write failure. Never claim durability before the worker ack.
        if let Some(settings) = &mut self.assistant_settings {
            let _ = settings.submit(SettingsOperation::Save(self.assistant_model_config.clone()));
        }
        Ok(())
    }

    fn apply_assistant_config(
        &mut self,
        mut config: suzaku_map::assistant::AssistantConfig,
        restore_saved_consent: bool,
    ) -> Result<(), AssistantError> {
        config.validate()?;
        if config != self.assistant_model_config {
            if let Some(runtime) = &mut self.assistant_model {
                config = apply_runtime_config(runtime, config, restore_saved_consent)?;
            }
            self.assistant_model_config = config;
        }
        Ok(())
    }
}

fn apply_runtime_config(
    runtime: &mut AssistantRuntime,
    config: suzaku_map::assistant::AssistantConfig,
    restore_saved_consent: bool,
) -> Result<suzaku_map::assistant::AssistantConfig, AssistantError> {
    runtime.set_config(config.clone())?;
    if restore_saved_consent && config.cloud_consent && !runtime.config().cloud_consent {
        // Only a successful private-file Load may restore persisted consent.
        // The first call establishes the identity and revokes any old lease;
        // this second same-identity call restores its saved choice. Ordinary
        // edits/copies still cannot carry consent to a different recipient.
        runtime.set_config(config)?;
    }
    Ok(runtime.config().clone())
}

fn assistant_error_status(error: AssistantError) -> &'static str {
    match error {
        AssistantError::Disabled => "Assistant model is disabled",
        AssistantError::CloudConsentRequired => "Separate assistant cloud consent is required",
        AssistantError::Busy => "Assistant request pending",
        AssistantError::InvalidConfiguration => "Invalid assistant configuration",
        AssistantError::ModelRequired => "Select an explicit assistant model",
        AssistantError::CredentialsMissing => "Assistant credential missing, locked or invalid",
        AssistantError::AccessDenied => "Assistant service denied access",
        AssistantError::RateLimited => "Assistant service rate limit reached",
        AssistantError::QuotaExceeded => "Assistant service quota exhausted",
        AssistantError::Timeout => "Assistant request timed out; execution or billing is unknown",
        AssistantError::Cancelled => "Assistant request cancelled; execution or billing is unknown",
        AssistantError::InvalidRequest => "Invalid or oversized assistant request",
        AssistantError::InvalidResponse | AssistantError::InvalidProposal => {
            "Invalid assistant response"
        }
        AssistantError::StaleResult => "Assistant result expired",
        _ => "Assistant provider is unavailable",
    }
}

fn assistant_chrome(source: &super::PanelChromeState) -> super::PanelChromeState {
    super::PanelChromeState {
        ui_language: source.ui_language,
        theme_preset: source.active_theme(),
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
    pub(super) fn focus_chat_from_home(&mut self) {
        if let Some(view) = self.assistant_view.as_mut()
            && !view.editing_model_settings()
            && !view.is_composing()
        {
            view.focus_composer();
            self.sync_text_input_permission();
            self.sync_assistant_cursor();
        }
    }

    pub(super) fn assistant_editor_focused(&self) -> bool {
        self.assistant_view
            .as_ref()
            .is_some_and(AssistantView::editor_focused)
    }

    fn assistant_action(&mut self, action: AssistantUiAction) {
        self.assistant_escape_action = None;
        let view = self.assistant_view.as_mut().unwrap();
        let Some(action) = view.confirm_action(action) else {
            self.window.request_redraw();
            return;
        };
        self.assistant_request = match action {
            AssistantUiAction::Prepare if !view.is_composing() => {
                if view.editing_model_settings() {
                    Some(AssistantRequest::ModelSettings(
                        AssistantUiAction::ApplyModelSettings,
                    ))
                } else {
                    Some(AssistantRequest::Prepare(view.composer().into()))
                }
            }
            AssistantUiAction::Quick(command) => Some(AssistantRequest::Prepare(command.into())),
            AssistantUiAction::ConfirmSettings(review) => {
                Some(AssistantRequest::ConfirmSettings(review))
            }
            AssistantUiAction::Cancel => Some(AssistantRequest::Cancel),
            AssistantUiAction::Close => Some(AssistantRequest::Close),
            AssistantUiAction::ToggleModelSettings => {
                view.toggle_model_settings();
                self.sync_text_input_permission();
                None
            }
            AssistantUiAction::FocusModelField(field) => {
                view.focus_model_field(field);
                self.sync_text_input_permission();
                self.sync_assistant_cursor();
                None
            }
            AssistantUiAction::CycleModelScope => {
                view.cycle_model_scope();
                None
            }
            AssistantUiAction::CycleModelProtocol => {
                view.cycle_model_protocol();
                None
            }
            AssistantUiAction::PreviousPage => {
                view.previous_page();
                None
            }
            AssistantUiAction::NextPage => {
                view.next_page();
                None
            }
            AssistantUiAction::UseInputConnection
            | AssistantUiAction::ToggleModelEnabled
            | AssistantUiAction::ToggleCloudConsent
            | AssistantUiAction::ReloadModelSettings
            | AssistantUiAction::ClearModelSettings
            | AssistantUiAction::ApplyModelSettings => {
                Some(AssistantRequest::ModelSettings(action))
            }
            AssistantUiAction::FocusComposer => {
                view.focus_composer();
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
            && self.assistant_editor_focused()
            && let Some(rect) = self
                .assistant_view
                .as_ref()
                .and_then(AssistantView::ime_cursor_rect)
        {
            self.window.set_ime_cursor_area(
                winit::dpi::PhysicalPosition::new(rect[0] as i32, rect[1] as i32),
                winit::dpi::PhysicalSize::new(rect[2].max(1.0) as u32, rect[3].max(1.0) as u32),
            );
        }
    }

    pub(super) fn handle_assistant_ime(&mut self, event: Ime) {
        if !self.is_focused || self.native.occluded || !self.assistant_editor_focused() {
            return;
        }
        let view = self.assistant_view.as_mut().unwrap();
        if !view.editor_presented() {
            return;
        }
        match event {
            Ime::Preedit(text, cursor) => {
                self.assistant_escape_action = None;
                view.set_preedit(&text, cursor);
            }
            Ime::Commit(text) => {
                self.assistant_escape_action = None;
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
            if let PhysicalKey::Code(code) = key {
                self.assistant_view.as_mut().unwrap().release_edit_key(code);
            }
            if key == PhysicalKey::Code(KeyCode::Escape)
                && let Some(action) = self.assistant_escape_action.take()
                && self.modifiers.is_empty()
                && !self.native.occluded
                && !self.assistant_view.as_ref().unwrap().is_composing()
            {
                self.assistant_action(action);
            }
            return;
        }
        if self.native.occluded || self.text_input.consume_owned_hold(key, true) {
            return;
        }
        self.assistant_escape_action = None;
        let view = self.assistant_view.as_mut().unwrap();
        if view.is_composing() {
            self.text_input.hold_owned_key(key);
            return;
        }
        if key == PhysicalKey::Code(KeyCode::Escape) {
            self.text_input.hold_owned_key(key);
            if !repeat && self.modifiers.is_empty() {
                // Bind the release to the surface the user actually saw.
                self.assistant_escape_action = Some(if view.editing_model_settings() {
                    AssistantUiAction::ToggleModelSettings
                } else {
                    AssistantUiAction::Close
                });
            }
        } else if key == PhysicalKey::Code(KeyCode::Tab) {
            self.text_input.hold_owned_key(key);
            if !repeat
                && !self.modifiers.control_key()
                && !self.modifiers.alt_key()
                && !self.modifiers.super_key()
                && let Some(action) = view.tab_target(self.modifiers.shift_key())
            {
                self.assistant_action(action);
            }
        } else if !view.editing_model_settings()
            && !self.modifiers.control_key()
            && !self.modifiers.alt_key()
            && !self.modifiers.super_key()
            && matches!(key, PhysicalKey::Code(KeyCode::PageUp | KeyCode::PageDown))
        {
            self.text_input.hold_owned_key(key);
            if key == PhysicalKey::Code(KeyCode::PageDown) {
                view.next_page();
            } else {
                view.previous_page();
            }
        } else if view.editor_focused() && super::keyboard::text_modifiers_allowed(self.modifiers) {
            if !view.editor_presented() {
                self.text_input.hold_owned_key(key);
                return;
            }
            match key {
                PhysicalKey::Code(code) if !view.accept_edit_press(code, repeat) => return,
                PhysicalKey::Unidentified(_) if repeat => return,
                _ => {}
            }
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
                    if !repeat && self.modifiers.is_empty() {
                        self.assistant_action(AssistantUiAction::Prepare);
                    }
                }
                PhysicalKey::Code(KeyCode::Backspace) => {
                    view.backspace();
                }
                PhysicalKey::Code(
                    code @ (KeyCode::ArrowLeft
                    | KeyCode::ArrowRight
                    | KeyCode::Home
                    | KeyCode::End
                    | KeyCode::Delete),
                ) => {
                    view.edit_key(code);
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

    pub(super) fn set_assistant_focus(&mut self, focused: bool) {
        if self.is_focused == focused {
            return;
        }
        self.is_focused = focused;
        self.modifiers = Default::default();
        self.assistant_escape_action = None;
        self.text_input.clear_shortcut_hold();
        if !focused {
            self.assistant_view.as_mut().unwrap().blur_editor();
        }
        self.invalidate_pointer_scene();
        self.sync_text_input_permission();
        self.sync_assistant_cursor();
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
            WindowEvent::Focused(focused) => self.set_assistant_focus(focused),
            WindowEvent::Resized(size) => {
                self.assistant_view.as_mut().unwrap().unpresent();
                self.resize(size.width, size.height);
                self.window.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.assistant_view.as_mut().unwrap().unpresent();
                self.invalidate_pointer_scene();
                self.window.request_redraw();
            }
            WindowEvent::Occluded(value) => {
                self.native.occluded = value;
                self.invalidate_pointer_scene();
                if value {
                    self.assistant_escape_action = None;
                    self.assistant_view.as_mut().unwrap().unpresent();
                    self.assistant_view.as_mut().unwrap().blur_editor();
                    self.sync_text_input_permission();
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
                self.assistant_view.as_mut().unwrap().cancel_press();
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
                    self.assistant_view.as_mut().unwrap().cancel_press();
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
                    TouchPhase::Cancelled => view.cancel_press(),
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

#[cfg(test)]
mod persistence_tests {
    use super::*;
    use suzaku_map::assistant::AssistantConfig;
    use suzaku_map::model::ModelProtocol;

    #[test]
    fn cancelling_distinguishes_idle_proposal_and_handed_off_write() {
        let mut control = super::super::assistant::AssistantControl::default();
        control.enabled = true;
        let mut chrome = super::super::PanelChromeState::default();
        control.cancel_proposal();
        assert_eq!(control.status, None);
        control.prepare("/completion deep").unwrap();
        control.cancel_proposal();
        assert_eq!(control.status, Some("Proposal cancelled"));

        control.prepare("/completion deep").unwrap();
        let review = control.settings_review(&chrome, true).unwrap();
        assert!(control.confirm_settings(&mut chrome, review, true));
        control.cancel_proposal();
        assert_eq!(control.status, Some("Operation unconfirmed; prepare again"));
        control.finish_completion(Some(chrome.completion_mode));
        assert_eq!(control.status, Some("Operation unconfirmed; prepare again"));
        control.status = Some("Assistant reply ready");
        control.cancel_proposal();
        assert_eq!(control.status, Some("Assistant reply ready"));
    }

    #[test]
    fn saved_consent_restores_after_reload_but_ordinary_recipient_edits_revoke_it() {
        let mut runtime = AssistantRuntime::new(
            Default::default(),
            std::sync::Arc::new(|_| {
                panic!("configuration restoration must never create a provider")
            }),
        )
        .unwrap();
        let saved = AssistantConfig {
            enabled: true,
            connection: Some(ModelConnection {
                scope: ModelScope::Cloud,
                protocol: ModelProtocol::ChatCompletions,
                endpoint: "https://models.example/v1/chat/completions".into(),
                model: "synthetic-model".into(),
                api_key_env: Some("SYNTHETIC_ASSISTANT_KEY".into()),
            }),
            cloud_consent: true,
            ..Default::default()
        };
        let ordinary = apply_runtime_config(&mut runtime, saved.clone(), false).unwrap();
        assert!(!ordinary.cloud_consent);
        apply_runtime_config(&mut runtime, Default::default(), false).unwrap();
        let restored = apply_runtime_config(&mut runtime, saved.clone(), true).unwrap();
        assert!(restored == saved);
        assert!(runtime.history().is_empty());
        assert!(!runtime.is_busy());
        let mut changed = saved;
        changed.connection.as_mut().unwrap().model = "another-synthetic-model".into();
        assert!(
            !apply_runtime_config(&mut runtime, changed, false)
                .unwrap()
                .cloud_consent
        );
    }
}
