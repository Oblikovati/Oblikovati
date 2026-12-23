// SPDX-License-Identifier: GPL-2.0-only

//! The API view of the sketch options that the application keeps (#4308).

use oblikovati_api::{
    Error,
    wire::{HeadsUpDisplayOptionsView, SketchOptionsView},
};
use oblikovati_command_core::SketchApplicationOptions;

pub(super) fn view(options: &SketchApplicationOptions) -> SketchOptionsView {
    SketchOptionsView {
        grid_spacing_cm: options.grid_spacing_cm,
        grid_visible: options.grid_visible,
        grid_major_every: options.grid_major_every,
        snap_to_points: options.snap_to_points,
        snap_to_grid: options.snap_to_grid,
        auto_project_origin: options.auto_project_origin,
    }
}

/// The options after an API write. The view has no fields for the other options (#2016), thus they
/// keep their values.
pub(super) fn merged(
    current: &SketchApplicationOptions,
    view: &SketchOptionsView,
) -> Result<SketchApplicationOptions, Error> {
    let options = SketchApplicationOptions {
        grid_spacing_cm: view.grid_spacing_cm,
        grid_visible: view.grid_visible,
        grid_major_every: view.grid_major_every,
        snap_to_points: view.snap_to_points,
        snap_to_grid: view.snap_to_grid,
        auto_project_origin: view.auto_project_origin,
        ..current.clone()
    };
    options.validate().map_err(Error)?;
    Ok(options)
}

/// The heads-up display part of the sketch options. There is one store, because
/// `application.setHeadsUpDisplayOptions` and the sketch options describe the same input.
pub(super) fn hud_view(options: &SketchApplicationOptions) -> HeadsUpDisplayOptionsView {
    HeadsUpDisplayOptionsView {
        enabled: options.heads_up_display,
        pointer_input_enabled: options.pointer_input,
        pointer_input_in_cartesian_coordinates: options.pointer_input_cartesian,
        dimension_input_enabled: options.dimension_input,
        dimension_input_in_cartesian_coordinates: options.dimension_input_cartesian,
        create_dimensions_on_value_input: options.create_dimensions_on_value_input,
    }
}

pub(super) fn with_hud(
    current: &SketchApplicationOptions,
    view: &HeadsUpDisplayOptionsView,
) -> SketchApplicationOptions {
    SketchApplicationOptions {
        heads_up_display: view.enabled,
        pointer_input: view.pointer_input_enabled,
        pointer_input_cartesian: view.pointer_input_in_cartesian_coordinates,
        dimension_input: view.dimension_input_enabled,
        dimension_input_cartesian: view.dimension_input_in_cartesian_coordinates,
        create_dimensions_on_value_input: view.create_dimensions_on_value_input,
        ..current.clone()
    }
}
