//! Choice lifecycle adapter. The frequency store knows nothing about candidates
//! or dictionaries; this layer gates learning on successful composition commits.
use super::{Candidate, candidate_mix::CandidateKind};
use crate::preferences::{Feedback, PreferenceCache, PreferenceKey};
use std::{collections::VecDeque, time::Instant};

const MAX_PENDING: usize = 32;
const MAX_UNDO: usize = 64;

fn english_word_boundary(tail: &str) -> bool {
    // Periods and colons are provisional: later typing can make them part of
    // a URL/identifier. Check every new draft, including punctuation runs,
    // without discarding ordinary sentence endings or closing punctuation.
    tail.trim_start_matches(['.', ':'])
        .chars()
        .next()
        .is_none_or(|ch| {
            ch.is_whitespace()
                || matches!(
                    ch,
                    ',' | ';'
                        | '!'
                        | '?'
                        | ')'
                        | ']'
                        | '}'
                        | '"'
                        | '”'
                        | '—'
                        | '、'
                        | '，'
                        | '。'
                        | '？'
                        | '！'
                        | '；'
                        | '：'
                        | '）'
                        | '」'
                        | '』'
                )
        })
}

struct PendingChoice {
    key: PreferenceKey,
    prefix: PreferenceKey,
    bytes: usize,
    english_word: bool,
}

pub(super) struct SelectionPreferences {
    cache: PreferenceCache,
    enabled: bool,
    pending: Vec<PendingChoice>,
    undo: VecDeque<Vec<Feedback>>,
}

impl Default for SelectionPreferences {
    fn default() -> Self {
        Self {
            cache: PreferenceCache::default(),
            enabled: true,
            pending: Vec::new(),
            undo: VecDeque::new(),
        }
    }
}

impl SelectionPreferences {
    #[cfg(target_os = "linux")]
    pub fn revision(&self) -> u64 {
        self.cache.revision()
    }

    /// An explicit global clear is allowed even in a private field. Only the
    /// already-empty cache is captured; no private draft/choice is exported.
    #[cfg(target_os = "linux")]
    pub fn clear_snapshot(
        &mut self,
    ) -> Result<
        crate::preferences::persistence::PreferenceSnapshot,
        crate::preferences::persistence::PreferenceError,
    > {
        self.clear();
        self.cache
            .snapshot_at(Instant::now(), std::time::SystemTime::now())
    }
    pub fn snapshot(
        &self,
    ) -> Result<
        crate::preferences::persistence::PreferenceSnapshot,
        crate::preferences::persistence::PreferenceError,
    > {
        if !self.enabled {
            return Err(crate::preferences::persistence::PreferenceError::PrivateContext);
        }
        self.cache
            .snapshot_at(Instant::now(), std::time::SystemTime::now())
    }

    pub fn install(
        &mut self,
        cache: PreferenceCache,
    ) -> Result<(), crate::preferences::persistence::PreferenceError> {
        use crate::preferences::persistence::PreferenceError;
        if !self.enabled {
            return Err(PreferenceError::PrivateContext);
        }
        if !self.pending.is_empty() || !self.undo.is_empty() || !self.cache.is_empty() {
            return Err(PreferenceError::InputBusy);
        }
        self.cache = cache;
        Ok(())
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.clear_pending();
    }

    pub fn clear(&mut self) {
        self.cache.clear();
        self.clear_pending();
    }

    pub fn len(&self) -> usize {
        self.cache.len()
    }

    pub fn clear_pending(&mut self) {
        self.pending.clear();
        self.undo.clear();
    }

    pub fn retain_draft(&mut self, draft: &str) {
        self.pending.retain(|choice| {
            draft
                .get(..choice.bytes)
                .is_some_and(|prefix| self.cache.fingerprint(&prefix) == choice.prefix)
                && (!choice.english_word || english_word_boundary(&draft[choice.bytes..]))
        });
    }

    pub fn stage(&mut self, language: &str, query: &str, candidate: &Candidate) {
        if !self.enabled
            || candidate.text == query
            || !matches!(
                candidate.kind,
                CandidateKind::Word | CandidateKind::Sentence
            )
        {
            return;
        }
        let Some(key) = self.cache.key(language, query, &candidate.text) else {
            return;
        };
        if self.pending.iter().any(|choice| choice.key == key) {
            return;
        }
        if self.pending.len() == MAX_PENDING {
            self.pending.remove(0);
        }
        self.pending.push(PendingChoice {
            key,
            prefix: self.cache.fingerprint(&candidate.text.as_str()),
            bytes: candidate.text.len(),
            english_word: language == "en" && candidate.kind == CandidateKind::Word,
        });
    }

    pub fn commit(&mut self, text: &str) {
        self.retain_draft(text);
        let now = Instant::now();
        let feedback = self
            .pending
            .drain(..)
            .map(|choice| self.cache.record(choice.key, now))
            .collect();
        if self.undo.len() == MAX_UNDO {
            self.undo.pop_front();
        }
        self.undo.push_back(feedback);
    }

    pub fn undo(&mut self) {
        if let Some(feedback) = self.undo.pop_back() {
            for receipt in feedback.into_iter().rev() {
                self.cache.undo(receipt);
            }
        }
    }

    pub fn can_rank(&self) -> bool {
        self.enabled && !self.cache.is_empty()
    }

    pub fn bonus(&self, language: &str, query: &str, candidate: &Candidate, now: Instant) -> f32 {
        // Staging the first confirmed choice still needs a key. Ranking an
        // empty cache never does, even for a full page of candidates.
        if !self.can_rank()
            || !matches!(
                candidate.kind,
                CandidateKind::Word | CandidateKind::Sentence
            )
        {
            return 0.0;
        }
        self.cache
            .key(language, query, &candidate.text)
            .map_or(0.0, |key| self.cache.bonus(key, now))
    }
}
