//! Fixed authored borrowing/finding/small-request fallback, independent of model and personal history.
//! Expectations are written before data; every prior index position is protected.
use super::checks::{commit_once, draft, engine, index};
use super::ranking::{hash_pairs, word_positions};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use suzaku_map::{
    ime::PredictionStatus,
    ime::candidate_mix::CandidateKind,
    languages::llm::{
        LlmCompletion, LlmCompletionProvider, LlmCompletionRequest, LlmProviderError,
    },
    lexicon::builtin,
};

const REQUESTS: &[(&str, [(&str, &str); 2])] = &[
    (
        "could i borrow your",
        [
            ("charger", "could i borrow your charger until tonight?"),
            ("notebook", "could i borrow your notebook for a moment?"),
        ],
    ),
    (
        "could you help me find my",
        [
            ("keys", "could you help me find my keys?"),
            ("wallet", "could you help me find my wallet?"),
        ],
    ),
    (
        "i think i left it",
        [
            ("here", "i think i left it here earlier."),
            ("outside", "i think i left it outside by the door."),
        ],
    ),
    (
        "please bring it",
        [
            ("back", "please bring it back when you're done."),
            ("inside", "please bring it inside for me."),
        ],
    ),
    (
        "please put this on the",
        [
            ("table", "please put this on the table for now."),
            ("shelf", "please put this on the shelf after you're done."),
        ],
    ),
    (
        "do you need it",
        [
            ("now", "do you need it now, or can i keep it for a moment?"),
            ("later", "do you need it later today?"),
        ],
    ),
    (
        "are you using this",
        [
            ("chair", "are you using this chair?"),
            ("charger", "are you using this charger right now?"),
        ],
    ),
    (
        "i can return it",
        [
            ("today", "i can return it today after work."),
            ("tomorrow", "i can return it tomorrow morning."),
        ],
    ),
];

#[test]
fn requests_word_and_sentence_branches_are_on_page_one_at_full_and_partial_contexts() {
    for (context, branches) in REQUESTS {
        for (next, sentence) in branches {
            for seed in [format!("{context} "), format!("{context} {}", &next[..2])] {
                let ime = engine(&seed);
                draft(&ime, &seed);
                assert_eq!(ime.prediction_status(), PredictionStatus::Disabled);
                index(&ime, &format!("{context} {next}"), CandidateKind::Word);
                index(&ime, sentence, CandidateKind::Sentence);
            }
        }
    }
}

#[test]
fn every_requests_branch_sentence_and_exact_raw_draft_commits_and_undoes_once() {
    for (context, branches) in REQUESTS {
        for (next, sentence) in branches {
            let seed = format!("{context} {}", &next[..2]);
            commit_once(
                &mut engine(&seed),
                &format!("{context} {next}"),
                CandidateKind::Word,
            );
            commit_once(&mut engine(&seed), sentence, CandidateKind::Sentence);
            let mut raw = engine(&seed);
            // Exact existing short words (e.g. to/no) must retain their Word
            // label; raw text preservation does not require relabelling them.
            let kind = raw.candidates()[0].kind;
            commit_once(&mut raw, &seed, kind);
        }
    }
    let seed = "i can return it toda";
    commit_once(&mut engine(seed), seed, CandidateKind::Literal);
}

#[test]
fn requests_preserves_case_apostrophes_and_horizontal_spacing() {
    for (seed, word, sentence) in [
        (
            "Could i borrow your CH",
            "Could i borrow your CHARGER",
            "Could i borrow your CHARGER until tonight?",
        ),
        (
            "I can return it to",
            "I can return it today",
            "I can return it today after work.",
        ),
        (
            "please bring it back when you’re d",
            "please bring it back when you’re done",
            "please bring it back when you’re done.",
        ),
    ] {
        let ime = engine(seed);
        draft(&ime, seed);
        index(&ime, word, CandidateKind::Word);
        commit_once(&mut engine(seed), sentence, CandidateKind::Sentence);
    }
    for padding in [" ", "  ", "\t", "\u{a0}", "\u{3000}", "\u{202f}"] {
        let seed = format!("{padding}could{padding}i{padding}borrow{padding}your{padding}no");
        let word = format!("{padding}could{padding}i{padding}borrow{padding}your{padding}notebook");
        let sentence = format!("{word} for a moment?");
        draft(&engine(&seed), &seed);
        index(&engine(&seed), &word, CandidateKind::Word);
        commit_once(&mut engine(&seed), &sentence, CandidateKind::Sentence);
    }
}

