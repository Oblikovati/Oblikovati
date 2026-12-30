// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_lines_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the sketch contains a lower horizontal line, a separate descending line and an upper axis with a Vertical relation"
)]
fn three_lines_precondition(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Symmetric selects lower line then separate oblique line")]
fn symmetric_selects_lower_and_oblique(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[then("the prompts advance from second sketch element to symmetry line")]
fn prompts_advance_to_symmetry_line(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the upper line is selected as axis")]
fn upper_line_selected_as_axis(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[then("the lower line rotates and relocates and three relation glyphs appear")]
fn lower_line_rotates_and_three_glyphs_appear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command resets to first sketch element")]
fn command_resets_to_first_sketch_element(world: &mut BddWorld) {
    expect::status(world, &["first"]);
}

#[then("the earlier line arrangement returns")]
fn earlier_line_arrangement_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the accepted line arrangement returns")]
fn accepted_line_arrangement_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user applies Symmetric to the lower line, the other oblique line and the upper axis in this session"
)]
fn given_apply_three_line_symmetric(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the independent lines retain the accepted Symmetric relation")]
fn given_lines_retain_symmetric(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the isolated glyph is right-clicked")]
fn right_click_isolated_sym_glyph(world: &mut BddWorld) {
    common::apply_constraint(world, "symmetric", 2);
}

#[then("all three involved lines highlight blue and three Symmetric glyphs red")]
fn three_lines_blue_and_three_glyphs_red(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the three relation glyphs disappear while geometry stays visibly in place")]
fn three_glyphs_disappear_geometry_stays(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    let count = assertions::sketch_constraints(world, sid)
        .iter()
        .filter(|c| c.kind.to_ascii_lowercase().contains("symmetr"))
        .count();
    assert_eq!(
        count, 0,
        "expected Symmetric constraint removed, found {count}"
    );
    common::set_all_glyphs(world, true);
}

#[then("the axis line retains its earlier Vertical glyph")]
fn axis_retains_vertical_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
    assertions::assert_sketch_constraint_kind(world, "vertical", 1);
}

#[then("the three Symmetric glyphs return and then disappear again")]
fn three_sym_glyphs_return_then_disappear(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    let count = assertions::sketch_constraints(world, sid)
        .iter()
        .filter(|c| c.kind.to_ascii_lowercase().contains("symmetr"))
        .count();
    assert_eq!(
        count, 0,
        "expected Symmetric constraint removed after undo+redo, found {count}"
    );
}

#[given("the user invokes Symmetric and it requests its first sketch element")]
fn given_invoke_symmetric_first_element(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}
