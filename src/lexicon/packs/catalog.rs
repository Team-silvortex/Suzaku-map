//! In-memory pack merging and ordered load reports; no filesystem access.
use super::super::{Lexicon, MAX_SOURCE_WORD_LAYERS, builtin};
use super::format::InstalledPack;
use super::{MAX_LANGUAGE_UNITS, MAX_PACKS};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Default, Serialize)]
pub struct LoadReport {
    pub loaded: Vec<String>,
    pub disabled: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Default)]
pub struct Catalog {
    pub(super) lexicons: BTreeMap<String, Lexicon>,
    pub report: LoadReport,
}

impl Catalog {
    /// Inspect one already-read registry generation, without filesystem access.
    pub fn from_installed(entries: &[InstalledPack]) -> Self {
        Self::from_entries(entries.iter().map(|entry| {
            entry.package.validate()?;
            Ok(entry.clone())
        }))
    }

    pub fn get(&self, language: &str) -> Option<&Lexicon> {
        self.lexicons.get(language).or_else(|| builtin(language))
    }

    pub(super) fn from_entries(
        entries: impl IntoIterator<Item = Result<InstalledPack, String>>,
    ) -> Self {
        let mut catalog = Self::default();
        let mut ids = HashSet::new();
        let mut budgets = BTreeMap::<String, usize>::new();
        for (index, entry) in entries.into_iter().enumerate() {
            // Disabled and malformed entries still occupy installed slots.
            // Stop at the first excess entry, including for direct API callers.
            if index >= MAX_PACKS {
                catalog
                    .report
                    .errors
                    .push("at most 16 packs may be installed".into());
                break;
            }
            let result = entry.and_then(|entry| {
                let pack = entry.package;
                let id = &pack.manifest.id;
                if !ids.insert(id.clone()) {
                    return Err(format!("{id}: duplicate installed package id"));
                }
                if !entry.enabled {
                    catalog.report.disabled.push(id.clone());
                    return Ok(());
                }
                let units = pack.units();
                let language = pack.manifest.language;
                let budget = budgets.entry(language.clone()).or_default();
                if *budget + units > MAX_LANGUAGE_UNITS {
                    return Err(format!(
                        "{id}: enabled packs exceed 4096 indexing units for {language}"
                    ));
                }
                catalog
                    .merge(language, id, pack.lexicon)
                    .map_err(|e| format!("{id}: {e}"))?;
                *budget += units;
                catalog.report.loaded.push(pack.manifest.id);
                Ok(())
            });
            if let Err(error) = result {
                catalog.report.errors.push(error);
            }
        }
        catalog
    }

    fn merge(&mut self, language: String, id: &str, incoming: Lexicon) -> Result<(), String> {
        let Some(target) = self.lexicons.get_mut(&language) else {
            // Publish the first copy only after a successful merge. A failed
            // first pack must still resolve to the shared built-in lexicon.
            let mut merged = builtin(&language).ok_or("unsupported language")?.clone();
            append(&mut merged, id, incoming)?;
            self.lexicons.insert(language, merged);
            return Ok(());
        };

        // append never rewrites accepted entries. Roll back just its four
        // tails on failure instead of copying the entire catalog per pack.
        let layers = target.word_layers.len();
        let readings = target.readings.len();
        let continuations = target.continuations.len();
        let endings = target.phrase_endings.len();
        let result = append(target, id, incoming);
        if result.is_err() {
            target.word_layers.truncate(layers);
            target.readings.truncate(readings);
            target.continuations.truncate(continuations);
            target.phrase_endings.truncate(endings);
        }
        result
    }
}

fn append(target: &mut Lexicon, id: &str, incoming: Lexicon) -> Result<(), String> {
    for mut layer in incoming.word_layers {
        layer.id = format!("{id}:{}", layer.id);
        layer.next_words = novel_pairs(target.next_words(), layer.next_words)?;
        target.word_layers.push(layer);
    }
    for entry in incoming.readings {
        if let Some(existing) = target
            .readings
            .iter()
            .find(|e| e.reading == entry.reading && e.text == entry.text)
        {
            if existing != &entry {
                return Err(format!("conflicting reading flags/type: {}", entry.reading));
            }
        } else {
            target.readings.push(entry);
        }
    }
    target
        .continuations
        .extend(novel_pairs(target.continuations(), incoming.continuations)?);
    target.phrase_endings.extend(novel_pairs(
        target.phrase_endings(),
        incoming.phrase_endings,
    )?);
    // Each pack was separately validated to at most eight layers. The runtime
    // aggregate is bounded by one <=64-layer source plus <=16 such packs, not
    // by the single-source cap (which must not erode pack capacity as it grows).
    target.validate_with_layer_limit(MAX_SOURCE_WORD_LAYERS + MAX_PACKS * 8)
}

fn novel_pairs<'a>(
    existing: impl Iterator<Item = (&'a str, &'a [String])>,
    incoming: Vec<(String, Vec<String>)>,
) -> Result<Vec<(String, Vec<String>)>, String> {
    if incoming.is_empty() {
        return Ok(incoming);
    }
    let existing: BTreeMap<_, _> = existing.collect();
    let mut output = Vec::with_capacity(incoming.len());
    for (key, values) in incoming {
        match existing.get(key.as_str()).copied() {
            Some(previous) if previous != values.as_slice() => {
                return Err(format!(
                    "context already exists with different values: {key}; use a more specific context"
                ));
            }
            Some(_) => {}
            None => output.push((key, values)),
        }
    }
    Ok(output)
}
