//! IBus ranking and presentation. Scores are bounded ranking weights, not probabilities.
//! Decoration is display-only: a commit always uses Candidate::text.
use super::Candidate;
use crate::languages::{
    BuiltinLanguage, chinese, english, japanese,
    llm::{
        LlmCompletion, MAX_PREDICTION_SEED_CHARS, completion_fits_budget, normalize_completion_text,
    },
};
use crate::prediction::{PredictionCandidate, PredictionKind};
use std::collections::HashSet;

pub const PAGE_SIZE: usize = 6;
pub const PREVIEW_CHARS: usize = 42;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CandidateKind {
    #[default]
    Unspecified,
    Literal,
    Word,
    Sentence,
}
impl CandidateKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Unspecified => "unknown",
            Self::Literal => "literal",
            Self::Word => "word",
            Self::Sentence => "sentence",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "unknown" => Some(Self::Unspecified),
            "literal" => Some(Self::Literal),
            "word" => Some(Self::Word),
            "sentence" => Some(Self::Sentence),
            _ => None,
        }
    }
}

impl From<PredictionKind> for CandidateKind {
    fn from(kind: PredictionKind) -> Self {
        match kind {
            PredictionKind::Word => Self::Word,
            PredictionKind::Sentence => Self::Sentence,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CandidateSource {
    #[default]
    Local,
    Model,
}
impl CandidateSource {
    pub fn id(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Model => "model",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "local" => Some(Self::Local),
            "model" => Some(Self::Model),
            _ => None,
        }
    }
}

/// Legacy providers without typed output use conservative language-specific classification.
pub fn classify(language: &str, seed: &str, text: &str) -> CandidateKind {
    if text == seed {
        return if language == "en"
            && english::english_word_prefix(seed).is_some_and(english::is_known_english_word)
        {
            CandidateKind::Word
        } else {
            CandidateKind::Literal
        };
    }
    match BuiltinLanguage::resolve(language) {
        Some(BuiltinLanguage::English) => {
            let left = english::english_word_prefix(seed)
                .map_or(seed, |prefix| &seed[..seed.len() - prefix.len()]);
            let single_word = |tail: &str| {
                !tail.is_empty()
                    && tail
                        .chars()
                        .all(|c| c.is_ascii_alphabetic() || matches!(c, '\'' | '’'))
            };
            if text.strip_prefix(left).is_some_and(single_word)
                || english::known_word_continuation(seed, text).is_some_and(single_word)
            {
                CandidateKind::Word
            } else {
                CandidateKind::Sentence
            }
        }
        Some(BuiltinLanguage::ChineseSimplified) => {
            if chinese::is_dictionary_word(text) {
                CandidateKind::Word
            } else {
                CandidateKind::Sentence
            }
        }
        Some(BuiltinLanguage::Japanese) => {
            if japanese::is_dictionary_word(text) {
                CandidateKind::Word
            } else if text.chars().any(|ch| ch.is_ascii_alphabetic())
                || text.chars().all(|ch| matches!(ch, '\u{3040}'..='\u{30ff}'))
            {
                // An unfinished phonetic reading is not a sentence. Leave it untyped
                // until the dictionary or a typed model result identifies its role.
                CandidateKind::Unspecified
            } else {
                CandidateKind::Sentence
            }
        }
        None => CandidateKind::Word,
    }
}

fn candidate(text: String, kind: CandidateKind, weight: f32) -> Candidate {
    Candidate {
        label: text.clone(),
        text,
        score: weight,
        kind,
        source: CandidateSource::Local,
    }
}

pub fn offline(
    language: &str,
    seed: &str,
    context: &str,
    base: Vec<Candidate>,
    limit: usize,
) -> Vec<Candidate> {
    if seed.chars().count() > MAX_PREDICTION_SEED_CHARS {
        return vec![candidate(seed.into(), CandidateKind::Literal, 100.0)];
    }
    let is_cjk = matches!(
        BuiltinLanguage::resolve(language),
        Some(BuiltinLanguage::ChineseSimplified | BuiltinLanguage::Japanese)
    );
    let mut pool: Vec<_> = base
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            let kind = if item.kind == CandidateKind::Unspecified {
                classify(language, seed, &item.text)
            } else {
                item.kind
            };
            let weight = if index == 0 {
                100.0
            } else if kind == CandidateKind::Literal {
                55.0
            } else if is_cjk && kind == CandidateKind::Sentence {
                // Alternative Pinyin paths or Japanese script variants are
                // conversions, not authored continuations. Keep them below
                // explicit local/model sentences without displacing the primary
                // conversion or known-word choices.
                74.0 - index as f32 * 0.5
            } else {
                94.0 - index as f32 * 2.0
            };
            candidate(item.text, kind, weight)
        })
        .collect();
    let additions = match BuiltinLanguage::resolve(language) {
        Some(BuiltinLanguage::English) => english::mixed_candidates(seed, context),
        Some(BuiltinLanguage::ChineseSimplified) => chinese::mixed_candidates(seed),
        Some(BuiltinLanguage::Japanese) => japanese::mixed_candidates(seed),
        None => Vec::new(),
    };
    for (index, (text, kind)) in additions.into_iter().enumerate() {
        if text != seed && !pool.iter().any(|c| c.text == text) {
            let weight = if kind == CandidateKind::Word {
                91.0
            } else {
                79.0
            } - index as f32 * 0.5;
            pool.push(candidate(text, kind, weight));
        }
    }
    // Preserve literal input as an explicit choice, even when a converter has many alternatives.
    if !pool.iter().any(|c| c.text == seed) {
        pool.push(candidate(seed.into(), CandidateKind::Literal, 55.0));
    }
    let pinned = pinned_count(language, &pool);
    let mut output = balance_for_seed(language, seed, pool, pinned, limit);
    let fill_limit = limit.clamp(1, super::companion::MAX_CANDIDATES);
    if BuiltinLanguage::resolve(language) == Some(BuiltinLanguage::Japanese)
        && output.len() < fill_limit
    {
        // Preserve the entire existing list and its sentence weights. Broader
        // Japanese readings may have later builtin/pack words, but they should
        // only fill unused slots, not displace earlier conversions or sentences.
        let spare_start = output.len();
        let mut weight = output.iter().map(|c| c.score).fold(55.0, f32::min);
        for (text, kind) in japanese::word_completion_backfill(seed) {
            if kind == CandidateKind::Word && !output.iter().any(|c| c.text == text) {
                weight -= 0.5;
                output.push(candidate(text, kind, weight));
                if output.len() == fill_limit {
                    break;
                }
            }
        }
        // Only the final slot created by this spare-fill pass can yield to
        // its unique, nearly complete parent Word at the default two-page
        // capacity only. Explicit smaller/larger limits retain their policy;
        // all earlier rows, quotas and weights are unchanged.
        if limit == PAGE_SIZE * 2
            && output.len() == fill_limit
            && let Some(last) = output.len().checked_sub(1)
            && last >= spare_start
            && last >= PAGE_SIZE
            && output[last].kind == CandidateKind::Word
            && output[last].source == CandidateSource::Local
            && let Some(parent) = japanese::short_word_backfill(seed, &output[last].text)
            && !output.iter().any(|candidate| candidate.text == parent)
        {
            output[last].text = parent.into();
            output[last].label = parent.into();
        }
    }
    native_payload_budget(seed, output, limit)
}

fn pinned_count(language: &str, pool: &[Candidate]) -> usize {
    if language == "en" && pool.get(1).is_some_and(|c| c.kind == CandidateKind::Word) {
        2
    } else {
        pool.len().min(1)
    }
}

/// Reattach the exact frozen prefix after bounded local candidate generation.
/// Large full-text payloads also need a smaller list: the native mirror sends
/// both text and label, and JSON may double quote/backslash-heavy draft bytes.
/// Reserve the literal choice before adding alternatives so a usable draft
/// never makes the entire bounded companion frame disappear.
pub(crate) fn offline_long_draft(
    language: &str,
    prefix: &str,
    tail: &str,
    base: Vec<Candidate>,
    limit: usize,
) -> Vec<Candidate> {
    let seed = format!("{prefix}{tail}");
    let mut pool: Vec<_> = offline(language, tail, "", base, limit)
        .into_iter()
        .map(|mut item| {
            item.text.insert_str(0, prefix);
            item.label = item.text.clone();
            item
        })
        .collect();
    // Long drafts deliberately retain the exact original even at a one-row
    // limit. Short CJK input instead keeps its primary conversion at that limit.
    if !pool.iter().any(|item| item.text == seed) {
        pool.push(candidate(seed.clone(), CandidateKind::Literal, 100.0));
    }
    native_payload_budget(&seed, pool, limit)
}

/// Apply the same transport bounds to short and long drafts, and again after
/// model merging and preference ranking. A valid pack may contain 4096
/// *characters*, exceeding the native byte budget even for a tiny reading.
/// Filter the authoritative list, never just its mirror, so native clicks and
/// keyboard indices still agree.
fn native_payload_budget(seed: &str, pool: Vec<Candidate>, limit: usize) -> Vec<Candidate> {
    use super::companion::{MAX_CANDIDATES, MAX_FRAME_BYTES, MAX_TEXT_BYTES};
    // No active composition is different from a nonempty list whose unsafe
    // alternatives were filtered out. Never invent a candidate after clearing.
    if pool.is_empty() {
        return pool;
    }
    let limit = limit.clamp(1, MAX_CANDIDATES);
    // Include a conservative allowance for metadata and the <=42-character
    // annotated preview. No text is truncated to fit these transport bounds.
    const OVERHEAD: usize = 1024;
    let within_bounds =
        |item: &Candidate| item.text.len() <= MAX_TEXT_BYTES && item.label.len() <= MAX_TEXT_BYTES;
    if pool.len() <= limit && seed.len() <= MAX_TEXT_BYTES {
        // Each byte can expand to at most six JSON bytes, plus two quotes
        // per string. Reserve the seed and a synthetic literal (text + label)
        // even if a real literal is already included in the list.
        let quoted = |text: &str| 6 * text.len() + 2;
        let mut upper = 3 * quoted(seed) + 2 * OVERHEAD;
        if pool.iter().all(|item| {
            if !within_bounds(item) {
                return false;
            }
            upper += quoted(&item.text) + quoted(&item.label) + OVERHEAD;
            upper <= MAX_FRAME_BYTES
        }) {
            return pool;
        }
    }

    // Near the limit only the exact escaped size may exclude a row.
    let text_cost = |text: &str| serde_json::to_string(text).unwrap().len();
    let cost = |item: &Candidate| text_cost(&item.text) + text_cost(&item.label) + OVERHEAD;
    let literal = pool.iter().find(|item| item.text == seed).cloned();
    let preserve_literal = literal.is_some();
    let literal = literal.unwrap_or_else(|| candidate(seed.into(), CandidateKind::Literal, 100.0));
    let mut remaining = MAX_FRAME_BYTES.saturating_sub(text_cost(seed) + OVERHEAD + cost(&literal));
    let mut output = Vec::new();
    for item in pool {
        if item.text == seed {
            output.push(item);
        } else if within_bounds(&item)
            && let Some(left) = remaining.checked_sub(cost(&item))
        {
            remaining = left;
            output.push(item);
        }
    }
    output.truncate(limit);
    if (preserve_literal || output.is_empty()) && !output.iter().any(|item| item.text == seed) {
        output.truncate(limit.saturating_sub(1));
        output.push(literal);
    }
    output
}

pub fn merge_model(
    language: &str,
    seed: &str,
    local: Vec<Candidate>,
    completions: Vec<LlmCompletion>,
    limit: usize,
) -> (Vec<Candidate>, bool) {
    merge_predictions(
        language,
        seed,
        local,
        completions.into_iter().map(Into::into).collect(),
        limit,
    )
}

