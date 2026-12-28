//! An offline composition for one editor. Hosts own event delivery, editor
//! identity, lifecycle and threading. Sessions share immutable language indexes,
//! never drafts, selections, commits or model workers. Initialize any optional
//! vocabulary packs before creating a session or calling [`warm_language`].
//!
//! Hosts replace the entire spelling and use page-local indices. A commit
//! returns text to the caller and performs no editor I/O.
//!
//! ```
//! use suzaku_map::ime::{CommitOptions, offline::{CorrectionMode, OfflineSession}};
//! use suzaku_map::languages::BuiltinLanguage;
//!
//! let mut input = OfflineSession::new(BuiltinLanguage::ChineseSimplified, CorrectionMode::Disabled);
//! input.replace("ni");
//! assert!(input.page_candidates(1));
//! assert_eq!(input.page().text(0), Some("你们"));
//! assert_eq!(input.explicit_selection(), None);
//! assert!(input.select(0));
//! assert_eq!(input.commit(CommitOptions { force: true }).as_deref(), Some("你们"));
//! assert!(input.spelling().is_empty());
//! ```

mod typo;

use super::LanguagePlugin;
pub use super::presentation::CandidatePage;
use super::{
    Candidate, CommitOptions, EngineConfig, OfflineEdit, XRTabletImeEngine,
    candidates::{
        CandidateChoice, CandidateKind, CandidateNavigation, PAGE_SIZE, page_offset, page_range,
    },
};
use crate::languages::{BuiltinLanguage, chinese, japanese::JapaneseLanguagePlugin};

/// Keyboard-specific corrections are opt-in. Neither mode edits the spelling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CorrectionMode {
    Disabled,
    EnglishQwerty,
}

/// Prepare only the requested language, without borrowing a live composition.
/// Hosts can run this on a worker before the first local suggestion.
pub fn warm_language(language: BuiltinLanguage) -> bool {
    let samples: &[&str] = match language {
        // Initials and three-letter prefixes have separate sentence indexes.
        BuiltinLanguage::English => &["h", "hel"],
        BuiltinLanguage::ChineseSimplified => &["srf", "nihao"],
        BuiltinLanguage::Japanese => &["nihongo"],
    };
    let mut scratch = OfflineSession::new(language, CorrectionMode::Disabled);
    for sample in samples {
        scratch.replace(sample);
    }
    // Prepare ordinary conversions first. A typo should not be the first
    // time the touch keyboard has to sort the full readings on the UI thread.
    if language == BuiltinLanguage::ChineseSimplified {
        chinese::warm_transpositions();
    }
    scratch.page().candidates.len() > 1
}

/// Keep one instance per editor, or call [`Self::clear`] before reusing one.
pub struct OfflineSession {
    engine: XRTabletImeEngine,
    corrections: CorrectionMode,
    pinyin_transpositions: bool,
    conversion_only: bool,
    // Browsing is independent of the engine's explicit selection lock.
    page: usize,
    // Only catalog references survive a CJK choice. Never scan the catalog
    // on the next keystroke or copy text from the surrounding editor.
    continuations: Option<(&'static str, &'static [String])>,
}

impl OfflineSession {
    pub fn new(language: BuiltinLanguage, corrections: CorrectionMode) -> Self {
        let mut engine = XRTabletImeEngine::new(EngineConfig {
            default_language: language.id().into(),
            ..EngineConfig::default()
        });
        engine.set_preferences_enabled(false);
        engine.enable_candidate_mix();
        Self {
            engine,
            corrections,
            pinyin_transpositions: false,
            conversion_only: false,
            page: 0,
            continuations: None,
        }
    }

    /// A touch QWERTY layout can suggest an English correction or an
    /// unambiguous Pinyin swap. The literal remains the default in both cases.
    pub fn for_touch_keyboard(language: BuiltinLanguage) -> Self {
        Self {
            pinyin_transpositions: true,
            ..Self::new(language, CorrectionMode::EnglishQwerty)
        }
    }

    /// Discard the entire composition and continuation, keeping language and layout.
    pub fn clear(&mut self) {
        self.page = 0;
        self.continuations = None;
        self.engine.clear_session_context();
    }

