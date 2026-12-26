//! In-memory transcript and pagination. A plan is display text only.
//! The page cache never stores GPU geometry or approval state.
use suzaku_map::ui::UiLanguage;
use unicode_width::UnicodeWidthChar;

pub(super) const MAX_MESSAGE_BYTES: usize = 8192;
pub(super) const MAX_MESSAGE_SCALARS: usize = 2000;
// A read can return 4096 ASCII bytes plus a "32. " prefix and newline per row.
// This limit applies only to the local transcript, never to model messages.
pub(super) const MAX_NATIVE_RESULT_SCALARS: usize =
    4096 + 5 * suzaku_map::ime::companion::MAX_CANDIDATES;
pub(super) const MAX_MESSAGES: usize = 16;
pub(super) const MAX_HISTORY_PAGE_SCALARS: usize = 512;

// Keep local transcript text out of diagnostics, preferences and model requests.
pub(super) struct Message {
    pub(super) role: &'static str,
    pub(super) text: String,
}

#[derive(Clone, Copy)]
enum HistoryFocus {
    Message,
    Proposal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct HistoryKey {
    revision: u64,
    language: UiLanguage,
    columns: usize,
    rows: usize,
}

// The full transcript is bounded by the retained messages and proposal. Only a
// single page is converted to glyph geometry; page boundaries use stable cells.
pub(super) struct HistoryPages {
    key: HistoryKey,
    pub(super) text: String,
    pub(super) starts: Vec<usize>,
}

#[derive(Default)]
pub(super) struct Transcript {
    messages: Vec<Message>,
    plan: Option<String>,
    revision: u64,
    pages: Option<HistoryPages>,
    page: usize,
    focus: Option<HistoryFocus>,
}

impl Transcript {
    pub(super) fn is_empty(&self) -> bool {
        self.messages.is_empty() && self.plan.is_none()
    }

    #[cfg(test)]
    pub(super) fn messages(&self) -> &[Message] {
        &self.messages
    }

    #[cfg(test)]
    pub(super) fn pages(&self) -> &HistoryPages {
        self.pages
            .as_ref()
            .expect("render history before reading it")
    }

    pub(super) fn plan(&self) -> Option<&str> {
        self.plan.as_deref()
    }

    pub(super) fn clear(&mut self) {
        self.messages.clear();
        self.plan = None;
        self.revision = self.revision.wrapping_add(1);
        self.pages = None;
        self.page = 0;
        self.focus = None;
    }

    pub(super) fn page_index(&self) -> usize {
        self.page
    }

    pub(super) fn page_count(&self) -> usize {
        self.pages.as_ref().map_or(1, |pages| pages.starts.len())
    }

    pub(super) fn go_to_page(&mut self, page: usize) -> bool {
        let page = page.min(self.page_count().saturating_sub(1));
        if self.page == page {
            return false;
        }
        self.page = page;
        self.focus = None;
        true
    }

    pub(super) fn add_message(&mut self, role: &'static str, text: &str) {
        let role = match role {
            "user" | "You" => "You",
            "assistant" | "Assistant" => "Assistant",
            _ => "System",
        };
        self.push_message(role, bounded_body(text, MAX_MESSAGE_SCALARS));
    }

    pub(super) fn add_native_result(&mut self, text: &str) {
        self.push_message("Assistant", bounded_body(text, MAX_NATIVE_RESULT_SCALARS));
    }

    fn push_message(&mut self, role: &'static str, text: String) {
        if self.messages.len() == MAX_MESSAGES {
            self.messages.remove(0);
        }
        self.messages.push(Message { role, text });
        self.revision = self.revision.wrapping_add(1);
        self.focus = Some(HistoryFocus::Message);
    }

    pub(super) fn set_plan(&mut self, plan: Option<&str>) -> bool {
        let plan = plan.map(|text| bounded_body(text, MAX_MESSAGE_SCALARS));
        if self.plan == plan {
            return false;
        }
        self.plan = plan;
        self.revision = self.revision.wrapping_add(1);
        if self.plan.is_some() {
            self.focus = Some(HistoryFocus::Proposal);
        }
        true
    }

    pub(super) fn history_text(&self, ui: UiLanguage) -> (String, usize, Option<usize>) {
        let mut text = String::new();
        let mut newest = 0;
        for message in &self.messages {
            newest = text.len();
            text.push_str(ui.tr(message.role));
            text.push('\n');
            append_visible_history(&mut text, &message.text);
            // A synthetic spacer could occupy the only row on a short page.
            // Keep the message's own line breaks, including blank lines.
            text.push('\n');
        }
        let proposal = self.plan.as_ref().map(|plan| {
            let start = text.len();
            text.push_str(ui.tr("Proposed local operation"));
            text.push('\n');
            append_visible_history(&mut text, plan);
            text.push('\n');
            start
        });
        (text, newest, proposal)
    }

