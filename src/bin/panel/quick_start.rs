//! First draft cues are a projection of the real local editor. They never
//! synthesize text, select a candidate, change language or contact a provider.
use super::{PanelState, PanelWindowKind};
use std::path::Path;
use suzaku_map::ime::gpu::{InputMode, PanelChromeState, QuickStart};
use suzaku_map::platform::settings_host::display_settings_path;

#[derive(Default, PartialEq)]
enum Lesson {
    #[default]
    Inactive,
    Practice,
    Completed,
}

#[derive(Default)]
pub(super) struct Intro {
    pub requested: bool,
    pub registration_needed: bool,
    lesson: Lesson,
}

fn new_profile(display: &Path, ime: Option<&Path>) -> bool {
    // A failed parse, a dangling link or a permissions issue is not a new user.
    let missing = |path: &Path| {
        path.symlink_metadata()
            .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
    };
    missing(display) && ime.is_some_and(missing)
}

impl Intro {
    pub(super) fn at_launch() -> Self {
        Self {
            lesson: if new_profile(
                &display_settings_path(),
                suzaku_map::ime::settings::settings_path().as_deref(),
            ) {
                Lesson::Practice
            } else {
                Lesson::Inactive
            },
            ..Default::default()
        }
    }

    fn step(&self, chrome: &PanelChromeState, language: &str) -> QuickStart {
        if self.lesson == Lesson::Inactive
            || language != "en"
            || chrome.llm_enabled
            || chrome.keyboard_numeric
            || chrome.keyboard_shifted
            || chrome.active_input_mode != InputMode::VirtualKeyboard
            || !chrome.input_modes_expanded
            || chrome.seed_text.len() > "hello world".len()
            || chrome.caret_index != chrome.seed_text.chars().count()
        {
            return QuickStart::Help;
        }
        let history = chrome.composed_tokens.as_slice();
        if chrome.seed_text == "hello world" && history == ["hello", "world"] {
            return QuickStart::Done;
        }
        if self.lesson == Lesson::Completed {
            return QuickStart::Help;
        }
        let word = match chrome.seed_text.as_str() {
            "" => return QuickStart::Type('h'),
            "h" => return QuickStart::Type('e'),
            "he" => return QuickStart::Type('l'),
            "hel" if history.is_empty() => "hello",
            "hello" if history == ["hello"] => "world",
            _ => return QuickStart::Help,
        };
        chrome
            .next_token_candidates
            .iter()
            .take(6)
            .position(|item| item == word)
            .map_or(QuickStart::Help, |slot| QuickStart::Pick { slot, word })
    }

    pub(super) fn finish(&mut self, chrome: &PanelChromeState, language: &str) -> bool {
        if self.lesson != Lesson::Practice || self.step(chrome, language) != QuickStart::Done {
            return false;
        }
        self.lesson = Lesson::Completed;
        true
    }
}

impl PanelState {
    pub(super) fn show_quick_start(&self) -> bool {
        self.kind == PanelWindowKind::Main
            && !self.native.showing
            && !self.chrome.compact_mode
            && !self.chrome.settings_open
            && !self.text_input.composing()
            && !self
                .native
                .frame
                .as_ref()
                .is_some_and(|f| f.focused || f.private)
    }

    pub(super) fn project_intro(&self, chrome: &mut PanelChromeState, language: &str) {
        if self.show_quick_start() && chrome.input_modes_expanded {
            chrome.quick_start = Some(self.intro.step(chrome, language));
            chrome.registration_needed = self.intro.registration_needed
                && chrome.active_input_mode == InputMode::VirtualKeyboard;
        }
    }