    pub(super) fn set_conversion_only(&mut self, enabled: bool) -> bool {
        if self.conversion_only == enabled {
            return false;
        }
        self.clear();
        self.conversion_only = enabled;
        true
    }

    /// Recompute the same spelling if the language changes. A repeated request
    /// leaves the current page and explicit selection in place.
    pub fn set_language(&mut self, language: BuiltinLanguage) -> bool {
        if self.engine.active_language() == language.id() {
            return false;
        }
        self.continuations = None;
        self.engine.clear_prediction_context();
        self.edit(OfflineEdit::Language(language), false);
        true
    }

    /// Replace the complete, unconverted draft. An empty draft clears context.
    pub fn replace(&mut self, text: &str) {
        if text.is_empty() {
            self.clear();
            return;
        }
        // Speech and handwriting can deliver the same spelling twice. While
        // browsing, keep the visible page and skip a redundant ranking pass.
        if self.spelling() == text && self.engine.selected_completion_text(true).is_none() {
            return;
        }
        let adjacent = self.page == 0 && adjacent_spellings(self.spelling(), text);
        self.edit(OfflineEdit::Spelling(text), adjacent);
    }

    fn edit(&mut self, edit: OfflineEdit<'_>, adjacent: bool) {
        self.page = 0;
        if self.conversion_only {
            self.engine.edit_offline_conversion(edit, conversions);
            return;
        }
        self.engine
            .edit_offline_input(edit, |language, text, old, rows| {
                if rows.len() == 1 && rows[0].text == text {
                    let alternative = match language {
                        "en" if self.corrections == CorrectionMode::EnglishQwerty => {
                            typo::suggest(text).map(|fixed| suggestion(fixed, CandidateKind::Word))
                        }
                        "zh-Hans"
                            if self.pinyin_transpositions
                                && rows[0].kind == CandidateKind::Literal =>
                        {
                            chinese::pinyin_transposition(text)
                                .map(|(fixed, kind)| suggestion(fixed.to_owned(), kind))
                        }
                        _ => None,
                    };
                    if let Some(row) = alternative {
                        rows.push(row);
                        return;
                    }
                }
                if let Some((trigger, phrases)) = self.continuations {
                    suggest_tail(trigger, phrases, rows);
                }
                if adjacent {
                    keep_slots(old, rows);
                }
            });
    }

    pub fn language_id(&self) -> &str {
        self.engine.active_language()
    }

    /// The spelling is independent of the highlighted conversion.
    pub fn spelling(&self) -> &str {
        self.engine.marked_text()
    }

    /// Full ranked list, for hosts such as the pack preview that do their own layout.
    pub fn candidates(&self) -> &[Candidate] {
        self.engine.candidates()
    }

    /// Only a deliberate choice can override the spelling on commit.
    pub fn explicit_selection(&self) -> Option<&str> {
        self.engine.selected_completion_text(true)
    }

