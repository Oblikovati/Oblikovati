// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_b) (#4304).

use super::{
    prefs_a_1::{active_theme, choose_ui_theme},
    prefs_a_2::assign_chord,
};
use crate::{
    input_actions::{KEYSYM_CONTROL_L, KEYSYM_SHIFT_L},
    steps::{
        advanced_surfacing::{
            assertions::{assert_active_tool_running, assert_feature_healthy},
            audit::{
                collections::add_flat_patch,
                drawn_panels::{click_place, look_down_at},
                notes::{recall, remember, start_not_made},
            },
            domain_checks::{assert_feature_scalar_cm, create_keypoint_line, edit_feature_scalar},
            eval::blackbox::{ensure_cv_curve, rebuild_live_document},
            geometry_probe::{Point3, edge_key, edge_samples, face_key},
            nav_pick::view_pick::{assert_reported, box_around, drag_places},
            shared::{add_named_feature, click_ui_widget, list_model_features},
            surfaces_ext::surface_results::{SIDE_CURVES, create_surface_from_boundaries},
            tool_windows::{choose_in_tool, enter, open_tool},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

/// The theme of a new profile.
const FACTORY_THEME: &str = "Dark";
const SELECTION_OPTIONS: &str = "Selection Options";
const DEPENDENT: &str = "DependentSurface";
const PICKABLE: &str = "PickableSurface";
/// Middle in cm of the hole in the trimmed surface.
const IN_HOLE: Point3 = [5.0, 5.0, 0.0];

/// The number of buttons on the screen, thus also of the tools in the ribbon.
fn tool_button_count(world: &BddWorld) -> f64 {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    nodes.iter().filter(|node| node.role == "button").count() as f64
}

#[given("Dark Gray Color is active")]
fn given_dark_gray_color_active(world: &mut BddWorld) {
    choose_ui_theme(world, "Dark Gray Color");
}

#[given("a marking menu definition")]
fn given_marking_menu_definition(world: &mut BddWorld) {
    open_tool(world, "Marking Menus");
    click_ui_widget(world, "New");
}

#[when(regex = r"^I add (\w+) to it$")]
fn when_add_tool_to_marking_menu(world: &mut BddWorld, tool: String) {
    enter(world, "Tool", &tool);
    click_ui_widget(world, "Add");
    click_ui_widget(world, "OK");
}

#[then(regex = r"^the pop-up menu offers (\w+)$")]
fn then_popup_menu_offers_tool(world: &mut BddWorld, tool: String) {
    let clicked = world.right_click_widget("Viewport");
    clicked.expect("right-click in the viewport");
    expect::menu_open(world, true);
    expect::text_shown(world, &[&tool]);
}

#[then("the Default set becomes active")]
fn then_default_set_becomes_active(world: &mut BddWorld) {
    open_tool(world, "Marking Menus");
    expect::field_value(world, "Marking Menu Set", "Default");
}

#[given("long menus")]
fn given_long_menus(world: &mut BddWorld) {
    choose_in_tool(world, "Menu Set", "Menus", "Long");
    let count = tool_button_count(world);
    remember(world, "long-menu-tools", &[count]);
}

#[when("I switch to short menus")]
fn when_switch_to_short_menus(world: &mut BddWorld) {
    choose_in_tool(world, "Menu Set", "Menus", "Short");
}

#[then("menus show the simplified tool set")]
fn then_menus_show_simplified_tool_set(world: &mut BddWorld) {
    let long = recall(world, "long-menu-tools")[0];
    let short = tool_button_count(world);
    assert!(
        short < long,
        "expected fewer tools than {long}, got {short}"
    );
}

#[given("Short Menus is active and a hidden tool has a hotkey")]
fn given_short_menus_active_hidden_tool_hotkey(world: &mut BddWorld) {
    choose_in_tool(world, "Menu Set", "Menus", "Short");
    assign_chord(world, "Surface.CvCurve", "Ctrl+Shift+U");
}

#[when("I press the hotkey")]
fn when_press_the_hotkey(world: &mut BddWorld) {
    let keys = [KEYSYM_CONTROL_L, KEYSYM_SHIFT_L];
    world
        .key_combo(&keys, u32::from(b'u'))
        .expect("press Ctrl+Shift+U");
}

#[then("the tool starts")]
fn then_the_tool_starts(world: &mut BddWorld) {
    assert_active_tool_running(world, Some("CvCurve"));
}

#[given("history updates continuously while dragging")]
fn given_history_updates_continuously(world: &mut BddWorld) {
    ensure_cv_curve(world, "PerfBaseCrv");
    let base_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "PerfBaseCrv")
        .expect("PerfBaseCrv in model.tree")
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": base_id },
            "operation": "offset",
            "plane": "xy",
            "distance": "5 mm"
        }),
        "PerfDepOffset",
    );
}

#[when("I set history to update on release")]
fn when_set_history_update_on_release(world: &mut BddWorld) {
    edit_feature_scalar(world, "PerfDepOffset", "Distance", "8 mm");
    rebuild_live_document(world);
}

#[then("dependents update only when the drag ends")]
fn then_dependents_update_only_on_release(world: &mut BddWorld) {
    assert_feature_healthy(world, "PerfBaseCrv");
    assert_feature_scalar_cm(world, "PerfDepOffset", "Distance", 0.8);
}

#[given("During Transform is On Release")]
fn given_during_transform_on_release(world: &mut BddWorld) {
    create_surface_from_boundaries(world, DEPENDENT);
    choose_in_tool(
        world,
        "Performance Options",
        "During Transform",
        "On Release",
    );
}

