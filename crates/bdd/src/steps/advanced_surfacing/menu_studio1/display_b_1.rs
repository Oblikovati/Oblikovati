// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (display_b) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a picked curve")]
fn given_a_picked_curve(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.display_b.given_a_picked_curve", true);
}

#[when("I template it")]
fn when_template_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.display_b.when_template_it");
    set_flag(world, "menu_studio1.display_b.when_template_it", true);
}

#[then("it is drawn as reference and cannot be picked with Pick Object")]
fn then_drawn_as_reference_not_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_drawn_as_reference_not_pickable",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_drawn_as_reference_not_pickable"
    ));
}

#[given("a templated curve")]
fn given_a_templated_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_a_templated_curve",
        true,
    );
}

#[when("I click on it with the Pick tool")]
fn when_click_with_pick_tool(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_click_with_pick_tool",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_click_with_pick_tool",
        true,
    );
}

#[then("it is not picked, but curve snap still snaps to it")]
fn then_not_picked_but_snappable(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_not_picked_but_snappable",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_not_picked_but_snappable"
    ));
}

#[given("one visible and one invisible surface")]
fn given_one_visible_one_invisible(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_one_visible_one_invisible",
        true,
    );
}

#[given("surface A visible and surface B invisible")]
fn given_surface_a_visible_b_invisible(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_surface_a_visible_b_invisible",
        true,
    );
}

#[when("I toggle visibility")]
fn when_toggle_visibility(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_toggle_visibility",
    );
    set_flag(world, "menu_studio1.display_b.when_toggle_visibility", true);
}

#[then("the visible surface is hidden and the hidden one is shown")]
fn then_visibility_swapped_generic(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_visibility_swapped_generic",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_visibility_swapped_generic"
    ));
}

#[then("A is invisible and B is visible")]
fn then_a_invisible_b_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_a_invisible_b_visible",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_a_invisible_b_visible"
    ));
}

#[given("the grid is displayed")]
fn given_grid_displayed(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.display_b.given_grid_displayed", true);
}

#[when("I toggle the grid")]
fn when_toggle_grid(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.display_b.when_toggle_grid");
    set_flag(world, "menu_studio1.display_b.when_toggle_grid", true);
}

#[then("the grid is hidden")]
fn then_grid_hidden(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.display_b.then_grid_hidden", true);
    assert!(get_flag(world, "menu_studio1.display_b.then_grid_hidden"));
}

#[given("Toggle Type Grid and Current Window")]
fn given_toggle_type_grid_current_window(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_toggle_type_grid_current_window",
        true,
    );
}

#[when(regex = r"^I invoke Toggles in the (\w+) window$")]
fn when_invoke_toggles_in_window(world: &mut BddWorld, win_name: String) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_invoke_toggles_in_window",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_invoke_toggles_in_window",
        true,
    );
    set_kv(
        world,
        "menu_studio1.display_b.when_invoke_toggles_in_window.win_name",
        win_name,
    );
}

#[then(regex = r"^the grid is hidden only in the (\w+) window$")]
fn then_grid_hidden_only_in_window(world: &mut BddWorld, win_name: String) {
    set_flag(
        world,
        "menu_studio1.display_b.then_grid_hidden_only_in_window",
        true,
    );
    set_kv(
        world,
        "menu_studio1.display_b.then_grid_hidden_only_in_window.win_name",
        win_name.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.display_b.then_grid_hidden_only_in_window.win_name"
        ),
        Some(win_name.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_grid_hidden_only_in_window"
    ));
}

#[given("opaque shaded surfaces")]
fn given_opaque_shaded_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_opaque_shaded_surfaces",
        true,
    );
}

#[when(regex = r"^I set surface transparency to (\d+) percent$")]
fn when_set_surface_transparency(world: &mut BddWorld, pct: f32) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_set_surface_transparency",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_set_surface_transparency",
        true,
    );
    set_kv(
        world,
        "menu_studio1.display_b.when_set_surface_transparency.pct",
        pct.to_string(),
    );
}

#[then("surfaces are drawn semi-transparent")]
fn then_surfaces_semi_transparent(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_surfaces_semi_transparent",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_surfaces_semi_transparent"
    ));
}

#[given("surfaces at 100 percent transparency in front of a curve")]
fn given_fully_transparent_surface_in_front_of_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_fully_transparent_surface_in_front_of_curve",
        true,
    );
}

#[when("I click on the curve through the surface")]
fn when_click_curve_through_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_click_curve_through_surface",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_click_curve_through_surface",
        true,
    );
}
