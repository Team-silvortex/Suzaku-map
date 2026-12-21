//! Deterministic Romaji/Kana baseline; Kanji vocabulary is intentionally a bootstrap set.

use super::ranked_candidates;
use crate::ime::{Candidate, LanguagePlugin};
use crate::lexicon::{EntryKind, Lexicon, Reading};
use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

fn vocabulary() -> &'static Lexicon {
    crate::lexicon::active("ja").expect("Japanese vocabulary is registered")
}

fn readings_by_initial() -> &'static HashMap<char, Vec<&'static Reading>> {
    static INDEX: OnceLock<HashMap<char, Vec<&Reading>>> = OnceLock::new();
    // The startup catalog already includes enabled packs. Keep every reading,
    // including homophones and sentences, in the catalog's insertion order.
    INDEX.get_or_init(|| {
        let mut index = HashMap::new();
        for entry in vocabulary().readings() {
            let first = entry.reading.chars().next().expect("validated reading");
            index.entry(first).or_insert_with(Vec::new).push(entry);
        }
        index
    })
}

fn kanji(initial: Option<char>) -> impl DoubleEndedIterator<Item = (&'static str, &'static str)> {
    // A suffix lookup or probes with different initials need the original order
    // across buckets. An absent initial in the catalog is an empty match.
    let (all, bucket): (&[Reading], &[&Reading]) = match initial {
        Some(ch) => (
            &[],
            readings_by_initial().get(&ch).map_or(&[], Vec::as_slice),
        ),
        None => (vocabulary().readings(), &[]),
    };
    all.iter()
        .chain(bucket.iter().copied())
        .map(|entry| (entry.reading.as_str(), entry.text.as_str()))
}

#[derive(Default)]
pub struct JapaneseLanguagePlugin;

impl LanguagePlugin for JapaneseLanguagePlugin {
    fn id(&self) -> &str {
        "ja"
    }
    fn display_name(&self) -> &str {
        "日本語"
    }
    fn normalize_seed(&self, input: &str) -> String {
        input.to_owned()
    }
    fn expand_token(&self, token: &str, _degraded: bool) -> Vec<String> {
        vec![token.into()]
    }
    fn build_candidates(&self, _parts: &[String], seed: &str, confidence: f32) -> Vec<Candidate> {
        reading_candidates("", seed, confidence)
    }
    fn direct_candidates(&self, seed: &str, confidence: f32) -> Option<Vec<Candidate>> {
        Some(reading_candidates("", seed, confidence))
    }
    fn direct_candidates_after_choice(
        &self,
        chosen: &str,
        reading: &str,
        confidence: f32,
    ) -> Option<Vec<Candidate>> {
        Some(reading_candidates(chosen, reading, confidence))
    }
    fn commit_separator(&self) -> &str {
        ""
    }
}

fn reading_candidates(chosen: &str, seed: &str, confidence: f32) -> Vec<Candidate> {
    if seed.trim().is_empty() {
        return Vec::new();
    }
    let kana = composition_kana(seed);
    let mut values: Vec<String> = kanji(kana.chars().next())
        .filter(|(reading, _)| *reading == kana)
        .map(|(_, text)| text.to_string())
        .collect();
    if values.is_empty() {
        let converted = convert_after_choice(chosen, &kana);
        if converted != kana {
            values.push(converted);
        }
    } else if is_authored_tail(chosen, &kana) {
        // A complete noun reading can also be a grammatical fragment, e.g.
        // した in 完了した. Keep the noun available as an explicit alternative.
        values.insert(0, kana.clone());
    }
    values.extend([kana.clone(), hiragana_to_katakana(&kana), seed.to_string()]);
    ranked_candidates(values, confidence)
}

pub(crate) fn is_dictionary_word(text: &str) -> bool {
    dictionary_word_index().contains(text)
}

fn dictionary_word_index() -> &'static HashSet<String> {
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    // The active catalog is immutable after startup, including enabled packs.
    // This is membership only: candidate order never comes from set iteration.
    WORDS.get_or_init(|| dictionary_word_forms(vocabulary()))
}

fn dictionary_word_forms(lexicon: &Lexicon) -> HashSet<String> {
    lexicon
        .readings()
        .iter()
        .filter(|entry| entry.kind == EntryKind::Word)
        .flat_map(|entry| {
            [
                entry.text.clone(),
                entry.reading.clone(),
                hiragana_to_katakana(&entry.reading),
            ]
        })
        .collect()
}

#[cfg(test)]
fn is_dictionary_word_linear(lexicon: &Lexicon, text: &str) -> bool {
    lexicon.readings().iter().any(|entry| {
        entry.kind == EntryKind::Word
            && (entry.text == text
                || entry.reading == text
                || hiragana_to_katakana(&entry.reading) == text)
    })
}

#[cfg(test)]
mod dictionary_word_cache_tests {
    use super::*;

    #[test]
    fn initial_buckets_cover_the_entire_catalog_including_homophones_in_order() {
        let entries = vocabulary().readings();
        let index = readings_by_initial();
        assert!(std::ptr::eq(index, readings_by_initial()));
        assert_eq!(index.values().map(Vec::len).sum::<usize>(), entries.len());
        let pair = |entry: &'static Reading| (entry.reading.as_str(), entry.text.as_str());
        assert!(kanji(None).eq(entries.iter().map(pair)));
        for &ch in index.keys() {
            let expected = entries.iter().filter(|entry| entry.reading.starts_with(ch));
            assert!(kanji(Some(ch)).eq(expected.map(pair)), "initial {ch}");
        }
        assert_eq!(kanji(Some('\n')).next(), None);
    }

    #[test]
    fn cached_membership_matches_linear_for_all_active_forms_and_authored_sentences() {
        let lexicon = vocabulary();
        for entry in lexicon.readings() {
            let katakana = hiragana_to_katakana(&entry.reading);
            for text in [entry.text.as_str(), entry.reading.as_str(), &katakana] {
                assert_eq!(
                    is_dictionary_word(text),
                    is_dictionary_word_linear(lexicon, text),
                    "{text:?} from {entry:?}"
                );
            }
        }
        for (_, sentences) in lexicon.continuations() {
            for text in sentences {
                assert_eq!(
                    is_dictionary_word(text),
                    is_dictionary_word_linear(lexicon, text),
                    "authored sentence {text:?}"
                );
            }
        }
        for text in [
            "",
            " ",
            " 日本語",
            "日本語 ",
            "\n",
            "日本語\n",
            "https://example.invalid/日本語",
            "🙂日本語",
            "ﾆﾎﾝｺﾞ",
            "Ωテスト",
            "İテスト",
            "Σ123",
            "e\u{301}",
            "日本語\u{200b}",
            "ニホンゴ\u{fe0f}",
        ] {
            assert_eq!(
                is_dictionary_word(text),
                is_dictionary_word_linear(lexicon, text),
                "negative or Unicode probe {text:?}"
            );
        }
    }

    #[test]
    fn cached_index_is_reused_bounded_and_contains_only_linear_word_forms() {
        let lexicon = vocabulary();
        let index = dictionary_word_index();
        assert!(std::ptr::eq(index, dictionary_word_index()));
        let word_count = lexicon
            .readings()
            .iter()
            .filter(|entry| entry.kind == EntryKind::Word)
            .count();
        assert!(index.len() <= word_count * 3);
        for text in index {
            assert!(is_dictionary_word_linear(lexicon, text), "{text:?}");
        }
    }

    #[test]
    fn sentence_readings_do_not_add_word_forms_but_existing_word_aliases_still_match() {
        let lexicon = Lexicon::from_json(
            r#"{
                "format_version": 1,
                "language": "ja",
                "readings": [
                    {"reading":"かな","text":"仮名","kind":"word"},
                    {"reading":"き","text":"木","kind":"word"},
                    {"reading":"き","text":"気","kind":"word"},
                    {"reading":"ぶんしょう","text":"文章です。","kind":"sentence"},
                    {"reading":"かな","text":"文章かなです。","kind":"sentence"},
                    {"reading":"ひとこと","text":"仮名","kind":"sentence"},
                    {"reading":"こうご","text":"カナ","kind":"sentence"}
                ]
            }"#,
        )
        .unwrap();
        let index = dictionary_word_forms(&lexicon);
        assert_eq!(index.len(), 7);
        for entry in lexicon.readings() {
            let katakana = hiragana_to_katakana(&entry.reading);
            for text in [entry.text.as_str(), entry.reading.as_str(), &katakana] {
                assert_eq!(
                    index.contains(text),
                    is_dictionary_word_linear(&lexicon, text),
                    "{text:?} from {entry:?}"
                );
            }
        }
        for text in ["仮名", "かな", "カナ", "木", "気", "き", "キ"] {
            assert!(index.contains(text), "existing Word form {text:?}");
        }
        for text in [
            "文章です。",
            "ぶんしょう",
            "ブンショウ",
            "文章かなです。",
            "ひとこと",
            "ヒトコト",
            "こうご",
            "コウゴ",
        ] {
            assert!(!index.contains(text), "Sentence-only form {text:?}");
        }
    }
}

/// Greedy dictionary segments plus untouched particles. This is a bounded
/// bootstrap conversion, not a morphological analyzer or a full Japanese IME.
fn convert_segments(kana: &str) -> String {
    convert_after_choice("", kana)
}

