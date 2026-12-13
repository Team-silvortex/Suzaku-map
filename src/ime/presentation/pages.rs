//! Borrowed offline pages and the native panel's read-only page metadata.
use crate::ime::{
    Candidate,
    candidates::{CandidateNavigation, PAGE_SIZE, page_range},
};
use std::ops::Range;

/// A consistent, allocation-free view of the current page. All indices are
/// zero-based. The highlight can be off-page and is not an explicit choice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CandidatePage<'a> {
    pub spelling: &'a str,
    pub index: usize,
    pub page_count: usize,
    pub selected: Option<usize>,
    pub candidates: &'a [Candidate],
}

impl<'a> CandidatePage<'a> {
    pub(crate) fn new(
        spelling: &'a str,
        all: &'a [Candidate],
        index: usize,
        selected: usize,
    ) -> Self {
        let range = page_range(index, all.len());
        Self {
            spelling,
            index,
            page_count: all.len().div_ceil(PAGE_SIZE),
            selected: selected
                .checked_sub(range.start)
                .filter(|&slot| slot < range.len()),
            candidates: &all[range],
        }
    }

    pub fn text(&self, slot: usize) -> Option<&'a str> {
        self.candidates.get(slot).map(|row| row.text.as_str())
    }
}

/// Page geometry for native panels. Rows retain the host's absolute indices.
/// A busy page keeps its geometry and labels but has no actionable targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCandidatePage {
    pub start: usize,
    pub total: usize,
    pub busy: bool,
}

impl NativeCandidatePage {
    pub const SIZE: usize = PAGE_SIZE;

    pub fn new(selected: usize, total: usize, busy: bool) -> Self {
        let index = selected.min(total.saturating_sub(1)) / PAGE_SIZE;
        Self {
            start: index * PAGE_SIZE,
            total,
            busy,
        }
    }

    pub fn count(self) -> usize {
        self.total.div_ceil(PAGE_SIZE)
    }

    pub fn indices(self) -> Range<usize> {
        if !self.start.is_multiple_of(PAGE_SIZE) || self.start >= self.total {
            return 0..0;
        }
        page_range(self.start / PAGE_SIZE, self.total)
    }

    /// Each displayed number must have the exact source index on this page.
    /// A missing slot must never be replaced with its local display index.
    pub fn matches_rows(self, indices: &[usize], labels: usize) -> bool {
        let expected = self.indices();
        labels == expected.len() && expected.eq(indices.iter().copied())
    }

    pub fn target(self, forward: bool) -> Option<usize> {
        if self.busy || !self.start.is_multiple_of(PAGE_SIZE) {
            return None;
        }
        CandidateNavigation::Page(if forward { 1 } else { -1 }).selection(self.start, self.total)
    }
}
