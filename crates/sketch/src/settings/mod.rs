// SPDX-License-Identifier: GPL-2.0-only
//! Per-document sketch authoring defaults and inference preference conversions.

mod inference;

pub use inference::SketchInferenceError;
pub use oblikovati_api::types::SketchSettings;
use oblikovati_api::wire::InferenceOptionsView;
use oblikovati_command_core::default_sketch_settings;

/// Service facade for per-document sketch settings and inference preference projection.
pub struct SketchSettingsService;

impl SketchSettingsService {
    /// Return canonical document sketch defaults rather than zero-value DTO fields (#3772).
    pub fn default_settings() -> SketchSettings {
        default_sketch_settings()
    }

    /// Resolve effective settings from an optional explicit document record.
    pub fn effective_settings(explicit: Option<&SketchSettings>) -> SketchSettings {
        explicit.cloned().unwrap_or_else(default_sketch_settings)
    }

    /// Project the frozen priority enum to the canonical inference wire view.
    pub fn inference_options_view(settings: &SketchSettings) -> InferenceOptionsView {
        inference::inference_options_view(settings)
    }

    /// Replace inference fields atomically while retaining grid, creation, and relax options.
    pub fn with_inference_options(
        settings: &SketchSettings,
        request: &InferenceOptionsView,
    ) -> Result<SketchSettings, SketchInferenceError> {
        inference::with_inference_options(settings, request)
    }
}
