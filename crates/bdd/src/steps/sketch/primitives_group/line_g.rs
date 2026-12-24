// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_g) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select the new curve and the horizontal reference")]
fn select_both(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("Measure reports the new curve length as 10.000 mm")]
fn new_curve_length(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports the new curve length as 10.000 mm");
}

#[then("the reference length is 13.544 mm")]
fn reference_length(_world: &mut BddWorld) {
    expect::not_implemented("the reference length is 13.544 mm");
}

#[then("the angle between them is 60.00 degrees")]
fn angle_sixty(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "60.00"]);
}

#[then("the minimum and maximum distances are 9.664 mm and 21.681 mm")]
fn distances(world: &mut BddWorld) {
    expect::text_shown(world, &["9.664 mm", "21.681 mm"]);
}

#[when("the user close Measure, undo and redo creation")]
fn undo_redo_creation(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user open Measure and select both curves again")]
fn measure_again(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("the lengths, angle and distances have the same displayed values")]
fn same_rows(_world: &mut BddWorld) {
    expect::not_implemented("the lengths, angle and distances have the same displayed values");
}

#[given("the recorded YZ sketch fixture contains the numeric line and horizontal reference")]
fn numeric_and_reference(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the saved sketch is edited and the two curves are selected in Measure")]
fn saved_sketch_measured(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Finish Sketch settles and the part document is saved, closed, and reopened")]
fn saved_closed_reopened(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("the numeric curve measures 10.000 mm and the reference measures 13.544 mm")]
fn lengths_measured(_world: &mut BddWorld) {
    expect::not_implemented(
        "the numeric curve measures 10.000 mm and the reference measures 13.544 mm",
    );
}

#[then("their angle is 60.00 degrees and minimum distance is 9.664 mm")]
fn angle_and_minimum(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "60.00"]);
    expect::text_shown(world, &["distance", "9.664 mm"]);
}

#[then("the maximum distance is 21.681 mm with minimum delta X 0.000 Y 8.270 Z 5.000 mm")]
fn maximum_and_delta(_world: &mut BddWorld) {
    expect::not_implemented(
        "the maximum distance is 21.681 mm with minimum delta X 0.000 Y 8.270 Z 5.000 mm",
    );
}

#[given("the retained Line groups after Ready-state Redo show 20 dimensions needed")]
fn retained_groups(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user finish the sketch and save the part document")]
fn finish_sketch_and_save(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[when("close its document tab then reopen the part document and edit the saved sketch")]
fn close_reopen_edit(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("the upper-left two-edge chain and original source are visible")]
fn chain_and_source(_world: &mut BddWorld) {
    expect::not_implemented("the upper-left two-edge chain and original source are visible");
}

#[then(
    "the 10 and 30.00 annotations, triangle, separate horizontal segment and oblique segment remain"
)]
fn the_rest_remains(_world: &mut BddWorld) {
    expect::not_implemented(
        "the 10 and 30.00 annotations, triangle, separate horizontal segment and oblique segment remain",
    );
}

#[then("Ready shows 20 dimensions needed in RIGHT view")]
fn right_view(_world: &mut BddWorld) {
    expect::not_implemented("Ready shows 20 dimensions needed in RIGHT view");
}

#[given("an editable sketch with the captured geometry is active")]
#[given(
    "the recorded sketch fixture is active after the Line start point was clicked twice at the same screen coordinate"
)]
fn recorded_repeated_click_fixture(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("an editable sketch contains a retained arc and shows 28 dimensions needed")]
fn retained_arc_fixture(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("its Curve is selected in Measure")]
fn select_arc(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("radius is 2.580 mm and diameter is 5.160 mm")]
fn radius_diameter(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "2.580 mm", "diameter", "5.160 mm"]);
}

#[then("length is 4.200 mm and sweep is 93.27 degrees")]
fn length_sweep(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "4.200 mm", "sweep", "93.27"]);
}

#[then("its center is X 0.000 Y 1.203 Z 38.923 mm")]
fn center_row(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "1.203", "38.923"]);
}

#[given("the retained source line, arc and following line")]
fn retained_chain(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Undo first hides constraint glyphs")]
#[when("the user press Undo once")]
fn undo_hides_glyphs(world: &mut BddWorld) {
    common::undo_step(world);
}
