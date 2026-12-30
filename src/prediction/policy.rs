//! Input-preservation rules shared by every prediction backend.
//! These protect draft semantics; they are not a general language-quality test.
use super::{PredictionInput, PredictionOutput, PredictionRequest};
use crate::languages::{
    BuiltinLanguage,
    chinese::is_han_scalar,
    english::{english_word_prefix, has_word_completion, is_known_english_word},
};

pub(super) fn contains_han(text: &str) -> bool {
    text.chars().any(is_han_scalar)
}

fn is_kana(ch: char) -> bool {
    matches!(ch, '\u{3040}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9d}')
}

pub(super) fn contains_japanese_script(text: &str) -> bool {
    text.chars().any(|ch| is_han_scalar(ch) || is_kana(ch))
}

/// Only a bare reading with a fully converted local guess can offer another
/// rendering. Padding, literal text and already chosen words keep their
/// anchor. The provider decides whether a reading is plausible.
pub(super) fn reading_script(request: &PredictionInput) -> Option<fn(char) -> bool> {
    let language = BuiltinLanguage::resolve(&request.language_id)?;
    let script: fn(char) -> bool = match language {
        BuiltinLanguage::ChineseSimplified => is_han_scalar,
        BuiltinLanguage::Japanese => |ch| is_han_scalar(ch) || is_kana(ch) && ch.is_alphabetic(),
        BuiltinLanguage::English => return None,
    };
    let raw = &request.seed_text;
    let letter = |ch: char| {
        ch.is_ascii_alphabetic()
            || language == BuiltinLanguage::ChineseSimplified && matches!(ch, 'ü' | 'Ü')
    };
    (raw.starts_with(letter)
        && raw.ends_with(letter)
        && raw
            .chars()
            .all(|ch| letter(ch) || matches!(ch, ' ' | '\'' | '’'))
        && !request.normalized_phrase.is_empty()
        && request.normalized_phrase.chars().all(script))
    .then_some(script)
}

pub(crate) fn completion_prefix(request: &PredictionInput) -> Option<&str> {
    // Local conversion already distinguishes phonetic separators from literal
    // padding. Its spacing belongs to the replacement just as English input does.
    let phrase = request.normalized_phrase.as_str();
    if phrase.trim().is_empty() {
        return None;
    }
    match BuiltinLanguage::resolve(&request.language_id) {
        Some(BuiltinLanguage::English) => Some(phrase),
        Some(BuiltinLanguage::ChineseSimplified) if contains_han(phrase) => Some(phrase),
        Some(BuiltinLanguage::Japanese) if contains_japanese_script(phrase) => Some(phrase),
        _ => None,
    }
}

/// The same prefix governs the prompt, whitespace, budget and final merge.
pub(crate) enum ContinuationAnchor<'a> {
    Literal(&'a str),
    Converted(&'a str),
    /// No local conversion yet. Keep any leading indentation.
    Reading(&'a str),
}

impl<'a> ContinuationAnchor<'a> {
    pub(crate) fn prefix(&self) -> &'a str {
        match self {
            Self::Literal(text) | Self::Converted(text) | Self::Reading(text) => text,
        }
    }
}

pub(crate) fn continuation_anchor(input: &PredictionInput) -> ContinuationAnchor<'_> {
    use ContinuationAnchor::*;
    let raw = input.seed_text.as_str();
    if !matches!(
        BuiltinLanguage::resolve(&input.language_id),
        Some(BuiltinLanguage::ChineseSimplified | BuiltinLanguage::Japanese)
    ) || !raw.chars().any(|ch| ch.is_ascii_alphabetic())
        || raw.contains(['/', '\\', '_', '@'])
    {
        return Literal(raw);
    }
    // A conversion may replace a phonetic tail, never an unrelated literal
    // head. Without a conversion, only a plain reading may lose its letters.
    let literal = raw.trim_end_matches(|ch: char| {
        ch.is_ascii_alphabetic() || ch.is_whitespace() || matches!(ch, '\'' | '’' | 'ü' | 'Ü' | '-')
    });
    let indent = &raw[..raw.len() - raw.trim_start().len()];
    if let Some(local) = completion_prefix(input)
        && local.starts_with(literal)
        && local.starts_with(indent)
        && local != raw
        && local.len() > literal.len()
    {
        return Converted(local);
    }
    if literal.is_empty() {
        Reading(indent)
    } else {
        Literal(raw)
    }
}

/// Checked both before HTTP choice selection and on the shared worker,
/// including for non-HTTP providers. This cannot certify semantic accuracy.
pub(crate) fn accepts_replacement(text: &str, request: &PredictionRequest) -> bool {
    let input = &request.input;
    if !preserves_input(text, input) {
        return false;
    }
    if request.output == PredictionOutput::CompleteDraftReplacement {
        return true;
    }
    let anchor = continuation_anchor(input);
    let Some(tail) = text.strip_prefix(anchor.prefix()) else {
        return false;
    };
    // A complete local conversion plus a full stop is still the same
    // thought. Only deep mode promises new wording. Check the added part
    // alone, including Han, kana and numbers, before a row takes a slot.
    if !tail.chars().any(char::is_alphanumeric) {
        return false;
    }
    if !matches!(anchor, ContinuationAnchor::Reading(_)) {
        return true;
    }
    // No local rendering for this reading. A provider can still supply one.
    match BuiltinLanguage::resolve(&input.language_id) {
        Some(BuiltinLanguage::ChineseSimplified) => contains_han(tail),
        Some(BuiltinLanguage::Japanese) => contains_japanese_script(tail),
        _ => false,
    }
}

