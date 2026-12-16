// SPDX-License-Identifier: GPL-2.0-only
//! Dedicated black-box Tier-3 BDD test entry points invoked by `cargo test -p oblikovati-bdd`
//! and `cargo xtask bdd {steps,run}` across all six areas against the pinned `MCAD-Scenarios`.

#![allow(unused_crate_dependencies)]

use oblikovati_bdd::{BddArea, run_area_step_diagnostic};
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use oblikovati_bdd::{
    run_area_feature_scenarios, run_area_feature_scenarios_shard, run_area_scenarios,
};

fn configured_area(default: BddArea) -> BddArea {
    match std::env::var("OBK_BDD_AREA") {
        Ok(raw) if !raw.trim().is_empty() => BddArea::parse(&raw).expect("valid OBK_BDD_AREA"),
        _ => default,
    }
}

#[test]
fn application_step_bindings_cover_selected_source() {
    let area = configured_area(BddArea::Application);
    let report = run_area_step_diagnostic(area).expect("step diagnostic should succeed");
    assert!(
        report.scenario_count >= 1,
        "area {} must contain at least 1 pinned scenario",
        area.as_str()
    );
}

#[test]
fn sketch_step_binding_diagnostic() {
    let report = run_area_step_diagnostic(BddArea::Sketch).expect("sketch step diagnostic");
    assert!(report.scenario_count >= 1);
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn application_scenarios_use_the_native_window() {
    let area = configured_area(BddArea::Application);
    run_area_scenarios(area).expect("application/selected area black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn sketch_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Sketch).expect("sketch black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn solid_model_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::SolidModel).expect("solid-model black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! assembly_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Assembly, $feature)
                .expect(concat!("assembly black-box BDD: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! assembly_feature_shard_test {
    ($fn_name:ident, $feature:literal, $idx:literal, $total:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios_shard(BddArea::Assembly, $feature, $idx, $total)
                .expect(concat!("assembly black-box BDD shard: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod assembly_features {
    use super::*;
    assembly_feature_test!(
        assembly_scenarios_bom,
        "assembly-bill-of-materials/assembly-bill-of-materials.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_browser_tree,
        "assembly-browser-tree/assembly-browser-tree.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_component_copy,
        "assembly-component-copy/assembly-component-copy.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_component_mirror,
        "assembly-component-mirror/assembly-component-mirror.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_component_pattern,
        "assembly-component-pattern/assembly-component-pattern.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_component_placement,
        "assembly-component-placement/assembly-component-placement.feature"
    );
    assembly_feature_shard_test!(
        assembly_scenarios_constraint_dialog_s1,
        "assembly-constraint-dialog/assembly-constraint-dialog.feature",
        0,
        3
    );
    assembly_feature_shard_test!(
        assembly_scenarios_constraint_dialog_s2,
        "assembly-constraint-dialog/assembly-constraint-dialog.feature",
        1,
        3
    );
    assembly_feature_shard_test!(
        assembly_scenarios_constraint_dialog_s3,
        "assembly-constraint-dialog/assembly-constraint-dialog.feature",
        2,
        3
    );
    assembly_feature_test!(
        assembly_scenarios_constraint_set,
        "assembly-constraint-set/assembly-constraint-set.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_document_basics,
        "assembly-document-basics/assembly-document-basics.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_document_creation,
        "assembly-document-creation/assembly-document-creation.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_document_loading,
        "assembly-document-loading/assembly-document-loading.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_document_saving,
        "assembly-document-saving/assembly-document-saving.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_finish,
        "assembly-finish/assembly-finish.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_free_move,
        "assembly-free-move/assembly-free-move.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_in_place,
        "assembly-in-place-component/assembly-in-place-component.feature"
    );
    assembly_feature_shard_test!(
        assembly_scenarios_joint_dialog_s1,
        "assembly-joint-dialog/assembly-joint-dialog.feature",
        0,
        2
    );
    assembly_feature_shard_test!(
        assembly_scenarios_joint_dialog_s2,
        "assembly-joint-dialog/assembly-joint-dialog.feature",
        1,
        2
    );
    assembly_feature_test!(
        assembly_scenarios_root_context_menu,
        "assembly-root-context-menu/assembly-root-context-menu.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_simplify,
        "assembly-simplify/assembly-simplify.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_common_occ_menu,
        "common-occurrence-context-menu/common-occurrence-context-menu.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_conflict,
        "common-relationship-conflict/common-relationship-conflict.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_drive,
        "common-relationship-drive/common-relationship-drive.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_edit,
        "common-relationship-edit/common-relationship-edit.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_other_half,
        "common-relationship-other-half/common-relationship-other-half.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_placement,
        "common-relationship-placement/common-relationship-placement.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_suppression,
        "common-relationship-suppression/common-relationship-suppression.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_rel_visibility,
        "common-relationship-visibility/common-relationship-visibility.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_browser_tree,
        "occurrence-browser-tree/occurrence-browser-tree.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_enabled,
        "occurrence-enabled/occurrence-enabled.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_grounding,
        "occurrence-grounding/occurrence-grounding.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_selection,
        "occurrence-selection/occurrence-selection.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_suppression,
        "occurrence-suppression/occurrence-suppression.feature"
    );
    assembly_feature_test!(
        assembly_scenarios_occ_visibility,
        "occurrence-visibility/occurrence-visibility.feature"
    );
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! drawing_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Drawing, $feature)
                .expect(concat!("drawing black-box BDD: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod drawing_features {
    use super::*;
    drawing_feature_test!(drawing_scenarios_sheets, "sheets/sheets.feature");
    drawing_feature_test!(drawing_scenarios_base_view, "base-view/base-view.feature");
    drawing_feature_test!(
        drawing_scenarios_projected_view,
        "projected-view/projected-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_auxiliary_view,
        "auxiliary-view/auxiliary-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_section_view,
        "section-view/section-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_detail_view,
        "detail-view/detail-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_break_view,
        "break-view/break-view.feature"
    );
    drawing_feature_test!(drawing_scenarios_break_out, "break-out/break-out.feature");
    drawing_feature_test!(drawing_scenarios_crop_view, "crop-view/crop-view.feature");
    drawing_feature_test!(
        drawing_scenarios_slice_view,
        "slice-view/slice-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_overlay_view,
        "overlay-view/overlay-view.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_view_shared,
        "drawing-view-shared/drawing-view-shared.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_general_dimension,
        "general-dimension/general-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_baseline_dimension,
        "baseline-dimension/baseline-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_baseline_dimension_set,
        "baseline-dimension-set/baseline-dimension-set.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_ordinate_dimension,
        "ordinate-dimension/ordinate-dimension.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_ordinate_dimension_set,
        "ordinate-dimension-set/ordinate-dimension-set.feature"
    );
    drawing_feature_test!(
        drawing_scenarios_general_table,
        "general-table/general-table.feature"
    );
    drawing_feature_test!(drawing_scenarios_text_note, "text-note/text-note.feature");
    drawing_feature_test!(
        drawing_scenarios_leader_text,
        "leader-text/leader-text.feature"
    );
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[test]
fn sketch3d_scenarios_use_the_native_window() {
    run_area_scenarios(BddArea::Sketch3d).expect("sketch3d black-box BDD scenarios");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! sketch_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Sketch, $feature)
                .expect(concat!("sketch black-box BDD: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod sketch_features {
    use super::*;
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
}
