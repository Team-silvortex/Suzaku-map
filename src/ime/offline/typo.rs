//! One optional replacement for the current English word. No editor reads or writes.
use crate::{languages::english, prediction::MAX_PREDICTION_SEED_CHARS};

const MAX_WORD: usize = 16;

// Indexed by a..z. Horizontal neighbors and overlapping keys in adjacent
// rows of a staggered QWERTY keyboard, including its wider outer keys.
const NEIGHBORS: [&[u8]; 26] = [
    b"qws",     // a
    b"ghvn",    // b
    b"fgxv",    // c
    b"ersfzx",  // d
    b"wrsd",    // e
    b"rtdgxc",  // f
    b"tyfhcvb", // g
    b"yugjbn",  // h
    b"uojk",    // i
    b"uihknm",  // j
    b"iojlm",   // k
    b"opk",     // l
    b"jkn",     // m
    b"hjbm",    // n
    b"ipkl",    // o
    b"ol",      // p
    b"wa",      // q
    b"etdf",    // r
    b"weadz",   // s
    b"ryfg",    // t
    b"yihj",    // u
    b"gcb",     // v
    b"qeas",    // w
    b"dfzc",    // x
    b"tugh",    // y
    b"sdx",     // z
];

pub(super) fn suggest(spelling: &str) -> Option<String> {
    if spelling.chars().nth(MAX_PREDICTION_SEED_CHARS).is_some() {
        return None;
    }
    let word = english::english_word_prefix(spelling)?;
    if !(3..=MAX_WORD).contains(&word.len())
        || !word.as_bytes()[0].is_ascii_alphabetic()
        || !word.as_bytes()[1..].iter().all(u8::is_ascii_lowercase)
    {
        return None;
    }
    let lower = word.to_ascii_lowercase();
    if english::contains_canonical_word(&lower) || english::has_word_completion(&lower) {
        return None;
    }
    let mut fixed = correction(&lower)?;
    if word.as_bytes()[0].is_ascii_uppercase() {
        fixed[..1].make_ascii_uppercase();
    }
    let left = &spelling[..spelling.len() - word.len()];
    Some(format!("{left}{fixed}"))
}

// Every edit below is distinct. Stop as soon as two dictionary hits would
// make the choice ambiguous, independent of the order of the keyboard rows.
fn probe(found: &mut Option<String>, bytes: &[u8]) -> Option<()> {
    let candidate = std::str::from_utf8(bytes).ok()?;
    if english::contains_canonical_word(candidate) {
        if found.is_some() {
            return None;
        }
        *found = Some(candidate.to_owned());
    }
    Some(())
}

fn correction(lower: &str) -> Option<String> {
    let bytes = lower.as_bytes();
    let n = bytes.len();
    let mut trial = [0; MAX_WORD + 1];
    trial[..n].copy_from_slice(bytes);
    let mut found = None;
    // Prefer preserving every typed letter. On short words, only an
    // adjacent transposition has enough evidence to offer a suggestion.
    for i in 1..n {
        if bytes[i - 1] != bytes[i] {
            trial.swap(i - 1, i);
            probe(&mut found, &trial[..n])?;
            trial.swap(i - 1, i);
        }
    }
    if found.is_some() || n < 4 {
        return found;
    }
    // At most seven neighbor probes and one repeat probe per position.
    for (i, &key) in bytes.iter().enumerate() {
        for &nearby in NEIGHBORS[usize::from(key - b'a')] {
            trial[i] = nearby;
            probe(&mut found, &trial[..n])?;
        }
        trial[i] = key;
        // Consider a held or missed double letter only once per run.
        if i > 0 && bytes[i - 1] == key {
            continue;
        }
        if bytes.get(i + 1) == Some(&key) {
            trial[i..n - 1].copy_from_slice(&bytes[i + 1..]);
            probe(&mut found, &trial[..n - 1])?;
        } else {
            trial[i + 1..=n].copy_from_slice(&bytes[i..]);
            probe(&mut found, &trial[..=n])?;
        }
        trial[i..n].copy_from_slice(&bytes[i..]);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_edit_preserves_the_prefix_and_title_case() {
        for (seed, expected) in [
            ("teh", "the"),
            ("Hlelo", "Hello"),
            ("🍵  “Wrold", "🍵  “World"),
            ("please  semd", "please  send"),
            ("helli", "hello"),
            ("helllo", "hello"),
            ("worldd", "world"),
            ("ofline", "offline"),
        ] {
            assert_eq!(suggest(seed).as_deref(), Some(expected), "{seed}");
        }
    }

    #[test]
    fn abstains_on_known_prefixes_ambiguous_or_protected_spellings() {
        for seed in [
            "",
            "he",
            "teq",
            "hel",
            "hello",
            "bat",
            "real",
            "worls",
            "hellp",
            "helo",
            "zello",
            "hwlko",
            "HLELO",
            "hLelo",
            "hl'elo",
            "🍵hlelo",
            "https://x/hlelo",
            "dev@hlelo",
            "foo_hlelo",
            "x-hlelo",
            "3hlelo",
            "hlelo ",
            "あいう",
            "中文",
            "abcdefghijklmnopq",
        ] {
            assert_eq!(suggest(seed), None, "{seed}");
        }
    }

    #[test]
    fn uses_the_same_unicode_budget_as_the_offline_engine() {
        let left = "界".repeat(MAX_PREDICTION_SEED_CHARS - 6);
        let seed = format!("{left} hlelo");
        assert_eq!(suggest(&seed), Some(format!("{left} hello")));
        assert_eq!(suggest(&format!("界{seed}")), None);
    }

    #[test]
    fn adjacency_is_symmetric_distinct_and_bounded() {
        for key in b'a'..=b'z' {
            let neighbors = NEIGHBORS[usize::from(key - b'a')];
            assert!((2..=7).contains(&neighbors.len()));
            for (i, &nearby) in neighbors.iter().enumerate() {
                assert_ne!(key, nearby);
                assert!(!neighbors[..i].contains(&nearby));
                assert!(NEIGHBORS[usize::from(nearby - b'a')].contains(&key));
            }
        }
    }
}
