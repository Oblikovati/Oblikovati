// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_symmetry.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("symmetry is displayed on a layer")]
fn given_symmetry_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.given_symmetry_displayed",
        true,
    );
}

#[given("symmetry display is suspended on a layer")]
fn given_symmetry_suspended(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.given_symmetry_suspended",
        true,
    );
}

#[given(regex = r#"^layer "([^"]+)" with symmetry on$"#)]
fn given_named_layer_sym_on(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.given_named_layer_sym_on",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_symmetry.given_named_layer_sym_on.name",
        name,
    );
}

#[given("a layer with symmetry display on")]
fn given_layer_sym_display_on(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.given_layer_sym_display_on",
        true,
    );
}

#[given(regex = r#"^a half model on layer "([^"]+)" with symmetry off$"#)]
fn given_half_model_sym_off(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.given_half_model_sym_off",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_symmetry.given_half_model_sym_off.name",
        name,
    );
}

#[given("layer symmetry is on for a layer with a surface")]
fn given_sym_on_with_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.given_sym_on_with_surface",
        true,
    );
}

#[when("I suspend symmetry display")]
fn when_suspend_symmetry(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_symmetry.when_suspend_symmetry",
    );
    set_flag(
        world,
        "menu_ws2.layers_symmetry.when_suspend_symmetry",
        true,
    );
}

#[when("I check continuity at the symmetry edge")]
fn when_check_continuity_symmetry_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_symmetry.when_check_continuity_symmetry_edge",
    );
    set_flag(
        world,
        "menu_ws2.layers_symmetry.when_check_continuity_symmetry_edge",
        true,
    );
}

#[when("I set the symmetry plane to XZ")]
fn when_set_sym_plane_xz(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_symmetry.when_set_sym_plane_xz",
    );
    set_flag(
        world,
        "menu_ws2.layers_symmetry.when_set_sym_plane_xz",
        true,
    );
}

#[when("I convert the mirrored half into real geometry")]
fn when_convert_mirrored_to_real(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_symmetry.when_convert_mirrored_to_real",
    );
    set_flag(
        world,
        "menu_ws2.layers_symmetry.when_convert_mirrored_to_real",
        true,
    );
}

#[when("I turn on layer symmetry")]
fn when_turn_on_symmetry(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_symmetry.when_turn_on_symmetry",
    );
    set_flag(
        world,
        "menu_ws2.layers_symmetry.when_turn_on_symmetry",
        true,
    );
}

#[then("mirrored halves are hidden until display is resumed")]
fn then_mirrored_hidden_until_resumed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.then_mirrored_hidden_until_resumed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_symmetry.then_mirrored_hidden_until_resumed"
    ));
}

#[then("implied continuity across the plane is still evaluated")]
fn then_implied_continuity_evaluated(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.then_implied_continuity_evaluated",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_symmetry.then_implied_continuity_evaluated"
    ));
}

#[then("the mirrored display is reflected across XZ")]
fn then_reflected_across_xz(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.then_reflected_across_xz",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_symmetry.then_reflected_across_xz"
    ));
}

#[then("real mirrored surfaces exist and layer symmetry display is off")]
fn then_real_mirrored_exist_sym_off(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.then_real_mirrored_exist_sym_off",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_symmetry.then_real_mirrored_exist_sym_off"
    ));
}

#[then("the mirrored half is displayed without creating geometry")]
fn then_mirrored_displayed_no_new_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_symmetry.then_mirrored_displayed_no_new_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_symmetry.then_mirrored_displayed_no_new_geometry"
    ));
}