fn convert_after_choice(chosen: &str, kana: &str) -> String {
    let mut rest = kana;
    // The written context can disambiguate a particle midway through the
    // new reading, but it never passes through kana or kanji conversion.
    let mut output = chosen.to_owned();
    while !rest.is_empty() {
        if is_authored_tail(&output, rest) {
            output.push_str(rest);
            break;
        }
        if let Some((length, word)) = conversion_prefix(rest) {
            output.push_str(word);
            rest = &rest[length..];
        } else {
            let ch = rest.chars().next().unwrap();
            output.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    if !chosen.is_empty() {
        output.drain(..chosen.len());
    }
    output
}

/// Preserve a whole authored sentence's Kana progress after recognized words.
/// Newly added short nouns must not split its grammatical tail (e.g. 下 in
/// 勉強したい). This is bounded lexicon matching, not general morphology:
/// unknown, conflicting or line-separated tails still follow normal conversion.
fn is_authored_tail(prefix: &str, rest: &str) -> bool {
    if prefix.is_empty() {
        return false;
    }
    if matches_authored_tail(prefix, rest) {
        return true;
    }
    // Closing a matching grammatical fragment must not turn した back into 下.
    // Ignore only explicit trailing prose marks for this protection comparison;
    // keep them in conversion output and in the later whole-sentence query.
    // Unknown text, opening delimiters, operators and line breaks stay significant.
    let stem = rest.trim_end_matches(|ch| {
        matches!(
            ch,
            '.' | ','
                | '!'
                | '?'
                | '。'
                | '、'
                | '．'
                | '，'
                | '！'
                | '？'
                | '…'
                | '‥'
                | '\''
                | '"'
                | '’'
                | '”'
                | ')'
                | ']'
                | '）'
                | '］'
                | '」'
                | '』'
                | '】'
                | '〉'
                | '》'
        )
    });
    stem.len() != rest.len() && !stem.is_empty() && matches_authored_tail(prefix, stem)
}

fn matches_authored_tail(prefix: &str, rest: &str) -> bool {
    if vocabulary().continuations().any(|(context, sentences)| {
        prefix.starts_with(context)
            && sentences.iter().any(|text| {
                text.strip_prefix(prefix)
                    .is_some_and(|tail| tail.starts_with(rest))
            })
    }) {
        return true;
    }
    // Only the comparison may recognize a Word's existing Katakana alias.
    // Keep the adopted spelling in output and avoid choosing a canonical
    // homophone: compare each alias against the authored sentence itself.
    if !prefix.chars().any(|ch| matches!(ch, 'ァ'..='ヶ')) {
        return false;
    }
    let mut aliases = WrittenAliases::new(prefix);
    vocabulary().continuations().any(|(context, sentences)| {
        sentences.iter().any(|text| {
            // The tail must occur verbatim after the matched prefix. Reject
            // unrelated sentences before doing any alias resolution.
            text.contains(rest)
                && aliases.strip(text).is_some_and(|tail| {
                    text[..text.len() - tail.len()].starts_with(context) && tail.starts_with(rest)
                })
        })
    })
}

/// All sentences in one comparison see the same prefix. Its remaining byte
/// length identifies a position. Cache only the possible dictionary readings
/// at that position, including misses, and discard them after this lookup.
struct WrittenAliases<'a> {
    prefix: &'a str,
    by_position: HashMap<usize, Vec<&'static Reading>>,
}

impl<'a> WrittenAliases<'a> {
    fn new(prefix: &'a str) -> Self {
        Self {
            prefix,
            by_position: HashMap::new(),
        }
    }

    fn strip<'t>(&mut self, mut text: &'t str) -> Option<&'t str> {
        let mut prefix = self.prefix;
        while !prefix.is_empty() {
            let ch = text.chars().next()?;
            if prefix.starts_with(ch) {
                text = &text[ch.len_utf8()..];
                prefix = &prefix[ch.len_utf8()..];
                continue;
            }
            let choices = self.by_position.entry(prefix.len()).or_insert_with(|| {
                // As in conversion, never split a longer recognized form to
                // rescue a shorter alias. Keep homophones in catalog order.
                let Some(length) = known_written_prefix_len(prefix) else {
                    return Vec::new();
                };
                let written = &prefix[..length];
                vocabulary()
                    .readings()
                    .iter()
                    .filter(|entry| {
                        entry.kind == EntryKind::Word
                            && entry.reading.len() == length
                            && written.chars().eq(entry.reading.chars().map(katakana_char))
                    })
                    .collect()
            });
            let entry = choices.iter().find(|entry| text.starts_with(&entry.text))?;
            text = &text[entry.text.len()..];
            prefix = &prefix[entry.reading.len()..];
        }
        Some(text)
    }
}

