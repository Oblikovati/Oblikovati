// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_vis_lights.rs` (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{add_studio_light, click_ui};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{DIRECTIONAL_LIGHT, POINT_LIGHT};

#[given("a selected light")]
fn given_selected_light(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[when("I change its intensity")]
fn when_change_light_intensity(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("shading brightness changes")]
fn then_shading_brightness_changes(_world: &mut BddWorld) {
    expect::not_implemented("shading brightness changes");
}

#[given("a point light and a spot light are selected")]
fn given_point_and_spot_selected(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[when("I open the Light Editor")]
fn when_open_light_editor(world: &mut BddWorld) {
    add_studio_light(world, POINT_LIGHT);
}

#[then(r#"spot-only fields are hidden and differing values show "—""#)]
fn then_mixed_light_fields(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("a scene without lights")]
fn given_scene_without_lights(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[when("I create a directional light")]
fn when_create_directional_light(world: &mut BddWorld) {
    add_studio_light(world, POINT_LIGHT);
}

#[then("the light is listed and affects shading")]
fn then_light_listed_affects_shading(_world: &mut BddWorld) {
    expect::not_implemented("the light is listed and affects shading");
}

#[given("the scene has two lights and Light Source All Lights")]
fn given_two_lights_all_lights(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[when("I delete all lights and confirm")]
fn when_delete_all_lights(world: &mut BddWorld) {
    add_studio_light(world, POINT_LIGHT);
}

#[then("the shaded view uses the default head light")]
fn then_shaded_view_uses_default_head_light(_world: &mut BddWorld) {
    expect::not_implemented("the shaded view uses the default head light");
}
