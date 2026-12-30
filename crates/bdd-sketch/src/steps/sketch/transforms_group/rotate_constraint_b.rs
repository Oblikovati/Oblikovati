// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Rotate that reverse the angle, measure the result, and try a dimension as the angle, in the live window (rotate-14 to rotate-16, rotate-19) (#4430).

use super::{ops, rotate_picks, rotate_state, rotate_tool};
use crate::{
    steps::{
        expect,
        sketch::{
            dimensions_group::{annotation, line_tool},
            measure_tool,
            pick::{self},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Yes is clicked and the keys produce displayed Angle 45")]
fn yes_and_angle_45(world: &mut BddWorld) {
    rotate_tool::answer(world, "Yes");
    rotate_tool::enter_angle(world, &["4", "5"]);
}

#[when("Home then minus are pressed")]
fn home_then_minus(world: &mut BddWorld) {
    let rising = rotate_picks::rising(world);
    rotate_tool::preview_is_at(world, -rising);
    rotate_tool::make_negative(world);
}

#[then("the preview reverses from descending-right to rising-right")]
fn preview_reverses_direction(world: &mut BddWorld) {
    let rising = rotate_picks::rising(world);
    rotate_tool::preview_is_at(world, rising);
    rotate_tool::preview_is_drawn(world, -rising, false);
}

#[when("Apply is clicked and the settled result is observed")]
fn apply_and_observe(world: &mut BddWorld) {
    rotate_tool::apply(world);
}

#[then("Angle clears and the rising diagonal replaces the upper horizontal source")]
fn angle_clears_rising_diagonal(world: &mut BddWorld) {
    rotate_tool::is_blank(world);
    let rising = rotate_picks::rising(world);
    rotate_state::is_turned(world, rising);
}

#[then("the lower horizontal reference remains")]
fn lower_horizontal_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    rotate_picks::pair(world);
}

#[given(
    "the user opens Rotate with optimization on and Copy off, selects the upper line and chooses its left endpoint as center"
)]
fn setup_rotate_upper_left_center(world: &mut BddWorld) {
    rotate_picks::start_with_upper_line(world);
    rotate_picks::about_left_end(world);
}

#[given(
    "the user accepts the constraint-removal question, enters 45, presses Home then minus, applies the rotation and finishes Rotate"
)]
fn setup_accept_45_reverse_apply_done(world: &mut BddWorld) {
    rotate_tool::answer(world, "Yes");
    rotate_tool::enter_angle(world, &["4", "5"]);
    rotate_tool::make_negative(world);
    rotate_tool::apply(world);
    let rising = rotate_picks::rising(world);
    rotate_state::is_turned(world, rising);
    rotate_tool::finish(world);
}

#[when("the diagonal and horizontal references are measured as Curves")]
#[when("the same two references are measured as Curves")]
fn measure_diagonal_and_horizontal(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let curves = rotate_picks::pair(world).map(|number| line_tool::curve(world, number));
    measure_tool::select(world, &curves);
}

#[then("each length is 116.334 mm and their included angle is 45.00 degrees")]
#[then("both lengths remain 116.334 mm and their included angle remains 45.00 degrees")]
fn check_measured_length_and_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 45.00 deg"]);
    measure_tool::reports_times(world, "Length 116.334 mm", 2);
}

#[then("minimum distance is 33.058 mm and maximum distance is 141.652 mm")]
#[then("minimum and maximum distances remain 33.058 mm and 141.652 mm")]
fn check_measured_min_max_distances(world: &mut BddWorld) {
    let rows = ["Minimum Distance 33.058 mm", "Maximum Distance 141.652 mm"];
    measure_tool::reports(world, &rows);
}

#[when("Measure is closed and Undo is pressed")]
fn measure_closed_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}

#[then("the upper source becomes horizontal again")]
fn upper_source_horizontal_again(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[then("the rising diagonal returns")]
fn rising_diagonal_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given("the user undoes and redoes the rotation in this session")]
fn undo_and_redo_in_session(world: &mut BddWorld) {
    ops::undo(world);
    rotate_state::is_at(world, 1);
    ops::redo(world);
    rotate_state::is_at(world, 0);
}

#[when("the sketch is finished and its part saved and closed")]
fn finish_save_close_part(world: &mut BddWorld) {
    ops::finish_and_save(world);
}

#[given(
    "the user opens Rotate, selects the diagonal and chooses its lower endpoint as the rotation center"
)]
fn open_rotate_select_diag_lower_center(world: &mut BddWorld) {
    rotate_tool::open(world);
    rotate_picks::only_diagonal(world);
    rotate_picks::about_lower_end(world);
}

#[given("the separate 120-degree annotation is visible")]
fn separate_120_annotation_visible(world: &mut BddWorld) {
    annotation::shown(world, &["120.00"]);
}

#[given("Angle displays 0.00 degrees")]
fn angle_displays_zero(world: &mut BddWorld) {
    rotate_tool::angle_is(world, 0.0);
}

#[when("Select Feature Dimension is chosen from the Angle menu")]
fn select_feature_dim_from_menu(world: &mut BddWorld) {
    rotate_tool::open_angle_menu(world);
    ops::click_ui(world, "Select Feature Dimension");
}

#[when("the sketch browser entry then the 120-degree annotation are clicked")]
fn click_sketch_browser_then_annotation(world: &mut BddWorld) {
    let row = world.click_widget_with_role("Sketch1", "tree item");
    row.expect("click Sketch1 in the browser");
    annotation::click(world, "120.00");
}

#[then("no parameter reference is inserted and Angle remains 0.00 degrees")]
fn no_param_ref_angle_zero(world: &mut BddWorld) {
    rotate_tool::angle_is(world, 0.0);
}

#[when("Escape closes Rotate and another Escape dismisses the candidate")]
fn escape_twice_closes_rotate(world: &mut BddWorld) {
    rotate_tool::escape(world);
    expect::dialog_absent(world, rotate_tool::PANEL);
    rotate_tool::escape(world);
}

#[then("the MCAD Software returns Ready without applying this trial")]
fn mcad_returns_ready_no_trial(world: &mut BddWorld) {
    rotate_tool::is_closed(world);
    expect::selected(world, 0);
    rotate_state::is_at(world, 0);
}