fn is_line_boundary(ch: char) -> bool {
    matches!(
        ch,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

fn composition_kana(seed: &str) -> String {
    // Shift+Space separates romaji words, not words in the converted Japanese text.
    // Line boundaries are different: never join two lines to manufacture a
    // dictionary word or an authored sentence. Preserve CRLF as two scalars too.
    let mut output = String::new();
    let mut start = 0;
    for (offset, ch) in seed.char_indices().filter(|(_, ch)| ch.is_whitespace()) {
        output.push_str(&romaji_to_hiragana(&seed[start..offset]));
        if is_line_boundary(ch) {
            output.push(ch);
        }
        start = offset + ch.len_utf8();
    }
    output.push_str(&romaji_to_hiragana(&seed[start..]));
    output
}

/// Complete the final reading after known dictionary words and particles. Never
/// scan through an arbitrary unknown prefix looking for an unrelated dictionary suffix.
fn word_completions(seed: &str) -> Vec<(String, crate::ime::candidate_mix::CandidateKind)> {
    word_completions_with_limit(seed, 4, false)
}

/// Source two existing sentences only when one unambiguous whole-reading Word
/// corrects a greedy split into a different word. Extending an already correct
/// written prefix, competing root words and unfinished consonant probes retain
/// their existing pagination. The mixer must also verify both actual rows.
pub(crate) fn root_correction_continuations(seed: &str) -> Option<Vec<String>> {
    use crate::ime::candidate_mix::CandidateKind;
    if seed.chars().count() > 256 {
        return None;
    }
    let kana = composition_kana(seed);
    if kana.is_empty() || kana.chars().any(|ch| ch.is_ascii_alphabetic()) {
        return None;
    }
    let (_, segmented_word) = conversion_prefix(&kana)?;
    let (word, kind) = word_completions(seed).into_iter().next()?;
    if kind != CandidateKind::Word || word.starts_with(segmented_word) {
        return None;
    }
    let mut roots = vocabulary().readings().iter().filter(|entry| {
        entry.kind == EntryKind::Word && entry.reading != kana && entry.reading.starts_with(&kana)
    });
    if roots.next()?.text != word || roots.any(|entry| entry.text != word) {
        return None;
    }
    let (_, values) = vocabulary()
        .continuations()
        .find(|(context, _)| *context == word)?;
    (values.len() >= 2
        && values
            .iter()
            .take(2)
            .all(|text| text.len() > word.len() && text.starts_with(&word)))
    .then(|| values[..2].to_vec())
}

/// Verify a complete conversion that has progressed past a known Word context.
/// The first two authored choices must both continue the entire converted span;
/// a single compatible branch or an unfinished consonant is not a pair.
pub(crate) fn authored_progress_continuations(
    seed: &str,
    progress: &str,
) -> Option<&'static [String]> {
    if seed.chars().count() > super::draft::LOCAL_TAIL_CHARS
        || progress.chars().any(|ch| ch.is_ascii_alphabetic())
    {
        return None;
    }
    let (_, values) = vocabulary().continuations().find(|(context, values)| {
        context.len() < progress.len()
            && progress.starts_with(context)
            && is_dictionary_word(context)
            && values.len() >= 2
            && values[0] != values[1]
            && values[..2]
                .iter()
                .all(|text| text.len() > progress.len() && text.starts_with(progress))
    })?;
    // A caller's displayed row alone cannot establish conversion provenance.
    // Keep unknown text, line boundaries and the original decoder semantics.
    (convert_segments(&composition_kana(seed)) == progress).then_some(values)
}

/// A unique whole Word can finish a final long vowel without changing the
/// preceding greedy conversion. This is separate from root correction and
/// authored progress: neither older pagination policy is broadened.
pub(crate) fn authored_vowel_completion(
    seed: &str,
    progress: &str,
) -> Option<(&'static str, &'static [String])> {
    use crate::ime::candidate_mix::CandidateKind;
    if seed.chars().count() > super::draft::LOCAL_TAIL_CHARS || seed.chars().any(is_line_boundary) {
        return None;
    }
    let kana = composition_kana(seed);
    if kana.chars().any(|ch| ch.is_ascii_alphabetic()) {
        return None;
    }
    let (consumed, stem) = conversion_prefix(&kana)?;
    let rest = &kana[consumed..];
    if rest.is_empty()
        || !is_dictionary_word(stem)
        || progress.strip_prefix(stem) != Some(rest)
        || convert_segments(&kana) != progress
    {
        return None;
    }
    let last = kana.chars().next_back()?;
    let mut roots = vocabulary().readings().iter().filter(|entry| {
        entry.kind == EntryKind::Word && entry.reading != kana && entry.reading.starts_with(&kana)
    });
    let first = roots.next()?;
    let word = first.text.as_str();
    let mut lengthens = completes_long_vowel(last, first.reading.strip_prefix(&kana)?);
    for entry in roots {
        if entry.text != word {
            return None;
        }
        lengthens |= completes_long_vowel(last, entry.reading.strip_prefix(&kana)?);
    }
    if !lengthens
        || word.len() <= stem.len()
        || !word.starts_with(stem)
        || !word_completions(seed)
            .first()
            .is_some_and(|(text, kind)| text == word && *kind == CandidateKind::Word)
    {
        return None;
    }
    let (_, values) = vocabulary()
        .continuations()
        .find(|(context, _)| *context == word)?;
    (values.len() >= 2
        && values[0] != values[1]
        && values[..2]
            .iter()
            .all(|text| text.len() > word.len() && text.starts_with(word)))
    .then_some((word, values))
}

fn completes_long_vowel(last: char, suffix: &str) -> bool {
    // Reuse the converter's vowel columns and single-Kana aliases. A nasal,
    // sokuon or a newly introduced syllable is not a long-vowel completion.
    let mut extra = suffix.chars();
    let Some(extra_vowel) = extra.next() else {
        return false;
    };
    if extra.next().is_some() || matches!(last, 'っ' | 'ん') {
        return false;
    }
    let vowel = ROWS
        .iter()
        .find_map(|(_, row)| row.chars().position(|ch| ch == last))
        .map(|column| b"aiueo"[column])
        .or_else(|| {
            SPECIAL.iter().find_map(|(romaji, kana)| {
                kana.chars()
                    .eq(std::iter::once(last))
                    .then(|| romaji.as_bytes().last().copied())
                    .flatten()
                    .filter(|vowel| b"aiueo".contains(vowel))
            })
        });
    matches!(
        (vowel, extra_vowel),
        (Some(b'a'), 'あ')
            | (Some(b'i' | b'e'), 'い')
            | (Some(b'u' | b'o'), 'う')
            | (Some(b'e'), 'え')
            | (Some(b'o'), 'お')
    )
}

/// Reserve sentence capacity for one unique whole Word missing only final ん.
/// This does not reinterpret a typed nasal or alter the greedy conversion;
/// root correction, authored progress and long-vowel proofs remain separate.
/// An independent authored pair for the stem establishes its context family.
pub(crate) fn authored_nasal_completion(
    seed: &str,
    progress: &str,
) -> Option<(&'static str, &'static [String])> {
    use crate::ime::candidate_mix::CandidateKind;
    if seed.chars().count() > super::draft::LOCAL_TAIL_CHARS || seed.chars().any(is_line_boundary) {
        return None;
    }
    let kana = composition_kana(seed);
    if kana.chars().any(|ch| ch.is_ascii_alphabetic())
        || kana.ends_with('ん')
        || kana.ends_with('っ')
    {
        return None;
    }
    let (consumed, stem) = conversion_prefix(&kana)?;
    let rest = &kana[consumed..];
    if rest.is_empty()
        || !is_dictionary_word(stem)
        || progress.strip_prefix(stem) != Some(rest)
        || convert_segments(&kana) != progress
    {
        return None;
    }
    // A dictionary stem alone cannot establish an authored continuation family.
    // Retain its older pagination without two real stem continuations.
    let (_, stem_values) = vocabulary()
        .continuations()
        .find(|(context, _)| *context == stem)?;
    if stem_values.len() < 2
        || stem_values[0] == stem_values[1]
        || !stem_values[..2]
            .iter()
            .all(|text| text.len() > stem.len() && text.starts_with(stem))
    {
        return None;
    }
    let mut roots = vocabulary().readings().iter().filter(|entry| {
        entry.kind == EntryKind::Word && entry.reading != kana && entry.reading.starts_with(&kana)
    });
    let first = roots.next()?;
    let word = first.text.as_str();
    if first.reading.strip_prefix(&kana) != Some("ん")
        || roots.any(|entry| entry.text != word || entry.reading.strip_prefix(&kana) != Some("ん"))
        || word.len() <= stem.len()
        || !word.starts_with(stem)
        || !word_completions(seed)
            .first()
            .is_some_and(|(text, kind)| text == word && *kind == CandidateKind::Word)
    {
        return None;
    }
    let (_, values) = vocabulary()
        .continuations()
        .find(|(context, _)| *context == word)?;
    (values.len() >= 2
        && values[0] != values[1]
        && values[..2]
            .iter()
            .all(|text| text.len() > word.len() && text.starts_with(word)))
    .then_some((word, values))
}

/// One unconverted whole-reading root may retain a unique shorter Word's pair
/// when a real, longer same-family compound competes for its existing slots.
/// This does not complete arbitrary nasal fragments or manufacture candidates.
pub(crate) fn authored_short_nasal_parent(
    seed: &str,
) -> Option<(&'static str, [String; 2], Vec<String>)> {
    if seed.chars().count() > super::draft::LOCAL_TAIL_CHARS || seed.chars().any(is_line_boundary) {
        return None;
    }
    let kana = composition_kana(seed);
    if convert_segments(&kana) != kana {
        return None;
    }
    let (word, values) = short_nasal_parent_in(vocabulary(), &kana, &word_completions(seed))?;
    Some((word, [kana.clone(), hiragana_to_katakana(&kana)], values))
}

fn short_nasal_parent_in<'a>(
    lexicon: &'a Lexicon,
    kana: &str,
    published: &[(String, crate::ime::candidate_mix::CandidateKind)],
) -> Option<(&'a str, Vec<String>)> {
    use crate::ime::candidate_mix::CandidateKind;
    if kana.is_empty()
        || kana.chars().count() > super::draft::LOCAL_TAIL_CHARS
        || !kana.chars().all(|ch| ('ぁ'..='ゖ').contains(&ch))
        || kana.ends_with(['ん', 'っ'])
    {
        return None;
    }
    let completed = format!("{kana}ん");
    let mut parents = lexicon
        .readings()
        .iter()
        .filter(|entry| entry.kind == EntryKind::Word && entry.reading == completed);
    let parent = parents.next()?;
    let word = parent.text.as_str();
    if !word
        .chars()
        .all(|ch| matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'))
        || parents.any(|entry| entry.text != word)
    {
        return None;
    }
    let strict_compound = |entry: &crate::lexicon::Reading| {
        entry.kind == EntryKind::Word
            && entry.reading.len() > completed.len()
            && entry.reading.starts_with(&completed)
            && entry.text.len() > word.len()
            && entry.text.starts_with(word)
    };
    let mut competing_compound = false;
    for entry in lexicon
        .readings()
        .iter()
        .filter(|entry| entry.kind == EntryKind::Word && entry.reading.starts_with(kana))
    {
        if entry.reading == completed && entry.text == word {
            continue;
        }
        if !strict_compound(entry) {
            return None;
        }
        competing_compound = true;
    }
    if !competing_compound {
        return None;
    }
    // These must be the real primary Word completions, not an inferred or
    // spare-slot/backfill Word that cannot fit the unchanged two-Word quota.
    let mut words = published
        .iter()
        .filter(|(_, kind)| *kind == CandidateKind::Word);
    let (first, _) = words.next()?;
    let (second, _) = words.next()?;
    if second != word
        || !lexicon
            .readings()
            .iter()
            .any(|entry| entry.text == *first && strict_compound(entry))
    {
        return None;
    }
    let (_, values) = lexicon
        .continuations()
        .find(|(context, _)| *context == word)?;
    (values.len() >= 2
        && values[0] != values[1]
        && values[..2]
            .iter()
            .all(|text| text.len() > word.len() && text.starts_with(word)))
    .then(|| (word, values[..2].to_vec()))
}

#[cfg(test)]
mod short_nasal_parent_tests {
    use super::*;
    use crate::ime::candidate_mix::CandidateKind;

    #[test]
    fn short_nasal_parent_requires_unique_whole_source_real_compound_pair_and_first_two_words() {
        let base = serde_json::json!({
            "format_version": 1, "language": "ja",
            "readings": [
                {"reading":"げんかんまっと", "text":"玄関マット", "kind":"word"},
                {"reading":"げんかん", "text":"玄関", "kind":"word"}
            ],
            "continuations": [["玄関", ["玄関で待っています。", "玄関の靴をそろえてください。"]]]
        });
        let published = vec![
            ("玄関マット".into(), CandidateKind::Word),
            ("玄関".into(), CandidateKind::Word),
        ];
        let source = |value: &serde_json::Value| Lexicon::from_json(&value.to_string()).unwrap();
        let lexicon = source(&base);
        assert_eq!(
            short_nasal_parent_in(&lexicon, "げんか", &published),
            Some((
                "玄関",
                vec![
                    "玄関で待っています。".into(),
                    "玄関の靴をそろえてください。".into()
                ]
            ))
        );
        for kana in [
            "",
            "げんかん",
            "げんかっ",
            "げんかんまっt",
            "ゲンカ",
            "げん\nか",
            "https://げんか",
        ] {
            assert!(
                short_nasal_parent_in(&lexicon, kana, &published).is_none(),
                "{kana:?}"
            );
        }
        let mut cases = Vec::new();
        let mut ambiguous = base.clone();
        ambiguous["readings"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "reading":"げんかん", "text":"原刊", "kind":"word"
            }));
        cases.push(("two distinct complete parent Words", ambiguous));
        let mut unrelated = base.clone();
        unrelated["readings"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "reading":"げんかく", "text":"幻覚", "kind":"word"
            }));
        cases.push(("different whole-root family", unrelated));
        let mut false_compound = base.clone();
        false_compound["readings"][0]["text"] = serde_json::json!("別のマット");
        cases.push((
            "reading extension without written extension",
            false_compound,
        ));
        let mut false_reading = base.clone();
        false_reading["readings"][0]["reading"] = serde_json::json!("げんかまっと");
        cases.push((
            "written extension without parent reading extension",
            false_reading,
        ));
        let mut no_compound = base.clone();
        no_compound["readings"].as_array_mut().unwrap().remove(0);
        cases.push(("no competing compound", no_compound));
        let mut no_word_parent = base.clone();
        no_word_parent["readings"][1]["kind"] = serde_json::json!("sentence");
        cases.push(("parent is not a Word source", no_word_parent));
        let mut one_author = base.clone();
        one_author["continuations"][0][1]
            .as_array_mut()
            .unwrap()
            .pop();
        cases.push(("only one own author", one_author));
        let mut wrong_author = base.clone();
        wrong_author["continuations"][0][1][1] = serde_json::json!("別の文です。");
        // Such a source is rejected by the public schema before this proof.
        assert!(Lexicon::from_json(&wrong_author.to_string()).is_err());
        for (name, value) in cases {
            assert!(
                short_nasal_parent_in(&source(&value), "げんか", &published).is_none(),
                "{name}"
            );
        }
        // U+4DC0 is an I Ching symbol between the two Han ranges. Keep every
        // other source/published field coherent so only the Han proof rejects it.
        let mut non_han_parent = base.clone();
        non_han_parent["readings"][0]["text"] = serde_json::json!("玄䷀マット");
        non_han_parent["readings"][1]["text"] = serde_json::json!("玄䷀");
        non_han_parent["continuations"] = serde_json::json!([[
            "玄䷀",
            ["玄䷀で待っています。", "玄䷀の靴をそろえてください。"]
        ]]);
        assert!(
            short_nasal_parent_in(
                &source(&non_han_parent),
                "げんか",
                &[
                    ("玄䷀マット".into(), CandidateKind::Word),
                    ("玄䷀".into(), CandidateKind::Word),
                ]
            )
            .is_none()
        );
        for rows in [
            vec![("玄関マット".into(), CandidateKind::Word)],
            vec![
                ("玄関".into(), CandidateKind::Word),
                ("玄関マット".into(), CandidateKind::Word),
            ],
            vec![
                ("玄関マット".into(), CandidateKind::Word),
                ("別物".into(), CandidateKind::Word),
                ("玄関".into(), CandidateKind::Word),
            ],
            vec![
                ("玄関マット".into(), CandidateKind::Sentence),
                ("玄関".into(), CandidateKind::Word),
            ],
            vec![
                ("玄関マット".into(), CandidateKind::Word),
                ("玄関".into(), CandidateKind::Sentence),
            ],
        ] {
            assert!(
                short_nasal_parent_in(&lexicon, "げんか", &rows).is_none(),
                "{rows:?}"
            );
        }
    }
}

