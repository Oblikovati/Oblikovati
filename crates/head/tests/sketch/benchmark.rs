// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch` on the same native window and owner as the application scenarios.
use super::*;
#[path = "acad-import/mod.rs"]
mod acad_import;
#[path = "arc-center-point/steps.rs"]
mod arc_center_point;
#[path = "arc-tangent/steps.rs"]
mod arc_tangent;
#[path = "arc-three-point/steps.rs"]
mod arc_three_point;
#[path = "auto-dimension/steps.rs"]
mod auto_dimension;
#[path = "block-properties/mod.rs"]
mod block_properties;
#[path = "bridge-curve/steps.rs"]
mod bridge_curve;
#[path = "centerline/steps.rs"]
mod centerline;
#[cfg(target_os = "linux")]
#[path = "chamfer/advanced_steps.rs"]
mod chamfer_advanced_steps;
#[cfg(target_os = "linux")]
#[path = "chamfer/core_steps.rs"]
mod chamfer_core_steps;
#[cfg(target_os = "linux")]
#[path = "chamfer/helpers.rs"]
mod chamfer_helpers;
#[path = "circle-center-point/steps.rs"]
mod circle_center_point;
#[path = "circle-tangent/steps.rs"]
mod circle_tangent;
#[path = "coincident/context.rs"]
mod coincident_context;
#[path = "coincident/fixtures.rs"]
mod coincident_fixtures;
#[path = "coincident/junction.rs"]
mod coincident_junction;
#[path = "coincident/move_relation.rs"]
mod coincident_move_relation;
#[path = "coincident/multi_move.rs"]
mod coincident_multi_move;
#[path = "coincident/overlap.rs"]
mod coincident_overlap;
#[path = "coincident/points.rs"]
mod coincident_points;
#[path = "coincident/segments.rs"]
mod coincident_segments;
#[cfg(target_os = "linux")]
#[path = "collinear/ellipse.rs"]
mod collinear_ellipse;
#[cfg(target_os = "linux")]
#[path = "collinear/fixtures.rs"]
mod collinear_fixtures;
#[cfg(target_os = "linux")]
#[path = "concentric/circles.rs"]
mod concentric_circles;
#[cfg(target_os = "linux")]
#[path = "concentric/curves.rs"]
mod concentric_curves;
#[cfg(target_os = "linux")]
#[path = "concentric/fixtures.rs"]
mod concentric_fixtures;
#[cfg(target_os = "linux")]
#[path = "constraint_fixture.rs"]
mod constraint_fixture;
#[path = "constraint-glyph-hover/steps.rs"]
mod constraint_glyph_hover;
#[path = "constraint-inference-scope/steps.rs"]
mod constraint_inference_scope;
#[path = "constraint-settings/application_options.rs"]
mod constraint_settings_application_options;
#[path = "constraint-settings/glyph_native.rs"]
mod constraint_settings_glyph_native;
#[path = "constraint-settings/inference.rs"]
mod constraint_settings_inference;
#[path = "constraint-settings/inference_native.rs"]
mod constraint_settings_inference_native;
#[path = "constraint-settings/relax.rs"]
mod constraint_settings_relax;
#[cfg(target_os = "linux")]
#[path = "constraint-state-display/steps.rs"]
mod constraint_state_display;
#[path = "construction/steps.rs"]
mod construction;
#[path = "copy/circle_steps.rs"]
mod copy_circle_steps;
#[path = "copy/ellipse_steps.rs"]
mod copy_ellipse_steps;
#[path = "copy/helpers.rs"]
mod copy_helpers;
#[path = "copy/hourglass_steps.rs"]
mod copy_hourglass_steps;
#[path = "copy/precise_steps.rs"]
mod copy_precise_steps;
#[path = "create-block/mod.rs"]
mod create_block;
#[path = "degrees-of-freedom/steps.rs"]
mod degrees_of_freedom;
#[path = "dimension-aligned/steps.rs"]
mod dimension_aligned;
#[path = "dimension-angular/steps.rs"]
mod dimension_angular;
#[path = "dimension-arc-length/steps.rs"]
mod dimension_arc_length;
#[path = "dimension-diameter/steps.rs"]
mod dimension_diameter;
#[path = "dimension-driven/steps.rs"]
mod dimension_driven;
#[path = "dimension-edit/steps.rs"]
mod dimension_edit;
#[path = "dimension-expression/steps.rs"]
mod dimension_expression;
#[cfg(target_os = "linux")]
#[path = "dimension-label-overlap/native.rs"]
pub(super) mod dimension_label_overlap;
#[path = "dimension-linear/steps.rs"]
mod dimension_linear;
#[path = "dimension-radius/steps.rs"]
mod dimension_radius;
#[path = "dimension-settings/steps.rs"]
mod dimension_settings;
#[path = "edit-coordinate-system/mod.rs"]
mod edit_coordinate_system;
#[path = "ellipse/steps.rs"]
mod ellipse;
#[cfg(target_os = "linux")]
#[path = "equal/arc_circle.rs"]
mod equal_arc_circle;
#[cfg(target_os = "linux")]
#[path = "equal/circles.rs"]
mod equal_circles;
#[cfg(target_os = "linux")]
#[path = "equal/fixtures.rs"]
mod equal_fixtures;
#[path = "equation-curve/creation_steps.rs"]
mod equation_curve_creation_steps;
#[path = "equation-curve/editing_steps.rs"]
mod equation_curve_editing_steps;
#[path = "equation-curve/helpers.rs"]
mod equation_curve_helpers;
#[path = "equation-curve/polar_steps.rs"]
mod equation_curve_polar_steps;
#[path = "equation-curve/selection_context_steps.rs"]
mod equation_curve_selection_context_steps;
#[path = "equation-curve/selection_steps.rs"]
mod equation_curve_selection_steps;
#[path = "explode-block/steps.rs"]
mod explode_block;
#[path = "explode-block/history.rs"]
mod explode_block_history;
#[path = "extend/steps.rs"]
mod extend;
#[cfg(target_os = "linux")]
#[path = "fillet/advanced_steps.rs"]
mod fillet_advanced_steps;
#[cfg(target_os = "linux")]
#[path = "fillet/core_steps.rs"]
mod fillet_core_steps;
#[cfg(target_os = "linux")]
#[path = "fillet/helpers.rs"]
mod fillet_helpers;
#[cfg(target_os = "linux")]
#[path = "fix/fixtures.rs"]
mod fix_fixtures;
#[cfg(target_os = "linux")]
#[path = "fix/move_steps.rs"]
mod fix_move_steps;
#[path = "fixtures.rs"]
pub(super) mod fixtures;
#[path = "fixtures_midpoint.rs"]
mod fixtures_midpoint;
#[path = "geometry-format/mod.rs"]
mod geometry_format;
#[path = "geometry-properties/steps.rs"]
mod geometry_properties;
#[path = "geometry-text/mod.rs"]
mod geometry_text;
#[cfg(target_os = "linux")]
#[path = "horizontal/fixtures.rs"]
mod horizontal_fixtures;
#[cfg(target_os = "linux")]
#[path = "horizontal/points.rs"]
mod horizontal_points;
#[cfg(target_os = "linux")]
#[path = "horizontal/targets.rs"]
mod horizontal_targets;
#[path = "image/mod.rs"]
pub(super) mod image;
#[path = "insert-block/mod.rs"]
mod insert_block;
#[path = "line/steps.rs"]
mod line;
#[path = "line-midpoint/native.rs"]
mod line_midpoint;
#[path = "measure-entity-picking/steps.rs"]
mod measure_entity_picking;
#[path = "mirror/circle_measure_steps.rs"]
mod mirror_circle_measure_steps;
#[path = "mirror/core_steps.rs"]
mod mirror_core_steps;
#[path = "mirror/helpers.rs"]
mod mirror_helpers;
#[path = "mirror/multi_and_spline_steps.rs"]
mod mirror_multi_and_spline_steps;
#[path = "mirror/persistence_steps.rs"]
mod mirror_persistence_steps;
#[path = "move/cancel.rs"]
mod move_cancel;
#[path = "move/close.rs"]
mod move_close;
#[path = "move/fade.rs"]
mod move_fade;
#[path = "move/mixed.rs"]
mod move_mixed;
#[path = "move/pin.rs"]
mod move_pin;
#[path = "move/polar.rs"]
mod move_polar;
#[path = "move/precise.rs"]
mod move_precise;
#[path = "move/reset.rs"]
mod move_reset;
#[path = "new-sketch/steps.rs"]
mod new_sketch;
#[path = "new-sketch/face.rs"]
mod new_sketch_face;
#[path = "new-sketch/fixtures.rs"]
mod new_sketch_fixtures;
#[path = "new-sketch/startup_preference.rs"]
mod new_sketch_startup_preference;
#[path = "new-sketch/view_preference.rs"]
mod new_sketch_view_preference;
#[path = "new-sketch/work_plane.rs"]
mod new_sketch_work_plane;
#[path = "offset/circle_validation_steps.rs"]
mod offset_circle_validation_steps;
#[path = "offset/ellipse_steps.rs"]
mod offset_ellipse_steps;
#[path = "offset/helpers.rs"]
mod offset_helpers;
#[path = "offset/profile_steps.rs"]
mod offset_profile_steps;
#[path = "offset/projected_and_circle_steps.rs"]
mod offset_projected_and_circle_steps;
#[cfg(target_os = "linux")]
#[path = "parallel/ellipse.rs"]
mod parallel_ellipse;
#[cfg(target_os = "linux")]
#[path = "parallel/fixtures.rs"]
mod parallel_fixtures;
#[cfg(target_os = "linux")]
#[path = "parallel/history.rs"]
mod parallel_history;
#[path = "pattern-circular/mod.rs"]
mod pattern_circular;
#[path = "pattern-rectangular/mod.rs"]
mod pattern_rectangular;
#[cfg(target_os = "linux")]
#[path = "perpendicular/ellipse.rs"]
mod perpendicular_ellipse;
#[cfg(target_os = "linux")]
#[path = "perpendicular/fixtures.rs"]
mod perpendicular_fixtures;
#[cfg(target_os = "linux")]
#[path = "perpendicular/lines.rs"]
mod perpendicular_lines;
#[path = "point/steps.rs"]
mod point;
#[path = "points-import/mod.rs"]
mod points_import;
#[cfg(target_os = "linux")]
#[path = "polygon/dimension_steps.rs"]
mod polygon_dimension_steps;
#[cfg(target_os = "linux")]
#[path = "polygon/expression_steps.rs"]
mod polygon_expression_steps;
#[cfg(target_os = "linux")]
#[path = "polygon/helpers.rs"]
mod polygon_helpers;
#[cfg(target_os = "linux")]
#[path = "polygon/measure_steps.rs"]
mod polygon_measure_steps;
#[cfg(target_os = "linux")]
#[path = "polygon/placement_steps.rs"]
mod polygon_placement_steps;
#[cfg(target_os = "linux")]
#[path = "polygon/validation_steps.rs"]
mod polygon_validation_steps;
#[path = "precise-input/steps.rs"]
mod precise_input;
#[path = "project-cut-edges/mod.rs"]
mod project_cut_edges;
#[path = "project-dwg-geometry/mod.rs"]
mod project_dwg_geometry;
#[path = "project-flat-pattern/mod.rs"]
mod project_flat_pattern;
#[path = "project-geometry/mod.rs"]
mod project_geometry;
#[path = "project-to-3d-sketch/mod.rs"]
mod project_to_3d_sketch;
#[path = "rectangle-center/steps.rs"]
mod rectangle_center;
#[path = "rectangle-three-point/steps.rs"]
mod rectangle_three_point;
#[path = "rectangle-three-point-center/steps.rs"]
mod rectangle_three_point_center;
#[path = "rectangle-two-point/steps.rs"]
mod rectangle_two_point;
#[path = "rotate/constraint_steps.rs"]
mod rotate_constraint_steps;
#[path = "rotate/core_steps.rs"]
mod rotate_core_steps;
#[path = "rotate/helpers.rs"]
mod rotate_helpers;
#[path = "rotate/multi_policy_steps.rs"]
mod rotate_multi_policy_steps;
#[path = "scale/core_steps.rs"]
mod scale_core_steps;
#[path = "scale/ellipse_steps.rs"]
mod scale_ellipse_steps;
#[path = "scale/extra_steps.rs"]
mod scale_extra_steps;
#[path = "scale/helpers.rs"]
mod scale_helpers;
#[path = "scale/measure_steps.rs"]
mod scale_measure_steps;
#[path = "scale/policy_steps.rs"]
mod scale_policy_steps;
#[path = "scale/prompt_steps.rs"]
mod scale_prompt_steps;
#[path = "sketch-doctor/mod.rs"]
mod sketch_doctor;
#[path = "sketch-preferences/axes.rs"]
mod sketch_preferences_axes;
#[path = "sketch-preferences/hud.rs"]
mod sketch_preferences_hud;
#[path = "sketch-visibility/steps.rs"]
mod sketch_visibility;
#[path = "slot-arc/mod.rs"]
mod slot_arc;
#[cfg(target_os = "linux")]
#[path = "slot-center-point-arc/mod.rs"]
mod slot_center_point_arc;
#[cfg(target_os = "linux")]
#[path = "slot-center-point/edit_steps.rs"]
mod slot_center_point_edit_steps;
#[cfg(target_os = "linux")]
#[path = "slot-center-point/helpers.rs"]
mod slot_center_point_helpers;
#[cfg(target_os = "linux")]
#[path = "slot-center-point/measure_steps.rs"]
mod slot_center_point_measure_steps;
#[cfg(target_os = "linux")]
#[path = "slot-center-point/placement_steps.rs"]
mod slot_center_point_placement_steps;
#[cfg(target_os = "linux")]
#[path = "slot-center-to-center/helpers.rs"]
mod slot_center_to_center_helpers;
#[cfg(target_os = "linux")]
#[path = "slot-center-to-center/measure_steps.rs"]
mod slot_center_to_center_measure_steps;
#[cfg(target_os = "linux")]
#[path = "slot-center-to-center/placement_steps.rs"]
mod slot_center_to_center_placement_steps;
#[cfg(target_os = "linux")]
#[path = "slot-center-to-center/width_edit_steps.rs"]
mod slot_center_to_center_width_edit_steps;
#[cfg(target_os = "linux")]
#[path = "slot-overall/edit_steps.rs"]
mod slot_overall_edit_steps;
#[cfg(target_os = "linux")]
#[path = "slot-overall/helpers.rs"]
mod slot_overall_helpers;
#[cfg(target_os = "linux")]
#[path = "slot-overall/measure_steps.rs"]
mod slot_overall_measure_steps;
#[cfg(target_os = "linux")]
#[path = "slot-overall/placement_steps.rs"]
mod slot_overall_placement_steps;
#[cfg(target_os = "linux")]
#[path = "smooth/curves_and_curvature.rs"]
mod smooth_curves_and_curvature;
#[cfg(target_os = "linux")]
#[path = "smooth/helpers.rs"]
mod smooth_helpers;
#[cfg(target_os = "linux")]
#[path = "smooth/splines.rs"]
mod smooth_splines;
#[path = "snap-to-grid/steps.rs"]
mod snap_to_grid;
#[path = "spline-control-vertex/mod.rs"]
pub(in crate::native::gui_loop_tests::application_bdd) mod spline_control_vertex;
#[path = "spline-interpolation/steps.rs"]
mod spline_interpolation;
#[path = "split/steps.rs"]
mod split;
#[path = "stretch/core_steps.rs"]
mod stretch_core_steps;
#[path = "stretch/detached_steps.rs"]
mod stretch_detached_steps;
#[path = "stretch/dimension_steps.rs"]
mod stretch_dimension_steps;
#[path = "stretch/expression_steps.rs"]
mod stretch_expression_steps;
#[path = "stretch/geometry_helpers.rs"]
mod stretch_geometry_helpers;
#[path = "stretch/helpers.rs"]
mod stretch_helpers;
#[path = "stretch/measure_steps.rs"]
mod stretch_measure_steps;
#[path = "stretch/multi_steps.rs"]
mod stretch_multi_steps;
#[path = "stretch/policy_steps.rs"]
mod stretch_policy_steps;
#[path = "stretch/precise_steps.rs"]
mod stretch_precise_steps;
#[path = "stretch/prompt_steps.rs"]
mod stretch_prompt_steps;
#[path = "stretch/triad_steps.rs"]
mod stretch_triad_steps;
#[cfg(target_os = "linux")]
#[path = "symmetric/circles.rs"]
mod symmetric_circles;
#[cfg(target_os = "linux")]
#[path = "symmetric/fixtures.rs"]
mod symmetric_fixtures;
#[cfg(target_os = "linux")]
#[path = "symmetric/lines.rs"]
mod symmetric_lines;
#[cfg(target_os = "linux")]
#[path = "symmetric/points.rs"]
mod symmetric_points;
#[cfg(target_os = "linux")]
#[path = "tangent/circles.rs"]
mod tangent_circles;
#[cfg(target_os = "linux")]
#[path = "tangent/ellipse.rs"]
mod tangent_ellipse;
#[cfg(target_os = "linux")]
#[path = "tangent/fixtures.rs"]
mod tangent_fixtures;
#[path = "trim/steps.rs"]
mod trim;
#[cfg(target_os = "linux")]
#[path = "vertical/fixtures.rs"]
mod vertical_fixtures;
#[cfg(target_os = "linux")]
#[path = "vertical/lines.rs"]
mod vertical_lines;
#[cfg(target_os = "linux")]
#[path = "vertical/points.rs"]
mod vertical_points;
#[cfg(target_os = "linux")]
#[path = "vertical/targets.rs"]
mod vertical_targets;

