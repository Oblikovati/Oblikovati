// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for all 43 Curves, Keypoints, and Blend Curves
//! Class-A surfacing features (M49 Wave 10-B; #4250, #4254, #4261).

mod steps_blend_curves;
mod steps_blend_curves_b;
mod steps_cos_eval;
mod steps_cos_mesh;
mod steps_curve_edit_a;
mod steps_curve_edit_b;
mod steps_curve_edit_c;
mod steps_keypoints;
mod steps_keypoints_b;
mod steps_panels;
mod world;

use cucumber::{World as _, WriterExt as _, writer, writer::Stats as _};
use world::{CurvesExtWorld, resolve_bdd_root};

fn run_curves_ext_feature(rel_feature: &str, min_steps: usize) {
    let Some(root) = resolve_bdd_root() else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let feature_path = root.join(rel_feature);
    assert!(
        feature_path.is_file(),
        "feature file missing: {}",
        feature_path.display()
    );
    let name = rel_feature.to_string();
    std::thread::Builder::new()
        .name(format!("bdd-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                CurvesExtWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .run(feature_path),
            );
            assert_eq!(result.failed_steps(), 0, "failed steps in {name}");
            assert_eq!(result.skipped_steps(), 0, "skipped steps in {name}");
            assert!(
                result.passed_steps() >= min_steps,
                "expected >= {min_steps} passed steps in {name}, got {}",
                result.passed_steps()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

macro_rules! curves_ext_feature_tests {
    ($($fn_name:ident => ($rel:literal, $min:expr)),* $(,)?) => {
        $(
            #[test]
            fn $fn_name() {
                run_curves_ext_feature(concat!("features/advanced-surfacing/", $rel), $min);
            }
        )*
    };
}

curves_ext_feature_tests! {
    attach_bdd => ("attach/attach.feature", 24),
    blend_curve_add_points_bdd => ("blend-curve-add-points/blend-curve-add-points.feature", 30),
    blend_curve_degree_bdd => ("blend-curve-degree/blend-curve-degree.feature", 12),
    blend_curve_edit_bdd => ("blend-curve-edit/blend-curve-edit.feature", 23),
    blend_curve_knot_spacing_bdd => ("blend-curve-knot-spacing/blend-curve-knot-spacing.feature", 17),
    blend_curve_planarize_bdd => ("blend-curve-planarize/blend-curve-planarize.feature", 12),
    blend_curve_shape_type_bdd => ("blend-curve-shape-type/blend-curve-shape-type.feature", 17),
    break_curve_at_inflections_bdd => ("break-curve-at-inflections/break-curve-at-inflections.feature", 12),
    close_object_bdd => ("close-object/close-object.feature", 19),
    contour_sections_bdd => ("contour-sections/contour-sections.feature", 19),
    curve_add_points_bdd => ("curve-add-points/curve-add-points.feature", 18),
    curve_continuity_check_bdd => ("curve-continuity-check/curve-continuity-check.feature", 19),
    curve_cos_offset_bdd => ("curve-cos-offset/curve-cos-offset.feature", 19),
    curve_cos_trim_bdd => ("curve-cos-trim/curve-cos-trim.feature", 17),
    curve_curvature_comb_bdd => ("curve-curvature-comb/curve-curvature-comb.feature", 16),
    curve_on_surface_bdd => ("curve-on-surface/curve-on-surface.feature", 14),
    curve_planarize_bdd => ("curve-planarize/curve-planarize.feature", 20),
    curve_section_bdd => ("curve-section/curve-section.feature", 19),
    curve_stretch_bdd => ("curve-stretch/curve-stretch.feature", 19),
    curve_to_surface_deviation_bdd => ("curve-to-surface-deviation/curve-to-surface-deviation.feature", 18),
    detach_bdd => ("detach/detach.feature", 19),
    duplicate_curve_bdd => ("duplicate-curve/duplicate-curve.feature", 17),
    fit_curve_bdd => ("fit-curve/fit-curve.feature", 17),
    intersect_curves_and_detach_bdd => ("intersect-curves-and-detach/intersect-curves-and-detach.feature", 12),
    keypoint_arc_bdd => ("keypoint-arc/keypoint-arc.feature", 24),
    keypoint_break_join_bdd => ("keypoint-break-join/keypoint-break-join.feature", 24),
    keypoint_circle_bdd => ("keypoint-circle/keypoint-circle.feature", 18),
    keypoint_drag_bdd => ("keypoint-drag/keypoint-drag.feature", 12),
    keypoint_ellipse_bdd => ("keypoint-ellipse/keypoint-ellipse.feature", 19),
    keypoint_line_arc_bdd => ("keypoint-line-arc/keypoint-line-arc.feature", 17),
    keypoint_line_tangent_bdd => ("keypoint-line-tangent/keypoint-line-tangent.feature", 17),
    keypoint_lines_bdd => ("keypoint-lines/keypoint-lines.feature", 30),
    keypoint_rectangle_bdd => ("keypoint-rectangle/keypoint-rectangle.feature", 12),
    new_sketch_curve_bdd => ("new-sketch-curve/new-sketch-curve.feature", 19),
    nurbs_circle_bdd => ("nurbs-circle/nurbs-circle.feature", 19),
    nurbs_to_bezier_bdd => ("nurbs-to-bezier/nurbs-to-bezier.feature", 17),
    nurbs_to_mesh_bdd => ("nurbs-to-mesh/nurbs-to-mesh.feature", 19),
    offset_object_bdd => ("offset-object/offset-object.feature", 17),
    project_curve_on_surface_bdd => ("project-curve-on-surface/project-curve-on-surface.feature", 17),
    project_tangent_bdd => ("project-tangent/project-tangent.feature", 17),
    rebuild_curve_bdd => ("rebuild-curve/rebuild-curve.feature", 17),
    reverse_curve_bdd => ("reverse-curve/reverse-curve.feature", 19),
    text_curves_bdd => ("text-curves/text-curves.feature", 11),
}
