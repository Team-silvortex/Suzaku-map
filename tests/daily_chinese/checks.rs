//! Shared assertions for the Chinese daily lexicon fixtures. Each group keeps
//! its own page and undo guarantees. Spellings preserve the order under test.
use std::collections::HashSet;
use suzaku_map::ime::{
    CommitOptions, EngineConfig, PredictionStatus, XRTabletImeEngine,
    candidate_mix::{CandidateKind, CandidateSource, PAGE_SIZE},
};

pub(super) fn engine(seed: &str) -> XRTabletImeEngine {
    let mut ime = XRTabletImeEngine::new(EngineConfig {
        default_language: "zh-Hans".into(),
        ..Default::default()
    });
    ime.enable_ibus_candidate_mix();
    ime.seed(seed);
    ime
}

pub(super) fn offline_engine(seed: &str) -> XRTabletImeEngine {
    let mut ime = XRTabletImeEngine::new(EngineConfig {
        default_language: "zh-Hans".into(),
        ..Default::default()
    });
    ime.enable_ibus_candidate_mix();
    ime.seed(seed);
    assert_eq!(ime.prediction_status(), PredictionStatus::Disabled);
    ime
}

pub(super) fn apostrophe_first(reading: &str) -> [String; 4] {
    [
        reading.into(),
        reading.replace('\'', " "),
        reading.replace('\'', ""),
        reading.replace('\'', " ").to_ascii_uppercase(),
    ]
}

pub(super) fn joined_then_spaced(reading: &str) -> [String; 4] {
    [
        reading.replace('\'', ""),
        reading.replace('\'', " "),
        reading.to_owned(),
        reading.replace('\'', " ").to_ascii_uppercase(),
    ]
}

pub(super) fn spellings_with_tabs(reading: &str) -> [String; 5] {
    [
        reading.replace('\'', ""),
        reading.replace('\'', " "),
        reading.into(),
        reading.replace('\'', "\t"),
        reading.replace('\'', " ").to_ascii_uppercase(),
    ]
}

pub(super) fn joined_then_apostrophe(reading: &str) -> [String; 4] {
    [
        reading.replace('\'', ""),
        reading.into(),
        reading.replace('\'', " "),
        reading.replace('\'', " ").to_ascii_uppercase(),
    ]
}

pub(super) fn first_page_index(ime: &XRTabletImeEngine, text: &str, kind: CandidateKind) -> usize {
    ime.candidates()
        .iter()
        .take(PAGE_SIZE)
        .position(|candidate| candidate.text == text && candidate.kind == kind)
        .unwrap_or_else(|| panic!("missing {kind:?} {text:?}: {:?}", ime.candidates()))
}

pub(super) fn assert_local_draft(ime: &XRTabletImeEngine, seed: &str) {
    assert_eq!(ime.snapshot().seed_text, seed);
    assert!(ime.snapshot().committed_text.is_empty());
    assert!(ime.candidates().len() <= 12);
    assert!(
        ime.candidates().iter().any(|candidate| {
            candidate.text == seed && candidate.kind == CandidateKind::Literal
        })
    );
    assert!(
        ime.candidates()
            .iter()
            .all(|candidate| candidate.source == CandidateSource::Local)
    );
    assert_eq!(
        ime.candidates().len(),
        ime.candidates()
            .iter()
            .map(|candidate| &candidate.text)
            .collect::<HashSet<_>>()
            .len()
    );
}

pub(super) fn commit_local_and_undo(ime: &mut XRTabletImeEngine, text: &str, kind: CandidateKind) {
    let index = if kind == CandidateKind::Literal {
        ime.candidates()
            .iter()
            .position(|candidate| candidate.text == text && candidate.kind == kind)
            .unwrap_or_else(|| panic!("missing literal {text:?}: {:?}", ime.candidates()))
    } else {
        first_page_index(ime, text, kind)
    };
    assert_eq!(ime.candidates()[index].source, CandidateSource::Local);
    ime.select_candidate(index);
    assert_eq!(ime.selected_completion_text(true), Some(text));
    assert!(ime.snapshot().committed_text.is_empty());
    let result = ime.commit(CommitOptions { force: true });
    assert!(result.ok);
    assert_eq!(result.text.as_deref(), Some(text));
    assert_eq!(ime.snapshot().committed_text, text);
    assert!(ime.candidates().is_empty());
    let second = ime.commit(CommitOptions { force: true });
    assert!(!second.ok);
    assert_eq!(second.text, None);
    assert_eq!(ime.snapshot().committed_text, text);
    assert!(ime.undo().unwrap().committed_text.is_empty());
    assert!(ime.undo().is_none());
}

pub(super) fn commit_first_page_and_undo(
    ime: &mut XRTabletImeEngine,
    text: &str,
    kind: CandidateKind,
) {
    let index = first_page_index(ime, text, kind);
    ime.select_candidate(index);
    assert_eq!(ime.selected_completion_text(true), Some(text));
    assert!(ime.snapshot().committed_text.is_empty());
    let result = ime.commit(CommitOptions { force: true });
    assert!(result.ok);
    assert_eq!(result.text.as_deref(), Some(text));
    assert_eq!(ime.snapshot().committed_text, text);
    assert!(ime.candidates().is_empty());
    let second = ime.commit(CommitOptions { force: true });
    assert!(!second.ok);
    assert_eq!(second.text, None);
    assert_eq!(ime.snapshot().committed_text, text);
    assert!(ime.undo().unwrap().committed_text.is_empty());
}