/// Additional words may fill unused mixed-list slots, without replacing the
/// primary four completions or changing authored sentence weights.
pub(crate) fn word_completion_backfill(
    seed: &str,
) -> Vec<(String, crate::ime::candidate_mix::CandidateKind)> {
    word_completions_with_limit(seed, crate::ime::candidate_mix::PAGE_SIZE * 2, true)
}

/// Retain a unique two-Kana parent Word in the final spare completion slot.
/// This only compares an already supplied compound; it creates no new query,
/// conversion, authored sentence, score or primary completion.
pub(crate) fn short_word_backfill(seed: &str, last_word: &str) -> Option<&'static str> {
    short_word_backfill_in(vocabulary(), seed, last_word)
}

fn short_word_backfill_in<'a>(
    lexicon: &'a Lexicon,
    seed: &str,
    last_word: &str,
) -> Option<&'a str> {
    if seed.is_empty()
        || !seed.chars().all(|ch| {
            ch.is_ascii_alphabetic() || ('ぁ'..='ゖ').contains(&ch) || ('ァ'..='ヶ').contains(&ch)
        })
    {
        return None;
    }
    let composed = composition_kana(seed);
    let mut chars = composed.chars();
    let first = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    // Compare a single existing Katakana alias without altering the converter
    // or manufacturing any backfill candidates for that spelling.
    let first = if ('ァ'..='ヶ').contains(&first) {
        char::from_u32(first as u32 - 0x60)?
    } else {
        first
    };
    if !('ぁ'..='ゖ').contains(&first) {
        return None;
    }
    let prefix = first.to_string();
    let mut parents = Vec::new();
    let mut compound_heads = Vec::new();
    // One bounded catalog scan, not a user-input cache. Only this same-reading
    // family is retained; a pair of aliases for one text is not an ambiguity.
    for entry in lexicon.readings() {
        if entry.kind != EntryKind::Word
            || !entry.reading.starts_with(&prefix)
            || !entry.reading.chars().all(|ch| ('ぁ'..='ゖ').contains(&ch))
        {
            continue;
        }
        if entry.text == last_word {
            if let Some((third, _)) = entry.reading.char_indices().nth(2) {
                compound_heads.push(&entry.reading[..third]);
            }
        } else if entry.reading.chars().count() == 2
            && entry.text.len() < last_word.len()
            && last_word.starts_with(&entry.text)
        {
            parents.push((entry.reading.as_str(), entry.text.as_str()));
        }
    }
    let mut selected = None;
    for (reading, text) in parents {
        if compound_heads.contains(&reading) {
            if selected.is_some_and(|previous| previous != text) {
                return None;
            }
            selected = Some(text);
        }
    }
    selected
}

fn word_completions_with_limit(
    seed: &str,
    limit: usize,
    prefer_authored_probes: bool,
) -> Vec<(String, crate::ime::candidate_mix::CandidateKind)> {
    use crate::ime::candidate_mix::CandidateKind;
    if seed.len() < 2 || seed.chars().count() > 256 {
        return Vec::new();
    }
    let kana = composition_kana(seed);
    // A completed Kana reading (including terminal n) keeps dictionary order.
    // Only the spare-slot path may prioritize an unfinished syllable's probes.
    let prefer_authored_probes =
        prefer_authored_probes && kana.ends_with(|ch: char| ch.is_ascii_alphabetic());
    let mut queries = vec![kana.clone()];
    // Trailing reading separators do not end a draft or its unfinished
    // syllable's completions. Probe before them, never across a line boundary.
    let reading = seed.trim_end_matches(|ch: char| ch.is_whitespace() && !is_line_boundary(ch));
    if reading.ends_with(|ch: char| {
        ch.is_ascii_alphabetic() && !"aiueo".contains(ch.to_ascii_lowercase())
    }) {
        queries.extend(
            ['a', 'i', 'u', 'e', 'o']
                .into_iter()
                .map(|vowel| composition_kana(&format!("{reading}{vowel}"))),
        );
    }
    let mut offset = 0;
    let mut prefix = String::new();
    let mut output = Vec::new();
    while offset < kana.len() {
        let rest = &kana[offset..];
        let authored_tail = is_authored_tail(&prefix, rest);
        let earlier_completions = output.len();
        let tails = queries
            .iter()
            .filter_map(|query| query.strip_prefix(&kana[..offset]))
            .filter(|tail| !tail.is_empty());
        let initial = rest
            .chars()
            .next()
            .filter(|&first| tails.clone().all(|tail| tail.starts_with(first)));
        // Resolve at most five probes once per depth, not once per dictionary
        // entry. Prefer the branch compatible with this whole authored prefix;
        // unrelated new words must not crowd out that branch's longer words.
        // Never promote deeper splits or change primary completions/weights.
        let preferred_tails: Vec<_> = if prefer_authored_probes && queries.len() > 1 {
            queries[1..]
                .iter()
                .filter_map(|query| query.strip_prefix(&kana[..offset]))
                .filter(|tail| !tail.is_empty() && is_authored_tail(&prefix, tail))
                .collect()
        } else {
            Vec::new()
        };
        let passes: &[bool] = if preferred_tails.is_empty() {
            &[false]
        } else {
            &[true, false]
        };
        for (reading, word) in passes.iter().flat_map(|preferred| {
            kanji(initial).filter(|(reading, _)| {
                preferred_tails.iter().any(|tail| reading.starts_with(tail)) == *preferred
            })
        }) {
            if (reading != rest || offset > 0)
                && tails.clone().any(|tail| {
                    reading.starts_with(tail)
                        // Protect exact short-word substitutions for vowel
                        // probes as well as completed Kana tails.
                        && !(reading == tail && word != tail && is_authored_tail(&prefix, tail))
                })
            {
                let text = format!("{prefix}{word}");
                // A deeper split must not extend an already completable word
                // by reinterpreting its tail (準備中 -> 準備中央). Keep other
                // ambiguities and all homophones at the same reading depth.
                if output[..earlier_completions]
                    .iter()
                    .any(|(existing, kind)| {
                        *kind == CandidateKind::Word
                            && text != *existing
                            && text.starts_with(existing)
                    })
                {
                    continue;
                }
                if !output.iter().any(|(value, _)| value == &text) {
                    output.push((
                        text,
                        if is_dictionary_word(word) {
                            CandidateKind::Word
                        } else {
                            CandidateKind::Sentence
                        },
                    ));
                    if output.len() == limit {
                        return output;
                    }
                }
            }
        }
        if let Some((length, word)) = conversion_prefix(rest) {
            // Stop only an actual dictionary split of the authored tail.
            // Particles and genuine partial-word completions must still work
            // (e.g. 準備ができ -> 準備ができれば alongside the authored sentence).
            if authored_tail {
                break;
            }
            prefix.push_str(word);
            offset += length;
        } else {
            let ch = rest.chars().next().unwrap();
            if !matches!(
                ch,
                'は' | 'を' | 'が' | 'に' | 'で' | 'と' | 'も' | 'へ' | 'の' | '\u{3400}'
                    ..='\u{9fff}'
            ) {
                break;
            }
            prefix.push(ch);
            offset += ch.len_utf8();
        }
    }
    output
}

/// Keep a recognized written word whole before converting the next reading.
/// A longer phonetic match still wins, and ties preserve the dictionary's
/// existing first variant (including pack homophones and pure Kana words).
fn conversion_prefix(rest: &str) -> Option<(usize, &str)> {
    let phonetic = kanji(Some(rest.chars().next()?))
        .rev()
        .filter(|(reading, _)| rest.starts_with(reading))
        .max_by_key(|(reading, _)| reading.len());
    if let Some(length) = known_written_prefix_len(rest)
        && phonetic.is_none_or(|(reading, _)| length > reading.len())
    {
        return Some((length, &rest[..length]));
    }
    phonetic.map(|(reading, word)| (reading.len(), word))
}

fn known_written_prefix_len(text: &str) -> Option<usize> {
    written_prefix_index().longest_prefix_len(text)
}

struct WrittenPrefixIndex {
    forms: HashSet<String>,
    byte_lengths: Vec<usize>,
}

impl WrittenPrefixIndex {
    fn from_lexicon(lexicon: &Lexicon) -> Self {
        let forms: HashSet<String> = lexicon
            .readings()
            .iter()
            .filter(|entry| entry.kind == EntryKind::Word)
            .flat_map(|entry| [entry.text.clone(), hiragana_to_katakana(&entry.reading)])
            .collect();
        let mut byte_lengths: Vec<_> = forms.iter().map(String::len).collect();
        byte_lengths.sort_unstable_by(|a, b| b.cmp(a));
        byte_lengths.dedup();
        Self {
            forms,
            byte_lengths,
        }
    }

