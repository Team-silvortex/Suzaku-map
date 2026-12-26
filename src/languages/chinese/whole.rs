//! Whole-spelling fallback for local Chinese conversion. The index holds
//! dictionary references only. No drafts or previous choices are cached.
use super::{PinyinEntry, ReadingMatch, is_han_scalar, is_pinyin_spacing, pinyin};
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

fn key(entry: &PinyinEntry) -> Option<Key> {
    if entry.require_separators {
        return None;
    }
    let mut result = [0; MAX];
    let mut text = entry.text.chars();
    for (i, syllable) in entry.reading.split('\'').enumerate() {
        if !is_han_scalar(text.next()?) {
            return None;
        }
        *result.get_mut(i)? = *syllable.as_bytes().first()?;
    }
    (result[MIN - 1] != 0 && text.next().is_none()).then_some(result)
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
