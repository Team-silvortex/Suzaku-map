//! Partial adoption of an existing conversion or a known local word.
use super::{EntryKind, ReadingMatch, is_han_scalar, pinyin_starting_with, separator_bytes};

/// One selectable word boundary. The remainder borrows the exact input, even
/// when a user typed capitals or separated the syllables within a later word.
#[derive(Debug, PartialEq, Eq)]
pub struct PinyinSegment<'a> {
    pub prefix: &'a str,
    pub remaining: &'a str,
}

fn is_reading(input: &str) -> bool {
    (3..=96).contains(&input.len())
        && input.starts_with(|ch: char| ch.is_ascii_alphabetic())
        && input.ends_with(|ch: char| ch.is_ascii_alphabetic())
        && input
            .bytes()
            .all(|b| b.is_ascii_alphabetic() || matches!(b, b' ' | b'\''))
}

/// Only for a local page containing the literal spelling alone. A final
/// unfinished syllable need not hide an already complete word. Keep at most
/// two nested dictionary readings, preserving authored order for homophones.
pub fn pinyin_word_starts(reading: &str) -> Vec<PinyinSegment<'_>> {
    if !is_reading(reading) {
        return Vec::new();
    }
    let code = reading.to_ascii_lowercase();
    let candidates = pinyin_starting_with(&code).iter().filter_map(|entry| {
        if entry.kind != EntryKind::Word {
            return None;
        }
        let ReadingMatch::Exact(bytes) = entry.match_trimmed_input(&code)? else {
            return None;
        };
        let rest = &reading[bytes + separator_bytes(&code[bytes..])..];
        let width = entry.text.chars().count();
        if rest.is_empty()
            || !(2..=6).contains(&width)
            || entry.reading.split('\'').count() != width
            || !entry.text.chars().all(is_han_scalar)
        {
            return None;
        }
        Some(PinyinSegment {
            prefix: entry.text,
            remaining: rest,
        })
    });
    let consumed = |part: &PinyinSegment<'_>| reading.len() - part.remaining.len();
    let Some(first) = candidates.clone().min_by_key(consumed) else {
        return Vec::new();
    };
    let second = candidates
        .filter(|part| {
            part.remaining.len() < first.remaining.len()
                && part.prefix.len() > first.prefix.len()
                && part.prefix.starts_with(first.prefix)
        })
        .min_by_key(consumed);
    std::iter::once(first).chain(second).collect()
}

