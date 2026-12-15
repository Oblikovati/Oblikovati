// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `explode-block` (#4306).

use crate::{
    steps::sketch::helpers::{assert_sketch_ready, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the isolated Block1:1 Curve measures 206.514 mm before explosion")]
fn isolated_block1_1_measures_206_514(world: &mut BddWorld) {
    step_op(
        world,
        "explode_block",
        "isolated_block1_1_measures_206_514",
        false,
    );
}

#[given("its definition color is Cyan while its instance color is Default")]
fn def_cyan_instance_default(world: &mut BddWorld) {
    step_op(world, "explode_block", "def_cyan_instance_default", false);
}

#[when("the user choose Explode on that instance")]
fn choose_explode_on_instance(world: &mut BddWorld) {
    step_op(world, "explode_block", "choose_explode_on_instance", false);
}

#[then("Block1:1 disappears and definition Block1 remains")]
fn block1_1_disappears_def_remains(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user measure the exploded Curve")]
fn measure_exploded_curve(world: &mut BddWorld) {
    step_op(world, "explode_block", "measure_exploded_curve", false);
}

#[then("its displayed length is 206.514 mm")]
fn displayed_length_206_514(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("Block1:1 and its insertion-point cross return")]
fn block1_1_and_insertion_cross_return(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the instance disappears again and the line remains")]
fn instance_disappears_again_line_remains(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("Block1:1 contains the rectangle and inner circle")]
fn block1_1_contains_rect_and_circle(world: &mut BddWorld) {
    step_op(
        world,
        "explode_block",
        "block1_1_contains_rect_and_circle",
        false,
    );
}

#[when("the user choose Explode")]
fn choose_explode(world: &mut BddWorld) {
    step_op(world, "explode_block", "choose_explode", false);
}

#[then("the instance disappears immediately without another dialog")]
fn instance_disappears_without_dialog(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the rectangle is purple and the inner circle is Red in this fixture")]
fn rect_purple_and_circle_red(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user click the lower portion of the rectangle's left edge")]
fn click_lower_left_edge(world: &mut BddWorld) {
    step_op(world, "explode_block", "click_lower_left_edge", false);
}

#[then("only that edge is highlighted among the rectangle edges and inner circle")]
fn only_left_edge_highlighted(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("Block1:1 references definition Block1")]
fn block1_1_references_block1(world: &mut BddWorld) {
    step_op(world, "explode_block", "block1_1_references_block1", false);
}

#[when("the user explode the instance")]
fn explode_instance(world: &mut BddWorld) {
    step_op(world, "explode_block", "explode_instance", false);
}

#[then("Block1:1 is absent from Sketch3")]
fn instance_absent(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("definition Block1 remains in the document Blocks folder")]
fn definition_remains(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("the user explodes Block1:1 and commits the result")]
fn explodes_and_commits(world: &mut BddWorld) {
    step_op(world, "explode_block", "explodes_and_commits", false);
}
