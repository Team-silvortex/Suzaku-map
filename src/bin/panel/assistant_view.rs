//! Memory-only conversation and connection editor. This view never sends,
//! evaluates, reads credentials or executes proposals.
use super::assistant::SettingsReview;
use suzaku_map::{
    assistant::{AssistantConfig, AssistantError},
    ime::gpu::{DisplayTextScale, PanelChromeState, RenderScene, ThemePreset},
    model::{DEFAULT_LOCAL_ENDPOINT, ModelConnection, ModelProtocol, ModelScope},
    ui::UiLanguage,
};
use winit::event::DeviceId;
use winit::keyboard::KeyCode;

const MAX_COMPOSER_BYTES: usize = 2048;
const MAX_COMPOSER_SCALARS: usize = 512;

#[path = "assistant_view/history.rs"]
mod history;
#[path = "assistant_view/scene.rs"]
mod scene;

use history::Transcript;

const TITLE: &str = "Assistant";
const MODEL_UNCONFIGURED: &str = "Assistant model not configured";
const MODEL_DISABLED: &str = "Assistant model disabled";
const MODEL_READY: &str = "Assistant model configured";
const MODEL_CONSENT: &str = "Assistant cloud consent required";
const MODEL_PENDING: &str = "Assistant request pending";
const STORAGE_NOT_LOADED: &str = "Assistant settings not loaded";
const STORAGE_UNAVAILABLE: &str = "Assistant settings unavailable; changes are not saved";
const STORAGE_STATUSES: [&str; 14] = [
    STORAGE_NOT_LOADED,
    "Loading assistant settings",
    "Saving assistant settings",
    "Clearing assistant settings",
    "Assistant settings saved",
    "Assistant settings loaded",
    "No saved assistant settings",
    "Assistant settings cleared",
    "Assistant settings changed elsewhere; reload first",
    "Invalid saved assistant settings; clear or repair the file",
    STORAGE_UNAVAILABLE,
    "Assistant settings I/O failed; saved state is unconfirmed",
    "Wait for assistant settings to finish",
    "Assistant settings clear unconfirmed; check before restarting",
];
const BOUNDARY: &str = "Return to target field and authorize once in candidate panel";
pub(super) const READY: &str = "Ready to prepare a local proposal";
const UNAPPLIED: &str = "Changes not applied";
const TAB_EDIT: &str = "Tab to edit";
const RESUME: &str = "Resume at the caret";
const RETURN_PANEL: &str = "Return to the standalone panel";
const DISCARD_CHAT: &str = "Close and discard this conversation";
const FIELD_KEYS: &str = "Tab / Shift+Tab to switch fields · Esc to return";
const CHECK_CONNECTION: &str = "Check the connection before applying";
const QUICK: [(&str, &str); 8] = [
    ("Read draft", "/draft"),
    ("List candidates", "/candidates"),
    ("Next candidate", "/next"),
    ("Adopt", "/adopt"),
    ("Backspace", "/backspace"),
    ("Undo choice", "/undo"),
    ("Continue", "/continue"),
    ("Clear draft", "/clear"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum QuickGroup {
    #[default]
    Edit,
    Candidates,
    Input,
    Translation,
}

impl QuickGroup {
    const TABS: [(Self, &'static str); 4] = [
        (Self::Edit, "Edit"),
        (Self::Candidates, "Candidates"),
        (Self::Input, "Input"),
        (Self::Translation, "Translation"),
    ];

    fn commands(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Edit => &QUICK,
            Self::Candidates => &[
                ("Page back", "/page previous"),
                ("Previous", "/previous"),
                ("Next choice", "/next"),
                ("Page forward", "/page next"),
                ("List", "/candidates"),
                ("Count", "/count"),
                ("Original input", "/seed"),
                ("Adopt", "/adopt"),
            ],
            Self::Input => &[
                ("English", "/input en"),
                ("Simplified Chinese", "/input zh"),
                ("Japanese", "/input ja"),
                ("Standard completion", "/completion standard"),
                ("Completion", "/completion"),
                ("Deep completion", "/completion deep"),
            ],
            Self::Translation => &[
                ("English", "/translate en"),
                ("Simplified Chinese", "/translate zh"),
                ("Japanese", "/translate ja"),
                ("Korean", "/translate ko"),
                ("Spanish", "/translate es"),
                ("French", "/translate fr"),
                ("German", "/translate de"),
                ("Portuguese", "/translate pt"),
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AssistantUiAction {
    Prepare,
    ConfirmSettings(SettingsReview),
    ChooseGroup(QuickGroup),
    Quick(&'static str),
    Cancel,
    Close,
    FocusComposer,
    ToggleModelSettings,
    UseInputConnection,
    ToggleModelEnabled,
    ToggleCloudConsent,
    CycleModelScope,
    CycleModelProtocol,
    FocusModelField(ModelField),
    ApplyModelSettings,
    ReloadModelSettings,
    ClearModelSettings,
    PreviousPage,
    NextPage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModelField {
    Endpoint,
    Model,
    ApiKeyEnv,
}

impl ModelField {
    const ORDER: [Self; 3] = [Self::Endpoint, Self::Model, Self::ApiKeyEnv];

    fn label(self) -> &'static str {
        match self {
            Self::Endpoint => "Endpoint URL",
            Self::Model => "Model name",
            Self::ApiKeyEnv => "Credential reference (env or keyring:name)",
        }
    }

    fn limits(self) -> (usize, usize) {
        match self {
            Self::Endpoint => (2048, 2048),
            Self::Model => (256, 256),
            Self::ApiKeyEnv => (128, 128),
        }
    }
}

// No Debug: even a credential reference or private endpoint is not diagnostic text.
struct ModelDraft {
    scope: ModelScope,
    protocol: ModelProtocol,
    endpoint: String,
    model: String,
    api_key_env: String,
}

impl ModelDraft {
    fn from_connection(connection: Option<&ModelConnection>) -> Self {
        match connection {
            Some(connection) => Self {
                scope: connection.scope,
                protocol: connection.protocol,
                endpoint: connection.endpoint.clone(),
                model: connection.model.clone(),
                api_key_env: connection.api_key_env.clone().unwrap_or_default(),
            },
            None => Self {
                scope: ModelScope::Local,
                protocol: ModelProtocol::Ollama,
                endpoint: DEFAULT_LOCAL_ENDPOINT.into(),
                model: String::new(),
                api_key_env: String::new(),
            },
        }
    }

    fn field(&self, field: ModelField) -> &str {
        match field {
            ModelField::Endpoint => &self.endpoint,
            ModelField::Model => &self.model,
            ModelField::ApiKeyEnv => &self.api_key_env,
        }
    }

    fn field_mut(&mut self, field: ModelField) -> &mut String {
        match field {
            ModelField::Endpoint => &mut self.endpoint,
            ModelField::Model => &mut self.model,
            ModelField::ApiKeyEnv => &mut self.api_key_env,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PointerSource {
    Mouse,
    Touch(DeviceId, u64),
}

#[derive(Clone, Copy, PartialEq)]
struct Target {
    action: AssistantUiAction,
    rect: [f32; 4],
}

#[derive(Clone)]
struct Geometry {
    generation: u64,
    targets: Vec<Target>,
    composer: Option<[f32; 4]>,
    line: Option<LineGeometry>,
}

#[derive(Clone)]
struct LineGeometry {
    caret: [f32; 4],
    right: f32,
    stops: std::rc::Rc<[f32]>,
}

impl LineGeometry {
    fn nearest(&self, x: f32) -> usize {
        self.stops
            .windows(2)
            .take_while(|pair| x >= (pair[0] + pair[1]) * 0.5)
            .count()
    }
}

struct Press {
    target: Target,
    source: PointerSource,
    generation: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct SceneKey {
    size: [u32; 2],
    language: UiLanguage,
    scale: DisplayTextScale,
    theme: ThemePreset,
}

pub(super) struct AssistantView {
    composer: String,
    // Byte boundaries in committed text. Preedit is a separate render-only span.
    composer_caret: usize,
    field_carets: [usize; ModelField::ORDER.len()],
    // Keep the selection and its insertion point across a window switch.
    // Only a new click or Tab can admit text again after focus is lost.
    editor_focused: bool,
    panel_available: bool,
    repeating_key: Option<KeyCode>,
    preedit: String,
    preedit_cursor: usize,
    /// IME ownership is not inferred from retained preview text: an oversized
    /// nonempty preedit is discarded but must still suppress command keys.
    ime_active: bool,
    transcript: Transcript,
    settings_review: Option<SettingsReview>,
    quick_group: QuickGroup,
    status: &'static str,
    model_config: AssistantConfig,
    model_pending: bool,
    storage_status: &'static str,
    storage_busy: bool,
    clear_confirmation: bool,
    model_settings_open: bool,
    focused_model_field: Option<ModelField>,
    model_draft: ModelDraft,
    generation: u64,
    key: Option<SceneKey>,
    prepared: Option<Geometry>,
    visible: Option<Geometry>,
    // Survives text-only invalidation so fast typing does not wait for a frame.
    // Reset on surface loss, resize, or a presented layout without an editor.
    editor_presented: bool,
    press: Option<Press>,
}

impl AssistantView {
    pub(super) fn new() -> Self {
        Self {
            composer: String::new(),
            composer_caret: 0,
            field_carets: [0; ModelField::ORDER.len()],
            editor_focused: false,
            panel_available: false,
            repeating_key: None,
            preedit: String::new(),
            preedit_cursor: 0,
            ime_active: false,
            transcript: Transcript::default(),
            settings_review: None,
            quick_group: QuickGroup::default(),
            status: READY,
            model_config: AssistantConfig::default(),
            model_pending: false,
            storage_status: STORAGE_NOT_LOADED,
            storage_busy: false,
            clear_confirmation: false,
            model_settings_open: false,
            focused_model_field: None,
            model_draft: ModelDraft::from_connection(None),
            generation: 0,
            key: None,
            prepared: None,
            visible: None,
            editor_presented: false,
            press: None,
        }
    }

    pub(super) fn composer(&self) -> &str {
        &self.composer
    }

    pub(super) fn clear_composer_if_matches(&mut self, sent: &str) {
        if self.composer == sent {
            self.composer.clear();
            self.composer_caret = 0;
            if self.focused_model_field.is_none() {
                self.clear_preedit();
            }
            self.invalidate();
        }
    }

    pub(super) fn clear_messages(&mut self) {
        self.reset_clear_confirmation();
        self.transcript.clear();
        self.invalidate();
    }

    pub(super) fn page_index(&self) -> usize {
        self.transcript.page_index()
    }

    pub(super) fn page_count(&self) -> usize {
        self.transcript.page_count()
    }

    fn go_to_page(&mut self, page: usize) -> bool {
        self.reset_clear_confirmation();
        if !self.transcript.go_to_page(page) {
            return false;
        }
        self.invalidate();
        true
    }

    pub(super) fn previous_page(&mut self) -> bool {
        self.go_to_page(self.page_index().saturating_sub(1))
    }

    pub(super) fn next_page(&mut self) -> bool {
        self.go_to_page(self.page_index().saturating_add(1))
    }

    pub(super) fn set_model_state(&mut self, config: &AssistantConfig, pending: bool) {
        if self.model_config == *config && self.model_pending == pending {
            return;
        }
        if self.model_config != *config {
            self.reset_clear_confirmation();
        }
        if self.model_config.connection != config.connection {
            self.reset_model_draft(config.connection.as_ref());
        }
        self.model_config = config.clone();
        self.model_pending = pending;
        self.invalidate();
    }

    /// Explicit copy/reload/clear also replaces unapplied edits when the applied
    /// identity has not changed. Ordinary equal-state polling preserves them.
    pub(super) fn reset_model_draft(&mut self, connection: Option<&ModelConnection>) {
        self.reset_clear_confirmation();
        self.model_draft = ModelDraft::from_connection(connection);
        self.field_carets = ModelField::ORDER.map(|field| self.model_draft.field(field).len());
        // Only retire composition owned by the replaced settings field.
        if self.focused_model_field.is_some() {
            self.repeating_key = None;
            self.clear_preedit();
        }
        self.invalidate();
    }

    /// Only fixed storage messages reach the UI. Private paths and diagnostic
    /// contents supplied accidentally are replaced with an unavailable notice.
    pub(super) fn set_storage_state(&mut self, status: &'static str, busy: bool) {
        let status = if STORAGE_STATUSES.contains(&status) {
            status
        } else {
            STORAGE_UNAVAILABLE
        };
        if self.storage_status == status && self.storage_busy == busy {
            return;
        }
        self.reset_clear_confirmation();
        // Storage locks settings fields, not conversation input. In particular,
        // keep rejected-preedit ownership so Enter cannot become an early Send.
        if busy && self.focused_model_field.is_some() {
            self.repeating_key = None;
            self.clear_preedit();
        }
        self.storage_status = status;
        self.storage_busy = busy;
        self.invalidate();
    }

    fn reset_clear_confirmation(&mut self) {
        if self.clear_confirmation {
            self.clear_confirmation = false;
            self.invalidate();
        }
    }

    fn can_prepare(&self) -> bool {
        if self.is_composing() {
            return false;
        }
        if self.model_settings_open {
            return !self.storage_busy && self.model_connection_draft().is_ok();
        }
        let input = self.composer.trim();
        !input.is_empty() && (input.starts_with('/') || (!self.model_pending && !self.storage_busy))
    }

    /// Call before routing any window action. The first Clear stays entirely
    /// in this view; only a second fresh action is forwarded to storage.
    pub(super) fn confirm_action(
        &mut self,
        action: AssistantUiAction,
    ) -> Option<AssistantUiAction> {
        if let AssistantUiAction::ChooseGroup(group) = action {
            if !self.model_settings_open && self.quick_group != group {
                self.quick_group = group;
                self.invalidate();
            }
            return None;
        }
        if matches!(action, AssistantUiAction::Quick(_))
            && (self.model_settings_open || self.is_composing())
        {
            return None;
        }
        if let AssistantUiAction::ConfirmSettings(review) = action
            && (self.settings_review != Some(review)
                || !review.ready
                || self.model_settings_open
                || self.is_composing())
        {
            return None;
        }
        if (action == AssistantUiAction::Prepare && !self.can_prepare())
            || (action == AssistantUiAction::ToggleModelEnabled && !self.can_toggle_model())
            || (self.storage_busy && settings_mutation(action))
        {
            self.reset_clear_confirmation();
            return None;
        }
        if action == AssistantUiAction::ClearModelSettings {
            if !self.model_settings_open {
                return None;
            }
            let confirmed = self.clear_confirmation;
            self.clear_preedit();
            self.clear_confirmation = !confirmed;
            self.invalidate();
            return confirmed.then_some(action);
        }
        self.reset_clear_confirmation();
        Some(action)
    }

    #[cfg(test)]
    pub(super) fn model_settings_open(&self) -> bool {
        self.model_settings_open
    }

    pub(super) fn editing_model_settings(&self) -> bool {
        self.model_settings_open
    }

    #[cfg(test)]
    pub(super) fn focused_model_field(&self) -> Option<ModelField> {
        self.focused_model_field
    }

    pub(super) fn toggle_model_settings(&mut self) {
        self.blur_editor();
        self.editor_presented = false;
        self.model_settings_open = !self.model_settings_open;
        self.focused_model_field = None;
        if self.model_settings_open {
            self.model_draft = ModelDraft::from_connection(self.model_config.connection.as_ref());
            self.field_carets = ModelField::ORDER.map(|field| self.model_draft.field(field).len());
        }
    }

    pub(super) fn editor_focused(&self) -> bool {
        self.editor_focused
    }

    pub(super) fn set_panel_available(&mut self, available: bool) -> bool {
        if self.panel_available == available {
            return false;
        }
        self.panel_available = available;
        // The keyboard legend has no pointer targets or effect on layout.
        self.transcript.is_empty() && !self.model_settings_open
    }

    pub(super) fn blur_editor(&mut self) {
        self.editor_focused = false;
        self.repeating_key = None;
        self.clear_confirmation = false;
        self.reset_preedit();
        self.invalidate();
    }

    // A held character, Delete or arrow belongs to the editor where its
    // initial press occurred. A Tab or pointer handoff ends that sequence.
    pub(super) fn accept_edit_press(&mut self, key: KeyCode, repeat: bool) -> bool {
        if repeat {
            return self.repeating_key == Some(key);
        }
        self.repeating_key = Some(key);
        true
    }

    pub(super) fn release_edit_key(&mut self, key: KeyCode) {
        if self.repeating_key == Some(key) {
            self.repeating_key = None;
        }
    }

    pub(super) fn tab_target(&self, backwards: bool) -> Option<AssistantUiAction> {
        if !self.editor_presented || self.is_composing() {
            return None;
        }
        if !self.model_settings_open {
            return Some(AssistantUiAction::FocusComposer);
        }
        if self.storage_busy {
            return None;
        }
        let fields = ModelField::ORDER;
        let next = match self.focused_model_field {
            // Re-enter the last field at its own caret before cycling again.
            Some(field) if !self.editor_focused => field,
            Some(field) => {
                let step = if backwards { fields.len() - 1 } else { 1 };
                fields[(field as usize + step) % fields.len()]
            }
            None => fields[if backwards { fields.len() - 1 } else { 0 }],
        };
        Some(AssistantUiAction::FocusModelField(next))
    }

    pub(super) fn focus_model_field(&mut self, field: ModelField) {
        self.reset_clear_confirmation();
        if !self.model_settings_open || self.storage_busy {
            return;
        }
        if !self.editor_focused || self.focused_model_field != Some(field) {
            self.clear_preedit();
            self.repeating_key = None;
            self.editor_focused = true;
            self.focused_model_field = Some(field);
            self.invalidate();
        }
    }

    pub(super) fn focus_composer(&mut self) {
        self.reset_clear_confirmation();
        self.repeating_key = None;
        self.editor_focused = true;
        // Clicking the current composer does not change the IME owner. Retire
        // composition only when focus actually leaves a model settings field.
        if self.focused_model_field.take().is_some() {
            self.clear_preedit();
        }
        self.invalidate();
    }

    pub(super) fn cycle_model_scope(&mut self) {
        self.reset_clear_confirmation();
        if self.storage_busy {
            return;
        }
        self.clear_preedit();
        self.model_draft.scope = match self.model_draft.scope {
            ModelScope::Local => ModelScope::Cloud,
            ModelScope::Cloud => ModelScope::Local,
        };
        self.invalidate();
    }

    pub(super) fn cycle_model_protocol(&mut self) {
        self.reset_clear_confirmation();
        if self.storage_busy {
            return;
        }
        self.clear_preedit();
        self.model_draft.protocol = match self.model_draft.protocol {
            ModelProtocol::Auto => ModelProtocol::Ollama,
            ModelProtocol::Ollama => ModelProtocol::OpenAiCompatible,
            ModelProtocol::OpenAiCompatible => ModelProtocol::ChatCompletions,
            ModelProtocol::ChatCompletions => ModelProtocol::ChatCompletionsReasoning,
            ModelProtocol::ChatCompletionsReasoning => ModelProtocol::Auto,
        };
        self.invalidate();
    }

    pub(super) fn model_connection_draft(&self) -> Result<ModelConnection, AssistantError> {
        if self.is_composing() {
            return Err(AssistantError::InvalidConfiguration);
        }
        let draft = &self.model_draft;
        let connection = ModelConnection {
            scope: draft.scope,
            protocol: draft.protocol,
            endpoint: draft.endpoint.clone(),
            model: draft.model.clone(),
            api_key_env: (!draft.api_key_env.is_empty()).then(|| draft.api_key_env.clone()),
        };
        connection
            .validate()
            .map_err(|_| AssistantError::InvalidConfiguration)?;
        Ok(connection)
    }

    fn model_status(&self) -> &'static str {
        if self.model_pending {
            MODEL_PENDING
        } else if self.model_config.connection.is_none() {
            MODEL_UNCONFIGURED
        } else if !self.model_config.enabled {
            MODEL_DISABLED
        } else if self
            .model_config
            .connection
            .as_ref()
            .is_some_and(|connection| connection.scope == ModelScope::Cloud)
            && !self.model_config.cloud_consent
        {
            MODEL_CONSENT
        } else {
            MODEL_READY
        }
    }

    pub(super) fn can_toggle_model(&self) -> bool {
        // Disabling the applied connection is always possible when storage is
        // idle. Never enable a different recipient behind the visible form.
        !self.storage_busy
            && (self.model_config.enabled
                || self
                    .model_config
                    .connection
                    .as_ref()
                    .is_some_and(|applied| {
                        !self.model_settings_open
                            || self.model_connection_draft().ok().as_ref() == Some(applied)
                    }))
    }

    fn form_status(&self, draft: Option<&ModelConnection>) -> &'static str {
        if self.clear_confirmation {
            return "Clear assistant configuration?";
        }
        // A previous successful read or write describes the applied identity,
        // never an edit in progress. Keep failures visible until resolved.
        if self.storage_busy
            || !matches!(
                self.storage_status,
                "Assistant settings saved"
                    | "Assistant settings loaded"
                    | "No saved assistant settings"
                    | "Assistant settings cleared"
                    | STORAGE_NOT_LOADED
            )
        {
            return self.storage_status;
        }
        if self.is_composing() {
            return UNAPPLIED;
        }
        match draft {
            Some(connection) if Some(connection) == self.model_config.connection.as_ref() => {
                self.storage_status
            }
            Some(_) => UNAPPLIED,
            None if self.model_config.connection.is_none()
                && self.model_draft.scope == ModelScope::Local
                && self.model_draft.protocol == ModelProtocol::Ollama
                && self.model_draft.endpoint == DEFAULT_LOCAL_ENDPOINT
                && self.model_draft.model.is_empty()
                && self.model_draft.api_key_env.is_empty() =>
            {
                self.storage_status
            }
            None if self.model_draft.model.trim().is_empty() => {
                "Select an explicit assistant model"
            }
            None => CHECK_CONNECTION,
        }
    }

    fn input(&self) -> (&str, usize, usize) {
        match self.focused_model_field {
            Some(field) => {
                let (bytes, scalars) = field.limits();
                (self.model_draft.field(field), bytes, scalars)
            }
            None => (&self.composer, MAX_COMPOSER_BYTES, MAX_COMPOSER_SCALARS),
        }
    }

    fn caret(&self) -> usize {
        if let Some(field) = self.focused_model_field {
            self.field_carets[field as usize]
        } else {
            self.composer_caret
        }
    }

    fn editor_mut(&mut self) -> (&mut String, &mut usize) {
        match self.focused_model_field {
            Some(field) => (
                self.model_draft.field_mut(field),
                &mut self.field_carets[field as usize],
            ),
            None => (&mut self.composer, &mut self.composer_caret),
        }
    }

    fn can_edit(&self) -> bool {
        !self.is_composing()
            && (!self.model_settings_open
                || (self.focused_model_field.is_some() && !self.storage_busy))
    }

    fn preview(&self) -> (String, usize) {
        let input = self.input().0;
        let (before, after) = input.split_at(self.caret());
        let index = before.chars().count() + self.preedit_cursor;
        (format!("{before}{}{after}", self.preedit), index)
    }

    pub(super) fn append(&mut self, text: &str) -> bool {
        self.reset_clear_confirmation();
        let (input, max_bytes, max_scalars) = self.input();
        if text.is_empty()
            || !self.can_edit()
            || !valid_input(text, max_bytes, max_scalars)
            || input.len() + text.len() > max_bytes
            || input.chars().count() + text.chars().count() > max_scalars
        {
            return false;
        }
        let (input, caret) = self.editor_mut();
        input.insert_str(*caret, text);
        *caret += text.len();
        self.invalidate();
        true
    }

    pub(super) fn backspace(&mut self) -> bool {
        self.edit_key(KeyCode::Backspace)
    }

    pub(super) fn edit_key(&mut self, key: KeyCode) -> bool {
        self.reset_clear_confirmation();
        if !self.can_edit() {
            return false;
        }
        let (input, caret) = self.editor_mut();
        let old = *caret;
        match key {
            KeyCode::Home => *caret = 0,
            KeyCode::End => *caret = input.len(),
            KeyCode::ArrowLeft | KeyCode::Backspace if old > 0 => {
                *caret = input.floor_char_boundary(old - 1);
                if key == KeyCode::Backspace {
                    input.replace_range(*caret..old, "");
                }
            }
            KeyCode::ArrowRight if old < input.len() => *caret = input.ceil_char_boundary(old + 1),
            KeyCode::Delete if old < input.len() => {
                input.remove(old);
            }
            _ => return false,
        }
        if old == *caret && key != KeyCode::Delete {
            return false;
        }
        self.invalidate();
        true
    }

    fn reset_preedit(&mut self) {
        self.preedit.clear();
        self.preedit_cursor = 0;
        self.ime_active = false;
    }

    pub(super) fn clear_preedit(&mut self) {
        if self.ime_active || !self.preedit.is_empty() || self.preedit_cursor != 0 {
            self.reset_preedit();
            self.invalidate();
        }
    }

    pub(super) fn set_preedit(&mut self, text: &str, cursor: Option<(usize, usize)>) -> bool {
        self.reset_clear_confirmation();
        self.repeating_key = None;
        let (input, max_bytes, max_scalars) = self.input();
        if !valid_input(text, max_bytes, max_scalars)
            || input.len() + text.len() > max_bytes
            || input.chars().count() + text.chars().count() > max_scalars
            || (self.model_settings_open && self.focused_model_field.is_none())
            || (self.model_settings_open && self.storage_busy)
        {
            // Do not retain rejected text, or leave an older visible preview.
            // Its nonempty IME ownership still blocks Enter/Backspace until an
            // explicit empty preedit, Commit, Disabled or focus cleanup.
            self.reset_preedit();
            self.ime_active = !text.is_empty();
            self.invalidate();
            return false;
        }
        let mut offset = cursor
            .map_or(text.len(), |(start, _)| start)
            .min(text.len());
        while !text.is_char_boundary(offset) {
            offset -= 1;
        }
        let cursor = text[..offset].chars().count();
        let active = !text.is_empty();
        if self.preedit == text && self.preedit_cursor == cursor && self.ime_active == active {
            return false;
        }
        self.preedit = text.into();
        self.preedit_cursor = cursor;
        self.ime_active = active;
        self.invalidate();
        true
    }

    pub(super) fn is_composing(&self) -> bool {
        self.ime_active
    }

    pub(super) fn set_status(&mut self, status: &'static str) {
        if self.status != status {
            self.status = status;
            self.invalidate();
        }
    }

    pub(super) fn add_message(&mut self, role: &'static str, text: &str) {
        self.transcript.add_message(role, text);
        self.invalidate();
    }

    pub(super) fn add_native_result(&mut self, text: &str) {
        self.transcript.add_native_result(text);
        self.invalidate();
    }

    pub(super) fn set_settings_review(&mut self, review: Option<SettingsReview>) -> bool {
        if self.settings_review == review {
            return false;
        }
        self.settings_review = review;
        self.invalidate();
        true
    }

    pub(super) fn set_plan(&mut self, plan: Option<&str>) {
        if self.transcript.set_plan(plan) {
            self.invalidate();
        }
    }

    pub(super) fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.prepared = None;
        self.visible = None;
        self.press = None;
    }

    pub(super) fn cancel_press(&mut self) {
        self.press = None;
    }

    pub(super) fn presented(&mut self) {
        self.visible = self.prepared.clone();
        self.editor_presented = self.visible.as_ref().is_some_and(|geometry| {
            geometry.targets.iter().any(|target| {
                matches!(
                    target.action,
                    AssistantUiAction::FocusComposer | AssistantUiAction::FocusModelField(_)
                )
            })
        });
        if !self.editor_presented {
            self.repeating_key = None;
            // The new frame already omits preedit. Do not invalidate its
            // remaining controls (especially Close) when retiring IME input.
            self.reset_preedit();
        }
    }

    pub(super) fn editor_presented(&self) -> bool {
        self.editor_presented
    }

    pub(super) fn unpresent(&mut self) {
        // Ordinary redraw temporarily retires the shown geometry, not a valid
        // press. The owner uses invalidate() for a failed surface or content
        // transition. A release without a fresh presentation still fails.
        self.visible = None;
        self.editor_presented = false;
    }

    pub(super) fn composer_rect(&self) -> Option<[f32; 4]> {
        self.visible.as_ref()?.composer
    }

    pub(super) fn ime_cursor_rect(&self) -> Option<[f32; 4]> {
        let rect = self.composer_rect()?;
        Some(
            self.visible
                .as_ref()?
                .line
                .as_ref()
                .map_or(rect, |line| line.caret),
        )
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn test_last_message(&self) -> Option<(&str, &str)> {
        self.transcript
            .messages()
            .last()
            .map(|message| (message.role, message.text.as_str()))
    }

    #[cfg(test)]
    pub(super) fn test_action_rect(&self, action: AssistantUiAction) -> Option<[f32; 4]> {
        self.visible
            .as_ref()?
            .targets
            .iter()
            .find(|target| target.action == action)
            .map(|target| target.rect)
    }

    pub(super) fn press(&mut self, point: [f32; 2], source: PointerSource) -> bool {
        if self.press.take().is_some() {
            return false;
        }
        let Some(geometry) = &self.visible else {
            return false;
        };
        let Some(target) = geometry
            .targets
            .iter()
            .find(|target| inside(point, target.rect))
        else {
            return false;
        };
        self.press = Some(Press {
            target: *target,
            source,
            generation: geometry.generation,
        });
        true
    }

    pub(super) fn release(
        &mut self,
        point: [f32; 2],
        source: PointerSource,
    ) -> Option<AssistantUiAction> {
        let press = self.press.take()?;
        let geometry = self.visible.as_ref()?;
        if press.source != source
            || press.generation != geometry.generation
            || !geometry.targets.contains(&press.target)
            || !inside(point, press.target.rect)
        {
            return None;
        }
        let action = press.target.action;
        let current = match self.focused_model_field {
            Some(field) => AssistantUiAction::FocusModelField(field),
            None => AssistantUiAction::FocusComposer,
        };
        // Only a presented, already editable line has reliable hit positions.
        // Never reposition the insertion point underneath a live preedit.
        if action == current
            && self.can_edit()
            && let Some(line) = &geometry.line
            // Clicking the resume hint acts like Tab, not End.
            && (self.editor_focused || point[0] <= line.right)
        {
            let index = line.nearest(point[0]);
            let (input, caret) = self.editor_mut();
            let offset = input
                .char_indices()
                .nth(index)
                .map_or(input.len(), |(offset, _)| offset);
            if *caret != offset {
                *caret = offset;
                self.invalidate();
            }
        }
        Some(action)
    }

    pub(super) fn scene(&mut self, size: [u32; 2], chrome: &PanelChromeState) -> RenderScene {
        self.prepare_scene(size, chrome)
    }
}

fn settings_mutation(action: AssistantUiAction) -> bool {
    matches!(
        action,
        AssistantUiAction::UseInputConnection
            | AssistantUiAction::ToggleModelEnabled
            | AssistantUiAction::ToggleCloudConsent
            | AssistantUiAction::CycleModelScope
            | AssistantUiAction::CycleModelProtocol
            | AssistantUiAction::FocusModelField(_)
            | AssistantUiAction::ApplyModelSettings
            | AssistantUiAction::ReloadModelSettings
            | AssistantUiAction::ClearModelSettings
    )
}

fn valid_input(text: &str, max_bytes: usize, max_scalars: usize) -> bool {
    text.len() <= max_bytes
        && text.chars().count() <= max_scalars
        && !text.chars().any(char::is_control)
}

fn inside([x, y]: [f32; 2], [left, top, width, height]: [f32; 4]) -> bool {
    x.is_finite() && y.is_finite() && x >= left && x < left + width && y >= top && y < top + height
}

#[cfg(test)]
#[path = "assistant_view/tests.rs"]
mod tests;
