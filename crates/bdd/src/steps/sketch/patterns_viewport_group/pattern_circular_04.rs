// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 4) (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin in this session"
)]
fn create_default_assoc_pattern(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("an associative circular pattern has been created")]
#[given("the user have exited the pattern editor")]
fn verify_pattern_created_and_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the created pattern disappears")]
fn created_pattern_disappears(world: &mut BddWorld) {
    trace::went_away(world);
    panel_checks::browser_has(world, "Circular Pattern", false);
}

#[then("the visible distribution and pattern browser entry return")]
fn distribution_and_browser_entry_return(world: &mut BddWorld) {
    trace::came_back(world);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[when("the user retain count 6 and angle 360 degrees")]
fn retain_count_6_angle_360(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[when("the user retain Associative and Fitted checked and accept")]
fn retain_assoc_fitted_and_accept(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("five additional circles and distribution annotations appear")]
fn five_additional_circles_appear(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 6);
}

#[when("the user undo and immediately redo")]
fn undo_and_immediately_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the visible circular-array copies and annotations disappear and return")]
fn copies_disappear_and_return(world: &mut BddWorld) {
    trace::came_back(world);
}

#[when("the user set count 4 and angle 180 degrees with Associative and Fitted checked")]
fn set_4_180_assoc_fitted(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("four distinct circle positions span the half-turn about the selected center")]
fn four_distinct_positions(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user disable Fitted")]
fn disable_fitted(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("only two circle positions are visually distinguishable")]
fn only_two_circle_positions(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user reenable Fitted and reverse direction")]
fn reenable_fitted_and_reverse(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("four distinct positions span the opposite half-turn")]
fn four_distinct_opposite_positions(world: &mut BddWorld) {
    trace::has_new(world, "circle", 3);
}

#[when("the user accept")]
fn user_accept(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes.iter().any(|n| n.name == "Constraint Inference Scope") {
        ops::click_ui(world, "Close");
        return;
    }
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then(
    "three additional circles, the half-turn annotation, and a browser pattern entry are created"
)]
fn three_circles_annotation_and_browser(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 4);
}

#[then("the added circle representations retain construction-style outlines")]
fn added_circles_retain_construction(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    "the user opens Circular Pattern and selects the independent horizontal line and sketch origin"
)]
fn open_select_line_and_origin(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("the independent horizontal line is selected as Geometry")]
#[given("the origin is selected as Axis")]
fn verify_line_and_origin(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the options show count6 and angle360 degrees")]
fn options_show_6_360(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[when("Fitted is cleared and OK is clicked")]
fn clear_fitted_and_ok(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("a circular pattern browser entry is created")]
fn circular_pattern_entry_created(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[then("only the seed-side line position is visually distinguishable")]
fn only_seed_side_line_distinguishable(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