#[test]
fn requests_cumulative_spaces_and_adopted_words_preserve_long_drafts_without_implicit_commit() {
    let mut raw = String::new();
    let mut ime = engine("");
    for fragment in ["i", " ", "can", " ", "return", " ", "it", " ", "toda"] {
        raw.push_str(fragment);
        // Complete host draft, not append_seed's trimmed word-fragment API.
        ime.seed(&raw);
        draft(&ime, &raw);
    }
    index(&ime, "i can return it today", CandidateKind::Word);
    index(
        &ime,
        "i can return it today after work.",
        CandidateKind::Sentence,
    );
    for prefix in ["Earlier note. ".repeat(40), "前文😀。  ".repeat(100)] {
        for separator in ["—", "，", "。", "！", "？", "；", "：", "、"] {
            let seed = format!("{prefix}{separator}i can return it toda");
            let word = format!("{prefix}{separator}i can return it today");
            let mut ime = engine(&seed);
            assert!(seed.chars().count() > 256);
            draft(&ime, &seed);
            ime.select_candidate(index(&ime, &word, CandidateKind::Word));
            assert_eq!(ime.selected_completion_text(true), Some(word.as_str()));
            // Host-like adoption/reseed; physical adoption and Backspace are
            // validated separately in the private GTK vocabulary gate.
            for tail in ["  ", "  af", "  after"] {
                let continued = format!("{word}{tail}");
                ime.seed(&continued);
                draft(&ime, &continued);
                index(
                    &ime,
                    &format!("{word}  after work."),
                    CandidateKind::Sentence,
                );
            }
            commit_once(
                &mut ime,
                &format!("{word}  after work."),
                CandidateKind::Sentence,
            );
            commit_once(&mut engine(&seed), &seed, CandidateKind::Literal);
        }
    }
}

#[test]
fn requests_keeps_old_short_context_choices_on_page_one() {
    for (seed, words, sentences) in [
        (
            "have you seen my ",
            ["have you seen my keys", "have you seen my phone"],
            ["have you seen my keys?", "have you seen my phone?"],
        ),
        (
            "could you pass me the ",
            ["could you pass me the salt", "could you pass me the pepper"],
            [
                "could you pass me the salt?",
                "could you pass me the pepper?",
            ],
        ),
        (
            "can i borrow your ",
            ["can i borrow your charger", "can i borrow your umbrella"],
            ["can i borrow your charger?", "can i borrow your umbrella?"],
        ),
    ] {
        let ime = engine(seed);
        draft(&ime, seed);
        for word in words {
            index(&ime, word, CandidateKind::Word);
        }
        for sentence in sentences {
            index(&ime, sentence, CandidateKind::Sentence);
        }
    }
    index(
        &engine("i'll give it back "),
        "i'll give it back tomorrow.",
        CandidateKind::Sentence,
    );
}

#[test]
fn requests_does_not_invent_sentences_across_lines_or_protected_tokens() {
    for separator in [
        "\n", "\r", "\u{b}", "\u{c}", "\u{85}", "\u{2028}", "\u{2029}",
    ] {
        let seed = format!("i can return{separator}it toda");
        let forbidden = format!("i can return{separator}it today after work.");
        let mut ime = engine(&seed);
        draft(&ime, &seed);
        assert!(
            !ime.candidates()
                .iter()
                .any(|c| c.text == forbidden && c.kind == CandidateKind::Sentence)
        );
        commit_once(&mut ime, &seed, CandidateKind::Literal);
    }
    for prefix in ["https://('", "file_name_('", "unknownprefix"] {
        let seed = format!("{prefix}i can return it toda");
        let forbidden = format!("{prefix}i can return it today after work.");
        let ime = engine(&seed);
        draft(&ime, &seed);
        assert!(
            !ime.candidates()
                .iter()
                .any(|c| c.text == forbidden && c.kind == CandidateKind::Sentence)
        );
        commit_once(&mut engine(&seed), &seed, CandidateKind::Literal);
    }
}

