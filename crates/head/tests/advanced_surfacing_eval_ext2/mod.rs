// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for all 25 Evaluation, Locators, Paint & Misc (Part 2)
//! Class-A surfacing features (M49 Wave 11-B; #4255, #4256, #4259, #4260, #4261).

mod steps_edit_misc;
mod steps_eval_geo;
mod steps_locators;
mod steps_markup_canvas;
mod steps_orientation_clip;
mod steps_paint_brushes;
mod steps_panels;
mod world;

use cucumber::{World as _, WriterExt as _, writer, writer::Stats as _};
use world::{EvalExt2World, resolve_bdd_root};

fn run_eval_ext2_feature(rel_feature: &str, min_steps: usize) {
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
                EvalExt2World::cucumber()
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

macro_rules! eval_ext2_feature_tests {
    ($($fn_name:ident => ($rel:literal, $min:expr)),* $(,)?) => {
        $(
            #[test]
            fn $fn_name() {
                run_eval_ext2_feature(concat!("features/advanced-surfacing/", $rel), $min);
            }
        )*
    };
}

eval_ext2_feature_tests! {
    horizon_lines_bdd => ("horizon-lines/horizon-lines.feature", 18),
    markup_sketching_bdd => ("markup-sketching/markup-sketching.feature", 23),
    mass_properties_bdd => ("mass-properties/mass-properties.feature", 18),
    measure_angle_bdd => ("measure-angle/measure-angle.feature", 17),
    measure_arc_length_bdd => ("measure-arc-length/measure-arc-length.feature", 12),
    measure_diameter_bdd => ("measure-diameter/measure-diameter.feature", 17),
    measure_radius_bdd => ("measure-radius/measure-radius.feature", 17),
    min_max_curvature_bdd => ("min-max-curvature/min-max-curvature.feature", 18),
    object_editor_bdd => ("object-editor/object-editor.feature", 18),
    object_to_plane_deviation_bdd => ("object-to-plane-deviation/object-to-plane-deviation.feature", 17),
    paint_air_brush_bdd => ("paint-air-brush/paint-air-brush.feature", 12),
    paint_brush_bdd => ("paint-brush/paint-brush.feature", 12),
    paint_hard_eraser_bdd => ("paint-hard-eraser/paint-hard-eraser.feature", 12),
    paint_pen_bdd => ("paint-pen/paint-pen.feature", 12),
    paint_pencil_bdd => ("paint-pencil/paint-pencil.feature", 24),
    paint_soft_eraser_bdd => ("paint-soft-eraser/paint-soft-eraser.feature", 12),
    paint_text_image_bdd => ("paint-text-image/paint-text-image.feature", 13),
    paint_transform_layer_bdd => ("paint-transform-layer/paint-transform-layer.feature", 18),
    patch_precision_bdd => ("patch-precision/patch-precision.feature", 18),
    pedestrian_protection_bdd => ("pedestrian-protection/pedestrian-protection.feature", 18),
    query_edit_bdd => ("query-edit/query-edit.feature", 18),
    reverse_mesh_orientation_bdd => ("reverse-mesh-orientation/reverse-mesh-orientation.feature", 18),
    reverse_visual_surface_orientation_bdd => ("reverse-visual-surface-orientation/reverse-visual-surface-orientation.feature", 12),
    sort_sections_bdd => ("sort-sections/sort-sections.feature", 17),
    visual_clip_bdd => ("visual-clip/visual-clip.feature", 17),
}