    pub fn page(&self) -> CandidatePage<'_> {
        CandidatePage::new(
            self.spelling(),
            self.candidates(),
            self.page,
            self.engine.selected_index(),
        )
    }

    /// Move without wrapping, selecting a candidate or changing the spelling.
    pub fn page_candidates(&mut self, delta: isize) -> bool {
        let Some(next) = page_offset(self.page, self.candidates().len(), delta) else {
            return false;
        };
        self.page = next;
        true
    }

    /// Resolve against the current ranked rows, independent of how the host
    /// presented them. Use the full replacement even for shortened previews.
    pub(super) fn accepts(&self, choice: CandidateChoice<'_>) -> bool {
        let range = page_range(self.page, self.candidates().len());
        self.language_id() == choice.language.id()
            && self.spelling() == choice.spelling
            && self.page == choice.page
            && self.candidates()[range]
                .get(choice.slot)
                .is_some_and(|row| row.text == choice.text)
    }

    /// Select a zero-based slot on the visible page. Ignore out-of-range slots.
    pub fn select(&mut self, index: usize) -> bool {
        let range = page_range(self.page, self.candidates().len());
        if index >= range.len() {
            return false;
        }
        self.engine.select_candidate_in_place(range.start + index);
        true
    }

    pub fn move_selection(&mut self, delta: isize) {
        let range = page_range(self.page, self.candidates().len());
        if delta == 0 || range.is_empty() {
            return;
        }
        let selected = self.engine.selected_index();
        let next = if range.contains(&selected) {
            CandidateNavigation::Move(delta).selection(selected - range.start, range.len())
        } else {
            Some(if delta > 0 { 0 } else { range.len() - 1 })
        };
        if let Some(slot) = next {
            self.select(slot);
        }
    }

    /// Return the text to deliver exactly once. If delivery fails, the host
    /// must clear continuation state before restoring its editor's spelling.
    pub fn commit(&mut self, options: CommitOptions) -> Option<String> {
        if self.spelling().is_empty() {
            return None;
        }
        // Only an explicit choice may replace the user's text. Enter and
        // punctuation otherwise deliver the spelling, including trailing spaces.
        let selection = self.engine.selected_completion_text(true);
        if selection.is_some() && !self.engine.can_commit(&options) {
            return None;
        }
        let text = selection.unwrap_or_else(|| self.engine.marked_text());
        let language = self.engine.active_language();
        let remember = !self.conversion_only && selection.is_some() && text.len() <= 96;
        self.continuations = (remember && language != "en")
            .then(|| crate::lexicon::active(language))
            .flatten()
            .and_then(|lexicon| {
                lexicon
                    .continuations()
                    .find(|(trigger, _)| *trigger == text)
            });
        let english_word = remember
            && language == "en"
            && self.engine.candidates()[self.engine.selected_index()].kind == CandidateKind::Word;
        let committed = text.to_owned();
        self.page = 0;
        if english_word {
            // One short choice, never cumulative history. The IME drops it
            // on delivery failure, cursor changes or a missing separator.
            self.engine.clear_prediction_context();
            if !self.engine.commit_verbatim_in_place(options) {
                return None;
            }
        } else {
            self.engine.clear_session_context();
        }
        Some(committed)
    }
}

/// Never extend a reading or apply a spelling correction. Keep the original
/// spelling reachable even if there are many exact homophones.
fn conversions(language: &str, text: &str, confidence: f32) -> Vec<Candidate> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut rows = if text
        .chars()
        .nth(crate::languages::draft::LOCAL_TAIL_CHARS)
        .is_some()
    {
        Vec::new()
    } else {
        match language {
            "zh-Hans" => chinese::pinyin_conversions(text, confidence),
            "ja" => JapaneseLanguagePlugin
                .direct_candidates(text, confidence)
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    };
    rows.retain(|row| row.text != text);
    rows.truncate(2 * PAGE_SIZE - 1);
    rows.push(suggestion(text.to_owned(), CandidateKind::Literal));
    rows
}

fn suggestion(text: String, kind: CandidateKind) -> Candidate {
    Candidate {
        label: text.clone(),
        text,
        kind,
        score: 90.0,
        ..Candidate::default()
    }
}

fn suggest_tail(trigger: &str, phrases: &[String], rows: &mut Vec<Candidate>) {
    let Some(first) = rows.first() else { return };
    if first.kind == CandidateKind::Literal || first.text.is_empty() {
        return;
    }
    let Some(tail) = phrases
        .iter()
        .take(PAGE_SIZE)
        .filter_map(|line| line.strip_prefix(trigger))
        .find(|tail| {
            tail.len() <= 480 && tail.len() > first.text.len() && tail.starts_with(&first.text)
        })
    else {
        return;
    };
    if let Some(index) = rows.iter().position(|c| c.text == tail) {
        rows[1..=index].rotate_right(1);
    } else if rows.len() < PAGE_SIZE * 2 {
        rows.insert(1, suggestion(tail.to_owned(), CandidateKind::Sentence));
    }
}

fn adjacent_spellings(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    !short.is_empty()
        && long
            .strip_prefix(short)
            .is_some_and(|tail| tail.chars().count() == 1 && !tail.starts_with(char::is_whitespace))
}

// Protect the primary conversion and strongest completion. Only move
// surviving alternatives within the visible page, never between pages.
fn keep_slots(previous: &[Candidate], rows: &mut [Candidate]) {
    let end = rows.len().min(PAGE_SIZE);
    for (slot, prior) in previous.iter().take(end).enumerate().skip(2) {
        if let Some(offset) = rows[2..end].iter().position(|row| row.text == prior.text) {
            rows.swap(slot, offset + 2);
        }
    }
}

#[cfg(test)]
mod tests;
