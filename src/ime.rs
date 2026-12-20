//! Shared IME engine and GPU debug-companion entry points.

mod adoption;
pub mod candidate_mix;
pub mod candidates;
pub mod companion;
mod core_engine;
mod core_helpers;
#[cfg(feature = "gpu")]
mod core_icons_a;
#[cfg(feature = "gpu")]
mod core_icons_b;
pub mod editor;
pub mod offline;
mod prediction;
mod preferences;
pub mod presentation;
pub mod settings;
pub mod shortcuts;
pub mod tool_text;

pub use prediction::PredictionStatus;

pub use core_engine::*;
pub(crate) use core_helpers::*;
#[cfg(feature = "gpu")]
pub(crate) use core_icons_a::*;
#[cfg(feature = "gpu")]
pub(crate) use core_icons_b::*;

#[cfg(feature = "gpu")]
pub mod gpu;
