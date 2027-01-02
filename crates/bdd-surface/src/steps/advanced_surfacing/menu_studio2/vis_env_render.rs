// SPDX-License-Identifier: GPL-2.0-only
//! Steps for environments, shaded and hidden-line display, and virtual reality (#4304).

use super::shown::{assert_new_colour, remember_colour};
use crate::steps::{
    advanced_surfacing::{
        assertions::assert_environment_active,
        audit::{
            collections::{add_flat_patch, add_level_patch},
            drawn_panels::{area_at, assert_drawn, click_place, look_down_at},
        },
        domain_checks::create_keypoint_line,
        edit_panel::set_open_choice,
        eval::blackbox::{add_studio_light, ensure_part_doc},
        geometry_probe::Point3,
        nav_pick::view_pick::assert_picked,
        shared::{exec_cmd, start_named_tool},
        tool_windows::open_tool,
    },
    drawing::frame_probe::pictures_at,
    expect,
    shell::live_controls::eventually,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{DIRECTIONAL_LIGHT, WIREFRAME_RENDERING},
    wire::SetDisplayModeArgs,
};

/// The first surface is above the second one, as the camera sees them.
const LIT: [&str; 2] = ["LitSurface", "CoveredSurface"];
/// Places in cm on a side of the covered surface, and on a side of the surface above it.
const HIDDEN_LINE: Point3 = [5.0, 2.0, 0.0];
const FRONT_LINE: Point3 = [5.0, 0.0, 4.0];
/// The middle of the curve that is behind the surface.
const HIDDEN_CURVE: Point3 = [5.0, 5.0, 0.0];
/// Smallest difference in one colour channel between a line and the background.
const LINE_CONTRAST: u8 = 25;

/// The view shows a line at `at` when `drawn`: the colours there are then not all equal.
fn assert_line_drawn(world: &mut BddWorld, at: Point3, drawn: bool) {
    let area = area_at(world, at);
    eventually("line in the view", || {
        let colours = pictures_at(world, &[area], 8).remove(0);
        let reach = |channel: usize| {
            let values = colours.iter().map(|colour| colour[channel]);
            values.clone().max().unwrap_or(0) - values.min().unwrap_or(0)
        };
        let has_line = (0..3).any(|channel| reach(channel) >= LINE_CONTRAST);
        let message = || format!("{at:?} cm: expected a line = {drawn}, got {colours:?}");
        (has_line == drawn).then_some(()).ok_or_else(message)
    });
}

#[given("the default environment")]
fn given_default_environment(world: &mut BddWorld) {
    add_flat_patch(world, LIT[0], [0.0, 10.0], [0.0, 10.0]);
    remember_colour(world, LIT[0]);
}

#[when("I switch to another environment")]
fn when_switch_environment(world: &mut BddWorld) {
    open_tool(world, "Environment Editor");
    set_open_choice(world, "Environment", "Studio");
}

#[then("shaded surfaces are lit and reflect the new environment")]
fn then_shaded_reflect_new_env(world: &mut BddWorld) {
    assert_new_colour(world, LIT[0]);
}

#[then("the Default environment becomes active")]
fn then_default_env_active(world: &mut BddWorld) {
    assert_environment_active(world, Some("Default"));
}

/// The window draws only the edges of the bodies.
fn draw_wireframe(world: &BddWorld) {
    let args = SetDisplayModeArgs {
        mode: WIREFRAME_RENDERING,
    };
    let client = world.client().expect("wire client");
    let set = client.view().set_display_mode(&args);
    set.expect("view.setDisplayMode(wireframe)");
}

#[given("a wireframe window")]
fn given_wireframe_window(world: &mut BddWorld) {
    add_flat_patch(world, LIT[0], [0.0, 10.0], [0.0, 10.0]);
    draw_wireframe(world);
    assert_drawn(world, LIT[0], false);
}

#[given("Light Source is Selected Lights and no light is selected")]
fn given_selected_lights_none(world: &mut BddWorld) {
    given_wireframe_window(world);
    add_studio_light(world, DIRECTIONAL_LIGHT);
    open_tool(world, "Hardware Shade Options");
    set_open_choice(world, "Light Source", "Selected Lights");
}

#[when(regex = r"^I turn (?:hardware shade on|on Hardware Shade)$")]
fn when_turn_hardware_shade_on(world: &mut BddWorld) {
    exec_cmd(world, "View.Shaded");
}

#[then("surfaces are drawn shaded")]
fn then_surfaces_drawn_shaded(world: &mut BddWorld) {
    assert_drawn(world, LIT[0], true);
}

#[then("the default head light is used")]
fn then_default_head_light_used(world: &mut BddWorld) {
    assert_drawn(world, LIT[0], true);
    expect::text_shown(world, &["Default Light"]);
}

#[given("a wireframe of overlapping surfaces")]
fn given_wireframe_overlapping(world: &mut BddWorld) {
    add_level_patch(world, LIT[0], [[0.0, 10.0], [0.0, 10.0]], 4.0);
    add_level_patch(world, LIT[1], [[2.0, 8.0], [2.0, 8.0]], 0.0);
    draw_wireframe(world);
    look_down_at(world, [5.0, 5.0, 0.0]);
    assert_line_drawn(world, HIDDEN_LINE, true);
}

#[when("I toggle hidden line")]
fn when_toggle_hidden_line(world: &mut BddWorld) {
    start_named_tool(world, "Hidden Line");
}

#[then("lines behind surfaces are not drawn")]
fn then_lines_behind_not_drawn(world: &mut BddWorld) {
    assert_line_drawn(world, HIDDEN_LINE, false);
    assert_line_drawn(world, FRONT_LINE, true);
}

#[given("Hidden Line is on and a curve lies behind a surface")]
fn given_hidden_line_curve_behind(world: &mut BddWorld) {
    add_level_patch(world, LIT[0], [[0.0, 10.0], [0.0, 10.0]], 4.0);
    create_keypoint_line(world, "BehindCurve", [2.0, 5.0, 0.0], [8.0, 5.0, 0.0]);
    start_named_tool(world, "Hidden Line");
    look_down_at(world, HIDDEN_CURVE);
}

#[when("I click where the curve is hidden")]
fn when_click_hidden_curve(world: &mut BddWorld) {
    click_place(world, HIDDEN_CURVE);
}

#[then("the surface is picked, not the curve")]
fn then_surface_picked_not_curve(world: &mut BddWorld) {
    assert_picked(world, &LIT[..1]);
}

#[given("a VR headset is connected")]
fn given_vr_connected(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I view the scene in VR")]
fn when_view_scene_vr(world: &mut BddWorld) {
    start_named_tool(world, "View in VR");
}

#[then("the model is displayed in the headset")]
fn then_model_in_headset(world: &mut BddWorld) {
    expect::status(world, &["headset"]);
}

#[given("no VR headset is connected")]
fn given_no_vr_connected(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I choose View in VR")]
fn when_choose_view_in_vr(world: &mut BddWorld) {
    start_named_tool(world, "View in VR");
}

#[then("a message reports that no headset was found")]
fn then_no_headset_message(world: &mut BddWorld) {
    expect::text_shown(world, &["no headset"]);
}
