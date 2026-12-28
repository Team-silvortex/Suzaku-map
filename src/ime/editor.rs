//! Synchronous editor events after the platform has checked the source field.
//! A delayed callback still needs its platform's field identity check before
//! dispatch. Each host keeps this state beside its composition under one lock.

use super::{
    CommitOptions, InputSource, SpellingEdit, XRTabletImeEngine,
    candidates::CandidateChoice,
    offline::{CorrectionMode, OfflineSession},
};
use crate::languages::BuiltinLanguage;

/// Synchronous events for one native editor. The host owns field identity and
/// actual delivery. Text is borrowed only for the duration of dispatch.
#[derive(Clone)]
pub enum EditorEvent<'a> {
    /// Attach or resume the same field without clearing its draft.
    Activate,
    /// End the field and discard its context and unclaimed output.
    Deactivate,
    /// Replace the entire spelling from this input source.
    Replace(&'a str, InputSource),
    Clear,
    Move(isize),
    /// Use a visible slot on offline keyboards, an absolute index on desktop.
    Select(usize),
    Page(isize),
    /// Prepare a single chunk for collection by the native host.
    Commit(CommitOptions),
}

/// An offline composition with native activation and single-use commit handoff.
/// Keep one per field or deactivate before attaching another field. Delayed
/// platform callbacks must check their original field before dispatching.
///
/// ```
/// use suzaku_map::ime::{editor::{EditorEvent, OfflineEditor}, offline::CorrectionMode,
///     CommitOptions, InputSource};
/// use suzaku_map::languages::BuiltinLanguage;
///
/// let mut editor = OfflineEditor::new(BuiltinLanguage::English, CorrectionMode::Disabled);
/// editor.dispatch(EditorEvent::Activate);
/// editor.dispatch(EditorEvent::Replace("hello ", InputSource::HardwareKeyboard));
/// assert!(editor.dispatch(EditorEvent::Commit(CommitOptions::default())));
/// assert_eq!(editor.take_commit().as_deref(), Some("hello "));
/// assert_eq!(editor.take_commit(), None);
/// ```
pub struct OfflineEditor {
    input: OfflineSession,
    lifecycle: EditorLifecycle,
}

impl OfflineEditor {
    pub fn new(language: BuiltinLanguage, corrections: CorrectionMode) -> Self {
        Self::detached(OfflineSession::new(language, corrections))
    }

    /// Use the optional corrections from [`OfflineSession::for_touch_keyboard`].
    pub fn for_touch_keyboard(language: BuiltinLanguage) -> Self {
        Self::detached(OfflineSession::for_touch_keyboard(language))
    }

    fn detached(input: OfflineSession) -> Self {
        Self {
            input,
            lifecycle: EditorLifecycle::detached(),
        }
    }

    pub fn is_active(&self) -> bool {
        self.lifecycle.is_active()
    }

    /// Read only. Input changes must pass through the lifecycle checks.
    pub fn input(&self) -> &OfflineSession {
        &self.input
    }

    /// Changing the field's conversion policy also invalidates any prepared
    /// output. Reattaching the same view preserves its active spelling.
    pub fn set_conversion_only(&mut self, enabled: bool) {
        if self.input.set_conversion_only(enabled) {
            self.lifecycle.discard_commit();
        }
    }

    /// Configuration may precede activation. Return whether the language changed.
    pub fn set_language(&mut self, language: BuiltinLanguage) -> bool {
        let changed = self.input.set_language(language);
        if changed {
            self.lifecycle.discard_commit();
        }
        changed
    }

    /// Returns false for detached input, invalid slots, unsuccessful paging
    /// and failed commits. An accepted move may clamp to the current slot.
    pub fn dispatch(&mut self, event: EditorEvent<'_>) -> bool {
        self.lifecycle.dispatch(&mut self.input, event)
    }

    /// Validate a deliberate tap and prepare its exact replacement in one
    /// operation. A stale tap must not commit the spelling or another slot.
    /// The caller still owns delivery to the original field.
    pub fn commit_candidate(&mut self, choice: CandidateChoice<'_>) -> bool {
        if !self.is_active() || !self.input.accepts(choice) {
            return false;
        }
        self.dispatch(EditorEvent::Select(choice.slot))
            && self.dispatch(EditorEvent::Commit(CommitOptions { force: true }))
    }

    /// Consume the most recent prepared chunk once, before the next edit.
    pub fn take_commit(&mut self) -> Option<String> {
        self.lifecycle.take_commit()
    }
}

#[derive(PartialEq, Eq)]
enum Phase {
    // Legacy desktop clients can seed a composition before the first focus.
    Staging,
    Active,
    Detached,
}

