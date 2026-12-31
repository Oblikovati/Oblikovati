// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (measure_steps part a) (#4306).

use super::{
    ops, rotate_picks, rotate_state, shift_precise, shift_tool, stretch_shape,
    stretch_tool::{self, STRETCH},
};
use crate::steps::{
    expect,
    sketch::{measure_tool, pick, pick::Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

pub(super) fn horizontal_line_near_cm(
    world: &BddWorld,
    target_cm: f64,
) -> Option<(u64, [f64; 2], [f64; 2])> {
    ops::active_sketch_entities(world)
        .into_iter()
        .filter(|e| !e.reference && e.kind == "line")
        .filter_map(|e| {
            let pts = ops::entity_points_cm(&e);
            if pts.len() < 2 {
                return None;
            }
            let (a, b) = (pts[0], pts[1]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            Some(((len - target_cm).abs(), (e.id, a, b)))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, seg)| seg)
}

pub(super) fn measure_horizontal_near_cm(world: &mut BddWorld, target_cm: f64) {
    pick::look_at_sketch(world);
    let target = horizontal_line_near_cm(world, target_cm)
        .map(|(_, a, b)| {
            // Pick at 35% along the segment so Measure selects the curve rather than its midpoint.
            Target::At([a[0] * 0.65 + b[0] * 0.35, a[1] * 0.65 + b[1] * 0.35])
        })
        .unwrap_or(Target::Line);
    measure_tool::select(world, &[target]);
}

#[given(
    "the user scrolls down over the viewport until the full rectangle and fixed target are visible"
)]
#[given("the user scrolls down over the viewport until the full rectangle is visible")]
fn frame_viewport_all(world: &mut BddWorld) {
    pick::look_at_sketch(world);
}

#[given("the horizontal line previously measured 116.334 mm")]
fn horiz_previously_116(world: &mut BddWorld) {
    stretch_shape::lower_edge_has_length(world, 11.6334);
}

#[given("a separate fixed point marks the rightward target 167.610 mm from its left endpoint")]
fn fixed_point_marks_167(world: &mut BddWorld) {
    stretch_shape::target_is_right_of_edge(world, 16.7610);
}

#[when("the user opens Stretch and chooses the line’s right endpoint Point candidate")]
fn open_stretch_pick_right_endpoint(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    let corner = stretch_shape::lower_right_corner(world);
    stretch_tool::pick_only_end(world, corner);
}

#[when("the same point is chosen as Base Point")]
fn same_point_as_base(world: &mut BddWorld) {
    let corner = rotate_state::picks(world).center;
    stretch_tool::pick_base(world, corner);
    stretch_tool::lines_follow_end_point(world);
}

#[when("the marked rightward canvas target is clicked")]
fn click_marked_rightward_target(world: &mut BddWorld) {
    stretch_tool::pick_marked_target(world);
}

#[then("Stretch returns to selection with a longer horizontal line")]
fn stretch_returns_longer_horiz(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    stretch_tool::moved_with_joints(world);
    stretch_shape::lower_edge_has_length(world, 16.7610);
}

#[then("its left endpoint stays at the same visible location")]
fn left_endpoint_unchanged(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("linked rectangle geometry widens")]
fn linked_rect_widens(world: &mut BddWorld) {
    stretch_shape::rectangle_is_wider(world);
}

#[when("Done closes Stretch and Measure selects the line as Curve")]
fn done_and_measure_line(world: &mut BddWorld) {
    stretch_tool::finish(world);
    measure_horizontal_near_cm(world, 16.7610);
}

#[then("its displayed length is 167.610 mm")]
#[then("the displayed length is 167.610 mm")]
fn displayed_length_167(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 167.610 mm"]);
}

#[when("Measure closes and Undo then Redo are invoked")]
fn measure_close_undo_redo(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
    rotate_state::is_at(world, 1);
    ops::redo(world);
}

#[then("the shorter and longer visible results return respectively")]
fn shorter_and_longer_return(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("Finish and Save retain the longer result")]
fn finish_and_save_retain(world: &mut BddWorld) {
    ops::finish_and_save(world);
    ops::close_and_reopen(world, "Sketch1");
    stretch_shape::lower_edge_has_length(world, 16.7610);
}

#[given(
    "the user opens Stretch and moves the lower horizontal line right endpoint from its original position to the fixed marked target"
)]
fn stretch_lower_horiz_to_target(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    stretch_tool::pick_lower_right_corner(world);
    stretch_tool::pick_marked_target(world);
    stretch_tool::moved_with_joints(world);
    stretch_tool::finish(world);
}

#[given("the user finishes the sketch and saves the disposable part")]
fn finish_and_save_disposable(world: &mut BddWorld) {
    ops::finish_and_save(world);
}

#[when("Ctrl+F4 closes the part")]
fn close_active_part(world: &mut BddWorld) {
    ops::close_and_reopen(world, "Sketch1");
}

#[when("Ctrl+O and Open reload the saved part in the same session")]
fn reopen_saved_part(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the saved sketch is edited and Measure selects the horizontal curve")]
fn edit_saved_and_measure(world: &mut BddWorld) {
    measure_horizontal_near_cm(world, 16.7610);
}

#[then("the longer line and widened rectangle remain visible")]
fn longer_and_widened_visible(world: &mut BddWorld) {
    rotate_state::a_line_grew(world);
}

#[given(
    "the user opens Stretch, enables Precise Input, selects a diagonal endpoint and chooses it as base"
)]
fn open_precise_select_diag_endpoint_base(world: &mut BddWorld) {
    stretch_tool::open(world, true, true);
    let [_, upper] = rotate_picks::diagonal_ends(world);
    stretch_tool::pick_only_end(world, upper);
    stretch_tool::pick_base(world, upper);
}

#[given("the selected endpoint has reached precise endpoint entry")]
fn reached_precise_endpoint_entry(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
}

#[given("X and Y coordinate mode and Relative have been explicitly selected")]
#[when("the user selects X and Y coordinate mode and Relative reference")]
fn select_xy_relative(world: &mut BddWorld) {
    shift_precise::choose_mode(world, shift_precise::XY);
    shift_precise::set_reference(world, "Relative");
}

#[when("X is focused and selected and q is entered")]
fn focus_x_enter_q(world: &mut BddWorld) {
    shift_precise::replace(world, "X", "q");
}

#[then("X is displayed red")]
fn x_displayed_red(world: &mut BddWorld) {
    expect::red_text(world, "X");
}

#[then("Stretch stays at endpoint entry with red q and the toolbar open")]
fn stays_at_endpoint_with_red_q(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, "Stretch");
    expect::field_value(world, "X", "q");
    expect::red_text(world, "X");
    expect::panel_open(world, &["Precise Input"], true);
}

#[then("no acceptance transition or error dialog appears")]
fn no_acceptance_or_error(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    expect::no_dialog_except(world, &[STRETCH, "Precise Input"]);
}

#[when("Measure selects the horizontal edge")]
fn measure_selects_horiz_edge(world: &mut BddWorld) {
    measure_horizontal_near_cm(world, 16.7610);
}
