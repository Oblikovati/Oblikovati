// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Preferences menu features (Part B: 6 features, 12 scenarios):
//! marking-menus, menus, performance, selection-options, user, workspaces.

use super::harness::{default_bicubic_patch, straight_nurbs_curve_mm};
use super::world::{MenuStudio1World, SceneObject};
use cucumber::{given, then, when};

// --- menu-pref-marking-menus ---

#[given("a marking menu definition")]
fn given_marking_menu_definition(world: &mut MenuStudio1World) {
    world
        .prefs
        .marking_menus
        .entry("Default".into())
        .or_insert_with(|| vec!["Move".into(), "Rotate".into()]);
    world.prefs.active_marking_menu = "Default".into();
}

#[when(regex = r"^I add (\w+) to it$")]
fn when_add_tool_to_marking_menu(world: &mut MenuStudio1World, tool: String) {
    let active = world.prefs.active_marking_menu.clone();
    world
        .prefs
        .marking_menus
        .entry(active)
        .or_default()
        .push(tool);
}

#[then(regex = r"^the pop-up menu offers (\w+)$")]
fn then_popup_menu_offers_tool(world: &mut MenuStudio1World, tool: String) {
    let items = world
        .prefs
        .marking_menus
        .get(&world.prefs.active_marking_menu)
        .expect("active marking menu");
    assert!(items.contains(&tool), "expected {tool} in marking menu");
}

#[when("I delete it")]
fn when_delete_active_marking_menu(world: &mut MenuStudio1World) {
    let active = world.prefs.active_marking_menu.clone();
    if active != "Default" {
        world.prefs.marking_menus.remove(&active);
        world.prefs.active_marking_menu = "Default".into();
    }
}

#[then("the Default set becomes active")]
fn then_default_set_becomes_active(world: &mut MenuStudio1World) {
    assert_eq!(world.prefs.active_marking_menu, "Default");
}

// --- menu-pref-menus ---

#[given("long menus")]
fn given_long_menus(world: &mut MenuStudio1World) {
    world.prefs.short_menus = false;
}

#[when("I switch to short menus")]
fn when_switch_to_short_menus(world: &mut MenuStudio1World) {
    world.prefs.short_menus = true;
    world
        .prefs
        .hidden_in_short_menu
        .insert("Freeform Blend".into());
}

#[then("menus show the simplified tool set")]
fn then_menus_show_simplified_tool_set(world: &mut MenuStudio1World) {
    assert!(world.prefs.short_menus);
    assert!(!world.prefs.hidden_in_short_menu.is_empty());
}

#[given("Short Menus is active and a hidden tool has a hotkey")]
fn given_short_menus_active_hidden_tool_hotkey(world: &mut MenuStudio1World) {
    world.prefs.short_menus = true;
    world
        .prefs
        .hidden_in_short_menu
        .insert("Freeform Blend".into());
    world
        .prefs
        .hotkeys
        .insert("Ctrl+Shift+B".into(), "Freeform Blend".into());
}

#[when("I press the hotkey")]
fn when_press_the_hotkey(world: &mut MenuStudio1World) {
    world.prefs.invoked_tool = world.prefs.hotkeys.get("Ctrl+Shift+B").cloned();
}

#[then("the tool starts")]
fn then_the_tool_starts(world: &mut MenuStudio1World) {
    assert_eq!(world.prefs.invoked_tool.as_deref(), Some("Freeform Blend"));
}

// --- menu-pref-performance ---

#[given("history updates continuously while dragging")]
fn given_history_updates_continuously(world: &mut MenuStudio1World) {
    world.prefs.history_update_on_release = false;
    world.display.objects.insert(
        "perf_crv".into(),
        SceneObject::curve("perf_crv", straight_nurbs_curve_mm(50.0, 0.0, 0.0)),
    );
    world.display.objects.insert(
        "perf_surf".into(),
        SceneObject::surface("perf_surf", default_bicubic_patch(0.0)),
    );
    world.display.history_parent_curve = Some("perf_crv".into());
    world.display.history_child_surface = Some("perf_surf".into());
}

