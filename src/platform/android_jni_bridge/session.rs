//! Android language codes and wire formats. The editor owns activation,
//! event dispatch and one-shot delivery of the prepared commit.
use crate::{
    ime::{
        CommitOptions, InputSource,
        candidates::CandidateChoice,
        editor::{EditorEvent, OfflineEditor},
        offline::OfflineSession,
    },
    languages::BuiltinLanguage,
};

pub(super) fn language(code: &str) -> Option<BuiltinLanguage> {
    Some(match code {
        "en" => BuiltinLanguage::English,
        "zh" => BuiltinLanguage::ChineseSimplified,
        "ja" => BuiltinLanguage::Japanese,
        _ => return None,
    })
}

pub(super) struct AndroidSession {
    editor: OfflineEditor,
}

impl Default for AndroidSession {
    fn default() -> Self {
        Self {
            editor: OfflineEditor::for_touch_keyboard(BuiltinLanguage::English),
        }
    }
}

impl AndroidSession {
    pub(super) fn input(&self) -> &OfflineSession {
        self.editor.input()
    }

    pub(super) fn activate(&mut self) {
        self.editor.set_conversion_only(false);
        self.editor.dispatch(EditorEvent::Activate);
    }

    pub(super) fn activate_conversion_only(&mut self) {
        self.editor.set_conversion_only(true);
        self.editor.dispatch(EditorEvent::Activate);
    }

    pub(super) fn deactivate(&mut self) {
        self.editor.dispatch(EditorEvent::Deactivate);
    }

    pub(super) fn clear(&mut self) {
        self.editor.dispatch(EditorEvent::Clear);
    }

    pub(super) fn set_language(&mut self, code: &str) -> bool {
        let Some(language) = language(code) else {
            return false;
        };
        self.editor.set_language(language);
        true
    }

    pub(super) fn replace(&mut self, text: &str) -> bool {
        self.editor
            .dispatch(EditorEvent::Replace(text, InputSource::OnScreenPanel))
    }

    pub(super) fn move_selection(&mut self, delta: isize) {
        self.editor.dispatch(EditorEvent::Move(delta));
    }

    pub(super) fn select(&mut self, index: usize) -> bool {
        self.editor.dispatch(EditorEvent::Select(index))
    }

    pub(super) fn page_candidates(&mut self, delta: isize) -> bool {
        self.editor.dispatch(EditorEvent::Page(delta))
    }

    pub(super) fn commit_selected(&mut self, force: bool) -> bool {
        self.editor
            .dispatch(EditorEvent::Commit(CommitOptions { force }))
    }

    pub(super) fn commit_candidate(
        &mut self,
        code: &str,
        spelling: &str,
        page: i32,
        index: i32,
        text: &str,
    ) -> bool {
        let (Some(language), Ok(page), Ok(slot)) = (
            language(code),
            usize::try_from(page),
            usize::try_from(index),
        ) else {
            return false;
        };
        self.editor.commit_candidate(CandidateChoice {
            language,
            spelling,
            page,
            slot,
            text,
        })
    }

    pub(super) fn take_last_commit(&mut self) -> Option<String> {
        self.editor.take_commit()
    }

    // The legacy payload has no page fields and defaults to slot zero.
    pub(super) fn render_payload(&self) -> Vec<String> {
        let page = self.input().page();
        let mut payload = Vec::with_capacity(page.candidates.len() + 2);
        payload.push(page.spelling.to_owned());
        payload.push(page.selected.unwrap_or_default().to_string());
        payload.extend(page.candidates.iter().map(|row| row.text.clone()));
        payload
    }

    pub(super) fn render_page(&self) -> Vec<String> {
        let page = self.input().page();
        let mut payload = Vec::with_capacity(page.candidates.len() + 4);
        payload.push(page.spelling.to_owned());
        payload.push(page.selected.map_or(-1, |index| index as i32).to_string());
        payload.push(page.index.to_string());
        payload.push(page.page_count.to_string());
        payload.extend(page.candidates.iter().map(|row| row.text.clone()));
        payload
    }

    // Read both pages under one session lock. Opening the expanded keyboard
    // must not page the live editor, move its highlight or prepare a commit.
    pub(super) fn render_candidates(&self) -> Vec<String> {
        let input = self.input();
        let mut payload = Vec::with_capacity(input.candidates().len() + 2);
        payload.push(input.spelling().to_owned());
        payload.push(input.page().index.to_string());
        payload.extend(input.candidates().iter().map(|row| row.text.clone()));
        payload
    }
}

#[cfg(test)]
mod tests;
