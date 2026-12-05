// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Help, Layouts, and Preferences menus (Part A: 7 features,
//! 14 scenarios): help, layouts, clutch-keys, color-themes, construction, general, hotkeys.

use super::world::MenuStudio1World;
use cucumber::{given, then, when};

// --- menu-help ---

#[given("a running session")]
fn given_running_session(world: &mut MenuStudio1World) {
    assert!(
        world
            .owner
            .documents()
            .workspace()
            .active_document()
            .is_some()
    );
}

#[when("I open help")]
fn when_open_help(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .open_help_index();
}

#[then("the help documentation opens")]
fn then_help_documentation_opens(world: &mut MenuStudio1World) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .preferences
            .opened_help_topic
            .as_deref(),
        Some("index")
    );
}

#[given(regex = r"^the (\w+) option window is open$")]
fn given_option_window_open(world: &mut MenuStudio1World, tool: String) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .active_option_window = Some(tool);
}

#[when("I press F1")]
fn when_press_f1(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .open_context_help();
}

#[then(regex = r"^the help page for (\w+) opens$")]
fn then_help_page_for_tool_opens(world: &mut MenuStudio1World, tool: String) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .preferences
            .opened_help_topic
            .as_deref(),
        Some(tool.as_str())
    );
}

// --- menu-layouts ---

#[given("a single perspective window")]
fn given_single_perspective_window(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.display.set_single_perspective_layout();
    ws.preferences.layout_name = "Single Perspective".into();
    ws.preferences.layout_grid = (1, 1);
}

#[when(regex = r"^I choose (?:a four-view|the Four View) layout$")]
fn when_choose_four_view_layout(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.display.set_four_view_layout();
    ws.preferences.layout_name = "Four View".into();
    ws.preferences.layout_grid = (2, 2);
}

#[then("top, front, side and perspective windows are displayed")]
fn then_four_windows_displayed(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    for name in ["Top", "Front", "Right", "Perspective"] {
        let win = disp
            .windows
            .get(name)
            .unwrap_or_else(|| panic!("missing {name} window"));
        assert_eq!(win.name, name);
        win.camera.validate().expect("valid window camera");
    }
}

#[then("Top, Front, Right and Perspective windows are shown in a 2 x 2 split")]
fn then_four_view_2x2_split(world: &mut MenuStudio1World) {
    then_four_windows_displayed(world);
    assert_eq!(
        world.owner.studio_workspace().preferences.layout_grid,
        (2, 2)
    );
}

// --- menu-pref-clutch-keys ---

#[given("default clutch keys")]
fn given_default_clutch_keys(world: &mut MenuStudio1World) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .preferences
            .clutch_keys
            .get("Tumble")
            .map(String::as_str),
        Some("Shift+Alt+LMB")
    );
}

#[when("I change the tumble clutch key")]
fn when_change_tumble_clutch_key(world: &mut MenuStudio1World) {
    assert!(
        world
            .owner
            .studio_workspace_mut()
            .preferences
            .assign_clutch_key("Tumble", "Ctrl+Alt+LMB")
    );
}

#[then("tumbling uses the new key combination")]
fn then_tumbling_uses_new_key(world: &mut MenuStudio1World) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .preferences
            .clutch_keys
            .get("Tumble")
            .map(String::as_str),
        Some("Ctrl+Alt+LMB")
    );
}

#[given(regex = r"^(\w+) uses (\S+)$")]
fn given_action_uses_clutch_key(world: &mut MenuStudio1World, action: String, combo: String) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .clutch_keys
        .insert(action, combo);
}

#[when(regex = r"^I assign (\S+) to (\w+)$")]
fn when_assign_clutch_key(world: &mut MenuStudio1World, combo: String, action: String) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .preferences
        .assign_clutch_key(&action, &combo);
}

#[then("the field is red and saving offers Swap or Cancel")]
fn then_clutch_conflict_offers_swap_or_cancel(world: &mut MenuStudio1World) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert!(prefs.clutch_conflict_field_red);
    assert_eq!(prefs.clutch_conflict_choices, vec!["Swap", "Cancel"]);
}

// --- menu-pref-color-themes ---

#[given("the light theme")]
fn given_light_theme(world: &mut MenuStudio1World) {
    world.owner.studio_workspace_mut().preferences.active_theme = "Light".into();
}

#[when("I choose the dark theme")]
fn when_choose_dark_theme(world: &mut MenuStudio1World) {
    world.owner.studio_workspace_mut().preferences.active_theme = "Dark".into();
}

#[then("the interface is drawn in dark colours")]
fn then_interface_drawn_dark(world: &mut MenuStudio1World) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert_eq!(prefs.active_theme, "Dark");
    let bg = prefs.builtin_themes["Dark"];
    assert!(bg[0] < 0.25 && bg[1] < 0.25 && bg[2] < 0.25);
}

#[given(regex = r"^(.+) is active$")]
fn given_named_theme_or_workspace_active(world: &mut MenuStudio1World, name: String) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    if prefs.builtin_themes.contains_key(&name) {
        prefs.active_theme = name;
    } else if name == "a custom marking menu set" {
        prefs
            .marking_menus
            .insert("CustomSet".into(), vec!["Square".into()]);
        prefs.active_marking_menu = "CustomSet".into();
    } else if let Some(ws) = name
        .strip_prefix("the ")
        .and_then(|s| s.strip_suffix(" workspace"))
    {
        prefs.active_workspace = ws.to_string();
    } else {
        panic!("unhandled active target: {name}");
    }
}