/// A narrow fallback for untyped Japanese model compounds, not a POS analyzer.
/// Require one nominal suffix or a known input-domain head after an entire
/// known Word stem; arbitrary short Han strings, phrases and recursively
/// invented stems do not provide enough evidence. Keep this out of offline
/// classification: it is not general-purpose Japanese word segmentation.
fn japanese_model_nominal_extension(text: &str) -> bool {
    if !(2..=8).contains(&text.chars().count())
        || !text.chars().all(|ch| {
            matches!(ch,
                '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' |
                '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{323af}'
            )
        })
    {
        return false;
    }
    if text
        .char_indices()
        .next_back()
        .is_some_and(|(suffix_at, suffix)| {
            matches!(
                suffix,
                '力' | '訳' | '版' | '性' | '率' | '量' | '費' | '料' | '誌' | '集'
            ) && japanese::is_dictionary_word(&text[..suffix_at])
        })
    {
        return true;
    }
    // A technical head alone cannot distinguish a noun from a terse clause
    // such as a time expression followed by an action. Require a language,
    // writing-system or voice object, not any pair of dictionary words.
    ["入力", "出力", "表記", "変換"].into_iter().any(|head| {
        let Some(stem) = text.strip_suffix(head) else {
            return false;
        };
        let input_object = (stem.chars().count() >= 2 && stem.ends_with('語'))
            || matches!(
                stem,
                "文字" | "漢字" | "仮名" | "平仮名" | "片仮名" | "数字" | "音声"
            );
        input_object && japanese::is_dictionary_word(head) && japanese::is_dictionary_word(stem)
    })
}

/// Mix provider-neutral replacements without exposing backend or UI metadata to providers.
pub fn merge_predictions(
    language: &str,
    seed: &str,
    local: Vec<Candidate>,
    completions: Vec<PredictionCandidate>,
    limit: usize,
) -> (Vec<Candidate>, bool) {
    merge_predictions_with_prefix(language, seed, local, completions, None, limit)
}

pub(super) fn merge_predictions_with_prefix(
    language: &str,
    seed: &str,
    mut local: Vec<Candidate>,
    completions: Vec<PredictionCandidate>,
    continuation_prefix: Option<String>,
    limit: usize,
) -> (Vec<Candidate>, bool) {
    let pinned = pinned_count(language, &local);
    // This is also the normalized prefix that request_prediction sends.
    let prefix =
        continuation_prefix.or_else(|| local.first().map(|candidate| candidate.text.clone()));
    // An exact local CJK conversion may include literal indentation or spacing.
    // Preserve it through this second normalization after provider parsing.
    let normalization_prefix = (language == "en").then_some(seed).or(prefix.as_deref());
    let mut accepted = false;
    for completion in completions.into_iter().take(6) {
        let text = normalize_completion_text(&completion.text, normalization_prefix).to_owned();
        if text.is_empty()
            || text == seed
            || !completion_fits_budget(&text, prefix.as_deref())
            || text.chars().any(char::is_control)
            || !completion.score_bias.is_finite()
        {
            continue;
        }
        let hint = completion.kind.map(CandidateKind::from);
        let kind = match hint {
            // A provider's type hint cannot turn an English sentence into a word.
            Some(CandidateKind::Word) if language == "en" => classify(language, seed, &text),
            Some(CandidateKind::Word | CandidateKind::Sentence) => hint.unwrap(),
            None if BuiltinLanguage::resolve(language) == Some(BuiltinLanguage::Japanese)
                && !local.iter().any(|candidate| {
                    candidate.text == text && candidate.source == CandidateSource::Local
                })
                && japanese_model_nominal_extension(&text) =>
            {
                CandidateKind::Word
            }
            _ => classify(language, seed, &text),
        };
        let weight = (if kind == CandidateKind::Word {
            90.0
        } else {
            82.0
        }) + completion.score_bias.clamp(0.0, 1.0) * 6.0;
        // Some providers return only sentences despite the requested groups.
        // Offer their first actual word completion too, without inventing text,
        // hiding the original sentence or reclassifying local corroboration as AI.
        let word = (language == "en" && kind == CandidateKind::Sentence)
            .then(|| english::word_from_continuation(seed, &text))
            .flatten()
            .map(str::to_owned);
        accepted = true;
        let derived_weight = 89.0 + completion.score_bias.clamp(0.0, 1.0) * 6.0;
        for (text, kind, score) in std::iter::once((text, kind, weight))
            .chain(word.map(|text| (text, CandidateKind::Word, derived_weight)))
        {
            if let Some(existing) = local.iter_mut().find(|c| c.text == text) {
                // Corroboration raises weight, never moves/relabels a local anchor.
                existing.score = existing.score.max(score);
            } else {
                local.push(Candidate {
                    label: format!("{text} · AI"),
                    text,
                    score,
                    kind,
                    source: CandidateSource::Model,
                });
            }
        }
    }
    (
        balance_for_seed(language, seed, local, pinned, limit),
        accepted,
    )
}

/// Preferences only rank candidates already supplied by a decoder/provider.
/// Literal input, word/sentence quotas and async typing anchors remain intact.
/// Apply the display limit after the bonus, never before a learned choice can
/// compete with the rest of the bounded provider pool.
pub(crate) fn personalize(
    language: &str,
    seed: &str,
    mut pool: Vec<Candidate>,
    freeze_anchors: bool,
    limit: usize,
    bonus: impl Fn(&Candidate) -> f32,
) -> Vec<Candidate> {
    let mut changed = false;
    for candidate in &mut pool {
        let extra = bonus(candidate);
        if extra.is_finite() && extra > 0.0 && candidate.text != seed {
            candidate.score += extra.min(24.0);
            changed = true;
        }
    }
    if !changed {
        let pool = if pool.len() > limit {
            let pinned = pinned_count(language, &pool);
            balance_for_seed(language, seed, pool, pinned, limit)
        } else {
            pool
        };
        return native_payload_budget(seed, pool, limit);
    }
    if !freeze_anchors {
        // English preserves the literal row; CJK may learn a preferred word
        // conversion. Sentences never displace the primary word/typing anchor.
        let anchor = usize::from(pool.first().is_some_and(|c| c.text == seed));
        if pool
            .get(anchor)
            .is_some_and(|c| c.kind == CandidateKind::Word)
        {
            let mut best = anchor;
            for index in anchor + 1..pool.len() {
                if pool[index].kind == CandidateKind::Word && pool[index].score > pool[best].score {
                    best = index;
                }
            }
            pool.swap(anchor, best);
        }
    }
    let pinned = pinned_count(language, &pool);
    let mut pool = balance_for_seed(language, seed, pool, pinned, limit);
    // Sort with the full bonus first, then clamp presentation weights. Otherwise
    // a default weight of 100 could never be displaced by a learned conversion.
    for candidate in &mut pool {
        candidate.score = candidate.score.clamp(0.0, 100.0);
    }
    // Budget only after the preference bonus, just like the display-count
    // limit: a learned model reply must get its chance before byte pruning.
    native_payload_budget(seed, pool, limit)
}

fn balance_for_seed(
    language: &str,
    seed: &str,
    pool: Vec<Candidate>,
    pinned: usize,
    limit: usize,
) -> Vec<Candidate> {
    // Recompute from original decoder choices on every balancing stage. An
    // already sorted page cannot establish whether a word was the immediate
    // decoder fallback or appeared only after many ambiguous conversions.
    let reserve_pair = limit >= 5
        && pool
            .first()
            .is_some_and(|c| c.kind == CandidateKind::Sentence)
        && {
            // Use the exact existing safe window, also after its frozen prefix
            // has been reattached. Do not reinterpret URL/identifier boundaries
            // or increase the independent whole-draft model request limit.
            let (prefix, tail) =
                crate::languages::draft::long_local_tail(language, seed).unwrap_or(("", seed));
            let values = match BuiltinLanguage::resolve(language) {
                Some(BuiltinLanguage::ChineseSimplified) => {
                    chinese::immediate_word_continuations(tail)
                }
                Some(BuiltinLanguage::Japanese) => japanese::root_correction_continuations(tail),
                _ => None,
            };
            values.is_some_and(|values| {
                values.iter().take(2).all(|text| {
                    pool.iter().any(|c| {
                        c.kind == CandidateKind::Sentence
                            && c.text.strip_prefix(prefix) == Some(text.as_str())
                    })
                })
            })
        };
    let reserve_progress_pair = limit >= PAGE_SIZE
        && BuiltinLanguage::resolve(language) == Some(BuiltinLanguage::Japanese)
        && pool.first().is_some_and(|anchor| {
            anchor.kind == CandidateKind::Sentence
                && anchor.source == CandidateSource::Local
                && japanese::authored_progress_continuations(seed, &anchor.text)
                    .map(|values| (None, values))
                    .or_else(|| {
                        japanese::authored_vowel_completion(seed, &anchor.text)
                            .map(|(word, values)| (Some(word), values))
                    })
                    .or_else(|| {
                        japanese::authored_nasal_completion(seed, &anchor.text)
                            .map(|(word, values)| (Some(word), values))
                    })
                    .is_some_and(|(word, values)| {
                        word.is_none_or(|word| {
                            pool.iter().any(|candidate| {
                                candidate.text == word
                                    && candidate.kind == CandidateKind::Word
                                    && candidate.source == CandidateSource::Local
                            })
                        }) && values[..2].iter().all(|text| {
                            pool.iter().any(|candidate| {
                                candidate.text == *text
                                    && candidate.kind == CandidateKind::Sentence
                                    && candidate.source == CandidateSource::Local
                            })
                        })
                    })
        });
    let adopted_authors = (limit >= PAGE_SIZE
        && BuiltinLanguage::resolve(language) == Some(BuiltinLanguage::ChineseSimplified)
        && pool.first().is_some_and(|anchor| {
            !anchor.text.is_empty()
                && anchor.score.is_finite()
                && anchor.kind == CandidateKind::Sentence
                && anchor.source == CandidateSource::Local
        }))
    .then(|| chinese::authored_syllable_continuations(seed))
    .flatten()
    .unwrap_or_default()
    .into_iter()
    .filter(|text| is_actual_local_row(&pool, text, CandidateKind::Sentence))
    .collect::<Vec<_>>();
    let short_nasal_authors = if limit == PAGE_SIZE * 2
        && BuiltinLanguage::resolve(language) == Some(BuiltinLanguage::Japanese)
    {
        japanese::authored_short_nasal_parent(seed).and_then(|(word, anchors, values)| {
            (pool
                .first()
                .is_some_and(|primary| primary.text == anchors[0] && primary.score.is_finite())
                && anchors.iter().all(|text| {
                    let kind = if text == seed {
                        CandidateKind::Literal
                    } else {
                        CandidateKind::Unspecified
                    };
                    is_actual_local_row(&pool, text, kind)
                })
                && is_actual_local_row(&pool, word, CandidateKind::Word)
                && values.len() >= 2
                && values[0] != values[1]
                && values[..2]
                    .iter()
                    .all(|text| is_actual_local_row(&pool, text, CandidateKind::Sentence)))
            .then_some(values)
        })
    } else {
        None
    };
    if !adopted_authors.is_empty() {
        // Only exact, locally verified adopted-context authors can occupy
        // these slots. Keep the original typing anchor and every score; an
        // unrelated model sentence or homophone cannot supply the witness.
        balance_with_authored_slots(
            pool,
            pinned,
            limit,
            reserve_pair,
            limit == PAGE_SIZE,
            &adopted_authors,
        )
    } else if let Some(authors) = short_nasal_authors {
        // At the default two-page capacity only, a unique nearly complete
        // parent may retain its own pair ahead of a longer compound's pair.
        // Neither phonetic anchor, Word order, weights nor count limits change.
        balance_with_authored_slots(pool, pinned, limit, false, false, &authors)
    } else if reserve_progress_pair {
        // The conversion remains the typing anchor, not an authored extension.
        // With exactly one page, reserve raw text before filling surplus Word
        // slots so literal rescue cannot replace the second continuation.
        balance_with_page_literal(pool, pinned, limit, true, limit == PAGE_SIZE)
    } else {
        balance(pool, pinned, limit, reserve_pair)
    }
}

fn is_actual_local_row(pool: &[Candidate], text: &str, kind: CandidateKind) -> bool {
    // Match the finite-value filtering and first-text deduplication in balance.
    !text.is_empty()
        && pool
            .iter()
            .find(|candidate| candidate.text == text && candidate.score.is_finite())
            .is_some_and(|candidate| {
                candidate.kind == kind && candidate.source == CandidateSource::Local
            })
}

fn balance(
    pool: Vec<Candidate>,
    pinned: usize,
    limit: usize,
    reserve_word_pair: bool,
) -> Vec<Candidate> {
    balance_with_page_literal(pool, pinned, limit, reserve_word_pair, false)
}

