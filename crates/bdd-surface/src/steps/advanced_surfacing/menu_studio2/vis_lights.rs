// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the list of lights and the editor of a light (#4304).

use super::shown::{assert_new_colour, assert_same_colour, remember_colour};
use crate::steps::advanced_surfacing::{
    audit::collections::add_flat_patch,
    edit_panel::set_open_choice,
    eval::blackbox::add_studio_light,
    shared::{click_ui_widget, start_named_tool},
    tool_windows::{fill_tool, open_tool},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{DIRECTIONAL_LIGHT, POINT_LIGHT, SPOT_LIGHT};

const LIT: &str = "LitPanel";

/// A shaded surface with the default light, and its colour.
fn given_lit_panel(world: &mut BddWorld) {
    add_flat_patch(world, LIT, [0.0, 10.0], [0.0, 10.0]);
    remember_colour(world, LIT);
}

#[given("a selected light")]
fn given_selected_light(world: &mut BddWorld) {
    given_lit_panel(world);
    add_studio_light(world, DIRECTIONAL_LIGHT);
    open_tool(world, "Light Lister");
    click_ui_widget(world, "Directional Light");
}

#[when("I change its intensity")]
fn when_change_light_intensity(world: &mut BddWorld) {
    // The light itself already changed the colour of the panel without lights.
    remember_colour(world, LIT);
    fill_tool(world, "Light Editor", &[("Intensity", "0.2")]);
}

#[then("shading brightness changes")]
fn then_shading_brightness_changes(world: &mut BddWorld) {
    assert_new_colour(world, LIT);
}

#[given("a point light and a spot light are selected")]
fn given_point_and_spot_selected(world: &mut BddWorld) {
    given_lit_panel(world);
    add_studio_light(world, POINT_LIGHT);
    add_studio_light(world, SPOT_LIGHT);
    open_tool(world, "Light Lister");
    click_ui_widget(world, "Select All");
}

#[when("I open the Light Editor")]
fn when_open_light_editor(world: &mut BddWorld) {
    open_tool(world, "Light Editor");
}

#[then(r#"spot-only fields are hidden and differing values show "—""#)]
fn then_mixed_light_fields(world: &mut BddWorld) {
    expect::text_absent(world, &["Spread Angle", "Drop-off"]);
    expect::field_value(world, "Light Type", "—");
}

#[given("a scene without lights")]
fn given_scene_without_lights(world: &mut BddWorld) {
    given_lit_panel(world);
}

#[when("I create a directional light")]
fn when_create_directional_light(world: &mut BddWorld) {
    open_tool(world, "Light Lister");
    click_ui_widget(world, "New Directional Light");
}

#[then("the light is listed and affects shading")]
fn then_light_listed_affects_shading(world: &mut BddWorld) {
    expect::text_shown(world, &["Directional Light"]);
    assert_new_colour(world, LIT);
}

#[given("the scene has two lights and Light Source All Lights")]
fn given_two_lights_all_lights(world: &mut BddWorld) {
    given_lit_panel(world);
    for kind in [DIRECTIONAL_LIGHT, POINT_LIGHT] {
        add_studio_light(world, kind);
    }
    open_tool(world, "Hardware Shade Options");
    set_open_choice(world, "Light Source", "All Lights");
}

#[when("I delete all lights and confirm")]
fn when_delete_all_lights(world: &mut BddWorld) {
    start_named_tool(world, "Delete All Lights");
    click_ui_widget(world, "OK");
}

#[then("the shaded view uses the default head light")]
fn then_shaded_view_uses_default_head_light(world: &mut BddWorld) {
    assert_same_colour(world, LIT);
    expect::text_shown(world, &["Default Light"]);
}
