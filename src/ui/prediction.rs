//! Read-only presentation of a local engine's prediction state, never a request.
use super::UiLanguage;
use crate::{ime::PredictionStatus, prediction::PredictionError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PredictionNotice {
    Waiting,
    DeepWaiting,
    Received,
    /// A model row in the current projection. Numbers are one-based, local
    /// to this page and omitted while digits would type or switch tools.
    Suggestion {
        number: Option<usize>,
        sentence: bool,
    },
    Unavailable,
    Error(PredictionError),
}

impl PredictionNotice {
    pub fn from_state(status: PredictionStatus, error: Option<&PredictionError>) -> Option<Self> {
        match status {
            PredictionStatus::Disabled | PredictionStatus::Idle => None,
            PredictionStatus::Pending => Some(Self::Waiting),
            PredictionStatus::Ready => Some(Self::Received),
            PredictionStatus::Unavailable => {
                Some(error.cloned().map(Self::Error).unwrap_or(Self::Unavailable))
            }
        }
    }

    pub fn render(&self, ui: UiLanguage) -> String {
        match self {
            Self::Waiting => ui
                .tr("Waiting for model result; local input remains available")
                .into(),
            Self::DeepWaiting => ui.tr("Deep completion · Keep typing").into(),
            // Ready includes local corroboration, not necessarily a new AI row.
            Self::Received => ui
                .tr("Model response received; local candidates may be unchanged")
                .into(),
            Self::Suggestion { number, sentence } => match number {
                Some(number) => ui
                    .tr(if *sentence {
                        "AI sentence · Press {} to adopt"
                    } else {
                        "AI suggestion · Press {} to adopt"
                    })
                    .replace("{}", &number.to_string()),
                None => ui
                    .tr(if *sentence {
                        "AI sentence ready"
                    } else {
                        "AI suggestion ready"
                    })
                    .into(),
            },
            Self::Unavailable => ui.tr("Model unavailable; local candidates retained").into(),
            Self::Error(error) => ui.diagnostic(&error.to_string()).into_owned(),
        }
    }

    /// Shorter versions of the same state, in preference order. Keep actionable
    /// errors specific: a missing credential is not a timeout or a refusal.
    #[cfg(feature = "gpu")]
    pub(crate) fn title(&self, ui: UiLanguage, fits: impl Fn(&str) -> bool) -> String {
        let full = self.render(ui);
        if fits(&full) {
            return full;
        }
        let alternatives: &[&str] = match self {
            Self::Waiting => &["Model pending · Keep typing", "Model pending", "Pending"],
            Self::DeepWaiting => &["Deep completion…", "Deep…"],
            Self::Received => &["Model reply received", "Reply received", "Replied"],
            Self::Suggestion {
                number: Some(number),
                sentence,
            } => {
                let number = number.to_string();
                if *sentence {
                    let label = ui.tr("AI sentence · {}").replace("{}", &number);
                    if fits(&label) {
                        return label;
                    }
                }
                return ui.tr("AI · {}").replace("{}", &number);
            }
            Self::Suggestion { number: None, .. } => &["AI ready", "AI"],
            Self::Unavailable | Self::Error(PredictionError::Unavailable) => {
                &["Model unavailable", "Local input", "Local"]
            }
            Self::Error(PredictionError::Timeout) => {
                &["Timed out · Local input", "Timed out", "Timeout"]
            }
            Self::Error(PredictionError::NoCandidates) => &["No suggestions", "No hits"],
            Self::Error(_) => return full,
        };
        let mut label = full.as_str();
        for key in alternatives {
            label = ui.tr(key);
            if fits(label) {
                break;
            }
        }
        label.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_current_active_states_expose_a_notice() {
        for status in [PredictionStatus::Idle, PredictionStatus::Disabled] {
            assert_eq!(
                PredictionNotice::from_state(status, Some(&PredictionError::Timeout)),
                None
            );
        }
        assert_eq!(
            PredictionNotice::from_state(
                PredictionStatus::Pending,
                Some(&PredictionError::Timeout)
            ),
            Some(PredictionNotice::Waiting)
        );
        assert_eq!(
            PredictionNotice::from_state(PredictionStatus::Ready, None),
            Some(PredictionNotice::Received)
        );
        assert_eq!(
            PredictionNotice::from_state(PredictionStatus::Unavailable, None),
            Some(PredictionNotice::Unavailable)
        );
    }

    #[test]
    fn a_visible_suggestion_keeps_the_adoption_number_at_every_width() {
        for ui in UiLanguage::ALL
            .into_iter()
            .filter(|ui| *ui != UiLanguage::System)
        {
            for sentence in [false, true] {
                for number in [None, Some(1), Some(4), Some(6)] {
                    let notice = PredictionNotice::Suggestion { number, sentence };
                    let check = |s: String| {
                        assert!(!s.is_empty() && !s.contains("{}"));
                        assert_eq!(
                            s.chars().filter(char::is_ascii_digit).collect::<String>(),
                            number.map(|n| n.to_string()).unwrap_or_default()
                        );
                    };
                    check(notice.render(ui));
                    #[cfg(feature = "gpu")]
                    for budget in [0, 6, 12, 20, 50] {
                        check(notice.title(ui, |s| s.chars().count() <= budget));
                    }
                }
            }
        }
    }

    #[test]
    fn typed_errors_use_existing_exact_eight_language_diagnostics() {
        for ui in UiLanguage::ALL
            .into_iter()
            .filter(|ui| *ui != UiLanguage::System)
        {
            for error in [
                PredictionError::Timeout,
                PredictionError::MissingCredentials,
                PredictionError::CloudConsentRequired,
                PredictionError::HttpStatus(401),
                PredictionError::HttpStatus(404),
                PredictionError::HttpStatus(429),
                PredictionError::InvalidResponse,
                PredictionError::NoCandidates,
            ] {
                let expected = ui.diagnostic(&error.to_string()).into_owned();
                let notice =
                    PredictionNotice::from_state(PredictionStatus::Unavailable, Some(&error))
                        .unwrap();
                assert_eq!(notice.render(ui), expected);
            }
            let missing = PredictionNotice::Error(PredictionError::MissingCredentials).render(ui);
            assert_ne!(
                missing,
                PredictionNotice::Error(PredictionError::HttpStatus(401)).render(ui)
            );
            assert_ne!(
                missing,
                PredictionNotice::Error(PredictionError::CloudConsentRequired).render(ui)
            );
            assert!(!PredictionNotice::Received.render(ui).contains("AI"));
        }
    }
}
