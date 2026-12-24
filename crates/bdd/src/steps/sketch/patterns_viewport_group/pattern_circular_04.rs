// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 4) (#4306).

use super::ops;
use crate::steps::expect;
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
fn created_pattern_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the created pattern disappears");
}

#[then("the visible distribution and pattern browser entry return")]
fn distribution_and_browser_entry_return(_world: &mut BddWorld) {
    expect::not_implemented("the visible distribution and pattern browser entry return");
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
fn five_additional_circles_appear(_world: &mut BddWorld) {
    expect::not_implemented("five additional circles and distribution annotations appear");
}

#[when("the user undo and immediately redo")]
fn undo_and_immediately_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the visible circular-array copies and annotations disappear and return")]
fn copies_disappear_and_return(_world: &mut BddWorld) {
    expect::not_implemented(
        "the visible circular-array copies and annotations disappear and return",
    );
}

#[when("the user set count 4 and angle 180 degrees with Associative and Fitted checked")]
fn set_4_180_assoc_fitted(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("four distinct circle positions span the half-turn about the selected center")]
fn four_distinct_positions(_world: &mut BddWorld) {
    expect::not_implemented(
        "four distinct circle positions span the half-turn about the selected center",
    );
}

#[when("the user disable Fitted")]
fn disable_fitted(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("only two circle positions are visually distinguishable")]
fn only_two_circle_positions(_world: &mut BddWorld) {
    expect::not_implemented("only two circle positions are visually distinguishable");
}

#[when("the user reenable Fitted and reverse direction")]
fn reenable_fitted_and_reverse(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("four distinct positions span the opposite half-turn")]
fn four_distinct_opposite_positions(_world: &mut BddWorld) {
    expect::not_implemented("four distinct positions span the opposite half-turn");
}

#[when("the user accept")]
fn user_accept(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then(
    "three additional circles, the half-turn annotation, and a browser pattern entry are created"
)]
fn three_circles_annotation_and_browser(_world: &mut BddWorld) {
    expect::not_implemented(
        "three additional circles, the half-turn annotation, and a browser pattern entry are created",
    );
}

#[then("the added circle representations retain construction-style outlines")]
fn added_circles_retain_construction(_world: &mut BddWorld) {
    expect::not_implemented("the added circle representations retain construction-style outlines");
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
fn circular_pattern_entry_created(_world: &mut BddWorld) {
    expect::not_implemented("a circular pattern browser entry is created");
}

#[then("only the seed-side line position is visually distinguishable")]
fn only_seed_side_line_distinguishable(_world: &mut BddWorld) {
    expect::not_implemented("only the seed-side line position is visually distinguishable");
}
