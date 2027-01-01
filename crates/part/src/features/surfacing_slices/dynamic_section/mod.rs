// SPDX-License-Identifier: GPL-2.0-only
//! Dynamic Section: parallel planes that show the sections of surfaces with their curvature (#4405).
//!
//! It is a view of the model. The document keeps the settings, and no feature comes from them. Only
//! the end of the tool with Persistent Sections makes curves, as a Contour.

mod evaluate;
mod first;
mod panel;
mod planes;
#[cfg(test)]
mod planes_tests;
mod settings;
#[cfg(test)]
mod tests;
mod wire;

use evaluate::{ShownDynamicSection, ShownSection};
use oblikovati_api::wire::DynamicSectionConfig;
pub(crate) use wire::try_dispatch_dynamic_section;

/// The name of the evaluation in the messages.
const NAME: &str = "dynamicSection";
pub(super) const DEFAULT_SAMPLES: usize = 50;