    fn longest_prefix_len(&self, text: &str) -> Option<usize> {
        self.byte_lengths.iter().copied().find(|&length| {
            text.get(..length)
                .is_some_and(|prefix| self.forms.contains(prefix))
        })
    }
}

fn written_prefix_index() -> &'static WrittenPrefixIndex {
    static INDEX: OnceLock<WrittenPrefixIndex> = OnceLock::new();
    // Only immutable startup catalog forms enter this index, never typed text.
    // Resolve active vocabulary here so optional packs obey the existing
    // initialize-before-engine contract; do not freeze a builtin-only index.
    INDEX.get_or_init(|| WrittenPrefixIndex::from_lexicon(vocabulary()))
}

#[cfg(test)]
fn known_written_prefix_len_linear(lexicon: &Lexicon, text: &str) -> Option<usize> {
    lexicon
        .readings()
        .iter()
        .filter(|entry| entry.kind == EntryKind::Word)
        .flat_map(|entry| {
            [
                text.starts_with(&entry.text).then_some(entry.text.len()),
                text.get(..entry.reading.len())
                    .filter(|prefix| prefix.chars().eq(entry.reading.chars().map(katakana_char)))
                    .map(str::len),
            ]
        })
        .flatten()
        .max()
}

#[cfg(test)]
mod written_prefix_index_tests {
    use super::*;

    fn check_active(lexicon: &Lexicon, text: &str) {
        assert_eq!(
            known_written_prefix_len(text),
            known_written_prefix_len_linear(lexicon, text),
            "written prefix for {text:?}"
        );
    }

    #[test]
    fn cached_prefix_matches_linear_for_active_forms_unicode_cuts_and_line_suffixes() {
        let lexicon = vocabulary();
        for entry in lexicon.readings() {
            let katakana = hiragana_to_katakana(&entry.reading);
            for text in [entry.text.as_str(), entry.reading.as_str(), &katakana] {
                for end in text
                    .char_indices()
                    .map(|(offset, _)| offset)
                    .chain([text.len()])
                {
                    check_active(lexicon, &text[..end]);
                }
                for suffix in [
                    "wo", "が", "。", "🙂", "\n", "\r", "\u{b}", "\u{c}", "\u{85}", "\u{2028}",
                    "\u{2029}",
                ] {
                    check_active(lexicon, &format!("{text}{suffix}"));
                }
            }
        }
        for text in [
            "",
            " ",
            "\t",
            "🙂仮名",
            "ﾆﾎﾝｺﾞ",
            "e\u{301}",
            "Ωカナ",
            "İ日本語",
            "日本語\u{200b}",
            "https://example.invalid/日本語",
            "未登録\n日本語",
            "\u{3040}カナ",
            "\u{3097}カナ",
        ] {
            check_active(lexicon, text);
        }
    }

    // Independent full scan for the strict-longer rule and phonetic ties.
    fn conversion_with_written<'a>(
        lexicon: &'a Lexicon,
        text: &'a str,
        written: Option<usize>,
    ) -> Option<(usize, &'a str)> {
        let phonetic = lexicon
            .readings()
            .iter()
            .rev()
            .filter(|entry| text.starts_with(&entry.reading))
            .max_by_key(|entry| entry.reading.len());
        if let Some(length) = written
            && phonetic.is_none_or(|entry| length > entry.reading.len())
        {
            return Some((length, &text[..length]));
        }
        phonetic.map(|entry| (entry.reading.len(), entry.text.as_str()))
    }

    #[test]
    fn indexed_phonetic_matches_preserve_longest_match_and_first_variant() {
        let catalog = vocabulary();
        for entry in catalog.readings() {
            let continued = format!("{}の続き", entry.reading);
            let text = continued.as_str();
            assert_eq!(
                conversion_prefix(text),
                conversion_with_written(catalog, text, known_written_prefix_len(text)),
                "{text:?}"
            );
        }
    }

    #[test]
    fn synthetic_word_forms_exclude_sentence_and_extra_hiragana_without_changing_ties() {
        let lexicon = Lexicon::from_json(
            r#"{
                "format_version": 1,
                "language": "ja",
                "readings": [
                    {"reading":"かな","text":"仮名","kind":"word"},
                    {"reading":"かな","text":"佳名","kind":"word"},
                    {"reading":"かなもの","text":"仮名物","kind":"word"},
                    {"reading":"どうおん","text":"かな","kind":"word"},
                    {"reading":"いれもの","text":"かなかた","kind":"word"},
                    {"reading":"ひらがな","text":"漢字表記","kind":"word"},
                    {"reading":"ぶんしょう","text":"文章です。","kind":"sentence"},
                    {"reading":"かな","text":"文章かなです。","kind":"sentence"}
                ]
            }"#,
        )
        .unwrap();
        let index = WrittenPrefixIndex::from_lexicon(&lexicon);
        for entry in lexicon.readings() {
            let katakana = hiragana_to_katakana(&entry.reading);
            for text in [entry.text.as_str(), entry.reading.as_str(), &katakana] {
                for suffix in ["", "が", "\n", "🙂"] {
                    let query = format!("{text}{suffix}");
                    assert_eq!(
                        index.longest_prefix_len(&query),
                        known_written_prefix_len_linear(&lexicon, &query),
                        "{query:?}"
                    );
                }
            }
        }
        assert!(index.forms.contains("仮名"));
        assert!(index.forms.contains("佳名"));
        assert!(index.forms.contains("カナ"));
        // Hiragana is admitted only when it is itself a Word's written text.
        assert!(index.forms.contains("かな"));
        assert!(!index.forms.contains("ひらがな"));
        assert_eq!(index.longest_prefix_len("ひらがな"), None);
        for text in ["文章です。", "ぶんしょう", "ブンショウ", "文章かなです。"]
        {
            assert!(!index.forms.contains(text));
            assert_eq!(index.longest_prefix_len(text), None);
        }
        for (text, expected) in [
            ("かな", ("かな".len(), "仮名")),
            ("かなもの", ("かなもの".len(), "仮名物")),
            ("かなかた", ("かなかた".len(), "かなかた")),
            ("仮名物が", ("仮名物".len(), "仮名物")),
            ("カナモノが", ("カナモノ".len(), "カナモノ")),
        ] {
            let linear = conversion_with_written(
                &lexicon,
                text,
                known_written_prefix_len_linear(&lexicon, text),
            );
            let cached = conversion_with_written(&lexicon, text, index.longest_prefix_len(text));
            assert_eq!(cached, linear, "{text}");
            assert_eq!(cached, Some(expected), "{text}");
        }
    }

    #[test]
    fn cached_index_is_reused_and_bounded_only_by_catalog_word_forms() {
        let lexicon = vocabulary();
        let index = written_prefix_index();
        assert!(std::ptr::eq(index, written_prefix_index()));
        let words: Vec<_> = lexicon
            .readings()
            .iter()
            .filter(|entry| entry.kind == EntryKind::Word)
            .collect();
        assert!(index.forms.len() <= words.len() * 2);
        let payload: usize = index.forms.iter().map(String::len).sum();
        let catalog_bound: usize = words
            .iter()
            .map(|entry| entry.text.len() + entry.reading.len())
            .sum();
        assert!(payload <= catalog_bound);
        assert!(index.byte_lengths.len() <= index.forms.len());
        assert!(index.byte_lengths.windows(2).all(|pair| pair[0] > pair[1]));
        for text in &index.forms {
            assert!(words.iter().any(|entry| {
                entry.text == *text || hiragana_to_katakana(&entry.reading) == *text
            }));
            assert!(index.byte_lengths.contains(&text.len()));
        }
        for &length in &index.byte_lengths {
            assert!(index.forms.iter().any(|form| form.len() == length));
        }
        let before = (index.forms.len(), index.byte_lengths.len(), payload);
        for text in ["not-a-catalog-key", "用户临时草稿🙂", "\n", "カタカナxyz"] {
            check_active(lexicon, text);
        }
        assert_eq!(
            before,
            (
                index.forms.len(),
                index.byte_lengths.len(),
                index.forms.iter().map(String::len).sum::<usize>(),
            )
        );
        assert!(std::ptr::eq(index, written_prefix_index()));
    }
}

#[cfg(test)]
mod completion_tests {
    use super::*;

    #[test]
    fn written_aliases_reuse_lookups_but_choose_each_sentences_own_homophone() {
        let mut aliases = WrittenAliases::new("カンジのカクニン");
        assert_eq!(aliases.strip("完全に別の文章"), None);
        assert_eq!(aliases.strip("漢字の確認です"), Some("です"));
        assert_eq!(aliases.strip("感じの確認中です"), Some("中です"));
        assert_eq!(aliases.strip("カンジの確認済み"), Some("済み"));
        assert_eq!(aliases.strip("漢字の\n確認"), None);
        assert_eq!(aliases.strip("感じの別の単語"), None);
        assert_eq!(aliases.strip("漢字の確認です"), Some("です"));
        assert_eq!(aliases.by_position.len(), 2);
        assert_eq!(aliases.by_position[&aliases.prefix.len()].len(), 2);

        let mut longest = WrittenAliases::new("ニホンゴ");
        assert_eq!(longest.strip("日本ゴを"), None);
        assert_eq!(longest.strip("日本語を"), Some("を"));
        let mut unknown = WrittenAliases::new("未登録のヿカナ");
        assert_eq!(unknown.strip("未登録の文字"), None);
        assert_eq!(unknown.strip("未登録の別の文字"), None);
        assert_eq!(unknown.by_position.len(), 1);
        assert!(unknown.by_position.values().all(Vec::is_empty));
    }

