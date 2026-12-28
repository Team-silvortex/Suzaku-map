//! Whole-spelling fallback for local Chinese conversion. The index holds
//! dictionary references only. No drafts or previous choices are cached.
use super::{
    CandidateKind, EntryKind, PinyinEntry, ReadingMatch, is_han_scalar, is_pinyin_spacing, pinyin,
};
use std::sync::OnceLock;

fn phrases() -> &'static [PinyinEntry] {
    static PHRASES: OnceLock<Vec<PinyinEntry>> = OnceLock::new();
    PHRASES.get_or_init(|| {
        crate::lexicon::chinese_phrases()
            .iter()
            .map(PinyinEntry::from)
            .collect()
    })
}

// Compact, fixed-size keys keep searches allocation-free. Only complete
// aligned readings qualify, including ones from enabled data-only packs.
const MIN: usize = 3;
const MAX: usize = 12;
type Key = [u8; MAX];
type Row = (Key, &'static str);

fn aligned_syllables(entry: &PinyinEntry) -> Option<impl Iterator<Item = &'static str>> {
    if entry.require_separators {
        return None;
    }
    let syllables = entry.reading.split('\'');
    let mut text = entry.text.chars();
    for syllable in syllables.clone() {
        if syllable.is_empty() || !is_han_scalar(text.next()?) {
            return None;
        }
    }
    text.next().is_none().then_some(syllables)
}

fn key(entry: &PinyinEntry) -> Option<Key> {
    let mut result = [0; MAX];
    for (i, syllable) in aligned_syllables(entry)?.enumerate() {
        *result.get_mut(i)? = syllable.as_bytes()[0];
    }
    (result[MIN - 1] != 0).then_some(result)
}

pub(super) fn lookup(seed: &str) -> &'static [Row] {
    static INDEX: OnceLock<Vec<Row>> = OnceLock::new();
    if !(MIN..=MAX).contains(&seed.len()) || !seed.bytes().all(|b| b.is_ascii_lowercase()) {
        return &[];
    }
    let index = INDEX.get_or_init(|| {
        let mut rows: Vec<_> = pinyin()
            .iter()
            .chain(phrases())
            .filter_map(|entry| Some((key(entry)?, entry.text)))
            .collect();
        // Stable sort preserves authored priority within a spelling.
        rows.sort_by_key(|row| row.0);
        rows
    });
    let mut query = [0; MAX];
    query[..seed.len()].copy_from_slice(seed.as_bytes());
    let first = index.partition_point(|row| row.0 < query);
    let count = index[first..].partition_point(|row| row.0 == query);
    &index[first..first + count]
}

// Short fragments collide with ordinary words and abbreviations. Bound both
// the spelling and the number of probes on the input thread.
const MIN_SWAP: usize = 5;
const MAX_SWAP: usize = 32;
type Spelling = [u8; MAX_SWAP];
type SpellingRow = (Spelling, &'static PinyinEntry);

fn spelling(entry: &PinyinEntry) -> Option<Spelling> {
    let mut key = [0; MAX_SWAP];
    let mut end = 0;
    for syllable in aligned_syllables(entry)? {
        let next = end + syllable.len();
        key.get_mut(end..next)?.copy_from_slice(syllable.as_bytes());
        end = next;
    }
    (end >= MIN_SWAP && entry.reading.contains('\'')).then_some(key)
}

fn spelling_index() -> &'static [SpellingRow] {
    static INDEX: OnceLock<Box<[SpellingRow]>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut rows: Vec<_> = pinyin()
            .iter()
            .chain(phrases())
            .filter_map(|entry| Some((spelling(entry)?, entry)))
            .collect();
        rows.sort_unstable_by_key(|row| row.0);
        rows.into_boxed_slice()
    })
}

pub(crate) fn warm_transpositions() {
    spelling_index();
}

