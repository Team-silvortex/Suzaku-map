//! Memory-only conversation and connection editor. This view never sends,
//! evaluates, reads credentials or executes proposals.
use super::assistant::SettingsReview;
use suzaku_map::{
    assistant::{AssistantConfig, AssistantError},
    ime::gpu::{
        CandidateQuad, DisplayTextScale, PanelChromeState, RenderScene, TextAlign, TextBlock,
        TextLayout, TextRole, TextSection, ThemePreset,
    },
    model::{DEFAULT_LOCAL_ENDPOINT, ModelConnection, ModelProtocol, ModelScope},
    ui::UiLanguage,
};
use unicode_width::UnicodeWidthChar;
use winit::event::DeviceId;
use winit::keyboard::KeyCode;

const MAX_COMPOSER_BYTES: usize = 2048;
const MAX_COMPOSER_SCALARS: usize = 512;
const MAX_MESSAGE_BYTES: usize = 8192;
const MAX_MESSAGE_SCALARS: usize = 2000;
// A read can return 4096 ASCII bytes plus a "32. " prefix and newline per row.
// This limit applies only to the local transcript, never to model messages.
const MAX_NATIVE_RESULT_SCALARS: usize = 4096 + 5 * suzaku_map::ime::companion::MAX_CANDIDATES;
const MAX_MESSAGES: usize = 16;
const MAX_HISTORY_PAGE_SCALARS: usize = 512;
const MAX_HISTORY_COLUMNS: usize = 120;
const MAX_HISTORY_ROWS: usize = 32;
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
            Self::ApiKeyEnv => "API key environment variable name (optional)",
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
    fn draw(
        scene: &mut RenderScene,
        line: TextBlock,
        rect: [f32; 4],
        index: usize,
        width: f32,
        caret_color: Option<[f32; 4]>,
    ) -> Self {
        let (layout, caret, stops) = line.layout_input_line_with_stops(rect, index, width);
        push_layout(scene, layout, rect);
        if let Some(color) = caret_color {
            scene.quads.push(CandidateQuad::rounded(caret, color, 0.0));
        }
        Self {
            caret,
            right: rect[0] + rect[2],
            stops: stops.into(),
        }
    }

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

// Intentionally not Debug/Serialize: neither the composer nor the in-memory
// conversation belongs in diagnostic output, preferences or a model request.
struct Message {
    role: &'static str,
    text: String,
}

#[derive(Clone, Copy)]
enum HistoryFocus {
    Message,
    Proposal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct HistoryKey {
    revision: u64,
    language: UiLanguage,
    columns: usize,
    rows: usize,
}

// The full transcript is bounded by the retained messages and proposal. Only a
// single page is converted to glyph geometry; page boundaries use stable cells.
struct HistoryPages {
    key: HistoryKey,
    text: String,
    starts: Vec<usize>,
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
    messages: Vec<Message>,
    plan: Option<String>,
    settings_review: Option<SettingsReview>,
    quick_group: QuickGroup,
    history_revision: u64,
    history_pages: Option<HistoryPages>,
    history_page: usize,
    history_focus: Option<HistoryFocus>,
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
            messages: Vec::new(),
            plan: None,
            settings_review: None,
            quick_group: QuickGroup::default(),
            history_revision: 0,
            history_pages: None,
            history_page: 0,
            history_focus: None,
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
        self.messages.clear();
        self.plan = None;
        self.history_revision = self.history_revision.wrapping_add(1);
        self.history_pages = None;
        self.history_page = 0;
        self.history_focus = None;
        self.invalidate();
    }

    pub(super) fn page_index(&self) -> usize {
        self.history_page
    }

    pub(super) fn page_count(&self) -> usize {
        self.history_pages
            .as_ref()
            .map_or(1, |pages| pages.starts.len())
    }

    fn go_to_page(&mut self, page: usize) -> bool {
        self.reset_clear_confirmation();
        let page = page.min(self.page_count().saturating_sub(1));
        if self.history_page == page {
            return false;
        }
        self.history_page = page;
        self.history_focus = None;
        self.invalidate();
        true
    }

    pub(super) fn previous_page(&mut self) -> bool {
        self.go_to_page(self.history_page.saturating_sub(1))
    }

    pub(super) fn next_page(&mut self) -> bool {
        self.go_to_page(self.history_page.saturating_add(1))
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
        self.messages.is_empty() && self.plan.is_none() && !self.model_settings_open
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
        let role = match role {
            "user" | "You" => "You",
            "assistant" | "Assistant" => "Assistant",
            _ => "System",
        };
        self.push_message(role, bounded_body(text, MAX_MESSAGE_SCALARS));
    }

    pub(super) fn add_native_result(&mut self, text: &str) {
        self.push_message("Assistant", bounded_body(text, MAX_NATIVE_RESULT_SCALARS));
    }

