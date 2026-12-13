//! Display-only candidate previews. Hosts use the original text for edits and commits.

use crate::ime::candidates::{CandidateKind, CandidateSource};

pub const PREVIEW_CHARS: usize = 42;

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