pub(super) fn pool(ime: &XRTabletImeEngine, seed: &str) {
    assert_eq!(ime.snapshot().seed_text, seed);
    assert!(ime.snapshot().committed_text.is_empty());
    assert!(ime.candidates().len() <= PAGE_SIZE * 2);
    assert!(ime.candidates().iter().any(|c| c.text == seed));
    assert!(
        ime.candidates()
            .iter()
            .all(|c| c.source == CandidateSource::Local
                && c.label == c.text
                && c.score.is_finite()
                && (0.0..=100.0).contains(&c.score))
    );
    assert_eq!(
        ime.candidates().len(),
        ime.candidates()
            .iter()
            .map(|c| &c.text)
            .collect::<HashSet<_>>()
            .len()
    );
}

pub(super) fn word_index(ime: &XRTabletImeEngine, text: &str, kind: CandidateKind) -> usize {
    let at = ime
        .candidates()
        .iter()
        .position(|c| c.text == text && c.kind == kind)
        .unwrap_or_else(|| {
            panic!(
                "missing {kind:?} {text:?}, seed={:?}: {:?}",
                ime.snapshot().seed_text,
                ime.candidates()
            )
        });
    if kind == CandidateKind::Word {
        assert!(at < PAGE_SIZE, "Word left page one: {text:?}");
    }
    at
}

/// Words and authored sentences must both stay on page one.
pub(super) mod first_page {
    use super::*;

    pub(crate) fn index(ime: &XRTabletImeEngine, text: &str, kind: CandidateKind) -> usize {
        let at = ime
            .candidates()
            .iter()
            .position(|c| c.text == text && c.kind == kind)
            .unwrap_or_else(|| {
                panic!(
                    "missing {kind:?} {text:?}, seed={:?}: {:?}",
                    ime.snapshot().seed_text,
                    ime.candidates()
                )
            });
        if matches!(kind, CandidateKind::Word | CandidateKind::Sentence) {
            assert!(at < PAGE_SIZE, "Word/Sentence left page one: {text:?}");
        }
        at
    }

    pub(crate) fn draft(ime: &XRTabletImeEngine, seed: &str) {
        assert_eq!(ime.snapshot().seed_text, seed);
        assert!(ime.snapshot().committed_text.is_empty());
        assert!(ime.candidates().len() <= PAGE_SIZE * 2);
        assert!(
            ime.candidates()
                .iter()
                .all(|c| c.source == CandidateSource::Local)
        );
        assert_eq!(
            ime.candidates().len(),
            ime.candidates()
                .iter()
                .map(|c| &c.text)
                .collect::<HashSet<_>>()
                .len()
        );
        index(ime, seed, CandidateKind::Literal);
    }

    pub(crate) fn engine(seed: &str) -> XRTabletImeEngine {
        let mut ime = XRTabletImeEngine::new(EngineConfig {
            default_language: "zh-Hans".into(),
            ..Default::default()
        });
        ime.enable_ibus_candidate_mix();
        ime.seed(seed);
        if !seed.is_empty() {
            draft(&ime, seed);
        }
        ime
    }

    pub(crate) fn commit_from(ime: &mut XRTabletImeEngine, text: &str, kind: CandidateKind) {
        let seed = ime.snapshot().seed_text;
        draft(ime, &seed);
        ime.select_candidate(index(ime, text, kind));
        assert_eq!(ime.selected_completion_text(true), Some(text));
        assert_eq!(ime.snapshot().seed_text, seed);
        assert!(ime.snapshot().committed_text.is_empty());
        let result = ime.commit(CommitOptions { force: true });
        assert!(result.ok);
        assert_eq!(result.text.as_deref(), Some(text));
        assert_eq!(ime.snapshot().committed_text, text);
        assert!(ime.candidates().is_empty());
        let repeated = ime.commit(CommitOptions { force: true });
        assert!(!repeated.ok && repeated.text.is_none());
        assert_eq!(ime.snapshot().committed_text, text);
        assert!(ime.undo().unwrap().committed_text.is_empty());
        assert!(ime.undo().is_none());
    }

    pub(crate) fn commit(seed: &str, text: &str, kind: CandidateKind) {
        commit_from(&mut engine(seed), text, kind);
    }
}

/// Require a labelled candidate pool and a fully cleared seed after committing.
pub(super) mod labelled {
    use super::*;

    pub(crate) fn index(ime: &XRTabletImeEngine, text: &str, kind: CandidateKind) -> usize {
        let at = ime
            .candidates()
            .iter()
            .position(|c| c.text == text && c.kind == kind)
            .unwrap_or_else(|| panic!("missing {kind:?} {text:?}: {:?}", ime.candidates()));
        if matches!(kind, CandidateKind::Word | CandidateKind::Sentence) {
            assert!(at < PAGE_SIZE, "specific choice left page one: {text:?}");
        }
        at
    }

