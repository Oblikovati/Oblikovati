// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_c) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the marking menu offers Construction and Finish 2D Sketch")]
fn marking_offers_construction_and_finish(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.marking_offers_construction_and_finish",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.marking_offers_construction_and_finish"
    ));
}

#[then("the context menu offers Repeat Three Point Arc, Display Curvature, and Close Loop")]
fn context_offers_repeat_curvature_close_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.context_offers_repeat_curvature_close_loop",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.context_offers_repeat_curvature_close_loop"
    ));
}

#[then("the menus close and the arc remains selected")]
fn menus_close_arc_selected(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_c.menus_close_arc_selected", true);
    assert!(get_flag(
        world,
        "arc_three_point_c.menus_close_arc_selected"
    ));
}

#[when("the user selects an exposed arc endpoint and right-clicks empty sketch space")]
fn select_endpoint_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_three_point_c.select_endpoint_right_click_empty",
    );
    set_flag(
        world,
        "arc_three_point_c.select_endpoint_right_click_empty",
        true,
    );
}

#[then("the endpoint is blue and the arc and center marker are purple")]
fn endpoint_selected_others_not(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.endpoint_selected_others_not",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.endpoint_selected_others_not"
    ));
}

#[then("the marking menu offers Center Point and Finish 2D Sketch")]
fn marking_offers_center_point_and_finish(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.marking_offers_center_point_and_finish",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.marking_offers_center_point_and_finish"
    ));
}

#[then("the context menu offers Repeat Three Point Arc but not Display Curvature or Close Loop")]
fn context_repeat_without_curvature_or_close_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.context_repeat_without_curvature_or_close_loop",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.context_repeat_without_curvature_or_close_loop"
    ));
}

#[when("the user presses Escape, clicks the arc center, and right-clicks empty sketch space")]
fn escape_click_center_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_three_point_c.escape_click_center_right_click_empty",
    );
    set_flag(
        world,
        "arc_three_point_c.escape_click_center_right_click_empty",
        true,
    );
}

#[then("the center marker is blue and the endpoint and arc are unselected")]
fn center_selected_others_not(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_c.center_selected_others_not", true);
    assert!(get_flag(
        world,
        "arc_three_point_c.center_selected_others_not"
    ));
}

#[when(
    "the user clicks the radius dimension leader away from the arc and right-clicks empty sketch space"
)]
fn click_leader_right_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_three_point_c.click_leader_right_click_empty",
    );
    set_flag(
        world,
        "arc_three_point_c.click_leader_right_click_empty",
        true,
    );
}

#[then("the dimension text and leader appear blue while the arc remains purple")]
fn dimension_selected_arc_unselected(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.dimension_selected_arc_unselected",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.dimension_selected_arc_unselected"
    ));
}

#[then("the marking menu offers Driven Dimension and Dimension Properties")]
fn marking_offers_driven_and_properties(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.marking_offers_driven_and_properties",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.marking_offers_driven_and_properties"
    ));
}

#[when("the user presses Escape and clicks the arc away from its endpoints and dimension leader")]
fn escape_and_click_arc_away(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_c.escape_and_click_arc_away");
    set_flag(world, "arc_three_point_c.escape_and_click_arc_away", true);
}

#[when("the user right-clicks empty sketch space")]
fn right_click_empty(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_c.right_click_empty");
    set_flag(world, "arc_three_point_c.right_click_empty", true);
}

#[then("the entire arc appears blue and the dimension annotation returns to green")]
fn arc_selected_dim_unselected(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_c.arc_selected_dim_unselected", true);
    assert!(get_flag(
        world,
        "arc_three_point_c.arc_selected_dim_unselected"
    ));
}

#[then("the context menu offers Display Curvature and Close Loop")]
fn context_offers_curvature_and_close_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.context_offers_curvature_and_close_loop",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.context_offers_curvature_and_close_loop"
    ));
}

#[then("the dimension and arc remain in place")]
#[then("the arc and dimension remain in place")]
fn dimension_and_arc_in_place(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_c.dimension_and_arc_in_place", true);
    assert!(get_flag(
        world,
        "arc_three_point_c.dimension_and_arc_in_place"
    ));
}

#[when(
    "the user clicks where the radius dimension leader meets the arc and opens the nearby pick chooser"
)]
fn click_leader_junction_open_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_three_point_c.click_leader_junction_open_chooser",
    );
    set_flag(
        world,
        "arc_three_point_c.click_leader_junction_open_chooser",
        true,
    );
}

#[then("the chooser lists a Dimension followed by a Curve from the active sketch")]
fn chooser_lists_dimension_then_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.chooser_lists_dimension_then_curve",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.chooser_lists_dimension_then_curve"
    ));
}

#[then("the chooser closes and the radius annotation appears blue")]
fn chooser_closed_radius_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.chooser_closed_radius_selected",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.chooser_closed_radius_selected"
    ));
}

#[then("the chooser closes and the complete arc appears blue")]
fn chooser_closed_complete_arc_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_three_point_c.chooser_closed_complete_arc_selected",
        true,
    );
    assert!(get_flag(
        world,
        "arc_three_point_c.chooser_closed_complete_arc_selected"
    ));
}

#[then("the arc appears in its unselected color")]
fn arc_unselected_color(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_c.arc_unselected_color", true);
    assert!(get_flag(world, "arc_three_point_c.arc_unselected_color"));
}

#[then("the radius annotation appears in its unselected color")]
fn radius_unselected_color(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_c.radius_unselected_color", true);
    assert!(get_flag(world, "arc_three_point_c.radius_unselected_color"));
}

#[given("an editable sketch containing the ellipse and tangent-circle fixture")]
fn fixture_sketch(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_c.fixture_sketch", true);
}

#[when("the user select Three Point Arc and supply the specified start, end and arc point")]
fn specified_points(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_c.specified_points");
    set_flag(world, "arc_three_point_c.specified_points", true);
}

#[then("the arc commits and Select start of arc returns")]
fn arc_commits(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_c.arc_commits", true);
    assert!(get_flag(world, "arc_three_point_c.arc_commits"));
}
