//! Shared presentation choices used by both native hosts and the GPU panel.
//!
//! These values require neither a renderer nor windowing dependencies. GPU
//! callers retain their original public paths through re-exports.

mod labels;
mod pages;
pub mod standalone;

pub use pages::{CandidatePage, NativeCandidatePage};

pub(super) use labels::model_label_for_seed;

pub use labels::{
    PREVIEW_CHARS, display_label, display_label_for_seed, fit_native_display_label_for_seed,
    native_display_label_for_seed,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontFaceChoice {
    Auto,
    Monaco,
    Menlo,
    Geneva,
    Helvetica,
    PingFang,
    ArialUnicode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePreset {
    Suzaku,
    Baihu,
    Qinglong,
    Xuanwu,
    Daylight,
    DeviceDark,
    HighContrast,
    Solarized,
}

impl ThemePreset {
    pub const ALL: [Self; 8] = [
        Self::Suzaku,
        Self::Baihu,
        Self::Qinglong,
        Self::Xuanwu,
        Self::Daylight,
        Self::DeviceDark,
        Self::Solarized,
        Self::HighContrast,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Suzaku => "suzaku",
            Self::Baihu => "baihu",
            Self::Qinglong => "qinglong",
            Self::Xuanwu => "xuanwu",
            Self::Daylight => "daylight",
            Self::DeviceDark => "device_dark",
            Self::HighContrast => "high_contrast",
            Self::Solarized => "solarized",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.id() == id)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Suzaku => "Suzaku",
            Self::Baihu => "白虎 · 米白",
            Self::Qinglong => "青龙 · 青紫",
            Self::Xuanwu => "玄武 · 靛蓝",
            Self::Daylight => "Daylight",
            Self::DeviceDark => "Device Dark",
            Self::HighContrast => "High Contrast",
            Self::Solarized => "Solarized",
        }
    }

    pub const fn is_guardian(self) -> bool {
        matches!(
            self,
            Self::Suzaku | Self::Baihu | Self::Qinglong | Self::Xuanwu
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceCaptureState {
    Idle,
    Listening,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoicePermissionState {
    Unknown,
    Ready,
    Pending,
    Denied,
    Error,
    Unavailable,
}

#[cfg(test)]
mod tests {
    use super::ThemePreset;

    #[test]
    fn theme_choices_preserve_their_order_ids_labels_and_guardian_membership() {
        let expected = [
            ("suzaku", "Suzaku", true),
            ("baihu", "白虎 · 米白", true),
            ("qinglong", "青龙 · 青紫", true),
            ("xuanwu", "玄武 · 靛蓝", true),
            ("daylight", "Daylight", false),
            ("device_dark", "Device Dark", false),
            ("solarized", "Solarized", false),
            ("high_contrast", "High Contrast", false),
        ];
        assert_eq!(ThemePreset::ALL.len(), expected.len());
        for (preset, (id, label, guardian)) in ThemePreset::ALL.into_iter().zip(expected) {
            assert_eq!(preset.id(), id);
            assert_eq!(preset.label(), label);
            assert_eq!(preset.is_guardian(), guardian);
            assert_eq!(ThemePreset::from_id(id), Some(preset));
        }
        assert_eq!(ThemePreset::from_id("unknown"), None);
    }

    #[cfg(feature = "gpu")]
    #[test]
    fn original_gpu_paths_reexport_the_exact_shared_types() {
        use super::{FontFaceChoice, VoiceCaptureState, VoicePermissionState};
        use crate::ime::gpu;

        let font: FontFaceChoice = gpu::FontFaceChoice::Auto;
        let theme: ThemePreset = gpu::ThemePreset::Suzaku;
        let capture: VoiceCaptureState = gpu::VoiceCaptureState::Idle;
        let permission: VoicePermissionState = gpu::VoicePermissionState::Unknown;
        assert_eq!(font, FontFaceChoice::Auto);
        assert_eq!(theme, ThemePreset::Suzaku);
        assert_eq!(capture, VoiceCaptureState::Idle);
        assert_eq!(permission, VoicePermissionState::Unknown);
    }
}