struct MissingProvider(Option<LlmProviderError>);
impl LlmCompletionProvider for MissingProvider {
    fn provider_id(&self) -> &str {
        "requests-synthetic-unavailable"
    }
    fn generate(&self, _: &LlmCompletionRequest) -> Vec<LlmCompletion> {
        Vec::new()
    }
    fn generate_checked(
        &self,
        _: &LlmCompletionRequest,
    ) -> Result<Vec<LlmCompletion>, LlmProviderError> {
        self.0.clone().map_or_else(|| Ok(Vec::new()), Err)
    }
}
#[test]
fn requests_local_candidates_survive_missing_failed_timed_out_and_empty_models() {
    for error in [
        Some(LlmProviderError::NoLocalModel),
        Some(LlmProviderError::Unavailable),
        Some(LlmProviderError::Timeout),
        Some(LlmProviderError::HttpStatus(503)),
        None,
    ] {
        for (context, branches) in REQUESTS {
            let (next, sentence) = branches[0];
            let seed = format!("{context} {}", &next[..2]);
            let mut ime = engine(&seed);
            ime.configure_prediction(Some(Arc::new(MissingProvider(error.clone()))));
            ime.seed(&seed);
            draft(&ime, &seed);
            index(&ime, &format!("{context} {next}"), CandidateKind::Word);
            index(&ime, sentence, CandidateKind::Sentence);
            let local = ime.candidates().to_vec();
            let deadline = Instant::now() + Duration::from_secs(2);
            while ime.prediction_pending() && Instant::now() < deadline {
                ime.poll_prediction();
                std::thread::sleep(Duration::from_millis(2));
            }
            assert_eq!(ime.prediction_status(), PredictionStatus::Unavailable);
            assert_eq!(
                ime.prediction_error(),
                Some(&error.clone().unwrap_or(LlmProviderError::NoCandidates))
            );
            assert_eq!(ime.candidates(), local);
            commit_once(&mut ime, sentence, CandidateKind::Sentence);
        }
    }
}

#[test]
fn requests_preserves_every_old_layer_context_sentence_and_index_rank() {
    let en = builtin("en").unwrap();
    let previous = &en.word_layers()[..27];
    assert_eq!(
        hash_pairs(previous.iter().map(|l| (l.id.as_str(), l.words.as_slice()))),
        0xbc57e06192647ce8
    );
    assert_eq!(hash_pairs(en.next_words().take(669)), 0x3428d48880d1fe9a);
    assert_eq!(
        hash_pairs(en.sentences().take(1302).map(|s| (s, &[][..]))),
        0x7127de37ce90f595
    );
    let before = word_positions(previous);
    assert_eq!(before.len(), 6139);
    let after = word_positions(en.word_layers());
    assert_eq!(
        before,
        word_positions(&en.word_layers()[..28]),
        "requests' own append must reuse old forms without changing any index rank"
    );
    for (word, rank) in &before {
        assert_eq!(
            after.get(word),
            Some(rank),
            "old index rank changed: {word}"
        );
    }
    assert_eq!(after.len(), 6216);
}
#[test]
fn requests_adds_eight_fixed_contexts_and_sixteen_sentences_without_index_growth() {
    let en = builtin("en").unwrap();
    let layer = en
        .word_layers()
        .get(27)
        .expect("missing authored daily_requests layer");
    assert_eq!(layer.id, "daily_requests");
    assert!(layer.words.is_empty());
    assert_eq!(layer.next_words.len(), 8);
    assert_eq!(layer.sentences.len(), 16);
    for ((context, words), (expected, branches)) in layer.next_words.iter().zip(REQUESTS) {
        assert_eq!(context, expected);
        assert_eq!(
            words.iter().map(String::as_str).collect::<Vec<_>>(),
            branches.map(|(word, _)| word)
        );
    }
    assert_eq!(
        layer
            .sentences
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        REQUESTS
            .iter()
            .flat_map(|(_, branches)| branches.iter().map(|(_, s)| *s))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        word_positions(&en.word_layers()[..27]),
        word_positions(&en.word_layers()[..28])
    );
}