    pub(super) fn remember_first_draft(&mut self) {
        if new_profile(
            &display_settings_path(),
            suzaku_map::ime::settings::settings_path().as_deref(),
        ) {
            // Save only the existing display preferences. No exercise text,
            // step counter or additional marker file is persisted.
            self.persist_display_settings();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_absent_settings_start_the_exercise() {
        let root = std::env::temp_dir().join(format!(
            "suzaku-intro-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir(&root).unwrap();
        let display = root.join("display");
        let ime = root.join("ime");
        assert!(new_profile(&display, Some(&ime)));
        assert!(!new_profile(&display, None));
        std::fs::write(&ime, "invalid settings").unwrap();
        assert!(!new_profile(&display, Some(&ime)));
        assert!(!new_profile(&ime, Some(&display)));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("missing"), &display).unwrap();
            assert!(!new_profile(&display, Some(&root.join("other"))));
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    fn keyboard(seed: &str) -> PanelChromeState {
        let mut chrome = PanelChromeState {
            input_modes_expanded: true,
            active_input_mode: InputMode::VirtualKeyboard,
            llm_enabled: false,
            ..Default::default()
        };
        chrome.set_seed_text(seed.into());
        chrome.move_caret_to_end();
        chrome
    }

    #[test]
    fn practice_uses_live_words_and_stops_after_one_draft() {
        use suzaku_map::panel_support::{CompletionHistory, composition_candidate_previews};
        let mut intro = Intro {
            lesson: Lesson::Practice,
            ..Default::default()
        };
        for (seed, key) in [("", 'h'), ("h", 'e'), ("he", 'l')] {
            assert_eq!(intro.step(&keyboard(seed), "en"), QuickStart::Type(key));
        }
        let mut engine = suzaku_map::ime::XRTabletImeEngine::new(Default::default());
        let mut history = CompletionHistory::default();
        let mut chrome = keyboard("hel");
        for word in ["hello", "world"] {
            engine.seed(&chrome.seed_text);
            let edits =
                composition_candidate_previews(&chrome.seed_text, "en", engine.candidates(), 6, 4)
                    .next_tokens;
            chrome.next_token_candidates = edits.iter().map(|item| item.label.clone()).collect();
            let slot = edits.iter().position(|item| item.label == word).unwrap();
            assert_eq!(intro.step(&chrome, "en"), QuickStart::Pick { slot, word });
            assert!(!intro.finish(&chrome, "en"));
            chrome = keyboard(&history.apply(&chrome.seed_text, &edits[slot]).unwrap());
            chrome.composed_tokens = history.labels();
        }
        assert_eq!(chrome.seed_text, "hello world");
        assert!(intro.finish(&chrome, "en"));
        assert_eq!(intro.step(&chrome, "en"), QuickStart::Done);
        assert!(!intro.finish(&chrome, "en"));
        assert_eq!(intro.step(&keyboard(""), "en"), QuickStart::Help);
        assert_eq!(intro.step(&keyboard("h"), "en"), QuickStart::Help);
    }

    #[test]
    fn practice_never_substitutes_a_missing_word_or_takes_over_other_input() {
        let intro = Intro {
            lesson: Lesson::Practice,
            ..Default::default()
        };
        assert_eq!(Intro::default().step(&keyboard(""), "en"), QuickStart::Help);
        assert_eq!(intro.step(&keyboard("hello"), "en"), QuickStart::Help);
        let mut chrome = keyboard("hel");
        chrome.next_token_candidates = vec!["help".into(); 6];
        chrome.next_token_candidates.push("hello".into());
        assert_eq!(intro.step(&chrome, "en"), QuickStart::Help);
        chrome.next_token_candidates.swap(1, 6);
        assert_eq!(
            intro.step(&chrome, "en"),
            QuickStart::Pick {
                slot: 1,
                word: "hello"
            }
        );
        for lang in ["zh", "ja"] {
            assert_eq!(intro.step(&chrome, lang), QuickStart::Help);
        }
        chrome.active_input_mode = InputMode::Translation;
        assert_eq!(intro.step(&chrome, "en"), QuickStart::Help);
        chrome.active_input_mode = InputMode::VirtualKeyboard;
        chrome.llm_enabled = true;
        assert_eq!(intro.step(&chrome, "en"), QuickStart::Help);
        chrome.llm_enabled = false;
        chrome.move_caret_left();
        assert_eq!(intro.step(&chrome, "en"), QuickStart::Help);
    }
}
