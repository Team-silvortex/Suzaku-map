//! Display-only candidate previews. Hosts use the original text for edits and commits.

use crate::ime::candidates::{CandidateKind, CandidateSource};

pub const PREVIEW_CHARS: usize = 42;

/// The panel and the IBus lookup should lead with what a choice adds.
/// Only elide an exact shared span. Retain the word being completed or a
/// few characters of written CJK context before the new conversion.
fn completion_preview_tail<'a>(language: &str, seed: &str, text: &'a str) -> Option<&'a str> {
    use unicode_width::UnicodeWidthStr;

    if seed.len() <= PREVIEW_CHARS / 2
        || text.len() <= PREVIEW_CHARS
        || text.width() <= PREVIEW_CHARS
    {
        return None;
    }
    let shared: usize = text
        .chars()
        .zip(seed.chars())
        .take_while(|(a, b)| a == b)
        .map(|(ch, _)| ch.len_utf8())
        .sum();
    let head = &text[..shared];
    if head.width() <= PREVIEW_CHARS / 2 || shared == text.len() {
        return None;
    }
    let start = match language {
        "en" => head
            .char_indices()
            .rfind(|(_, ch)| ch.is_whitespace())
            .map(|(index, ch)| index + ch.len_utf8())?,
        "zh-Hans" | "ja" => {
            // Cut between ordinary letters only. Avoid splitting combining
            // marks, emoji sequences, or a Latin identifier within CJK.
            let ordinary = |ch: char| {
                matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'
                | '\u{3041}'..='\u{3096}' | '\u{30a1}'..='\u{30fa}')
            };
            head.char_indices()
                .rev()
                .skip(3)
                .take(6)
                .find(|&(index, ch)| {
                    ordinary(ch) && head[..index].chars().next_back().is_some_and(ordinary)
                })?
                .0
        }
        _ => return None,
    };
    if start == 0 || (language == "en" && !native_preview_cut_is_safe(text, start)) {
        return None;
    }
    Some(&text[start..])
}

/// Construct labels only for model rows. Custom labels, the full text for
/// adoption, and all text after the first difference remain intact.
pub(crate) fn model_label_for_seed(language: &str, seed: &str, text: &str) -> String {
    match completion_preview_tail(language, seed, text) {
        Some(tail) => format!("…{tail} · AI"),
        None => format!("{text} · AI"),
    }
}

/// Keep the entire differing part of a plain local caption. A custom
/// caption (including a model attribution) is already presentation text.
pub(super) fn local_preview(language: &str, seed: &str, text: &str, label: &str) -> Option<String> {
    if label != text || seed == text {
        return None;
    }
    let tail = completion_preview_tail(language, seed, text)?;
    (tail.chars().count() < PREVIEW_CHARS).then(|| format!("…{tail}"))
}

pub fn display_label(
    text: &str,
    kind: CandidateKind,
    source: CandidateSource,
    weight: u8,
) -> String {
    display_label_for_seed("", "", text, kind, source, weight)
}

/// Long drafts elide only text shared with the preedit, keeping the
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
    let preview = if (source == CandidateSource::Model || matches!(language, "zh-Hans" | "ja"))
        && let Some(tail) = completion_preview_tail(language, seed, text)
    {
        format!("…{}", bounded_preview(tail, room.saturating_sub(1)))
    } else if language == "en" {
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
    if matches!(language, "zh-Hans" | "ja")
        && let Some(preview) = local_preview(language, seed, text, label)
    {
        return preview;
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

    #[test]
    fn only_verified_shared_words_can_be_hidden() {
        let head = "Please keep the draft in this folder until we ";
        for (seed, text, expected) in [
            (
                head.to_owned(),
                format!("{head}check it."),
                "…check it. · AI",
            ),
            (
                format!("{head}che"),
                format!("{head}check it."),
                "…check it. · AI",
            ),
        ] {
            assert_eq!(model_label_for_seed("en", &seed, &text), expected);
        }
        let seed = format!("{head}revi");
        let text = format!("{head}review");
        assert!(local_preview("en", &seed, &text, "Custom caption").is_none());
        assert!(local_preview("en", &seed, "Different start", "Different start").is_none());
        for tail in ["👩🏽‍💻", "\u{301}", "\u{200d}"] {
            let text = format!("{head}{tail} keep writing.");
            assert_eq!(
                model_label_for_seed("en", head, &text),
                format!("{text} · AI")
            );
        }
    }

    #[test]
    fn long_local_cjk_previews_retain_all_the_changed_text() {
        for (lang, head, reading, output) in [
            (
                "ja",
                "資料の内容を確認していますので、社外に",
                "kyouyuu",
                "きょうゆう",
            ),
            (
                "zh-Hans",
                "在确认数字完全一致之前，请先不要把这份报告",
                "fagei",
                "发给你了",
            ),
        ] {
            let seed = format!("{head}{reading}");
            let text = format!("{head}{output}");
            let preview = native_display_label_for_seed(lang, &seed, &text, &text);
            assert!(preview.starts_with('…') && preview.ends_with(output));
            assert!(text.ends_with(&preview['…'.len_utf8()..]));
            let custom = format!("custom {text}");
            assert_eq!(
                native_display_label_for_seed(lang, &seed, &text, &custom),
                custom
            );
        }
    }
}
