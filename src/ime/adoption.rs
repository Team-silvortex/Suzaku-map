//! A chosen CJK spelling is written text, even if some of it is also a
//! dictionary reading. Only the part typed afterwards needs conversion.

use super::{Candidate, LanguagePlugin, SpellingEdit, candidates::CandidateKind};

/// Byte boundaries into the host's existing draft. Never keep another copy
/// of an adoption or a provider response. The panel owns up to 32 undo steps.
#[derive(Default)]
pub(super) struct AdoptedPrefix {
    bytes: usize,
    prior: Vec<usize>,
}

impl AdoptedPrefix {
    pub fn clear(&mut self) {
        self.bytes = 0;
        self.prior.clear();
    }

    pub fn edit(&mut self, old: &str, new: &str, edit: SpellingEdit, selected: Option<&str>) {
        if new.is_empty() {
            self.clear();
            return;
        }
        match edit {
            SpellingEdit::Adopt => {
                if self.prior.len() == 32 {
                    self.prior.remove(0);
                }
                self.prior.push(self.bytes);
                // Space following a choice can still separate two readings.
                self.bytes = selected
                    .filter(|choice| new.strip_suffix(' ') == Some(*choice))
                    .unwrap_or(new)
                    .len();
            }
            SpellingEdit::UndoAdoption => {
                self.bytes = self.prior.pop().unwrap_or_default();
            }
            SpellingEdit::Input => {
                self.prior.clear();
                if self.bytes != 0 {
                    // An edit inside the adopted span opens it from that
                    // character onwards. Never split a multi-byte scalar.
                    let same = old
                        .bytes()
                        .take(self.bytes)
                        .zip(new.bytes())
                        .take_while(|(a, b)| a == b)
                        .count();
                    self.bytes = new.floor_char_boundary(same);
                }
            }
        }
    }

    pub fn text<'a>(&self, seed: &'a str) -> &'a str {
        seed.get(..self.bytes).unwrap_or_default()
    }

    /// Decode just the new reading. The full spelling still goes through
    /// contextual word/sentence completion and the usual page/byte limits.
    pub fn direct(
        &self,
        plugin: &dyn LanguagePlugin,
        seed: &str,
        context: &str,
        confidence: f32,
    ) -> Option<Vec<Candidate>> {
        let prefix = self.text(seed);
        if prefix.is_empty() {
            return plugin.direct_candidates_with_context(seed, context, confidence);
        }
        let tail = &seed[prefix.len()..];
        if tail.trim().is_empty() {
            return Some(vec![Candidate {
                text: seed.to_owned(),
                label: seed.to_owned(),
                kind: CandidateKind::Literal,
                score: confidence,
                ..Candidate::default()
            }]);
        }
        let mut rows = plugin.direct_candidates_after_choice(prefix, tail, confidence)?;
        for row in &mut rows {
            // Classify homophones while the dictionary word is still visible.
            // The full replacement can contain an entire sentence before it.
            if row.kind == CandidateKind::Unspecified {
                row.kind = super::candidate_mix::classify(plugin.id(), tail, &row.text);
            }
            row.text.insert_str(0, prefix);
            row.label.insert_str(0, prefix);
        }
        Some(rows)
    }
}

#[cfg(test)]
mod tests {
    use crate::ime::{CommitOptions, EngineConfig, SpellingEdit, XRTabletImeEngine};

    fn engine(language: &str, mixed: bool) -> XRTabletImeEngine {
        let mut engine = XRTabletImeEngine::new(EngineConfig {
            default_language: language.into(),
            ..Default::default()
        });
        if mixed {
            engine.enable_candidate_mix();
        }
        engine
    }

    #[test]
    fn continuations_convert_the_new_reading_and_keep_the_chosen_prefix() {
        for mixed in [false, true] {
            for (language, prefix, tail, conversion) in [
                ("ja", "確認したい", "desu", "です"),
                ("ja", "あしたのかいぎ", "kanji", "漢字"),
                ("ja", "資料を AI で確認したい", "desu", "です"),
                ("ja", "ニホンゴ", " ga", "が"),
                ("zh-Hans", "开会前确认 API", "nihao", "你好"),
                ("zh-Hans", "明天开会", " de", " 的"),
            ] {
                let mut e = engine(language, mixed);
                e.edit_seed(prefix, SpellingEdit::Adopt);
                assert_eq!(e.selected_completion_text(false), Some(prefix));
                // The same draft can rebuild on a mode/provider change.
                e.configure_prediction(None);
                let mut raw = prefix.to_owned();
                for ch in tail.chars() {
                    raw.push(ch);
                    e.replace_seed(&raw);
                    assert!(e.candidates().iter().all(|c| c.text.starts_with(prefix)));
                    assert!(e.candidates().iter().any(|c| c.text == raw));
                }
                let expected = format!("{prefix}{conversion}");
                assert_eq!(e.snapshot().draft_text, expected);
                // Backspace reopens the reading without re-converting the prefix.
                while raw.len() > prefix.len() {
                    raw.pop();
                    e.replace_seed(&raw);
                }
                assert_eq!(e.snapshot().draft_text, prefix);
                assert_eq!(
                    e.commit(CommitOptions { force: true }).text.unwrap(),
                    prefix
                );
            }
        }
    }

