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

/// `cargo xtask bdd run --jobs` starts this test in each of its jobs.
#[test]
#[ignore = "needs the queue of `cargo xtask bdd run --jobs`"]
fn queued_scenarios_use_the_native_window() {
    oblikovati_bdd::run_queued_scenarios().expect("scenarios of the queue");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod solid_model_features;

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
mod application_features;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
macro_rules! sketch3d_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::Sketch3d, $feature)
                .expect(concat!("sketch3d black-box BDD: ", $feature));
        }
    };
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod sketch3d_features {
    use super::*;
    sketch3d_feature_test!(
        sketch3d_scenarios_3d_transform,
        "3d-transform/3d-transform.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_arc_selection,
        "arc/arc-selection-fixture.feature"
    );
    sketch3d_feature_test!(sketch3d_scenarios_arc, "arc/arc.feature");
    sketch3d_feature_test!(sketch3d_scenarios_bend, "bend/bend.feature");
    sketch3d_feature_test!(
        sketch3d_scenarios_coincident,
        "coincident/coincident.feature"
    );
    sketch3d_feature_test!(sketch3d_scenarios_colinear, "colinear/colinear.feature");
    sketch3d_feature_test!(
        sketch3d_scenarios_construction,
        "construction/construction.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_curve_on_face,
        "curve-on-face/curve-on-face.feature"
    );
    sketch3d_feature_test!(sketch3d_scenarios_dimension, "dimension/dimension.feature");
    sketch3d_feature_test!(sketch3d_scenarios_equal, "equal/equal.feature");
    sketch3d_feature_test!(
        sketch3d_scenarios_equation_curve,
        "equation-curve/equation-curve.feature"
    );
    sketch3d_feature_test!(sketch3d_scenarios_extend, "extend/extend.feature");
    sketch3d_feature_test!(sketch3d_scenarios_fix, "fix/fix.feature");
    sketch3d_feature_test!(
        sketch3d_scenarios_helical_curve,
        "helical-curve/helical-curve.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_include_geometry,
        "include-geometry/include-geometry.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_insert_acad,
        "insert-acad/insert-acad.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_insert_points,
        "insert-points/insert-points.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_intersection_curve,
        "intersection-curve/intersection-curve.feature"
    );
    sketch3d_feature_test!(sketch3d_scenarios_line, "line/line.feature");
    sketch3d_feature_test!(sketch3d_scenarios_mirror, "mirror/mirror.feature");
    sketch3d_feature_test!(sketch3d_scenarios_on_face, "on-face/on-face.feature");
    sketch3d_feature_test!(sketch3d_scenarios_parallel, "parallel/parallel.feature");
    sketch3d_feature_test!(
        sketch3d_scenarios_parallel_x,
        "parallel-x/parallel-x.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_parallel_xy_plane,
        "parallel-xy-plane/parallel-xy-plane.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_parallel_xz_plane,
        "parallel-xz-plane/parallel-xz-plane.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_parallel_y,
        "parallel-y/parallel-y.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_parallel_yz_plane,
        "parallel-yz-plane/parallel-yz-plane.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_parallel_z,
        "parallel-z/parallel-z.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_perpendicular,
        "perpendicular/perpendicular.feature"
    );
    sketch3d_feature_test!(sketch3d_scenarios_point, "point/point.feature");
    sketch3d_feature_test!(
        sketch3d_scenarios_project_to_surface,
        "project-to-surface/project-to-surface.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_shared_tool_lifecycle,
        "shared-tool-lifecycle/shared-tool-lifecycle.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_show_constraints,
        "show-constraints/show-constraints.feature"
    );
    sketch3d_feature_test!(
        sketch3d_scenarios_silhouette_curve,
        "silhouette-curve/silhouette-curve.feature"
    );
    sketch3d_feature_test!(sketch3d_scenarios_smooth_g2, "smooth-g2/smooth-g2.feature");
    sketch3d_feature_test!(sketch3d_scenarios_spline, "spline/spline.feature");
    sketch3d_feature_test!(sketch3d_scenarios_split, "split/split.feature");
    sketch3d_feature_test!(sketch3d_scenarios_tangent, "tangent/tangent.feature");
    sketch3d_feature_test!(sketch3d_scenarios_trim, "trim/trim.feature");
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod advanced_surfacing_features;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod sketch_features;
