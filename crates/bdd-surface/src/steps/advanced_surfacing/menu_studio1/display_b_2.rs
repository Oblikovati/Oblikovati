// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Display menu: Visible, Xray and Show (#4304).

use super::display_b_1::{CURVE, ON_CURVE, PAIR, add_curve, add_pair, click_curve};
use crate::steps::{
    advanced_surfacing::{
        audit::{
            collections::{add_level_patch, body_keys, create_collection, set_collection_visible},
            drawn_panels::{assert_drawn, click_place},
            saved_visibility::hide_surface,
        },
        drawn_marks::{line_width, steps_across, window_area},
        nav_pick::view_pick::assert_reported,
        shared::click_ui_widget,
        tool_windows::{choose_in_tool, open_tool},
    },
    expect,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const LAYER: &str = "HiddenLayer";

#[then("the curve is picked")]
fn then_curve_is_picked(world: &mut BddWorld) {
    assert_reported(world, &[CURVE]);
}

#[given("two invisible surfaces")]
fn given_two_invisible_surfaces(world: &mut BddWorld) {
    add_pair(world);
    for name in PAIR {
        hide_surface(world, name);
    }
}

#[then("both surfaces are drawn again")]
fn then_both_surfaces_drawn_again(world: &mut BddWorld) {
    for name in PAIR {
        assert_drawn(world, name, true);
    }
}

#[given("an invisible surface on a hidden layer")]
fn given_invisible_surface_on_hidden_layer(world: &mut BddWorld) {
    add_pair(world);
    hide_surface(world, PAIR[0]);
    let keys = body_keys(world, &PAIR[..1]);
    create_collection(world, LAYER, None, Some(keys));
    set_collection_visible(world, LAYER, false);
}

#[when("I run Visible with Scope All")]
fn when_run_visible_scope_all(world: &mut BddWorld) {
    choose_in_tool(world, "Visible", "Scope", "All");
}

/// The surface comes back with its layer, thus it is no longer hidden itself.
#[then("the surface's flag is cleared but it stays hidden because of its layer")]
fn then_flag_cleared_but_hidden_by_layer(world: &mut BddWorld) {
    assert_drawn(world, PAIR[0], false);
    set_collection_visible(world, LAYER, true);
    assert_drawn(world, PAIR[0], true);
}

#[given("a curve hidden behind a shaded surface")]
fn given_curve_behind_shaded_surface(world: &mut BddWorld) {
    add_curve(world);
    add_level_patch(world, "CoverSrf", [[0.0, 10.0], [0.0, 10.0]], 1.0);
    let width = line_width(world, ON_CURVE);
    assert_eq!(width, 0, "the surface must cover the curve");
}

#[when("I enable Xray for curves")]
fn when_enable_xray_for_curves(world: &mut BddWorld) {
    open_tool(world, "Xray");
    click_ui_widget(world, "Curves");
    expect::widget_checked(world, &["Curves"], true);
    // The window changes the view only when the user accepts it.
    click_ui_widget(world, "OK");
}

#[then("the curve is drawn and pickable through the surface")]
fn then_curve_drawn_and_pickable_through_surface(world: &mut BddWorld) {
    let width = line_width(world, ON_CURVE);
    assert!(width > 0, "expected the curve through the surface");
    click_place(world, ON_CURVE);
    then_curve_is_picked(world);
}

#[given("Xray is on for curves and a curve lies behind a shaded surface")]
fn given_xray_on_for_curves_behind_surface(world: &mut BddWorld) {
    given_curve_behind_shaded_surface(world);
    when_enable_xray_for_curves(world);
}

#[when("I click where both overlap")]
fn when_click_where_both_overlap(world: &mut BddWorld) {
    click_curve(world);
}

#[given("a top window and a perspective window")]
fn given_top_and_perspective_windows(world: &mut BddWorld) {
    add_curve(world);
}

/// Hide the curves in the window `Top`.
#[when("I hide curves in the top window only")]
fn when_hide_curves_in_top_only(world: &mut BddWorld) {
    choose_in_tool(world, "Show", "Window", "Top");
    open_tool(world, "Show");
    click_ui_widget(world, "Curves");
    expect::widget_checked(world, &["Curves"], false);
}

#[then("curves disappear from the top window and remain in the perspective window")]
fn then_curves_hidden_top_visible_persp(world: &mut BddWorld) {
    let areas = ["Top", "Perspective"].map(|name| window_area(world, name));
    let [hidden, shown] = areas.map(|area| steps_across(world, area));
    assert_eq!(hidden, 0, "lines in the Top window");
    assert!(shown > 0, "expected the curve in the Perspective window");
}

#[given("curves are hidden in the Top window")]
fn given_curves_hidden_in_top(world: &mut BddWorld) {
    add_curve(world);
    when_hide_curves_in_top_only(world);
}

#[when("I click where a curve lies in the Top window")]
fn when_click_curve_in_top(world: &mut BddWorld) {
    let [left, top, width, height] = window_area(world, "Top");
    let clicked = world.click_at([left + width / 2, top + height / 2]);
    clicked.unwrap_or_else(|e| panic!("click in the Top window: {e}"));
}

#[then("the curve is not picked")]
fn then_curve_not_picked(world: &mut BddWorld) {
    assert_reported(world, &[]);
}
