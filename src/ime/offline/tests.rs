use super::*;
use crate::ime::PredictionStatus;
use BuiltinLanguage::{ChineseSimplified, English, Japanese};

fn choose(input: &mut OfflineSession, expected: &str) {
    let slot = input
        .page()
        .candidates
        .iter()
        .position(|row| row.text == expected)
        .unwrap_or_else(|| panic!("missing {expected} in {:?}", input.page()));
    assert!(input.select(slot));
    assert_eq!(input.explicit_selection(), Some(expected));
    assert_eq!(
        input.commit(CommitOptions { force: true }).as_deref(),
        Some(expected)
    );
    assert_eq!(input.engine.preference_count(), 0);
    assert_eq!(input.engine.prediction_status(), PredictionStatus::Disabled);
    assert_eq!(input.commit(CommitOptions { force: true }), None);
}

#[test]
fn interleaved_editors_and_warmup_share_no_mutable_state() {
    let mut a = OfflineSession::new(ChineseSimplified, CorrectionMode::Disabled);
    let mut b = OfflineSession::new(English, CorrectionMode::EnglishQwerty);
    a.replace("ni");
    assert!(a.page_candidates(1));
    assert_eq!(a.page().selected, None);
    assert!(!a.select(usize::MAX));
    assert!(a.select(0));
    let saved = a.page().candidates.to_vec();
    b.replace("hlelo");
    choose(&mut b, "hello");
    b.replace("w");
    for language in BuiltinLanguage::ALL {
        assert!(warm_language(language));
    }
    assert_eq!(a.page().candidates, saved);
    assert_eq!((a.page().index, a.page().selected), (1, Some(0)));
    assert_eq!(a.explicit_selection(), Some("你们"));
    assert_eq!(a.spelling(), "ni");
    a.clear();
    assert_eq!(a.page().page_count, 0);
    assert_eq!(b.page().text(1), Some("world"));
    choose(&mut b, "world");
}

#[test]
fn offline_words_sentences_and_continuations_never_enable_learning_or_models() {
    let mut input = OfflineSession::new(English, CorrectionMode::EnglishQwerty);
    for (language, spelling, word, sentence) in [
        (English, "hel", "hello", "hello, how are you?"),
        (ChineseSimplified, "nihao", "你好", "你好，很高兴认识你。"),
        (
            Japanese,
            "sumimasen",
            "すみません",
            "すみません、もう一度お願いします。",
        ),
    ] {
        input.set_language(language);
        for expected in [word, sentence] {
            input.clear();
            for end in 1..=spelling.len() {
                input.replace(&spelling[..end]);
                assert_eq!(input.engine.prediction_status(), PredictionStatus::Disabled);
            }
            choose(&mut input, expected);
        }
    }
    for (language, seed, chosen, next, continuation) in [
        (English, "hel", "hello", "w", "world"),
        (English, "hlelo", "hello", "w", "world"),
        (English, "please sen", "please send", "m", "me"),
        (
            ChineseSimplified,
            "qingwen",
            "请问",
            "xianzai",
            "现在方便吗？",
        ),
        (Japanese, "nihongo", "日本語", "wo", "を勉強しています。"),
    ] {
        input.clear();
        input.set_language(language);
        input.replace(seed);
        choose(&mut input, chosen);
        input.replace(next);
        choose(&mut input, continuation);
    }
}

#[test]
fn qwerty_correction_requires_an_explicit_layout_and_choice() {
    for mode in [CorrectionMode::Disabled, CorrectionMode::EnglishQwerty] {
        let mut session = OfflineSession::new(English, mode);
        session.replace("hlelo");
        assert_eq!(session.page().text(0), Some("hlelo"));
        assert_eq!(
            session.page().text(1),
            (mode == CorrectionMode::EnglishQwerty).then_some("hello")
        );
        assert_eq!(session.explicit_selection(), None);
        assert_eq!(
            session.commit(CommitOptions::default()).as_deref(),
            Some("hlelo")
        );
    }
}

#[test]
fn touch_corrections_preserve_valid_readings_ambiguities_and_other_layouts() {
    let mut touch = OfflineSession::for_touch_keyboard(ChineseSimplified);
    for mode in [CorrectionMode::Disabled, CorrectionMode::EnglishQwerty] {
        let mut normal = OfflineSession::new(ChineseSimplified, mode);
        normal.replace("nihoa");
        assert_eq!(normal.page().candidates.len(), 1);
        assert_eq!(normal.page().text(0), Some("nihoa"));
        for seed in [
            "jiegou", "jieguo", "shouhou", "shouhuo", // swapped but already words
            "niha", "wyzg", "xi'an", "teal", "sihjian", "fayni", "Nihoa", "ni hoa", "ni'hoa",
            "ni3hoa", "nihoa.", "好nihoa", "nihoa ",
        ] {
            normal.clear();
            touch.clear();
            normal.replace(seed);
            touch.replace(seed);
            assert_eq!(touch.candidates(), normal.candidates(), "{seed}");
        }
    }
    touch.clear();
    touch.replace("wuyuzegnag");
    assert_eq!(touch.page().text(1), Some("无欲则刚"));
    assert_eq!(touch.candidates()[1].kind, CandidateKind::Sentence);
    touch.replace("nihoa");
    assert_eq!(touch.page().text(1), Some("你好"));
    assert!(touch.set_language(Japanese));
    assert!(!touch.candidates().iter().any(|row| row.text == "你好"));
    assert!(touch.set_language(English));
    assert!(!touch.candidates().iter().any(|row| row.text == "你好"));
    touch.replace("hlelo");
    choose(&mut touch, "hello");
}

#[test]
fn only_adjacent_non_whitespace_edits_keep_slots() {
    assert!(adjacent_spellings("hel", "hell"));
    assert!(adjacent_spellings("界🍵", "界"));
    assert!(!adjacent_spellings("hel", "hello"));
    assert!(!adjacent_spellings("hello", "hello "));
    assert!(!adjacent_spellings("hel", "her"));
}
