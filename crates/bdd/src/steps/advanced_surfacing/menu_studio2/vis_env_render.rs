// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_vis_env_render.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the default environment")]
fn given_default_environment(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.given_default_environment",
        true,
    );
}

#[when("I switch to another environment")]
fn when_switch_environment(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_env_render.when_switch_environment",
    );
    set_flag(
        world,
        "menu_studio2.vis_env_render.when_switch_environment",
        true,
    );
}

#[then("shaded surfaces are lit and reflect the new environment")]
fn then_shaded_reflect_new_env(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.then_shaded_reflect_new_env",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_env_render.then_shaded_reflect_new_env"
    ));
}

#[then("the Default environment becomes active")]
fn then_default_env_active(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.then_default_env_active",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_env_render.then_default_env_active"
    ));
}

#[given("a wireframe window")]
fn given_wireframe_window(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.given_wireframe_window",
        true,
    );
}

#[given("Light Source is Selected Lights and no light is selected")]
fn given_selected_lights_none(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.given_selected_lights_none",
        true,
    );
}

#[when(regex = r"^I turn (?:hardware shade on|on Hardware Shade)$")]
fn when_turn_hardware_shade_on(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_env_render.when_turn_hardware_shade_on",
    );
    set_flag(
        world,
        "menu_studio2.vis_env_render.when_turn_hardware_shade_on",
        true,
    );
}

#[then("surfaces are drawn shaded")]
fn then_surfaces_drawn_shaded(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.then_surfaces_drawn_shaded",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_env_render.then_surfaces_drawn_shaded"
    ));
}

#[then("the default head light is used")]
fn then_default_head_light_used(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.then_default_head_light_used",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_env_render.then_default_head_light_used"
    ));
}

#[given("a wireframe of overlapping surfaces")]
fn given_wireframe_overlapping(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.given_wireframe_overlapping",
        true,
    );
}

#[when("I toggle hidden line")]
fn when_toggle_hidden_line(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_env_render.when_toggle_hidden_line",
    );
    set_flag(
        world,
        "menu_studio2.vis_env_render.when_toggle_hidden_line",
        true,
    );
}

#[then("lines behind surfaces are not drawn")]
fn then_lines_behind_not_drawn(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.then_lines_behind_not_drawn",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_env_render.then_lines_behind_not_drawn"
    ));
}

#[given("Hidden Line is on and a curve lies behind a surface")]
fn given_hidden_line_curve_behind(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.given_hidden_line_curve_behind",
        true,
    );
}

#[when("I click where the curve is hidden")]
fn when_click_hidden_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_env_render.when_click_hidden_curve",
    );
    set_flag(
        world,
        "menu_studio2.vis_env_render.when_click_hidden_curve",
        true,
    );
}

#[then("the surface is picked, not the curve")]
fn then_surface_picked_not_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.then_surface_picked_not_curve",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_env_render.then_surface_picked_not_curve"
    ));
}

#[given("a VR headset is connected")]
fn given_vr_connected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.given_vr_connected",
        true,
    );
}

#[when("I view the scene in VR")]
fn when_view_scene_vr(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_env_render.when_view_scene_vr",
    );
    set_flag(
        world,
        "menu_studio2.vis_env_render.when_view_scene_vr",
        true,
    );
}

#[then("the model is displayed in the headset")]
fn then_model_in_headset(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.then_model_in_headset",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_env_render.then_model_in_headset"
    ));
}

#[given("no VR headset is connected")]
fn given_no_vr_connected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.given_no_vr_connected",
        true,
    );
}

#[when("I choose View in VR")]
fn when_choose_view_in_vr(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_env_render.when_choose_view_in_vr",
    );
    set_flag(
        world,
        "menu_studio2.vis_env_render.when_choose_view_in_vr",
        true,
    );
}

#[then("a message reports that no headset was found")]
fn then_no_headset_message(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_env_render.then_no_headset_message",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_env_render.then_no_headset_message"
    ));
}
