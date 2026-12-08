// SPDX-License-Identifier: GPL-2.0-only
//! Per-document sketch authoring defaults and inference preference conversions.

mod inference;

pub use inference::SketchInferenceError;
pub use oblikovati_api::types::SketchSettings;
use oblikovati_api::types::{OVER_CONSTRAINED_APPLY_DRIVEN, PRIORITY_HORIZONTAL_VERTICAL};
use oblikovati_api::wire::InferenceOptionsView;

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

/// Match the Go document defaults, rather than the API DTO's zero-value default (#3772).
fn default_sketch_settings() -> SketchSettings {
    SketchSettings {
        infer_constraints: true,
        auto_apply_constraints: true,
        constraint_priority: PRIORITY_HORIZONTAL_VERTICAL,
        x_snap_spacing: 0.1,
        y_snap_spacing: 0.1,
        snaps_per_minor_grid: 1,
        minor_lines_per_major_grid_line: 10,
        persist_inferred_constraints: true,
        display_constraints_on_creation: true,
        edit_dimensions_when_created: true,
        over_constrained_behavior: OVER_CONSTRAINED_APPLY_DRIVEN,
        enable_relax_mode: false,
        keep_dimensions_with_equation_in_relax_mode: true,
        custom_inference_types: false,
        inference_types: Default::default(),
        custom_relax_types: false,
        relax_types: Default::default(),
    }
}