    #[test]
    fn japanese_suffix_grammar_sees_the_choice_without_converting_it_again() {
        for mixed in [false, true] {
            let mut e = engine("ja", mixed);
            for (word, reading, expected) in [
                ("完了", "shita", "完了した"),
                ("完了", "shitara", "完了したら"),
                ("完了", "shitara。", "完了したら。"),
                ("日本語", "wo benkyoushitai", "日本語を勉強したい"),
            ] {
                e.edit_seed(word, SpellingEdit::Adopt);
                let raw = format!("{word}{reading}");
                assert_eq!(e.seed(&raw).draft_text, expected);
                assert!(e.candidates().iter().any(|row| row.text == raw));
                e.clear_session_context();
            }
            assert_eq!(e.seed("shita").draft_text, "下");
        }
    }

    #[test]
    fn a_new_homophone_keeps_its_word_slot_after_a_mixed_script_choice() {
        use crate::ime::candidate_mix::CandidateKind;
        let mut e = engine("ja", true);
        e.edit_seed("同じ", SpellingEdit::Adopt);
        e.replace_seed("同じkanji");
        assert_eq!(e.snapshot().draft_text, "同じ漢字");
        for text in ["同じ漢字", "同じ感じ"] {
            assert!(
                e.candidates()
                    .iter()
                    .take(6)
                    .any(|row| row.text == text && row.kind == CandidateKind::Word)
            );
        }
    }

    #[test]
    fn nested_offline_undo_recovers_the_right_boundary_without_saved_predictions() {
        for mixed in [false, true] {
            let mut e = engine("ja", mixed);
            e.seed("ashitanokaigi");
            e.edit_seed("あしたのかいぎ", SpellingEdit::Adopt);
            e.edit_seed("あしたのかいぎについて", SpellingEdit::Adopt);
            e.edit_seed("あしたのかいぎ", SpellingEdit::UndoAdoption);
            assert_eq!(e.snapshot().draft_text, "あしたのかいぎ");
            e.edit_seed("ashitanokaigi", SpellingEdit::UndoAdoption);
            assert_eq!(e.snapshot().draft_text, "明日の会議");
            e.edit_seed("あしたのかいぎ", SpellingEdit::Adopt);
            e.replace_seed("あしたのかいぎkanji");
            e.edit_seed("あしたのかいぎ感じ", SpellingEdit::Adopt);
            e.edit_seed("あしたのかいぎkanji", SpellingEdit::UndoAdoption);
            assert_eq!(e.snapshot().draft_text, "あしたのかいぎ漢字");
        }
    }

    #[test]
    fn ordinary_readings_convert_again_after_field_and_language_boundaries() {
        for mixed in [false, true] {
            for boundary in ["commit", "empty", "language", "field", "replace"] {
                let mut e = engine("ja", mixed);
                let kana = "あしたのかいぎ";
                e.edit_seed(kana, SpellingEdit::Adopt);
                assert_eq!(e.snapshot().draft_text, kana);
                match boundary {
                    "commit" => assert!(e.commit(CommitOptions { force: true }).ok),
                    "empty" => e.replace_seed(""),
                    "language" => {
                        e.set_language("en");
                        e.set_language("ja");
                    }
                    "field" => e.clear_session_context(),
                    // Two distinct kana can share leading UTF-8 bytes.
                    "replace" => e.replace_seed("いま"),
                    _ => unreachable!(),
                }
                assert_eq!(e.seed(kana).draft_text, "明日の会議", "{boundary}");
            }
        }
    }

    #[test]
    fn written_chinese_context_keeps_authored_phrases_across_the_local_limit() {
        for lead in ["你".repeat(252), "你".repeat(260)] {
            for space in ["", " "] {
                let mut e = engine("zh-Hans", true);
                let word = format!("{lead}你好");
                let draft = format!("{word}{space}");
                e.replace_seed(&format!("{lead}ni hao"));
                e.edit_seed(&word, SpellingEdit::Adopt);
                if !space.is_empty() {
                    e.replace_seed(&draft);
                }
                for _ in 0..2 {
                    assert_eq!(e.snapshot().draft_text, draft);
                    assert!(e.candidates().iter().take(6).any(|row| {
                        row.text.strip_prefix(&draft) == Some("，很高兴认识你。")
                    }));
                    e.replace_seed(&format!("{draft}."));
                    assert_eq!(e.candidates().len(), 1);
                    e.replace_seed(&draft);
                }
            }
        }
    }

    #[test]
    fn long_adopted_writing_still_allows_bounded_offline_tail_conversion() {
        for (language, reading, expected) in [("ja", "kanji", "漢字"), ("zh-Hans", "nihao", "你好")]
        {
            let mut e = engine(language, true);
            let prefix = "原文".repeat(135) + " AI";
            e.edit_seed(&prefix, SpellingEdit::Adopt);
            let raw = format!("{prefix}{reading}");
            e.replace_seed(&raw);
            assert_eq!(e.snapshot().draft_text, format!("{prefix}{expected}"));
            assert!(e.candidates().iter().any(|row| row.text == raw));
            assert!(
                e.candidates()
                    .iter()
                    .all(|row| row.text.starts_with(&prefix))
            );
        }
    }
}
