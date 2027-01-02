// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (expression_steps part a) (#4306).

use super::{
    ops, rotate_picks, rotate_state, rotate_tool, shift_precise, shift_tool, stretch_shape,
    stretch_tool,
};
use crate::steps::sketch::{
    assertions,
    dimensions_group::{annotation, round_tool},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the temporary pair has d150 spacing 98.7655386 mm")]
fn pair_d150_98(world: &mut BddWorld) {
    annotation::shown(world, &["98.766"]);
}

#[when("d150 is edited character by character to 2*50")]
fn edit_d150_to_2_times_50(world: &mut BddWorld) {
    round_tool::reopen(world, "98.766");
    ops::press_ctrl(world, 'a');
    shift_precise::press_keys(world, "2*50");
}

#[when("Return accepts the expression")]
fn return_accepts_expr(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
    round_tool::editor_closed(world);
}

#[then("the displayed spacing is 100")]
fn displayed_spacing_100(world: &mut BddWorld) {
    annotation::shown(world, &["100"]);
}

#[when("the dimension editor is reopened")]
#[when("d150 is reopened")]
fn dim_editor_reopened(world: &mut BddWorld) {
    let text = stretch_shape::text_of(world, "d150");
    round_tool::reopen(world, &text);
}

#[then("it displays 2 mm * 50 ul")]
fn displays_2mm_50ul(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d150", "2 mm * 50 ul");
}

#[given("the isolated pair spacing has the verified expression 2 mm * 50 ul")]
fn pair_has_2mm_50ul(world: &mut BddWorld) {
    annotation::shown(world, &["100"]);
    let index = ops::ensure_active_sketch(world);
    let rows = assertions::sketch_dimensions(world, index);
    let row = rows.iter().find(|row| row.name == "d150");
    assert_eq!(row.expect("d150").expression, "2 mm * 50 ul");
}

#[given("a fixed point marks the model-space target 31.034 mm above the upper line")]
#[given("a fixed point marks the model-space target 31.032 mm above the upper line")]
fn fixed_point_above_upper(world: &mut BddWorld) {
    let from = rotate_picks::upper_left_end(world);
    stretch_shape::target_is_above(world, from, 3.103);
}

#[given(
    "the user scrolls down over the viewport until that target is approximately 30 screen pixels above the upper line’s left endpoint"
)]
fn frame_target_above_upper(world: &mut BddWorld) {
    stretch_shape::frame_target(world, 3.1034);
}

#[when("Stretch is opened with Precise Input off")]
fn open_stretch_precise_off(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
}

#[when("If No Equation is selected before the upper line is selected")]
fn if_no_eq_then_select_upper(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "If No Equation");
    rotate_picks::only_upper_line(world);
}

#[when("its left endpoint is chosen as base")]
fn left_endpoint_as_base(world: &mut BddWorld) {
    stretch_tool::pick_start_of_upper_line(world);
}

#[when("the marked target is clicked")]
fn marked_target_clicked(world: &mut BddWorld) {
    stretch_tool::pick_marked_target(world);
}

#[then("only the upper line moves and the lower line remains at its row")]
fn only_upper_moves_lower_stays(world: &mut BddWorld) {
    shift_tool::is_moved(world);
    stretch_tool::went_up(world);
}

#[then("the spacing displays 131.034")]
fn spacing_displays_131(world: &mut BddWorld) {
    annotation::shown(world, &["131.034"]);
}

#[when("Done closes Stretch and d150 is opened")]
fn done_and_open_d150(world: &mut BddWorld) {
    stretch_tool::finish(world);
    round_tool::reopen(world, "131.034");
}

#[then("the editor displays the numeric value 131.034 mm")]
fn editor_displays_131(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d150", "131.034 mm");
}

#[when("Escape closes the editor and Ctrl+Z is pressed")]
fn escape_and_ctrl_z(world: &mut BddWorld) {
    round_tool::leave(world);
    ops::undo(world);
}

#[then("the displayed spacing returns to 100 and the original pair rows return")]
fn spacing_100_original_rows(world: &mut BddWorld) {
    annotation::shown(world, &["100"]);
    rotate_state::is_at(world, 1);
}

#[given("d150 has its restored constant arithmetic expression")]
fn d150_has_constant_expr(world: &mut BddWorld) {
    annotation::shown(world, &["100"]);
}

#[when("its selected expression is replaced by clicking the visible 80 dimension")]
fn replace_expr_with_d129(world: &mut BddWorld) {
    round_tool::reopen(world, "100");
    ops::press_ctrl(world, 'a');
    annotation::click(world, "80");
}

#[then("the editor inserts d129")]
fn editor_inserts_d129(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d150", "d129");
}

#[when("Return accepts it and d150 is reopened")]
fn return_and_reopen_d150(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
    round_tool::editor_closed(world);
    round_tool::reopen(world, "fx:80");
}

#[then("the spacing displays fx:80 and the editor retains d129")]
fn spacing_fx80_retains_d129(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
    round_tool::editor_holds(world, "d150", "d129");
}

#[given("the isolated pair spacing references d129 and displays fx:80")]
#[given("the dependency fixture is at its baseline rows with fx:80 spacing")]
fn pair_references_d129_fx80(world: &mut BddWorld) {
    annotation::shown(world, &["fx:80"]);
}

#[given("Stretch has Precise Input off and If No Equation selected")]
fn stretch_no_precise_if_no_eq(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "If No Equation");
}

#[when("only the upper line is selected")]
fn only_upper_line_selected(world: &mut BddWorld) {
    rotate_picks::only_upper_line(world);
}

#[when("its left endpoint is the base and the target is 30 screen pixels upward")]
fn left_base_and_30px_up(world: &mut BddWorld) {
    stretch_tool::pick_start_of_upper_line(world);
    stretch_tool::pick_end_pixels(world, [0.0, 30.0]);
}
