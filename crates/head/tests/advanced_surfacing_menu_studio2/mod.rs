// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for all 39 Studio Menu (Part 2)
//! Advanced Surfacing features (78 scenarios; M49 Wave 11-D; Refs #4260, #4261).

mod steps_util_vis;
mod steps_vis_env_render;
mod steps_vis_lights;
mod steps_vis_shaders;
mod steps_win_history_obj;
mod steps_win_listers;
mod steps_win_panels;
mod steps_win_sbd_workspace;
mod world;

use cucumber::{World as _, WriterExt as _, writer, writer::Stats as _};
use std::path::PathBuf;
use world::MenuStudio2World;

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
                MenuStudio2World::cucumber()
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
    menu_util_system_diagnostics_bdd,
    "menu-util-system-diagnostics/menu-util-system-diagnostics.feature"
);
bdd_feature!(
    menu_util_tool_resets_bdd,
    "menu-util-tool-resets/menu-util-tool-resets.feature"
);
bdd_feature!(
    menu_vis_ambient_occlusion_bdd,
    "menu-vis-ambient-occlusion/menu-vis-ambient-occlusion.feature"
);
bdd_feature!(
    menu_vis_apply_shaders_bdd,
    "menu-vis-apply-shaders/menu-vis-apply-shaders.feature"
);
bdd_feature!(
    menu_vis_camera_editor_bdd,
    "menu-vis-camera-editor/menu-vis-camera-editor.feature"
);
bdd_feature!(
    menu_vis_color_editor_bdd,
    "menu-vis-color-editor/menu-vis-color-editor.feature"
);
bdd_feature!(
    menu_vis_diagnostic_light_control_bdd,
    "menu-vis-diagnostic-light-control/menu-vis-diagnostic-light-control.feature"
);
bdd_feature!(
    menu_vis_diagnostic_shading_bdd,
    "menu-vis-diagnostic-shading/menu-vis-diagnostic-shading.feature"
);
bdd_feature!(
    menu_vis_environment_editor_bdd,
    "menu-vis-environment-editor/menu-vis-environment-editor.feature"
);
bdd_feature!(
    menu_vis_hardware_shade_bdd,
    "menu-vis-hardware-shade/menu-vis-hardware-shade.feature"
);
bdd_feature!(
    menu_vis_hidden_line_bdd,
    "menu-vis-hidden-line/menu-vis-hidden-line.feature"
);
bdd_feature!(
    menu_vis_light_editor_bdd,
    "menu-vis-light-editor/menu-vis-light-editor.feature"
);
bdd_feature!(
    menu_vis_light_lister_bdd,
    "menu-vis-light-lister/menu-vis-light-lister.feature"
);
bdd_feature!(
    menu_vis_shader_editor_bdd,
    "menu-vis-shader-editor/menu-vis-shader-editor.feature"
);
bdd_feature!(
    menu_vis_shader_library_bdd,
    "menu-vis-shader-library/menu-vis-shader-library.feature"
);
bdd_feature!(
    menu_vis_shader_lister_bdd,
    "menu-vis-shader-lister/menu-vis-shader-lister.feature"
);
bdd_feature!(
    menu_vis_texture_editor_bdd,
    "menu-vis-texture-editor/menu-vis-texture-editor.feature"
);
bdd_feature!(
    menu_vis_view_in_vr_bdd,
    "menu-vis-view-in-vr/menu-vis-view-in-vr.feature"
);
bdd_feature!(
    menu_win_canvas_lister_bdd,
    "menu-win-canvas-lister/menu-win-canvas-lister.feature"
);
bdd_feature!(
    menu_win_categories_lister_bdd,
    "menu-win-categories-lister/menu-win-categories-lister.feature"
);
bdd_feature!(
    menu_win_control_panel_bdd,
    "menu-win-control-panel/menu-win-control-panel.feature"
);
bdd_feature!(
    menu_win_cplane_editor_bdd,
    "menu-win-cplane-editor/menu-win-cplane-editor.feature"
);
bdd_feature!(
    menu_win_cross_section_editor_bdd,
    "menu-win-cross-section-editor/menu-win-cross-section-editor.feature"
);
bdd_feature!(
    menu_win_deviation_bdd,
    "menu-win-deviation/menu-win-deviation.feature"
);
bdd_feature!(
    menu_win_gather_bdd,
    "menu-win-gather/menu-win-gather.feature"
);
bdd_feature!(
    menu_win_history_view_bdd,
    "menu-win-history-view/menu-win-history-view.feature"
);
bdd_feature!(
    menu_win_history_visualizer_bdd,
    "menu-win-history-visualizer/menu-win-history-visualizer.feature"
);
bdd_feature!(
    menu_win_information_bdd,
    "menu-win-information/menu-win-information.feature"
);
bdd_feature!(
    menu_win_layer_bar_bdd,
    "menu-win-layer-bar/menu-win-layer-bar.feature"
);
bdd_feature!(
    menu_win_markup_lister_bdd,
    "menu-win-markup-lister/menu-win-markup-lister.feature"
);
bdd_feature!(
    menu_win_object_lister_bdd,
    "menu-win-object-lister/menu-win-object-lister.feature"
);
bdd_feature!(
    menu_win_palette_bdd,
    "menu-win-palette/menu-win-palette.feature"
);
bdd_feature!(
    menu_win_reference_manager_bdd,
    "menu-win-reference-manager/menu-win-reference-manager.feature"
);
bdd_feature!(menu_win_sbd_bdd, "menu-win-sbd/menu-win-sbd.feature");
bdd_feature!(
    menu_win_selection_sets_bdd,
    "menu-win-selection-sets/menu-win-selection-sets.feature"
);
bdd_feature!(
    menu_win_shelves_bdd,
    "menu-win-shelves/menu-win-shelves.feature"
);
bdd_feature!(
    menu_win_stages_bdd,
    "menu-win-stages/menu-win-stages.feature"
);
bdd_feature!(
    menu_win_variant_lister_bdd,
    "menu-win-variant-lister/menu-win-variant-lister.feature"
);
bdd_feature!(
    menu_win_workspace_bar_bdd,
    "menu-win-workspace-bar/menu-win-workspace-bar.feature"
);