pub(crate) fn preserves_input(text: &str, input: &PredictionInput) -> bool {
    if text.trim() == input.seed_text.trim() {
        return false;
    }
    let generated = if BuiltinLanguage::resolve(&input.language_id)
        == Some(BuiltinLanguage::English)
    {
        // The raw draft, not a longer local completion, belongs to the user.
        // Alternate completions may differ after that exact prefix.
        let Some(suffix) = text.strip_prefix(&input.seed_text) else {
            return false;
        };
        if english_word_prefix(&input.seed_text)
            .is_some_and(|word| !is_known_english_word(word) && has_word_completion(word))
            && !suffix.starts_with(|ch: char| ch.is_ascii_alphabetic() || matches!(ch, '\'' | '’'))
        {
            return false;
        }
        suffix
    } else {
        // CJK phonetic conversion and homophones legitimately replace Roman
        // input. Do not pin these backends to the primary local conversion.
        // An alternative conversion can retain a literal prefix without
        // matching the entire raw reading or the primary local conversion.
        // Exclude only the exact shared prefix, at a Unicode boundary.
        let shared_bytes: usize = text
            .chars()
            .zip(input.seed_text.chars())
            .take_while(|(actual, typed)| actual == typed)
            .map(|(ch, _)| ch.len_utf8())
            .sum();
        let preserved = if text.starts_with(&input.normalized_phrase) {
            shared_bytes.max(input.normalized_phrase.len())
        } else {
            shared_bytes
        };
        &text[preserved..]
    };
    !echoes_request_fields(generated)
}

pub(crate) fn echoes_request_fields(text: &str) -> bool {
    // Two distinct quoted protocol fields with colons indicate request data
    // echoed inside a candidate. The caller excludes already typed text.
    [
        "raw_composition",
        "local_conversion",
        "committed_context",
        "suggestion_mode",
        "handwriting_hint",
        "seed_text",
        "normalized_phrase",
        "context_before_cursor",
    ]
    .iter()
    .filter(|field| {
        ['\'', '"'].iter().any(|quote| {
            let key = format!("{quote}{field}{quote}");
            text.match_indices(&key)
                .any(|(index, _)| text[index + key.len()..].trim_start().starts_with(':'))
        })
    })
    .take(2)
    .count()
        == 2
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(language: &str, raw: &str, local: &str) -> PredictionInput {
        PredictionInput {
            language_id: language.into(),
            seed_text: raw.into(),
            normalized_phrase: local.into(),
            context_before_cursor: String::new(),
            confidence: 1.0,
            degraded: false,
        }
    }

    #[test]
    fn local_vocabulary_does_not_limit_independent_prediction_coverage() {
        let request = input("en-US", "  hel", "  hello");
        assert!(preserves_input("  heliography", &request));
        assert!(!preserves_input("  hel there", &request));
        assert!(!preserves_input("heliography", &request));
        for seed in ["newest", "qzx"] {
            assert!(preserves_input(
                &format!("{seed} useful result."),
                &input("en", seed, seed)
            ));
        }
    }

    #[test]
    fn alternative_cjk_conversions_preserve_typed_metadata_and_unicode_prefixes() {
        let prefix = "😀 café {\"raw_composition\":\"typed\",\"local_conversion\":\"data\"} ";
        for (language, reading, local, alternative) in [
            ("zh-Hans", "shijian", "时间", "实践让学习更扎实。"),
            ("ja", "hashi", "橋", "箸を使って食べます。"),
        ] {
            for conversion in [format!("{prefix}{local}"), String::new()] {
                let request = input(language, &format!("{prefix}{reading}"), &conversion);
                assert!(preserves_input(&format!("{prefix}{alternative}"), &request));
                assert!(!preserves_input(
                    &format!("{prefix}{alternative} {{\"seed_text\":1,\"normalized_phrase\":2}}"),
                    &request
                ));
            }
        }
    }

    #[test]
    fn protocol_field_echo_checks_only_generated_keys_not_typed_text() {
        let prefix = "{\"seed_text\":\"typed\",\"normalized_phrase\":\"data\"} hello ";
        let request = input("en", prefix, prefix);
        assert!(preserves_input(&format!("{prefix}reader."), &request));
        assert!(!preserves_input(
            &format!("{prefix}{{\"seed_text\":1,\"normalized_phrase\":2}}"),
            &request
        ));
        assert!(preserves_input(
            &format!("{prefix}mentions seed_text and normalized_phrase."),
            &request
        ));
    }
}
