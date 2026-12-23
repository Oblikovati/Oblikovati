// SPDX-License-Identifier: GPL-2.0-only
/// Application preferences are independent of document history and solver policy.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SketchApplicationOptions {
    pub grid_spacing_cm: f64,
    pub grid_visible: bool,
    pub minor_grid_visible: bool,
    pub axes_visible: bool,
    pub grid_major_every: i64,
    pub snap_to_points: bool,
    pub snap_to_grid: bool,
    pub heads_up_display: bool,
    pub relax_mode: bool,
    pub pointer_input: bool,
    pub pointer_input_cartesian: bool,
    pub dimension_input: bool,
    pub dimension_input_cartesian: bool,
    pub create_dimensions_on_value_input: bool,
    pub auto_project_origin: bool,
    pub suppress_format_overrides: bool,
    pub auto_scale_on_initial_dimension: bool,
    pub show_constraints_for_selected_objects: bool,
}
impl Default for SketchApplicationOptions {
    fn default() -> Self {
        Self {
            grid_spacing_cm: 1.0,
            grid_visible: true,
            minor_grid_visible: true,
            axes_visible: true,
            grid_major_every: 5,
            snap_to_points: true,
            snap_to_grid: true,
            heads_up_display: true,
            relax_mode: false,
            pointer_input: true,
            pointer_input_cartesian: true,
            dimension_input: true,
            dimension_input_cartesian: false,
            create_dimensions_on_value_input: true,
            // Off, because no sketch projects the origin yet; the setter refuses a change (#4394).
            auto_project_origin: false,
            suppress_format_overrides: false,
            auto_scale_on_initial_dimension: false,
            show_constraints_for_selected_objects: false,
        }
    }
}
impl SketchApplicationOptions {
    /// Refuse a grid that cannot form finite model-space spacing; example: `options.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        if !self.grid_spacing_cm.is_finite() || self.grid_spacing_cm <= 0.0 {
            return Err(format!(
                "sketch grid spacing {} cm: expected a positive finite value",
                self.grid_spacing_cm
            ));
        }
        Ok(())
    }
}
/// Inject the one application preference owner across UI and automation calls.
pub trait SketchPreferenceAccess {
    /// Read the current validated options; example: `preferences.sketch_options().auto_project_origin`.
    fn sketch_options(&self) -> &SketchApplicationOptions;
    /// Persist before publishing a new group; failure must preserve current options.
    /// Example: `preferences.set_sketch_options(updated)?`.
    fn set_sketch_options(&mut self, options: SketchApplicationOptions) -> Result<(), String>;
}

/// Part defaults shared by desktop and automation, independent of document history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartApplicationOptions {
    pub look_at_sketch_plane: bool,
    pub chamfer_flat_corners: bool,
    pub startup_sketch_plane: Option<oblikovati_foundation::WorkPlaneOrigin>,
}
impl Default for PartApplicationOptions {
    fn default() -> Self {
        Self {
            look_at_sketch_plane: true,
            chamfer_flat_corners: true,
            startup_sketch_plane: None,
        }
    }
}
/// Access the application-owned Part settings.
pub trait PartPreferenceAccess {
    /// Read accepted Part settings; example: `preferences.part_options()`.
    fn part_options(&self) -> PartApplicationOptions;
    /// Persist before publication; example: `preferences.set_part_options(options)?`.
    fn set_part_options(&mut self, options: PartApplicationOptions) -> Result<(), String>;
}

/// Match canonical document sketch defaults rather than zero-value API DTO fields (#3772).
///
/// Example: `let defaults = default_sketch_settings();`
pub fn default_sketch_settings() -> oblikovati_api::types::SketchSettings {
    oblikovati_api::types::SketchSettings {
        infer_constraints: true,
        auto_apply_constraints: true,
        constraint_priority: oblikovati_api::types::PRIORITY_HORIZONTAL_VERTICAL,
        x_snap_spacing: 0.1,
        y_snap_spacing: 0.1,
        snaps_per_minor_grid: 1,
        minor_lines_per_major_grid_line: 10,
        persist_inferred_constraints: true,
        display_constraints_on_creation: true,
        edit_dimensions_when_created: true,
        over_constrained_behavior: oblikovati_api::types::OVER_CONSTRAINED_APPLY_DRIVEN,
        enable_relax_mode: false,
        keep_dimensions_with_equation_in_relax_mode: true,
        custom_inference_types: false,
        inference_types: Default::default(),
        custom_relax_types: false,
        relax_types: Default::default(),
    }
}
