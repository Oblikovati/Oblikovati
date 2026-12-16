// SPDX-License-Identifier: GPL-2.0-only
//! Per-feature black-box `BddArea::Sketch` test targets for all pinned 2D `sketch` suites (#4306).

use oblikovati_bdd::{BddArea, run_area_feature_scenarios};

macro_rules! sketch_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Sketch, $feature)
                .expect(concat!("sketch black-box BDD: ", $feature));
        }
    };
}

sketch_feature_test!(sketch_acad_import, "acad-import");
sketch_feature_test!(sketch_arc_center_point, "arc-center-point");
sketch_feature_test!(sketch_arc_tangent, "arc-tangent");
sketch_feature_test!(sketch_arc_three_point, "arc-three-point");
sketch_feature_test!(sketch_auto_dimension, "auto-dimension");
sketch_feature_test!(sketch_block_properties, "block-properties");
sketch_feature_test!(sketch_bridge_curve, "bridge-curve");
sketch_feature_test!(sketch_centerline, "centerline");
sketch_feature_test!(sketch_chamfer, "chamfer");
sketch_feature_test!(sketch_circle_center_point, "circle-center-point");
sketch_feature_test!(sketch_circle_tangent, "circle-tangent");
sketch_feature_test!(sketch_coincident, "coincident");
sketch_feature_test!(sketch_collinear, "collinear");
sketch_feature_test!(sketch_concentric, "concentric");
sketch_feature_test!(sketch_constraint_glyph_hover, "constraint-glyph-hover");
sketch_feature_test!(
    sketch_constraint_inference_scope,
    "constraint-inference-scope"
);
sketch_feature_test!(sketch_constraint_settings, "constraint-settings");
sketch_feature_test!(sketch_constraint_state_display, "constraint-state-display");
sketch_feature_test!(sketch_construction, "construction");
sketch_feature_test!(sketch_copy, "copy");
sketch_feature_test!(sketch_create_block, "create-block");
sketch_feature_test!(sketch_degrees_of_freedom, "degrees-of-freedom");
sketch_feature_test!(sketch_dimension_aligned, "dimension-aligned");
sketch_feature_test!(sketch_dimension_angular, "dimension-angular");
sketch_feature_test!(sketch_dimension_arc_length, "dimension-arc-length");
sketch_feature_test!(sketch_dimension_diameter, "dimension-diameter");
sketch_feature_test!(sketch_dimension_driven, "dimension-driven");
sketch_feature_test!(sketch_dimension_edit, "dimension-edit");
sketch_feature_test!(sketch_dimension_expression, "dimension-expression");
sketch_feature_test!(sketch_dimension_linear, "dimension-linear");
sketch_feature_test!(sketch_dimension_radius, "dimension-radius");
sketch_feature_test!(sketch_dimension_settings, "dimension-settings");
sketch_feature_test!(sketch_edit_coordinate_system, "edit-coordinate-system");
sketch_feature_test!(sketch_ellipse, "ellipse");
sketch_feature_test!(sketch_equal, "equal");
sketch_feature_test!(sketch_equation_curve, "equation-curve");
sketch_feature_test!(sketch_explode_block, "explode-block");
sketch_feature_test!(sketch_extend, "extend");
sketch_feature_test!(sketch_fillet, "fillet");
sketch_feature_test!(sketch_fix, "fix");
sketch_feature_test!(sketch_geometry_format, "geometry-format");
sketch_feature_test!(sketch_geometry_properties, "geometry-properties");
sketch_feature_test!(sketch_geometry_text, "geometry-text");
sketch_feature_test!(sketch_horizontal, "horizontal");
sketch_feature_test!(sketch_image, "image");
sketch_feature_test!(sketch_insert_block, "insert-block");
sketch_feature_test!(sketch_line, "line");
sketch_feature_test!(sketch_line_midpoint, "line-midpoint");
sketch_feature_test!(sketch_measure_entity_picking, "measure-entity-picking");
sketch_feature_test!(sketch_mirror, "mirror");
sketch_feature_test!(sketch_move, "move");
sketch_feature_test!(sketch_new_sketch, "new-sketch");
sketch_feature_test!(sketch_offset, "offset");
sketch_feature_test!(sketch_parallel, "parallel");
sketch_feature_test!(sketch_pattern_circular, "pattern-circular");
sketch_feature_test!(sketch_pattern_rectangular, "pattern-rectangular");
sketch_feature_test!(sketch_perpendicular, "perpendicular");
sketch_feature_test!(sketch_point, "point");
sketch_feature_test!(sketch_points_import, "points-import");
sketch_feature_test!(sketch_polygon, "polygon");
sketch_feature_test!(sketch_precise_input, "precise-input");
sketch_feature_test!(sketch_project_cut_edges, "project-cut-edges");
sketch_feature_test!(sketch_project_dwg_geometry, "project-dwg-geometry");
sketch_feature_test!(sketch_project_flat_pattern, "project-flat-pattern");
sketch_feature_test!(sketch_project_geometry, "project-geometry");
sketch_feature_test!(sketch_project_to_3d_sketch, "project-to-3d-sketch");
sketch_feature_test!(sketch_rectangle_center, "rectangle-center");
sketch_feature_test!(sketch_rectangle_three_point, "rectangle-three-point");
sketch_feature_test!(
    sketch_rectangle_three_point_center,
    "rectangle-three-point-center"
);
sketch_feature_test!(sketch_rectangle_two_point, "rectangle-two-point");
sketch_feature_test!(sketch_region_properties, "region-properties");
sketch_feature_test!(sketch_rotate, "rotate");
sketch_feature_test!(sketch_scale, "scale");
sketch_feature_test!(sketch_shared_tool_lifecycle, "shared-tool-lifecycle");
sketch_feature_test!(sketch_sketch_doctor, "sketch-doctor");
sketch_feature_test!(sketch_sketch_preferences, "sketch-preferences");
sketch_feature_test!(sketch_sketch_visibility, "sketch-visibility");
sketch_feature_test!(sketch_slot_arc, "slot-arc");
sketch_feature_test!(sketch_slot_center_point, "slot-center-point");
sketch_feature_test!(sketch_slot_center_point_arc, "slot-center-point-arc");
sketch_feature_test!(sketch_slot_center_to_center, "slot-center-to-center");
sketch_feature_test!(sketch_slot_overall, "slot-overall");
sketch_feature_test!(sketch_smooth, "smooth");
sketch_feature_test!(sketch_snap_to_grid, "snap-to-grid");
sketch_feature_test!(sketch_spline_control_vertex, "spline-control-vertex");
sketch_feature_test!(sketch_spline_interpolation, "spline-interpolation");
sketch_feature_test!(sketch_split, "split");
sketch_feature_test!(sketch_stretch, "stretch");
sketch_feature_test!(sketch_symmetric, "symmetric");
sketch_feature_test!(sketch_tangent, "tangent");
sketch_feature_test!(sketch_text, "text");
sketch_feature_test!(sketch_trim, "trim");
sketch_feature_test!(sketch_vertical, "vertical");
sketch_feature_test!(
    sketch_viewport_entity_interaction,
    "viewport-entity-interaction"
);
