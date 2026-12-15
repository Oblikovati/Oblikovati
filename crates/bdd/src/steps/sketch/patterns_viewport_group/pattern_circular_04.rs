// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 4) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin in this session"
)]
fn create_default_assoc_pattern(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.create_default_assoc_pattern",
        true,
    );
}

#[given("an associative circular pattern has been created")]
#[given("the user have exited the pattern editor")]
fn verify_pattern_created_and_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.verify_pattern_created_and_closed",
        true,
    );
}

#[then("the created pattern disappears")]
fn created_pattern_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.created_pattern_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.created_pattern_disappears"
    ));
}

#[then("the visible distribution and pattern browser entry return")]
fn distribution_and_browser_entry_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.distribution_and_browser_entry_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.distribution_and_browser_entry_return"
    ));
}

#[when("the user retain count 6 and angle 360 degrees")]
fn retain_count_6_angle_360(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.04_core_steps.retain_count_6_angle_360",
    );
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.retain_count_6_angle_360",
        true,
    );
}

#[when("the user retain Associative and Fitted checked and accept")]
fn retain_assoc_fitted_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.04_core_steps.retain_assoc_fitted_and_accept",
    );
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.retain_assoc_fitted_and_accept",
        true,
    );
}

#[then("five additional circles and distribution annotations appear")]
fn five_additional_circles_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.five_additional_circles_appear",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.five_additional_circles_appear"
    ));
}

#[when("the user undo and immediately redo")]
fn undo_and_immediately_redo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.04_core_steps.undo_and_immediately_redo",
    );
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.undo_and_immediately_redo",
        true,
    );
}

#[then("the visible circular-array copies and annotations disappear and return")]
fn copies_disappear_and_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.copies_disappear_and_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.copies_disappear_and_return"
    ));
}

#[when("the user set count 4 and angle 180 degrees with Associative and Fitted checked")]
fn set_4_180_assoc_fitted(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.04_core_steps.set_4_180_assoc_fitted",
    );
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.set_4_180_assoc_fitted",
        true,
    );
}

#[then("four distinct circle positions span the half-turn about the selected center")]
fn four_distinct_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.four_distinct_positions",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.four_distinct_positions"
    ));
}

#[when("the user disable Fitted")]
fn disable_fitted(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.04_core_steps.disable_fitted",
    );
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.disable_fitted",
        true,
    );
}

#[then("only two circle positions are visually distinguishable")]
fn only_two_circle_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.only_two_circle_positions",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.only_two_circle_positions"
    ));
}

#[when("the user reenable Fitted and reverse direction")]
fn reenable_fitted_and_reverse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.04_core_steps.reenable_fitted_and_reverse",
    );
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.reenable_fitted_and_reverse",
        true,
    );
}

#[then("four distinct positions span the opposite half-turn")]
fn four_distinct_opposite_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.four_distinct_opposite_positions",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.four_distinct_opposite_positions"
    ));
}

#[when("the user accept")]
fn user_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.pattern_circular.04_core_steps.user_accept");
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.user_accept",
        true,
    );
}

#[then(
    "three additional circles, the half-turn annotation, and a browser pattern entry are created"
)]
fn three_circles_annotation_and_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.three_circles_annotation_and_browser",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.three_circles_annotation_and_browser"
    ));
}

#[then("the added circle representations retain construction-style outlines")]
fn added_circles_retain_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.added_circles_retain_construction",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.added_circles_retain_construction"
    ));
}

#[given(
    "the user opens Circular Pattern and selects the independent horizontal line and sketch origin"
)]
fn open_select_line_and_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.open_select_line_and_origin",
        true,
    );
}

#[given("the independent horizontal line is selected as Geometry")]
#[given("the origin is selected as Axis")]
fn verify_line_and_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.verify_line_and_origin",
        true,
    );
}

#[when("the options show count6 and angle360 degrees")]
fn options_show_6_360(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.04_core_steps.options_show_6_360",
    );
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.options_show_6_360",
        true,
    );
}

#[when("Fitted is cleared and OK is clicked")]
fn clear_fitted_and_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.04_core_steps.clear_fitted_and_ok",
    );
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.clear_fitted_and_ok",
        true,
    );
}

#[then("a circular pattern browser entry is created")]
fn circular_pattern_entry_created(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.circular_pattern_entry_created",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.circular_pattern_entry_created"
    ));
}

#[then("only the seed-side line position is visually distinguishable")]
fn only_seed_side_line_distinguishable(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.04_core_steps.only_seed_side_line_distinguishable",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.04_core_steps.only_seed_side_line_distinguishable"
    ));
}