    pub(crate) fn commit_from(ime: &mut XRTabletImeEngine, text: &str, kind: CandidateKind) {
        let seed = ime.snapshot().seed_text;
        pool(ime, &seed);
        ime.select_candidate(index(ime, text, kind));
        assert_eq!(ime.snapshot().seed_text, seed);
        assert_eq!(ime.selected_completion_text(true), Some(text));
        assert!(ime.snapshot().committed_text.is_empty());
        let result = ime.commit(CommitOptions { force: true });
        assert!(result.ok);
        assert_eq!(result.text.as_deref(), Some(text));
        assert_eq!(ime.snapshot().committed_text, text);
        assert!(ime.snapshot().seed_text.is_empty() && ime.candidates().is_empty());
        let again = ime.commit(CommitOptions { force: true });
        assert!(!again.ok && again.text.is_none());
        assert_eq!(ime.snapshot().committed_text, text);
        assert!(ime.undo().unwrap().committed_text.is_empty());
        assert!(ime.undo().is_none());
    }

    pub(crate) fn commit(seed: &str, text: &str, kind: CandidateKind) {
        commit_from(&mut engine(seed), text, kind);
    }
}

/// Only words have a page-one requirement. The literal must remain selectable.
pub(super) mod word_first {
    use super::*;

    pub(crate) fn index(ime: &XRTabletImeEngine, text: &str, kind: CandidateKind) -> usize {
        let index = ime
            .candidates()
            .iter()
            .position(|candidate| candidate.text == text && candidate.kind == kind)
            .unwrap_or_else(|| {
                panic!(
                    "missing {kind:?} {text:?}, seed={:?}: {:?}",
                    ime.snapshot().seed_text,
                    ime.candidates()
                )
            });
        if kind == CandidateKind::Word {
            assert!(index < PAGE_SIZE, "word left page one: {text:?}");
        }
        index
    }

    pub(crate) fn draft(ime: &XRTabletImeEngine, seed: &str) {
        assert_eq!(ime.snapshot().seed_text, seed);
        assert!(ime.snapshot().committed_text.is_empty());
        assert!(ime.candidates().len() <= PAGE_SIZE * 2);
        assert!(
            ime.candidates()
                .iter()
                .all(|candidate| candidate.source == CandidateSource::Local)
        );
        assert_eq!(
            ime.candidates().len(),
            ime.candidates()
                .iter()
                .map(|candidate| &candidate.text)
                .collect::<HashSet<_>>()
                .len()
        );
        index(ime, seed, CandidateKind::Literal);
    }

    pub(crate) fn commit_once_and_undo(
        ime: &mut XRTabletImeEngine,
        text: &str,
        kind: CandidateKind,
    ) {
        ime.select_candidate(index(ime, text, kind));
        assert_eq!(ime.selected_completion_text(true), Some(text));
        assert!(ime.snapshot().committed_text.is_empty());
        let committed = ime.commit(CommitOptions { force: true });
        assert!(committed.ok);
        assert_eq!(committed.text.as_deref(), Some(text));
        assert_eq!(ime.snapshot().committed_text, text);
        assert!(ime.candidates().is_empty());
        let repeated = ime.commit(CommitOptions { force: true });
        assert!(!repeated.ok && repeated.text.is_none());
        assert_eq!(ime.snapshot().committed_text, text);
        assert!(ime.undo().unwrap().committed_text.is_empty());
        assert!(ime.undo().is_none());
    }
}

/// Words stay on page one. Sentences may extend onto page two.
pub(super) mod two_pages {
    use super::*;

    pub(crate) fn index(ime: &XRTabletImeEngine, text: &str, kind: CandidateKind) -> usize {
        let index = ime
            .candidates()
            .iter()
            .position(|c| c.text == text && c.kind == kind)
            .unwrap_or_else(|| panic!("missing {kind:?} {text:?}: {:?}", ime.candidates()));
        if kind == CandidateKind::Word {
            assert!(index < PAGE_SIZE);
        }
        if kind == CandidateKind::Sentence {
            assert!(index < 2 * PAGE_SIZE);
        }
        index
    }

    pub(crate) fn commit_and_undo(ime: &mut XRTabletImeEngine, text: &str, kind: CandidateKind) {
        ime.select_candidate(index(ime, text, kind));
        assert_eq!(ime.selected_completion_text(true), Some(text));
        assert!(ime.snapshot().committed_text.is_empty());
        let result = ime.commit(CommitOptions { force: true });
        assert!(result.ok);
        assert_eq!(result.text.as_deref(), Some(text));
        assert_eq!(ime.snapshot().committed_text, text);
        assert!(ime.candidates().is_empty());
        let duplicate = ime.commit(CommitOptions { force: true });
        assert!(!duplicate.ok && duplicate.text.is_none());
        assert_eq!(ime.snapshot().committed_text, text);
        assert!(ime.undo().unwrap().committed_text.is_empty());
        assert!(ime.undo().is_none());
    }
}
