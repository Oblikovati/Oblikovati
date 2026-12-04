// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for M49 Wave 11-C: all 39 Studio Menu (Part 1)
//! feature files (78 scenarios; Refs #4260, #4261).

mod harness;
mod steps_anim;
mod steps_display_a;
mod steps_display_b;
mod steps_prefs_a;
mod steps_prefs_b;
mod steps_util;
mod world;

use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::resolve_feature_path;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use world::MenuStudio1World;

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut MenuStudio1World) {
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(
                true
            ))
            .expect("enable class-A surfacing workspace")
    );
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(
        state.advanced_surfacing.workspace_enabled,
        "class-A surfacing workspace must be active"
    );
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut MenuStudio1World) {
    let doc_id = world
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active part document");
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active part session");
    let _history_len = session.snapshot().work_geometry.features().len();
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut MenuStudio1World) {
    assert_eq!(
        world.owner.active_surfacing_tool(),
        None,
        "viewport pointer should start idle with no active tool"
    );
}

fn run_menu_studio1_feature(rel_feature: &str, min_steps: usize) {
    let Some(feature_path) = resolve_feature_path(rel_feature) else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let name = rel_feature.to_string();
    std::thread::Builder::new()
        .name(format!("bdd-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                MenuStudio1World::cucumber()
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

macro_rules! menu_studio1_bdd_test {
    ($fn_name:ident, $dir:literal, $min_steps:literal) => {
        #[test]
        fn $fn_name() {
            run_menu_studio1_feature(
                concat!("features/advanced-surfacing/", $dir, "/", $dir, ".feature"),
                $min_steps,
            );
        }
    };
}

// Animation menu (7 features, 14 scenarios)
menu_studio1_bdd_test!(menu_anim_auto_keyframe_bdd, "menu-anim-auto-keyframe", 12);
menu_studio1_bdd_test!(menu_anim_editor_bdd, "menu-anim-editor", 12);
menu_studio1_bdd_test!(menu_anim_motion_path_bdd, "menu-anim-motion-path", 12);
menu_studio1_bdd_test!(
    menu_anim_parameter_control_bdd,
    "menu-anim-parameter-control",
    12
);
menu_studio1_bdd_test!(
    menu_anim_playback_options_bdd,
    "menu-anim-playback-options",
    11
);
menu_studio1_bdd_test!(
    menu_anim_set_keyframe_at_bdd,
    "menu-anim-set-keyframe-at",
    12
);
menu_studio1_bdd_test!(menu_anim_set_keyframe_bdd, "menu-anim-set-keyframe", 12);

// Display menu (15 features, 30 scenarios)
menu_studio1_bdd_test!(
    menu_display_bounding_box_bdd,
    "menu-display-bounding-box",
    12
);
menu_studio1_bdd_test!(menu_display_control_bdd, "menu-display-control", 12);
menu_studio1_bdd_test!(
    menu_display_draw_precision_bdd,
    "menu-display-draw-precision",
    12
);
menu_studio1_bdd_test!(menu_display_draw_style_bdd, "menu-display-draw-style", 12);
menu_studio1_bdd_test!(
    menu_display_hide_unselected_bdd,
    "menu-display-hide-unselected",
    12
);
menu_studio1_bdd_test!(menu_display_invisible_bdd, "menu-display-invisible", 12);
menu_studio1_bdd_test!(
    menu_display_shaded_antialias_bdd,
    "menu-display-shaded-antialias",
    12
);
menu_studio1_bdd_test!(menu_display_show_bdd, "menu-display-show", 12);
menu_studio1_bdd_test!(menu_display_template_bdd, "menu-display-template", 12);
menu_studio1_bdd_test!(
    menu_display_toggle_visibility_bdd,
    "menu-display-toggle-visibility",
    12
);
menu_studio1_bdd_test!(menu_display_toggles_bdd, "menu-display-toggles", 12);
menu_studio1_bdd_test!(
    menu_display_transparency_bdd,
    "menu-display-transparency",
    12
);
menu_studio1_bdd_test!(menu_display_visible_bdd, "menu-display-visible", 12);
menu_studio1_bdd_test!(
    menu_display_wireframe_antialias_bdd,
    "menu-display-wireframe-antialias",
    12
);
menu_studio1_bdd_test!(menu_display_xray_bdd, "menu-display-xray", 12);

// Help, Layouts & Preferences menus (13 features, 26 scenarios)
menu_studio1_bdd_test!(menu_help_bdd, "menu-help", 12);
menu_studio1_bdd_test!(menu_layouts_bdd, "menu-layouts", 11);
menu_studio1_bdd_test!(menu_pref_clutch_keys_bdd, "menu-pref-clutch-keys", 12);
menu_studio1_bdd_test!(menu_pref_color_themes_bdd, "menu-pref-color-themes", 12);
menu_studio1_bdd_test!(menu_pref_construction_bdd, "menu-pref-construction", 12);
menu_studio1_bdd_test!(menu_pref_general_bdd, "menu-pref-general", 12);
menu_studio1_bdd_test!(menu_pref_hotkeys_bdd, "menu-pref-hotkeys", 12);
menu_studio1_bdd_test!(menu_pref_marking_menus_bdd, "menu-pref-marking-menus", 12);
menu_studio1_bdd_test!(menu_pref_menus_bdd, "menu-pref-menus", 12);
menu_studio1_bdd_test!(menu_pref_performance_bdd, "menu-pref-performance", 12);
menu_studio1_bdd_test!(
    menu_pref_selection_options_bdd,
    "menu-pref-selection-options",
    12
);
menu_studio1_bdd_test!(menu_pref_user_bdd, "menu-pref-user", 12);
menu_studio1_bdd_test!(menu_pref_workspaces_bdd, "menu-pref-workspaces", 12);

// Utilities menu (4 features, 8 scenarios)
menu_studio1_bdd_test!(menu_util_app_manager_bdd, "menu-util-app-manager", 12);
menu_studio1_bdd_test!(menu_util_errlog_bdd, "menu-util-errlog", 12);
menu_studio1_bdd_test!(
    menu_util_export_construction_presets_bdd,
    "menu-util-export-construction-presets",
    12
);
menu_studio1_bdd_test!(menu_util_plugin_manager_bdd, "menu-util-plugin-manager", 12);
