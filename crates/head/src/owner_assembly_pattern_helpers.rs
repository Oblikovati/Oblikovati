// SPDX-License-Identifier: GPL-2.0-only
//! Pure recipe construction and transform expansion helpers for Assembly Component Pattern.
use oblikovati_gui::GuiAssemblyPatternRequest;
use oblikovati_model::assembly_pattern::{
    AssemblyPatternElement, AssemblyPatternMode, AssemblyPatternRecipe, circular_transforms,
    rectangular_transforms,
};

pub(super) fn recipe_from_request(
    id: u64,
    name: String,
    seed_occurrence: String,
    component: String,
    elements: Vec<AssemblyPatternElement>,
    request: &GuiAssemblyPatternRequest,
) -> AssemblyPatternRecipe {
    use crate::runtime::gui_dto_bridge as bridge;
    AssemblyPatternRecipe {
        id,
        name,
        mode: bridge::pattern_mode_from_gui(request.mode),
        seed_occurrence,
        component,
        column_axis: request.column_axis.map(bridge::pattern_axis_from_gui),
        column_count: request.column_count,
        column_spacing_mm: request.column_spacing_mm,
        column_reversed: request.column_reversed,
        row_axis: request.row_axis.map(bridge::pattern_axis_from_gui),
        row_count: request.row_count,
        row_spacing_mm: request.row_spacing_mm,
        row_reversed: request.row_reversed,
        circular_axis: request.circular_axis.map(bridge::pattern_axis_from_gui),
        circular_count: request.circular_count,
        circular_angle_deg: request.circular_angle_deg,
        circular_reversed: request.circular_reversed,
        circular_positioning: bridge::circular_positioning_from_gui(request.circular_positioning),
        circular_orientation: bridge::circular_orientation_from_gui(request.circular_orientation),
        circular_radius_point: request.circular_radius_point.clone(),
        elements,
    }
}

pub(super) fn pattern_instance_transforms(
    request: &GuiAssemblyPatternRequest,
    seed: &oblikovati_api::types::Matrix,
) -> Result<Vec<oblikovati_api::types::Matrix>, String> {
    use crate::runtime::gui_dto_bridge as bridge;
    match bridge::pattern_mode_from_gui(request.mode) {
        AssemblyPatternMode::Rectangular => {
            let col_axis = request
                .column_axis
                .map(bridge::pattern_axis_from_gui)
                .ok_or_else(|| {
                    "rectangular component pattern: expected a column direction axis".to_owned()
                })?;
            Ok(rectangular_transforms(
                seed,
                col_axis,
                request.column_count,
                request.column_spacing_mm,
                request.column_reversed,
                request.row_axis.map(bridge::pattern_axis_from_gui),
                request.row_count,
                request.row_spacing_mm,
                request.row_reversed,
            ))
        }
        AssemblyPatternMode::Circular => {
            let axis = request
                .circular_axis
                .map(bridge::pattern_axis_from_gui)
                .ok_or_else(|| "circular component pattern: expected a rotation axis".to_owned())?;
            Ok(circular_transforms(
                seed,
                axis,
                request.circular_count,
                request.circular_angle_deg,
                request.circular_reversed,
                bridge::circular_positioning_from_gui(request.circular_positioning),
                bridge::circular_orientation_from_gui(request.circular_orientation),
            ))
        }
        AssemblyPatternMode::Associative => {
            Err("associative component pattern: expected a feature pattern selection".into())
        }
    }
}
