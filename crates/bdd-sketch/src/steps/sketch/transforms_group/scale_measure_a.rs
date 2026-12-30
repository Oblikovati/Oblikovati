// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (measure_steps part a) (#4306).

use super::{ops, rotate_state, rotate_tool, scale_tool};
use crate::steps::sketch::{dimensions_group::line_tool, measure_tool, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The scenario state has the rows of the first measurement under this name.
const MEASURED: &str = "scale_measured_rows";

#[given("the isolated 116.334 mm diagonal and horizontal reference are present")]
fn isolated_116_diagonal_and_horizontal(world: &mut BddWorld) {
    for line in [0, 1] {
        line_tool::is_long(world, line, 116.334);
    }
}

#[given("Scale opens with optimization on and precise input off")]
fn scale_opens_opt_on_precise_off(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
}

#[when("the diagonal and its lower-left endpoint are selected")]
fn select_diagonal_lower_left(world: &mut BddWorld) {
    scale_tool::pick_line_about_left_end(world, 0);
}

#[when("factor 2 is entered and applied")]
fn factor_2_entered_and_applied(world: &mut BddWorld) {
    scale_tool::enter(world, &["2"]);
    scale_tool::apply_exact(world, 2.0);
}

#[when("Done closes Scale")]
fn done_closes_scale(world: &mut BddWorld) {
    scale_tool::finish(world);
}

#[then("the longer diagonal remains")]
#[then("the longer diagonal returns")]
fn longer_diagonal_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    line_tool::is_long(world, 0, 232.668);
}

#[when("Measure selects the diagonal curve and the horizontal reference")]
fn measure_selects_diag_and_horiz(world: &mut BddWorld) {
    scale_tool::measure_two_lines(world);
}

#[then("their displayed lengths are 232.668 mm and 116.334 mm")]
fn measure_lengths_232_116(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 232.668 mm", "Length 116.334 mm"]);
}

#[then("their displayed angle is 45.00 degrees")]
fn measure_angle_45(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Angle", "45.00"]);
}

#[then("the angle is displayed as 45.00 degrees")]
fn measure_angle_45_2(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["45.00"]);
}

#[when("Measure closes and Undo is invoked")]
fn measure_closes_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}

#[then("the shorter diagonal returns")]
fn shorter_diagonal_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given("the diagonal is scaled by factor 2 about its lower-left endpoint")]
fn scale_diagonal_by_2_setup(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    scale_tool::pick_line_about_left_end(world, 0);
    scale_tool::enter(world, &["2"]);
    scale_tool::apply_exact(world, 2.0);
    scale_tool::finish(world);
}

#[given(
    "the diagonal and horizontal reference are measured and their minimum and maximum distances recorded"
)]
fn measure_and_record_min_max(world: &mut BddWorld) {
    scale_tool::measure_two_lines(world);
    let rows = measure_tool::rows(world).join("\n");
    world.sketch.kv.insert(MEASURED.into(), rows);
    measure_tool::close(world);
}

#[given("the part is saved")]
fn part_is_saved(world: &mut BddWorld) {
    ops::finish_and_save(world);
}

#[when("the part closes through Ctrl+F4 and reopens in the same session")]
fn close_ctrl_f4_and_reopen(world: &mut BddWorld) {
    ops::close_and_reopen(world, "Sketch1");
}

#[when("the saved sketch is edited and both curves are measured")]
fn edit_saved_sketch_and_measure(world: &mut BddWorld) {
    scale_tool::measure_two_lines(world);
}

#[then("the diagonal length is displayed as 232.668 mm")]
fn diagonal_displayed_232(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["232.668 mm"]);
}

#[then("the horizontal length is displayed as 116.334 mm")]
fn horizontal_displayed_116(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["116.334 mm"]);
}

#[then("the displayed minimum and maximum distances match before saving")]
fn min_max_match_before_saving(world: &mut BddWorld) {
    let before = world.sketch.kv.get(MEASURED).expect("the rows of Measure");
    let is_distance = |row: &&str| row.contains("inimum") || row.contains("aximum");
    let distances: Vec<&str> = before.lines().filter(is_distance).collect();
    assert!(
        distances.len() >= 2,
        "Measure: expected a minimum and a maximum distance in {before:?}"
    );
    measure_tool::reports(world, &distances);
}

#[given("the user opens Scale with optimization disabled and precise input off")]
fn open_scale_opt_off_precise_off(world: &mut BddWorld) {
    scale_tool::open(world, false, false);
}

#[when("the diagonal and horizontal line are selected")]
fn select_diag_and_horiz(world: &mut BddWorld) {
    rotate_tool::pick_lines(world, &[0, 1]);
}

#[when("their common scale base is selected at the diagonal endpoint")]
fn select_common_base_at_diag_endpoint(world: &mut BddWorld) {
    scale_tool::pick_left_end(world, 0);
}

#[then("a geometric constraint removal question appears")]
fn geom_removal_question_appears(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, true);
}

#[when("the user answers No")]
fn user_answers_no(world: &mut BddWorld) {
    rotate_tool::answer(world, "No");
}

#[when("keys 0 period and 5 enter factor 0.5")]
fn enter_0_dot_5(world: &mut BddWorld) {
    scale_tool::enter(world, &["0", ".", "5"]);
}

#[when("Apply and Done are clicked")]
fn apply_and_done_clicked(world: &mut BddWorld) {
    rotate_tool::apply(world);
    scale_tool::is_blank(world);
    scale_tool::finish(world);
}

#[then("both selected lines remain visibly shorter")]
fn both_lines_shorter(world: &mut BddWorld) {
    // The connections of the rectangle stay, thus the solver does not reach exactly one half.
    scale_tool::are_visibly_shorter(world);
}

#[then("connected rectangle geometry also changes")]
fn connected_rect_changed(world: &mut BddWorld) {
    let before = trace::start_lines(world);
    // The selected lines change also. An end of a line is a selection without a line, and then the
    // measured line is the one that the scenario already saw.
    let expected = rotate_state::sources(world).len().max(1);
    let changed = (0..before.len()).filter(|line| line_tool::ends(world, *line) != before[*line]);
    assert!(
        changed.count() > expected,
        "rectangle: expected another shape than {before:?}"
    );
}
