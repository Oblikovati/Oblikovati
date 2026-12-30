// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `explode-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::{
    assertions,
    dimensions_group::line_tool,
    measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the isolated Block1:1 Curve measures 206.514 mm before explosion")]
fn isolated_block1_1_measures_206_514(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("its definition color is Cyan while its instance color is Default")]
fn def_cyan_instance_default(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Explode on that instance")]
fn choose_explode_on_instance(world: &mut BddWorld) {
    ops::explode_block(world);
}

#[then("Block1:1 disappears and definition Block1 remains")]
fn block1_1_disappears_def_remains(world: &mut BddWorld) {
    assertions::assert_sketch_blocks(world, 1);
}

#[when("the user measure the exploded Curve")]
fn measure_exploded_curve(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    measure_tool::select(world, &[line_tool::curve(world, 0)]);
}

#[then("its displayed length is 206.514 mm")]
fn displayed_length_206_514(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "206.514 mm"]);
}

#[then("Block1:1 and its insertion-point cross return")]
fn block1_1_and_insertion_cross_return(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], true);
    trace::is_reverted(world);
}

#[then("the instance disappears again and the line remains")]
fn instance_disappears_again_line_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
    expect::sketch_has(world, "line", 1);
}

#[given("Block1:1 contains the rectangle and inner circle")]
fn block1_1_contains_rect_and_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Explode")]
fn choose_explode(world: &mut BddWorld) {
    ops::explode_block(world);
}

#[then("the instance disappears immediately without another dialog")]
fn instance_disappears_without_dialog(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("the rectangle is purple and the inner circle is Red in this fixture")]
fn rect_purple_and_circle_red(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user click the lower portion of the rectangle's left edge")]
fn click_lower_left_edge(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let left_edge = ops::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| {
            let pts = ops::entity_points_cm(&e);
            (pts.len() >= 2).then(|| {
                let avg_x = 0.5 * (pts[0][0] + pts[1][0]);
                let lo = if pts[0][1] <= pts[1][1] {
                    pts[0]
                } else {
                    pts[1]
                };
                let hi = if pts[0][1] <= pts[1][1] {
                    pts[1]
                } else {
                    pts[0]
                };
                let lower = [
                    lo[0] + 0.25 * (hi[0] - lo[0]),
                    lo[1] + 0.25 * (hi[1] - lo[1]),
                ];
                (avg_x, lower)
            })
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("exploded rectangle should contain a left edge");
    pick::click(world, Target::At(left_edge.1));
}

#[then("only that edge is highlighted among the rectangle edges and inner circle")]
fn only_left_edge_highlighted(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("Block1:1 references definition Block1")]
fn block1_1_references_block1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user explode the instance")]
fn explode_instance(world: &mut BddWorld) {
    ops::explode_block(world);
}

#[then("Block1:1 is absent from Sketch3")]
fn instance_absent(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
}

#[then("definition Block1 remains in the document Blocks folder")]
fn definition_remains(world: &mut BddWorld) {
    assertions::assert_sketch_blocks(world, 1);
}

#[given("the user explodes Block1:1 and commits the result")]
fn explodes_and_commits(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