    #[test]
    fn written_alias_candidates_match_the_linear_lookup_for_each_dictionary_reading() {
        // The previous matcher consumes identical characters before looking
        // for an alias. A partially identical spelling such as ファイルメイ
        // and ファイル名 is not automatically a whole-word substitution.
        fn linear<'a>(mut text: &'a str, mut prefix: &str) -> Option<&'a str> {
            while !prefix.is_empty() {
                let ch = text.chars().next()?;
                if let Some(suffix) = prefix.strip_prefix(ch) {
                    prefix = suffix;
                    text = &text[ch.len_utf8()..];
                    continue;
                }
                let length = known_written_prefix_len_linear(vocabulary(), prefix)?;
                let word = vocabulary().readings().iter().find(|entry| {
                    entry.kind == EntryKind::Word
                        && entry.reading.len() == length
                        && hiragana_to_katakana(&entry.reading) == prefix[..length]
                        && text.starts_with(&entry.text)
                })?;
                text = &text[word.text.len()..];
                prefix = &prefix[length..];
            }
            Some(text)
        }
        let entries = vocabulary().readings();
        for word in entries.iter().filter(|entry| entry.kind == EntryKind::Word) {
            let alias = hiragana_to_katakana(&word.reading);
            let mut lookup = WrittenAliases::new(&alias);
            let sentence = format!("{}を", word.text);
            // Nonmatching sentences must not disqualify a later matching one.
            assert!(lookup.strip("\n").is_none());
            assert_eq!(lookup.strip(&alias), Some(""));
            assert_eq!(
                lookup.strip(&sentence),
                linear(&sentence, &alias),
                "{alias}: {sentence}"
            );
            let expected: Vec<_> = entries
                .iter()
                .filter(|entry| {
                    entry.kind == EntryKind::Word
                        && entry.reading.len() == alias.len()
                        && alias.chars().eq(entry.reading.chars().map(katakana_char))
                })
                .map(|entry| &entry.text)
                .collect();
            let actual: Vec<_> = lookup.by_position[&alias.len()]
                .iter()
                .map(|entry| &entry.text)
                .collect();
            assert_eq!(actual, expected, "{alias}");
        }
    }

    #[test]
    fn authored_tails_keep_their_spelling_before_closing_punctuation() {
        for (prefix, tail) in [
            ("完了", "した"),
            ("日本語を勉強", "したい"),
            ("カンリョウ", "したら"),
        ] {
            for punctuation in [
                "!", "?", "。", "！？", "、", "，", "…", "。」", "”", ")", "]", "\"", "'",
            ] {
                let rest = format!("{tail}{punctuation}");
                assert!(is_authored_tail(prefix, &rest), "{prefix}{rest}");
                let draft = format!("{prefix}{rest}");
                assert_eq!(convert_segments(&draft), draft);
            }
        }
    }

    #[test]
    fn closing_punctuation_never_hides_unknown_or_control_text() {
        for (prefix, rest) in [
            ("", "した!"),
            ("xyz完了", "した!"),
            ("完了", "した!xyz"),
            ("完了", "した/"),
            ("完了", "した="),
            ("完了", "した_"),
            ("完了", "した()"),
            ("完了", "した\n!"),
            ("完了\n", "した!"),
            ("完了", "!"),
            ("完了", "しt!"),
            ("完了", "したい!"),
        ] {
            assert!(!is_authored_tail(prefix, rest), "{prefix:?}{rest:?}");
        }
        assert_eq!(convert_segments("した!"), "下!");
        assert_eq!(convert_segments("下書き。"), "下書き。");
    }

    #[test]
    fn broad_readings_keep_a_bounded_later_page_in_dictionary_order() {
        let choices = word_completion_backfill("し");
        assert_eq!(
            choices
                .iter()
                .map(|(text, _)| text.as_str())
                .collect::<Vec<_>>(),
            [
                "仕事",
                "失礼します",
                "週末",
                "締め切り",
                "進捗",
                "写真",
                "趣味",
                "植物",
                "質問",
                "詳細",
                "失礼しました",
                "承知しました",
            ]
        );
        assert!(
            choices
                .iter()
                .all(|(_, kind)| { *kind == crate::ime::candidate_mix::CandidateKind::Word })
        );
        assert_eq!(choices.len(), crate::ime::candidate_mix::PAGE_SIZE * 2);
    }

    #[test]
    fn authored_sentences_follow_the_whole_draft_not_only_exact_triggers() {
        for (seed, expected) in [
            ("予定ga", "予定が決まったら連絡します。"),
            ("nihongo wo", "日本語を勉強しています。"),
            ("JYUNBI GADEKI", "準備ができたら連絡します。"),
            ("日本語を勉強して", "日本語を勉強しています。"),
        ] {
            let choices = mixed_candidates(seed);
            assert!(
                choices.iter().any(|(text, _)| text == expected),
                "{seed}: {choices:?}"
            );
        }
        let choices = mixed_candidates("日本語を勉強");
        let study: Vec<_> = choices
            .iter()
            .filter(|(_, kind)| *kind == crate::ime::candidate_mix::CandidateKind::Sentence)
            .map(|(text, _)| text.as_str())
            .collect();
        assert_eq!(
            study,
            ["日本語を勉強しています。", "日本語を勉強したいです。"]
        );
    }

    #[test]
    fn conversion_keeps_line_boundaries_but_joins_reading_separators() {
        assert_eq!(
            composition_kana("nihongo wo benkyou"),
            "にほんごをべんきょう"
        );
        for boundary in [
            "\n", "\r\n", "\u{b}", "\u{c}", "\u{85}", "\u{2028}", "\u{2029}",
        ] {
            let seed = format!("yotei{boundary}ga");
            assert_eq!(composition_kana(&seed), format!("よてい{boundary}が"));
            assert_eq!(
                convert_segments(&composition_kana(&seed)),
                format!("予定{boundary}が")
            );
        }
    }

    #[test]
    fn complete_tail_readings_keep_homophones_after_known_prefixes() {
        for seed in ["私はkanji", "watashihakanji", "私はかんじ"] {
            let choices = word_completions(seed);
            for word in ["私は漢字", "私は感じ"] {
                assert!(
                    choices.iter().any(|(text, kind)| text == word
                        && *kind == crate::ime::candidate_mix::CandidateKind::Word),
                    "{seed}: {choices:?}"
                );
            }
            assert!(choices.len() <= 4);
        }
    }
    #[test]
    fn known_katakana_prefixes_keep_their_spelling_during_completion() {
        for seed in ["ニホンゴwobenky", "ニホンゴ wo benky", "ニホンゴをべんき"] {
            let choices = word_completions(seed);
            assert!(
                choices.iter().any(|(text, _)| text == "ニホンゴを勉強"),
                "{seed}: {choices:?}"
            );
        }
        for seed in [
            "ワカラナイniho",
            "テストniho",
            "ニホンゴxyzniho",
            "ニホンゴ🙂niho",
            "ニホンゴ123niho",
        ] {
            assert!(word_completions(seed).is_empty(), "{seed}");
        }
        assert!(word_completions(&format!("{}benky", "ニ".repeat(252))).is_empty());
    }
    #[test]
    fn incomplete_consonants_and_terminal_n_can_finish_the_last_known_word() {
        for (seed, word) in [
            ("niho", "日本語"),
            ("nihong", "日本語"),
            ("nihon", "日本語"),
            ("watashihanihong", "私は日本語"),
            ("私はniho", "私は日本語"),
            ("nihongo wo benky", "日本語を勉強"),
        ] {
            let choices = word_completions(seed);
            assert!(
                choices.iter().any(|(text, _)| text == word),
                "{seed}: {choices:?}"
            );
            assert!(choices.len() <= 4);
        }
    }
    #[test]
    fn unknown_prefixes_are_not_scanned_for_unrelated_suffix_completions() {
        for seed in ["xyzniho", "https://niho", "foobarniho", "🙂niho"] {
            assert!(word_completions(seed).is_empty(), "{seed}");
        }
        assert!(word_completions(&"あ".repeat(300)).is_empty());
    }
}

// Probe only the final unconverted syllable of the existing conversion. These
// are sentence-prefix queries, never replacement drafts or inferred Kanji.
// Reusing the converted prefix also avoids segmenting the whole draft five times.
fn authored_tail_probes(seed: &str, converted: &str) -> Vec<String> {
    let reading = seed.trim_end_matches(|ch: char| ch.is_whitespace() && !is_line_boundary(ch));
    let raw_prefix = reading.trim_end_matches(|ch: char| ch.is_ascii_alphabetic());
    let converted_prefix = converted.trim_end_matches(|ch: char| ch.is_ascii_alphabetic());
    // Removed reading separators must not join unfinished syllables: s + Space
    // + h leaves an earlier s intact, even though converted ends with "sh".
    // Both lengths describe ASCII suffixes, so this split stays on UTF-8 boundaries.
    let pending_len =
        (reading.len() - raw_prefix.len()).min(converted.len() - converted_prefix.len());
    let (prefix, pending) = converted.split_at(converted.len() - pending_len);
    let (prefix, pending) = if pending.is_empty()
        && reading
            .as_bytes()
            .last()
            .is_some_and(|ch| ch.eq_ignore_ascii_case(&b'n'))
        && !matches!(
            reading
                .as_bytes()
                .iter()
                .rev()
                .nth(1)
                .map(u8::to_ascii_lowercase),
            Some(b'n' | b'x')
        ) {
        // Only a raw single n can still become na/ni/etc. Keep the primary ん
        // unchanged; explicit nn/xn/n'/Kana and dictionary-converted endings
        // cannot be reversed to manufacture a different sentence prefix.
        let Some(prefix) = converted.strip_suffix('ん') else {
            return Vec::new();
        };
        // A complete written dictionary suffix (e.g. すみません) can itself
        // end in ん, including after an adopted prefix. Do not split it again.
        if kanji(None).any(|(_, word)| converted.ends_with(word)) {
            return Vec::new();
        }
        (prefix, "n")
    } else {
        (prefix, pending)
    };
    // Supported syllables need at most three consonants before their last vowel
    // (e.g. lts + u). Earlier unknown text remains part of every prefix query.
    if prefix.is_empty() || pending.is_empty() || pending.len() > 3 {
        return Vec::new();
    }
    ['a', 'i', 'u', 'e', 'o']
        .into_iter()
        .map(|vowel| romaji_to_hiragana(&format!("{pending}{vowel}")))
        .filter(|tail| !tail.chars().any(|ch| ch.is_ascii_alphabetic()))
        .map(|tail| format!("{prefix}{tail}"))
        .collect()
}