    fn push_message(&mut self, role: &'static str, text: String) {
        if self.messages.len() == MAX_MESSAGES {
            self.messages.remove(0);
        }
        self.messages.push(Message { role, text });
        self.history_revision = self.history_revision.wrapping_add(1);
        self.history_focus = Some(HistoryFocus::Message);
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
        let plan = plan.map(|text| bounded_body(text, MAX_MESSAGE_SCALARS));
        if self.plan != plan {
            self.plan = plan;
            self.history_revision = self.history_revision.wrapping_add(1);
            if self.plan.is_some() {
                self.history_focus = Some(HistoryFocus::Proposal);
            }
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
        self.messages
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
        let key = SceneKey {
            size,
            language: chrome.ui_language.resolved(),
            scale: chrome.text_scale,
            theme: chrome.theme_preset,
        };
        if self.key != Some(key) {
            self.invalidate();
            self.key = Some(key);
        }
        let mut scene = empty_scene();
        let [width, height] = size.map(|value| value as f32);
        if width < 80.0 || height < 80.0 {
            self.invalidate();
            return scene;
        }
        let viewport = [0.0, 0.0, width, height];
        let ui = key.language;
        let scale = (width / 640.0).clamp(0.85, 1.1);
        let px = chrome.text_scale.label_pixel_size() * scale;
        let line = px * 7.0 + 3.0 * scale;
        let gap = 6.0 * scale;
        let margin = 14.0 * scale;
        let inner = (width - 2.0 * margin).max(1.0);
        let mut row = (line + 10.0 * scale).max(28.0 * scale);
        if self.model_settings_open {
            // Give fields extra height in tall windows, without requiring a
            // taller window to reach the controls in the first place.
            row = row.max((height * 0.07).min(row + 10.0 * scale));
        }
        let (surface, text, accent) = chrome.theme_preset.tooltip_colors();
        scene.quads.push(CandidateQuad::rounded(
            viewport,
            chrome.theme_preset.page_background(),
            0.0,
        ));
        let mut y = margin;
        let title = ui.tr(if self.model_settings_open {
            "Model settings"
        } else {
            TITLE
        });
        let header = [margin, y, inner, line * 1.2];
        let heading = block(title, header, px * 1.1, text, TextRole::HeaderTitle).layout();
        let status = ui.tr(self.model_status());
        let status_px = px * 0.85;
        let metrics = block(status, header, status_px, text, TextRole::HeaderStatus).layout();
        let inline = !metrics.truncated
            && !heading.truncated
            && heading.bounds[2] + 3.0 * gap + metrics.bounds[2] <= inner;
        push_layout(&mut scene, heading, header);
        if inline {
            let x = margin + inner - metrics.bounds[2];
            scene.quads.push(CandidateQuad::rounded(
                [x - gap * 2.0, y + line * 0.45, gap, gap],
                accent,
                gap * 0.5,
            ));
            let rect = [x, y + px, metrics.bounds[2] + 1.0, line];
            label(
                &mut scene,
                status,
                rect,
                status_px,
                text,
                TextRole::HeaderStatus,
            );
            y += line * 1.2 + gap;
        } else {
            y += line * 1.2 + gap;
            let area = [margin, y, inner, line * 3.0];
            let layout = block(status, area, status_px, text, TextRole::HeaderStatus).layout();
            y += layout.bounds[3].max(line) + gap;
            push_layout(&mut scene, layout, area);
        }
        let mut targets = Vec::new();
        let actions_y = height - margin - row;
        if !self.model_settings_open {
            let storage_height = block(
                ui.tr(self.storage_status),
                [margin, y, inner, line * 3.0],
                px * 0.78,
                text,
                TextRole::HeaderStatus,
            )
            .layout()
            .bounds[3]
                .max(line)
                .min(line * 3.0);
            if y + storage_height + gap <= actions_y {
                label(
                    &mut scene,
                    ui.tr(self.storage_status),
                    [margin, y, inner, storage_height],
                    px * 0.78,
                    text,
                    TextRole::HeaderStatus,
                );
                y += storage_height + gap;
            }
        }
        if y + row + gap <= actions_y {
            let chip = (inner - 2.0 * gap) / 3.0;
            for (index, (action, caption)) in [
                (
                    AssistantUiAction::ToggleModelSettings,
                    if self.model_settings_open {
                        "Back to conversation"
                    } else {
                        "Model settings"
                    },
                ),
                (
                    AssistantUiAction::UseInputConnection,
                    "Use input connection",
                ),
                (
                    AssistantUiAction::ToggleModelEnabled,
                    if self.model_config.enabled {
                        "Disable assistant model"
                    } else {
                        "Enable assistant model"
                    },
                ),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    &mut scene,
                    &mut targets,
                    action,
                    ui.tr(caption),
                    [margin + index as f32 * (chip + gap), y, chip, row],
                    px * 0.8,
                    surface,
                    text,
                    accent,
                    match action {
                        AssistantUiAction::ToggleModelSettings => true,
                        AssistantUiAction::ToggleModelEnabled => self.can_toggle_model(),
                        _ => !self.storage_busy,
                    },
                );
            }
            y += row + gap;
        }
        if self.model_settings_open {
            self.settings_scene(
                &mut scene,
                targets,
                ui,
                [margin, y, inner, (actions_y - gap - y).max(0.0)],
                actions_y,
                row,
                line,
                gap,
                px,
                scale,
                surface,
                text,
                accent,
            );
            clip_scene(&mut scene, viewport);
            return scene;
        }
        let review_y = y;
        if self.settings_review.is_some() {
            y += row + gap;
        } else if self.plan.is_some() {
            let notice = block(
                ui.tr(BOUNDARY),
                [margin, y, inner, line * 6.0],
                px * 0.88,
                text,
                TextRole::ToolLabel,
            );
            let notice_height = notice.layout().bounds[3].min(line * 6.0).max(line);
            label(
                &mut scene,
                ui.tr(BOUNDARY),
                [margin, y, inner, notice_height],
                px * 0.88,
                text,
                TextRole::ToolLabel,
            );
            y += notice_height + gap;
        }

        let change = self
            .settings_review
            .filter(|_| self.status == "Proposal ready")
            .and_then(|review| review.completion_change(ui))
            .map(|change| format!("{} · {change}", ui.tr(self.status)));
        let status_text = change.as_deref().unwrap_or_else(|| ui.tr(self.status));
        let status_height = block(
            status_text,
            [margin, 0.0, inner, line * 4.0],
            px * 0.8,
            text,
            TextRole::HeaderStatus,
        )
        .layout()
        .bounds[3]
            .max(line * 1.5);
        let status_y = actions_y - gap - status_height;
        let mut composer_height = line * 2.0 + 16.0 * scale;
        let mut composer_y = status_y - gap - composer_height;
        let quick_height = row * 2.0 + gap;
        let mut quick_y = composer_y - gap - quick_height;
        let history_px = px * 0.92;
        // Adding quick actions as the window grows must not take away the
        // only visible transcript row or the controls for reviewing a plan.
        let history_min = if self.messages.is_empty() && self.plan.is_none() {
            0.0
        } else {
            row + gap + history_row_height(history_px)
        };
        let show_quick = quick_y - gap - y >= history_min;
        if !show_quick {
            composer_height = line + 14.0 * scale;
            composer_y = status_y - gap - composer_height;
            quick_y = composer_y;
        }

        // A very short viewport remains closable, but does not expose an active
        // Prepare control while the explanation and composer cannot both fit.
        let enough_room = composer_y >= y + gap && actions_y >= margin;
        if enough_room {
            if let Some(review) = self.settings_review {
                let caption = if review.ready {
                    review.task.confirmation_label(ui)
                } else if review.translation_active {
                    ui.tr("Finish translation before switching input")
                        .to_owned()
                } else if !cfg!(target_os = "linux") {
                    ui.tr("Native assistant unavailable on this platform")
                        .to_owned()
                } else {
                    ui.tr("Waiting for input settings").to_owned()
                };
                button(
                    &mut scene,
                    &mut targets,
                    AssistantUiAction::ConfirmSettings(review),
                    &caption,
                    [margin, review_y, inner, row],
                    px * 0.88,
                    surface,
                    text,
                    accent,
                    review.ready && !self.is_composing(),
                );
            }
            // Keep the two-row action grid anchored above the composer. Short
            // windows retain the original controls and space to review a plan.
            let tabs_y = quick_y - gap - row;
            let show_tabs = show_quick && tabs_y - gap - y >= history_min.max(line * 2.0);
            let history_bottom = if show_tabs {
                tabs_y - gap
            } else if show_quick {
                quick_y - gap
            } else {
                composer_y - gap
            };
            self.history(
                &mut scene,
                &mut targets,
                ui,
                [margin, y, inner, (history_bottom - y).max(0.0)],
                history_px,
                row,
                gap,
                surface,
                text,
                accent,
            );
            if show_tabs {
                let chip = (inner - 3.0 * gap) / 4.0;
                for (index, (group, caption)) in QuickGroup::TABS.into_iter().enumerate() {
                    let x = margin + index as f32 * (chip + gap);
                    button(
                        &mut scene,
                        &mut targets,
                        AssistantUiAction::ChooseGroup(group),
                        ui.tr(caption),
                        [x, tabs_y, chip, row],
                        px * 0.82,
                        surface,
                        text,
                        accent,
                        true,
                    );
                    if group == self.quick_group {
                        scene.quads.push(CandidateQuad::rounded(
                            [
                                x + gap,
                                tabs_y + row - 2.0 * scale,
                                chip - 2.0 * gap,
                                2.0 * scale,
                            ],
                            accent,
                            scale,
                        ));
                    }
                }
            }
            if show_quick {
                let commands = if show_tabs {
                    self.quick_group.commands()
                } else {
                    &QUICK
                };
                let columns = commands.len() / 2;
                let chip = (inner + gap) / columns as f32 - gap;
                for (index, (caption, command)) in commands.iter().enumerate() {
                    let rect = [
                        margin + (index % columns) as f32 * (chip + gap),
                        quick_y + (index / columns) as f32 * (row + gap),
                        chip,
                        row,
                    ];
                    button(
                        &mut scene,
                        &mut targets,
                        AssistantUiAction::Quick(command),
                        ui.tr(caption),
                        rect,
                        px * 0.83,
                        surface,
                        text,
                        accent,
                        !self.is_composing(),
                    );
                }
            }
            let composer_rect = [margin, composer_y, inner, composer_height];
            scene
                .quads
                .push(CandidateQuad::rounded(composer_rect, surface, 6.0 * scale));
            scene.quads.push(CandidateQuad::outline(
                composer_rect,
                if self.editor_focused {
                    accent
                } else {
                    [text[0], text[1], text[2], 0.24]
                },
                6.0 * scale,
                if self.editor_focused { 1.2 } else { 0.8 },
            ));
            let mut input = [
                margin + gap,
                composer_y + gap,
                inner - gap * 2.0,
                composer_height - gap * 2.0,
            ];
            if !self.editor_focused {
                let hint = ui.tr(TAB_EDIT);
                let hint_px = px * 0.76;
                let mut key = block(hint, input, hint_px, accent, TextRole::ToolLabel);
                key.max_lines = 1;
                let measurement = key.layout();
                let w = measurement.bounds[2] + 2.0 * gap;
                if !measurement.truncated && w <= input[2] * 0.45 {
                    input[2] -= w + gap;
                    let rect = [input[0] + input[2] + gap, input[1], w, input[3]];
                    key.align = TextAlign::Center;
                    push_layout(&mut scene, key.layout_in_rect(rect, [0.0; 2]), rect);
                }
            }
            let (preview, caret_index) = self.preview();
            let edit_line = if preview.is_empty() {
                let hint = block(
                    ui.tr("Assistant input"),
                    input,
                    px,
                    text,
                    TextRole::InputLabel,
                );
                push_layout(&mut scene, hint.layout_in_rect(input, [0.0; 2]), input);
                Some(LineGeometry {
                    caret: [input[0], input[1], 1.2 * scale, input[3]],
                    right: input[0] + input[2],
                    stops: std::rc::Rc::from([input[0]]),
                })
            } else {
                Some(LineGeometry::draw(
                    &mut scene,
                    block(&preview, input, px, text, TextRole::InputValue),
                    input,
                    caret_index,
                    1.2 * scale,
                    self.editor_focused.then_some(accent),
                ))
            };
            targets.push(Target {
                action: AssistantUiAction::FocusComposer,
                rect: composer_rect,
            });
            label(
                &mut scene,
                status_text,
                [margin, status_y, inner, status_height],
                px * 0.8,
                text,
                TextRole::HeaderStatus,
            );
            let action_width = (inner - 2.0 * gap) / 3.0;
            let local_command = self.composer.trim_start().starts_with('/');
            for (index, (action, caption)) in [
                (
                    AssistantUiAction::Prepare,
                    if local_command {
                        "Prepare proposal"
                    } else {
                        "Send"
                    },
                ),
                (AssistantUiAction::Cancel, "Cancel"),
                (AssistantUiAction::Close, "Close assistant"),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    &mut scene,
                    &mut targets,
                    action,
                    ui.tr(caption),
                    [
                        margin + index as f32 * (action_width + gap),
                        actions_y,
                        action_width,
                        row,
                    ],
                    px * 0.85,
                    surface,
                    text,
                    accent,
                    action != AssistantUiAction::Prepare || self.can_prepare(),
                );
            }
            self.prepared = Some(Geometry {
                generation: self.generation,
                targets,
                composer: Some(composer_rect),
                line: edit_line,
            });
        } else {
            let rect = [
                margin,
                actions_y.max(margin),
                inner,
                row.min((height - margin * 2.0).max(0.0)),
            ];
            button(
                &mut scene,
                &mut targets,
                AssistantUiAction::Close,
                ui.tr("Close assistant"),
                rect,
                px * 0.85,
                surface,
                text,
                accent,
                true,
            );
            self.prepared = Some(Geometry {
                generation: self.generation,
                targets,
                composer: None,
                line: None,
            });
        }
        clip_scene(&mut scene, viewport);
        scene
    }

    #[allow(clippy::too_many_arguments)]
    fn settings_scene(
        &mut self,
        scene: &mut RenderScene,
        mut targets: Vec<Target>,
        ui: UiLanguage,
        rect: [f32; 4],
        actions_y: f32,
        row: f32,
        line: f32,
        gap: f32,
        px: f32,
        scale: f32,
        surface: [f32; 4],
        text: [f32; 4],
        accent: [f32; 4],
    ) {
        let [left, mut y, inner, available] = rect;
        let mut input_rect = None;
        let mut edit_line = None;
        let draft = self.model_connection_draft().ok();
        let storage_message = self.form_status(draft.as_ref());
        let storage_height = block(
            ui.tr(storage_message),
            [left, y, inner, line * 3.0],
            px * 0.8,
            text,
            TextRole::HeaderStatus,
        )
        .layout()
        .bounds[3]
            .max(line)
            .min(line * 3.0);
        if available >= storage_height {
            label(
                scene,
                ui.tr(storage_message),
                [left, y, inner, storage_height],
                px * 0.8,
                text,
                TextRole::HeaderStatus,
            );
            y += storage_height + gap;
        }
        let storage_controls_fit = available >= storage_height + gap + row;
        if storage_controls_fit {
            let half = (inner - gap) / 2.0;
            for (index, (action, caption)) in [
                (
                    AssistantUiAction::ReloadModelSettings,
                    "Reload saved settings",
                ),
                (
                    AssistantUiAction::ClearModelSettings,
                    "Clear saved settings",
                ),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    scene,
                    &mut targets,
                    action,
                    ui.tr(caption),
                    [left + index as f32 * (half + gap), y, half, row],
                    px * 0.8,
                    surface,
                    text,
                    accent,
                    !self.storage_busy,
                );
            }
            y += row + gap;
        }
        // On short windows keep the navigation and Close controls available.
        // Editable targets exist only when all field labels and actions fit.
        let form_height =
            storage_height + gap + row + gap + row + gap + 3.0 * (line + row + gap) + row;
        if available >= form_height {
            let half = (inner - gap) / 2.0;
            for (index, (action, caption)) in [
                (
                    AssistantUiAction::CycleModelScope,
                    match self.model_draft.scope {
                        ModelScope::Local => "Scope: Local",
                        ModelScope::Cloud => "Scope: Cloud",
                    },
                ),
                (
                    AssistantUiAction::CycleModelProtocol,
                    match self.model_draft.protocol {
                        ModelProtocol::Auto => "Protocol: Auto",
                        ModelProtocol::Ollama => "Protocol: Ollama",
                        ModelProtocol::OpenAiCompatible => "Protocol: OpenAI compatible",
                        ModelProtocol::ChatCompletions => "Protocol: Chat completions",
                        ModelProtocol::ChatCompletionsReasoning => "Protocol: Chat completions low",
                    },
                ),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    scene,
                    &mut targets,
                    action,
                    ui.tr(caption),
                    [left + index as f32 * (half + gap), y, half, row],
                    px * 0.8,
                    surface,
                    text,
                    accent,
                    !self.storage_busy,
                );
            }
            y += row + gap;
            for field in ModelField::ORDER {
                label(
                    scene,
                    ui.tr(field.label()),
                    [left, y, inner, line],
                    px * 0.78,
                    text,
                    TextRole::InputLabel,
                );
                y += line;
                let field_rect = [left, y, inner, row];
                let focused = self.editor_focused
                    && self.focused_model_field == Some(field)
                    && !self.storage_busy;
                scene
                    .quads
                    .push(CandidateQuad::rounded(field_rect, surface, 5.0));
                scene.quads.push(CandidateQuad::outline(
                    field_rect,
                    accent,
                    5.0,
                    if focused { 1.2 } else { 0.5 },
                ));
                let input = [
                    left + gap,
                    y + 2.0 * scale,
                    inner - gap * 2.0,
                    row - 4.0 * scale,
                ];
                if focused {
                    let (preview, caret_index) = self.preview();
                    edit_line = Some(LineGeometry::draw(
                        scene,
                        block(&preview, input, px * 0.86, text, TextRole::InputValue),
                        input,
                        caret_index,
                        1.2 * scale,
                        Some(accent),
                    ));
                    input_rect = Some(field_rect);
                } else {
                    let mut field_value = block(
                        self.model_draft.field(field),
                        input,
                        px * 0.86,
                        text,
                        TextRole::InputValue,
                    );
                    field_value.max_lines = 1;
                    push_layout(scene, field_value.layout_in_rect(input, [0.0; 2]), input);
                }
                if !self.storage_busy {
                    targets.push(Target {
                        action: AssistantUiAction::FocusModelField(field),
                        rect: field_rect,
                    });
                }
                y += row + gap;
            }
            let cloud = self
                .model_config
                .connection
                .as_ref()
                .is_some_and(|connection| connection.scope == ModelScope::Cloud);
            let consent_available = cloud
                && (self.model_config.cloud_consent
                    || draft.as_ref() == self.model_config.connection.as_ref());
            button(
                scene,
                &mut targets,
                AssistantUiAction::ToggleCloudConsent,
                ui.tr(if self.model_config.cloud_consent {
                    "Revoke assistant cloud consent"
                } else {
                    "Allow assistant cloud requests"
                }),
                [left, y, inner, row],
                px * 0.8,
                surface,
                text,
                accent,
                consent_available && !self.storage_busy,
            );
            let hint_y = y + row + gap;
            if !self.storage_busy && actions_y - hint_y >= line + gap {
                let area = [left, hint_y, inner, actions_y - hint_y - gap];
                let layout = block(
                    ui.tr(FIELD_KEYS),
                    area,
                    px * 0.76,
                    text,
                    TextRole::ToolLabel,
                )
                .layout();
                if !layout.truncated && layout.bounds[3] <= area[3] {
                    push_layout(scene, layout, area);
                }
            }
        } else if rect[1] + available - y >= line {
            label(
                scene,
                ui.tr("Enlarge this window to edit model settings"),
                [left, y, inner, (rect[1] + available - y).max(0.0)],
                px * 0.85,
                text,
                TextRole::ToolLabel,
            );
        }
        let half = (inner - gap) / 2.0;
        for (index, (action, caption)) in [
            (
                AssistantUiAction::ApplyModelSettings,
                "Apply and save settings",
            ),
            (AssistantUiAction::Close, "Close assistant"),
        ]
        .into_iter()
        .enumerate()
        {
            let enabled = action == AssistantUiAction::Close
                || (available >= form_height && !self.storage_busy && draft.is_some());
            button(
                scene,
                &mut targets,
                action,
                ui.tr(caption),
                [
                    left + index as f32 * (half + gap),
                    actions_y.max(left),
                    half,
                    row,
                ],
                px * 0.8,
                surface,
                text,
                accent,
                enabled,
            );
        }
        self.prepared = Some(Geometry {
            generation: self.generation,
            targets,
            composer: input_rect,
            line: edit_line,
        });
    }

    fn history_text(&self, ui: UiLanguage) -> (String, usize, Option<usize>) {
        let mut text = String::new();
        let mut newest = 0;
        for message in &self.messages {
            newest = text.len();
            text.push_str(ui.tr(message.role));
            text.push('\n');
            append_visible_history(&mut text, &message.text);
            // A synthetic spacer could occupy the only row on a short page.
            // Keep the message's own line breaks, including blank lines.
            text.push('\n');
        }
        let proposal = self.plan.as_ref().map(|plan| {
            let start = text.len();
            text.push_str(ui.tr("Proposed local operation"));
            text.push('\n');
            append_visible_history(&mut text, plan);
            text.push('\n');
            start
        });
        (text, newest, proposal)
    }

    #[allow(clippy::too_many_arguments)]
    fn history(
        &mut self,
        scene: &mut RenderScene,
        targets: &mut Vec<Target>,
        ui: UiLanguage,
        rect: [f32; 4],
        px: f32,
        row: f32,
        gap: f32,
        surface: [f32; 4],
        color: [f32; 4],
        accent: [f32; 4],
    ) {
        if self.messages.is_empty() && self.plan.is_none() {
            let intro = block(
                ui.tr(if cfg!(target_os = "linux") {
                    "Try /completion or /completion deep"
                } else {
                    "Proposals do not run in this window"
                }),
                rect,
                px,
                color,
                TextRole::ToolLabel,
            )
            .layout();
            let mut y = rect[1] + intro.bounds[3] + 2.0 * gap;
            push_layout(scene, intro, rect);
            let key_width = px * 19.0;
            let height = (px * 7.0 + gap * 2.0).max(row * 0.8);
            for (key, caption, show) in [
                ("Tab", RESUME, !self.editor_focused),
                ("F6", RETURN_PANEL, self.panel_available),
                ("Esc", DISCARD_CHAT, true),
            ] {
                if !show || self.is_composing() || y + height > rect[1] + rect[3] {
                    continue;
                }
                let key_rect = [rect[0], y, key_width, height];
                let detail = [
                    rect[0] + key_width + gap,
                    y,
                    rect[2] - key_width - gap,
                    height,
                ];
                if detail[2] <= 0.0 {
                    break;
                }
                let mut description = block(
                    ui.tr(caption),
                    detail,
                    px * 0.86,
                    color,
                    TextRole::ToolLabel,
                );
                description.max_lines = 1;
                let layout = description.layout_in_rect(detail, [0.0; 2]);
                if layout.truncated {
                    continue;
                }
                let mut shortcut = block(key, key_rect, px * 0.82, accent, TextRole::ToolLabel);
                shortcut.align = TextAlign::Center;
                scene
                    .quads
                    .push(CandidateQuad::rounded(key_rect, surface, 4.0));
                push_layout(scene, shortcut.layout_in_rect(key_rect, [0.0; 2]), key_rect);
                push_layout(scene, layout, detail);
                y += height + gap;
            }
            return;
        }
        // Reserve navigation before body layout. Tiny windows expose no hidden
        // paging targets, and never let transcript glyphs enter the composer.
        let navigation_y = rect[1] + rect[3] - row;
        let inset = gap.min((rect[3] - row - gap - history_row_height(px)).max(0.0) * 0.5);
        let body = [
            rect[0] + gap,
            rect[1] + inset,
            rect[2] - gap * 2.0,
            (rect[3] - row - gap - inset * 2.0).max(0.0),
        ];
        let row_height = history_row_height(px);
        // Stable line and page boundaries while the atlas learns new glyphs.
        // The renderer uses the real advances within each row.
        let cell_width = px * 5.5;
        let columns = ((body[2] / cell_width).floor() as usize).min(MAX_HISTORY_COLUMNS);
        let rows = ((body[3] / row_height).floor() as usize).min(MAX_HISTORY_ROWS);
        if columns == 0 || rows == 0 || navigation_y < rect[1] {
            return;
        }
        let key = HistoryKey {
            revision: self.history_revision,
            language: ui,
            columns,
            rows,
        };
        if self.history_pages.as_ref().map(|pages| pages.key) != Some(key) {
            let old_anchor = self
                .history_pages
                .as_ref()
                .and_then(|pages| pages.starts.get(self.history_page))
                .copied()
                .unwrap_or(0);
            let (text, newest, proposal) = self.history_text(ui);
            // Follow the first visible text in this section. A label or a
            // leading blank line can fill a short page on its own.
            let content = |offset| {
                let end = proposal
                    .filter(|&start| start > offset)
                    .unwrap_or(text.len());
                let Some((_, body)) = text[offset..end].split_once('\n') else {
                    return offset;
                };
                let visible = body.trim_start();
                if visible.is_empty() {
                    offset
                } else {
                    end - visible.len()
                }
            };
            let anchor = match self.history_focus.take() {
                Some(HistoryFocus::Message) => content(newest),
                Some(HistoryFocus::Proposal) => content(proposal.unwrap_or(newest)),
                None => old_anchor,
            };
            let starts = history_page_starts(&text, columns, rows, newest, proposal);
            self.history_page = starts
                .partition_point(|start| *start <= anchor)
                .saturating_sub(1);
            self.history_pages = Some(HistoryPages { key, text, starts });
            self.invalidate();
        }
        let pages = self.history_pages.as_ref().unwrap();
        let start = pages.starts[self.history_page];
        let end = pages
            .starts
            .get(self.history_page + 1)
            .copied()
            .unwrap_or(pages.text.len());
        scene.quads.push(CandidateQuad::rounded(
            if pages.starts.len() == 1 {
                rect
            } else {
                [rect[0], rect[1], rect[2], rect[3] - row - gap]
            },
            surface,
            gap,
        ));
        history_body(
            scene,
            &pages.text[start..end],
            body,
            columns,
            row_height,
            px,
            color,
        );
        if pages.starts.len() == 1 {
            return;
        }
        let third = (rect[2] - gap * 2.0) / 3.0;
        for (index, action, caption, enabled) in [
            (
                0,
                AssistantUiAction::PreviousPage,
                "Previous page",
                self.history_page > 0,
            ),
            (
                2,
                AssistantUiAction::NextPage,
                "Next page",
                self.history_page + 1 < pages.starts.len(),
            ),
        ] {
            button(
                scene,
                targets,
                action,
                ui.tr(caption),
                [
                    rect[0] + index as f32 * (third + gap),
                    navigation_y,
                    third,
                    row,
                ],
                px * 0.82,
                surface,
                color,
                accent,
                enabled,
            );
        }
        let page = ui.tr("Page {}").replace(
            "{}",
            &format!("{} / {}", self.page_index() + 1, self.page_count()),
        );
        let counter = [rect[0] + third + gap, navigation_y, third, row];
        let mut label = block(&page, counter, px * 0.8, color, TextRole::ToolLabel);
        label.align = TextAlign::Center;
        push_layout(scene, label.layout_in_rect(counter, [0.0, 0.0]), counter);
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

fn append_visible_history(target: &mut String, text: &str) {
    for ch in text.chars() {
        if ch == '\n' {
            target.push(ch);
        } else if ch == '\t' {
            target.push_str("\\t");
        } else if UnicodeWidthChar::width(ch) == Some(0) {
            target.push_str(&format!("\\u{{{:x}}}", ch as u32));
        } else {
            target.push(ch);
        }
    }
}

fn history_row_height(px: f32) -> f32 {
    px * 7.0 + 2.0
}

// Each returned slice retains its line ending. The same iterator drives page
// boundaries and rendering, including wide characters at the right edge.
fn history_rows(mut text: &str, columns: usize) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let mut used = 0;
        let mut end = text.len();
        for (offset, ch) in text.char_indices() {
            if ch == '\n' {
                end = offset + 1;
                break;
            }
            let width = UnicodeWidthChar::width(ch).unwrap_or(1).max(1);
            if used > 0 && used + width > columns {
                end = offset;
                break;
            }
            used += width;
        }
        let (line, rest) = text.split_at(end);
        text = rest;
        Some(line)
    })
}