/// Caller has already exhausted normal conversions and completions. Search
/// whole dictionary readings only, never run the decoder on edited drafts.
pub(crate) fn pinyin_transposition(seed: &str) -> Option<(&'static str, CandidateKind)> {
    if !(MIN_SWAP..=MAX_SWAP).contains(&seed.len()) || !seed.bytes().all(|b| b.is_ascii_lowercase())
    {
        return None;
    }
    let index = spelling_index();
    let mut trial = [0; MAX_SWAP];
    trial[..seed.len()].copy_from_slice(seed.as_bytes());
    let mut found = None;
    for i in 1..seed.len() {
        if trial[i - 1] == trial[i] {
            continue;
        }
        trial.swap(i - 1, i);
        let start = index.partition_point(|row| row.0 < trial);
        for &(_, entry) in index[start..].iter().take_while(|row| row.0 == trial) {
            // Abstain both for homophones and for hits at two swap positions.
            if found.is_some() {
                return None;
            }
            let kind = match entry.kind {
                EntryKind::Word => CandidateKind::Word,
                EntryKind::Sentence => CandidateKind::Sentence,
            };
            found = Some((entry.text, kind));
        }
        trial.swap(i - 1, i);
    }
    found
}

pub(super) fn matches(seed: &str, normalized: &str, allow_initials: bool) -> Vec<&'static str> {
    let probe = normalized.trim_end_matches(is_pinyin_spacing);
    if probe.len() < MIN || !probe.as_bytes()[0].is_ascii_lowercase() {
        return Vec::new();
    }
    let mut matches: Vec<_> = phrases()
        .iter()
        .filter(|entry| entry.match_trimmed_input(probe) == Some(ReadingMatch::Exact(probe.len())))
        .map(|entry| entry.text)
        .collect();
    // Use the original spelling here. Tone digits, separators and uppercase
    // acronyms must not be silently rewritten into abbreviations.
    if allow_initials && matches.is_empty() {
        for &(_, text) in lookup(seed) {
            if !matches.contains(&text) {
                matches.push(text);
                if matches.len() == 5 {
                    break;
                }
            }
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::chinese::{pinyin_candidates, pinyin_conversions};
    use std::collections::{BTreeMap, HashSet};

    #[test]
    fn every_embedded_initial_spelling_reaches_its_original_phrases_in_order() {
        use crate::ime::offline::{CorrectionMode, OfflineSession};
        use crate::languages::BuiltinLanguage;

        // Use a string-based reference independent of the packed lookup keys.
        let mut reference = BTreeMap::<String, Vec<&str>>::new();
        let mut pairs = HashSet::new();
        for entry in pinyin().iter().chain(phrases()) {
            assert!(pairs.insert((entry.reading, entry.text)));
            let spelling: String = entry
                .reading
                .split('\'')
                .map(|s| s.chars().next().unwrap())
                .collect();
            if spelling.len() >= 3 {
                reference.entry(spelling).or_default().push(entry.text);
            }
        }
        assert_eq!(reference.len(), 1873);
        assert_eq!(reference.values().map(Vec::len).sum::<usize>(), 1948);
        assert_eq!(reference.values().filter(|v| v.len() > 1).count(), 68);
        let mut keyboard =
            OfflineSession::new(BuiltinLanguage::ChineseSimplified, CorrectionMode::Disabled);
        for (seed, expected) in reference {
            let rows = lookup(&seed).iter().map(|row| row.1).collect::<Vec<_>>();
            assert_eq!(rows, expected, "{seed}");
            let conversions: Vec<_> = pinyin_conversions(&seed, 1.0)
                .into_iter()
                .map(|c| c.text)
                .collect();
            assert_eq!(conversions, expected, "{seed}");
            keyboard.clear();
            for end in 1..=seed.len() {
                keyboard.replace(&seed[..end]);
            }
            let page = keyboard.page();
            for (slot, &text) in expected.iter().enumerate() {
                assert_eq!(
                    page.text(slot),
                    Some(text),
                    "{seed}: {:?}",
                    keyboard.candidates()
                );
            }
            assert!(
                page.candidates.iter().any(|row| row.text == seed),
                "missing literal {seed}: {:?}",
                keyboard.candidates()
            );
            let mut complete = expected;
            complete.push(&seed);
            assert_eq!(pinyin_candidates(&seed), complete, "{seed}");
        }
    }

    #[test]
    fn swap_matches_one_complete_reading_and_never_guesses_between_two() {
        // Compute possible typos from the authored strings independently
        // of the sorted key representation and the input-side search.
        let mut reference = BTreeMap::<String, Option<&str>>::new();
        for entry in pinyin().iter().chain(phrases()) {
            let parts: Vec<_> = entry.reading.split('\'').collect();
            let plain = parts.concat();
            if entry.require_separators
                || parts.len() < 2
                || parts.len() != entry.text.chars().count()
                || !entry.text.chars().all(is_han_scalar)
                || !(5..=32).contains(&plain.len())
            {
                continue;
            }
            let mut letters: Vec<_> = plain.chars().collect();
            for i in 1..letters.len() {
                if letters[i - 1] != letters[i] {
                    letters.swap(i - 1, i);
                    reference
                        .entry(letters.iter().collect())
                        .and_modify(|result| *result = None)
                        .or_insert(Some(entry.text));
                    letters.swap(i - 1, i);
                }
            }
        }
        for (seed, expected) in reference {
            assert_eq!(
                pinyin_transposition(&seed).map(|row| row.0),
                expected,
                "{seed}"
            );
        }
        for input in [
            "sihjian", "fayni", "teal", "nIhoa", "ni'hoa", "ni3hoa", "ni hoa", "nïhoa",
        ] {
            assert!(pinyin_transposition(input).is_none(), "{input}");
        }
    }

    #[test]
    fn pack_swap_keys_must_be_aligned_and_bounded() {
        let mut entry = PinyinEntry::new("a'bcde", "甲乙");
        assert!(spelling(&entry).is_some());
        entry.require_separators = true;
        assert!(spelling(&entry).is_none());
        for (reading, text) in [
            ("abcde", "甲"),
            ("ab'cd", "甲乙"),
            ("ab'cde", "甲"),
            ("ab'cde", "甲A"),
            ("ab''cde", "甲乙丙"),
            ("a'bcdefghijklmnopqrstuvwxyzabcdefg", "甲乙"),
        ] {
            assert!(
                spelling(&PinyinEntry::new(reading, text)).is_none(),
                "{reading}"
            );
        }
        assert!(
            spelling(&PinyinEntry::new(
                "a'bcdefghijklmnopqrstuvwxyzabcdef",
                "甲乙"
            ))
            .is_some()
        );
    }

    #[test]
    fn whole_phrases_convert_in_full_and_do_not_become_beam_segments() {
        assert_eq!(phrases().len(), 24);
        for entry in phrases() {
            assert!(
                entry
                    .reading
                    .split('\'')
                    .all(|part| !part.is_empty() && part.bytes().all(|c| c.is_ascii_lowercase()))
            );
            assert!(key(entry).is_some());
            for input in [
                entry.reading.to_owned(),
                entry.reading.replace('\'', " "),
                entry.reading.replace('\'', ""),
            ] {
                let results = pinyin_candidates(&input);
                assert_eq!(results[0], entry.text, "{input}: {results:?}");
                assert!(results.contains(&input));
            }
        }
        for seed in [
            "wuyuzegan",
            "wuyuzegangnihao",
            "nihaowyzg",
            "nihaowuyuzegang",
        ] {
            assert!(
                !pinyin_candidates(seed)
                    .iter()
                    .any(|s| s.contains("无欲则刚"))
            );
        }
    }

    #[test]
    fn optional_readings_require_bounded_syllable_alignment_and_no_mandatory_gaps() {
        assert!(key(&PinyinEntry::new("yi'er", "一二")).is_none());
        assert!(key(&PinyinEntry::new("yi'er'san", "一二")).is_none());
        assert!(key(&PinyinEntry::new("yi'er'san", "一二三四")).is_none());
        assert!(key(&PinyinEntry::new("yi'er'san", "一二A")).is_none());
        assert!(
            key(&PinyinEntry::new(
                "yi'er'san'si'wu'liu'qi'ba'jiu'shi'yi'er'san",
                "一二三四五六七八九十一二三"
            ))
            .is_none()
        );
        let mut entry = PinyinEntry::new("yi'er'san", "一二三");
        assert!(key(&entry).is_some());
        entry.require_separators = true;
        assert!(key(&entry).is_none());
    }
}