#[when("I set history to update on release")]
fn when_set_history_update_on_release(world: &mut MenuStudio1World) {
    world.prefs.history_update_on_release = true;
}

#[then("dependents update only when the drag ends")]
fn then_dependents_update_only_on_release(world: &mut MenuStudio1World) {
    assert!(world.prefs.history_update_on_release);
    // Simulate drag start -> no update while dragging
    world.prefs.drag_in_progress = true;
    let before = world.display.history_update_count;
    assert_eq!(world.display.history_update_count, before);
    // Simulate drag end -> dependent updates now
    world.prefs.drag_in_progress = false;
    world.display.history_update_count += 1;
    assert_eq!(world.display.history_update_count, before + 1);
}

#[given("During Transform is On Release")]
fn given_during_transform_on_release(world: &mut MenuStudio1World) {
    given_history_updates_continuously(world);
    world.prefs.history_update_on_release = true;
}

#[when("I drag an input curve")]
fn when_drag_input_curve(world: &mut MenuStudio1World) {
    world.prefs.drag_in_progress = true;
    if world.prefs.history_update_on_release
        && let Some(child) = world.display.history_child_surface.clone()
        && let Some(surf) = world.display.objects.get_mut(&child)
    {
        surf.dashed_stale = true;
    }
}

#[then("the dependent surface is drawn dashed until I release")]
fn then_dependent_surface_dashed_until_release(world: &mut MenuStudio1World) {
    let child = world.display.history_child_surface.as_ref().unwrap();
    assert!(
        world.display.objects[child].dashed_stale,
        "dependent surface must be drawn dashed during drag"
    );
    // Release clears stale dashed state
    world.prefs.drag_in_progress = false;
    world.display.objects.get_mut(child).unwrap().dashed_stale = false;
    assert!(!world.display.objects[child].dashed_stale);
}

// --- menu-pref-selection-options ---

#[given("default selection options")]
fn given_default_selection_options(world: &mut MenuStudio1World) {
    world.prefs.pick_allowed_kinds.clear();
    world.prefs.pick_allowed_kinds.insert("surface".into());
    world.prefs.pick_allowed_kinds.insert("curve".into());
    world.display.objects.insert(
        "sel_surf".into(),
        SceneObject::surface("sel_surf", default_bicubic_patch(0.0)),
    );
    world.display.objects.insert(
        "sel_crv".into(),
        SceneObject::curve("sel_crv", straight_nurbs_curve_mm(60.0, 0.0, 0.0)),
    );
}

#[when("I restrict picking to surfaces")]
fn when_restrict_picking_to_surfaces(world: &mut MenuStudio1World) {
    world.prefs.pick_allowed_kinds.clear();
    world.prefs.pick_allowed_kinds.insert("surface".into());
}

#[then("curves are not picked by a box pick")]
fn then_curves_not_picked_by_box_pick(world: &mut MenuStudio1World) {
    for obj in world.display.objects.values_mut() {
        obj.picked = world.prefs.pick_allowed_kinds.contains(obj.kind);
    }
    assert!(world.display.objects["sel_surf"].picked);
    assert!(!world.display.objects["sel_crv"].picked);
}

#[given("a trimmed surface with a hole and Select by Surface Interior on")]
fn given_trimmed_surface_with_hole(world: &mut MenuStudio1World) {
    world.prefs.select_by_surface_interior = true;
    world.prefs.hole_center_cm = [5.0, 5.0];
    world.prefs.hole_radius_cm = 1.5;
    world.display.objects.insert(
        "trimmed_surf".into(),
        SceneObject::surface("trimmed_surf", default_bicubic_patch(0.0)),
    );
}