fn history_page_starts(
    text: &str,
    columns: usize,
    rows: usize,
    newest: usize,
    proposal: Option<usize>,
) -> Vec<usize> {
    let mut starts = vec![0];
    if columns == 0 || rows == 0 {
        return starts;
    }
    let (mut offset, mut row, mut count) = (0, 0, 0);
    for line in history_rows(text, columns) {
        let scalars = line.chars().count();
        // Reserve one body row after the new message or operation heading.
        let heading = offset == newest || Some(offset) == proposal;
        if row == rows
            || (row > 0 && row + 1 == rows && heading)
            || count + scalars > MAX_HISTORY_PAGE_SCALARS
        {
            starts.push(offset);
            row = 0;
            count = 0;
        }
        row += 1;
        count += scalars;
        offset += line.len();
    }
    starts
}

fn history_body(
    scene: &mut RenderScene,
    text: &str,
    rect: [f32; 4],
    columns: usize,
    row_height: f32,
    px: f32,
    color: [f32; 4],
) {
    let mut combined = TextLayout {
        quads: Vec::new(),
        atlas_glyphs: Vec::new(),
        lines: Vec::new(),
        truncated: false,
        bounds: rect,
        role: TextRole::VoiceTranscript,
    };
    for (index, line) in history_rows(text, columns).enumerate() {
        let line = line.strip_suffix('\n').unwrap_or(line);
        let bounds = [
            rect[0],
            rect[1] + index as f32 * row_height,
            rect[2],
            row_height,
        ];
        let layout = block(line, bounds, px, color, combined.role).layout_literal_line();
        combined.lines.extend(layout.lines);
        combined.quads.extend(layout.quads);
        combined.atlas_glyphs.extend(layout.atlas_glyphs);
    }
    push_layout(scene, combined, rect);
}

fn valid_input(text: &str, max_bytes: usize, max_scalars: usize) -> bool {
    text.len() <= max_bytes
        && text.chars().count() <= max_scalars
        && !text.chars().any(char::is_control)
}

fn bounded_body(text: &str, max_scalars: usize) -> String {
    let mut result = String::new();
    for ch in text.chars().take(max_scalars) {
        let ch = if ch.is_control() && ch != '\n' && ch != '\t' {
            ' '
        } else {
            ch
        };
        if result.len() + ch.len_utf8() > MAX_MESSAGE_BYTES {
            break;
        }
        result.push(ch);
    }
    result
}

fn inside([x, y]: [f32; 2], [left, top, width, height]: [f32; 4]) -> bool {
    x.is_finite() && y.is_finite() && x >= left && x < left + width && y >= top && y < top + height
}

fn clip_scene(scene: &mut RenderScene, viewport: [f32; 4]) {
    let intersect = |rect: [f32; 4]| {
        let left = rect[0].max(viewport[0]).min(viewport[0] + viewport[2]);
        let top = rect[1].max(viewport[1]).min(viewport[1] + viewport[3]);
        [
            left,
            top,
            ((rect[0] + rect[2]).min(viewport[0] + viewport[2]) - left).max(0.0),
            ((rect[1] + rect[3]).min(viewport[1] + viewport[3]) - top).max(0.0),
        ]
    };
    for quad in scene.quads.iter_mut().chain(&mut scene.text_quads) {
        quad.clip_rect = Some(intersect(quad.clip_rect.unwrap_or(viewport)));
    }
    for glyph in &mut scene.atlas_glyphs {
        glyph.clip_rect = Some(intersect(glyph.clip_rect.unwrap_or(viewport)));
    }
}

fn block(text: &str, rect: [f32; 4], px: f32, color: [f32; 4], role: TextRole) -> TextBlock {
    TextBlock {
        text: text.into(),
        origin: [rect[0], rect[1]],
        max_width: rect[2].max(0.0),
        pixel_size: px,
        letter_spacing: 0.0,
        line_gap: 2.0,
        // Layout height has a gap between lines, never after the last one.
        // The second pass must fit the same number of lines it measured.
        max_lines: (((rect[3] + 2.0) / (px * 7.0 + 2.0) + 0.0001).floor() as usize).max(1),
        color,
        align: TextAlign::Left,
        role,
    }
}

fn push_layout(
    scene: &mut RenderScene,
    mut layout: suzaku_map::ime::gpu::TextLayout,
    rect: [f32; 4],
) {
    for quad in &mut layout.quads {
        quad.clip_rect = Some(rect);
    }
    for glyph in &mut layout.atlas_glyphs {
        glyph.clip_rect = Some(rect);
    }
    scene.text_quads.extend(layout.quads.iter().copied());
    scene
        .atlas_glyphs
        .extend(layout.atlas_glyphs.iter().cloned());
    scene.text_sections.push(TextSection {
        role: layout.role,
        layouts: vec![layout],
    });
}

fn label(
    scene: &mut RenderScene,
    text: &str,
    rect: [f32; 4],
    px: f32,
    color: [f32; 4],
    role: TextRole,
) {
    if rect[2] <= 0.0 || rect[3] <= 0.0 {
        return;
    }
    push_layout(scene, block(text, rect, px, color, role).layout(), rect);
}

#[allow(clippy::too_many_arguments)]
fn button(
    scene: &mut RenderScene,
    targets: &mut Vec<Target>,
    action: AssistantUiAction,
    text: &str,
    rect: [f32; 4],
    px: f32,
    surface: [f32; 4],
    color: [f32; 4],
    accent: [f32; 4],
    enabled: bool,
) {
    let primary = matches!(
        action,
        AssistantUiAction::ConfirmSettings(_)
            | AssistantUiAction::ApplyModelSettings
            | AssistantUiAction::Prepare
    );
    let emphasis = primary && enabled;
    // Theme colors are linear. Choose the higher-contrast foreground on the
    // accent surface, including the dark and high-contrast presets.
    let ink = if emphasis {
        let brightness = 0.2126 * accent[0] + 0.7152 * accent[1] + 0.0722 * accent[2];
        if brightness < 0.179 {
            [1.0; 4]
        } else {
            [0.0, 0.0, 0.0, 1.0]
        }
    } else {
        color
    };
    let mut label_block = block(text, rect, px, ink, TextRole::ToolButton);
    label_block.align = TextAlign::Center;
    label_block.max_lines = 2;
    let mut layout = label_block.layout_in_rect(rect, [3.0, 2.0]);
    if layout.truncated && rect[3] >= 22.0 {
        label_block.pixel_size = px.min((rect[3] - 6.0) / 14.0);
        layout = label_block.layout_in_rect(rect, [3.0, 2.0]);
    }
    let incomplete_review =
        matches!(action, AssistantUiAction::ConfirmSettings(_)) && layout.truncated;
    let actionable = enabled && !incomplete_review;
    if actionable {
        scene.quads.push(CandidateQuad::rounded(
            rect,
            if primary { accent } else { surface },
            6.0,
        ));
    } else {
        label_block.color = [color[0], color[1], color[2], 0.68];
        layout = label_block.layout_in_rect(rect, [3.0, 2.0]);
    }
    if !primary || !actionable {
        let border = [
            color[0],
            color[1],
            color[2],
            if actionable { 0.25 } else { 0.12 },
        ];
        scene
            .quads
            .push(CandidateQuad::outline(rect, border, 6.0, 0.85));
    }
    push_layout(scene, layout, rect);
    if actionable {
        targets.push(Target { action, rect });
    }
}

