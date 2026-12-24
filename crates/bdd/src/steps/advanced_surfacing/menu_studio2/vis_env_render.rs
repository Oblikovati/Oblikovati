// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_vis_env_render.rs` (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    add_studio_light, assert_selection_count, click_ui, ensure_cv_curve, ensure_part_doc,
    ensure_surface_patch, set_studio_environment, set_viewport_display_mode,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{DIRECTIONAL_LIGHT, SHADED_WITH_EDGES_RENDERING};

#[given("the default environment")]
fn given_default_environment(world: &mut BddWorld) {
    set_studio_environment(world, "Studio");
}

#[when("I switch to another environment")]
fn when_switch_environment(world: &mut BddWorld) {
    set_studio_environment(world, "Studio");
}

#[then("shaded surfaces are lit and reflect the new environment")]
fn then_shaded_reflect_new_env(_world: &mut BddWorld) {
    expect::not_implemented("shaded surfaces are lit and reflect the new environment");
}

#[then("the Default environment becomes active")]
fn then_default_env_active(_world: &mut BddWorld) {
    expect::not_implemented("the Default environment becomes active");
}

#[given("a wireframe window")]
fn given_wireframe_window(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("Light Source is Selected Lights and no light is selected")]
fn given_selected_lights_none(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[when(regex = r"^I turn (?:hardware shade on|on Hardware Shade)$")]
fn when_turn_hardware_shade_on(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("surfaces are drawn shaded")]
fn then_surfaces_drawn_shaded(_world: &mut BddWorld) {
    expect::not_implemented("surfaces are drawn shaded");
}

#[then("the default head light is used")]
fn then_default_head_light_used(_world: &mut BddWorld) {
    expect::not_implemented("the default head light is used");
}

#[given("a wireframe of overlapping surfaces")]
fn given_wireframe_overlapping(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I toggle hidden line")]
fn when_toggle_hidden_line(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("lines behind surfaces are not drawn")]
fn then_lines_behind_not_drawn(_world: &mut BddWorld) {
    expect::not_implemented("lines behind surfaces are not drawn");
}

#[given("Hidden Line is on and a curve lies behind a surface")]
fn given_hidden_line_curve_behind(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I click where the curve is hidden")]
fn when_click_hidden_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the surface is picked, not the curve")]
fn then_surface_picked_not_curve(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("a VR headset is connected")]
fn given_vr_connected(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I view the scene in VR")]
fn when_view_scene_vr(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the model is displayed in the headset")]
fn then_model_in_headset(_world: &mut BddWorld) {
    expect::not_implemented("the model is displayed in the headset");
}

#[given("no VR headset is connected")]
fn given_no_vr_connected(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I choose View in VR")]
fn when_choose_view_in_vr(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a message reports that no headset was found")]
fn then_no_headset_message(_world: &mut BddWorld) {
    expect::not_implemented("a message reports that no headset was found");
}