    /// Reflow only when content, locale or the cell grid changes. A new
    /// layout invalidates the view's presented hit targets.
    pub(super) fn reflow(&mut self, ui: UiLanguage, columns: usize, rows: usize) -> bool {
        debug_assert!(columns > 0 && rows > 0);
        let key = HistoryKey {
            revision: self.revision,
            language: ui,
            columns,
            rows,
        };

        if self.pages.as_ref().is_some_and(|pages| pages.key == key) {
            return false;
        }
        let old_anchor = self
            .pages
            .as_ref()
            .and_then(|pages| pages.starts.get(self.page))
            .copied()
            .unwrap_or(0);
        let (text, newest, proposal) = self.history_text(ui);
        // Follow the first visible text in this section. A label or a
        // leading blank line can fill a short page on its own.
        let content = |offset| {
            let end = proposal
                .filter(|&start| start > offset)
                .unwrap_or(text.len());
            let Some((_, body)) = text[offset..end].split_once('\n') else {
                return offset;
            };
            let visible = body.trim_start();
            if visible.is_empty() {
                offset
            } else {
                end - visible.len()
            }
        };
        let anchor = match self.focus.take() {
            Some(HistoryFocus::Message) => content(newest),
            Some(HistoryFocus::Proposal) => content(proposal.unwrap_or(newest)),
            None => old_anchor,
        };
        let starts = history_page_starts(&text, columns, rows, newest, proposal);
        self.page = starts
            .partition_point(|start| *start <= anchor)
            .saturating_sub(1);
        self.pages = Some(HistoryPages { key, text, starts });
        true
    }

    pub(super) fn current_page(&self) -> &str {
        let pages = self.pages.as_ref().expect("reflow before rendering");
        let start = pages.starts[self.page];
        let end = pages
            .starts
            .get(self.page + 1)
            .copied()
            .unwrap_or(pages.text.len());
        &pages.text[start..end]
    }
}

fn append_visible_history(target: &mut String, text: &str) {
    for ch in text.chars() {
        if ch == '\n' {
            target.push(ch);
        } else if ch == '\t' {
            target.push_str("\\t");
        } else if UnicodeWidthChar::width(ch) == Some(0) {
            target.push_str(&format!("\\u{{{:x}}}", ch as u32));
        } else {
            target.push(ch);
        }
    }
}

// Each returned slice retains its line ending. The same iterator drives page
// boundaries and rendering, including wide characters at the right edge.
pub(super) fn history_rows(mut text: &str, columns: usize) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let mut used = 0;
        let mut end = text.len();
        for (offset, ch) in text.char_indices() {
            if ch == '\n' {
                end = offset + 1;
                break;
            }
            let width = UnicodeWidthChar::width(ch).unwrap_or(1).max(1);
            if used > 0 && used + width > columns {
                end = offset;
                break;
            }
            used += width;
        }
        let (line, rest) = text.split_at(end);
        text = rest;
        Some(line)
    })
}

fn history_page_starts(
    text: &str,
    columns: usize,
    rows: usize,
    newest: usize,
    proposal: Option<usize>,
) -> Vec<usize> {
    let mut starts = vec![0];
    if columns == 0 || rows == 0 {
        return starts;
    }
    let (mut offset, mut row, mut count) = (0, 0, 0);
    for line in history_rows(text, columns) {
        let scalars = line.chars().count();
        // Reserve one body row after the new message or operation heading.
        let heading = offset == newest || Some(offset) == proposal;
        if row == rows
            || (row > 0 && row + 1 == rows && heading)
            || count + scalars > MAX_HISTORY_PAGE_SCALARS
        {
            starts.push(offset);
            row = 0;
            count = 0;
        }
        row += 1;
        count += scalars;
        offset += line.len();
    }
    starts
}

fn bounded_body(text: &str, max_scalars: usize) -> String {
    let mut result = String::new();
    for ch in text.chars().take(max_scalars) {
        let ch = if ch.is_control() && ch != '\n' && ch != '\t' {
            ' '
        } else {
            ch
        };
        if result.len() + ch.len_utf8() > MAX_MESSAGE_BYTES {
            break;
        }
        result.push(ch);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unchanged_page_keeps_its_anchor_and_cached_text() {
        let mut history = Transcript::default();
        history.add_message("assistant", "one\ntwo\nthree\nfour");
        assert!(history.reflow(UiLanguage::English, 24, 2));
        assert!(history.go_to_page(1));
        let page = history.current_page().as_ptr();
        assert!(!history.reflow(UiLanguage::English, 24, 2));
        assert_eq!(history.page_index(), 1);
        assert_eq!(history.current_page().as_ptr(), page);
        assert!(history.reflow(UiLanguage::English, 24, 3));
        assert!(history.current_page().contains("two"));
    }

    #[test]
    fn clearing_discards_the_cached_proposal_and_its_page_focus() {
        let mut history = Transcript::default();
        history.add_message("user", "a request");
        assert!(history.set_plan(Some("proposed change")));
        assert!(history.reflow(UiLanguage::English, 32, 2));
        assert!(history.current_page().contains("proposed change"));
        assert!(!history.set_plan(Some("proposed change")));
        history.clear();
        assert!(history.is_empty());
        assert!(history.pages.is_none());
        assert!(history.focus.is_none());
        assert_eq!((history.page_index(), history.page_count()), (0, 1));
        history.add_message("user", "new question");
        assert!(history.reflow(UiLanguage::English, 32, 2));
        assert_eq!(history.current_page(), "You\nnew question\n");
    }
}
