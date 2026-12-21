//! The standalone panel keeps the first three sentence cards anchored. The
//! fourth follows an off-screen selection. Native hosts own their own pages.

use crate::ime::{Candidate, XRTabletImeEngine};

const CARD_LIMIT: usize = 4;

fn visible_cards(engine: &XRTabletImeEngine) -> impl ExactSizeIterator<Item = (usize, &Candidate)> {
    let candidates = engine.candidates();
    let count = if engine.marked_text().trim().is_empty() {
        0
    } else {
        candidates.len().min(CARD_LIMIT)
    };
    let selected = engine.selected_index();
    (0..count).map(move |slot| {
        let index = if slot + 1 == count && (count..candidates.len()).contains(&selected) {
            selected
        } else {
            slot
        };
        (index, &candidates[index])
    })
}

#[derive(PartialEq, Eq)]
struct SentenceCard {
    source_index: usize,
    caption: String,
    preview: Option<String>,
    text: String,
}

impl SentenceCard {
    fn display(&self) -> &str {
        self.preview.as_deref().unwrap_or(&self.caption)
    }
}

/// The exact draft and choices behind a set of visible cards. Ranking scores
/// and highlight changes alone do not change what a gesture would adopt.
#[derive(PartialEq, Eq)]
pub struct LocalSentenceFrame {
    display_seed: String,
    source_seed: String,
    language: String,
    cards: Vec<SentenceCard>,
}

impl LocalSentenceFrame {
    pub fn capture(display_seed: &str, engine: &XRTabletImeEngine) -> Self {
        Self {
            display_seed: display_seed.to_owned(),
            source_seed: engine.marked_text().to_owned(),
            language: engine.active_language().to_owned(),
            cards: visible_cards(engine)
                .map(|(source_index, candidate)| SentenceCard {
                    source_index,
                    caption: candidate.label.clone(),
                    preview: super::labels::local_preview(
                        engine.active_language(),
                        display_seed,
                        &candidate.text,
                        &candidate.label,
                    ),
                    text: candidate.text.clone(),
                })
                .collect(),
        }
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn cards(&self) -> impl ExactSizeIterator<Item = (usize, &str)> {
        self.cards
            .iter()
            .map(|card| (card.source_index, card.display()))
    }

    pub fn same_context(&self, other: &Self) -> bool {
        self.display_seed == other.display_seed
            && self.source_seed == other.source_seed
            && self.language == other.language
    }

    /// Check the rendered mapping and the live engine by reference. A plugin
    /// may replace a payload while keeping both its source index and caption.
    pub fn matches(
        &self,
        display_seed: &str,
        engine: &XRTabletImeEngine,
        indices: &[usize],
        captions: &[String],
    ) -> bool {
        let live = visible_cards(engine);
        self.display_seed == display_seed
            && self.source_seed == engine.marked_text()
            && self.language == engine.active_language()
            && self.cards.len() == live.len()
            && self.cards.len() == indices.len()
            && self.cards.len() == captions.len()
            && self
                .cards
                .iter()
                .zip(live)
                .enumerate()
                .all(|(slot, (card, (index, candidate)))| {
                    card.source_index == indices[slot]
                        && card.source_index == index
                        && card.display() == captions[slot]
                        && card.caption == candidate.label
                        && card.text == candidate.text
                })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ime::LanguagePlugin;

    struct FixedChoice(&'static str, Candidate);

    impl LanguagePlugin for FixedChoice {
        fn id(&self) -> &str {
            self.0
        }

        fn expand_token(&self, token: &str, _: bool) -> Vec<String> {
            vec![token.to_owned()]
        }

        fn build_candidates(&self, _: &[String], _: &str, _: f32) -> Vec<Candidate> {
            vec![self.1.clone()]
        }
    }

    #[test]
    fn identical_captions_cannot_hide_a_new_draft_language_or_payload() {
        let mut engine = XRTabletImeEngine::new(Default::default());
        let mut choice = Candidate {
            label: "Shared caption".into(),
            text: "First payload".into(),
            score: 80.0,
            ..Default::default()
        };
        engine.register_language_plugin(FixedChoice("first", choice.clone()));
        engine.set_language("first");
        engine.replace_seed("source");
        let frame = LocalSentenceFrame::capture("Displayed", &engine);
        let labels = [choice.label.clone()];
        let matches =
            |engine: &XRTabletImeEngine| frame.matches("Displayed", engine, &[0], &labels);
        assert!(matches(&engine));
        assert!(!frame.matches("displayed", &engine, &[0], &labels));
        assert!(!frame.matches("Displayed", &engine, &[1], &labels));
        assert!(!frame.matches("Displayed", &engine, &[], &labels));
        assert!(!frame.matches("Displayed", &engine, &[0], &["Other".into()]));
        assert!(!frame.matches("Displayed", &engine, &[0], &[]));

        choice.score += 1.0;
        engine.register_language_plugin(FixedChoice("first", choice.clone()));
        engine.set_language("first");
        assert_eq!(engine.candidates()[0].score, choice.score);
        assert!(matches(&engine));
        assert!(frame == LocalSentenceFrame::capture("Displayed", &engine));

        engine.replace_seed("another");
        assert!(!matches(&engine));
        engine.replace_seed("source");
        engine.register_language_plugin(FixedChoice("second", choice.clone()));
        engine.set_language("second");
        assert!(!matches(&engine));
        engine.set_language("first");
        assert!(matches(&engine));

        choice.text = "Second payload".into();
        engine.register_language_plugin(FixedChoice("first", choice));
        engine.set_language("first");
        assert_eq!(engine.candidates()[0].label, labels[0]);
        assert!(!matches(&engine));
    }

    #[test]
    fn long_local_preview_keeps_the_exact_card_mapping_and_last_word() {
        let mut engine = XRTabletImeEngine::new(Default::default());
        let seed = "The figures in both columns still need to be checked before we sen";
        engine.replace_seed(seed);
        let frame = LocalSentenceFrame::capture(seed, &engine);
        let (indices, labels): (Vec<_>, Vec<_>) = frame
            .cards()
            .map(|(index, label)| (index, label.to_owned()))
            .unzip();
        assert_eq!(labels[0], seed);
        assert!(labels.iter().any(|label| label == "…send"), "{labels:?}");
        assert!(frame.matches(seed, &engine, &indices, &labels));
        engine.replace_seed(&seed.replace("both", "these"));
        assert!(!frame.matches(seed, &engine, &indices, &labels));
    }

    #[test]
    fn only_a_change_of_visible_sources_invalidates_highlight_navigation() {
        let mut engine = XRTabletImeEngine::new(Default::default());
        engine.replace_seed("hel");
        let frame = LocalSentenceFrame::capture("hel", &engine);
        let (indices, labels): (Vec<_>, Vec<_>) = frame
            .cards()
            .map(|(index, label)| (index, label.to_owned()))
            .unzip();
        assert_eq!(indices, [0, 1, 2, 3]);
        engine.select_candidate_in_place(3);
        assert!(frame.matches("hel", &engine, &indices, &labels));
        engine.select_candidate_in_place(4);
        assert!(!frame.matches("hel", &engine, &indices, &labels));
        let next = LocalSentenceFrame::capture("hel", &engine);
        assert!(frame.same_context(&next));
        assert!(next.cards().map(|(index, _)| index).eq([0, 1, 2, 4]));
    }
}
