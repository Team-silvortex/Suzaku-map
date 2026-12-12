//! Independent replay of first-seen ranks, including duplicate word positions.
use std::collections::{BTreeMap, HashSet};
use suzaku_map::lexicon::WordLayer;

fn words(layers: &[WordLayer]) -> impl Iterator<Item = String> + '_ {
    layers
        .iter()
        .flat_map(|layer| {
            layer
                .words
                .iter()
                .map(String::as_str)
                .chain(
                    layer
                        .next_words
                        .iter()
                        .flat_map(|(_, words)| words.iter().map(String::as_str)),
                )
                .chain(layer.sentences.iter().flat_map(|sentence| {
                    sentence
                        .split(|ch: char| !(ch.is_ascii_alphabetic() || matches!(ch, '\'' | '’')))
                        .filter(|word| !word.is_empty())
                }))
        })
        .map(|word| word.replace('’', "'").to_ascii_lowercase())
}
fn ranked_words(layers: &[WordLayer]) -> impl Iterator<Item = (String, usize)> + '_ {
    let mut seen = HashSet::new();
    words(layers)
        .enumerate()
        .filter_map(move |(rank, word)| seen.insert(word.clone()).then_some((word, rank)))
}

pub(super) fn indexed_occurrences(layers: &[WordLayer]) -> Vec<(String, usize)> {
    ranked_words(layers).collect()
}

pub(super) fn word_positions(layers: &[WordLayer]) -> BTreeMap<String, usize> {
    ranked_words(layers).collect()
}

pub(super) fn indexed_words(layers: &[WordLayer]) -> HashSet<String> {
    words(layers).collect()
}

pub(super) fn indexed_forms(layers: &[WordLayer]) -> Vec<String> {
    ranked_words(layers).map(|(word, _)| word).collect()
}

pub(super) fn hash_pairs<'a>(pairs: impl Iterator<Item = (&'a str, &'a [String])>) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for (context, values) in pairs {
        for text in std::iter::once(context).chain(values.iter().map(String::as_str)) {
            for byte in text.bytes().chain([0]) {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
        hash = (hash ^ 0xff).wrapping_mul(0x100000001b3);
    }
    hash
}

pub(super) fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}
