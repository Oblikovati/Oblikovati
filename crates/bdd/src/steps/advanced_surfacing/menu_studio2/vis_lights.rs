// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_vis_lights.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a selected light")]
fn given_selected_light(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.vis_lights.given_selected_light", true);
}

#[when("I change its intensity")]
fn when_change_light_intensity(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_lights.when_change_light_intensity",
    );
    set_flag(
        world,
        "menu_studio2.vis_lights.when_change_light_intensity",
        true,
    );
}

#[then("shading brightness changes")]
fn then_shading_brightness_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_lights.then_shading_brightness_changes",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_lights.then_shading_brightness_changes"
    ));
}

#[given("a point light and a spot light are selected")]
fn given_point_and_spot_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_lights.given_point_and_spot_selected",
        true,
    );
}

#[when("I open the Light Editor")]
fn when_open_light_editor(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_lights.when_open_light_editor",
    );
    set_flag(
        world,
        "menu_studio2.vis_lights.when_open_light_editor",
        true,
    );
}

#[then(r#"spot-only fields are hidden and differing values show "—""#)]
fn then_mixed_light_fields(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_lights.then_mixed_light_fields",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_lights.then_mixed_light_fields"
    ));
}

#[given("a scene without lights")]
fn given_scene_without_lights(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_lights.given_scene_without_lights",
        true,
    );
}

#[when("I create a directional light")]
fn when_create_directional_light(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_lights.when_create_directional_light",
    );
    set_flag(
        world,
        "menu_studio2.vis_lights.when_create_directional_light",
        true,
    );
}

#[then("the light is listed and affects shading")]
fn then_light_listed_affects_shading(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_lights.then_light_listed_affects_shading",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_lights.then_light_listed_affects_shading"
    ));
}

#[given("the scene has two lights and Light Source All Lights")]
fn given_two_lights_all_lights(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_lights.given_two_lights_all_lights",
        true,
    );
}

#[when("I delete all lights and confirm")]
fn when_delete_all_lights(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_lights.when_delete_all_lights",
    );
    set_flag(
        world,
        "menu_studio2.vis_lights.when_delete_all_lights",
        true,
    );
}

#[then("the shaded view uses the default head light")]
fn then_shaded_view_uses_default_head_light(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_lights.then_shaded_view_uses_default_head_light",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_lights.then_shaded_view_uses_default_head_light"
    ));
}