/// Find at most two useful stops in a *complete* Pinyin conversion. Both the
/// prefix and the rest must match authored word readings. Never infer a source
/// offset from a character count, initials, a typo or an invented ending.
pub fn pinyin_segments<'a>(reading: &'a str, conversion: &'a str) -> Vec<PinyinSegment<'a>> {
    const MAX_HAN: usize = 16;
    if !is_reading(reading)
        || conversion.len() > MAX_HAN * 4
        || !conversion.chars().all(is_han_scalar)
    {
        return Vec::new();
    }
    let mut ends = [0; MAX_HAN + 1];
    let mut total = 0;
    for (i, ch) in conversion.char_indices() {
        if total == MAX_HAN {
            return Vec::new();
        }
        total += 1;
        ends[total] = i + ch.len_utf8();
    }
    if total < 3 {
        return Vec::new();
    }

    // Each vertex has exactly one verified byte offset in the original
    // reading. Multiple word divisions can meet at that same vertex.
    let code = reading.to_ascii_lowercase();
    let mut offsets = [None; MAX_HAN + 1];
    offsets[0] = Some(0usize);
    let mut edges = [[false; MAX_HAN + 1]; MAX_HAN];
    for start in 0..total {
        let Some(from) = offsets[start] else { continue };
        let rest = &code[from..];
        let output = &conversion[ends[start]..];
        for entry in pinyin_starting_with(rest) {
            if entry.kind != EntryKind::Word || !output.starts_with(entry.text) {
                continue;
            }
            let Some(ReadingMatch::Exact(bytes)) = entry.match_trimmed_input(rest) else {
                continue;
            };
            let width = entry.text.chars().count();
            if width != entry.reading.split('\'').count() {
                continue;
            }
            let to = from + bytes + separator_bytes(&rest[bytes..]);
            let end = start + width;
            if (end == total) != (to == code.len()) {
                continue;
            }
            if offsets[end].is_some_and(|prior| prior != to) {
                return Vec::new();
            }
            offsets[end] = Some(to);
            edges[start][end] = true;
        }
    }

    // Ignore dead ends. Prefer a short complete word to one of its individual
    // characters. A second stop may cover two words, e.g. 明天 + 下午.
    let mut next = [None; MAX_HAN + 1];
    for start in (0..total).rev() {
        next[start] = (start + 2..=total)
            .chain(std::iter::once(start + 1))
            .find(|&end| edges[start][end] && (end == total || next[end].is_some()));
    }
    let mut result = Vec::new();
    let mut at = 0;
    while let Some(end) = next[at] {
        if end == total || result.len() == 2 {
            break;
        }
        let Some(offset) = offsets[end] else { break };
        result.push(PinyinSegment {
            prefix: &conversion[..ends[end]],
            remaining: &reading[offset..],
        });
        at = end;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs<'a>(reading: &'a str, output: &'a str) -> Vec<(&'a str, &'a str)> {
        pinyin_segments(reading, output)
            .into_iter()
            .map(|s| (s.prefix, s.remaining))
            .collect()
    }

    #[test]
    fn each_stop_keeps_the_unconsumed_source_and_also_works_on_the_next_word() {
        assert_eq!(
            pairs("mingtianxiawuqu", "明天下午去"),
            [("明天", "xiawuqu"), ("明天下午", "qu")]
        );
        assert_eq!(pairs("xiawuqu", "下午去"), [("下午", "qu")]);
        assert_eq!(
            pairs("Ming Tian  XIA'wu Qu", "明天下午去"),
            [("明天", "XIA'wu Qu"), ("明天下午", "Qu")]
        );
        assert_eq!(pairs("nihaoshijie", "你好世界"), [("你好", "shijie")]);
        assert_eq!(
            pairs("woaizhongguo", "我爱中国"),
            [("我", "aizhongguo"), ("我爱", "zhongguo")]
        );
    }

    #[test]
    fn partial_spelling_or_unverified_suffix_never_authorizes_consumption() {
        for (seed, value) in [
            ("nihao", "你好"),
            ("wyzg", "无欲则刚"),
            ("mingtianxiawuq", "明天下午去"),
            ("mingtianxiawuqu", "明天下午去玩"),
            ("mingtian\nxiawuqu", "明天下午去"),
            ("mingtianxiawuqu", "明天下午确实"),
            ("mingtianxiawuqu", "明天下午去！"),
            ("mingtianxiawuqu", "明天🕒去"),
            ("nihoashijie", "你好世界"),
            ("mingtianxiawuqu'", "明天下午去"),
            ("qu", "去"),
        ] {
            assert!(pairs(seed, value).is_empty(), "{seed}");
        }
        assert!(pairs(&"wo".repeat(17), &"我".repeat(17)).is_empty());
    }

    #[test]
    fn an_unconverted_local_tail_can_keep_complete_words_without_guessing_the_rest() {
        let starts = |input| {
            pinyin_word_starts(input)
                .into_iter()
                .map(|s| (s.prefix, s.remaining))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            starts("Ming'tian Xia Wu Q"),
            [("明天", "Xia Wu Q"), ("明天下午", "Q")]
        );
        assert_eq!(starts("xiawuq"), [("下午", "q")]);
        assert_eq!(starts("nihaoxx"), [("你好", "xx")]);
        for input in [
            "mingtian",
            "mingtia",
            "mtxwq",
            "mingtian\nq",
            "mingtian'q!",
            "明天q",
        ] {
            assert!(starts(input).is_empty(), "{input}");
        }
    }
}
