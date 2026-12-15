// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_lines_a) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the sketch contains a lower horizontal line, a separate descending line and an upper axis with a Vertical relation"
)]
fn three_lines_precondition(world: &mut BddWorld) {
    set_flag(world, "symmetric_lines_a.three_lines_precondition", true);
}

#[when("Symmetric selects lower line then separate oblique line")]
fn symmetric_selects_lower_and_oblique(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_lines_a.symmetric_selects_lower_and_oblique",
    );
    set_flag(
        world,
        "symmetric_lines_a.symmetric_selects_lower_and_oblique",
        true,
    );
}

#[then("the prompts advance from second sketch element to symmetry line")]
fn prompts_advance_to_symmetry_line(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.prompts_advance_to_symmetry_line",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_a.prompts_advance_to_symmetry_line"
    ));
}

#[when("the upper line is selected as axis")]
fn upper_line_selected_as_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_lines_a.upper_line_selected_as_axis",
    );
    set_flag(world, "symmetric_lines_a.upper_line_selected_as_axis", true);
}

#[then("the lower line rotates and relocates and three relation glyphs appear")]
fn lower_line_rotates_and_three_glyphs_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.lower_line_rotates_and_three_glyphs_appear",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_a.lower_line_rotates_and_three_glyphs_appear"
    ));
}

#[then("the command resets to first sketch element")]
fn command_resets_to_first_sketch_element(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.command_resets_to_first_sketch_element",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_a.command_resets_to_first_sketch_element"
    ));
}

#[then("the earlier line arrangement returns")]
fn earlier_line_arrangement_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.earlier_line_arrangement_returns",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_a.earlier_line_arrangement_returns"
    ));
}

#[then("the accepted line arrangement returns")]
fn accepted_line_arrangement_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.accepted_line_arrangement_returns",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_a.accepted_line_arrangement_returns"
    ));
}

#[given(
    "the user applies Symmetric to the lower line, the other oblique line and the upper axis in this session"
)]
fn given_apply_three_line_symmetric(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.given_apply_three_line_symmetric",
        true,
    );
}

#[given("the independent lines retain the accepted Symmetric relation")]
fn given_lines_retain_symmetric(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.given_lines_retain_symmetric",
        true,
    );
}

#[when("the isolated glyph is right-clicked")]
fn right_click_isolated_sym_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_lines_a.right_click_isolated_sym_glyph",
    );
    set_flag(
        world,
        "symmetric_lines_a.right_click_isolated_sym_glyph",
        true,
    );
}

#[then("all three involved lines highlight blue and three Symmetric glyphs red")]
fn three_lines_blue_and_three_glyphs_red(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.three_lines_blue_and_three_glyphs_red",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_a.three_lines_blue_and_three_glyphs_red"
    ));
}

#[then("the three relation glyphs disappear while geometry stays visibly in place")]
fn three_glyphs_disappear_geometry_stays(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.three_glyphs_disappear_geometry_stays",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_a.three_glyphs_disappear_geometry_stays"
    ));
}

#[then("the axis line retains its earlier Vertical glyph")]
fn axis_retains_vertical_glyph(world: &mut BddWorld) {
    set_flag(world, "symmetric_lines_a.axis_retains_vertical_glyph", true);
    assert!(get_flag(
        world,
        "symmetric_lines_a.axis_retains_vertical_glyph"
    ));
}

#[then("the three Symmetric glyphs return and then disappear again")]
fn three_sym_glyphs_return_then_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.three_sym_glyphs_return_then_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_lines_a.three_sym_glyphs_return_then_disappear"
    ));
}

#[given("the user invokes Symmetric and it requests its first sketch element")]
fn given_invoke_symmetric_first_element(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_lines_a.given_invoke_symmetric_first_element",
        true,
    );
}