fn empty_scene() -> RenderScene {
    RenderScene {
        quads: Vec::new(),
        text_quads: Vec::new(),
        atlas_glyphs: Vec::new(),
        text_sections: Vec::new(),
        hit_targets: Vec::new(),
        interactive_targets: Vec::new(),
        sentence_candidate_truncated: Vec::new(),
        next_token_candidate_truncated: Vec::new(),
        handwriting_candidate_truncated: Vec::new(),
        settings_option_truncated: Vec::new(),
        settings_scroll_metadata: None,
        settings_focus_targets: Vec::new(),
        labels: Vec::new(),
        selected_label: None,
        draft_text: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_confirmation_requires_the_exact_presented_review() {
        let mut control = super::super::assistant::AssistantControl::default();
        control.enabled = true;
        control.prepare("/completion deep").unwrap();
        let mut chrome = PanelChromeState::default();
        let mut view = AssistantView::new();
        view.set_plan(control.plan_preview().as_deref());
        let review = control.settings_review(&chrome, true).unwrap();
        let action = AssistantUiAction::ConfirmSettings(review);
        assert!(view.set_settings_review(Some(review)));
        view.scene([640, 560], &chrome);
        view.presented();
        let at = point(&view, action);
        assert!(view.press(at, PointerSource::Mouse));
        assert!(!view.set_settings_review(Some(review)));
        assert_eq!(view.release(at, PointerSource::Mouse), Some(action));
        assert!(view.press(at, PointerSource::Mouse));
        chrome.completion_edit_generation += 1;
        assert!(view.set_settings_review(control.settings_review(&chrome, true)));
        view.scene([640, 560], &chrome);
        view.presented();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
        assert_eq!(view.confirm_action(action), None);
        let waiting = control.settings_review(&chrome, false).unwrap();
        view.set_settings_review(Some(waiting));
        view.scene([640, 560], &chrome);
        view.presented();
        let disabled = AssistantUiAction::ConfirmSettings(waiting);
        assert_eq!(view.test_action_rect(disabled), None);
        assert_eq!(view.confirm_action(disabled), None);
    }

    fn prepared() -> AssistantView {
        let mut view = AssistantView::new();
        assert!(view.append("/draft"));
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        view
    }

    fn point(view: &AssistantView, action: AssistantUiAction) -> [f32; 2] {
        let rect = view
            .visible
            .as_ref()
            .unwrap()
            .targets
            .iter()
            .find(|target| target.action == action)
            .unwrap()
            .rect;
        [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5]
    }

    #[test]
    fn tab_resumes_only_presented_fields_and_preserves_each_unicode_caret() {
        let chrome = PanelChromeState::default();
        let mut view = AssistantView::new();
        view.toggle_model_settings();
        let step = |view: &mut AssistantView, backwards, expected| {
            assert_eq!(
                view.tab_target(backwards),
                Some(AssistantUiAction::FocusModelField(expected))
            );
            view.focus_model_field(expected);
        };
        assert_eq!(view.tab_target(false), None);
        view.scene([640, 560], &chrome);
        view.presented();
        step(&mut view, false, ModelField::Endpoint);
        assert!(view.edit_key(KeyCode::Home));
        step(&mut view, false, ModelField::Model);
        assert!(view.append("春日"));
        assert!(view.edit_key(KeyCode::ArrowLeft));
        step(&mut view, false, ModelField::ApiKeyEnv);
        step(&mut view, false, ModelField::Endpoint);
        assert_eq!(view.caret(), 0);
        step(&mut view, false, ModelField::Model);
        assert!(view.set_preedit("天", None));
        assert!(view.tab_target(false).is_none());
        view.blur_editor();
        assert!(!view.is_composing());
        assert!(!view.editor_focused());
        view.scene([640, 560], &chrome);
        view.presented();
        assert!(view.ime_cursor_rect().is_none());
        step(&mut view, true, ModelField::Model);
        assert!(view.append("和"));
        assert_eq!(view.model_draft.model, "春和日");
        view.set_storage_state("Saving assistant settings", true);
        assert!(view.tab_target(false).is_none());
        view.set_storage_state("Assistant settings saved", false);
        view.unpresent();
        assert!(view.tab_target(true).is_none());
    }

    #[test]
    fn focus_loss_retires_press_and_clear_confirmation_without_discarding_draft() {
        let mut view = prepared();
        let send = point(&view, AssistantUiAction::Prepare);
        assert!(view.press(send, PointerSource::Mouse));
        view.blur_editor();
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert_eq!(view.release(send, PointerSource::Mouse), None);
        assert_eq!(
            view.tab_target(false),
            Some(AssistantUiAction::FocusComposer)
        );
        view.toggle_model_settings();
        let clear = AssistantUiAction::ClearModelSettings;
        assert_eq!(view.confirm_action(clear), None);
        view.blur_editor();
        assert_eq!(view.confirm_action(clear), None);
        view.toggle_model_settings();
        assert_eq!(view.composer(), "/draft");
        assert!(view.tab_target(false).is_none());
    }

    #[test]
    fn cancelled_pointer_gesture_preserves_the_rendered_line_for_a_fresh_click() {
        let mut view = prepared();
        let rect = view.composer_rect().unwrap();
        let start = [rect[0] + 1.0, rect[1] + rect[3] * 0.5];
        assert!(view.press(start, PointerSource::Mouse));
        view.cancel_press();
        assert_eq!(view.release(start, PointerSource::Mouse), None);
        assert_eq!(view.caret(), view.composer().len());
        assert!(view.press(start, PointerSource::Mouse));
        assert_eq!(
            view.release(start, PointerSource::Mouse),
            Some(AssistantUiAction::FocusComposer)
        );
        assert_eq!(view.caret(), 0);
        assert_eq!(view.composer(), "/draft");
    }

    #[test]
    fn middle_edits_keep_composition_and_carets_with_their_own_fields() {
        let mut view = AssistantView::new();
        assert!(view.append("A🙂日 Z"));
        assert!(view.edit_key(KeyCode::Home));
        assert!(!view.backspace());
        assert!(view.edit_key(KeyCode::ArrowRight));
        assert!(view.edit_key(KeyCode::Delete));
        assert_eq!(view.composer(), "A日 Z");
        assert!(view.set_preedit("拼音", Some((3, 3))));
        assert_eq!(view.preview(), ("A拼音日 Z".to_owned(), 2));
        assert!(!view.edit_key(KeyCode::End));
        assert!(!view.edit_key(KeyCode::Delete));
        let chrome = PanelChromeState::default();
        view.scene([640, 560], &chrome);
        view.presented();
        let point = point(&view, AssistantUiAction::FocusComposer);
        assert!(view.press(point, PointerSource::Mouse));
        assert_eq!(
            view.release(point, PointerSource::Mouse),
            Some(AssistantUiAction::FocusComposer)
        );
        assert_eq!(view.preview(), ("A拼音日 Z".to_owned(), 2));
        view.clear_preedit();
        assert!(view.append("字"));
        assert!(view.edit_key(KeyCode::ArrowRight));
        assert!(view.backspace());
        assert_eq!(view.composer(), "A字 Z");

        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        assert!(view.append("model-2"));
        assert!(view.edit_key(KeyCode::ArrowLeft));
        assert!(view.edit_key(KeyCode::Delete));
        assert!(view.append("3"));
        assert_eq!(view.model_draft.model, "model-3");
        view.focus_model_field(ModelField::Endpoint);
        assert!(view.edit_key(KeyCode::Home));
        assert!(view.edit_key(KeyCode::ArrowRight));
        view.reset_model_draft(None);
        assert!(view.append("/v1"));
        assert_eq!(
            view.model_draft.endpoint,
            format!("{DEFAULT_LOCAL_ENDPOINT}/v1")
        );
        view.toggle_model_settings();
        assert!(view.append("あ"));
        assert_eq!(view.composer(), "A字あ Z");
        assert!(view.edit_key(KeyCode::End));
        assert!(!view.edit_key(KeyCode::Delete));
        view.clear_composer_if_matches("A字あ Z");
        assert!(view.append("new"));
        assert_eq!(view.composer(), "new");
    }

    #[test]
    fn pointer_edits_follow_visible_unicode_stops_and_retire_stale_presses() {
        let mut view = AssistantView::new();
        let chrome = PanelChromeState::default();
        let seed = "Hello 世界🙂  ".repeat(24);
        view.append(&seed);
        view.scene([420, 530], &chrome);
        view.presented();
        let line = view.visible.as_ref().unwrap().line.as_ref().unwrap();
        let index = seed.chars().count() - 3;
        let p = [line.stops[index], line.caret[1] + 1.0];
        assert!(line.stops[0] < 0.0, "long prefix must scroll");
        assert_eq!(line.stops.len(), seed.chars().count() + 1);
        assert!(view.press(p, PointerSource::Mouse));
        assert!(view.edit_key(KeyCode::ArrowLeft));
        assert!(view.release(p, PointerSource::Mouse).is_none());
        assert!(view.edit_key(KeyCode::End));
        view.scene([420, 530], &chrome);
        view.presented();
        let touch = PointerSource::Touch(DeviceId::dummy(), 7);
        assert!(view.press(p, touch));
        assert_eq!(
            view.release(p, touch),
            Some(AssistantUiAction::FocusComposer)
        );
        assert!(view.append("語"));
        assert_eq!(
            view.composer(),
            format!("{}語🙂  ", seed.strip_suffix("🙂  ").unwrap())
        );
        view.scene([420, 530], &chrome);
        view.presented();
        let caret = view.ime_cursor_rect().unwrap();
        let rect = view.composer_rect().unwrap();
        assert!(caret[0] > rect[0] && caret[0] + caret[2] < rect[0] + rect[2]);
        assert!(caret[2] < 4.0);
    }

    #[test]
    fn composer_preserves_literal_spaces_and_unicode_with_scalar_backspace() {
        let mut view = AssistantView::new();
        assert!(view.append("  日本😀e\u{301}  "));
        assert_eq!(view.composer(), "  日本😀e\u{301}  ");
        assert!(view.backspace());
        assert!(view.backspace());
        assert!(view.backspace());
        assert_eq!(view.composer(), "  日本😀e");
        assert!(!view.append("\n"));
        assert!(!view.append("\r"));
        assert!(!view.append("\t"));
        assert!(!view.append("\0"));
        assert_eq!(view.composer(), "  日本😀e");
    }

    #[test]
    fn composer_limits_are_atomic_in_bytes_and_scalars() {
        let mut view = AssistantView::new();
        assert!(view.append(&"😀".repeat(512)));
        assert_eq!(view.composer().len(), 2048);
        assert!(!view.append("x"));
        assert_eq!(view.composer().chars().count(), 512);
        let mut ascii = AssistantView::new();
        assert!(ascii.append(&"x".repeat(512)));
        assert!(!ascii.append("x"));
        assert!(!AssistantView::new().append(&"x".repeat(513)));
    }

    #[test]
    fn preedit_is_render_only_and_byte_cursor_never_slices_a_scalar() {
        let mut view = AssistantView::new();
        view.append("literal ");
        assert!(view.set_preedit("😀日本", Some((1, usize::MAX))));
        assert_eq!(view.preedit_cursor, 0);
        assert_eq!(view.composer(), "literal ");
        assert!(view.is_composing());
        assert!(!view.append("duplicate"));
        assert!(!view.backspace());
        assert!(view.set_preedit("😀日本", Some((5, 5))));
        assert_eq!(view.preedit_cursor, 1);
        view.clear_preedit();
        assert!(!view.is_composing());
        assert!(view.append("😀日本"));
        assert_eq!(view.composer(), "literal 😀日本");
    }

    #[test]
    fn refocusing_the_same_composer_preserves_preedit_and_rejected_ime_ownership() {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            view.focus_composer();
            assert!(view.append("Keep this chat draft "));
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            let at = point(&view, AssistantUiAction::FocusComposer);
            assert!(view.press(at, PointerSource::Mouse));
            assert_eq!(
                view.release(at, PointerSource::Mouse),
                Some(AssistantUiAction::FocusComposer)
            );

            view.focus_composer();

            assert!(view.is_composing(), "rejected={rejected}");
            assert_eq!(view.preedit, if rejected { "" } else { "拼" });
            assert_eq!(view.preedit_cursor, usize::from(!rejected));
            assert_eq!(view.composer(), "Keep this chat draft ");
            assert!(!view.append("premature key text"));
            assert!(!view.backspace());
            assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
        }
    }

    #[test]
    fn switching_from_a_model_field_to_the_composer_retires_field_owned_ime() {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            assert!(view.append("Keep this chat draft "));
            view.toggle_model_settings();
            view.focus_model_field(ModelField::Model);
            assert!(view.append("synthetic-model"));
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);

            view.focus_composer();

            assert!(!view.is_composing());
            assert!(view.preedit.is_empty());
            assert_eq!(view.preedit_cursor, 0);
            assert!(view.focused_model_field().is_none());
            assert_eq!(view.model_draft.model, "synthetic-model");
            assert_eq!(view.composer(), "Keep this chat draft ");
        }
    }

    #[test]
    fn invalid_or_overbudget_preedit_cannot_leave_an_old_composition() {
        let mut view = AssistantView::new();
        view.set_preedit("pending", None);
        assert!(!view.set_preedit("\n", None));
        assert!(view.preedit.is_empty());
        assert!(view.is_composing());
        assert!(!view.append("must not become a physical-key duplicate"));
        assert!(!view.backspace());
        view.clear_preedit();
        assert!(!view.is_composing());
        view.append(&"x".repeat(511));
        assert!(!view.set_preedit("two", None));
        assert!(view.preedit.is_empty());
        assert!(view.is_composing());
        assert_eq!(view.composer().len(), 511);
        assert!(view.set_preedit("", None));
        assert!(!view.is_composing());
        assert_eq!(view.composer().len(), 511);
    }

    #[test]
    fn rejected_nonempty_preedit_still_disables_prepare_and_retires_old_presses() {
        for invalid in ["\n".to_string(), "x".repeat(MAX_COMPOSER_SCALARS + 1)] {
            let mut view = prepared();
            let at = point(&view, AssistantUiAction::Prepare);
            assert!(view.press(at, PointerSource::Mouse));
            assert!(!view.set_preedit(&invalid, None));
            assert!(view.is_composing());
            assert!(view.preedit.is_empty());
            assert_eq!(view.composer(), "/draft");
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert_eq!(view.release(at, PointerSource::Mouse), None);
            assert!(
                !view
                    .visible
                    .as_ref()
                    .unwrap()
                    .targets
                    .iter()
                    .any(|target| target.action == AssistantUiAction::Prepare)
            );
            view.clear_preedit();
            assert!(!view.is_composing());
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert!(
                view.visible
                    .as_ref()
                    .unwrap()
                    .targets
                    .iter()
                    .any(|target| target.action == AssistantUiAction::Prepare)
            );
        }
    }

    #[test]
    fn messages_and_plan_are_bounded_memory_not_grants_or_source_execution() {
        let mut view = AssistantView::new();
        let raw = "😀".repeat(5000);
        for _ in 0..100 {
            view.add_message("assistant", &raw);
        }
        view.set_plan(Some(&raw));
        assert_eq!(view.messages.len(), MAX_MESSAGES);
        assert!(
            view.messages
                .iter()
                .all(|message| message.text.len() <= MAX_MESSAGE_BYTES
                    && message.text.chars().count() <= MAX_MESSAGE_SCALARS)
        );
        assert_eq!(
            view.plan.as_ref().unwrap().chars().count(),
            MAX_MESSAGE_SCALARS
        );
        assert!(view.composer().is_empty());
        view.add_message("unknown", "unsafe\0body");
        assert_eq!(view.messages.last().unwrap().role, "System");
        assert!(!view.messages.last().unwrap().text.contains('\0'));
    }

    #[test]
    fn gestures_need_presented_geometry_and_the_matching_pointer() {
        let mut view = prepared();
        let at = point(&view, AssistantUiAction::Prepare);
        view.unpresent();
        assert!(!view.press(at, PointerSource::Mouse));
        view.presented();
        assert!(view.press(at, PointerSource::Touch(DeviceId::dummy(), 7)));
        assert_eq!(
            view.release(at, PointerSource::Touch(DeviceId::dummy(), 8)),
            None
        );
        assert!(view.press(at, PointerSource::Mouse));
        assert_eq!(
            view.release(at, PointerSource::Mouse),
            Some(AssistantUiAction::Prepare)
        );
        assert_eq!(view.release(at, PointerSource::Mouse), None);
    }

    #[test]
    fn content_resize_and_surface_failure_retire_pressed_intent() {
        for mutation in 0..5 {
            let mut view = prepared();
            let at = point(&view, AssistantUiAction::Prepare);
            assert!(view.press(at, PointerSource::Mouse));
            match mutation {
                0 => {
                    view.append(" ");
                }
                1 => view.set_plan(Some("proposal")),
                2 => view.set_status("Proposal ready"),
                3 => {
                    view.scene([650, 560], &PanelChromeState::default());
                }
                _ => view.invalidate(),
            }
            view.presented();
            assert_eq!(view.release(at, PointerSource::Mouse), None);
        }
    }

    #[test]
    fn ordinary_redraw_keeps_a_matching_press_but_unpresented_release_fails() {
        let mut view = prepared();
        let at = point(&view, AssistantUiAction::Prepare);
        assert!(view.press(at, PointerSource::Mouse));
        view.unpresent();
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert_eq!(
            view.release(at, PointerSource::Mouse),
            Some(AssistantUiAction::Prepare)
        );
        assert!(view.press(at, PointerSource::Mouse));
        view.unpresent();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
        view.presented();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
    }

    #[test]
    fn quick_groups_keep_composition_and_prepare_exact_commands_in_all_languages() {
        for ui_language in UiLanguage::ALL {
            let chrome = PanelChromeState {
                ui_language,
                ..Default::default()
            };
            for size in [[420, 530], [640, 560], [960, 740]] {
                let mut view = AssistantView::new();
                assert!(view.append("draft 猫"));
                for (group, _) in QuickGroup::TABS {
                    view.scene(size, &chrome);
                    view.presented();
                    let tab = AssistantUiAction::ChooseGroup(group);
                    let at = point(&view, tab);
                    assert!(view.press(at, PointerSource::Mouse));
                    assert_eq!(view.release(at, PointerSource::Mouse), Some(tab));
                    assert_eq!(view.confirm_action(tab), None);
                    view.scene(size, &chrome);
                    view.presented();
                    for &(_, command) in group.commands() {
                        let action = AssistantUiAction::Quick(command);
                        let at = point(&view, action);
                        assert!(view.press(at, PointerSource::Mouse));
                        assert_eq!(view.release(at, PointerSource::Mouse), Some(action));
                        assert!(super::super::assistant_plan::parse(command).is_ok());
                    }
                }
                assert_eq!(view.composer(), "draft 猫");
                view.set_preedit("かな", None);
                view.scene(size, &chrome);
                view.presented();
                assert!(
                    view.test_action_rect(AssistantUiAction::Quick("/translate ja"))
                        .is_none()
                );
                assert!(view.is_composing());
            }
        }
    }

    #[test]
    fn quick_buttons_only_return_fixed_prepare_intents() {
        let mut view = prepared();
        for (_, command) in QUICK {
            let action = AssistantUiAction::Quick(command);
            let at = point(&view, action);
            assert!(view.press(at, PointerSource::Mouse));
            assert_eq!(view.release(at, PointerSource::Mouse), Some(action));
            assert_eq!(view.composer(), "/draft");
        }
        assert!(!view.press([f32::NAN, 0.0], PointerSource::Mouse));
    }

    #[test]
    fn prepare_is_disabled_for_empty_or_pending_ime_text() {
        let mut view = AssistantView::new();
        view.append("  ");
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            !view
                .visible
                .as_ref()
                .unwrap()
                .targets
                .iter()
                .any(|target| target.action == AssistantUiAction::Prepare)
        );
        view.append("/draft");
        view.set_preedit("未確定", None);
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            !view
                .visible
                .as_ref()
                .unwrap()
                .targets
                .iter()
                .any(|target| target.action == AssistantUiAction::Prepare)
        );
    }

    #[test]
    fn scenes_clip_multilingual_content_and_targets_to_the_viewport() {
        for language in UiLanguage::ALL.into_iter().skip(1) {
            for size in [[400, 220], [480, 420], [640, 560], [960, 800]] {
                for scale in [
                    DisplayTextScale::Small,
                    DisplayTextScale::Medium,
                    DisplayTextScale::Large,
                ] {
                    let mut view = AssistantView::new();
                    view.add_message("user", "中文 日本語 한국어 français português e\u{301}");
                    view.add_message("assistant", "Local text only");
                    view.set_plan(Some("suzaku.candidates.next(revision: 7)"));
                    view.append("  日本😀  ");
                    let chrome = PanelChromeState {
                        ui_language: language,
                        text_scale: scale,
                        ..Default::default()
                    };
                    let scene = view.scene(size, &chrome);
                    view.presented();
                    assert!(
                        view.visible
                            .as_ref()
                            .unwrap()
                            .targets
                            .iter()
                            .any(|target| target.action == AssistantUiAction::Close)
                    );
                    for target in &view.visible.as_ref().unwrap().targets {
                        assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
                        assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
                        assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
                    }
                    for glyph in scene.atlas_glyphs {
                        let clip = glyph
                            .clip_rect
                            .expect("every assistant glyph has a viewport");
                        assert!(clip.iter().all(|value| value.is_finite()));
                        assert!(clip[0] >= 0.0 && clip[1] >= 0.0);
                        assert!(clip[0] + clip[2] <= size[0] as f32 + 0.001);
                        assert!(clip[1] + clip[3] <= size[1] as f32 + 0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn zero_size_has_no_prepared_or_presented_action() {
        let mut view = prepared();
        let scene = view.scene([0, 0], &PanelChromeState::default());
        view.presented();
        assert!(scene.quads.is_empty());
        assert!(view.visible.is_none());
        assert!(view.composer_rect().is_none());
    }

    #[test]
    fn composer_scene_keeps_spaces_and_ime_preview_without_mutating_committed_text() {
        let mut view = AssistantView::new();
        view.append("  日本  ");
        view.set_preedit("😀", Some((4, 4)));
        let scene = view.scene([640, 560], &PanelChromeState::default());
        let input = scene
            .text_sections
            .iter()
            .find(|section| section.role == TextRole::InputValue)
            .unwrap();
        assert_eq!(input.layouts[0].lines, ["  日本  😀"]);
        assert_eq!(view.composer(), "  日本  ");
        assert!(scene.atlas_glyphs.iter().any(|glyph| glyph.ch == '日'));
        assert!(scene.atlas_glyphs.iter().any(|glyph| glyph.ch == '😀'));
    }

    fn local_config() -> AssistantConfig {
        AssistantConfig {
            enabled: true,
            connection: Some(ModelConnection {
                scope: ModelScope::Local,
                protocol: ModelProtocol::Ollama,
                endpoint: DEFAULT_LOCAL_ENDPOINT.into(),
                model: "synthetic-assistant-model".into(),
                api_key_env: None,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn model_status_reports_configuration_consent_and_pending_without_claiming_authentication() {
        let mut view = AssistantView::new();
        assert_eq!(view.model_status(), MODEL_UNCONFIGURED);
        let mut config = local_config();
        config.enabled = false;
        view.set_model_state(&config, false);
        assert_eq!(view.model_status(), MODEL_DISABLED);
        config.enabled = true;
        view.set_model_state(&config, false);
        assert_eq!(view.model_status(), MODEL_READY);
        let connection = config.connection.as_mut().unwrap();
        connection.scope = ModelScope::Cloud;
        connection.endpoint = "https://models.example/v1/chat/completions".into();
        view.set_model_state(&config, false);
        assert_eq!(view.model_status(), MODEL_CONSENT);
        config.cloud_consent = true;
        view.set_model_state(&config, false);
        assert_eq!(view.model_status(), MODEL_READY);
        view.set_model_state(&config, true);
        assert_eq!(view.model_status(), MODEL_PENDING);
    }

    #[test]
    fn model_fields_edit_connection_identity_separately_from_the_chat_draft() {
        let mut view = AssistantView::new();
        view.append("Keep this conversation draft");
        view.toggle_model_settings();
        assert!(view.editing_model_settings());
        assert!(!view.append("unfocused settings input"));
        view.focus_model_field(ModelField::Model);
        assert!(view.append("synthetic-assistant-model"));
        let connection = view.model_connection_draft().unwrap();
        assert_eq!(connection.scope, ModelScope::Local);
        assert_eq!(connection.endpoint, DEFAULT_LOCAL_ENDPOINT);
        assert_eq!(connection.model, "synthetic-assistant-model");
        assert!(connection.api_key_env.is_none());
        view.cycle_model_scope();
        assert!(view.model_connection_draft().is_err());
        assert_eq!(view.model_draft.endpoint, DEFAULT_LOCAL_ENDPOINT);
        view.cycle_model_scope();
        view.cycle_model_protocol();
        assert_eq!(view.model_draft.protocol, ModelProtocol::OpenAiCompatible);
        assert_eq!(view.composer(), "Keep this conversation draft");
        view.toggle_model_settings();
        assert!(!view.model_settings_open());
        assert!(view.focused_model_field().is_none());
        assert_eq!(view.composer(), "Keep this conversation draft");
    }

    #[test]
    fn repeated_model_sync_preserves_field_edits_until_identity_changes_or_editor_reopens() {
        let mut view = AssistantView::new();
        let mut config = local_config();
        view.set_model_state(&config, false);
        assert!(view.append("Keep this conversation draft"));
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        view.append("-draft");
        assert!(view.set_preedit("拼", Some((3, 3))));
        view.set_model_state(&config, false);
        view.set_model_state(&config, true);
        config.enabled = false;
        view.set_model_state(&config, false);
        assert_eq!(view.model_draft.model, "synthetic-assistant-model-draft");
        assert!(view.is_composing());
        assert_eq!(view.preedit, "拼");
        assert_eq!(view.preedit_cursor, 1);
        assert_eq!(view.composer(), "Keep this conversation draft");
        config.connection.as_mut().unwrap().model = "different-applied-model".into();
        view.set_model_state(&config, false);
        assert!(!view.is_composing());
        assert_eq!(view.model_draft.model, "different-applied-model");
        view.append("-discarded");
        view.toggle_model_settings();
        view.toggle_model_settings();
        assert_eq!(view.model_draft.model, "different-applied-model");
    }

    #[test]
    fn explicit_model_draft_reset_replaces_unapplied_fields_and_field_owned_ime() {
        for config in [local_config(), AssistantConfig::default()] {
            for rejected in [false, true] {
                let mut view = AssistantView::new();
                view.set_model_state(&config, false);
                assert!(view.append("Keep this conversation draft"));
                view.toggle_model_settings();
                view.cycle_model_scope();
                view.cycle_model_protocol();
                for field in [
                    ModelField::Endpoint,
                    ModelField::ApiKeyEnv,
                    ModelField::Model,
                ] {
                    view.focus_model_field(field);
                    assert!(view.append("unapplied"));
                }
                let preedit = if rejected {
                    "x".repeat(MAX_COMPOSER_SCALARS + 1)
                } else {
                    "拼".into()
                };
                assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
                assert!(view.is_composing());

                view.reset_model_draft(config.connection.as_ref());

                let expected = ModelDraft::from_connection(config.connection.as_ref());
                assert_eq!(view.model_draft.scope, expected.scope);
                assert_eq!(view.model_draft.protocol, expected.protocol);
                assert_eq!(view.model_draft.endpoint, expected.endpoint);
                assert_eq!(view.model_draft.model, expected.model);
                assert_eq!(view.model_draft.api_key_env, expected.api_key_env);
                assert!(!view.is_composing());
                assert!(view.preedit.is_empty());
                assert_eq!(view.preedit_cursor, 0);
                assert!(view.model_config == config);
                assert_eq!(view.composer(), "Keep this conversation draft");
            }
        }
    }

    #[test]
    fn explicit_model_draft_reset_preserves_conversation_ime_ownership() {
        for config in [local_config(), AssistantConfig::default()] {
            for rejected in [false, true] {
                let mut view = AssistantView::new();
                view.set_model_state(&config, false);
                view.focus_composer();
                assert!(view.append("Keep this conversation draft"));
                let preedit = if rejected {
                    "x".repeat(MAX_COMPOSER_SCALARS + 1)
                } else {
                    "拼".into()
                };
                assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);

                view.reset_model_draft(config.connection.as_ref());

                assert!(view.is_composing());
                assert_eq!(view.preedit, if rejected { "" } else { "拼" });
                assert_eq!(view.preedit_cursor, usize::from(!rejected));
                assert!(!view.append("premature text"));
                assert!(!view.backspace());
                assert!(view.model_config == config);
                assert_eq!(view.composer(), "Keep this conversation draft");
            }
        }
    }

    #[test]
    fn explicit_model_draft_reset_retires_clear_confirmation_and_pressed_targets() {
        let mut view = AssistantView::new();
        let config = local_config();
        view.set_model_state(&config, false);
        view.toggle_model_settings();
        let clear = AssistantUiAction::ClearModelSettings;
        assert_eq!(view.confirm_action(clear), None);
        assert!(view.clear_confirmation);
        view.scene([640, 800], &PanelChromeState::default());
        view.presented();
        let at = point(&view, clear);
        assert!(view.press(at, PointerSource::Mouse));

        view.reset_model_draft(config.connection.as_ref());

        assert!(!view.clear_confirmation);
        view.presented();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
        view.scene([640, 800], &PanelChromeState::default());
        view.presented();
        let at = point(&view, clear);
        assert!(view.press(at, PointerSource::Mouse));
        assert_eq!(view.release(at, PointerSource::Mouse), Some(clear));
        assert_eq!(view.confirm_action(clear), None);
        assert!(view.clear_confirmation);
    }

    #[test]
    fn loaded_connection_preserves_conversation_preedit_and_rejected_ime_ownership() {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            view.set_storage_state("Loading assistant settings", true);
            view.focus_composer();
            assert!(view.append("Send after composition: "));
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
            assert!(view.is_composing());

            // A Load completion replaces settings and accepted dialogue while
            // the independently owned conversation draft may still be composing.
            view.clear_messages();
            view.set_model_state(&local_config(), false);
            view.set_storage_state("Assistant settings saved", false);

            assert!(view.is_composing(), "rejected={rejected}");
            assert_eq!(view.preedit, if rejected { "" } else { "拼" });
            assert_eq!(view.preedit_cursor, usize::from(!rejected));
            assert_eq!(view.composer(), "Send after composition: ");
            assert_eq!(view.model_draft.model, "synthetic-assistant-model");
            assert!(!view.append("premature text"));
            assert!(!view.backspace());
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());

            view.clear_preedit();
            assert!(view.append("拼音"));
            assert_eq!(view.composer(), "Send after composition: 拼音");
        }
    }

    #[test]
    fn connection_replacement_clears_preedit_owned_by_the_replaced_model_field() {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            let mut config = local_config();
            view.set_model_state(&config, false);
            assert!(view.append("Keep this conversation draft"));
            view.toggle_model_settings();
            view.focus_model_field(ModelField::Model);
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
            assert!(view.is_composing());

            config.connection.as_mut().unwrap().model = "replacement-model".into();
            view.set_model_state(&config, false);

            assert!(!view.is_composing());
            assert!(view.preedit.is_empty());
            assert_eq!(view.preedit_cursor, 0);
            assert_eq!(
                view.model_connection_draft().unwrap().model,
                "replacement-model"
            );
            assert_eq!(view.composer(), "Keep this conversation draft");
        }
    }

    #[test]
    fn background_busy_and_status_changes_preserve_conversation_ime_ownership() {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            let config = local_config();
            view.set_model_state(&config, false);
            assert!(view.append("Unsent draft: "));
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);

            for (model_busy, storage_status, storage_busy) in [
                (true, "Saving assistant settings", true),
                (true, "Assistant settings saved", false),
                (false, "Loading assistant settings", true),
                (false, "Assistant settings saved", false),
            ] {
                view.set_model_state(&config, model_busy);
                view.set_storage_state(storage_status, storage_busy);
                view.set_status("Assistant reply ready");
                assert!(view.is_composing(), "rejected={rejected}");
                assert_eq!(view.preedit, if rejected { "" } else { "拼" });
                assert_eq!(view.preedit_cursor, usize::from(!rejected));
                assert_eq!(view.composer(), "Unsent draft: ");
                assert!(!view.backspace());
                view.scene([640, 560], &PanelChromeState::default());
                view.presented();
                assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
            }
        }
    }

    #[test]
    fn storage_busy_clears_model_field_preedit_and_blocks_edits_until_idle() {
        for rejected in [false, true] {
            let mut view = AssistantView::new();
            let config = local_config();
            view.set_model_state(&config, false);
            assert!(view.append("Keep this conversation draft"));
            view.toggle_model_settings();
            view.focus_model_field(ModelField::Model);
            assert!(view.append("-unsaved"));
            let draft = view.model_connection_draft().unwrap();
            let preedit = if rejected {
                "x".repeat(MAX_COMPOSER_SCALARS + 1)
            } else {
                "拼".into()
            };
            assert_eq!(view.set_preedit(&preedit, Some((3, 3))), !rejected);
            assert!(view.is_composing());

            view.set_storage_state("Saving assistant settings", true);

            assert!(!view.is_composing());
            assert!(view.preedit.is_empty());
            assert_eq!(view.preedit_cursor, 0);
            assert!(!view.append("blocked"));
            assert!(!view.backspace());
            assert!(view.model_connection_draft().unwrap() == draft);
            assert!(view.model_config == config);
            assert_eq!(view.composer(), "Keep this conversation draft");

            view.set_storage_state("Assistant settings saved", false);
            assert!(view.append("-editable"));
            assert_eq!(
                view.model_draft.model,
                "synthetic-assistant-model-unsaved-editable"
            );
            assert!(view.model_config == config);
            assert_eq!(view.composer(), "Keep this conversation draft");
        }
    }

    #[test]
    fn setting_fields_enforce_their_limits_and_ime_ownership_without_mutating_chat() {
        let mut view = AssistantView::new();
        view.append("chat");
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        assert!(view.append(&"😀".repeat(64)));
        assert!(!view.append("x"));
        assert!(!view.set_preedit("x", None));
        assert!(view.is_composing());
        assert!(view.model_connection_draft().is_err());
        assert!(!view.backspace());
        view.clear_preedit();
        assert!(view.backspace());
        assert!(view.set_preedit("日", Some((1, 1))));
        assert_eq!(view.preedit_cursor, 0);
        view.focus_model_field(ModelField::ApiKeyEnv);
        assert!(!view.is_composing());
        assert!(view.append(&"X".repeat(128)));
        assert!(!view.append("X"));
        assert!(!view.append("\n"));
        assert_eq!(view.composer(), "chat");
    }

    #[test]
    fn pending_disables_natural_language_send_but_keeps_cancel_and_fixed_local_commands() {
        let mut view = AssistantView::new();
        view.append("Explain this draft");
        view.set_model_state(&local_config(), true);
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
        assert!(view.test_action_rect(AssistantUiAction::Cancel).is_some());
        assert!(
            view.test_action_rect(AssistantUiAction::Quick("/draft"))
                .is_some()
        );
        view.clear_composer_if_matches("Explain this draft");
        view.append("/draft");
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_some());
    }

    #[test]
    fn prepare_eligibility_blocks_busy_chat_retries_without_mutating_status_or_composer() {
        let mut view = AssistantView::new();
        let config = local_config();
        view.set_model_state(&config, true);
        view.set_status("Assistant request cancelled; execution or billing is unknown");
        assert!(view.append("Retry when the retired worker is free"));
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());

        assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
        assert_eq!(view.composer(), "Retry when the retired worker is free");
        assert_eq!(
            view.status,
            "Assistant request cancelled; execution or billing is unknown"
        );

        view.set_model_state(&config, false);
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_some());
        assert_eq!(
            view.confirm_action(AssistantUiAction::Prepare),
            Some(AssistantUiAction::Prepare)
        );
        assert_eq!(view.composer(), "Retry when the retired worker is free");
        assert_eq!(
            view.status,
            "Assistant request cancelled; execution or billing is unknown"
        );
    }

    #[test]
    fn prepare_eligibility_rejects_empty_and_composing_chat_for_both_input_paths() {
        for draft in ["", "  "] {
            let mut view = AssistantView::new();
            view.append(draft);
            view.scene([640, 560], &PanelChromeState::default());
            view.presented();
            assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
            assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
            assert_eq!(view.composer(), draft);
        }
        for draft in ["Explain this", "/draft"] {
            for rejected in [false, true] {
                let mut view = AssistantView::new();
                assert!(view.append(draft));
                let preedit = if rejected {
                    "x".repeat(MAX_COMPOSER_SCALARS + 1)
                } else {
                    "拼".into()
                };
                assert_eq!(view.set_preedit(&preedit, None), !rejected);
                view.scene([640, 560], &PanelChromeState::default());
                view.presented();
                assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
                assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
                assert!(view.is_composing());
                assert_eq!(view.composer(), draft);
            }
        }
    }

    #[test]
    fn prepare_eligibility_keeps_local_commands_and_respects_the_settings_lock() {
        let mut view = AssistantView::new();
        view.set_model_state(&local_config(), true);
        assert!(view.append("/draft"));
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_some());
        assert_eq!(
            view.confirm_action(AssistantUiAction::Prepare),
            Some(AssistantUiAction::Prepare)
        );

        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        view.set_storage_state("Saving assistant settings", true);
        view.scene([640, 800], &PanelChromeState::default());
        view.presented();
        assert!(
            view.test_action_rect(AssistantUiAction::ApplyModelSettings)
                .is_none()
        );
        assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
        assert_eq!(view.composer(), "/draft");

        view.set_storage_state("Assistant settings saved", false);
        view.scene([640, 800], &PanelChromeState::default());
        view.presented();
        assert!(
            view.test_action_rect(AssistantUiAction::ApplyModelSettings)
                .is_some()
        );
        assert_eq!(
            view.confirm_action(AssistantUiAction::Prepare),
            Some(AssistantUiAction::Prepare)
        );
        assert!(view.set_preedit("拼", None));
        assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
        assert!(view.is_composing());
        assert_eq!(view.composer(), "/draft");
        view.clear_preedit();
        while view.backspace() {}
        assert!(view.model_connection_draft().is_err());
        assert_eq!(
            view.confirm_action(AssistantUiAction::ClearModelSettings),
            None
        );
        assert!(view.clear_confirmation);
        view.scene([640, 800], &PanelChromeState::default());
        view.presented();
        assert!(
            view.test_action_rect(AssistantUiAction::ApplyModelSettings)
                .is_none()
        );
        assert_eq!(view.confirm_action(AssistantUiAction::Prepare), None);
        assert!(!view.clear_confirmation);
    }

    #[test]
    fn sent_text_clearing_preserves_changed_chat_and_settings_and_full_accepted_replies() {
        let mut view = AssistantView::new();
        view.append("sent");
        view.clear_composer_if_matches("old");
        assert_eq!(view.composer(), "sent");
        view.clear_composer_if_matches("sent");
        assert!(view.composer().is_empty());
        view.append("new draft");
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        view.append("synthetic-model");
        view.clear_composer_if_matches("new draft");
        assert_eq!(view.model_draft.model, "synthetic-model");
        let reply = format!("{}\n\tOK", "😀".repeat(1996));
        view.add_message("assistant", &reply);
        assert_eq!(view.messages.last().unwrap().text, reply);
        view.set_plan(Some("append_text(text: \"literal operation argument\")"));
        view.clear_messages();
        assert!(view.messages.is_empty());
        assert!(view.plan.is_none());
        assert_eq!(view.model_draft.model, "synthetic-model");
    }

    #[test]
    fn settings_controls_obey_presented_geometry_and_transitions_retire_pressed_intent() {
        let mut view = prepared();
        let at = point(&view, AssistantUiAction::ToggleModelSettings);
        assert!(view.press(at, PointerSource::Mouse));
        view.toggle_model_settings();
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert_eq!(view.release(at, PointerSource::Mouse), None);
        assert!(view.test_action_rect(AssistantUiAction::Prepare).is_none());
        let field = AssistantUiAction::FocusModelField(ModelField::Model);
        let at = point(&view, field);
        assert!(view.press(at, PointerSource::Mouse));
        assert_eq!(view.release(at, PointerSource::Mouse), Some(field));
        view.focus_model_field(ModelField::Model);
        view.append("synthetic-model");
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(view.composer_rect().is_some());
        assert!(
            view.test_action_rect(AssistantUiAction::ApplyModelSettings)
                .is_some()
        );
        assert!(
            view.test_action_rect(AssistantUiAction::ToggleCloudConsent)
                .is_none()
        );
    }

    #[test]
    fn cloud_consent_grants_only_the_visible_applied_recipient_but_revocation_stays_available() {
        let mut view = AssistantView::new();
        let mut config = local_config();
        let connection = config.connection.as_mut().unwrap();
        connection.scope = ModelScope::Cloud;
        connection.endpoint = "https://models.example/v1/chat/completions".into();
        view.set_model_state(&config, false);
        view.toggle_model_settings();
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            view.test_action_rect(AssistantUiAction::ToggleCloudConsent)
                .is_some()
        );
        view.focus_model_field(ModelField::Model);
        view.append("-other-recipient");
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            view.test_action_rect(AssistantUiAction::ToggleCloudConsent)
                .is_none()
        );
        config.cloud_consent = true;
        view.set_model_state(&config, false);
        view.cycle_model_scope();
        assert!(view.model_connection_draft().is_err());
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            view.test_action_rect(AssistantUiAction::ToggleCloudConsent)
                .is_some()
        );
    }

    fn history_page_text(view: &AssistantView) -> &str {
        let pages = view.history_pages.as_ref().unwrap();
        let start = pages.starts[view.page_index()];
        let end = pages
            .starts
            .get(view.page_index() + 1)
            .copied()
            .unwrap_or(pages.text.len());
        &pages.text[start..end]
    }

    fn history_chrome() -> PanelChromeState {
        PanelChromeState {
            ui_language: UiLanguage::English,
            ..Default::default()
        }
    }

    #[test]
    fn native_read_pages_keep_the_last_numbered_candidate_without_expanding_chat() {
        let mut view = AssistantView::new();
        let rows = (1..=32)
            .map(|i| format!("{i}. {}", "x".repeat(128)))
            .collect::<Vec<_>>()
            .join("\n");
        view.add_message("assistant", &rows);
        assert_eq!(view.messages[0].text.len(), MAX_MESSAGE_SCALARS);
        view.clear_messages();
        view.add_native_result(&rows);
        assert_eq!(view.messages[0].text, rows);
        let mut shown = String::new();
        loop {
            view.scene([420, 530], &history_chrome());
            shown.push_str(history_page_text(&view));
            if !view.next_page() {
                break;
            }
        }
        assert!(shown.contains(&rows));
        view.add_native_result(&"界".repeat(MAX_NATIVE_RESULT_SCALARS));
        assert!(view.messages.last().unwrap().text.len() <= MAX_MESSAGE_BYTES);
    }

    #[test]
    fn history_pages_retain_every_record_and_full_multilingual_reply_and_proposal() {
        let mut view = AssistantView::new();
        for index in 0..MAX_MESSAGES + 1 {
            view.add_message("user", &format!("record{index:02}"));
        }
        let reply = format!(
            "{}\nSecond line\n\tcombining e\u{301}\nReply end",
            "中文日本語한국어😀".repeat(130)
        );
        view.add_message("assistant", &reply);
        let literal = "日😀\\\"".repeat(64);
        assert_eq!(literal.chars().count(), 256);
        let proposal = serde_json::json!({"text": literal});
        let plan = format!("suzaku.draft.append {proposal}");
        view.set_plan(Some(&plan));
        let expected = view.history_text(UiLanguage::English).0;
        assert!(expected.contains("Reply end"));
        assert!(expected.contains(&plan));
        assert!(expected.contains("\\tcombining e\\u{301}"));
        assert!(!expected.contains("record00"));
        assert!(!expected.contains("record01"));
        for index in 2..=MAX_MESSAGES {
            assert!(expected.contains(&format!("record{index:02}")));
        }
        view.scene([640, 560], &history_chrome());
        assert!(view.page_count() > 3);
        while view.previous_page() {}
        let mut reconstructed = String::new();
        loop {
            let scene = view.scene([640, 560], &history_chrome());
            let page = history_page_text(&view);
            assert!(page.chars().count() <= MAX_HISTORY_PAGE_SCALARS);
            reconstructed.push_str(page);
            let body = scene
                .text_sections
                .iter()
                .filter(|section| section.role == TextRole::VoiceTranscript)
                .flat_map(|section| &section.layouts)
                .collect::<Vec<_>>();
            assert_eq!(body.len(), 1);
            assert!(!body[0].truncated);
            assert!(body[0].atlas_glyphs.len() <= MAX_HISTORY_PAGE_SCALARS);
            if !view.next_page() {
                break;
            }
        }
        assert_eq!(reconstructed, expected);
        assert_eq!(view.page_index() + 1, view.page_count());
        assert!(!view.next_page());
        assert_eq!(view.messages.len(), MAX_MESSAGES);
        assert_eq!(view.messages.last().unwrap().text, reply);
        assert_eq!(view.plan.as_deref(), Some(plan.as_str()));
    }

    #[test]
    fn default_window_opens_a_proposal_on_the_action_and_a_reply_on_the_answer() {
        for ui_language in UiLanguage::ALL {
            let chrome = PanelChromeState {
                ui_language,
                ..history_chrome()
            };
            for (width, height) in [(620, 460), (480, 420), (640, 560)] {
                let mut view = AssistantView::new();
                view.add_message("user", "/draft");
                view.set_plan(Some("suzaku.draft.read {}"));
                view.scene([width, height], &chrome);
                assert!(
                    history_page_text(&view).contains("suzaku.draft.read {}"),
                    "{ui_language:?} {width}x{height} opened the proposal on a page without its action"
                );
                view.set_plan(None);
                view.add_message("assistant", "Here is the reply.");
                view.scene([width, height], &chrome);
                assert!(
                    history_page_text(&view).contains("Here is the reply."),
                    "{ui_language:?} {width}x{height} opened a reply on a page without its text"
                );
                view.add_message("assistant", "\n\n  返信です。\n\nSecond paragraph");
                view.scene([width, height], &chrome);
                assert!(history_page_text(&view).contains("返信です。"));
                assert!(
                    view.history_pages
                        .as_ref()
                        .unwrap()
                        .text
                        .contains("\n\n  返信です。\n\nSecond paragraph")
                );
            }
        }
    }

    #[test]
    fn new_replies_and_proposals_select_the_page_containing_their_beginning() {
        let mut view = AssistantView::new();
        view.add_message("assistant", &"old history ".repeat(130));
        view.scene([640, 560], &history_chrome());
        while view.next_page() {}
        view.add_message(
            "assistant",
            &format!("Newest reply\n{}", "日本語".repeat(400)),
        );
        let (_, newest, _) = view.history_text(UiLanguage::English);
        view.scene([640, 560], &history_chrome());
        let pages = view.history_pages.as_ref().unwrap();
        assert!(pages.starts[view.page_index()] <= newest);
        assert!(
            pages
                .starts
                .get(view.page_index() + 1)
                .is_none_or(|end| newest < *end)
        );
        assert!(pages.text[newest..].starts_with("Assistant\nNewest reply"));
        view.set_plan(Some(&format!(
            "suzaku.draft.replace {}",
            serde_json::json!({"text": "😀".repeat(256)})
        )));
        let (_, _, proposal) = view.history_text(UiLanguage::English);
        let proposal = proposal.unwrap();
        view.scene([640, 560], &history_chrome());
        let pages = view.history_pages.as_ref().unwrap();
        assert!(pages.starts[view.page_index()] <= proposal);
        assert!(
            pages
                .starts
                .get(view.page_index() + 1)
                .is_none_or(|end| proposal < *end)
        );
        assert!(pages.text[proposal..].starts_with("Proposed local operation"));
    }

    #[test]
    fn resizing_history_preserves_the_current_character_anchor() {
        let mut view = AssistantView::new();
        view.add_message("assistant", &"中文日本語 한국어\n".repeat(170));
        view.scene([640, 560], &PanelChromeState::default());
        assert!(view.next_page());
        assert!(view.next_page());
        let anchor = view.history_pages.as_ref().unwrap().starts[view.page_index()];
        view.scene([480, 420], &PanelChromeState::default());
        let pages = view.history_pages.as_ref().unwrap();
        assert!(pages.starts[view.page_index()] <= anchor);
        assert!(
            pages
                .starts
                .get(view.page_index() + 1)
                .is_none_or(|end| anchor < *end)
        );
    }

    #[test]
    fn history_paging_retires_old_gestures_and_keeps_all_controls_out_of_the_composer() {
        let mut view = prepared();
        view.add_message("assistant", &"多言語long reply\n".repeat(110));
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        let next = point(&view, AssistantUiAction::NextPage);
        assert!(view.press(next, PointerSource::Mouse));
        assert!(view.next_page());
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert_eq!(view.release(next, PointerSource::Mouse), None);
        for target in &view.visible.as_ref().unwrap().targets {
            if matches!(
                target.action,
                AssistantUiAction::PreviousPage | AssistantUiAction::NextPage
            ) {
                let composer = view.composer_rect().unwrap();
                assert!(target.rect[1] + target.rect[3] < composer[1]);
            }
        }
        assert_eq!(view.composer(), "/draft");
        let page = view.page_index();
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        view.append("synthetic-model");
        view.scene([640, 560], &PanelChromeState::default());
        view.presented();
        assert!(
            view.test_action_rect(AssistantUiAction::PreviousPage)
                .is_none()
        );
        assert!(view.test_action_rect(AssistantUiAction::NextPage).is_none());
        view.toggle_model_settings();
        view.scene([640, 560], &PanelChromeState::default());
        assert_eq!(view.page_index(), page);
        assert_eq!(view.composer(), "/draft");
    }

    #[test]
    fn growing_the_window_never_loses_a_readable_history_row_to_quick_actions() {
        for text_scale in [
            DisplayTextScale::Small,
            DisplayTextScale::Medium,
            DisplayTextScale::Large,
        ] {
            let chrome = PanelChromeState {
                text_scale,
                ..Default::default()
            };
            let mut view = AssistantView::new();
            view.add_message("assistant", &"reply 中文 ".repeat(60));
            let mut readable = false;
            for height in (220..620).step_by(4) {
                let scene = view.scene([640, height], &chrome);
                view.presented();
                let shown = scene
                    .text_sections
                    .iter()
                    .any(|section| section.role == TextRole::VoiceTranscript);
                assert!(
                    !readable || shown,
                    "history disappeared at {height} for {text_scale:?}"
                );
                if shown {
                    assert!(
                        view.test_action_rect(AssistantUiAction::PreviousPage)
                            .is_some()
                            || view.test_action_rect(AssistantUiAction::NextPage).is_some()
                    );
                }
                readable |= shown;
            }
            assert!(readable);
        }
    }

    #[test]
    fn tiny_history_viewports_keep_paging_text_and_targets_before_other_controls() {
        for size in [[80, 80], [400, 220], [480, 420], [640, 560]] {
            let mut view = AssistantView::new();
            view.append("/draft");
            view.add_message("assistant", &"中文\n日本語\n한국어\n".repeat(120));
            view.set_plan(Some(&format!(
                "suzaku.draft.append {}",
                serde_json::json!({"text": "界".repeat(256)})
            )));
            let scene = view.scene(size, &PanelChromeState::default());
            view.presented();
            assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
            for target in &view.visible.as_ref().unwrap().targets {
                assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
                assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
                assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
            }
            for section in scene
                .text_sections
                .iter()
                .filter(|section| section.role == TextRole::VoiceTranscript)
            {
                for layout in &section.layouts {
                    assert!(layout.atlas_glyphs.len() <= MAX_HISTORY_PAGE_SCALARS);
                    if let Some(composer) = view.composer_rect() {
                        assert!(layout.bounds[1] + layout.bounds[3] < composer[1]);
                    }
                    for glyph in &layout.atlas_glyphs {
                        let clip = glyph.clip_rect.unwrap();
                        assert!(glyph.rect[0] >= clip[0] - 0.001);
                        assert!(glyph.rect[0] + glyph.rect[2] <= clip[0] + clip[2] + 0.001);
                        assert!(glyph.rect[1] + glyph.rect[3] <= clip[1] + clip[3] + 0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn storage_status_is_separate_from_model_and_conversation_status_and_redacts_unknown_text() {
        let mut view = AssistantView::new();
        assert_eq!(view.storage_status, STORAGE_NOT_LOADED);
        assert!(!view.storage_busy);
        view.set_model_state(&local_config(), true);
        view.set_status("Assistant reply ready");
        view.add_message("user", "SYNTHETIC_PRIVATE_CONVERSATION");
        view.set_plan(Some("SYNTHETIC_PRIVATE_PROPOSAL"));
        view.toggle_model_settings();
        view.set_storage_state("SYNTHETIC_PRIVATE_PATH_OR_CONFIG_BODY", false);
        let scene = view.scene([640, 560], &history_chrome());
        let visible = scene
            .text_sections
            .iter()
            .flat_map(|section| &section.layouts)
            .flat_map(|layout| &layout.lines)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(visible.contains(STORAGE_UNAVAILABLE));
        assert!(!visible.contains("SYNTHETIC_PRIVATE"));
        assert!(!visible.contains("This session only"));
        assert_eq!(view.model_status(), MODEL_PENDING);
        assert_eq!(view.status, "Assistant reply ready");
        assert_eq!(view.messages[0].text, "SYNTHETIC_PRIVATE_CONVERSATION");
    }

    #[test]
    fn conversation_home_shows_unconfirmed_storage_and_disables_busy_setting_shortcuts() {
        let mut view = AssistantView::new();
        view.set_model_state(&local_config(), false);
        view.set_status("Proposal ready");
        view.set_storage_state(
            "Assistant settings I/O failed; saved state is unconfirmed",
            false,
        );
        let scene = view.scene([640, 560], &history_chrome());
        let visible = scene
            .text_sections
            .iter()
            .flat_map(|section| &section.layouts)
            .flat_map(|layout| &layout.lines)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(visible.contains("Assistant settings I/O failed; saved state is unconfirmed"));
        assert!(visible.contains("Proposal ready"));
        assert_eq!(view.model_status(), MODEL_READY);
        view.set_storage_state("Saving assistant settings", true);
        let scene = view.scene([640, 560], &history_chrome());
        view.presented();
        assert!(
            scene
                .text_sections
                .iter()
                .flat_map(|section| &section.layouts)
                .flat_map(|layout| &layout.lines)
                .any(|line| line == "Saving assistant settings")
        );
        assert!(
            view.test_action_rect(AssistantUiAction::UseInputConnection)
                .is_none()
        );
        assert!(
            view.test_action_rect(AssistantUiAction::ToggleModelEnabled)
                .is_none()
        );
        assert!(
            view.test_action_rect(AssistantUiAction::ToggleModelSettings)
                .is_some()
        );
        assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
    }

    #[test]
    fn clearing_saved_settings_needs_two_fresh_presented_clicks() {
        let mut view = AssistantView::new();
        view.toggle_model_settings();
        view.scene([640, 560], &history_chrome());
        view.presented();
        let at = point(&view, AssistantUiAction::ClearModelSettings);
        assert!(view.press(at, PointerSource::Mouse));
        let intent = view.release(at, PointerSource::Mouse).unwrap();
        assert_eq!(view.confirm_action(intent), None);
        assert!(view.clear_confirmation);
        assert!(!view.press(at, PointerSource::Mouse));
        let scene = view.scene([640, 560], &history_chrome());
        view.presented();
        assert!(
            scene
                .text_sections
                .iter()
                .flat_map(|section| &section.layouts)
                .flat_map(|layout| &layout.lines)
                .any(|line| line == "Clear assistant configuration?")
        );
        let at = point(&view, AssistantUiAction::ClearModelSettings);
        assert!(view.press(at, PointerSource::Touch(DeviceId::dummy(), 11)));
        let intent = view
            .release(at, PointerSource::Touch(DeviceId::dummy(), 11))
            .unwrap();
        assert_eq!(
            view.confirm_action(intent),
            Some(AssistantUiAction::ClearModelSettings)
        );
        assert!(!view.clear_confirmation);
    }

    #[test]
    fn other_actions_and_configuration_changes_cancel_clear_confirmation() {
        let mut view = AssistantView::new();
        view.set_model_state(
            &AssistantConfig {
                enabled: false,
                ..local_config()
            },
            false,
        );
        view.toggle_model_settings();
        // The toggle requires an applied connection matching the form.
        view.focus_model_field(ModelField::Model);
        for action in [
            AssistantUiAction::ReloadModelSettings,
            AssistantUiAction::ToggleModelEnabled,
            AssistantUiAction::FocusModelField(ModelField::Model),
            AssistantUiAction::Prepare,
            AssistantUiAction::NextPage,
            AssistantUiAction::Close,
        ] {
            assert_eq!(
                view.confirm_action(AssistantUiAction::ClearModelSettings),
                None
            );
            assert!(view.clear_confirmation);
            assert_eq!(view.confirm_action(action), Some(action));
            assert!(!view.clear_confirmation);
        }
        assert_eq!(
            view.confirm_action(AssistantUiAction::ClearModelSettings),
            None
        );
        view.set_model_state(&local_config(), false);
        assert!(!view.clear_confirmation);
        assert_eq!(
            view.confirm_action(AssistantUiAction::ClearModelSettings),
            None
        );
        view.set_storage_state("Assistant settings saved", false);
        assert!(!view.clear_confirmation);
        assert_eq!(
            view.confirm_action(AssistantUiAction::ClearModelSettings),
            None
        );
        view.focus_model_field(ModelField::Model);
        assert!(!view.clear_confirmation);
        assert_eq!(
            view.confirm_action(AssistantUiAction::ClearModelSettings),
            None
        );
        view.append("-draft");
        assert!(!view.clear_confirmation);
    }

    #[test]
    fn short_completion_review_fits_one_page_and_shows_only_confirmed_mode_transitions() {
        let mut chrome = history_chrome();
        chrome.ui_language = UiLanguage::English;
        let mut control = super::super::assistant::AssistantControl::default();
        control.enabled = true;
        control.prepare("/completion deep").unwrap();
        let mut view = AssistantView::new();
        view.add_message("user", "/completion deep");
        view.set_plan(control.plan_preview().as_deref());
        view.set_status("Proposal ready");
        for ready in [false, true, false] {
            let review = control.settings_review(&chrome, ready).unwrap();
            view.set_settings_review(Some(review));
            let scene = view.scene([640, 560], &chrome);
            view.presented();
            let shown = scene
                .text_sections
                .iter()
                .flat_map(|s| &s.layouts)
                .flat_map(|l| &l.lines)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(
                shown.contains("Standard completion → Deep completion"),
                ready
            );
            assert_eq!(
                view.test_action_rect(AssistantUiAction::ConfirmSettings(review))
                    .is_some(),
                ready
            );
            assert_eq!(view.page_count(), 1);
            assert!(!shown.contains("1 / 1"));
            assert!(shown.contains("/completion deep"));
            assert!(shown.contains("suzaku.completion.set"));
        }
    }

    #[test]
    fn history_uses_natural_advances_and_keeps_whitespace_and_page_anchors() {
        use suzaku_map::ime::gpu::with_font_metrics;
        let mut view = AssistantView::new();
        let sample = "ii  W 字";
        view.add_message(
            "assistant",
            &format!("{sample}\n{}", "日本 語 abc".repeat(120)),
        );
        let chrome = history_chrome();
        let render = |view: &mut AssistantView, width: f32| {
            with_font_metrics(
                std::sync::Arc::new([('i', width), ('W', 14.0)].into()),
                || view.scene([640, 560], &chrome),
            )
        };
        let scene = render(&mut view, 1.6);
        let starts = view.history_pages.as_ref().unwrap().starts.clone();
        let body = &scene
            .text_sections
            .iter()
            .find(|s| s.role == TextRole::VoiceTranscript)
            .unwrap()
            .layouts[0];
        assert!(body.lines.iter().any(|row| row == sample));
        let pair = body
            .atlas_glyphs
            .windows(2)
            .find(|w| w[0].ch == 'i' && w[1].ch == 'i')
            .unwrap();
        assert!(pair[1].rect[0] - pair[0].rect[0] < 6.0);
        let wide = render(&mut view, 14.0);
        assert_eq!(view.history_pages.as_ref().unwrap().starts, starts);
        let body = &wide
            .text_sections
            .iter()
            .find(|s| s.role == TextRole::VoiceTranscript)
            .unwrap()
            .layouts[0];
        for glyph in &body.atlas_glyphs {
            assert!(glyph.rect[0] + glyph.rect[2] <= body.bounds[0] + body.bounds[2] + 0.001);
        }
        let text = "a日b  文\n\nx";
        assert_eq!(
            history_rows(text, 2).collect::<Vec<_>>(),
            ["a", "日", "b ", " ", "文\n", "\n", "x"]
        );
    }

    #[test]
    fn settings_receipts_only_describe_the_applied_recipient() {
        let mut view = AssistantView::new();
        let mut config = AssistantConfig {
            enabled: false,
            ..local_config()
        };
        view.set_model_state(&config, false);
        view.set_storage_state("Assistant settings loaded", false);
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        let status = |v: &AssistantView| v.form_status(v.model_connection_draft().ok().as_ref());
        assert_eq!(status(&view), "Assistant settings loaded");
        assert!(view.can_toggle_model());
        assert!(view.append("-new"));
        assert_eq!(status(&view), UNAPPLIED);
        assert_eq!(
            view.confirm_action(AssistantUiAction::ToggleModelEnabled),
            None
        );
        let scene = view.scene([640, 560], &history_chrome());
        view.presented();
        let toggle = AssistantUiAction::ToggleModelEnabled;
        assert!(view.test_action_rect(toggle).is_none());
        assert!(
            view.test_action_rect(AssistantUiAction::ApplyModelSettings)
                .is_some()
        );
        assert!(
            scene
                .text_sections
                .iter()
                .flat_map(|s| &s.layouts)
                .any(|layout| layout.lines == [UNAPPLIED])
        );
        config.enabled = true;
        view.set_model_state(&config, false);
        assert_eq!(
            view.confirm_action(toggle),
            Some(toggle),
            "disable remains available"
        );
        view.cycle_model_scope();
        assert_eq!(status(&view), CHECK_CONNECTION);
        assert!(!view.can_prepare());
        view.cycle_model_scope();
        config.connection = Some(view.model_connection_draft().unwrap());
        view.set_model_state(&config, false);
        view.set_storage_state("Saving assistant settings", true);
        assert_eq!(status(&view), "Saving assistant settings");
        view.set_storage_state("Assistant settings saved", false);
        assert_eq!(status(&view), "Assistant settings saved");
        assert!(view.set_preedit("拼", None));
        assert_eq!(status(&view), UNAPPLIED);
        view.clear_preedit();
        while view.backspace() {}
        assert_eq!(status(&view), "Select an explicit assistant model");
        let failure = "Assistant settings I/O failed; saved state is unconfirmed";
        view.set_storage_state(failure, false);
        assert_eq!(status(&view), failure, "an edit cannot mask a failed save");
    }

    #[test]
    fn settings_in_flight_keep_chat_editable_and_local_commands_available_without_replay() {
        let mut view = AssistantView::new();
        view.set_model_state(&local_config(), false);
        view.append("keep this message");
        let send = AssistantUiAction::Prepare;
        for busy in [
            "Loading assistant settings",
            "Saving assistant settings",
            "Clearing assistant settings",
        ] {
            view.set_storage_state(busy, true);
            view.scene([640, 560], &history_chrome());
            view.presented();
            assert!(view.test_action_rect(send).is_none());
            assert_eq!(view.confirm_action(send), None);
            assert!(view.append("!"));
            assert!(view.backspace());
            let quick = AssistantUiAction::Quick("/draft");
            assert_eq!(view.confirm_action(quick), Some(quick));
            view.set_storage_state("Assistant settings loaded", false);
            assert_eq!(view.composer(), "keep this message");
            assert!(view.messages.is_empty());
            assert_eq!(view.confirm_action(send), Some(send));
        }
        view.clear_composer_if_matches("keep this message");
        view.append("/draft");
        view.set_storage_state("Loading assistant settings", true);
        assert_eq!(view.confirm_action(send), Some(send));
    }

    #[test]
    fn narrow_assistant_preserves_complete_receipts_and_request_outcomes() {
        for ui_language in UiLanguage::ALL
            .into_iter()
            .filter(|l| *l != UiLanguage::System)
        {
            for text_scale in [
                DisplayTextScale::Small,
                DisplayTextScale::Medium,
                DisplayTextScale::Large,
            ] {
                let chrome = PanelChromeState {
                    ui_language,
                    text_scale,
                    ..Default::default()
                };
                let mut view = AssistantView::new();
                view.set_model_state(&local_config(), false);
                view.add_message("user", "keep the draft");
                let failure = "Assistant settings I/O failed; saved state is unconfirmed";
                view.set_storage_state(failure, false);
                for outcome in [
                    "Assistant request timed out; execution or billing is unknown",
                    "Assistant request cancelled; execution or billing is unknown",
                ] {
                    view.set_status(outcome);
                    let scene = view.scene([400, 460], &chrome);
                    view.presented();
                    let composer = view.composer_rect().unwrap();
                    let compact = |s: &str| s.split_whitespace().collect::<String>();
                    for key in [failure, outcome] {
                        let layout = scene
                            .text_sections
                            .iter()
                            .filter(|s| s.role == TextRole::HeaderStatus)
                            .flat_map(|s| &s.layouts)
                            .find(|l| {
                                !l.truncated
                                    && compact(&l.lines.concat()) == compact(ui_language.tr(key))
                            })
                            .unwrap_or_else(|| {
                                panic!("{key} clipped for {ui_language:?} {text_scale:?}")
                            });
                        let [_, y, _, height] = layout.bounds;
                        assert!(y + height <= composer[1] || y >= composer[1] + composer[3]);
                    }
                }
            }
        }
    }

    #[test]
    fn storage_busy_blocks_setting_controls_and_editor_mutations_but_preserves_close_and_chat() {
        let mut view = AssistantView::new();
        view.append("retained chat");
        view.set_model_state(&local_config(), false);
        view.toggle_model_settings();
        view.focus_model_field(ModelField::Model);
        let draft = view.model_draft.model.clone();
        view.set_storage_state("Saving assistant settings", true);
        view.scene([640, 560], &history_chrome());
        view.presented();
        for target in &view.visible.as_ref().unwrap().targets {
            assert!(!settings_mutation(target.action));
        }
        for action in [
            AssistantUiAction::UseInputConnection,
            AssistantUiAction::ToggleModelEnabled,
            AssistantUiAction::ToggleCloudConsent,
            AssistantUiAction::CycleModelScope,
            AssistantUiAction::CycleModelProtocol,
            AssistantUiAction::FocusModelField(ModelField::Endpoint),
            AssistantUiAction::ApplyModelSettings,
            AssistantUiAction::ReloadModelSettings,
            AssistantUiAction::ClearModelSettings,
        ] {
            assert_eq!(view.confirm_action(action), None);
        }
        assert!(!view.append("not saved"));
        assert!(!view.backspace());
        view.cycle_model_scope();
        view.cycle_model_protocol();
        assert_eq!(view.model_draft.scope, ModelScope::Local);
        assert_eq!(view.model_draft.protocol, ModelProtocol::Ollama);
        assert_eq!(view.model_draft.model, draft);
        assert_eq!(
            view.confirm_action(AssistantUiAction::Close),
            Some(AssistantUiAction::Close)
        );
        assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
        view.toggle_model_settings();
        assert!(view.append(" still editable"));
        assert_eq!(view.composer(), "retained chat still editable");
    }

    #[test]
    fn storage_settings_remain_closable_and_nonoverlapping_in_all_languages_and_short_windows() {
        for language in UiLanguage::ALL {
            for size in [[80, 80], [400, 220], [480, 420], [640, 560]] {
                for status in [
                    STORAGE_NOT_LOADED,
                    "Invalid saved assistant settings; clear or repair the file",
                    "Assistant settings clear unconfirmed; check before restarting",
                ] {
                    let mut view = AssistantView::new();
                    view.toggle_model_settings();
                    view.set_storage_state(status, false);
                    view.scene(
                        size,
                        &PanelChromeState {
                            ui_language: language,
                            text_scale: DisplayTextScale::Large,
                            ..Default::default()
                        },
                    );
                    view.presented();
                    let targets = &view.visible.as_ref().unwrap().targets;
                    assert!(
                        targets
                            .iter()
                            .any(|target| target.action == AssistantUiAction::Close)
                    );
                    for (index, target) in targets.iter().enumerate() {
                        assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
                        assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
                        assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
                        for other in &targets[index + 1..] {
                            assert!(
                                target.rect[0] + target.rect[2] <= other.rect[0] + 0.001
                                    || other.rect[0] + other.rect[2] <= target.rect[0] + 0.001
                                    || target.rect[1] + target.rect[3] <= other.rect[1] + 0.001
                                    || other.rect[1] + other.rect[3] <= target.rect[1] + 0.001,
                                "setting targets must not overlap"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn settings_fields_and_targets_remain_within_short_and_multilingual_viewports() {
        for language in UiLanguage::ALL.into_iter().skip(1) {
            for size in [[80, 80], [400, 220], [480, 420], [640, 560], [960, 800]] {
                let mut view = AssistantView::new();
                view.toggle_model_settings();
                view.focus_model_field(ModelField::Endpoint);
                let chrome = PanelChromeState {
                    ui_language: language,
                    text_scale: DisplayTextScale::Large,
                    ..Default::default()
                };
                let scene = view.scene(size, &chrome);
                view.presented();
                assert!(view.test_action_rect(AssistantUiAction::Close).is_some());
                for target in &view.visible.as_ref().unwrap().targets {
                    assert!(target.rect[0] >= 0.0 && target.rect[1] >= 0.0);
                    assert!(target.rect[0] + target.rect[2] <= size[0] as f32 + 0.001);
                    assert!(target.rect[1] + target.rect[3] <= size[1] as f32 + 0.001);
                }
                for glyph in scene.atlas_glyphs {
                    let clip = glyph.clip_rect.unwrap();
                    assert!(clip.iter().all(|value| value.is_finite()));
                    assert!(clip[0] >= 0.0 && clip[1] >= 0.0);
                    assert!(clip[0] + clip[2] <= size[0] as f32 + 0.001);
                    assert!(clip[1] + clip[3] <= size[1] as f32 + 0.001);
                }
            }
        }
    }

    #[test]
    fn every_assistant_owned_label_has_seven_translations() {
        let catalog = include_str!("../../ui/catalog.tsv");
        for key in [
            TITLE,
            MODEL_UNCONFIGURED,
            MODEL_DISABLED,
            MODEL_READY,
            MODEL_CONSENT,
            MODEL_PENDING,
            BOUNDARY,
            READY,
            UNAPPLIED,
            TAB_EDIT,
            RESUME,
            RETURN_PANEL,
            DISCARD_CHAT,
            FIELD_KEYS,
            CHECK_CONNECTION,
            "Assistant input",
            "Model settings",
            "Back to conversation",
            "Use input connection",
            "Disable assistant model",
            "Enable assistant model",
            "Reload saved settings",
            "Clear saved settings",
            "Clear assistant configuration?",
            "Scope: Local",
            "Scope: Cloud",
            "Protocol: Auto",
            "Protocol: Ollama",
            "Protocol: OpenAI compatible",
            "Protocol: Chat completions",
            "Protocol: Chat completions low",
            "Endpoint URL",
            "Model name",
            "API key environment variable name (optional)",
            "Revoke assistant cloud consent",
            "Allow assistant cloud requests",
            "Enlarge this window to edit model settings",
            "Apply and save settings",
            "Send",
            "Previous page",
            "Next page",
            "Page {}",
            "Prepare proposal",
            "Close assistant",
            "Try /completion or /completion deep",
            "Show completion mode",
            "Edit",
            "Candidates",
            "Previous candidate page",
            "Next candidate page",
            "Switch input language",
            "Finish translation before switching input",
            "Open translation tool",
            "Switch input to {}",
            "Open translator for {}",
            "Input language already selected",
            "Switching input language",
            "Input language switched",
            "Review the draft in the panel, then choose Translate",
            "Finish the active task and reopen the translator",
            "Use standard completion",
            "Use deep completion",
            "Waiting for input settings",
            "Saving completion mode",
            "Standard completion",
            "Deep completion",
            "Review in Assistant",
            "Proposed local operation",
            "You",
            "Assistant",
            "Authorize once",
            "Cancel assistant action",
            "Proposal ready",
            "Unsupported local command",
            "Return to a public target field",
            "Native operation pending",
            "Operation confirmed",
            "Operation unconfirmed; prepare again",
            "Proposal cancelled",
            "Native target changed",
            "Native assistant unavailable on this platform",
            "Read draft",
            "Read seed",
            "List candidates",
            "Next candidate",
            "Previous candidate",
            "Select candidate",
            "Adopt candidate",
            "Adopt highlighted candidate",
            "Undo adoption",
            "No active draft",
            "Undo choice",
            "Delete last character",
            "Candidate unavailable",
            "Highlight a candidate first",
            "List",
            "Count",
            "Original input",
            "Append text",
            "Replace draft",
            "Clear draft",
            "Backspace",
            "Continue input",
            "Read language",
            "Read revision",
            "Count candidates",
            "Read selected candidate index",
            "Read composition mode",
            "Read candidate kind",
            "Read candidate source",
            "Read candidate ranking weight",
        ]
        .into_iter()
        .chain(STORAGE_STATUSES)
        {
            let rows = catalog
                .lines()
                .filter(|row| row.split('\t').next() == Some(key))
                .collect::<Vec<_>>();
            assert_eq!(
                rows.len(),
                1,
                "missing or duplicate assistant resource: {key}"
            );
            let fields = rows[0].split('\t').collect::<Vec<_>>();
            assert_eq!(
                fields.len(),
                8,
                "assistant resource needs seven translations: {key}"
            );
            for (index, language) in UiLanguage::ALL.into_iter().skip(2).enumerate() {
                assert!(!fields[index + 1].trim().is_empty());
                assert_eq!(
                    language.tr(key),
                    fields[index + 1],
                    "assistant lookup failed: {} / {key}",
                    language.id()
                );
            }
        }
        let mut view = AssistantView::new();
        view.add_message("user", "Model not connected");
        assert_eq!(
            view.messages[0].text, "Model not connected",
            "user text must never be localized"
        );
    }
}
