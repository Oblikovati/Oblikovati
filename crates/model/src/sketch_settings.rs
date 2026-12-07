// SPDX-License-Identifier: GPL-2.0-only
//! Strangler delegation to `oblikovati-sketch` for sketch authoring defaults and inference options.

use crate::history::DocumentSnapshot;
pub use oblikovati_api::types::SketchSettings;
use oblikovati_api::wire::InferenceOptionsView;
pub use oblikovati_sketch::SketchInferenceError;
use oblikovati_sketch::SketchSettingsService;

/// Match the Go document defaults, rather than the API DTO's zero-value default (#3772).
pub fn default_sketch_settings() -> SketchSettings {
    SketchSettingsService::default_settings()
}

/// Project the frozen enum to the canonical inference view, including Go's unknown-enum marker.
pub fn inference_options_view(settings: &SketchSettings) -> InferenceOptionsView {
    SketchSettingsService::inference_options_view(settings)
}

/// Replace inference fields atomically while retaining grid, creation and relax options (#3773).
pub fn with_inference_options(
    settings: &SketchSettings,
    request: &InferenceOptionsView,
) -> Result<SketchSettings, SketchInferenceError> {
    SketchSettingsService::with_inference_options(settings, request)
}

impl DocumentSnapshot {
    /// Read authoring defaults without making an absent record explicit or dirty.
    pub fn effective_sketch_settings(&self) -> SketchSettings {
        SketchSettingsService::effective_settings(self.sketch_settings.as_ref())
    }
}