pub(crate) struct EditorLifecycle {
    phase: Phase,
    // A prepared chunk for a native two-call commit. Only the platform can
    // deliver it, and taking it says nothing about the application's receipt.
    pending: Option<String>,
}

impl EditorLifecycle {
    pub(crate) fn staging() -> Self {
        Self {
            phase: Phase::Staging,
            pending: None,
        }
    }

    pub(crate) fn detached() -> Self {
        Self {
            phase: Phase::Detached,
            pending: None,
        }
    }

    pub(crate) fn is_active(&self) -> bool {
        self.phase == Phase::Active
    }

    pub(crate) fn take_commit(&mut self) -> Option<String> {
        self.pending.take()
    }

    pub(crate) fn discard_commit(&mut self) {
        self.pending = None;
    }

    /// Rich desktop edits share the same field and one-shot delivery boundary
    /// as ordinary replacements. Staging clients can only seed plain text.
    pub(crate) fn replace(
        &mut self,
        target: &mut impl EditorTarget,
        text: &str,
        source: InputSource,
        edit: SpellingEdit,
    ) -> bool {
        if self.phase == Phase::Detached || (edit != SpellingEdit::Input && !self.is_active()) {
            return false;
        }
        self.discard_commit();
        target.set_spelling(text, source, edit);
        true
    }

    /// Activation is idempotent for a view rebuild. A different field must
    /// detach first, even if its language and spelling happen to be identical.
    pub(crate) fn dispatch(
        &mut self,
        target: &mut impl EditorTarget,
        event: EditorEvent<'_>,
    ) -> bool {
        match event {
            EditorEvent::Activate => self.phase = Phase::Active,
            EditorEvent::Deactivate => {
                self.phase = Phase::Detached;
                self.discard_commit();
                target.end_field();
            }
            _ if self.phase == Phase::Detached => return false,
            EditorEvent::Replace(text, source) => {
                return self.replace(target, text, source, SpellingEdit::Input);
            }
            EditorEvent::Clear => {
                return self.replace(target, "", InputSource::OnScreenPanel, SpellingEdit::Input);
            }
            EditorEvent::Move(delta) => target.move_highlight(delta),
            EditorEvent::Select(index) => return target.choose(index),
            EditorEvent::Page(delta) => return target.browse(delta),
            EditorEvent::Commit(options) => {
                // A failed attempt must never expose a previous chunk.
                self.pending = target.prepare_commit(options);
                return self.pending.is_some();
            }
        }
        true
    }
}

/// The target owns selection coordinates, context retention and commit policy.
/// No editor calls, platform handles or rendered snapshots on the edit path.
pub(crate) trait EditorTarget {
    fn end_field(&mut self);
    fn set_spelling(&mut self, text: &str, source: InputSource, edit: SpellingEdit);
    fn move_highlight(&mut self, delta: isize);
    fn choose(&mut self, index: usize) -> bool;
    fn browse(&mut self, delta: isize) -> bool;
    fn prepare_commit(&mut self, options: CommitOptions) -> Option<String>;
}

impl EditorTarget for XRTabletImeEngine {
    fn end_field(&mut self) {
        self.clear_session_context();
    }

    fn set_spelling(&mut self, text: &str, source: InputSource, edit: SpellingEdit) {
        self.replace_marked_text(text, source, edit);
    }

    fn move_highlight(&mut self, delta: isize) {
        self.move_selection_in_place(delta);
    }

    fn choose(&mut self, index: usize) -> bool {
        if index >= self.candidates().len() {
            return false;
        }
        self.select_candidate_in_place(index);
        true
    }

    fn browse(&mut self, _delta: isize) -> bool {
        // Desktop presentation owns paging and supplies absolute indices.
        false
    }

    fn prepare_commit(&mut self, options: CommitOptions) -> Option<String> {
        // The engine keeps cumulative context. Deliver only the exact chunk.
        let text = self.selected_completion_text(false)?.to_owned();
        self.commit_verbatim_in_place(options).then_some(text)
    }
}

impl EditorTarget for OfflineSession {
    fn end_field(&mut self) {
        self.clear();
    }

    fn set_spelling(&mut self, text: &str, _: InputSource, _: SpellingEdit) {
        self.replace(text);
    }

    fn move_highlight(&mut self, delta: isize) {
        self.move_selection(delta);
    }

    fn choose(&mut self, index: usize) -> bool {
        self.select(index)
    }

    fn browse(&mut self, delta: isize) -> bool {
        self.page_candidates(delta)
    }

    fn prepare_commit(&mut self, options: CommitOptions) -> Option<String> {
        self.commit(options)
    }
}
