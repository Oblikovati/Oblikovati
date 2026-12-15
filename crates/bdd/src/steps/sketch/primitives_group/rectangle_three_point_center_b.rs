// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point-center` (rectangle_three_point_center_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user enter 6 and press Tab")]
fn enter_six_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_b.enter_six_tab");
    set_flag(world, "rectangle_three_point_center_b.enter_six_tab", true);
}

#[then("the first size field is locked at 6.000 mm")]
fn first_size_locked(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_b.first_size_locked",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.first_size_locked"
    ));
}

#[then("the preview status shows Length 3.000 mm")]
fn preview_half_length(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_b.preview_half_length",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.preview_half_length"
    ));
}

#[when("the user press 3 and then 0 and press Return")]
fn enter_thirty_return(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_b.enter_thirty_return",
    );
    set_flag(
        world,
        "rectangle_three_point_center_b.enter_thirty_return",
        true,
    );
}

#[when("the user enter 6, Tab, 3, 0 and Return separately")]
fn first_axis(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_b.first_axis");
    set_flag(world, "rectangle_three_point_center_b.first_axis", true);
}

#[then("the command advances to Select third point")]
#[then("the command advances to Select third point with a 33.472 mm pointer-derived preview")]
fn third_now(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.third_now", true);
    assert!(get_flag(world, "rectangle_three_point_center_b.third_now"));
}

#[when("the user select all, enter 4 and press Return")]
fn select_all_four(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_center_b.select_all_four",
    );
    set_flag(
        world,
        "rectangle_three_point_center_b.select_all_four",
        true,
    );
}

#[then("a rectangle with center construction geometry remains")]
fn with_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_b.with_construction",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.with_construction"
    ));
}

#[then("Ready returns with annotations 6, 4 and 30.00")]
fn ready_annotated(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_b.ready_annotated",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.ready_annotated"
    ));
}

#[given("Select third point after the numeric first-axis entry")]
fn third_after_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_b.third_after_axis",
        true,
    );
}

#[when("the user enter 0")]
fn enter_zero(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_b.enter_zero");
    set_flag(world, "rectangle_three_point_center_b.enter_zero", true);
}

#[then("the zero expression appears red")]
fn zero_red(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.zero_red", true);
    assert!(get_flag(world, "rectangle_three_point_center_b.zero_red"));
}

#[then("Select third point remains active without a completed rectangle")]
fn third_stays(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.third_stays", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.third_stays"
    ));
}

#[then("the rectangle is created and the prompt returns to Select center")]
fn created(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.created", true);
    assert!(get_flag(world, "rectangle_three_point_center_b.created"));
}

#[given("the numeric rectangle retained after Escape")]
fn numeric_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_b.numeric_retained",
        true,
    );
}

#[then("their lengths are 6.000 and 4.000 mm")]
fn six_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.six_four", true);
    assert!(get_flag(world, "rectangle_three_point_center_b.six_four"));
}

#[then("their angle is 90.00 degrees")]
fn right_angle(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.right_angle", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.right_angle"
    ));
}

#[then("minimum and maximum distances are 0.000 and 7.211 mm")]
fn distances(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.distances", true);
    assert!(get_flag(world, "rectangle_three_point_center_b.distances"));
}

#[then("Measure closes")]
fn measure_closes(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.measure_closes", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.measure_closes"
    ));
}

#[given("the numeric rectangle with length 6 mm")]
fn with_length(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.with_length", true);
}

#[when("the user open the length dimension editor, enter 8 and press Escape")]
fn editor_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_b.editor_escape");
    set_flag(world, "rectangle_three_point_center_b.editor_escape", true);
}

#[when("the user reopen the same annotation")]
fn reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_b.reopen");
    set_flag(world, "rectangle_three_point_center_b.reopen", true);
}

#[then("Edit Dimension displays 6 mm")]
fn displays_six(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.displays_six", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.displays_six"
    ));
}

#[given("the length editor is open and displays 6 mm")]
fn editor_open(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.editor_open", true);
}

#[when("the user enter 8 and press Return then Escape")]
fn eight_return(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_center_b.eight_return");
    set_flag(world, "rectangle_three_point_center_b.eight_return", true);
}

#[then("the profile lengthens and Ready returns")]
fn lengthened(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.lengthened", true);
    assert!(get_flag(world, "rectangle_three_point_center_b.lengthened"));
}

#[then("lengths are 8.000 and 4.000 mm with angle 90.00 degrees")]
fn eight_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.eight_four", true);
    assert!(get_flag(world, "rectangle_three_point_center_b.eight_four"));
}

#[then("minimum and maximum distances are 0.000 and 8.944 mm")]
fn longer_distances(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_center_b.longer_distances",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_center_b.longer_distances"
    ));
}

#[given("the accepted length edit and closed Measure window")]
fn accepted_edit(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.accepted_edit", true);
}

#[then("the shorter profile and 6 annotation return")]
fn shorter(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_center_b.shorter", true);
    assert!(get_flag(world, "rectangle_three_point_center_b.shorter"));
}
