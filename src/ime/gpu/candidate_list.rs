//! Flow the host's ordered suggestions through the same space as the numbered
//! cards. Browsing this list is a local view operation, never host navigation.
use crate::ime::companion::MAX_CANDIDATES;

/// Preview labels in host order. Kept only while the native list is open.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeCandidateList {
    pub labels: Vec<String>,
    position: Position,
}

/// A line number is only meaningful within one layout. Keep the first
/// choice on the line being read, even when it later shares a row.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Position {
    FollowSelection,
    Reading { source: usize, fraction: f32 },
    End,
}

/// The last drawn geometry is the authority for both touch and wheel scrolling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CandidateViewport {
    pub rect: [f32; 4],
    pub row_step: f32,
    pub offset_rows: f32,
    pub max_rows: f32,
    // Native frames contain at most MAX_CANDIDATES slots. No text or
    // click targets survive in the geometry used between paints.
    source_rows: [u8; MAX_CANDIDATES],
}

impl NativeCandidateList {
    pub fn new(labels: Vec<String>) -> Self {
        Self {
            labels,
            position: Position::FollowSelection,
        }
    }

    /// Resolve new input against the presented frame. Preserve sub-row
    /// motion across paints, including when only one row can be drawn.
    pub fn scroll_to(&mut self, view: CandidateViewport, offset: f32) -> bool {
        if view.max_rows == 0.0 || !offset.is_finite() {
            return false;
        }
        let position = if offset >= view.max_rows {
            Position::End
        } else {
            let offset = offset.max(0.0);
            let row = offset.round();
            let Some(source) = view.source_rows.iter().position(|&r| f32::from(r) == row) else {
                return false;
            };
            Position::Reading {
                source,
                fraction: offset - row,
            }
        };
        if self.position == position {
            return false;
        }
        self.position = position;
        true
    }

    pub fn scroll_viewport(&self, mut view: CandidateViewport) -> CandidateViewport {
        view.offset_rows = match self.position {
            Position::FollowSelection => view.offset_rows,
            Position::Reading { source, fraction } => {
                f32::from(view.source_rows[source]) + fraction
            }
            Position::End => view.max_rows,
        }
        .clamp(0.0, view.max_rows);
        view
    }

    pub(super) fn layout(
        &self,
        bounds: [f32; 4],
        rows: usize,
        selected: usize,
        gap: f32,
        minimum_width: f32,
        measure: impl Fn(&str) -> f32,
    ) -> (CandidateViewport, Vec<[f32; 4]>) {
        let [left, top, width, height] = bounds;
        let mut cards = Vec::with_capacity(self.labels.len());
        let mut start = 0;
        let mut used = 0.0;
        let mut row = 0;
        // A full-width sentence gets a line of its own. Short words share
        // the spare space on their line, in the original host order.
        let finish_line = |line: &mut [[f32; 4]], used: f32| {
            let extra = (width - used).max(0.0) / line.len().max(1) as f32;
            for (i, card) in line.iter_mut().enumerate() {
                card[0] += extra * i as f32;
                card[2] += extra;
            }
        };
        for label in &self.labels {
            let w = measure(label).max(minimum_width).min(width);
            if start < cards.len() && used + gap + w > width {
                finish_line(&mut cards[start..], used);
                start = cards.len();
                used = 0.0;
                row += 1;
            }
            if start < cards.len() {
                used += gap;
            }
            cards.push([left + used, row as f32, w, 0.0]);
            used += w;
        }
        finish_line(&mut cards[start..], used);
        let total = row + 1;
        let visible = rows.min(total).max(1);
        let max_rows = (total - visible) as f32;
        let mut source_rows = [u8::MAX; MAX_CANDIDATES];
        for (dest, card) in source_rows.iter_mut().zip(&cards) {
            *dest = card[1] as u8;
        }
        let mut view = self.scroll_viewport(CandidateViewport {
            rect: bounds,
            row_step: (height + gap) / visible as f32,
            offset_rows: cards
                .get(selected)
                .map_or(0.0, |card| card[1] + 1.0 - visible as f32),
            max_rows,
            source_rows,
        });
        // A short final page may leave just one row. At a half-step the
        // gap would clip both neighbours below the minimum hit height.
        // Snap only the drawn position. The controller keeps pixel deltas
        // so several small trackpad movements can still advance a row.
        if visible == 1 {
            view.offset_rows = view.offset_rows.round();
        }
        for card in &mut cards {
            card[1] = top + (card[1] - view.offset_rows) * view.row_step;
            card[3] = (view.row_step - gap).max(0.0);
        }
        (view, cards)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Deliberately repeat labels. Only the source position can identify
    // the same choice after a line gains or loses a neighbour.
    fn render(list: &NativeCandidateList, columns: u32, rows: usize) -> CandidateViewport {
        let bounds = [0.0, 0.0, columns as f32 * 100.0, 90.0];
        list.layout(bounds, rows, 0, 0.0, 100.0, |_| 100.0).0
    }

    #[test]
    fn middle_source_survives_regrouping_until_the_next_user_scroll() {
        let mut list = NativeCandidateList::new(vec!["同名".into(); MAX_CANDIDATES]);
        let narrow = render(&list, 1, 3);
        assert!(list.scroll_to(narrow, 7.25));
        let wide = render(&list, 2, 3);
        assert_eq!(wide.offset_rows, 3.25); // choices 6 and 7 share this row
        assert_eq!(render(&list, 4, 3).offset_rows, 1.25);
        assert_eq!(render(&list, 1, 3).offset_rows, 7.25);

        assert!(list.scroll_to(wide, 4.0));
        assert_eq!(render(&list, 1, 3).offset_rows, 8.0);
        // A deliberate scroll back to that row starts at its first word.
        assert!(list.scroll_to(wide, 3.0));
        assert_eq!(render(&list, 1, 3).offset_rows, 6.0);
    }

    #[test]
    fn one_visible_row_snaps_for_reading_without_losing_the_pixel_remainder() {
        let mut list = NativeCandidateList::new(vec!["word".into(); MAX_CANDIDATES]);
        let single = render(&list, 1, 1);
        assert!(list.scroll_to(single, 10.75));
        let wide = render(&list, 2, 1);
        assert_eq!(wide.offset_rows, 5.0);
        assert_eq!(list.scroll_viewport(wide).offset_rows, 4.75);
        assert!(!list.scroll_to(wide, f32::NAN));
        let fits = render(&list, 4, MAX_CANDIDATES);
        assert_eq!(fits.offset_rows, 0.0);
        assert!(!list.scroll_to(fits, 1.0));
        assert_eq!(render(&list, 1, 3).offset_rows, 10.75);
    }
}
