use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use crate::languages::english::EnglishLanguagePlugin;
use crate::languages::{
    BuiltinLanguage, chinese::ChineseLanguagePlugin, japanese::JapaneseLanguagePlugin,
};

use super::{
    PredictionStatus,
    prediction::{PredictionBinding, PredictionWorker},
};
use super::{build_combinations, clamp01};
use crate::languages::llm::{LegacyPredictionAdapter, LlmCompletionProvider};
use crate::prediction::{
    MAX_CONTEXT_CHARS, MAX_PREDICTION_SEED_CHARS, PredictionError, PredictionInput,
    PredictionOutput, PredictionProvider, PredictionWait, completion_fits_budget,
    normalize_completion_text,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub mode: Mode,
    pub seed_text: String,
    pub active_language: String,
    pub selected_index: usize,
    pub draft_text: String,
    pub committed_text: String,
    pub active_source: InputSource,
    pub candidate_labels: Vec<String>,
    pub confidence: f32,
    pub degraded: bool,
    pub warnings: Vec<Warning>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Idle,
    Composing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputSource {
    Unknown,
    GazeDwell,
    HandTracking,
    Stylus,
    HardwareKeyboard,
    OnScreenPanel,
    Custom(String),
}

/// The caller owns the edit history. Retyping a previous spelling is ordinary
/// input, even when it happens to match the last candidate undo exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellingEdit {
    Input,
    Adopt,
    UndoAdoption,
}

/// At most one already displayed list, owned by the current field. This holds
/// no provider, outstanding request, committed history or user configuration.
struct AdoptionRows {
    spelling: String,
    rows: Vec<Candidate>,
    no_suggestions: bool,
}

