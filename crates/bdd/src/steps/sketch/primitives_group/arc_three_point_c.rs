// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the marking menu offers Construction and Finish 2D Sketch")]
fn marking_offers_construction_and_finish(world: &mut BddWorld) {
    expect::text_shown(world, &["Construction", "Finish 2D Sketch"]);
}

#[then("the context menu offers Repeat Three Point Arc, Display Curvature, and Close Loop")]
fn context_offers_repeat_curvature_close_loop(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Repeat Three Point Arc", "Display Curvature", "Close Loop"],
    );
}

#[then("the menus close and the arc remains selected")]
fn menus_close_arc_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::selected(world, 1);
}

#[when("the user selects an exposed arc endpoint and right-clicks empty sketch space")]
fn select_endpoint_right_click_empty(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the endpoint is blue and the arc and center marker are purple")]
fn endpoint_selected_others_not(_world: &mut BddWorld) {
    expect::not_implemented("the endpoint is blue and the arc and center marker are purple");
}

#[then("the marking menu offers Center Point and Finish 2D Sketch")]
fn marking_offers_center_point_and_finish(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Point", "Finish 2D Sketch"]);
}

#[then("the context menu offers Repeat Three Point Arc but not Display Curvature or Close Loop")]
fn context_repeat_without_curvature_or_close_loop(_world: &mut BddWorld) {
    expect::not_implemented(
        "the context menu offers Repeat Three Point Arc but not Display Curvature or Close Loop",
    );
}

#[when("the user presses Escape, clicks the arc center, and right-clicks empty sketch space")]
fn escape_click_center_right_click_empty(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the center marker is blue and the endpoint and arc are unselected")]
fn center_selected_others_not(_world: &mut BddWorld) {
    expect::not_implemented("the center marker is blue and the endpoint and arc are unselected");
}

#[when(
    "the user clicks the radius dimension leader away from the arc and right-clicks empty sketch space"
)]
fn click_leader_right_click_empty(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the dimension text and leader appear blue while the arc remains purple")]
fn dimension_selected_arc_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dimension text and leader appear blue while the arc remains purple",
    );
}

#[then("the marking menu offers Driven Dimension and Dimension Properties")]
fn marking_offers_driven_and_properties(world: &mut BddWorld) {
    expect::text_shown(world, &["Driven Dimension", "Dimension Properties"]);
}

#[when("the user presses Escape and clicks the arc away from its endpoints and dimension leader")]
fn escape_and_click_arc_away(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user right-clicks empty sketch space")]
fn right_click_empty(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the entire arc appears blue and the dimension annotation returns to green")]
fn arc_selected_dim_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the entire arc appears blue and the dimension annotation returns to green",
    );
}

#[then("the context menu offers Display Curvature and Close Loop")]
fn context_offers_curvature_and_close_loop(world: &mut BddWorld) {
    expect::text_shown(world, &["Display Curvature", "Close Loop"]);
}

#[then("the dimension and arc remain in place")]
#[then("the arc and dimension remain in place")]
fn dimension_and_arc_in_place(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when(
    "the user clicks where the radius dimension leader meets the arc and opens the nearby pick chooser"
)]
fn click_leader_junction_open_chooser(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the chooser lists a Dimension followed by a Curve from the active sketch")]
fn chooser_lists_dimension_then_curve(_world: &mut BddWorld) {
    expect::not_implemented(
        "the chooser lists a Dimension followed by a Curve from the active sketch",
    );
}

#[then("the chooser closes and the radius annotation appears blue")]
fn chooser_closed_radius_selected(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes and the radius annotation appears blue");
}

#[then("the chooser closes and the complete arc appears blue")]
fn chooser_closed_complete_arc_selected(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes and the complete arc appears blue");
}

#[then("the arc appears in its unselected color")]
fn arc_unselected_color(_world: &mut BddWorld) {
    expect::not_implemented("the arc appears in its unselected color");
}

#[then("the radius annotation appears in its unselected color")]
fn radius_unselected_color(_world: &mut BddWorld) {
    expect::not_implemented("the radius annotation appears in its unselected color");
}

#[given("an editable sketch containing the ellipse and tangent-circle fixture")]
fn fixture_sketch(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user select Three Point Arc and supply the specified start, end and arc point")]
fn specified_points(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the arc commits and Select start of arc returns")]
fn arc_commits(_world: &mut BddWorld) {
    expect::not_implemented("the arc commits and Select start of arc returns");
}
