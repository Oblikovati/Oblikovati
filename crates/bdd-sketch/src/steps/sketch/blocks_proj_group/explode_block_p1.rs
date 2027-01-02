// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `explode-block` (#4306): the window of the application does the
//! work, and the steps look at its result (#4430).

use super::placed_block::{self, ONE_CIRCLE, Place};
use crate::{
    steps::{
        expect,
        sketch::{
            assertions,
            dimensions_group::{line_tool, round_tool},
            measure_tool,
            pick::{self, Target},
            trace,
            view_colors::{self, CYAN, RED},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The insertion point of the measured line, above the horizontal axis.
const LINE_START: Place = [0.0, 5.0];
/// A place on that line, away from its ends and its middle.
pub(super) const ON_LINE: Place = [6.2, 5.0];
/// The format color of the exploded rectangle in the fixture.
const FORMAT_PURPLE: view_colors::Color = [128, 0, 128];

/// Look at the block at the origin, and choose Explode in the menu of its row.
pub(super) fn explode_first(world: &mut BddWorld) {
    pick::look_at_area(world, [6.0, 4.0], 30.0);
    trace::note_start(world);
    placed_block::choose_in_menu(world, "Block1:1", "Explode");
}

/// The curves of the exploded block have their own formats.
pub(super) fn members_have_their_colors(world: &mut BddWorld) {
    let [top, left, right, circle] = outline();
    placed_block::places_show(world, &[top, left, right], FORMAT_PURPLE);
    placed_block::places_show(world, &[circle], RED);
}

/// A place on three sides of the rectangle, then one on the inner circle.
pub(super) fn outline() -> [Place; 4] {
    let places = ONE_CIRCLE.outline([0.0, 0.0]);
    places.try_into().expect("three sides and one circle")
}

#[given("the isolated Block1:1 Curve measures 206.514 mm before explosion")]
fn isolated_block1_1_measures_206_514(world: &mut BddWorld) {
    placed_block::are_at(world, &[LINE_START]);
    measure_line(world);
    round_tool::leave(world);
}

fn measure_line(world: &mut BddWorld) {
    pick::look_at_area(world, [9.0, 4.0], 30.0);
    measure_tool::select(world, &[Target::At(ON_LINE)]);
    measure_tool::reports(world, &["Selection 1: Curve", "Length 206.514 mm"]);
}

#[given("its definition color is Cyan while its instance color is Default")]
fn def_cyan_instance_default(world: &mut BddWorld) {
    placed_block::has_colors(world, Some(CYAN), None);
}

#[when("the user choose Explode on that instance")]
#[when("the user choose Explode")]
#[when("the user explode the instance")]
fn choose_explode_on_instance(world: &mut BddWorld) {
    explode_first(world);
}

#[then("Block1:1 disappears and definition Block1 remains")]
fn block1_1_disappears_def_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
    placed_block::are_at(world, &[]);
    assertions::assert_sketch_blocks(world, 1);
}

#[when("the user measure the exploded Curve")]
fn measure_exploded_curve(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    measure_line(world);
}

#[then("its displayed length is 206.514 mm")]
fn displayed_length_206_514(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 206.514 mm"]);
}

#[then("Block1:1 and its insertion-point cross return")]
fn block1_1_and_insertion_cross_return(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], true);
    trace::is_reverted(world);
    pick::point_is_cross(world, LINE_START, true);
}

#[then("the instance disappears again and the line remains")]
fn instance_disappears_again_line_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
    let ends = line_tool::ends(world, 0);
    assert_eq!(
        ends[0], LINE_START,
        "line: expected its start, got {ends:?}"
    );
    placed_block::places_show(world, &[ON_LINE], CYAN);
}

#[given("Block1:1 contains the rectangle and inner circle")]
fn block1_1_contains_rect_and_circle(world: &mut BddWorld) {
    placed_block::are_at(world, &[[0.0, 0.0]]);
    pick::look_at_area(world, [6.0, 4.0], 30.0);
    placed_block::places_show(world, &outline(), CYAN);
}

#[then("the instance disappears immediately without another dialog")]
fn instance_disappears_without_dialog(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
    expect::dialog_open(world, false);
}

#[then("the rectangle is purple and the inner circle is Red in this fixture")]
fn rect_purple_and_circle_red(world: &mut BddWorld) {
    members_have_their_colors(world);
}

#[when("the user click the lower portion of the rectangle's left edge")]
fn click_lower_left_edge(world: &mut BddWorld) {
    let [_, left, _, _] = outline();
    pick::click(world, Target::At([left[0], left[1] / 2.0]));
}

#[then("only that edge is highlighted among the rectangle edges and inner circle")]
fn only_left_edge_highlighted(world: &mut BddWorld) {
    // An entity below the pointer has the color of the pointer, also when it is selected.
    pick::hover(world, Target::Empty);
    let [top, left, right, circle] = outline();
    placed_block::places_are_selected(world, &[left], true);
    placed_block::places_are_selected(world, &[top, right, circle], false);
    expect::selected(world, 1);
}

#[given("Block1:1 references definition Block1")]
fn block1_1_references_block1(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1", "Block1"], true);
}

#[then("Block1:1 is absent from Sketch3")]
fn instance_absent(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], false);
}

#[then("definition Block1 remains in the document Blocks folder")]
fn definition_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Blocks", "Block1"], true);
    assertions::assert_sketch_blocks(world, 1);
}

#[given("the user explodes Block1:1 and commits the result")]
fn explodes_and_commits(world: &mut BddWorld) {
    explode_first(world);
    members_have_their_colors(world);
}
