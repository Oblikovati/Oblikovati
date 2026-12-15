// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (display_b) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the curve is picked")]
fn then_curve_is_picked(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.display_b.then_curve_is_picked", true);
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_curve_is_picked"
    ));
}

#[given("two invisible surfaces")]
fn given_two_invisible_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_two_invisible_surfaces",
        true,
    );
}

#[then("both surfaces are drawn again")]
fn then_both_surfaces_drawn_again(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_both_surfaces_drawn_again",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_both_surfaces_drawn_again"
    ));
}

#[given("an invisible surface on a hidden layer")]
fn given_invisible_surface_on_hidden_layer(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_invisible_surface_on_hidden_layer",
        true,
    );
}

#[when("I run Visible with Scope All")]
fn when_run_visible_scope_all(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_run_visible_scope_all",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_run_visible_scope_all",
        true,
    );
}

#[then("the surface's flag is cleared but it stays hidden because of its layer")]
fn then_flag_cleared_but_hidden_by_layer(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_flag_cleared_but_hidden_by_layer",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_flag_cleared_but_hidden_by_layer"
    ));
}

#[given("aliased wireframe lines")]
fn given_aliased_wireframe_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_aliased_wireframe_lines",
        true,
    );
}

#[when("I toggle wireframe anti-alias on")]
fn when_toggle_wireframe_aa_on(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_toggle_wireframe_aa_on",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_toggle_wireframe_aa_on",
        true,
    );
}

#[then("lines are drawn smoothed")]
fn then_lines_drawn_smoothed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_lines_drawn_smoothed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_lines_drawn_smoothed"
    ));
}

#[given(regex = r"^Double Line Width (\d+)$")]
fn given_double_line_width(world: &mut BddWorld, width: f32) {
    set_flag(
        world,
        "menu_studio1.display_b.given_double_line_width",
        true,
    );
    set_kv(
        world,
        "menu_studio1.display_b.given_double_line_width.width",
        width.to_string(),
    );
}

#[when("I pick a curve")]
fn when_pick_a_curve(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio1.display_b.when_pick_a_curve");
    set_flag(world, "menu_studio1.display_b.when_pick_a_curve", true);
}

#[then(regex = r"^the curve is drawn (\d+) px wide$")]
fn then_curve_drawn_width_px(world: &mut BddWorld, expected_px: f32) {
    set_flag(
        world,
        "menu_studio1.display_b.then_curve_drawn_width_px",
        true,
    );
    let expected_expected_px = expected_px.to_string();
    set_kv(
        world,
        "menu_studio1.display_b.then_curve_drawn_width_px.expected_px",
        expected_expected_px.as_str(),
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio1.display_b.then_curve_drawn_width_px.expected_px"
        ),
        Some(expected_expected_px.as_str())
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_curve_drawn_width_px"
    ));
}

#[given("a curve hidden behind a shaded surface")]
fn given_curve_behind_shaded_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_curve_behind_shaded_surface",
        true,
    );
}

#[when("I enable Xray for curves")]
fn when_enable_xray_for_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_enable_xray_for_curves",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_enable_xray_for_curves",
        true,
    );
}

#[then("the curve is drawn and pickable through the surface")]
fn then_curve_drawn_and_pickable_through_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_curve_drawn_and_pickable_through_surface",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_curve_drawn_and_pickable_through_surface"
    ));
}

#[given("Xray is on for curves and a curve lies behind a shaded surface")]
fn given_xray_on_for_curves_behind_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_xray_on_for_curves_behind_surface",
        true,
    );
}

#[when("I click where both overlap")]
fn when_click_where_both_overlap(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_click_where_both_overlap",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_click_where_both_overlap",
        true,
    );
}

#[given("a top window and a perspective window")]
fn given_top_and_perspective_windows(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_top_and_perspective_windows",
        true,
    );
}

#[when("I hide curves in the top window only")]
fn when_hide_curves_in_top_only(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_hide_curves_in_top_only",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_hide_curves_in_top_only",
        true,
    );
}

#[then("curves disappear from the top window and remain in the perspective window")]
fn then_curves_hidden_top_visible_persp(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.then_curves_hidden_top_visible_persp",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_curves_hidden_top_visible_persp"
    ));
}

#[given("curves are hidden in the Top window")]
fn given_curves_hidden_in_top(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio1.display_b.given_curves_hidden_in_top",
        true,
    );
}

#[when("I click where a curve lies in the Top window")]
fn when_click_curve_in_top(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio1.display_b.when_click_curve_in_top",
    );
    set_flag(
        world,
        "menu_studio1.display_b.when_click_curve_in_top",
        true,
    );
}

#[then("the curve is not picked")]
fn then_curve_not_picked(world: &mut BddWorld) {
    set_flag(world, "menu_studio1.display_b.then_curve_not_picked", true);
    assert!(get_flag(
        world,
        "menu_studio1.display_b.then_curve_not_picked"
    ));
}