pub(crate) fn mixed_candidates(
    seed: &str,
) -> Vec<(String, crate::ime::candidate_mix::CandidateKind)> {
    use crate::ime::candidate_mix::CandidateKind;

    let kana = composition_kana(seed);
    let converted = convert_segments(&kana);
    let mut output = Vec::new();
    // Segmented conversion should be available before the unchanged kana forms.
    if converted != kana {
        output.push((
            converted.clone(),
            if is_dictionary_word(&converted) {
                CandidateKind::Word
            } else {
                CandidateKind::Sentence
            },
        ));
    }
    output.extend(word_completions(seed));
    let probes = if seed.chars().count() <= 256 {
        authored_tail_probes(seed, &converted)
    } else {
        Vec::new()
    };
    let mut sentence_words: Vec<_> = output
        .iter()
        .filter(|(_, kind)| *kind == CandidateKind::Word)
        .map(|(text, _)| text.clone())
        .collect();
    if sentence_words.len() > 1
        && seed.chars().count() <= 256
        && kana.ends_with(|ch: char| ch.is_ascii_alphabetic())
    {
        // A final vowel can finish a whole dictionary word before it finishes a
        // longer completion (souj -> 掃除, rather than 掃除機). Prioritize only
        // its sentence query, never the existing Word rows or conversion.
        // Compare complete readings rather than converting probes to Kanji.
        // Lift only past adjacent longer words in the same reading branch;
        // bas -> バス must not overtake the unrelated 場所 query. Equal-reading
        // homophones keep their order. Unknown prefixes, line boundaries and
        // separated unfinished syllables cannot disappear.
        let complete_readings = authored_tail_probes(seed, &kana);
        if !complete_readings.is_empty() {
            let mut word_readings = vec![Vec::new(); sentence_words.len()];
            for entry in vocabulary()
                .readings()
                .iter()
                .filter(|entry| entry.kind == EntryKind::Word)
            {
                if let Some(index) = sentence_words.iter().position(|word| word == &entry.text) {
                    word_readings[index].push(entry.reading.as_str());
                }
            }
            for index in 1..sentence_words.len() {
                let mut position = index;
                while position > 0
                    // Packs can give one written word multiple readings. An
                    // already complete query stays ahead even if another one
                    // of its aliases is a longer extension of this reading.
                    && !word_readings[position - 1].iter().any(|previous| {
                        complete_readings.iter().any(|probe| probe.as_str() == *previous)
                    })
                    && word_readings[position].iter().any(|reading| {
                        complete_readings
                            .iter()
                            .any(|probe| probe.as_str() == *reading)
                            && word_readings[position - 1].iter().any(|previous| {
                                previous.len() > reading.len() && previous.starts_with(*reading)
                            })
                    })
                {
                    sentence_words.swap(position - 1, position);
                    word_readings.swap(position - 1, position);
                    position -= 1;
                }
            }
        }
    }
    let words = std::iter::once(converted)
        .chain(sentence_words)
        // Primary candidates above remain unchanged; only sentence queries can
        // move. Append pending-syllable queries within the same sentence cap.
        .chain(probes);
    for word in words {
        let mut contexts: Vec<_> = vocabulary()
            .continuations()
            .filter(|(prefix, values)| {
                *prefix == word
                    || (word.starts_with(prefix)
                        && values
                            .iter()
                            .any(|text| text.len() > word.len() && text.starts_with(&word)))
            })
            .collect();
        // Exact triggers retain their priority. Otherwise prefer the longest
        // applicable context; ties preserve the lexicon's authored layer order.
        contexts.sort_by_key(|(prefix, _)| std::cmp::Reverse(prefix.len()));
        for (prefix, values) in contexts {
            for text in values {
                // Match the *whole* progress, never discard an unknown prefix,
                // conflicting tail or a line break to recover a trigger. Exact
                // trigger behavior remains compatible with existing packs.
                if prefix != word && (text.len() <= word.len() || !text.starts_with(&word)) {
                    continue;
                }
                if !output.iter().any(|(existing, _)| existing == text) {
                    if output
                        .iter()
                        .filter(|(_, kind)| *kind == CandidateKind::Sentence)
                        .count()
                        >= 4
                    {
                        return output;
                    }
                    output.push((text.clone(), CandidateKind::Sentence));
                }
            }
        }
        if output
            .iter()
            .filter(|(_, kind)| *kind == CandidateKind::Sentence)
            .count()
            >= 4
        {
            break;
        }
    }
    output
}

// Standard five-vowel rows plus common alternative spellings. The conversion algorithm,
// including terminal n and doubled consonants, is separate from language/LLM dispatch.
const ROWS: &[(&str, &str)] = &[
    ("", "あいうえお"),
    ("k", "かきくけこ"),
    ("g", "がぎぐげご"),
    ("s", "さしすせそ"),
    ("z", "ざじずぜぞ"),
    ("t", "たちつてと"),
    ("d", "だぢづでど"),
    ("n", "なにぬねの"),
    ("h", "はひふへほ"),
    ("b", "ばびぶべぼ"),
    ("p", "ぱぴぷぺぽ"),
    ("m", "まみむめも"),
    ("r", "らりるれろ"),
    ("x", "ぁぃぅぇぉ"),
    ("l", "ぁぃぅぇぉ"),
];
const SPECIAL: &[(&str, &str)] = &[
    ("ltsu", "っ"),
    ("xtsu", "っ"),
    ("ltu", "っ"),
    ("xtu", "っ"),
    ("shi", "し"),
    ("chi", "ち"),
    ("tsu", "つ"),
    ("fu", "ふ"),
    ("ji", "じ"),
    ("sha", "しゃ"),
    ("shu", "しゅ"),
    ("sho", "しょ"),
    ("she", "しぇ"),
    ("cha", "ちゃ"),
    ("chu", "ちゅ"),
    ("cho", "ちょ"),
    ("che", "ちぇ"),
    ("thi", "てぃ"),
    ("ja", "じゃ"),
    ("ju", "じゅ"),
    ("jo", "じょ"),
    ("je", "じぇ"),
    ("jya", "じゃ"),
    ("jyu", "じゅ"),
    ("jyo", "じょ"),
    ("fa", "ふぁ"),
    ("fi", "ふぃ"),
    ("fe", "ふぇ"),
    ("fo", "ふぉ"),
    ("va", "ゔぁ"),
    ("vi", "ゔぃ"),
    ("vu", "ゔ"),
    ("ve", "ゔぇ"),
    ("vo", "ゔぉ"),
    ("ya", "や"),
    ("yu", "ゆ"),
    ("yo", "よ"),
    ("wa", "わ"),
    ("wo", "を"),
    ("wi", "うぃ"),
    ("we", "うぇ"),
    ("ye", "いぇ"),
    ("xn", "ん"),
    ("xya", "ゃ"),
    ("xyu", "ゅ"),
    ("xyo", "ょ"),
    ("lya", "ゃ"),
    ("lyu", "ゅ"),
    ("lyo", "ょ"),
];

pub fn romaji_to_hiragana(input: &str) -> String {
    let input = input.to_ascii_lowercase();
    let mut rest = input.as_str();
    let mut output = String::new();
    while !rest.is_empty() {
        let bytes = rest.as_bytes();
        if let Some(after) = rest.strip_prefix("n'").or_else(|| rest.strip_prefix("n’")) {
            output.push('ん');
            rest = after;
            continue;
        }
        if rest.starts_with('n')
            && (bytes.len() == 1 || (bytes.get(1).is_some_and(|ch| !b"aiueoy".contains(ch))))
        {
            output.push('ん');
            // A completed nn stays one ん when a following consonant starts a
            // new syllable, just as at a text boundary. Reserve the second n
            // for live na/ni/nya/etc. syllables, repeated n, and explicit n'.
            let consume = if rest.strip_prefix("nn").is_some_and(|tail| {
                tail.chars().next().is_none_or(|ch| {
                    !matches!(ch, 'a' | 'i' | 'u' | 'e' | 'o' | 'n' | 'y' | '\'' | '’')
                })
            }) {
                2
            } else {
                1
            };
            rest = &rest[consume..];
            continue;
        }
        if bytes.len() >= 2
            && bytes[0].is_ascii_lowercase()
            && !b"aiueon".contains(&bytes[0])
            && (bytes[0] == bytes[1] || rest.starts_with("tch"))
        {
            output.push('っ');
            rest = &rest[1..];
            continue;
        }
        if let Some((roman, kana)) = SPECIAL
            .iter()
            .filter(|(roman, _)| rest.starts_with(roman))
            .max_by_key(|(roman, _)| roman.len())
        {
            output.push_str(kana);
            rest = &rest[roman.len()..];
            continue;
        }
        if bytes.len() >= 3
            && bytes[1] == b'y'
            && b"auo".contains(&bytes[2])
            && let Some((_, row)) = ROWS
                .iter()
                .find(|(prefix, _)| prefix.as_bytes() == &bytes[..1])
        {
            output.push(row.chars().nth(1).unwrap());
            output.push(match bytes[2] {
                b'a' => 'ゃ',
                b'u' => 'ゅ',
                _ => 'ょ',
            });
            rest = &rest[3..];
            continue;
        }
        let mut matched = false;
        for (prefix, kana) in ROWS {
            if let Some(after) = rest.strip_prefix(prefix)
                && let Some(index) = after
                    .as_bytes()
                    .first()
                    .and_then(|vowel| b"aiueo".iter().position(|ch| ch == vowel))
            {
                output.push(kana.chars().nth(index).unwrap());
                rest = &rest[prefix.len() + 1..];
                matched = true;
                break;
            }
        }
        if !matched {
            let ch = rest.chars().next().unwrap();
            output.push(match ch {
                '-' => 'ー',
                _ => ch,
            });
            rest = &rest[ch.len_utf8()..];
        }
    }
    output
}