fn balance_with_page_literal(
    pool: Vec<Candidate>,
    pinned: usize,
    limit: usize,
    reserve_word_pair: bool,
    reserve_literal_on_page: bool,
) -> Vec<Candidate> {
    balance_with_authored_slots(
        pool,
        pinned,
        limit,
        reserve_word_pair,
        reserve_literal_on_page,
        &[],
    )
}

fn balance_with_authored_slots(
    mut pool: Vec<Candidate>,
    pinned: usize,
    limit: usize,
    reserve_word_pair: bool,
    reserve_literal_on_page: bool,
    authored: &[String],
) -> Vec<Candidate> {
    let limit = limit.max(1);
    let mut seen = HashSet::new();
    pool.retain(|c| !c.text.is_empty() && c.score.is_finite() && seen.insert(c.text.clone()));
    let count = pinned.min(pool.len()).min(limit);
    let mut rest = pool.split_off(count);
    rest.sort_by(|a, b| b.score.total_cmp(&a.score));
    let page = PAGE_SIZE.min(limit);
    let quota: usize = if page >= 5 { 2 } else { 1 };
    let mut reserved = Vec::new();
    if reserve_literal_on_page
        && let Some(index) = rest.iter().position(|c| c.kind == CandidateKind::Literal)
    {
        reserved.push(rest.remove(index));
    }
    for text in authored.iter().take(2) {
        if pool.len() + reserved.len() < page
            && let Some(index) = rest.iter().position(|candidate| {
                candidate.text == *text
                    && candidate.kind == CandidateKind::Sentence
                    && candidate.source == CandidateSource::Local
            })
        {
            reserved.push(rest.remove(index));
        }
    }
    for kind in [CandidateKind::Word, CandidateKind::Sentence] {
        let anchors = pool.iter().filter(|c| c.kind == kind).count();
        // Only a verified whole-word fallback or authored progress gets this.
        // Its preceding converted span must not consume an authored-sentence
        // slot. Neither scores, typing anchors nor page/count limits change.
        let anchors = if reserve_word_pair && kind == CandidateKind::Sentence {
            0
        } else {
            anchors
        };
        let reserved_kind = reserved.iter().filter(|c| c.kind == kind).count();
        let mut needed = quota.saturating_sub(anchors + reserved_kind);
        let mut index = 0;
        while needed > 0 && pool.len() + reserved.len() < page && index < rest.len() {
            if rest[index].kind == kind {
                reserved.push(rest.remove(index));
                needed -= 1;
            } else {
                index += 1;
            }
        }
    }
    while pool.len() + reserved.len() < page && !rest.is_empty() {
        reserved.push(rest.remove(0));
    }
    reserved.sort_by(|a, b| b.score.total_cmp(&a.score));
    pool.extend(reserved);
    pool.extend(rest);
    let literal = pool
        .iter()
        .find(|c| c.kind == CandidateKind::Literal)
        .cloned();
    pool.truncate(limit);
    if let Some(literal) = literal
        && pool.len() > 1
        && !pool.iter().any(|c| c.text == literal.text)
    {
        *pool.last_mut().unwrap() = literal;
    }
    pool
}

pub fn display_label(
    text: &str,
    kind: CandidateKind,
    source: CandidateSource,
    weight: u8,
) -> String {
    display_label_for_seed("", "", text, kind, source, weight)
}

/// English/Chinese long drafts elide only text shared with the preedit, keeping the
/// changing word/continuation visible. Replacement and commit text stay untouched.
pub fn display_label_for_seed(
    language: &str,
    seed: &str,
    text: &str,
    kind: CandidateKind,
    source: CandidateSource,
    weight: u8,
) -> String {
    let marker = match kind {
        CandidateKind::Word => "ᵂ",
        CandidateKind::Sentence => "ˢ",
        CandidateKind::Literal => "ᴿ",
        CandidateKind::Unspecified => "",
    };
    let subscript: String = weight
        .min(100)
        .to_string()
        .chars()
        .map(|ch| char::from_u32('₀' as u32 + ch as u32 - '0' as u32).unwrap())
        .collect();
    let suffix = format!(
        " {marker}{}{subscript}",
        if source == CandidateSource::Model {
            "ᴬᴵ"
        } else {
            ""
        }
    );
    let room = PREVIEW_CHARS.saturating_sub(suffix.chars().count());
    let preview = if language == "en" {
        english_preview(seed, text, room)
    } else if language == "zh-Hans" {
        chinese_preview(seed, text, room)
    } else {
        bounded_preview(text, room)
    };
    format!("{preview}{suffix}")
}

/// Native cards keep custom labels and unrelated replacements intact. Only a
/// verified shared prefix may be hidden, and the remaining tail must fit whole.
/// This changes presentation, never the candidate's replacement/commit text.
pub fn native_display_label_for_seed(
    language: &str,
    seed: &str,
    text: &str,
    label: &str,
) -> String {
    if label != text {
        return label.into();
    }
    let start = match language {
        "en" => english_preview_start(seed, text, PREVIEW_CHARS),
        "zh-Hans" => chinese_preview_start(seed, text, PREVIEW_CHARS),
        _ => None,
    };
    let Some(mut start) = start else {
        return label.into();
    };
    if let Some(word) = last_native_word_start(language, text)
        && start > word
    {
        start = word;
    }
    let tail = &text[start..];
    if !seed.starts_with(&text[..start])
        || !native_preview_cut_is_safe(text, start)
        || tail.chars().count() >= PREVIEW_CHARS
    {
        return label.into();
    }
    format!("…{tail}")
}

fn native_preview_cut_is_safe(text: &str, start: usize) -> bool {
    // The existing IBus preview is scalar-safe, not a grapheme segmenter. At
    // native card cuts, accept only ordinary ASCII/Han on both sides. Marks,
    // emoji modifiers, joiners and non-zero-width Prepend characters must not
    // continue a cluster from the hidden prefix.
    let plain_character = |ch: char| {
        (ch.is_ascii() && !ch.is_ascii_control())
            || matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}')
    };
    let plain_start = text[start..].chars().next().is_some_and(plain_character);
    let plain_end = text[..start].chars().last().is_some_and(|ch| {
        plain_character(ch) && unicode_width::UnicodeWidthChar::width(ch) != Some(0)
    });
    plain_start && plain_end
}

fn last_native_word_start(language: &str, text: &str) -> Option<usize> {
    let (end, last) = text.char_indices().rfind(|(_, ch)| ch.is_alphanumeric())?;
    if last.is_ascii() {
        // A Latin token can immediately follow Han without a space. Its
        // punctuation/identifier spelling belongs to the same visible token.
        Some(
            text[..end]
                .char_indices()
                .rfind(|(_, ch)| !ch.is_ascii() || ch.is_whitespace() || ch.is_ascii_control())
                .map_or(0, |(index, ch)| index + ch.len_utf8()),
        )
    } else if language == "en" {
        Some(
            text[..end]
                .char_indices()
                .rfind(|(_, ch)| ch.is_whitespace())
                .map_or(0, |(index, ch)| index + ch.len_utf8()),
        )
    } else {
        None
    }
}

/// Fit an already verified native preview against the caller's real layout.
/// Only shared context within its bounded tail is retried; every changed scalar
/// and the final whole English word survive. No fit keeps the original preview.
pub fn fit_native_display_label_for_seed(
    language: &str,
    seed: &str,
    text: &str,
    preview: &str,
    mut fits: impl FnMut(&str) -> bool,
) -> String {
    if preview == text
        || native_display_label_for_seed(language, seed, text, text) != preview
        || fits(preview)
    {
        return preview.into();
    }
    let tail = preview.strip_prefix('…').unwrap();
    let hidden = text.len() - tail.len();
    let shared: usize = seed
        .chars()
        .zip(text.chars())
        .take_while(|(a, b)| a == b)
        .map(|(_, ch)| ch.len_utf8())
        .sum();
    let final_word = last_native_word_start(language, text);
    for (offset, ch) in tail.char_indices().skip(1) {
        let start = hidden + offset;
        if start > shared || final_word.is_some_and(|last| start > last) {
            break;
        }
        let previous = text[..start].chars().next_back().unwrap();
        let han = |ch| matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}');
        let word_boundary = previous.is_whitespace() && !ch.is_whitespace();
        if !native_preview_cut_is_safe(text, start)
            || !(word_boundary || language == "zh-Hans" && (han(ch) || han(previous)))
        {
            continue;
        }
        let candidate = format!("…{}", &text[start..]);
        if fits(&candidate) {
            return candidate;
        }
    }
    preview.into()
}

fn chinese_preview(seed: &str, text: &str, room: usize) -> String {
    match chinese_preview_start(seed, text, room) {
        Some(start) => format!(
            "…{}",
            bounded_preview(&text[start..], room.saturating_sub(1))
        ),
        None => bounded_preview(text, room),
    }
}

fn chinese_preview_start(seed: &str, text: &str, room: usize) -> Option<usize> {
    let shared = seed
        .chars()
        .zip(text.chars())
        .take_while(|(a, b)| a == b)
        .count();
    if text.chars().count() <= room || shared <= room / 2 {
        return None;
    }
    // Han text need not contain whitespace. Retain a little shared context,
    // then the differing conversion/continuation; never elide a rewritten start.
    Some(
        text.char_indices()
            .skip(shared.saturating_sub(room / 2))
            .find(|(_, ch)| unicode_width::UnicodeWidthChar::width(*ch) != Some(0))
            .map_or(text.len(), |(index, _)| index),
    )
}

fn bounded_preview(text: &str, room: usize) -> String {
    if text.chars().count() > room {
        format!(
            "{}…",
            text.chars()
                .take(room.saturating_sub(1))
                .collect::<String>()
        )
    } else {
        text.into()
    }
}

fn english_preview(seed: &str, text: &str, room: usize) -> String {
    match english_preview_start(seed, text, room) {
        Some(start) => format!(
            "…{}",
            bounded_preview(&text[start..], room.saturating_sub(1))
        ),
        None => bounded_preview(text, room),
    }
}

