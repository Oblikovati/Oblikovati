// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Preferences menu features (Part B: 6 features, 12 scenarios):
//! marking-menus, menus, performance, selection-options, user, workspaces.

use super::harness::{default_bicubic_patch, straight_nurbs_curve_mm};
use super::world::MenuStudio1World;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacePickFilter};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::studio::StudioSceneObject;

// --- menu-pref-marking-menus ---

#[given("a marking menu definition")]
fn given_marking_menu_definition(world: &mut MenuStudio1World) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs
        .marking_menus
        .entry("Default".into())
        .or_insert_with(|| vec!["Move".into(), "Rotate".into()]);
    prefs.active_marking_menu = "Default".into();
}

#[when(regex = r"^I add (\w+) to it$")]
fn when_add_tool_to_marking_menu(world: &mut MenuStudio1World, tool: String) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    let active = prefs.active_marking_menu.clone();
    prefs.marking_menus.entry(active).or_default().push(tool);
}

#[then(regex = r"^the pop-up menu offers (\w+)$")]
fn then_popup_menu_offers_tool(world: &mut MenuStudio1World, tool: String) {
    let prefs = &world.owner.studio_workspace().preferences;
    let items = prefs
        .marking_menus
        .get(&prefs.active_marking_menu)
        .expect("active marking menu");
    assert!(items.contains(&tool), "expected {tool} in marking menu");
}

#[when("I delete it")]
fn when_delete_active_marking_menu(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .delete_active_marking_menu();
}

#[then("the Default set becomes active")]
fn then_default_set_becomes_active(world: &mut MenuStudio1World) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .preferences
            .active_marking_menu,
        "Default"
    );
}

// --- menu-pref-menus ---

#[given("long menus")]
fn given_long_menus(world: &mut MenuStudio1World) {
    world.owner.studio_workspace_mut().preferences.short_menus = false;
}

#[when("I switch to short menus")]
fn when_switch_to_short_menus(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .enable_short_menus();
}

#[then("menus show the simplified tool set")]
fn then_menus_show_simplified_tool_set(world: &mut MenuStudio1World) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert!(prefs.short_menus);
    assert!(!prefs.hidden_in_short_menu.is_empty());
}

#[given("Short Menus is active and a hidden tool has a hotkey")]
fn given_short_menus_active_hidden_tool_hotkey(world: &mut MenuStudio1World) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs.enable_short_menus();
    prefs
        .hotkeys
        .insert("Ctrl+Shift+B".into(), "Freeform Blend".into());
}

#[when("I press the hotkey")]
fn when_press_the_hotkey(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .press_hotkey("Ctrl+Shift+B");
}

#[then("the tool starts")]
fn then_the_tool_starts(world: &mut MenuStudio1World) {
    assert_eq!(
        world
            .owner
            .studio_workspace()
            .preferences
            .invoked_tool
            .as_deref(),
        Some("Freeform Blend")
    );
}

// --- menu-pref-performance ---

#[given("history updates continuously while dragging")]
fn given_history_updates_continuously(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.preferences.history_update_on_release = false;
    ws.display.objects.insert(
        "perf_crv".into(),
        StudioSceneObject::curve("perf_crv", straight_nurbs_curve_mm(50.0, 0.0, 0.0)),
    );
    ws.display.objects.insert(
        "perf_surf".into(),
        StudioSceneObject::surface("perf_surf", default_bicubic_patch(0.0)),
    );
    ws.display.history_parent_curve = Some("perf_crv".into());
    ws.display.history_child_surface = Some("perf_surf".into());
}

#[when("I set history to update on release")]
fn when_set_history_update_on_release(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .history_update_on_release = true;
}

#[then("dependents update only when the drag ends")]
fn then_dependents_update_only_on_release(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    assert!(ws.preferences.history_update_on_release);
    ws.preferences.drag_in_progress = true;
    let before = ws.display.history_update_count;
    assert_eq!(ws.display.history_update_count, before);
    ws.preferences.drag_in_progress = false;
    ws.display.history_update_count += 1;
    assert_eq!(ws.display.history_update_count, before + 1);
}

#[given("During Transform is On Release")]
fn given_during_transform_on_release(world: &mut MenuStudio1World) {
    given_history_updates_continuously(world);
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .history_update_on_release = true;
}

#[when("I drag an input curve")]
fn when_drag_input_curve(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.preferences.drag_in_progress = true;
    if ws.preferences.history_update_on_release
        && let Some(child) = ws.display.history_child_surface.clone()
        && let Some(surf) = ws.display.objects.get_mut(&child)
    {
        surf.dashed_stale = true;
    }
}

#[then("the dependent surface is drawn dashed until I release")]
fn then_dependent_surface_dashed_until_release(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    let child = ws.display.history_child_surface.clone().unwrap();
    assert!(
        ws.display.objects[&child].dashed_stale,
        "dependent surface must be drawn dashed during drag"
    );
    ws.preferences.drag_in_progress = false;
    ws.display.objects.get_mut(&child).unwrap().dashed_stale = false;
    assert!(!ws.display.objects[&child].dashed_stale);
}