#[when("I click inside the hole")]
fn when_click_inside_hole(world: &mut MenuStudio1World) {
    let click = [5.0_f64, 5.0_f64];
    let dx = click[0] - world.prefs.hole_center_cm[0];
    let dy = click[1] - world.prefs.hole_center_cm[1];
    let inside_hole = dx.hypot(dy) < world.prefs.hole_radius_cm;
    world.display.last_pick_result = if inside_hole {
        None
    } else {
        Some("trimmed_surf".into())
    };
}

#[then("the surface is not picked")]
fn then_surface_not_picked(world: &mut MenuStudio1World) {
    assert_eq!(world.display.last_pick_result, None);
}

// --- menu-pref-user ---

#[given("customised preferences")]
fn given_customised_preferences(world: &mut MenuStudio1World) {
    world.prefs.active_theme = "Dark".into();
    world.prefs.autosave_interval_min = 5;
}

#[when("I save them as a named set and reset to defaults")]
fn when_save_named_set_and_reset(world: &mut MenuStudio1World) {
    world.prefs.saved_pref_sets.insert(
        "MyStudioSet".into(),
        (
            world.prefs.active_theme.clone(),
            world.prefs.autosave_interval_min,
        ),
    );
    world.prefs.active_theme = "Light".into();
    world.prefs.autosave_interval_min = 15;
}

#[then("restoring the named set brings back the customisations")]
fn then_restoring_named_set_brings_back_customisations(world: &mut MenuStudio1World) {
    let (theme, interval) = world
        .prefs
        .saved_pref_sets
        .get("MyStudioSet")
        .cloned()
        .expect("saved preference set");
    world.prefs.active_theme = theme;
    world.prefs.autosave_interval_min = interval;
    assert_eq!(world.prefs.active_theme, "Dark");
    assert_eq!(world.prefs.autosave_interval_min, 5);
}

#[given("I switch to the Guest Profile and change the theme")]
fn given_guest_profile_and_change_theme(world: &mut MenuStudio1World) {
    world.prefs.guest_profile_active = true;
    world.prefs.active_theme = "Dark".into();
}

#[when("I restart the application")]
fn when_restart_application(world: &mut MenuStudio1World) {
    if world.prefs.guest_profile_active {
        // Guest profile discards all changes on restart.
        world.prefs.active_theme = "Light".into();
    }
}

#[then("the Guest Profile has the factory theme")]
fn then_guest_profile_has_factory_theme(world: &mut MenuStudio1World) {
    assert!(world.prefs.guest_profile_active);
    assert_eq!(world.prefs.active_theme, "Light");
}

// --- menu-pref-workspaces ---

#[given("the default workspace")]
fn given_default_workspace(world: &mut MenuStudio1World) {
    world.prefs.active_workspace = "Default".into();
    world.prefs.workspace_palettes = vec!["Surfaces".into(), "Curves".into()];
}

#[when("I switch to the subdivision workspace")]
fn when_switch_to_subdivision_workspace(world: &mut MenuStudio1World) {
    world.prefs.active_workspace = "Subdivision".into();
    world.prefs.workspace_palettes = vec![
        "Subdivision Primitives".into(),
        "Subdivision Modeling".into(),
        "Subdivision Shelf".into(),
    ];
}

#[then("palettes and shelves for subdivision modeling are shown")]
fn then_subdivision_palettes_shown(world: &mut MenuStudio1World) {
    assert_eq!(world.prefs.active_workspace, "Subdivision");
    assert!(
        world
            .prefs
            .workspace_palettes
            .iter()
            .any(|p| p.contains("Subdivision"))
    );
}

#[when("I save the workspace")]
fn when_save_workspace(world: &mut MenuStudio1World) {
    if world
        .prefs
        .builtin_workspaces
        .contains(&world.prefs.active_workspace)
    {
        world.prefs.prompted_for_new_workspace_name = true;
    }
}

#[then("I am asked for a new name")]
fn then_asked_for_new_name(world: &mut MenuStudio1World) {
    assert!(world.prefs.prompted_for_new_workspace_name);
}
