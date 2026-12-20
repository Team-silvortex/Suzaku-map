//! A bounded local editing window. The prefix is never normalized or sent to a
//! provider: model requests retain their independent whole-draft limit.
use super::{BuiltinLanguage, chinese, english};

pub(crate) const LOCAL_TAIL_CHARS: usize = 256;

pub(crate) fn long_local_tail<'a>(language: &str, seed: &'a str) -> Option<(&'a str, &'a str)> {
    long_edit_tail(language, seed, 0)
}

pub(crate) fn long_edit_tail<'a>(
    language: &str,
    seed: &'a str,
    adopted_bytes: usize,
) -> Option<(&'a str, &'a str)> {
    seed.chars().nth(LOCAL_TAIL_CHARS)?;
    // An explicit CJK choice provides a boundary even for kana or embedded
    // Latin words. A long tail must still pass the usual language heuristics.
    let adopted = (adopted_bytes > 0)
        .then_some(adopted_bytes)
        .filter(|&offset| {
            seed.get(offset..)
                .is_some_and(|tail| tail.chars().nth(LOCAL_TAIL_CHARS).is_none())
        });
    let language = BuiltinLanguage::resolve(language)?;
    // The separating scalar belongs to the frozen prefix, not the local tail.
    // Inspect it as well so a complete 256-scalar tail can use the full budget.
    let boundaries = seed.char_indices().rev().take(LOCAL_TAIL_CHARS + 1);
    let start = match language {
        // Keep the longest complete-word window, including recent collocations.
        // Never split a long URL, identifier or natural-language word midway.
        BuiltinLanguage::English => {
            let earliest_boundary = boundaries.last()?.0;
            english::word_boundaries_from(seed, earliest_boundary)
                .find(|(index, _)| *index >= earliest_boundary)
                .map(|(index, ch)| index + ch.len_utf8())?
        }
        // The selected word can itself be a sentence trigger. Keep that
        // bounded context visible to the dictionary even with no new reading.
        BuiltinLanguage::ChineseSimplified => {
            let start = if let Some(tail) = chinese::adopted_continuation_tail(seed)
                .filter(|tail| tail.chars().count() <= LOCAL_TAIL_CHARS)
            {
                seed.len() - tail.len()
            } else if let Some(start) = adopted {
                start
            } else {
                return chinese_boundary_tail(seed);
            };
            return unprotected_tail(seed, start);
        }
        BuiltinLanguage::Japanese => return unprotected_tail(seed, adopted?),
    };
    let (prefix, tail) = seed.split_at(start);
    (!tail.trim().is_empty()).then_some((prefix, tail))
}

/// A written Han/CJK boundary may freeze literal mixed-language text. Shared
/// by long-draft routing and the short decoder's failure-only recovery; ASCII
/// punctuation/whitespace alone must not split an unknown Pinyin token.
pub(crate) fn chinese_boundary_tail(seed: &str) -> Option<(&str, &str)> {
    let (index, ch) = seed
        .char_indices()
        .rev()
        .take(LOCAL_TAIL_CHARS + 1)
        .find(|(_, ch)| {
            matches!(ch,
                '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' |
                '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{323af}' |
                '。' | '，' | '！' | '？' | '；' | '：' | '、' | '「' | '」' | '『' | '』')
        })?;
    unprotected_tail(seed, index + ch.len_utf8())
}

fn unprotected_tail(seed: &str, start: usize) -> Option<(&str, &str)> {
    // Han can also occur inside URLs / identifiers. Do not hide their syntax
    // to make a protected suffix look like a plain reading.
    let token = seed[..start]
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or("");
    if token.contains(['/', '\\', '_', '@']) {
        return None;
    }
    let (prefix, tail) = seed.split_at(start);
    (!tail.trim().is_empty()).then_some((prefix, tail))
}