pub(crate) enum OfflineEdit<'a> {
    Spelling(&'a str),
    Language(BuiltinLanguage),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    LowPointerPrecision,
    UnstableGaze,
    DegradedMode,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignalState {
    pub pointer_precision: f32,
    pub gaze_stability: f32,
    pub host_intent_weight: f32,
    pub source_confidence: f32,
}

impl Default for SignalState {
    fn default() -> Self {
        Self {
            pointer_precision: 1.0,
            gaze_stability: 1.0,
            host_intent_weight: 0.5,
            source_confidence: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Candidate {
    pub text: String,
    pub label: String,
    pub score: f32,
    pub kind: super::candidates::CandidateKind,
    pub source: super::candidates::CandidateSource,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CommitResult {
    pub ok: bool,
    pub reason: CommitReason,
    pub text: Option<String>,
    pub snapshot: Snapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitReason {
    Committed,
    NoCandidate,
    ConfirmationRequired,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CommitOptions {
    pub force: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EngineConfig {
    pub max_candidates: usize,
    pub initial_text: String,
    pub default_language: String,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            max_candidates: 6,
            initial_text: String::new(),
            default_language: "en".to_string(),
        }
    }
}

pub trait LanguagePlugin: Send + Sync {
    fn id(&self) -> &str;

    fn display_name(&self) -> &str {
        self.id()
    }

    fn normalize_seed(&self, input: &str) -> String {
        input.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Override for scripts whose conversion is not a product of space-delimited words.
    fn direct_candidates(&self, _seed: &str, _confidence: f32) -> Option<Vec<Candidate>> {
        None
    }

    /// Context contains only this input session's commits, never another application's text.
    fn direct_candidates_with_context(
        &self,
        seed: &str,
        _context: &str,
        confidence: f32,
    ) -> Option<Vec<Candidate>> {
        self.direct_candidates(seed, confidence)
    }

    /// Return replacements for the new reading only. The engine attaches
    /// the chosen text verbatim. It is still editable, outside commit history.
    fn direct_candidates_after_choice(
        &self,
        _chosen: &str,
        reading: &str,
        confidence: f32,
    ) -> Option<Vec<Candidate>> {
        self.direct_candidates_with_context(reading, "", confidence)
    }

    fn commit_separator(&self) -> &str {
        " "
    }

    fn expand_token(&self, token: &str, degraded: bool) -> Vec<String>;

    fn build_candidates(
        &self,
        parts: &[String],
        seed_text: &str,
        confidence: f32,
    ) -> Vec<Candidate>;
}

#[derive(Clone, Default)]
pub struct LanguageRegistry {
    plugins: HashMap<String, Arc<dyn LanguagePlugin>>,
}

impl LanguageRegistry {
    pub fn with_default_plugins() -> Self {
        let mut registry = Self {
            plugins: HashMap::new(),
        };
        registry.register(EnglishLanguagePlugin);
        registry.register(ChineseLanguagePlugin);
        registry.register(JapaneseLanguagePlugin);
        registry
    }

    pub fn register<P>(&mut self, plugin: P)
    where
        P: LanguagePlugin + 'static,
    {
        self.plugins.insert(
            plugin.id().to_string(),
            Arc::new(plugin) as Arc<dyn LanguagePlugin>,
        );
    }

    pub fn get(&self, language_id: &str) -> Option<Arc<dyn LanguagePlugin>> {
        self.plugins
            .get(language_id)
            .or_else(|| {
                BuiltinLanguage::resolve(language_id)
                    .and_then(|language| self.plugins.get(language.id()))
            })
            .cloned()
    }

    pub fn contains(&self, language_id: &str) -> bool {
        self.get(language_id).is_some()
    }

    pub fn ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.plugins.keys().cloned().collect();
        ids.sort();
        ids
    }
}

#[derive(Debug, Clone, PartialEq)]
struct CompositionState {
    mode: Mode,
    seed_text: String,
    active_language: String,
    candidates: Vec<Candidate>,
    selected_index: usize,
    draft_text: String,
    committed_text: String,
    active_source: InputSource,
    signal: SignalState,
    confidence: f32,
    degraded: bool,
    warnings: Vec<Warning>,
    // Commits only append to committed_text. Keep UTF-8 byte checkpoints, not
    // every accumulated prefix: full copies grow quadratically while typing.
    history: Vec<usize>,
}

pub struct XRTabletImeEngine {
    config: EngineConfig,
    registry: LanguageRegistry,
    // Registration is lazy, but replacing the active implementation still
    // requires the next rebuild even when a control repeats the current value.
    active_plugin_dirty: bool,
    state: CompositionState,
    prediction_worker: PredictionWorker,
    prediction: Option<PredictionBinding>,
    prediction_status: PredictionStatus,
    prediction_error: Option<PredictionError>,
    // The standalone panel owns its predictions. Its marked-text mirror
    // can be rebuilt (e.g. after calibration) but must never submit the draft.
    mirrored_draft: bool,
    selection_locked: bool,
    candidate_mix_enabled: bool,
    preferences: super::preferences::SelectionPreferences,
    candidate_baseline: Vec<Candidate>,
    adopted: super::adoption::AdoptedPrefix,
    adoption_rows: Option<Box<AdoptionRows>>,
}

impl XRTabletImeEngine {
    pub fn new(mut config: EngineConfig) -> Self {
        let committed = std::mem::take(&mut config.initial_text);
        let registry = LanguageRegistry::with_default_plugins();
        let default_language = registry
            .get(&config.default_language)
            .map(|plugin| plugin.id().to_string())
            .unwrap_or_else(|| "en".to_string());

        Self {
            config,
            registry,
            active_plugin_dirty: false,
            prediction_worker: PredictionWorker::default(),
            prediction: None,
            prediction_status: PredictionStatus::Disabled,
            prediction_error: None,
            mirrored_draft: false,
            selection_locked: false,
            candidate_mix_enabled: false,
            preferences: Default::default(),
            candidate_baseline: Vec::new(),
            adopted: Default::default(),
            adoption_rows: None,
            state: CompositionState {
                mode: Mode::Idle,
                seed_text: String::new(),
                active_language: default_language,
                candidates: Vec::new(),
                selected_index: 0,
                draft_text: String::new(),
                committed_text: committed,
                active_source: InputSource::Unknown,
                signal: SignalState::default(),
                confidence: 1.0,
                degraded: false,
                warnings: Vec::new(),
                history: Vec::new(),
            },
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            committed_text: self.state.committed_text.clone(),
            ..self.presentation_snapshot()
        }
    }

    /// The panel draws the active composition. Omit previously committed text
    /// so each frame stays independent of the length of the editing session.
    /// Hosts that need the complete committed context should use [`Self::snapshot`].
    pub fn presentation_snapshot(&self) -> Snapshot {
        Snapshot {
            mode: self.state.mode,
            seed_text: self.state.seed_text.clone(),
            active_language: self.state.active_language.clone(),
            selected_index: self.state.selected_index,
            draft_text: self.state.draft_text.clone(),
            committed_text: String::new(),
            active_source: self.state.active_source.clone(),
            candidate_labels: self
                .state
                .candidates
                .iter()
                .map(|candidate| candidate.label.clone())
                .collect(),
            confidence: self.state.confidence,
            degraded: self.state.degraded,
            warnings: self.state.warnings.clone(),
        }
    }

    pub fn register_language_plugin<P>(&mut self, plugin: P)
    where
        P: LanguagePlugin + 'static,
    {
        self.active_plugin_dirty |= plugin.id() == self.state.active_language;
        if self.active_plugin_dirty {
            self.adoption_rows = None;
            self.adopted.clear();
        }
        self.registry.register(plugin);
    }

    pub fn available_languages(&self) -> Vec<String> {
        self.registry.ids()
    }

    pub fn set_language(&mut self, language_id: impl AsRef<str>) -> Snapshot {
        if self.activate_language(language_id.as_ref()) {
            self.rebuild(None);
        }
        self.snapshot()
    }

    fn activate_language(&mut self, language_id: &str) -> bool {
        let Some(plugin) = self.registry.get(language_id) else {
            return false;
        };
        if self.state.active_language == plugin.id() {
            return self.active_plugin_dirty;
        }
        self.preferences.clear_pending();
        self.adopted.clear();
        self.state.active_language = plugin.id().to_owned();
        self.state.selected_index = 0;
        true
    }

    pub fn set_source(&mut self, source: InputSource) -> Snapshot {
        self.state.active_source = source;
        self.snapshot()
    }

    pub fn update_signal(&mut self, signal: SignalState) -> Snapshot {
        self.update_signal_if_changed(signal);
        self.snapshot()
    }

    /// Apply signal calibration and return whether candidates were rebuilt.
    /// Equal signals can still require initial calibration or a plugin refresh.
    /// A false result preserves selections and in-flight derived work unchanged.
    pub fn update_signal_if_changed(&mut self, signal: SignalState) -> bool {
        // The startup confidence is initialized on the first application;
        // later equal signals are not edits or a reason to retry prediction.
        if !self.active_plugin_dirty
            && self.state.signal == signal
            && self.state.confidence == self.compute_confidence()
        {
            return false;
        }
        self.state.signal = signal;
        self.state.confidence = self.compute_confidence();
        self.state.degraded = self.state.confidence < 0.45;
        self.state.warnings.clear();

        if self.state.signal.pointer_precision < 0.4 {
            self.state.warnings.push(Warning::LowPointerPrecision);
        }

        if self.state.signal.gaze_stability < 0.35 {
            self.state.warnings.push(Warning::UnstableGaze);
        }

        if self.state.degraded {
            self.state.warnings.push(Warning::DegradedMode);
        }

        self.rebuild(None);
        true
    }

    pub fn seed(&mut self, input: impl AsRef<str>) -> Snapshot {
        self.replace_seed(input.as_ref());
        self.snapshot()
    }

    // The native bridge needs the edit, not a full copy of the session for
    // each intermediate source, spelling and selection change.
    pub(crate) fn replace_marked_text(
        &mut self,
        input: &str,
        source: InputSource,
        edit: SpellingEdit,
    ) {
        self.state.active_source = source;
        self.edit_seed(input, edit);
    }

    /// A passive copy keeps local conversion and navigation available to the
    /// platform adapter. Only a new owner edit can resume provider dispatch.
    pub(crate) fn mirror_panel_spelling(&mut self, input: &str) {
        self.state.active_source = InputSource::OnScreenPanel;
        self.mirrored_draft = true;
        self.adopted.clear();
        self.rebuild(Some(input));
    }

    /// A field requesting conversion without prediction must bypass the
    /// mixed candidate pool, including the long-draft and context paths.
    pub(super) fn edit_offline_conversion(
        &mut self,
        edit: OfflineEdit<'_>,
        convert: impl FnOnce(&str, &str, f32) -> Vec<Candidate>,
    ) {
        debug_assert!(self.prediction.is_none());
        match edit {
            OfflineEdit::Spelling(input) => input.clone_into(&mut self.state.seed_text),
            OfflineEdit::Language(language) => {
                self.activate_language(language.id());
            }
        }
        self.state.mode = Mode::Composing;
        self.selection_locked = false;
        self.state.selected_index = 0;
        self.state.candidates = convert(
            &self.state.active_language,
            &self.state.seed_text,
            self.state.confidence,
        );
        self.render_draft();
    }

    /// Refine the offline list in place so the labels, selection and
    /// commit gate all use the same indices. The first row stays authoritative.
    pub(crate) fn edit_offline_input(
        &mut self,
        edit: OfflineEdit<'_>,
        arrange: impl FnOnce(&str, &str, &[Candidate], &mut Vec<Candidate>),
    ) {
        debug_assert!(self.prediction.is_none());
        let previous = std::mem::take(&mut self.state.candidates);
        match edit {
            OfflineEdit::Spelling(input) => self.replace_seed(input),
            OfflineEdit::Language(language) => {
                self.activate_language(language.id());
                self.rebuild(None);
            }
        }
        arrange(
            &self.state.active_language,
            &self.state.seed_text,
            &previous,
            &mut self.state.candidates,
        );
        debug_assert!(
            self.state
                .candidates
                .first()
                .is_none_or(|row| row.text == self.state.draft_text)
        );
    }

    /// Apply the same edit as [`Self::seed`] without copying the session into
    /// a snapshot. The panel reads the resulting candidates by reference.
    pub fn replace_seed(&mut self, input: &str) {
        self.edit_seed(input, SpellingEdit::Input);
    }

    /// Apply an edit validated by the host. Only an explicit, one-step undo
    /// can reuse the displayed predictions. Never look up a draft by text.
    pub fn edit_seed(&mut self, input: &str, edit: SpellingEdit) {
        self.mirrored_draft = false;
        if matches!(self.state.active_language.as_str(), "ja" | "zh-Hans") {
            self.adopted.edit(
                &self.state.seed_text,
                input,
                edit,
                self.state
                    .candidates
                    .get(self.state.selected_index)
                    .map(|row| row.text.as_str()),
            );
        }
        let restore = self
            .adoption_rows
            .take()
            .filter(|old| edit == SpellingEdit::UndoAdoption && old.spelling == input);
        let saved = if edit == SpellingEdit::Adopt {
            self.take_completed_rows(input)
        } else {
            None
        };
        self.rebuild_edit(Some(input), restore);
        self.adoption_rows = saved;
    }

    fn take_completed_rows(&mut self, input: &str) -> Option<Box<AdoptionRows>> {
        // A reply may confirm a local word or have no useful alternatives.
        // Both are settled. Never replay a timeout or a service error.
        let no_suggestions = match (self.prediction_status, self.prediction_error.as_ref()) {
            (PredictionStatus::Ready, None) => false,
            (PredictionStatus::Unavailable, Some(PredictionError::NoCandidates)) => true,
            _ => return None,
        };
        let state = &mut self.state;
        if self.active_plugin_dirty
            || input.is_empty()
            || input == state.seed_text
            || state.candidates.is_empty()
            || state.candidates.len() > super::companion::MAX_CANDIDATES
        {
            return None;
        }
        // Transfer the actual buffers instead of copying text. Unusual plugin
        // allocations must not retain more than one native frame's budget.
        let mut remaining = super::companion::MAX_FRAME_BYTES
            .checked_sub(state.seed_text.capacity())?
            .checked_sub(state.candidates.capacity() * std::mem::size_of::<Candidate>())?;
        for row in &state.candidates {
            remaining = remaining
                .checked_sub(row.text.capacity())?
                .checked_sub(row.label.capacity())?;
        }
        Some(Box::new(AdoptionRows {
            spelling: std::mem::take(&mut state.seed_text),
            rows: std::mem::take(&mut state.candidates),
            no_suggestions,
        }))
    }

    pub fn append_seed(&mut self, fragment: impl AsRef<str>) -> Snapshot {
        let fragment = fragment.as_ref().trim();

        if self.state.seed_text.is_empty() {
            self.replace_seed(fragment);
        } else {
            let mut seed = if self.adopted.text(&self.state.seed_text).is_empty() {
                std::mem::take(&mut self.state.seed_text)
            } else {
                self.state.seed_text.clone()
            };
            if !fragment.is_empty() {
                seed.push(' ');
                seed.push_str(fragment);
            }
            self.replace_seed(&seed);
        }
        self.snapshot()
    }

    pub fn move_selection(&mut self, delta: isize) -> Snapshot {
        self.move_selection_in_place(delta);
        self.snapshot()
    }

    /// Move the highlight without allocating a session snapshot. Reaching
    /// either end without a move does not make the selection explicit.
    pub fn move_selection_in_place(&mut self, delta: isize) {
        // A clamped boundary must leave prediction and adoption undo intact.
        if let Some(next) = super::candidates::CandidateNavigation::Move(delta)
            .selection(self.state.selected_index, self.state.candidates.len())
        {
            self.select_candidate_in_place(next);
        }
    }

    pub fn select_candidate(&mut self, index: usize) -> Snapshot {
        self.select_candidate_in_place(index);
        self.snapshot()
    }

    /// Explicitly select an existing candidate without copying the session.
    pub fn select_candidate_in_place(&mut self, index: usize) {
        if index < self.state.candidates.len() {
            self.state.selected_index = index;
            self.lock_prediction_selection();
            self.render_draft();
        }
    }

    /// The highlighted candidate's zero-based index, or zero for an empty list.
    pub fn selected_index(&self) -> usize {
        self.state.selected_index
    }

    /// Current input spelling before applying the highlighted conversion.
    pub fn marked_text(&self) -> &str {
        &self.state.seed_text
    }

    pub(crate) fn draft_text(&self) -> &str {
        &self.state.draft_text
    }

    /// Language identifier for the current composition.
    pub fn active_language(&self) -> &str {
        &self.state.active_language
    }

    pub fn candidates(&self) -> &[Candidate] {
        &self.state.candidates
    }

    pub fn ibus_candidate_label(&self, index: usize) -> Option<String> {
        self.state.candidates.get(index).map(|candidate| {
            super::presentation::display_label_for_seed(
                &self.state.active_language,
                &self.state.seed_text,
                &candidate.text,
                candidate.kind,
                candidate.source,
                candidate.score.clamp(0.0, 100.0).round() as u8,
            )
        })
    }

    /// Read a full replacement for continuing a composition, never its decorated label
    /// or the session's committed context. Reading it does not commit or request a model.
    pub fn selected_completion_text(&self, explicit_only: bool) -> Option<&str> {
        if self.state.seed_text.is_empty() || (explicit_only && !self.selection_locked) {
            return None;
        }
        self.state
            .candidates
            .get(self.state.selected_index)
            .map(|candidate| candidate.text.as_str())
    }

    /// Check confirmation without consuming the draft. A host can deliver first,
    /// then commit after acknowledgement, provided it keeps this selection unchanged.
    pub fn can_commit(&self, options: &CommitOptions) -> bool {
        self.state
            .candidates
            .get(self.state.selected_index)
            .is_some_and(|candidate| self.passes_control_gate(candidate, options))
    }

    /// Stage an explicit adoption before replacing the draft. This does not
    /// learn yet: edits/undo/cancel can discard it before a successful commit.
    pub fn stage_selected_preference(&mut self) {
        if self.candidate_mix_enabled
            && let Some(candidate) = self.state.candidates.get(self.state.selected_index)
        {
            self.preferences.stage(
                &self.state.active_language,
                &self.state.seed_text,
                candidate,
            );
        }
    }

    /// Hosts must disable both learning and ranking in private fields.
    pub fn set_preferences_enabled(&mut self, enabled: bool) {
        self.adoption_rows = None;
        self.preferences.set_enabled(enabled);
    }

    /// Forget confirmed and pending feedback without reordering a live draft or
    /// destroying its selection/adoption undo. The next rebuild uses defaults.
    pub fn clear_preferences(&mut self) {
        self.adoption_rows = None;
        self.preferences.clear();
    }

    pub fn preference_count(&self) -> usize {
        self.preferences.len()
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn preference_revision(&self) -> u64 {
        self.preferences.revision()
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn clear_preference_snapshot(
        &mut self,
    ) -> Result<
        crate::preferences::persistence::PreferenceSnapshot,
        crate::preferences::persistence::PreferenceError,
    > {
        self.adoption_rows = None;
        self.preferences.clear_snapshot()
    }

    /// Bounded in-memory capture only. Hosts serialize/write on their storage
    /// worker; unconfirmed adoptions and private input are never exported.
    pub fn preference_snapshot(
        &self,
    ) -> Result<
        crate::preferences::persistence::PreferenceSnapshot,
        crate::preferences::persistence::PreferenceError,
    > {
        self.preferences.snapshot()
    }

    /// Install a validated cache before typing. A late load must not overwrite
    /// new learning or change a live draft/candidate choice/undo history.
    pub fn install_preference_cache(
        &mut self,
        cache: crate::preferences::PreferenceCache,
    ) -> Result<(), crate::preferences::persistence::PreferenceError> {
        if !self.state.seed_text.is_empty()
            || !self.state.candidates.is_empty()
            || !self.state.history.is_empty()
            || !self.state.committed_text.is_empty()
        {
            return Err(crate::preferences::persistence::PreferenceError::InputBusy);
        }
        self.preferences.install(cache)
    }

    pub fn commit(&mut self, options: CommitOptions) -> CommitResult {
        self.commit_with_join(options, false)
    }

    /// Commit as [`Self::commit`] does, returning only the outcome. A panel
    /// that already delivered the text needs no copy of the cumulative output.
    pub fn commit_in_place(&mut self, options: CommitOptions) -> CommitReason {
        self.apply_commit(options, false)
    }

    /// Native hosts deliver the candidate alone. Their context must record the
    /// same bytes, without the independent editor's language-specific separator.
    pub(crate) fn commit_verbatim(&mut self, options: CommitOptions) -> CommitResult {
        self.commit_with_join(options, true)
    }

    pub(crate) fn commit_verbatim_in_place(&mut self, options: CommitOptions) -> bool {
        self.apply_commit(options, true) == CommitReason::Committed
    }

    fn commit_with_join(&mut self, options: CommitOptions, verbatim: bool) -> CommitResult {
        let reason = self.apply_commit(options, verbatim);
        let ok = reason == CommitReason::Committed;
        CommitResult {
            ok,
            reason,
            text: ok.then(|| self.state.committed_text.clone()),
            snapshot: self.snapshot(),
        }
    }

    fn apply_commit(&mut self, options: CommitOptions, verbatim: bool) -> CommitReason {
        let Some(candidate) = self.state.candidates.get(self.state.selected_index) else {
            return CommitReason::NoCandidate;
        };

        if !self.passes_control_gate(candidate, &options) {
            return CommitReason::ConfirmationRequired;
        }

        self.state.history.push(self.state.committed_text.len());
        if self.selection_locked {
            self.stage_selected_preference();
        }
        // The selection and its preference have been checked. The candidate
        // list is consumed below, so transfer the selected text without cloning.
        let text = std::mem::take(&mut self.state.candidates[self.state.selected_index].text);
        self.preferences.commit(&text);

        if self.state.committed_text.is_empty() {
            self.state.committed_text = text;
        } else {
            if !verbatim {
                let plugin = self.active_plugin();
                self.state
                    .committed_text
                    .push_str(plugin.commit_separator());
            }
            self.state.committed_text.push_str(&text);
        }

        self.state.mode = Mode::Idle;
        self.cancel_prediction();
        self.adopted.clear();
        self.state.seed_text.clear();
        self.state.candidates.clear();
        self.state.selected_index = 0;
        self.state.draft_text.clear();

        CommitReason::Committed
    }

    pub fn undo(&mut self) -> Option<Snapshot> {
        let previous = self.state.history.pop()?;
        // The captured committed context is obsolete. Invalidate work without
        // rebuilding the unchanged draft or disturbing an explicit choice.
        self.cancel_prediction();
        self.state.committed_text.truncate(previous);
        self.preferences.undo();
        Some(self.snapshot())
    }

    fn rebuild(&mut self, edit: Option<&str>) {
        if let Some(input) = edit
            && input != self.state.seed_text
        {
            self.adopted
                .edit(&self.state.seed_text, input, SpellingEdit::Input, None);
        }
        self.rebuild_edit(edit, None);
    }

    fn rebuild_edit(&mut self, edit: Option<&str>, restore: Option<Box<AdoptionRows>>) {
        // An old debounce must not expire while the new language loads its
        // dictionary. A slow provider can finish later on its own thread.
        let previous_gap = self.discard_prediction();
        self.active_plugin_dirty = false;
        self.selection_locked = false;
        let plugin = self.active_plugin();
        self.state.seed_text = plugin.normalize_seed(edit.unwrap_or(&self.state.seed_text));
        if edit.is_some() {
            self.state.selected_index = 0;
            self.state.mode = Mode::Composing;
            self.preferences.retain_draft(&self.state.seed_text);
        }
        if let Some(saved) = restore
            && saved.spelling == self.state.seed_text
        {
            // The original list is already ranked and bounded. The adopted
            // draft's in-flight reply has been retired by discard_prediction.
            self.state.candidates = saved.rows;
            if saved.no_suggestions {
                self.prediction_error = Some(PredictionError::NoCandidates);
                self.prediction_status = PredictionStatus::Unavailable;
            } else {
                self.prediction_status = PredictionStatus::Ready;
            }
            self.render_draft();
            return;
        }
        self.state.candidates = self.compose_candidates_with_plugin(plugin.as_ref());
        let prefix = self.adopted.text(&self.state.seed_text);
        if !prefix.is_empty() {
            self.state
                .candidates
                .retain(|row| row.text.starts_with(prefix));
        }
        let predict = self.will_predict();
        // Only a pending native merge with learned scores needs an unranked copy.
        // Still apply the native count and byte limits when ranking is inactive.
        if predict && self.candidate_mix_enabled && self.preferences.can_rank() {
            self.candidate_baseline.clone_from(&self.state.candidates);
        }
        self.apply_preferences(false);
        self.render_draft();
        if predict {
            self.request_prediction(edit.and(previous_gap));
        }
    }

    /// Opt into two pages of ranked words, sentences and literal input.
    /// Repeated calls preserve the current draft and explicit selection.
    pub fn enable_candidate_mix(&mut self) {
        if !self.candidate_mix_enabled {
            self.candidate_mix_enabled = true;
            self.config.max_candidates = super::candidates::PAGE_SIZE * 2;
            self.rebuild(None);
        }
    }

    /// Compatibility entry point for callers using the original IBus API.
    pub fn enable_ibus_candidate_mix(&mut self) {
        self.enable_candidate_mix();
    }

    pub fn configure_prediction(&mut self, provider: Option<Arc<dyn LlmCompletionProvider>>) {
        self.configure_prediction_provider(provider.map(|provider| {
            Arc::new(LegacyPredictionAdapter(provider)) as Arc<dyn PredictionProvider>
        }));
    }

    /// Model-independent prediction entry point. The legacy LLM API bridges here.
    pub fn configure_prediction_provider(&mut self, provider: Option<Arc<dyn PredictionProvider>>) {
        self.configure_prediction_provider_with_output(provider, PredictionOutput::default());
    }

    /// Choose a single prediction task for each settled draft. Local ranking
    /// remains synchronous and usable while that task is pending.
    pub fn configure_prediction_provider_with_output(
        &mut self,
        provider: Option<Arc<dyn PredictionProvider>>,
        output: PredictionOutput,
    ) {
        self.configure_input_prediction(None, None, provider, output);
    }

    /// Apply a provider change and any accompanying language and draft edits
    /// in one pass. Omitted fields retain the current language or spelling.
    /// The caller owns the focus boundary and any required context reset.
    pub fn configure_input_prediction(
        &mut self,
        language: Option<BuiltinLanguage>,
        draft: Option<&str>,
        provider: Option<Arc<dyn PredictionProvider>>,
        output: PredictionOutput,
    ) {
        // Legacy callers supply no timing metadata. Leave room for their
        // provider's own deadline, up to the interactive ceiling.
        self.configure_input_prediction_with_wait(
            language,
            draft,
            provider,
            output,
            PredictionWait::Fixed(crate::prediction::MAX_PREDICTION_WAIT_MS),
        );
    }

    /// Bind timing as data. No provider code runs on the input thread, even
    /// when the user changes tasks while a previous generation is still busy.
    pub fn configure_input_prediction_with_wait(
        &mut self,
        language: Option<BuiltinLanguage>,
        draft: Option<&str>,
        provider: Option<Arc<dyn PredictionProvider>>,
        output: PredictionOutput,
        wait: PredictionWait,
    ) {
        self.prediction_worker.retire();
        if let Some(language) = language {
            self.activate_language(language.id());
        }
        self.prediction = provider.map(|provider| PredictionBinding {
            provider,
            output,
            wait,
        });
        self.rebuild(draft);
    }

    /// Task bound to the live provider, independent of pending settings edits.
    pub fn prediction_output(&self) -> Option<PredictionOutput> {
        self.prediction.as_ref().map(|binding| binding.output)
    }

    /// Switch tasks on the same provider. An explicit choice freezes the current
    /// list until the next edit, even when the chosen item is the literal row.
    pub fn set_prediction_output(&mut self, output: PredictionOutput) {
        let Some(binding) = self.prediction.as_mut() else {
            return;
        };
        if binding.output == output {
            return;
        }
        binding.output = output;
        if self.selection_locked {
            self.cancel_prediction();
        } else {
            self.rebuild(None);
        }
    }

    pub fn prediction_status(&self) -> PredictionStatus {
        self.prediction_status
    }

    pub fn prediction_error(&self) -> Option<&PredictionError> {
        self.prediction_error.as_ref()
    }

    pub fn prediction_pending(&self) -> bool {
        self.prediction_status == PredictionStatus::Pending
    }

    pub fn cancel_prediction(&mut self) {
        self.discard_prediction();
    }

    fn discard_prediction(&mut self) -> Option<std::time::Duration> {
        self.adoption_rows = None;
        self.prediction_error = None;
        self.candidate_baseline.clear();
        if self.prediction.is_some() {
            self.prediction_status = PredictionStatus::Idle;
            self.prediction_worker.cancel()
        } else {
            self.prediction_status = PredictionStatus::Disabled;
            None
        }
    }

    /// A host calls this nonblocking method only while a prediction is pending.
    pub fn poll_prediction(&mut self) -> bool {
        let Some(completions) = self.prediction_worker.take_result() else {
            return false;
        };
        let baseline = std::mem::take(&mut self.candidate_baseline);
        if self.selection_locked || self.state.seed_text.is_empty() {
            return false;
        }
        let super::prediction::PredictionBatch {
            candidates: mut completions,
            continuation_prefix,
        } = match completions {
            Ok(completions) => completions,
            Err(error) => {
                self.prediction_error = Some(error);
                self.prediction_status = PredictionStatus::Unavailable;
                return false;
            }
        };
        // Strip the previous bonus before model corroboration; applying the
        // overlay twice must not inflate scores. Keep the displayed anchors so
        // model normalization uses the same primary conversion as its request.
        let local: Vec<_> = self
            .state
            .candidates
            .iter()
            .map(|candidate| {
                baseline
                    .iter()
                    .find(|base| base.text == candidate.text)
                    .unwrap_or(candidate)
                    .clone()
            })
            .collect();
        let adopted = self.adopted.text(&self.state.seed_text);
        if !adopted.is_empty() {
            // Standard-mode CJK can offer alternate readings. Already chosen
            // text is no longer a reading, including any literal whitespace.
            let anchor = continuation_prefix
                .as_deref()
                .or_else(|| local.first().map(|row| row.text.as_str()));
            completions
                .retain(|row| normalize_completion_text(&row.text, anchor).starts_with(adopted));
        }
        if self.candidate_mix_enabled {
            let (merged, accepted) = super::candidate_mix::merge_predictions_with_prefix(
                &self.state.active_language,
                &self.state.seed_text,
                local,
                completions,
                continuation_prefix,
                // Merge at most 12 local candidates plus six model replies
                // and their derived words. Keep that whole bounded pool until
                // preferences are applied, or a learned sentence can vanish
                // before its bonus gets a chance to affect the final cutoff.
                usize::MAX,
            );
            self.prediction_status = if accepted {
                PredictionStatus::Ready
            } else {
                PredictionStatus::Unavailable
            };
            if !accepted {
                self.prediction_error = Some(PredictionError::NoCandidates);
            }
            let previous = std::mem::replace(&mut self.state.candidates, merged);
            self.apply_preferences(true);
            let changed = previous != self.state.candidates;
            self.render_draft();
            return changed;
        }
        // Keep both literal input and the best offline English completion in place
        // when an asynchronous model result arrives. CJK keeps its conversion first.
        let pinned_count = if self.state.active_language == "en" && self.config.max_candidates >= 3
        {
            local.len().min(2)
        } else {
            local.len().min(1)
        };
        let mut merged: Vec<Candidate> = local.iter().take(pinned_count).cloned().collect();
        let mut seen: BTreeSet<String> = merged.iter().map(|item| item.text.clone()).collect();
        let literal = local
            .iter()
            .find(|candidate| candidate.text == self.state.seed_text)
            .cloned();
        let prefix = continuation_prefix
            .as_deref()
            .or_else(|| local.first().map(|candidate| candidate.text.as_str()));
        for completion in completions.into_iter().take(3) {
            let text = normalize_completion_text(
                &completion.text,
                (self.state.active_language == "en")
                    .then_some(self.state.seed_text.as_str())
                    .or(prefix),
            )
            .to_string();
            if text.is_empty()
                || !completion_fits_budget(&text, prefix)
                || text.chars().any(char::is_control)
                || !seen.insert(text.clone())
            {
                continue;
            }
            merged.push(Candidate {
                label: super::presentation::model_label_for_seed(
                    &self.state.active_language,
                    &self.state.seed_text,
                    &text,
                ),
                text,
                score: self.state.confidence,
                kind: completion.kind.map(Into::into).unwrap_or_default(),
                source: super::candidates::CandidateSource::Model,
            });
        }
        self.prediction_status = if merged.len() > pinned_count {
            PredictionStatus::Ready
        } else {
            self.prediction_error = Some(PredictionError::NoCandidates);
            PredictionStatus::Unavailable
        };
        for candidate in local.into_iter().skip(pinned_count) {
            if seen.insert(candidate.text.clone()) {
                merged.push(candidate);
            }
        }
        merged.truncate(if self.state.degraded {
            3
        } else {
            self.config.max_candidates.max(1)
        });
        if let Some(literal) = literal
            && merged.len() > 1
            && !merged
                .iter()
                .any(|candidate| candidate.text == literal.text)
        {
            *merged.last_mut().unwrap() = literal;
        }
        let changed = merged != self.state.candidates;
        self.state.candidates = merged;
        self.render_draft();
        changed
    }

    /// Focus boundaries discard context to prevent suggestions leaking between apps/fields.
    pub fn clear_session_context(&mut self) {
        self.clear_prediction_context();
        self.replace_seed("");
    }

    /// Provider changes forget the old context without discarding this field's editable draft.
    pub fn clear_prediction_context(&mut self) {
        self.cancel_prediction();
        // A long-lived host can outlive a particularly large editing session.
        // Release its peak buffers when the context is no longer usable.
        self.state.committed_text = String::new();
        self.state.history = Vec::new();
        self.preferences.clear_pending();
    }

    fn apply_preferences(&mut self, freeze_anchors: bool) {
        if !self.candidate_mix_enabled {
            return;
        }
        let now = std::time::Instant::now();
        self.state.candidates = super::candidate_mix::personalize(
            &self.state.active_language,
            &self.state.seed_text,
            std::mem::take(&mut self.state.candidates),
            freeze_anchors,
            self.config.max_candidates,
            |candidate| {
                self.preferences.bonus(
                    &self.state.active_language,
                    &self.state.seed_text,
                    candidate,
                    now,
                )
            },
        );
    }

    fn lock_prediction_selection(&mut self) {
        self.selection_locked = true;
        if self.prediction_pending() {
            self.cancel_prediction();
        }
    }

    fn will_predict(&self) -> bool {
        self.prediction.is_some()
            && !self.mirrored_draft
            && !self.state.degraded
            && !self.state.seed_text.trim().is_empty()
            && self
                .state
                .seed_text
                .chars()
                .nth(MAX_PREDICTION_SEED_CHARS)
                .is_none()
    }

    fn request_prediction(&mut self, edit_gap: Option<std::time::Duration>) {
        let Some(binding) = &self.prediction else {
            return;
        };
        let context_before_cursor: String = self
            .state
            .committed_text
            .chars()
            .rev()
            .take(MAX_CONTEXT_CHARS)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let requested = self.prediction_worker.request(
            binding,
            PredictionInput {
                language_id: self.state.active_language.clone(),
                seed_text: self.state.seed_text.clone(),
                normalized_phrase: self
                    .state
                    .candidates
                    .first()
                    .map(|candidate| candidate.text.clone())
                    .unwrap_or_default(),
                context_before_cursor,
                confidence: self.state.confidence,
                degraded: self.state.degraded,
            },
            edit_gap,
        );
        self.prediction_status = if requested {
            PredictionStatus::Pending
        } else {
            self.candidate_baseline.clear();
            PredictionStatus::Unavailable
        };
    }

    fn compute_confidence(&self) -> f32 {
        clamp01(
            self.state.signal.pointer_precision * 0.35
                + self.state.signal.gaze_stability * 0.25
                + self.state.signal.host_intent_weight * 0.20
                + self.state.signal.source_confidence * 0.20,
        )
    }

    fn compose_candidates_with_plugin(&self, plugin: &dyn LanguagePlugin) -> Vec<Candidate> {
        // Long English / adopted CJK drafts only need bounded local tail
        // work. Do not truncate the actual seed, re-normalize the preserved
        // prefix, carry unrelated committed context into this window, or relax
        // request_prediction's independent whole-draft model budget.
        if self.state.seed_text.len() <= super::companion::MAX_TEXT_BYTES
            && let Some((prefix, tail)) = crate::languages::draft::long_edit_tail(
                &self.state.active_language,
                &self.state.seed_text,
                self.adopted.text(&self.state.seed_text).len(),
            )
            && let Some(base) =
                plugin.direct_candidates_with_context(tail, "", self.state.confidence)
        {
            return super::candidate_mix::offline_long_draft(
                &self.state.active_language,
                prefix,
                tail,
                base,
                if self.state.degraded {
                    3
                } else {
                    self.config.max_candidates
                },
            );
        }
        if self.state.seed_text.trim().is_empty() {
            // Printable whitespace is a real accepted preedit even though it
            // has no words. It must remain losslessly committable, not leak
            // Enter to the application with an unfinished draft.
            if !self.state.seed_text.is_empty()
                && self
                    .state
                    .seed_text
                    .chars()
                    .all(|c| c.is_whitespace() && !c.is_control())
            {
                return vec![Candidate {
                    text: self.state.seed_text.clone(),
                    label: self.state.seed_text.clone(),
                    score: if self.candidate_mix_enabled {
                        100.0
                    } else {
                        self.state.confidence
                    },
                    kind: super::candidates::CandidateKind::Literal,
                    source: super::candidates::CandidateSource::Local,
                }];
            }
            return Vec::new();
        }

        // The mixed pool keeps only the literal for an over-budget draft with
        // no supported local tail. Decide before invoking a whole-draft decoder:
        // Japanese conversion in particular must not scan a long draft merely
        // to throw all of its results away in candidate_mix::offline below.
        // Preserve bounded EN/ZH tails and the default plugin behavior.
        if self.candidate_mix_enabled
            && self.state.seed_text.chars().count() > crate::prediction::MAX_PREDICTION_SEED_CHARS
        {
            return super::candidate_mix::offline(
                &self.state.active_language,
                &self.state.seed_text,
                &self.state.committed_text,
                Vec::new(),
                self.config.max_candidates,
            );
        }

        let mut candidates: Vec<Candidate> = self
            .adopted
            .direct(
                plugin,
                &self.state.seed_text,
                &self.state.committed_text,
                self.state.confidence,
            )
            .unwrap_or_else(|| {
                // Only plugins that decline direct conversion need the token
                // product. Its intermediate strings live for this rebuild.
                let expansions: Vec<_> = self
                    .state
                    .seed_text
                    .split_whitespace()
                    .map(|token| plugin.expand_token(token, self.state.degraded))
                    .collect();
                let mut combinations = Vec::new();
                build_combinations(
                    &expansions,
                    0,
                    &mut Vec::new(),
                    &mut combinations,
                    self.config.max_candidates.max(1).saturating_mul(3),
                );
                combinations
                    .into_iter()
                    .flat_map(|parts| {
                        plugin.build_candidates(
                            &parts,
                            &self.state.seed_text,
                            self.state.confidence,
                        )
                    })
                    .collect()
            });

        if self.candidate_mix_enabled {
            return super::candidate_mix::offline(
                &self.state.active_language,
                &self.state.seed_text,
                &self.state.committed_text,
                candidates,
                if self.state.degraded {
                    3
                } else {
                    self.config.max_candidates
                },
            );
        }
        candidates.sort_by(|left, right| {
            right
                .score
                .partial_cmp(&left.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(left.text.len().cmp(&right.text.len()))
        });
        let literal = candidates
            .iter()
            .find(|candidate| candidate.text == self.state.seed_text)
            .cloned();

        let mut unique = Vec::new();
        let mut seen = BTreeSet::new();
        let limit = if self.state.degraded {
            3
        } else {
            self.config.max_candidates.max(1)
        };

        for candidate in candidates {
            if seen.insert(candidate.text.clone()) {
                unique.push(candidate);
            }

            if unique.len() >= limit {
                break;
            }
        }

        if let Some(literal) = literal
            && unique.len() > 1
            && !unique
                .iter()
                .any(|candidate| candidate.text == literal.text)
        {
            *unique.last_mut().unwrap() = literal;
        }

        if self.state.degraded
            && let Some(first) = unique.first_mut()
        {
            first.label = format!("{} [stable]", first.label);
        }

        unique
    }

    fn render_draft(&mut self) {
        // A settings refresh can retain the same highlighted word, without
        // treating it as an explicit choice. Neither a rebuild nor a later
        // model merge may transfer that highlight to another replacement.
        if !self.selection_locked
            && self.state.selected_index != 0
            && self
                .state
                .candidates
                .get(self.state.selected_index)
                .is_none_or(|row| row.text != self.state.draft_text)
        {
            self.state.selected_index = 0;
        }
        self.state.draft_text = self
            .state
            .candidates
            .get(self.state.selected_index)
            .map(|candidate| candidate.text.clone())
            .unwrap_or_default();
    }

    fn passes_control_gate(&self, candidate: &Candidate, options: &CommitOptions) -> bool {
        if options.force {
            return true;
        }

        let long_replacement = candidate.text.len() >= 18;
        let low_confidence = self.state.confidence < 0.55;
        let ambiguous = self.state.candidates.len() > 1 && self.state.selected_index > 0;

        !(long_replacement || low_confidence || ambiguous)
    }

    fn active_plugin(&self) -> Arc<dyn LanguagePlugin> {
        self.registry
            .get(&self.state.active_language)
            .or_else(|| self.registry.get("en"))
            .expect("default English language plugin must be registered")
    }
}

#[cfg(test)]
mod tests {
    use super::{Candidate, CommitOptions, EngineConfig, LanguagePlugin, XRTabletImeEngine};

    #[test]
    fn single_undo_transfers_bounded_buffers_and_skips_transient_failures() {
        use super::{PredictionError, PredictionStatus};
        let mut engine = XRTabletImeEngine::new(EngineConfig::default());
        engine.seed("hel");
        let original = engine.state.candidates.as_ptr();
        engine.prediction_status = PredictionStatus::Unavailable;
        for error in [
            PredictionError::Timeout,
            PredictionError::Unavailable,
            PredictionError::HttpStatus(429),
        ] {
            engine.prediction_error = Some(error);
            assert!(engine.take_completed_rows("hello").is_none());
        }
        engine.prediction_error = None;
        engine.prediction_status = PredictionStatus::Ready;
        assert!(engine.take_completed_rows("hel").is_none());
        assert!(engine.take_completed_rows("").is_none());
        let row = &mut engine.state.candidates[0];
        row.label.reserve(crate::ime::companion::MAX_FRAME_BYTES);
        assert!(engine.take_completed_rows("hello").is_none());
        engine.state.candidates[0].label.shrink_to_fit();
        let retained = engine.take_completed_rows("hello").unwrap();
        assert_eq!(retained.rows.as_ptr(), original);
        assert_eq!(retained.spelling, "hel");
        assert!(!retained.no_suggestions);
    }

    #[test]
    fn shared_and_ibus_mix_entry_points_preserve_the_same_explicit_choice() {
        let mut shared = XRTabletImeEngine::new(EngineConfig::default());
        let mut legacy = XRTabletImeEngine::new(EngineConfig::default());
        shared.enable_candidate_mix();
        legacy.enable_ibus_candidate_mix();
        shared.replace_seed("hel");
        legacy.replace_seed("hel");
        assert_eq!(shared.candidates(), legacy.candidates());
        let choice = shared.candidates()[1].text.clone();
        let selected = shared.select_candidate(1);
        assert_eq!(legacy.select_candidate(1), selected);
        shared.enable_ibus_candidate_mix();
        legacy.enable_candidate_mix();
        for engine in [shared, legacy] {
            assert_eq!(engine.snapshot(), selected);
            assert_eq!(engine.selected_completion_text(true), Some(choice.as_str()));
        }
    }

    #[test]
    fn native_prediction_only_copies_the_local_pool_when_preferences_can_rank() {
        use crate::prediction::{
            PredictionCancellation, PredictionError, PredictionProvider, PredictionRequest,
            PredictionResponse,
        };
        struct Offline;
        impl PredictionProvider for Offline {
            fn predict(
                &self,
                _: &PredictionRequest,
                _: &PredictionCancellation,
            ) -> Result<PredictionResponse, PredictionError> {
                Err(PredictionError::Unavailable)
            }
        }

        let mut engine = XRTabletImeEngine::new(EngineConfig {
            default_language: "zh-Hans".into(),
            ..Default::default()
        });
        engine.enable_ibus_candidate_mix();
        engine.configure_prediction_provider(Some(std::sync::Arc::new(Offline)));
        engine.replace_seed("shijian");
        assert!(engine.prediction_pending());
        assert!(engine.candidate_baseline.is_empty());
        let choice = engine
            .candidates()
            .iter()
            .position(|c| c.text == "实践")
            .unwrap();
        engine.select_candidate(choice);
        assert!(engine.commit(CommitOptions { force: true }).ok);
        assert_eq!(engine.preference_count(), 1);

        for enabled in [true, false, true] {
            engine.set_preferences_enabled(enabled);
            engine.replace_seed("shijian");
            assert!(engine.prediction_pending());
            assert_eq!(!engine.candidate_baseline.is_empty(), enabled);
        }
        engine.clear_preferences();
        engine.replace_seed("shijian");
        assert!(engine.candidate_baseline.is_empty());
    }

    #[test]
    fn token_expansion_is_local_to_the_fallback_path() {
        struct Plugin;

        impl LanguagePlugin for Plugin {
            fn id(&self) -> &str {
                "dual-path"
            }

            fn normalize_seed(&self, input: &str) -> String {
                input.to_owned()
            }

            fn direct_candidates(&self, seed: &str, _: f32) -> Option<Vec<Candidate>> {
                assert!(!seed.trim().is_empty(), "whitespace bypasses conversion");
                match seed {
                    "a\u{3000}b" => None,
                    "no results" => Some(Vec::new()),
                    _ => Some(vec![Candidate {
                        text: seed.to_owned(),
                        ..Default::default()
                    }]),
                }
            }

            fn expand_token(&self, token: &str, _: bool) -> Vec<String> {
                assert!(matches!(token, "a" | "b"), "expanded a direct draft");
                vec![token.to_owned(), token.to_uppercase()]
            }

            fn build_candidates(&self, parts: &[String], _: &str, _: f32) -> Vec<Candidate> {
                vec![Candidate {
                    text: parts.concat(),
                    ..Default::default()
                }]
            }
        }

        let mut engine = XRTabletImeEngine::new(EngineConfig::default());
        engine.register_language_plugin(Plugin);
        engine.set_language("dual-path");
        let direct = "whole phrase ".repeat(256);
        assert_eq!(engine.seed(&direct).draft_text, direct);
        engine.seed("a\u{3000}b");
        let ordered: Vec<_> = engine
            .candidates()
            .iter()
            .map(|c| c.text.as_str())
            .collect();
        assert_eq!(ordered, ["ab", "aB", "Ab", "AB"]);
        engine.seed("no results");
        assert!(engine.candidates().is_empty());
        assert_eq!(engine.seed(" \u{3000} ").draft_text, " \u{3000} ");
        engine.seed("\t");
        assert!(engine.candidates().is_empty());
    }

    #[test]
    fn panel_edits_without_snapshots_keep_selection_commit_and_undo_semantics() {
        for (language, seed) in [("en", "hel"), ("zh-Hans", "shi"), ("ja", "nihon")] {
            let config = EngineConfig {
                initial_text: "既有テキスト😀".repeat(4096),
                default_language: language.to_owned(),
                ..Default::default()
            };
            let mut expected = XRTabletImeEngine::new(config.clone());
            let mut panel = XRTabletImeEngine::new(config);
            panel.replace_seed(seed);
            assert_eq!(panel.snapshot(), expected.seed(seed));
            assert_eq!(panel.marked_text(), seed);
            assert_eq!(panel.active_language(), language);
            assert!(panel.candidates().len() > 1);
            for delta in [-1, 1, isize::MAX, isize::MIN] {
                panel.move_selection_in_place(delta);
                assert_eq!(panel.snapshot(), expected.move_selection(delta));
                assert_eq!(
                    panel.selected_completion_text(true),
                    expected.selected_completion_text(true)
                );
            }
            for index in [usize::MAX, 1] {
                panel.select_candidate_in_place(index);
                assert_eq!(panel.snapshot(), expected.select_candidate(index));
            }
            assert_eq!(panel.selected_index(), 1);
            for _ in 0..2 {
                let options = CommitOptions { force: true };
                let result = expected.commit(options.clone());
                assert_eq!(panel.commit_in_place(options), result.reason);
                assert_eq!(panel.snapshot(), result.snapshot);
            }
            assert_eq!(panel.undo(), expected.undo());
        }
    }

    #[test]
    fn presentation_omits_long_commit_history_without_changing_edits_or_undo() {
        let initial = "既有テキスト😀".repeat(4096);
        let mut engine = XRTabletImeEngine::new(EngineConfig {
            initial_text: initial.clone(),
            ..Default::default()
        });
        engine.seed("hello");
        let literal = engine
            .candidates()
            .iter()
            .position(|candidate| candidate.text == "hello")
            .unwrap();
        engine.select_candidate(literal);
        assert!(engine.commit_verbatim_in_place(CommitOptions { force: true }));
        engine.seed("hel");
        engine.select_candidate(1);
        let before = engine.snapshot();
        assert_eq!(before.committed_text, format!("{initial}hello"));
        let display = engine.presentation_snapshot();
        assert_eq!(display.committed_text.capacity(), 0);
        assert_eq!(engine.snapshot(), before);
        assert_eq!(
            display,
            super::Snapshot {
                committed_text: String::new(),
                ..before
            }
        );
        assert_eq!(engine.undo().unwrap().committed_text, initial);
        assert_eq!(engine.presentation_snapshot(), display);
    }

    #[test]
    fn clearing_a_long_context_releases_buffers_and_preserves_only_the_live_draft() {
        let mut engine = XRTabletImeEngine::new(EngineConfig::default());
        let chunk = "前😀".repeat(100);
        for _ in 0..128 {
            engine.seed(&chunk);
            assert!(engine.commit_verbatim_in_place(CommitOptions { force: true }));
        }
        assert_eq!(engine.state.committed_text, chunk.repeat(128));
        assert_eq!(engine.state.history.len(), 128);
        engine.seed("hel");
        engine.select_candidate(0);
        let mut expected = engine.snapshot();
        expected.committed_text.clear();
        engine.clear_prediction_context();
        assert_eq!(engine.snapshot(), expected);
        assert!(engine.selected_completion_text(true).is_some());
        assert_eq!(engine.state.committed_text.capacity(), 0);
        assert_eq!(engine.state.history.capacity(), 0);
        assert!(engine.undo().is_none());

        assert!(engine.commit_verbatim_in_place(CommitOptions { force: true }));
        engine.seed("new");
        engine.clear_session_context();
        assert!(engine.marked_text().is_empty());
        assert_eq!(engine.state.committed_text.capacity(), 0);
        assert_eq!(engine.state.history.capacity(), 0);
        assert!(engine.undo().is_none());
    }

    #[test]
    fn native_and_editor_history_store_only_utf8_byte_checkpoints() {
        for language in ["en", "zh-Hans"] {
            for verbatim in [false, true] {
                let initial = "前😀\u{3000}";
                let mut engine = XRTabletImeEngine::new(EngineConfig {
                    default_language: language.into(),
                    initial_text: initial.into(),
                    ..Default::default()
                });
                engine.enable_ibus_candidate_mix();
                let mut expected = initial.to_owned();
                let mut checkpoints = Vec::new();
                for chunk in ["é", "  世界", "👩‍💻", "\u{3000}"] {
                    checkpoints.push(expected.len());
                    engine.seed(chunk);
                    let index = engine
                        .candidates()
                        .iter()
                        .position(|candidate| candidate.text == chunk)
                        .unwrap();
                    engine.select_candidate(index);
                    if !verbatim && language == "en" {
                        expected.push(' ');
                    }
                    expected.push_str(chunk);
                    let result = engine.commit_with_join(CommitOptions { force: true }, verbatim);
                    assert!(result.ok);
                    assert_eq!(result.text.as_deref(), Some(expected.as_str()));
                    // The stored representation is one byte offset per commit,
                    // independent of the length of any prior committed prefix.
                    let stored: &[usize] = &engine.state.history;
                    assert_eq!(stored, checkpoints.as_slice());
                    assert!(stored.iter().all(|&byte| expected.is_char_boundary(byte)));
                }
                for byte in checkpoints.into_iter().rev() {
                    expected.truncate(byte);
                    assert_eq!(engine.undo().unwrap().committed_text, expected);
                }
                assert_eq!(expected, initial);
                assert!(engine.state.history.is_empty());
                assert!(engine.undo().is_none());
            }
        }
    }
}
