//! Input decisions over ranked candidates. No formatted labels, widget
//! coordinates or platform callbacks participate in choosing an edit.
use crate::languages::BuiltinLanguage;
use std::ops::Range;

/// The ranking budget, offline keyboard and native lookup share six slots.
pub const PAGE_SIZE: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CandidateKind {
    #[default]
    Unspecified,
    Literal,
    Word,
    Sentence,
}
impl CandidateKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Unspecified => "unknown",
            Self::Literal => "literal",
            Self::Word => "word",
            Self::Sentence => "sentence",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "unknown" => Some(Self::Unspecified),
            "literal" => Some(Self::Literal),
            "word" => Some(Self::Word),
            "sentence" => Some(Self::Sentence),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CandidateSource {
    #[default]
    Local,
    Model,
}
impl CandidateSource {
    pub fn id(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Model => "model",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "local" => Some(Self::Local),
            "model" => Some(Self::Model),
            _ => None,
        }
    }
}

/// A deliberate tap on a specific offline suggestion. Use the raw text from
/// the original page, never a numbered, decorated or truncated caption.
/// The host must also validate the source field and the lifetime of the press.
#[derive(Clone, Copy)]
pub struct CandidateChoice<'a> {
    pub language: BuiltinLanguage,
    pub spelling: &'a str,
    pub page: usize,
    pub slot: usize,
    pub text: &'a str,
}

/// A relative gesture. Native hosts select the first row of the next page.
/// Offline keyboards browse pages without changing the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateNavigation {
    Move(isize),
    Page(isize),
}

impl CandidateNavigation {
    /// Resolve an absolute selection. A clamped no-op must not lock prediction
    /// or consume adoption undo, even at the last row of a short page.
    pub fn selection(self, selected: usize, total: usize) -> Option<usize> {
        if selected >= total {
            return None;
        }
        match self {
            Self::Move(delta) => {
                let next = selected.saturating_add_signed(delta).min(total - 1);
                (next != selected).then_some(next)
            }
            Self::Page(delta) => {
                page_offset(selected / PAGE_SIZE, total, delta).map(|page| page * PAGE_SIZE)
            }
        }
    }
}

pub(crate) fn page_offset(current: usize, total: usize, delta: isize) -> Option<usize> {
    let count = total.div_ceil(PAGE_SIZE);
    let next = current.checked_add_signed(delta)?;
    (current < count && next < count && current != next).then_some(next)
}

/// A page outside the available list is empty, never a fallback to page zero.
pub(crate) fn page_range(page: usize, total: usize) -> Range<usize> {
    let start = page.saturating_mul(PAGE_SIZE).min(total);
    start..start.saturating_add(PAGE_SIZE).min(total)
}

#[cfg(test)]
mod tests {
    use super::{CandidateNavigation::*, *};

    #[test]
    fn short_pages_and_extreme_offsets_never_wrap_to_a_valid_slot() {
        for total in [0, 1, 6, 7, 12, 13, 32, usize::MAX] {
            let count = total.div_ceil(PAGE_SIZE);
            assert!(page_range(count, total).is_empty());
            assert!(page_range(usize::MAX, total).is_empty());
            assert_eq!(page_offset(count, total, -1), None);
            assert_eq!(page_offset(0, total, isize::MIN), None);
            assert_eq!(page_offset(0, total, isize::MAX), None);
            assert_eq!(Move(-1).selection(total, total), None);
            if total > 0 {
                let last = page_range(count - 1, total);
                assert_eq!(last.end, total);
                assert!((1..=PAGE_SIZE).contains(&last.len()));
                assert_eq!(Page(1).selection(total - 1, total), None);
                assert_eq!(Move(1).selection(total - 1, total), None);
            }
        }
    }

    #[test]
    fn navigation_distinguishes_rows_from_pages_and_ignores_no_ops() {
        assert_eq!(Move(1).selection(3, 7), Some(4));
        assert_eq!(Page(1).selection(3, 7), Some(6));
        assert_eq!(Page(-1).selection(6, 7), Some(0));
        assert_eq!(Page(0).selection(3, 7), None);
        assert_eq!(Page(-1).selection(3, 7), None);
        assert_eq!(Move(0).selection(3, 7), None);
        assert_eq!(Move(isize::MAX).selection(3, 7), Some(6));
        assert_eq!(Move(isize::MIN).selection(3, 7), Some(0));
    }
}
