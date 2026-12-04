// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for all 50 Navigation, Picking & Construction
//! Advanced Surfacing features (128 scenarios; M49 Wave 10-A; #4248, #4260, #4261).

mod options_data;
mod steps_construct;
mod steps_options;
mod steps_pick_curves;
mod steps_pick_filters;
mod steps_pick_objects;
mod steps_pick_subd;
mod steps_view_camera;
mod steps_view_display;
mod steps_view_framing;
mod world;

use cucumber::{World as _, WriterExt as _, writer, writer::Stats as _};
use std::path::PathBuf;
use world::NavPickWorld;

fn resolve_bdd_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let p = PathBuf::from(root);
        assert!(p.is_dir(), "OBK_BDD_ROOT {} does not exist", p.display());
        return Some(p);
    }
    let fallback = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios");
    fallback.is_dir().then_some(fallback)
}

fn run_feature(rel_path: &'static str) {
    let Some(root) = resolve_bdd_root() else {
        eprintln!("skipping {rel_path}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let feature_path = root.join(rel_path);
    assert!(
        feature_path.is_file(),
        "missing feature file {}",
        feature_path.display()
    );
    let thread_name = format!("bdd-{}", rel_path.replace('/', "-"));
    std::thread::Builder::new()
        .name(thread_name)
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                NavPickWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .run(feature_path),
            );
            assert_eq!(result.failed_steps(), 0, "failed steps in {rel_path}");
            assert_eq!(result.skipped_steps(), 0, "skipped steps in {rel_path}");
            assert!(
                result.passed_steps() > 0,
                "expected passed steps in {rel_path}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

macro_rules! bdd_feature {
    ($fn_name:ident, $rel:expr) => {
        #[test]
        fn $fn_name() {
            run_feature(concat!("features/advanced-surfacing/", $rel));
        }
    };
}

bdd_feature!(
    construction_point_bdd,
    "construction-point/construction-point.feature"
);
bdd_feature!(
    construction_vector_bdd,
    "construction-vector/construction-vector.feature"
);
bdd_feature!(grid_preset_bdd, "grid-preset/grid-preset.feature");
bdd_feature!(grow_selection_bdd, "grow-selection/grow-selection.feature");
bdd_feature!(new_camera_bdd, "new-camera/new-camera.feature");
bdd_feature!(
    pick_all_objects_bdd,
    "pick-all-objects/pick-all-objects.feature"
);
bdd_feature!(
    pick_blend_point_bdd,
    "pick-blend-point/pick-blend-point.feature"
);
bdd_feature!(pick_by_layer_bdd, "pick-by-layer/pick-by-layer.feature");
bdd_feature!(pick_by_shader_bdd, "pick-by-shader/pick-by-shader.feature");
bdd_feature!(pick_chain_bdd, "pick-chain/pick-chain.feature");
bdd_feature!(pick_cloud_bdd, "pick-cloud/pick-cloud.feature");
bdd_feature!(pick_component_bdd, "pick-component/pick-component.feature");
bdd_feature!(
    pick_curve_on_surface_bdd,
    "pick-curve-on-surface/pick-curve-on-surface.feature"
);
bdd_feature!(pick_edge_bdd, "pick-edge/pick-edge.feature");
bdd_feature!(
    pick_edit_point_bdd,
    "pick-edit-point/pick-edit-point.feature"
);
bdd_feature!(pick_face_loop_bdd, "pick-face-loop/pick-face-loop.feature");
bdd_feature!(pick_face_bdd, "pick-face/pick-face.feature");
bdd_feature!(pick_locator_bdd, "pick-locator/pick-locator.feature");
bdd_feature!(pick_nothing_bdd, "pick-nothing/pick-nothing.feature");
bdd_feature!(pick_object_bdd, "pick-object/pick-object.feature");
bdd_feature!(pick_reference_bdd, "pick-reference/pick-reference.feature");
bdd_feature!(
    pick_selection_set_bdd,
    "pick-selection-set/pick-selection-set.feature"
);
bdd_feature!(
    pick_subdiv_edge_loop_from_edge_bdd,
    "pick-subdiv-edge-loop-from-edge/pick-subdiv-edge-loop-from-edge.feature"
);
bdd_feature!(
    pick_subdiv_edge_loop_bdd,
    "pick-subdiv-edge-loop/pick-subdiv-edge-loop.feature"
);
bdd_feature!(pick_subdiv_bdd, "pick-subdiv/pick-subdiv.feature");
bdd_feature!(pick_template_bdd, "pick-template/pick-template.feature");
bdd_feature!(pick_visible_bdd, "pick-visible/pick-visible.feature");
bdd_feature!(
    set_construction_plane_bdd,
    "set-construction-plane/set-construction-plane.feature"
);
bdd_feature!(
    shrink_selection_bdd,
    "shrink-selection/shrink-selection.feature"
);
bdd_feature!(
    toggle_construction_plane_bdd,
    "toggle-construction-plane/toggle-construction-plane.feature"
);
bdd_feature!(
    view_adjust_clipping_plane_bdd,
    "view-adjust-clipping-plane/view-adjust-clipping-plane.feature"
);
bdd_feature!(
    view_azimuth_elevation_bdd,
    "view-azimuth-elevation/view-azimuth-elevation.feature"
);
bdd_feature!(view_both_bdd, "view-both/view-both.feature");
bdd_feature!(
    view_calibrate_true_scale_bdd,
    "view-calibrate-true-scale/view-calibrate-true-scale.feature"
);
bdd_feature!(view_dolly_bdd, "view-dolly/view-dolly.feature");
bdd_feature!(view_flip_bdd, "view-flip/view-flip.feature");
bdd_feature!(
    view_look_around_bdd,
    "view-look-around/view-look-around.feature"
);
bdd_feature!(view_look_at_bdd, "view-look-at/view-look-at.feature");
bdd_feature!(view_previous_bdd, "view-previous/view-previous.feature");
bdd_feature!(view_reset_bdd, "view-reset/view-reset.feature");
bdd_feature!(
    view_set_non_proportional_bdd,
    "view-set-non-proportional/view-set-non-proportional.feature"
);
bdd_feature!(
    view_toggle_non_proportional_bdd,
    "view-toggle-non-proportional/view-toggle-non-proportional.feature"
);
bdd_feature!(
    view_toggle_perspective_bdd,
    "view-toggle-perspective/view-toggle-perspective.feature"
);
bdd_feature!(
    view_toggle_true_scale_bdd,
    "view-toggle-true-scale/view-toggle-true-scale.feature"
);
bdd_feature!(
    view_track_dolly_tumble_bdd,
    "view-track-dolly-tumble/view-track-dolly-tumble.feature"
);
bdd_feature!(view_track_bdd, "view-track/view-track.feature");
bdd_feature!(view_tumble_bdd, "view-tumble/view-tumble.feature");
bdd_feature!(view_twist_bdd, "view-twist/view-twist.feature");
bdd_feature!(view_yaw_pitch_bdd, "view-yaw-pitch/view-yaw-pitch.feature");
bdd_feature!(view_zoom_bdd, "view-zoom/view-zoom.feature");