fn english_preview_start(seed: &str, text: &str, room: usize) -> Option<usize> {
    let characters: Vec<_> = text.char_indices().collect();
    let shared = seed
        .chars()
        .zip(text.chars())
        .take_while(|(a, b)| a == b)
        .count();
    if characters.len() <= room || shared <= room / 2 {
        return None;
    }
    let starts: Vec<_> = characters
        .iter()
        .enumerate()
        .filter_map(|(index, (_, ch))| {
            (index > 0
                && index <= shared
                && !ch.is_whitespace()
                && characters[index - 1].1.is_whitespace())
            .then_some(index)
        })
        .collect();
    let start = starts
        .iter()
        .find(|&&index| characters.len() - index < room)
        .or_else(|| starts.last());
    start.map(|&index| characters[index].0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ime::{CommitOptions, EngineConfig, XRTabletImeEngine};

    fn japanese_progress_slot_fixture() -> Vec<Candidate> {
        [
            ("汚れが", CandidateKind::Sentence, 100.0),
            ("汚れ学校", CandidateKind::Word, 91.0),
            ("汚れ画面共有", CandidateKind::Word, 90.5),
            ("汚れ画像サイズ", CandidateKind::Word, 90.0),
            ("汚れ画面が止まっています", CandidateKind::Word, 89.5),
            (
                "汚れが気になるので拭いておきます。",
                CandidateKind::Sentence,
                77.0,
            ),
            ("汚れがきれいに落ちました。", CandidateKind::Sentence, 76.5),
            ("汚レガ", CandidateKind::Sentence, 73.5),
            ("汚れ ga", CandidateKind::Literal, 55.0),
        ]
        .into_iter()
        .map(|(text, kind, score)| candidate(text.into(), kind, score))
        .collect()
    }

    fn assert_japanese_progress_page(choices: &[Candidate], limit: usize) {
        assert_eq!(choices[0], japanese_progress_slot_fixture()[0]);
        assert!(choices.len() <= limit);
        let page = &choices[..PAGE_SIZE.min(choices.len())];
        assert!(
            page.iter()
                .filter(|c| c.kind == CandidateKind::Word)
                .count()
                >= 2
        );
        assert!(
            page[1..]
                .iter()
                .filter(|c| c.kind == CandidateKind::Sentence)
                .count()
                >= 2
        );
        assert!(
            choices
                .iter()
                .any(|c| c.text == "汚れ ga" && c.kind == CandidateKind::Literal)
        );
    }

    #[test]
    fn japanese_progress_keeps_two_authors_through_merge_and_personalization() {
        let original = japanese_progress_slot_fixture();
        let (merged, accepted) = merge_model("ja", "汚れ ga", original.clone(), Vec::new(), 12);
        assert!(!accepted);
        let local = balance_for_seed("ja", "汚れ ga", original.clone(), 1, 12);
        assert_eq!(merged, local);
        assert_eq!(local.len(), original.len());
        assert!(original.iter().all(|c| local.contains(c)));
        assert_eq!(
            local
                .iter()
                .filter(|c| c.kind == CandidateKind::Word)
                .collect::<Vec<_>>(),
            original
                .iter()
                .filter(|c| c.kind == CandidateKind::Word)
                .collect::<Vec<_>>()
        );
        for limit in PAGE_SIZE..=12 {
            let limited = balance_for_seed("ja", "汚れ ga", original.clone(), 1, limit);
            let learned = personalize("ja", "汚れ ga", local.clone(), true, limit, |c| {
                if c.text == "汚れ画面が止まっています" {
                    0.5
                } else {
                    0.0
                }
            });
            for choices in [&limited, &learned] {
                assert_japanese_progress_page(choices, limit);
                for text in [
                    "汚れが気になるので拭いておきます。",
                    "汚れがきれいに落ちました。",
                ] {
                    assert!(choices[..PAGE_SIZE].iter().any(|c| c.text == text));
                }
            }
        }
    }

    #[test]
    fn japanese_progress_reservation_requires_the_actual_local_pair_and_seed() {
        let original = japanese_progress_slot_fixture();
        let unchanged = |language: &str, seed: &str, pool: Vec<Candidate>, limit| {
            assert_eq!(
                balance_for_seed(language, seed, pool.clone(), 1, limit),
                balance(pool, 1, limit, false),
                "unexpected progress policy for {language} {seed:?} / {limit}"
            );
        };
        for seed in [
            "汚れ g",
            "未知 汚れ ga",
            "https://example.invalid/汚れ ga",
            "汚れがきれい",
            "汚れが気",
        ] {
            unchanged("ja", seed, original.clone(), 12);
        }
        for boundary in [
            '\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}',
        ] {
            unchanged("ja", &format!("汚れ{boundary}ga"), original.clone(), 12);
        }
        unchanged(
            "ja",
            &format!("{}汚れ ga", "既存。".repeat(100)),
            original.clone(),
            12,
        );
        for language in ["en", "zh-Hans"] {
            unchanged(language, "汚れ ga", original.clone(), 12);
        }
        for limit in 0..PAGE_SIZE {
            unchanged("ja", "汚れ ga", original.clone(), limit);
        }
        for mutation in 0..5 {
            let mut pool = original.clone();
            match mutation {
                0 => {
                    pool.remove(6);
                }
                1 => pool[6].kind = CandidateKind::Word,
                2 => pool[6].source = CandidateSource::Model,
                3 => pool[0].source = CandidateSource::Model,
                _ => pool[0].text = "汚れがきれいに落ちました。".into(),
            }
            unchanged("ja", "汚れ ga", pool, 12);
        }
    }

    #[test]
    fn japanese_progress_keeps_sentence_slots_competitive_for_models_and_preferences() {
        let original = japanese_progress_slot_fixture();
        for limit in PAGE_SIZE..=12 {
            let texts = [
                "汚れが残っていないか確認します。",
                "汚れが落ちたので乾かします。",
            ];
            let (merged, accepted) = merge_model(
                "ja",
                "汚れ ga",
                original.clone(),
                texts
                    .iter()
                    .map(|text| LlmCompletion {
                        text: (*text).into(),
                        kind: Some(CandidateKind::Sentence),
                        score_bias: 1.0,
                    })
                    .collect(),
                limit,
            );
            assert!(accepted);
            assert_japanese_progress_page(&merged, limit);
            for text in texts {
                assert!(
                    merged[..PAGE_SIZE]
                        .iter()
                        .any(|c| c.text == text && c.source == CandidateSource::Model)
                );
            }
        }
        let author = "汚れがきれいに落ちました。";
        let (corroborated, accepted) = merge_model(
            "ja",
            "汚れ ga",
            original.clone(),
            vec![LlmCompletion {
                text: author.into(),
                kind: Some(CandidateKind::Sentence),
                score_bias: 1.0,
            }],
            12,
        );
        assert!(accepted);
        let local = corroborated.iter().find(|c| c.text == author).unwrap();
        assert_eq!(local.source, CandidateSource::Local);
        assert_eq!(local.label, author);
        assert_eq!(corroborated.iter().filter(|c| c.text == author).count(), 1);
        let (model, _) = merge_model(
            "ja",
            "汚れ ga",
            original,
            vec![LlmCompletion {
                text: "汚れが別の場所にも残っています。".into(),
                kind: Some(CandidateKind::Sentence),
                score_bias: 1.0,
            }],
            12,
        );
        let preferred = personalize("ja", "汚れ ga", model, true, 12, |c| {
            if c.text == author { 16.0 } else { 0.0 }
        });
        assert_japanese_progress_page(&preferred, 12);
        assert!(preferred[..PAGE_SIZE].iter().any(|c| c.text == author));
    }

    #[test]
    fn native_long_labels_show_complete_changed_tails_only() {
        let seed = format!(
            "{} please send me the details",
            "你好，很高兴认识你。".repeat(28)
        );
        let sentence = format!("{seed}.");
        for language in ["en", "zh-Hans"] {
            let word_label = native_display_label_for_seed(language, &seed, &seed, &seed);
            let sentence_label =
                native_display_label_for_seed(language, &seed, &sentence, &sentence);
            assert!(word_label.starts_with('…') && word_label.ends_with("details"));
            assert!(sentence_label.starts_with('…') && sentence_label.ends_with("details."));
            assert_ne!(word_label, sentence_label);
            assert!(word_label.chars().count() <= PREVIEW_CHARS);
            assert!(sentence_label.chars().count() <= PREVIEW_CHARS);
            assert!(seed.ends_with(word_label.trim_start_matches('…')));
            assert!(sentence.ends_with(sentence_label.trim_start_matches('…')));
        }

        // A repeated opening is shared only up to the first changed word.
        let prefix = "note ".repeat(59);
        let seed = format!("{prefix}note please sen");
        let text = format!("{prefix}changed note please send");
        let label = native_display_label_for_seed("en", &seed, &text, &text);
        assert_eq!(label, "…note note note changed note please send");
    }

    #[test]
    fn native_measured_previews_keep_the_whole_final_word_and_changed_tail() {
        let prefix = "已经写好的中文长稿。".repeat(120);
        let seed = format!("{prefix} please send me the details");
        for language in ["en", "zh-Hans"] {
            for suffix in ["", "."] {
                let text = format!("{seed}{suffix}");
                let preview = native_display_label_for_seed(language, &seed, &text, &text);
                let fitted =
                    fit_native_display_label_for_seed(language, &seed, &text, &preview, |label| {
                        label.chars().count() <= 9
                    });
                assert_eq!(fitted, format!("…details{suffix}"));
                let mut attempts = 0;
                let unchanged =
                    fit_native_display_label_for_seed(language, &seed, &text, &preview, |_| {
                        attempts += 1;
                        false
                    });
                assert_eq!(unchanged, preview);
                assert!(
                    attempts <= PREVIEW_CHARS,
                    "only the bounded preview tail is measured"
                );
                assert_eq!(
                    fit_native_display_label_for_seed(language, &seed, &text, &preview, |label| {
                        label.chars().count() <= 2
                    }),
                    preview,
                    "cannot fit only the dot or a fragment of the final word"
                );
            }
        }
        let seed = format!("{prefix}现在处理");
        let text = format!("{seed}甲");
        let preview = native_display_label_for_seed("zh-Hans", &seed, &text, &text);
        assert_eq!(
            fit_native_display_label_for_seed("zh-Hans", &seed, &text, &preview, |label| label
                .chars()
                .count()
                <= 2),
            "…甲"
        );
        let seed = format!("{prefix} please sen");
        let text = format!("{prefix} please send two boxes tomorrow.");
        let preview = native_display_label_for_seed("en", &seed, &text, &text);
        assert_eq!(
            fit_native_display_label_for_seed("en", &seed, &text, &preview, |label| label
                == "…tomorrow."),
            preview,
            "a callback cannot discard earlier changed words to show only the ending"
        );
    }

    #[test]
    fn native_measured_previews_reject_unverified_and_custom_labels() {
        let seed = format!("{} please send", "长稿".repeat(120));
        let text = format!("{seed} alpha");
        for language in ["en", "zh-Hans", "ja", "unknown"] {
            for label in [&text, "Custom label", "…fake ending"] {
                let mut attempts = 0;
                assert_eq!(
                    fit_native_display_label_for_seed(language, &seed, &text, label, |_| {
                        attempts += 1;
                        true
                    }),
                    label
                );
                assert_eq!(
                    attempts, 0,
                    "unverified cards must not enter measured elision"
                );
            }
        }
    }

    #[test]
    fn native_chinese_previews_preserve_glued_latin_tokens() {
        for token in ["details", &"a".repeat(30), &"a".repeat(60)] {
            let seed = format!("{}{token}", "文".repeat(60));
            let preview = native_display_label_for_seed("zh-Hans", &seed, &seed, &seed);
            assert!(
                preview.ends_with(token),
                "initial preview must keep the whole token"
            );
            let fitted =
                fit_native_display_label_for_seed("zh-Hans", &seed, &seed, &preview, |label| {
                    label.chars().count() <= token.chars().count() + 1
                });
            if token.len() < PREVIEW_CHARS {
                assert_eq!(fitted, format!("…{token}"));
            } else {
                assert_eq!(fitted, seed, "over-budget Latin words stay whole");
            }
        }
    }

    #[test]
    fn native_labels_preserve_custom_short_unrelated_and_unsupported_text() {
        let seed = format!("{}please sen", "note ".repeat(60));
        let text = format!("{seed}d");
        let custom = format!("{text} · AI");
        assert_eq!(
            native_display_label_for_seed("en", &seed, &text, &custom),
            custom
        );
        for language in ["en", "zh-Hans"] {
            for replacement in [
                "short choice".into(),
                format!("Different opening {}", "candidate ".repeat(200)),
                format!("…{}", "opening ".repeat(100)),
            ] {
                assert_eq!(
                    native_display_label_for_seed(language, &seed, &replacement, &replacement),
                    replacement
                );
            }
        }
        for language in ["ja", "", "unknown"] {
            assert_eq!(
                native_display_label_for_seed(language, &seed, &text, &text),
                text
            );
        }
        let seed = "a".repeat(100);
        let text = format!("{seed}b");
        assert_eq!(
            native_display_label_for_seed("en", &seed, &text, &text),
            text
        );
    }

    #[test]
    fn native_labels_do_not_cut_long_differences_or_uncertain_clusters() {
        let seed = format!("{}please sen", "note ".repeat(60));
        let text = format!("{seed}d {}", "an extended new continuation ".repeat(10));
        for language in ["en", "zh-Hans"] {
            assert_eq!(
                native_display_label_for_seed(language, &seed, &text, &text),
                text,
                "an over-budget tail stays whole rather than hiding its differences"
            );
        }
        for cluster in ["e\u{301}", "👩🏽", "👩🏽‍💻", "👨‍👩‍👧‍👦"] {
            let seed = format!("{} {cluster}ta", "note ".repeat(60));
            let text = format!("{seed}il");
            let label = native_display_label_for_seed("en", &seed, &text, &text);
            assert!(label.starts_with('…'));
            assert!(
                label.ends_with(&format!("{cluster}tail")),
                "a complete combining/emoji cluster after whitespace is retained: {label:?}"
            );
            assert!(text.ends_with(label.trim_start_matches('…')));
            let seed = format!("{}{cluster}{}", "文".repeat(60), "a".repeat(20));
            let text = format!("{seed}b");
            assert_eq!(
                native_display_label_for_seed("zh-Hans", &seed, &text, &text),
                text,
                "a scalar cut inside or directly after a marked/emoji cluster stays whole"
            );
        }
        // A non-zero-width Prepend character still belongs to the next base.
        let seed = format!("{}\u{600}{}", "文".repeat(60), "a".repeat(21));
        let text = format!("{seed}b");
        assert_eq!(
            native_display_label_for_seed("zh-Hans", &seed, &text, &text),
            text
        );
        // Parsed native frames reject controls; the public helper is defensive
        // too, and must not split CRLF when called directly.
        let seed = format!("{}\r\n{}", "文".repeat(60), "a".repeat(20));
        let text = format!("{seed}b");
        assert_eq!(
            native_display_label_for_seed("zh-Hans", &seed, &text, &text),
            text
        );
    }

    #[test]
    fn english_long_previews_show_the_changed_tail_without_changing_payloads() {
        let seed = "For the next release please review the current docu";
        let one = format!("{seed}ment");
        let two = format!("{seed}mentation");
        let label = |text: &str| {
            display_label_for_seed(
                "en",
                seed,
                text,
                CandidateKind::Word,
                CandidateSource::Local,
                92,
            )
        };
        assert_ne!(label(&one), label(&two));
        assert!(label(&one).starts_with('…') && label(&one).contains("document"));
        assert!(label(&two).contains("documentation"));
        for text in [
            &one,
            &two,
            &format!("{seed}ment before we publish the next stable version tomorrow."),
        ] {
            assert!(label(text).chars().count() <= PREVIEW_CHARS);
        }
        let rewritten = format!("Instead {}", "a different opening ".repeat(6));
        assert!(label(&rewritten).starts_with("Instead "));
        let unicode_seed = format!("日本語 café 😀 {seed}");
        let unicode_text = format!("{unicode_seed}mentation");
        let unicode_label = display_label_for_seed(
            "en",
            &unicode_seed,
            &unicode_text,
            CandidateKind::Word,
            CandidateSource::Local,
            92,
        );
        assert!(unicode_label.starts_with('…') && unicode_label.contains("documentation"));
        assert!(unicode_label.chars().count() <= PREVIEW_CHARS);
        assert_eq!(
            display_label_for_seed(
                "ja",
                seed,
                &one,
                CandidateKind::Word,
                CandidateSource::Local,
                92
            ),
            display_label(&one, CandidateKind::Word, CandidateSource::Local, 92)
        );
        let mut engine = engine("en", seed);
        let index = engine
            .candidates()
            .iter()
            .position(|c| c.text == one)
            .unwrap();
        assert_eq!(engine.ibus_candidate_label(index), Some(label(&one)));
        engine.select_candidate(index);
        assert_eq!(engine.selected_completion_text(true), Some(one.as_str()));
        assert_eq!(
            engine.commit(CommitOptions { force: true }).text.as_deref(),
            Some(one.as_str())
        );
    }

    fn engine(language: &str, seed: &str) -> XRTabletImeEngine {
        let mut engine = XRTabletImeEngine::new(EngineConfig {
            default_language: language.into(),
            ..Default::default()
        });
        engine.enable_ibus_candidate_mix();
        engine.seed(seed);
        engine
    }

    #[test]
    fn native_budget_reuses_short_lists_and_preserves_the_exact_escaped_cutoff() {
        use crate::ime::companion::{MAX_FRAME_BYTES, MAX_TEXT_BYTES};

        let seed = "x";
        let mut literal = candidate(seed.into(), CandidateKind::Literal, 100.0);
        literal.label = "原文".into();
        let short = candidate("中\"\n\\あ".into(), CandidateKind::Word, 90.0);
        let pool = vec![short.clone(), literal.clone()];
        let storage = pool.as_ptr();
        let kept = native_payload_budget(seed, pool, 2);
        assert_eq!(kept, [short.clone(), literal.clone()]);
        assert_eq!(
            kept.as_ptr(),
            storage,
            "short rows should keep their allocation"
        );

        // Count the actual JSON bytes for the seed, literal and one other row.
        // A control byte expands to six bytes. A conservative estimate alone
        // would discard a row that still fits exactly.
        let encoded = |s: &str| serde_json::to_vec(s).unwrap().len();
        let mut large = Candidate {
            text: "\u{1}".repeat(MAX_TEXT_BYTES),
            ..Default::default()
        };
        let room = MAX_FRAME_BYTES
            - 3 * 1024
            - 2 * encoded(seed)
            - encoded(&literal.label)
            - encoded(&large.text)
            - encoded("");
        large.label = "\u{1}".repeat(room / 6) + &"a".repeat(room % 6);
        assert!(large.label.len() < MAX_TEXT_BYTES);
        let budget =
            |item| native_payload_budget(seed, vec![item, short.clone(), literal.clone()], 3);
        assert_eq!(budget(large.clone()), [large.clone(), literal.clone()]);
        large.label.push('!');
        assert_eq!(budget(large), [short, literal]);
    }

    #[test]
    fn native_frame_budget_applies_after_model_preference_ranking() {
        use crate::ime::companion::{MAX_FRAME_BYTES, NativeCandidate, NativeComposition};
        let seed = "ce'shi";
        let mut local = vec![candidate("测试".into(), CandidateKind::Word, 100.0)];
        local.extend((0..5).map(|index| {
            candidate(
                format!("{}{index}", "文".repeat(1800)),
                CandidateKind::Word,
                90.0,
            )
        }));
        local.push(candidate(seed.into(), CandidateKind::Literal, 55.0));
        let replies: Vec<_> = (0..6)
            .map(|index| LlmCompletion {
                text: format!("{}{index}", "候".repeat(155)),
                kind: Some(CandidateKind::Sentence),
                score_bias: 0.0,
            })
            .collect();
        let preferred = replies.last().unwrap().text.clone();
        let (merged, accepted) = merge_model("zh-Hans", seed, local, replies, usize::MAX);
        assert!(accepted);
        let choices = personalize("zh-Hans", seed, merged, true, 12, |item| {
            if item.text == preferred { 24.0 } else { 0.0 }
        });
        assert_eq!(choices[0].text, "测试");
        assert!(choices.iter().take(PAGE_SIZE).any(|c| c.text == preferred));
        assert!(choices.iter().any(|c| c.text == seed));
        let frame = NativeComposition {
            host: "00000000-0000-0000-0000-000000000001".into(),
            context: 1,
            revision: 1,
            focused: true,
            private: false,
            cursor: None,
            language: "zh-Hans".into(),
            seed: seed.into(),
            selected: 0,
            candidates: choices
                .into_iter()
                .map(|c| NativeCandidate {
                    text: c.text,
                    label: c.label,
                    kind: c.kind,
                    source: c.source,
                    weight: c.score as u8,
                })
                .collect(),
        };
        let raw = frame.to_json().to_string();
        assert!(raw.len() < MAX_FRAME_BYTES);
        assert_eq!(NativeComposition::parse(raw.as_bytes()).unwrap(), frame);
    }

    #[test]
    fn all_three_languages_offer_words_and_sentences_on_the_first_page_offline() {
        for (language, seed, word, sentence) in [
            ("en", "hel", "hello", "hello, how are you?"),
            (
                "en",
                "please sen",
                "please send",
                "please send me the details.",
            ),
            (
                "en",
                "thank you ",
                "thank you for",
                "thank you for your help.",
            ),
            ("zh-Hans", "nihao", "你好", "你好，很高兴认识你。"),
            ("zh-Hans", "niha", "你好", "你好，很高兴认识你。"),
            ("ja", "nihongo", "日本語", "日本語を勉強しています。"),
            ("ja", "niho", "日本語", "日本語を勉強しています。"),
        ] {
            let engine = engine(language, seed);
            let all = engine.candidates();
            let page = &all[..all.len().min(PAGE_SIZE)];
            assert!(
                page.iter().any(|c| c.kind == CandidateKind::Word),
                "{seed}: {page:?}"
            );
            assert!(
                page.iter().any(|c| c.kind == CandidateKind::Sentence),
                "{seed}: {page:?}"
            );
            assert!(all.iter().any(|c| c.text == word), "{seed}: {all:?}");
            assert!(all.iter().any(|c| c.text == sentence), "{seed}: {all:?}");
            assert!(all.iter().any(|c| c.text == seed));
            assert!(all.len() <= 12);
            assert!(all.iter().all(|c| (0.0..=100.0).contains(&c.score)));
        }
    }

    #[test]
    fn spelling_separators_and_japanese_segment_conversion_preserve_literal_input() {
        for (language, seed, expected) in [
            ("zh-Hans", "ni  hao ", "你好"),
            ("zh-Hans", "xi'an", "西安"),
            ("ja", "nihongo wo benkyoushitai", "日本語を勉強したい"),
            ("ja", "kanjiwo", "漢字を"),
        ] {
            let engine = engine(language, seed);
            assert_eq!(engine.snapshot().seed_text, seed);
            assert_eq!(engine.candidates()[0].text, expected);
            assert!(engine.candidates().iter().any(|c| c.text == seed));
        }
    }

    #[test]
    fn unfinished_japanese_readings_are_not_mislabeled_as_sentences() {
        assert_eq!(classify("ja", "niho", "にほ"), CandidateKind::Unspecified);
        assert_eq!(classify("ja", "niho", "ニホ"), CandidateKind::Unspecified);
        assert_eq!(
            classify("ja", "nihong", "日本g"),
            CandidateKind::Unspecified
        );
        assert_eq!(classify("ja", "nihongo", "にほんご"), CandidateKind::Word);
    }

    #[test]
    fn english_one_word_extensions_are_not_whole_sentence_extensions() {
        for (seed, text) in [
            ("hel", "hello"),
            ("hello ", "hello world"),
            ("hello", "hello world"),
            ("HELLO", "HELLO WORLD"),
            ("how can I", "how can I help"),
            ("thank you", "thank you  for"),
            ("(hello", "(hello world"),
        ] {
            assert_eq!(
                classify("en", seed, text),
                CandidateKind::Word,
                "{seed} -> {text}"
            );
        }
        for (seed, text) in [
            ("hello", "hello world again"),
            ("hello", "hello world."),
            ("hello", "hello-world"),
            ("hello", "hello world-wide"),
            ("hello", "hello world123"),
            ("hello", "hello example.com"),
            ("hello", "hello user_name"),
            ("hello", "hello 世界"),
            ("hel", "hel world"),
            ("user_nam", "user_nam word"),
            ("iPh", "iPh word"),
        ] {
            assert_eq!(
                classify("en", seed, text),
                CandidateKind::Sentence,
                "{seed} -> {text}"
            );
        }
    }

    #[test]
    fn continuous_cjk_input_completes_the_last_word_without_losing_the_prefix() {
        for (language, seed, word, sentence) in [
            ("zh-Hans", "woxihuanbei", "我喜欢北京", "我喜欢北京的文化。"),
            (
                "zh-Hans",
                "wo xihuan bei",
                "我喜欢北京",
                "我喜欢北京的文化。",
            ),
            ("zh-Hans", "我喜欢bei", "我喜欢北京", "我喜欢北京的文化。"),
            (
                "ja",
                "watashihanihong",
                "私は日本語",
                "私は日本語を勉強しています。",
            ),
            (
                "ja",
                "私はniho",
                "私は日本語",
                "私は日本語を勉強しています。",
            ),
            (
                "ja",
                "nihongowobenky",
                "日本語を勉強",
                "日本語を勉強しています。",
            ),
        ] {
            let engine = engine(language, seed);
            let candidates = engine.candidates();
            let first = &candidates[..candidates.len().min(PAGE_SIZE)];
            assert!(
                first
                    .iter()
                    .any(|c| c.text == word && c.kind == CandidateKind::Word),
                "{seed}: {candidates:?}"
            );
            assert!(
                first
                    .iter()
                    .any(|c| c.text == sentence && c.kind == CandidateKind::Sentence),
                "{seed}: {candidates:?}"
            );
            assert!(candidates.iter().any(|c| c.text == seed));
        }
    }

    #[test]
    fn completion_text_is_read_only_full_text_and_can_require_an_explicit_selection() {
        let mut engine = engine("en", "before");
        engine.commit(CommitOptions { force: true });
        engine.seed("hel");
        assert_eq!(engine.selected_completion_text(false), Some("hel"));
        assert_eq!(engine.selected_completion_text(true), None);
        let index = engine
            .candidates()
            .iter()
            .position(|c| c.text == "hello, how are you?")
            .unwrap();
        engine.select_candidate(index);
        let before = engine.snapshot();
        assert_eq!(
            engine.selected_completion_text(true),
            Some("hello, how are you?")
        );
        assert_eq!(engine.snapshot(), before);
        engine.seed("hello ");
        assert_eq!(engine.selected_completion_text(true), None);
        engine.clear_session_context();
        assert_eq!(engine.selected_completion_text(false), None);
    }

    #[test]
    fn unknown_identifiers_do_not_receive_fabricated_local_sentences() {
        for seed in ["https://exa", "user_nam", "Rust2026", "unknownword"] {
            let engine = engine("en", seed);
            assert_eq!(engine.candidates().len(), 1, "{seed}");
            assert_eq!(engine.candidates()[0].kind, CandidateKind::Literal);
            assert_eq!(engine.candidates()[0].text, seed);
        }
    }

    #[test]
    fn weight_ranking_reserves_both_types_without_moving_typing_anchors() {
        let mut pool = vec![
            candidate("hel".into(), CandidateKind::Literal, 100.0),
            candidate("hello".into(), CandidateKind::Word, 92.0),
        ];
        for index in 0..10 {
            pool.push(candidate(
                format!("word{index}"),
                CandidateKind::Word,
                91.0 - index as f32,
            ));
        }
        pool.push(candidate(
            "hello there".into(),
            CandidateKind::Sentence,
            79.0,
        ));
        pool.push(candidate(
            "hello everyone".into(),
            CandidateKind::Sentence,
            78.0,
        ));
        let mixed = balance(pool, 2, 12, false);
        assert_eq!(mixed[0].text, "hel");
        assert_eq!(mixed[1].text, "hello");
        assert_eq!(
            mixed[..6]
                .iter()
                .filter(|c| c.kind == CandidateKind::Sentence)
                .count(),
            2
        );
        assert!(
            mixed[2..6]
                .windows(2)
                .all(|pair| pair[0].score >= pair[1].score)
        );
        assert!(
            mixed[6..]
                .windows(2)
                .all(|pair| pair[0].score >= pair[1].score)
        );
    }

    #[test]
    fn absent_or_nonlocal_adopted_author_cannot_change_page_reservation() {
        let seed = "门垫旁边先留空，DAI";
        let author = "门垫旁边先留空，袋子我来挪开。";
        let mut absent = engine("zh-Hans", seed).candidates().to_vec();
        let real = absent.iter().find(|c| c.text == author).unwrap().clone();
        absent.retain(|c| c.text != author);
        let mut model = real.clone();
        model.source = CandidateSource::Model;
        let mut word = real.clone();
        word.kind = CandidateKind::Word;
        let mut nan = real.clone();
        nan.score = f32::NAN;
        for added in [
            vec![],
            vec![model.clone()],
            vec![word],
            vec![nan],
            vec![model, real],
        ] {
            let mut pool = absent.clone();
            pool.extend(added);
            assert_eq!(
                balance_for_seed("zh-Hans", seed, pool.clone(), 1, PAGE_SIZE),
                balance(pool, 1, PAGE_SIZE, false),
            );
        }
    }

    #[test]
    fn verified_adopted_syllable_author_keeps_its_page_with_model_and_preferences() {
        for prefix in [String::new(), "前文 café 😀。  ".repeat(40)] {
            let seed = format!("{prefix}门垫旁边先留空，DAI");
            let author = format!("{prefix}门垫旁边先留空，袋子我来挪开。");
            let local = engine("zh-Hans", &seed).candidates().to_vec();
            let (merged, accepted) = merge_model(
                "zh-Hans",
                &seed,
                local.clone(),
                vec![LlmCompletion {
                    text: format!("{prefix}门垫旁边先留空，待会再处理。"),
                    kind: Some(CandidateKind::Sentence),
                    score_bias: 1.0,
                }],
                12,
            );
            // Whole-draft model budgets remain independent of local routing.
            if prefix.is_empty() {
                assert!(accepted);
            }
            let learned = personalize("zh-Hans", &seed, merged.clone(), true, 12, |c| {
                if c.text.ends_with("待办事项已经整理好了。") {
                    4.0
                } else {
                    0.0
                }
            });
            for choices in [&local, &merged, &learned] {
                assert_eq!(choices[0], local[0]);
                assert_eq!(choices[0].text, format!("{prefix}门垫旁边先留空，带"));
                assert!(choices[..PAGE_SIZE].iter().any(|c| c.text == author
                    && c.kind == CandidateKind::Sentence
                    && c.source == CandidateSource::Local));
                let words: Vec<_> = choices
                    .iter()
                    .filter(|c| c.kind == CandidateKind::Word)
                    .map(|c| (&c.text, c.score.to_bits()))
                    .collect();
                let old_words: Vec<_> = local
                    .iter()
                    .filter(|c| c.kind == CandidateKind::Word)
                    .map(|c| (&c.text, c.score.to_bits()))
                    .collect();
                assert_eq!(words, old_words);
                for limit in 0..=12 {
                    let limited =
                        personalize("zh-Hans", &seed, choices.clone(), true, limit, |_| 0.0);
                    assert_eq!(limited[0], choices[0]);
                    assert!(limited.len() <= limit.max(1));
                    assert!(limited.iter().all(|c| choices.contains(c)));
                    if limit > 1 {
                        assert!(
                            limited
                                .iter()
                                .any(|c| c.text == seed && c.kind == CandidateKind::Literal)
                        );
                    }
                    if limit >= PAGE_SIZE {
                        assert!(limited[..PAGE_SIZE].iter().any(|c| c.text == author));
                    }
                }
            }
        }
    }

    #[test]
    fn immediate_word_sentence_slots_still_allow_model_and_sentence_preferences() {
        let seed = "haimeishu";
        let local = engine("zh-Hans", seed).candidates().to_vec();
        let model_text = "还没书，先确认一下。";
        let (merged, accepted) = merge_model(
            "zh-Hans",
            seed,
            local,
            vec![LlmCompletion {
                text: model_text.into(),
                kind: Some(CandidateKind::Sentence),
                score_bias: 1.0,
            }],
            12,
        );
        assert!(accepted);
        let preferred_text = "还没睡，不过准备休息了。";
        let learned = personalize("zh-Hans", seed, merged.clone(), true, 12, |c| {
            if c.text == preferred_text { 4.0 } else { 0.0 }
        });
        for choices in [&merged, &learned] {
            assert_eq!(choices[0].text, "还没书");
            assert_eq!(choices[0].score, 100.0);
            assert!(choices.len() <= 12);
            assert!(
                choices
                    .iter()
                    .any(|c| c.text == seed && c.kind == CandidateKind::Literal)
            );
            let page = &choices[..PAGE_SIZE];
            assert!(
                page.iter()
                    .filter(|c| c.kind == CandidateKind::Word)
                    .count()
                    >= 2
            );
            assert!(
                page[1..]
                    .iter()
                    .filter(|c| c.kind == CandidateKind::Sentence)
                    .count()
                    >= 2
            );
            assert!(
                page.iter()
                    .any(|c| c.text == model_text && c.source == CandidateSource::Model)
            );
        }
        assert!(
            learned[..PAGE_SIZE]
                .iter()
                .any(|c| c.text == preferred_text)
        );
        assert!(merged.iter().any(|c| c.text == preferred_text));
    }

    #[test]
    fn long_converted_span_keeps_continuations_after_prefixed_rebalancing() {
        for prefix in ["前文 café 😀。".repeat(40), "前文 café 😀。  ".repeat(40)] {
            let seed = format!("{prefix}haimeishu");
            assert!(seed.chars().count() > crate::languages::draft::LOCAL_TAIL_CHARS);
            let local = engine("zh-Hans", &seed).candidates().to_vec();
            let (merged, accepted) = merge_model("zh-Hans", &seed, local.clone(), Vec::new(), 12);
            assert!(!accepted);
            let learned = personalize("zh-Hans", &seed, local.clone(), true, 12, |c| {
                if c.text.ends_with("还没说") {
                    0.5
                } else {
                    0.0
                }
            });
            for choices in [&local, &merged, &learned] {
                assert_eq!(choices[0].text, format!("{prefix}还没书"));
                assert_eq!(choices[0].score, 100.0);
                assert!(choices.len() <= 12);
                assert!(choices.iter().all(|c| c.text.starts_with(&prefix)));
                assert!(
                    choices
                        .iter()
                        .any(|c| c.text == seed && c.kind == CandidateKind::Literal)
                );
                for sentence in ["还没睡，我把手头的事收个尾。", "还没睡，不过准备休息了。"]
                {
                    let expected = format!("{prefix}{sentence}");
                    assert!(
                        choices[..PAGE_SIZE]
                            .iter()
                            .any(|c| c.text == expected && c.kind == CandidateKind::Sentence),
                        "{choices:?}"
                    );
                }
            }
            assert_eq!(local, merged);
        }
    }

    #[test]
    fn sentence_conversion_anchor_keeps_two_continuations_without_changing_budgets() {
        for seed in ["haimeishu", "hai mei shu", "hai'mei'shu", "HAI MEI SHU"] {
            let local = engine("zh-Hans", seed).candidates().to_vec();
            let (merged, accepted) = merge_model("zh-Hans", seed, local.clone(), Vec::new(), 12);
            assert!(!accepted);
            let learned = personalize("zh-Hans", seed, merged.clone(), true, 12, |c| {
                if c.text == "还没说" { 0.5 } else { 0.0 }
            });
            for choices in [&local, &merged, &learned] {
                assert_eq!(choices[0].text, "还没书");
                assert_eq!(choices[0].kind, CandidateKind::Sentence);
                assert_eq!(choices[0].score, 100.0);
                assert!(choices.len() <= 12);
                assert!(
                    choices
                        .iter()
                        .any(|c| c.text == seed && c.kind == CandidateKind::Literal)
                );
                assert!(
                    choices[..PAGE_SIZE]
                        .iter()
                        .filter(|c| c.kind == CandidateKind::Word)
                        .count()
                        >= 2
                );
                for text in ["还没睡，我把手头的事收个尾。", "还没睡，不过准备休息了。"]
                {
                    assert!(
                        choices[..PAGE_SIZE]
                            .iter()
                            .any(|c| c.text == text && c.kind == CandidateKind::Sentence),
                        "{seed}: {choices:?}"
                    );
                }
            }
            assert_eq!(
                local, merged,
                "an empty model merge must preserve the local vector"
            );
            for choices in [&local, &learned] {
                for limit in 0..=12 {
                    let limited =
                        personalize("zh-Hans", seed, choices.clone(), true, limit, |_| 0.0);
                    assert_eq!(limited[0], choices[0]);
                    assert!(limited.len() <= limit.max(1));
                    assert!(limited.iter().all(|c| choices.contains(c)));
                    if limit > 1 {
                        assert!(
                            limited
                                .iter()
                                .any(|c| c.text == seed && c.kind == CandidateKind::Literal)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn merging_model_candidates_deduplicates_bounds_weights_and_keeps_the_literal() {
        let local = engine("ja", "nihongo").candidates().to_vec();
        let mut replies: Vec<_> = (0..5)
            .map(|i| LlmCompletion {
                text: format!("日本語の文章{i}です。"),
                score_bias: 1000.0,
                kind: Some(CandidateKind::Sentence),
            })
            .collect();
        replies.push(LlmCompletion {
            text: "日本語".into(),
            score_bias: 1.0,
            kind: Some(CandidateKind::Word),
        });
        let (mixed, accepted) = merge_model("ja", "nihongo", local, replies, 8);
        assert!(accepted);
        assert_eq!(mixed[0].text, "日本語");
        assert_eq!(mixed[0].source, CandidateSource::Local);
        assert_eq!(mixed.iter().filter(|c| c.text == "日本語").count(), 1);
        assert!(mixed.iter().any(|c| c.text == "nihongo"));
        assert!(
            mixed
                .iter()
                .filter(|c| c.source == CandidateSource::Model)
                .all(|c| c.score == 88.0)
        );
        assert_eq!(mixed.len(), 8);
    }

    #[test]
    fn unsafe_model_output_leaves_local_candidates_unchanged() {
        let local = engine("en", "hel").candidates().to_vec();
        let invalid = [
            "hel".into(),
            "bad\0text".into(),
            "字".repeat(161),
            String::new(),
        ];
        let mut replies: Vec<_> = invalid
            .into_iter()
            .map(|text| LlmCompletion {
                text,
                score_bias: 1.0,
                kind: None,
            })
            .collect();
        replies.push(LlmCompletion {
            text: "hello new sentence".into(),
            score_bias: f32::NAN,
            kind: None,
        });
        let (mixed, accepted) = merge_model("en", "hel", local.clone(), replies, 12);
        assert!(!accepted);
        assert_eq!(mixed, local);
    }

    #[test]
    fn legacy_and_incorrectly_typed_english_sentences_are_still_classified_as_sentences() {
        for kind in [None, Some(CandidateKind::Word)] {
            let (mixed, _) = merge_model(
                "en",
                "hel",
                engine("en", "hel").candidates().to_vec(),
                vec![LlmCompletion {
                    text: "hello from a model".into(),
                    score_bias: 0.5,
                    kind,
                }],
                12,
            );
            assert_eq!(
                mixed
                    .iter()
                    .find(|c| c.text == "hello from a model")
                    .unwrap()
                    .kind,
                CandidateKind::Sentence
            );
        }
    }

    #[test]
    fn annotations_and_preview_are_bounded_but_never_become_commit_text() {
        assert_eq!(
            display_label("hello", CandidateKind::Word, CandidateSource::Local, 92),
            "hello ᵂ₉₂"
        );
        assert_eq!(
            display_label(
                "hello world",
                CandidateKind::Sentence,
                CandidateSource::Model,
                85
            ),
            "hello world ˢᴬᴵ₈₅"
        );
        for text in ["界".repeat(160), "🙂".repeat(100), "e\u{301}".repeat(80)] {
            let label = display_label(&text, CandidateKind::Sentence, CandidateSource::Model, 255);
            assert_eq!(label.chars().count(), PREVIEW_CHARS);
            assert!(label.ends_with("… ˢᴬᴵ₁₀₀"));
        }
        let mut engine = engine("en", "hel");
        let index = engine
            .candidates()
            .iter()
            .position(|c| c.text == "hello, how are you?")
            .unwrap();
        engine.select_candidate(index);
        assert_eq!(
            engine.commit(CommitOptions { force: true }).text.as_deref(),
            Some("hello, how are you?")
        );
    }

    #[test]
    fn large_inputs_use_a_lossless_bounded_fallback() {
        let seed = "abc".repeat(100);
        let engine = engine("en", &seed);
        assert_eq!(engine.candidates().len(), 1);
        assert_eq!(engine.candidates()[0].text, seed);
        assert_eq!(engine.candidates()[0].score, 100.0);
        assert_eq!(engine.candidates()[0].kind, CandidateKind::Literal);
    }
}

#[cfg(test)]
mod japanese_vowel_slot_tests {
    use super::*;

    const SEED: &str = "senganryo";
    const AUTHORS: [&str; 2] = [
        "洗顔料を買い物のメモに追加します。",
        "洗顔料の予備はまだあります。",
    ];

    fn fixture() -> Vec<Candidate> {
        [
            ("洗顔りょ", CandidateKind::Sentence, 100.0),
            ("せんがんりょ", CandidateKind::Unspecified, 92.0),
            ("洗顔料", CandidateKind::Word, 90.5),
            ("洗顔両方", CandidateKind::Word, 90.0),
            ("センガンリョ", CandidateKind::Unspecified, 90.0),
            (AUTHORS[0], CandidateKind::Sentence, 76.5),
            ("洗顔了解", CandidateKind::Word, 89.5),
            ("洗顔領収書", CandidateKind::Word, 89.0),
            (AUTHORS[1], CandidateKind::Sentence, 76.0),
            (SEED, CandidateKind::Literal, 55.0),
        ]
        .into_iter()
        .map(|(text, kind, score)| candidate(text.into(), kind, score))
        .collect()
    }

    fn page_invariants(pool: &[Candidate], limit: usize) {
        assert_eq!(pool[0], fixture()[0]);
        assert!(pool.len() <= limit);
        let page = &pool[..PAGE_SIZE];
        assert!(
            page.iter()
                .filter(|c| c.kind == CandidateKind::Word)
                .count()
                >= 2
        );
        assert!(
            page[1..]
                .iter()
                .filter(|c| c.kind == CandidateKind::Sentence)
                .count()
                >= 2
        );
        assert!(
            pool.iter()
                .any(|c| c.text == SEED && c.kind == CandidateKind::Literal)
        );
    }

    #[test]
    fn unique_vowel_pair_preserves_conversion_word_order_weights_and_literal_capacity() {
        let original = fixture();
        for limit in PAGE_SIZE..=12 {
            let actual = balance_for_seed("ja", SEED, original.clone(), 1, limit);
            page_invariants(&actual, limit);
            for author in AUTHORS {
                assert!(actual[..PAGE_SIZE].iter().any(|c| c.text == author));
            }
            if limit == 12 {
                assert_eq!(actual.len(), original.len());
                assert!(original.iter().all(|c| actual.contains(c)));
                assert_eq!(
                    actual
                        .iter()
                        .filter(|c| c.kind == CandidateKind::Word)
                        .collect::<Vec<_>>(),
                    original
                        .iter()
                        .filter(|c| c.kind == CandidateKind::Word)
                        .collect::<Vec<_>>()
                );
            }
        }
    }

    #[test]
    fn vowel_pair_requires_real_local_word_pair_conversion_language_and_budget() {
        let unchanged = |language, seed: &str, pool: Vec<Candidate>, limit| {
            assert_eq!(
                balance_for_seed(language, seed, pool.clone(), 1, limit),
                balance(pool, 1, limit, false),
                "unexpected vowel reservation for {language}/{seed:?}/{limit}"
            );
        };
        for seed in [
            "ほぞんさ",
            "joushake",
            "jikanta",
            "kyouyu",
            "senganry",
            "xyzsenganryo",
            "https://example.invalid/senganryo",
        ] {
            unchanged("ja", seed, fixture(), 12);
        }
        for boundary in [
            '\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}',
        ] {
            unchanged("ja", &format!("sengan{boundary}ryo"), fixture(), 12);
        }
        unchanged(
            "ja",
            &format!("{}senganryo", "前文。".repeat(100)),
            fixture(),
            12,
        );
        for language in ["en", "zh-Hans"] {
            unchanged(language, SEED, fixture(), 12);
        }
        for limit in 0..PAGE_SIZE {
            unchanged("ja", SEED, fixture(), limit);
        }
        for mutation in 0..8 {
            let mut pool = fixture();
            match mutation {
                0 => {
                    pool.remove(2);
                }
                1 => pool[2].source = CandidateSource::Model,
                2 => pool[2].kind = CandidateKind::Unspecified,
                3 => {
                    pool.remove(8);
                }
                4 => pool[8].source = CandidateSource::Model,
                5 => pool[8].kind = CandidateKind::Word,
                6 => pool[0].source = CandidateSource::Model,
                _ => pool[0].text = "洗顔りょ?".into(),
            }
            unchanged("ja", SEED, pool, 12);
        }
    }

    #[test]
    fn vowel_sentence_slots_still_allow_model_and_preference_competition() {
        let texts = ["洗顔料を棚に戻します。", "洗顔料はここに置きます。"];
        for limit in PAGE_SIZE..=12 {
            let (merged, accepted) = merge_model(
                "ja",
                SEED,
                fixture(),
                texts
                    .iter()
                    .map(|text| LlmCompletion {
                        text: (*text).into(),
                        kind: Some(CandidateKind::Sentence),
                        score_bias: 1.0,
                    })
                    .collect(),
                limit,
            );
            assert!(accepted);
            page_invariants(&merged, limit);
            for text in texts {
                assert!(
                    merged[..PAGE_SIZE]
                        .iter()
                        .any(|c| c.text == text && c.source == CandidateSource::Model)
                );
            }
            let learned = personalize("ja", SEED, fixture(), true, limit, |c| {
                if c.text == AUTHORS[1] { 24.0 } else { 0.0 }
            });
            page_invariants(&learned, limit);
            assert!(learned[..PAGE_SIZE].iter().any(|c| c.text == AUTHORS[1]));
        }
    }
}

#[cfg(test)]
mod japanese_repeat_balance_tests {
    use super::*;
    use crate::ime::{CommitOptions, EngineConfig, PredictionStatus, XRTabletImeEngine};
    use crate::languages::llm::{LlmCompletionProvider, LlmCompletionRequest};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use std::time::{Duration, Instant};

    const SEED: &str = "senganryo";
    const MODEL_WORD: &str = "洗顔用タオル";
    const MODEL_SENTENCES: [&str; 2] = ["洗顔料を棚に戻します。", "洗顔料はここに置きます。"];

    fn fixture() -> Vec<Candidate> {
        // Real ten-row local pool from the hygiene regression, not model text.
        [
            ("洗顔りょ", CandidateKind::Sentence, 100.0),
            ("せんがんりょ", CandidateKind::Unspecified, 92.0),
            ("洗顔料", CandidateKind::Word, 90.5),
            ("洗顔両方", CandidateKind::Word, 90.0),
            ("センガンリョ", CandidateKind::Unspecified, 90.0),
            (
                "洗顔料を買い物のメモに追加します。",
                CandidateKind::Sentence,
                76.5,
            ),
            ("洗顔了解", CandidateKind::Word, 89.5),
            ("洗顔領収書", CandidateKind::Word, 89.0),
            (
                "洗顔料の予備はまだあります。",
                CandidateKind::Sentence,
                76.0,
            ),
            (SEED, CandidateKind::Literal, 55.0),
        ]
        .into_iter()
        .map(|(text, kind, score)| candidate(text.into(), kind, score))
        .collect()
    }

    fn completions() -> Vec<LlmCompletion> {
        [
            (MODEL_WORD, CandidateKind::Word),
            (MODEL_SENTENCES[0], CandidateKind::Sentence),
            (MODEL_SENTENCES[1], CandidateKind::Sentence),
        ]
        .into_iter()
        .map(|(text, kind)| LlmCompletion {
            text: text.into(),
            kind: Some(kind),
            score_bias: 1.0,
        })
        .collect()
    }

    fn check_final_page(pool: &[Candidate], primary: &Candidate) {
        assert_eq!(&pool[0], primary);
        assert_eq!(pool.len(), 12);
        assert!(pool.iter().any(|c| {
            c.text == SEED && c.kind == CandidateKind::Literal && c.source == CandidateSource::Local
        }));
        let page = &pool[..PAGE_SIZE];
        assert!(
            page.iter()
                .filter(|c| c.kind == CandidateKind::Word)
                .count()
                >= 2
        );
        assert!(
            page[1..]
                .iter()
                .filter(|c| c.kind == CandidateKind::Sentence)
                .count()
                >= 2
        );
        let word = page.iter().find(|c| c.text == MODEL_WORD).unwrap();
        assert_eq!(word.kind, CandidateKind::Word);
        assert_eq!(word.source, CandidateSource::Model);
        assert_eq!(word.score.to_bits(), 96.0_f32.to_bits());
        for text in MODEL_SENTENCES {
            let sentence = page.iter().find(|c| c.text == text).unwrap();
            assert_eq!(sentence.kind, CandidateKind::Sentence);
            assert_eq!(sentence.source, CandidateSource::Model);
            assert_eq!(sentence.score.to_bits(), 88.0_f32.to_bits());
        }
    }

    #[test]
    fn unbounded_model_merge_defers_the_twelve_row_limit_until_word_personalization() {
        let local = fixture();
        assert_eq!(local.len(), 10);
        let primary = local[0].clone();
        let replies = completions();
        assert!(
            replies
                .iter()
                .all(|reply| local.iter().all(|c| c.text != reply.text))
        );
        assert_eq!(local.len() + replies.len(), 13);
        // The engine deliberately retains this complete intermediate pool.
        let (merged, accepted) =
            merge_model("ja", SEED, local.clone(), replies.clone(), usize::MAX);
        assert!(accepted);
        assert_eq!(merged.len(), 13);
        assert!(local.iter().all(|item| merged.contains(item)));
        for freeze_anchors in [false, true] {
            let learned = personalize("ja", SEED, merged.clone(), freeze_anchors, 12, |c| {
                if c.text == "洗顔料" { 0.5 } else { 0.0 }
            });
            assert_eq!(
                learned
                    .iter()
                    .find(|c| c.text == "洗顔料")
                    .unwrap()
                    .score
                    .to_bits(),
                91.0_f32.to_bits(),
                "exercise positive-preference balancing, not its unchanged fast path"
            );
            check_final_page(&learned, &primary);
        }

        // Diagnostic control only: an explicit early cap can discard the
        // second author needed as provenance. This is not the engine sequence
        // and does not promise equivalent subsequent balancing of that pool.
        let (early, accepted) = merge_model("ja", SEED, local, replies, 12);
        assert!(accepted);
        assert_eq!(early.len(), 12);
        assert!(
            !early
                .iter()
                .any(|c| c.text == "洗顔料の予備はまだあります。")
        );
        let early_learned = personalize("ja", SEED, early, true, 12, |c| {
            if c.text == "洗顔料" { 0.5 } else { 0.0 }
        });
        assert_eq!(early_learned.len(), 12);
        assert_eq!(early_learned[0], primary);
        assert!(early_learned.iter().any(|c| c.text == SEED));
    }

    struct ThreeReplies(Arc<AtomicUsize>);

    impl LlmCompletionProvider for ThreeReplies {
        fn provider_id(&self) -> &str {
            "japanese-repeat-balance-test"
        }

        fn generate(&self, request: &LlmCompletionRequest) -> Vec<LlmCompletion> {
            assert_eq!(request.language_id, "ja");
            assert_eq!(request.seed_text, SEED);
            assert_eq!(request.normalized_phrase, "洗顔りょ");
            self.0.fetch_add(1, Ordering::SeqCst);
            completions()
        }
    }

    #[test]
    fn engine_applies_learned_word_once_after_the_complete_worker_reply_pool() {
        let mut engine = XRTabletImeEngine::new(EngineConfig {
            default_language: "ja".into(),
            ..Default::default()
        });
        engine.enable_ibus_candidate_mix();
        engine.seed(SEED);
        let primary = engine.candidates()[0].clone();
        let word_index = engine
            .candidates()
            .iter()
            .position(|c| c.text == "洗顔料" && c.kind == CandidateKind::Word)
            .unwrap();
        engine.select_candidate(word_index);
        assert!(engine.commit(CommitOptions { force: true }).ok);
        assert_eq!(engine.preference_count(), 1);
        engine.clear_session_context();

        let calls = Arc::new(AtomicUsize::new(0));
        engine.configure_prediction(Some(Arc::new(ThreeReplies(calls.clone()))));
        engine.seed(SEED);
        let learned_local = engine
            .candidates()
            .iter()
            .find(|c| c.text == "洗顔料")
            .unwrap();
        assert!(learned_local.score > 90.5, "exercise a real RAM Word bonus");
        let deadline = Instant::now() + Duration::from_secs(2);
        while engine.prediction_pending() && Instant::now() < deadline {
            engine.poll_prediction();
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(engine.prediction_status(), PredictionStatus::Ready);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(engine.preference_count(), 1);
        check_final_page(engine.candidates(), &primary);
        let learned = engine
            .candidates()
            .iter()
            .find(|c| c.text == "洗顔料")
            .unwrap();
        assert_eq!(learned.kind, CandidateKind::Word);
        assert_eq!(learned.source, CandidateSource::Local);
        assert!(learned.score > 90.5 && learned.score <= 93.5);
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.seed_text, SEED);
        assert!(snapshot.committed_text.is_empty());
        let pool = engine.candidates().to_vec();
        for _ in 0..3 {
            assert!(!engine.poll_prediction());
            assert_eq!(engine.snapshot(), snapshot);
            assert_eq!(engine.candidates(), pool);
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}

#[cfg(test)]
mod japanese_nasal_slot_tests {
    use super::*;

    const SEED: &str = "kankise";
    const AUTHORS: [&str; 2] = [
        "換気扇を回して、こもった空気を外に出します。",
        "換気扇を止めてから部屋を出ます。",
    ];

    fn fixture() -> Vec<Candidate> {
        // The real failed twelve-row local pool, including all original scores.
        [
            ("換気せ", CandidateKind::Sentence, 100.0),
            ("かんきせ", CandidateKind::Unspecified, 92.0),
            ("換気扇", CandidateKind::Word, 90.5),
            ("換気世界", CandidateKind::Word, 90.0),
            ("カンキセ", CandidateKind::Unspecified, 90.0),
            (AUTHORS[0], CandidateKind::Sentence, 76.5),
            ("換気選択", CandidateKind::Word, 89.5),
            ("換気説明", CandidateKind::Word, 89.0),
            (AUTHORS[1], CandidateKind::Sentence, 76.0),
            (SEED, CandidateKind::Literal, 55.0),
            ("換気先週", CandidateKind::Word, 54.5),
            ("換気接続", CandidateKind::Word, 54.0),
        ]
        .into_iter()
        .map(|(text, kind, score)| candidate(text.into(), kind, score))
        .collect()
    }

    fn page_invariants(pool: &[Candidate], limit: usize) {
        assert_eq!(pool[0], fixture()[0]);
        assert!(pool.len() <= limit);
        let page = &pool[..PAGE_SIZE];
        assert!(
            page.iter()
                .filter(|c| c.kind == CandidateKind::Word)
                .count()
                >= 2
        );
        assert!(
            page[1..]
                .iter()
                .filter(|c| c.kind == CandidateKind::Sentence)
                .count()
                >= 2
        );
        assert!(pool.iter().any(|c| {
            c.text == SEED && c.kind == CandidateKind::Literal && c.source == CandidateSource::Local
        }));
        assert!(pool.iter().all(|c| c.score.is_finite()));
        assert_eq!(
            pool.iter().map(|c| &c.text).collect::<HashSet<_>>().len(),
            pool.len()
        );
    }

    #[test]
    fn unique_missing_nasal_pair_preserves_anchor_words_weights_and_real_page_limits() {
        let original = fixture();
        for limit in 0..PAGE_SIZE {
            assert_eq!(
                balance_for_seed("ja", SEED, original.clone(), 1, limit),
                balance(original.clone(), 1, limit, false),
                "a small budget must retain its old policy"
            );
        }
        for limit in PAGE_SIZE..=12 {
            let actual = balance_for_seed("ja", SEED, original.clone(), 1, limit);
            page_invariants(&actual, limit);
            for text in AUTHORS {
                assert!(actual[..PAGE_SIZE].iter().any(|c| c.text == text));
            }
            for row in &actual {
                assert!(original.contains(row), "metadata or score changed: {row:?}");
            }
            if limit == 12 {
                assert_eq!(actual.len(), original.len());
                assert!(original.iter().all(|c| actual.contains(c)));
                assert_eq!(
                    actual
                        .iter()
                        .filter(|c| c.kind == CandidateKind::Word)
                        .collect::<Vec<_>>(),
                    original
                        .iter()
                        .filter(|c| c.kind == CandidateKind::Word)
                        .collect::<Vec<_>>()
                );
            }
        }
    }

    #[test]
    fn nasal_reservation_requires_exact_seed_real_local_word_pair_and_keeps_old_vowel_policy() {
        let unchanged = |language, seed: &str, pool: Vec<Candidate>, limit| {
            assert_eq!(
                balance_for_seed(language, seed, pool.clone(), 1, limit),
                balance(pool, 1, limit, false),
                "unexpected nasal reservation for {language}/{seed:?}/{limit}"
            );
        };
        for seed in [
            "kankis",
            "kanki",
            "kankisen",
            "kankisenn",
            "kankisen'",
            "kankisei",
            "kankiseka",
            "kankisetsu",
            "かんきせっ",
            "かんきせん",
            "換気せ",
            "カンキセ",
            "kan ki s e",
            "xyzkankise",
            "https://example.invalid/kankise",
            "user+kankise@example.invalid",
            "🙂kankise",
        ] {
            unchanged("ja", seed, fixture(), 12);
        }
        for boundary in [
            '\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}',
        ] {
            unchanged("ja", &format!("kanki{boundary}se"), fixture(), 12);
        }
        unchanged(
            "ja",
            &format!("{}kankise", "前文。".repeat(100)),
            fixture(),
            12,
        );
        for language in ["en", "zh-Hans"] {
            unchanged(language, SEED, fixture(), 12);
        }
        for mutation in 0..11 {
            let mut pool = fixture();
            match mutation {
                0 => {
                    pool.remove(2);
                }
                1 => pool[2].source = CandidateSource::Model,
                2 => pool[2].kind = CandidateKind::Unspecified,
                3 => {
                    pool.remove(5);
                }
                4 => {
                    pool.remove(8);
                }
                5 => pool[8].source = CandidateSource::Model,
                6 => pool[8].kind = CandidateKind::Word,
                7 => pool[0].source = CandidateSource::Model,
                8 => pool[0].kind = CandidateKind::Word,
                9 => pool[0].text = "換気せ?".into(),
                _ => pool[5].text = "換気扇を使います。".into(),
            }
            unchanged("ja", SEED, pool, 12);
        }

        // The old missing-long-vowel proof keeps its exact reservation policy.
        let vowel = [
            ("洗顔りょ", CandidateKind::Sentence, 100.0),
            ("せんがんりょ", CandidateKind::Unspecified, 92.0),
            ("洗顔料", CandidateKind::Word, 90.5),
            ("洗顔両方", CandidateKind::Word, 90.0),
            ("センガンリョ", CandidateKind::Unspecified, 90.0),
            (
                "洗顔料を買い物のメモに追加します。",
                CandidateKind::Sentence,
                76.5,
            ),
            ("洗顔了解", CandidateKind::Word, 89.5),
            ("洗顔領収書", CandidateKind::Word, 89.0),
            (
                "洗顔料の予備はまだあります。",
                CandidateKind::Sentence,
                76.0,
            ),
            ("senganryo", CandidateKind::Literal, 55.0),
        ]
        .into_iter()
        .map(|(text, kind, score)| candidate(text.into(), kind, score))
        .collect::<Vec<_>>();
        for limit in PAGE_SIZE..=12 {
            assert_eq!(
                balance_for_seed("ja", "senganryo", vowel.clone(), 1, limit),
                balance_with_page_literal(vowel.clone(), 1, limit, true, limit == PAGE_SIZE)
            );
        }
    }

    #[test]
    fn nasal_sentence_slots_remain_competitive_through_model_merge_and_preferences() {
        const MODEL_WORD: &str = "換気用タイマー";
        const MODEL_SENTENCES: [&str; 2] = [
            "換気扇を使う前に確認します。",
            "換気扇は今は止まっています。",
        ];
        let replies = || {
            std::iter::once((MODEL_WORD, CandidateKind::Word))
                .chain(
                    MODEL_SENTENCES
                        .into_iter()
                        .map(|text| (text, CandidateKind::Sentence)),
                )
                .map(|(text, kind)| LlmCompletion {
                    text: text.into(),
                    kind: Some(kind),
                    score_bias: 1.0,
                })
                .collect::<Vec<_>>()
        };
        for limit in PAGE_SIZE..=12 {
            let (merged, accepted) = merge_model("ja", SEED, fixture(), replies(), limit);
            assert!(accepted);
            page_invariants(&merged, limit);
            for text in MODEL_SENTENCES {
                assert!(merged[..PAGE_SIZE].iter().any(|c| {
                    c.text == text
                        && c.kind == CandidateKind::Sentence
                        && c.source == CandidateSource::Model
                        && c.score.to_bits() == 88.0_f32.to_bits()
                }));
            }
            assert!(merged[..PAGE_SIZE].iter().any(|c| {
                c.text == MODEL_WORD
                    && c.kind == CandidateKind::Word
                    && c.source == CandidateSource::Model
                    && c.score.to_bits() == 96.0_f32.to_bits()
            }));
            let learned = personalize("ja", SEED, fixture(), true, limit, |c| {
                if c.text == AUTHORS[1] { 24.0 } else { 0.0 }
            });
            page_invariants(&learned, limit);
            assert!(learned[..PAGE_SIZE].iter().any(|c| c.text == AUTHORS[1]));
        }
        let original = fixture();
        let (complete, accepted) = merge_model("ja", SEED, original.clone(), replies(), usize::MAX);
        assert!(accepted);
        assert_eq!(complete.len(), original.len() + 3);
        assert!(original.iter().all(|row| complete.contains(row)));
        for freeze in [false, true] {
            let learned = personalize("ja", SEED, complete.clone(), freeze, 12, |c| {
                if c.text == "換気扇" { 0.5 } else { 0.0 }
            });
            page_invariants(&learned, 12);
            for text in MODEL_SENTENCES {
                assert!(
                    learned[..PAGE_SIZE]
                        .iter()
                        .any(|c| { c.text == text && c.source == CandidateSource::Model })
                );
            }
            let word = learned.iter().find(|c| c.text == "換気扇").unwrap();
            assert_eq!(word.score.to_bits(), 91.0_f32.to_bits());
            assert_eq!(word.source, CandidateSource::Local);
        }
    }
}