fn katakana_char(ch: char) -> char {
    if ('ぁ'..='ゖ').contains(&ch) {
        char::from_u32(ch as u32 + 0x60).unwrap_or(ch)
    } else {
        ch
    }
}

fn hiragana_to_katakana(input: &str) -> String {
    input.chars().map(katakana_char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sentence_probes_only_complete_the_final_pending_syllable() {
        for (converted, expected) in [
            (
                "引用s",
                vec!["引用さ", "引用し", "引用す", "引用せ", "引用そ"],
            ),
            (
                "引用sh",
                vec!["引用しゃ", "引用し", "引用しゅ", "引用しぇ", "引用しょ"],
            ),
            (
                "引用しt",
                vec!["引用した", "引用しち", "引用しつ", "引用して", "引用しと"],
            ),
            ("アメニth", vec!["アメニてぃ"]),
            ("引用lts", vec!["引用っ"]),
        ] {
            assert_eq!(
                authored_tail_probes(converted, converted),
                expected,
                "{converted}"
            );
        }
    }
    #[test]
    fn sentence_probes_leave_complete_readings_and_unknown_tails_alone() {
        for converted in ["", "sh", "引用", "引用ん", "引用shxyz", "引用sh\n"] {
            assert!(
                authored_tail_probes(converted, converted).is_empty(),
                "{converted:?}"
            );
        }
        // Prefix matching will reject these queries; probing must not erase a
        // line break, an unknown written prefix, or a user's Katakana spelling.
        for prefix in ["引用\n", "🙂引用", "カンリョウ"] {
            let converted = format!("{prefix}sh");
            let probes = authored_tail_probes(&converted, &converted);
            assert_eq!(probes.len(), 5);
            assert!(probes.iter().all(|query| query.starts_with(prefix)));
        }
    }
    #[test]
    fn sentence_probes_never_join_separately_typed_pending_syllables() {
        for separator in [" ", "\t", "\u{a0}", "\u{2003}", "\u{202f}", "\u{3000}"] {
            let seed = format!("引用s{separator}h{separator}");
            assert_eq!(
                authored_tail_probes(&seed, "引用sh"),
                ["引用sは", "引用sひ", "引用sふ", "引用sへ", "引用sほ"],
                "{seed:?}"
            );
            let seed = format!("引用shi{separator}t{separator}");
            assert_eq!(
                authored_tail_probes(&seed, "引用しt"),
                ["引用した", "引用しち", "引用しつ", "引用して", "引用しと"],
                "{seed:?}"
            );
        }
    }
    #[test]
    fn sentence_probes_distinguish_pending_n_from_confirmed_nasal_text() {
        for seed in ["引用n", "引用N", "引用 n\t", "in'youn", "IN’YOUN\u{3000}"] {
            assert_eq!(
                authored_tail_probes(seed, "引用ん"),
                ["引用な", "引用に", "引用ぬ", "引用ね", "引用の"],
                "{seed:?}"
            );
        }
        for seed in [
            "引用nn",
            "引用NN",
            "引用xn",
            "引用XN",
            "引用n'",
            "引用n’",
            "引用ん",
            "引用ン",
        ] {
            assert!(authored_tail_probes(seed, "引用ん").is_empty(), "{seed:?}");
        }
        // A dictionary conversion or a preserved line boundary is not a pending n.
        for (seed, converted) in [("hon", "本"), ("引用n\n", "引用ん\n"), ("n", "ん")] {
            assert!(authored_tail_probes(seed, converted).is_empty(), "{seed:?}");
        }
        // These complete dictionary forms end in Hiragana ん, not Kanji.
        // A written suffix can be recognized after another adopted word too.
        for (seed, converted) in [
            ("sumimasen", "すみません"),
            ("wakarimasen", "分かりません"),
            ("moushiwakearimasen", "申し訳ありません"),
            ("引用sumimasen", "引用すみません"),
        ] {
            assert!(authored_tail_probes(seed, converted).is_empty(), "{seed:?}");
        }
    }
    #[test]
    fn terminal_n_boundaries_aliases_and_non_roman_text_are_preserved() {
        for (input, expected) in [
            ("nn。", "ん。"),
            ("konn!", "こん!"),
            ("shuudennha", "しゅうでんは"),
            ("shuudenn", "しゅうでん"),
            ("shuudennh", "しゅうでんh"),
            ("dennwawo", "でんわを"),
            ("konnbanha", "こんばんは"),
            ("konnkaino", "こんかいの"),
            ("nn🙂", "ん🙂"),
            ("nn\u{3000}", "ん\u{3000}"),
            ("shin’you", "しんよう"),
            ("nn'ya", "んんや"),
            ("nn’ya", "んんや"),
            ("nna", "んな"),
            ("nni", "んに"),
            ("nnya", "んにゃ"),
            ("nnna", "んんな"),
            ("shinnyuu", "しんにゅう"),
            ("nnn", "んん"),
            ("nnk", "んk"),
            ("konnichiha", "こんにちは"),
            ("nya", "にゃ"),
            ("jya", "じゃ"),
            ("jyu", "じゅ"),
            ("jyo", "じょ"),
            ("jyuu", "じゅう"),
            ("jyunbi", "じゅんび"),
            ("Ωテスト", "Ωテスト"),
            ("Σ123", "Σ123"),
            ("İテスト", "İテスト"),
            ("NIHONGO", "にほんご"),
        ] {
            assert_eq!(romaji_to_hiragana(input), expected, "{input}");
        }
    }
    #[test]
    fn handles_romanization_small_kana_geminates_and_syllabic_n() {
        for (input, expected) in [
            ("konnichiha", "こんにちは"),
            ("gakkou", "がっこう"),
            ("shin'you", "しんよう"),
            ("nya", "にゃ"),
            ("kan", "かん"),
            ("nn", "ん"),
            ("kya", "きゃ"),
            ("tcha", "っちゃ"),
            ("nihongo", "にほんご"),
            ("ky", "ky"),
            ("テスト123", "テスト123"),
        ] {
            assert_eq!(romaji_to_hiragana(input), expected, "{input}");
        }
    }
    #[test]
    fn offers_kanji_kana_katakana_and_original_input() {
        let candidates = JapaneseLanguagePlugin.build_candidates(&[], "nihongo", 1.0);
        let texts: Vec<_> = candidates.iter().map(|item| item.text.as_str()).collect();
        assert_eq!(texts, ["日本語", "にほんご", "ニホンゴ", "nihongo"]);
    }
}

#[cfg(test)]
mod short_word_backfill_tests {
    use super::*;

    #[test]
    fn unique_parent_requires_a_complete_single_kana_and_real_double_prefix() {
        let lexicon = Lexicon::from_json(
            r#"{
                "format_version":1,"language":"ja",
                "readings":[
                    {"reading":"きしべ","text":"岸辺","kind":"word"},
                    {"reading":"きし","text":"岸","kind":"word"},
                    {"reading":"きせ","text":"岸","kind":"word"},
                    {"reading":"きせべ","text":"岸辺","kind":"word"},
                    {"reading":"きかわ","text":"木川","kind":"word"}
                ]
            }"#,
        )
        .unwrap();
        for seed in ["ki", "KI", "き", "キ"] {
            assert_eq!(
                short_word_backfill_in(&lexicon, seed, "岸辺"),
                Some("岸"),
                "{seed:?}"
            );
        }
        for compound in ["岸", "岸側", "木川", "unknown"] {
            assert_eq!(
                short_word_backfill_in(&lexicon, "き", compound),
                None,
                "{compound:?}"
            );
        }
        for seed in [
            "",
            "k",
            "K",
            "ky",
            "kya",
            "きし",
            "ki ",
            " ki",
            "き\t",
            "き\u{a0}",
            "き\u{3000}",
            "き\u{202f}",
            "https://ki",
            "prefix_ki",
            "前文き",
            "🙂き",
            "き\n",
            "き\r",
            "き\u{b}",
            "き\u{c}",
            "き\u{85}",
            "き\u{2028}",
            "き\u{2029}",
        ] {
            assert_eq!(
                short_word_backfill_in(&lexicon, seed, "岸辺"),
                None,
                "{seed:?}"
            );
        }
    }

    #[test]
    fn distinct_parent_ambiguity_and_nonword_metadata_never_rescue() {
        let ambiguous = Lexicon::from_json(
            r#"{
                "format_version":1,"language":"ja",
                "readings":[
                    {"reading":"きし","text":"岸","kind":"word"},
                    {"reading":"きせ","text":"岸辺","kind":"word"},
                    {"reading":"きしべ","text":"岸辺側","kind":"word"},
                    {"reading":"きせべ","text":"岸辺側","kind":"word"}
                ]
            }"#,
        )
        .unwrap();
        assert_eq!(short_word_backfill_in(&ambiguous, "ki", "岸辺側"), None);
        for source in [
            r#"{
                "format_version":1,"language":"ja",
                "readings":[
                    {"reading":"きし","text":"岸","kind":"sentence"},
                    {"reading":"きしべ","text":"岸辺","kind":"word"}
                ]
            }"#,
            r#"{
                "format_version":1,"language":"ja",
                "readings":[
                    {"reading":"きし","text":"岸","kind":"word"},
                    {"reading":"きしべ","text":"岸辺","kind":"sentence"}
                ]
            }"#,
            r#"{
                "format_version":1,"language":"ja",
                "readings":[
                    {"reading":"きした","text":"岸","kind":"word"},
                    {"reading":"きしたべ","text":"岸辺","kind":"word"}
                ]
            }"#,
        ] {
            let lexicon = Lexicon::from_json(source).unwrap();
            assert_eq!(short_word_backfill_in(&lexicon, "き", "岸辺"), None);
        }
    }
}