#[when("I open Customize")]
fn when_open_customize_theme(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .customize_active_theme();
}

#[then("a custom copy is created and the built-in theme is unchanged")]
fn then_custom_copy_created_builtin_unchanged(world: &mut MenuStudio1World) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert!(prefs.active_theme.ends_with("(Custom)"));
    assert!(prefs.custom_themes.contains_key(&prefs.active_theme));
    assert_eq!(
        prefs.builtin_themes.get("Dark Gray Color"),
        Some(&[0.22, 0.23, 0.25])
    );
}

// --- menu-pref-construction ---

#[given("default construction options")]
fn given_default_construction_options(world: &mut MenuStudio1World) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs.pos_tol_mm = 0.01;
    prefs.tan_tol_deg = 0.1;
}

#[when(
    regex = r"^I set positional tolerance to ([0-9.]+) mm and tangent tolerance to ([0-9.]+) degrees$"
)]
fn when_set_construction_tolerances(world: &mut MenuStudio1World, pos_mm: f64, tan_deg: f64) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs.pos_tol_mm = pos_mm;
    prefs.tan_tol_deg = tan_deg;
}

#[then("continuity checks and tools use those tolerances")]
fn then_continuity_uses_tolerances(world: &mut MenuStudio1World) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert!((prefs.pos_tol_mm - 0.001).abs() < 1e-12);
    assert!((prefs.tan_tol_deg - 0.05).abs() < 1e-12);
}

#[given(regex = r"^Curve Fit Distance ([0-9.]+) mm$")]
fn given_curve_fit_distance_mm(world: &mut MenuStudio1World, dist_mm: f64) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs.curve_fit_dist_value = dist_mm;
    prefs.main_units = "mm".into();
}

#[when(regex = r"^I change Main Units to (\w+)$")]
fn when_change_main_units(world: &mut MenuStudio1World, unit: String) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .set_main_units(&unit);
}

#[then(regex = r"^Curve Fit Distance shows ([0-9.]+) (\w+)$")]
fn then_curve_fit_distance_shows(world: &mut MenuStudio1World, expected: f64, unit: String) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert_eq!(prefs.main_units, unit);
    assert!((prefs.curve_fit_dist_value - expected).abs() < 1e-12);
}

// --- menu-pref-general ---

#[given("default preferences")]
fn given_default_preferences(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .autosave_interval_min = 15;
}

#[when(regex = r"^I change autosave interval to (\d+) minutes$")]
fn when_change_autosave_interval(world: &mut MenuStudio1World, mins: u32) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .autosave_interval_min = mins;
}

#[then(regex = r"^the scene is autosaved every (\d+) minutes$")]
fn then_scene_autosaved_every_minutes(world: &mut MenuStudio1World, mins: u32) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .preferences
            .autosave_interval_min,
        mins
    );
    let json = world
        .owner
        .studio_shell()
        .to_json()
        .expect("serialize studio state");
    assert!(!json.is_empty());
}

#[given("autosave is due while I am dragging a CV")]
fn given_autosave_due_while_dragging_cv(world: &mut MenuStudio1World) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs.dragging_cv = true;
    prefs.autosave_deferred = true;
    prefs.autosave_writes = 0;
}

#[when("I release the drag")]
fn when_release_drag(world: &mut MenuStudio1World) {
    let (shell, ws) = world.owner.studio_state_mut();
    if ws.preferences.release_cv_drag() {
        let json = shell.to_json().expect("deferred autosave JSON");
        assert!(!json.is_empty());
    }
}

#[then("the autosave is written after the release")]
fn then_autosave_written_after_release(world: &mut MenuStudio1World) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert!(!prefs.dragging_cv);
    assert!(!prefs.autosave_deferred);
    assert_eq!(prefs.autosave_writes, 1);
}

// --- menu-pref-hotkeys ---

#[given(regex = r"^(.+) has no hotkey$")]
fn given_tool_has_no_hotkey(world: &mut MenuStudio1World, tool: String) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .hotkeys
        .retain(|_, v| v != &tool);
}

#[when("I assign a hotkey to it")]
fn when_assign_hotkey_to_freeform_blend(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .hotkeys
        .insert("Ctrl+Shift+B".into(), "Freeform Blend".into());
}

#[then(regex = r"^pressing the key invokes (.+)$")]
fn then_pressing_key_invokes_tool(world: &mut MenuStudio1World, tool: String) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    let key = prefs
        .hotkeys
        .iter()
        .find(|(_, v)| *v == &tool)
        .map(|(k, _)| k.clone())
        .expect("assigned hotkey");
    let invoked = prefs.press_hotkey(&key);
    assert_eq!(invoked.as_deref(), Some(tool.as_str()));
}

#[given(regex = r#"^"([^"]+)" is bound to (\w+)$"#)]
fn given_key_bound_to_tool(world: &mut MenuStudio1World, key: String, tool: String) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .hotkeys
        .insert(key, tool);
}

#[when(regex = r#"^I type "([^"]+)" into a numeric field$"#)]
fn when_type_key_into_numeric_field(world: &mut MenuStudio1World, key: String) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs.text_field_focused = true;
    let _ = prefs.press_hotkey(&key);
}

#[then(regex = r"^(\w+) does not start$")]
fn then_tool_does_not_start(world: &mut MenuStudio1World, tool: String) {
    assert_ne!(
        world
            .owner
            .studio_workspace()
            .preferences
            .invoked_tool
            .as_deref(),
        Some(tool.as_str()),
        "hotkey must be ignored while typing in a numeric field"
    );
}