#[path = "viewport-entity-interaction/steps.rs"]
mod viewport_entity_interaction;

#[path = "accepted_features.rs"]
mod accepted_features;
use accepted_features::ACCEPTED_FEATURES;
#[test]
fn sketch_step_binding_diagnostic() {
    super::binding_inventory::report_step_bindings(
        &feature_root("sketch"),
        accepted_sketch_feature,
        false,
    );
}

#[test]
fn sketch_scenarios_use_the_native_window() {
    std::thread::Builder::new()
        .name("sketch-scenarios".into())
        .stack_size(SCENARIO_STACK_BYTES)
        .spawn(|| {
            let _reports = report_destination::reserve(&world::reports_folder())
                .unwrap_or_else(|error| panic!("{error}"));
            run_scenarios(feature_root("sketch"), accepted_sketch_feature)
        })
        .unwrap()
        .join()
        .unwrap();
}
/// A folder asked for by name runs alone; otherwise only finished features count against the gate.
fn accepted_sketch_feature(feature: &cucumber::gherkin::Feature) -> bool {
    if std::env::var_os("OBK_BDD_FEATURE").is_some() {
        return true;
    }
    feature.path.as_ref().is_some_and(|path| {
        path.parent()
            .and_then(|folder| folder.file_name())
            .and_then(|name| name.to_str())
            .is_some_and(|name| ACCEPTED_FEATURES.contains(&name))
    })
}