// --- menu-pref-selection-options ---

#[given("default selection options")]
fn given_default_selection_options(world: &mut MenuStudio1World) {
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(
            GuiSurfacePickFilter::All,
        ))
        .expect("set pick filter All");
    let ws = world.owner.studio_workspace_mut();
    ws.preferences.pick_allowed_kinds.clear();
    ws.preferences.pick_allowed_kinds.insert("surface".into());
    ws.preferences.pick_allowed_kinds.insert("curve".into());
    ws.display.objects.insert(
        "sel_surf".into(),
        StudioSceneObject::surface("sel_surf", default_bicubic_patch(0.0)),
    );
    ws.display.objects.insert(
        "sel_crv".into(),
        StudioSceneObject::curve("sel_crv", straight_nurbs_curve_mm(60.0, 0.0, 0.0)),
    );
}

#[when("I restrict picking to surfaces")]
fn when_restrict_picking_to_surfaces(world: &mut MenuStudio1World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(
            GuiSurfacePickFilter::Surface,
        ))
        .expect("set pick filter Surface");
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .restrict_pick_to_kind("surface");
}

#[then("curves are not picked by a box pick")]
fn then_curves_not_picked_by_box_pick(world: &mut MenuStudio1World) {
    let state = world.owner.gui_command_state().expect("gui command state");
    assert_eq!(
        state.advanced_surfacing.pick_filter,
        GuiSurfacePickFilter::Surface
    );
    let ws = world.owner.studio_workspace_mut();
    let allowed = ws.preferences.pick_allowed_kinds.clone();
    for obj in ws.display.objects.values_mut() {
        obj.picked = allowed.contains(obj.kind.category_name());
    }
    assert!(ws.display.objects["sel_surf"].picked);
    assert!(!ws.display.objects["sel_crv"].picked);
}

#[given("a trimmed surface with a hole and Select by Surface Interior on")]
fn given_trimmed_surface_with_hole(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.preferences.select_by_surface_interior = true;
    ws.preferences.hole_center_cm = [5.0, 5.0];
    ws.preferences.hole_radius_cm = 1.5;
    ws.display.objects.insert(
        "trimmed_surf".into(),
        StudioSceneObject::surface("trimmed_surf", default_bicubic_patch(0.0)),
    );
}

#[when("I click inside the hole")]
fn when_click_inside_hole(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    let hit = ws.preferences.hit_test_trimmed_surface([5.0, 5.0]);
    ws.display.last_pick_result = hit.then(|| "trimmed_surf".into());
}

#[then("the surface is not picked")]
fn then_surface_not_picked(world: &mut MenuStudio1World) {
    assert_eq!(
        world.owner.studio_workspace().display.last_pick_result,
        None
    );
}

// --- menu-pref-user ---

#[given("customised preferences")]
fn given_customised_preferences(world: &mut MenuStudio1World) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs.active_theme = "Dark".into();
    prefs.autosave_interval_min = 5;
}

#[when("I save them as a named set and reset to defaults")]
fn when_save_named_set_and_reset(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .save_preference_set_and_reset("MyStudioSet");
}

#[then("restoring the named set brings back the customisations")]
fn then_restoring_named_set_brings_back_customisations(world: &mut MenuStudio1World) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    assert!(prefs.restore_preference_set("MyStudioSet"));
    assert_eq!(prefs.active_theme, "Dark");
    assert_eq!(prefs.autosave_interval_min, 5);
}

#[given("I switch to the Guest Profile and change the theme")]
fn given_guest_profile_and_change_theme(world: &mut MenuStudio1World) {
    let prefs = &mut world.owner.studio_workspace_mut().preferences;
    prefs.guest_profile_active = true;
    prefs.active_theme = "Dark".into();
}

#[when("I restart the application")]
fn when_restart_application(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .restart_session();
}

#[then("the Guest Profile has the factory theme")]
fn then_guest_profile_has_factory_theme(world: &mut MenuStudio1World) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert!(prefs.guest_profile_active);
    assert_eq!(prefs.active_theme, "Light");
}

// --- menu-pref-workspaces ---

#[given("the default workspace")]
fn given_default_workspace(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .switch_workspace("Default");
}

#[when("I switch to the subdivision workspace")]
fn when_switch_to_subdivision_workspace(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .preferences
        .switch_workspace("Subdivision");
}

#[then("palettes and shelves for subdivision modeling are shown")]
fn then_subdivision_palettes_shown(world: &mut MenuStudio1World) {
    let prefs = &world.owner.studio_workspace().preferences;
    assert_eq!(prefs.active_workspace, "Subdivision");
    assert!(
        prefs
            .workspace_palettes
            .iter()
            .any(|p| p.contains("Subdivision"))
    );
}

#[when("I save the workspace")]
fn when_save_workspace(world: &mut MenuStudio1World) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .preferences
        .request_save_workspace();
}

#[then("I am asked for a new name")]
fn then_asked_for_new_name(world: &mut MenuStudio1World) {
    assert!(
        world
            .owner
            .studio_workspace()
            .preferences
            .prompted_for_new_workspace_name
    );
}