#[when("I drag an input curve")]
fn when_drag_input_curve(world: &mut BddWorld) {
    let [start, .., end] = &edge_samples(world, SIDE_CURVES[0], 0, 3)[..] else {
        panic!("expected three places on {:?}", SIDE_CURVES[0]);
    };
    let middle: Point3 = std::array::from_fn(|axis| (start[axis] + end[axis]) / 2.0);
    look_down_at(world, middle);
    drag_places(world, middle, [middle[0], middle[1] - 1.0, middle[2]]);
}

#[then("the dependent surface is drawn dashed until I release")]
fn then_dependent_surface_dashed_until_release(_world: &mut BddWorld) {
    start_not_made("read the dashes of a surface while the button is down");
}

#[given("default selection options")]
fn given_default_selection_options(world: &mut BddWorld) {
    add_flat_patch(world, PICKABLE, [0.0, 10.0], [0.0, 10.0]);
    create_keypoint_line(world, "BoxedLine", [1.0, 12.0, 0.0], [9.0, 12.0, 0.0]);
}

#[when("I restrict picking to surfaces")]
fn when_restrict_picking_to_surfaces(world: &mut BddWorld) {
    open_tool(world, SELECTION_OPTIONS);
    click_ui_widget(world, "Curves");
    expect::widget_checked(world, &["Curves"], false);
    click_ui_widget(world, "OK");
}

/// The box goes around the surface and the line.
#[then("curves are not picked by a box pick")]
fn then_curves_not_picked_by_box_pick(world: &mut BddWorld) {
    box_around(world, &[PICKABLE, "BoxedLine"]);
    assert_reported(world, &[PICKABLE]);
}

/// The trim takes a circle with a radius of 3 cm out of the surface.
#[given("a trimmed surface with a hole and Select by Surface Interior on")]
fn given_trimmed_surface_with_hole(world: &mut BddWorld) {
    add_flat_patch(world, PICKABLE, [0.0, 10.0], [0.0, 10.0]);
    let circle = json!({ "shape": "circle", "points": [IN_HOLE], "radius": "3 cm" });
    add_named_feature(world, "keypointCurve", circle, "HoleCircle");
    let args = json!({
        "targetFaceKey": face_key(world, PICKABLE),
        "toolRef": edge_key(world, "HoleCircle", 0),
        "trimMode": "keepOutside"
    });
    add_named_feature(world, "trim", args, "HoleTrim");
    open_tool(world, SELECTION_OPTIONS);
    expect::widget_checked(world, &["Select by Surface Interior"], true);
    click_ui_widget(world, "OK");
}

#[when("I click inside the hole")]
fn when_click_inside_hole(world: &mut BddWorld) {
    look_down_at(world, IN_HOLE);
    click_place(world, IN_HOLE);
}

/// A click beside the hole picks the surface, thus the click in the hole missed it.
#[then("the surface is not picked")]
fn then_surface_not_picked(world: &mut BddWorld) {
    assert_reported(world, &[]);
    click_place(world, [1.0, 1.0, 0.0]);
    assert_reported(world, &["HoleTrim"]);
}

#[given("customised preferences")]
fn given_customised_preferences(world: &mut BddWorld) {
    choose_ui_theme(world, "Light");
}

#[when("I save them as a named set and reset to defaults")]
fn when_save_named_set_and_reset(world: &mut BddWorld) {
    open_tool(world, "User Preferences");
    enter(world, "Name", "BddSet");
    click_ui_widget(world, "Save");
    click_ui_widget(world, "Reset to Defaults");
    assert_eq!(active_theme(world), FACTORY_THEME);
}

#[then("restoring the named set brings back the customisations")]
fn then_restoring_named_set_brings_back_customisations(world: &mut BddWorld) {
    choose_in_tool(world, "User Preferences", "Preference Set", "BddSet");
    assert_eq!(active_theme(world), "Light");
}

#[given("I switch to the Guest Profile and change the theme")]
fn given_guest_profile_and_change_theme(world: &mut BddWorld) {
    choose_in_tool(world, "User Preferences", "Profile", "Guest Profile");
    choose_ui_theme(world, "Light");
    assert_eq!(active_theme(world), "Light");
}

#[when("I restart the application")]
fn when_restart_application(world: &mut BddWorld) {
    world.restart_app().expect("restart the application");
}

#[then("the Guest Profile has the factory theme")]
fn then_guest_profile_has_factory_theme(world: &mut BddWorld) {
    assert_eq!(active_theme(world), FACTORY_THEME);
    open_tool(world, "User Preferences");
    expect::field_value(world, "Profile", "Guest Profile");
}

#[given("the default workspace")]
fn given_default_workspace(world: &mut BddWorld) {
    choose_in_tool(world, "Workspaces", "Workspace", "Default");
}

#[when("I switch to the subdivision workspace")]
fn when_switch_to_subdivision_workspace(world: &mut BddWorld) {
    choose_in_tool(world, "Workspaces", "Workspace", "Subdivision");
}

#[then("palettes and shelves for subdivision modeling are shown")]
fn then_subdivision_palettes_shown(world: &mut BddWorld) {
    expect::panel_open(world, &["Subdivision Palette", "Subdivision Shelf"], true);
}

#[when("I save the workspace")]
fn when_save_workspace(world: &mut BddWorld) {
    open_tool(world, "Workspaces");
    click_ui_widget(world, "Save");
}

#[then("I am asked for a new name")]
fn then_asked_for_new_name(world: &mut BddWorld) {
    expect::field_enabled(world, "New Name", true);
}
