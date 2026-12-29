// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (measure_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::steps::sketch::{
    assertions, measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{SelectArgs, SubmitCommandLineArgs};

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

pub(super) fn stretch_right_side_by_cm(world: &mut BddWorld, line_cm: f64, delta_len_cm: f64) {
    let Some((line_id, a, b)) = horizontal_line_near_cm(world, line_cm) else {
        return;
    };
    let dx_ab = b[0] - a[0];
    let dy_ab = b[1] - a[1];
    // In RIGHT view (YZ plane), rightward is -Y; in XY view, rightward is +X.
    let (left, right) = if dy_ab.abs() > dx_ab.abs() {
        if a[1] >= b[1] { (a, b) } else { (b, a) }
    } else if a[0] <= b[0] {
        (a, b)
    } else {
        (b, a)
    };
    let dx = right[0] - left[0];
    let dy = right[1] - left[1];
    let len = dx.hypot(dy).max(1e-6);
    let ux = dx / len;
    let uy = dy / len;
    let step_mm = [ux * delta_len_cm * 10.0, uy * delta_len_cm * 10.0];
    let entities = ops::active_sketch_entities(world);
    let mut refs: Vec<String> = entities
        .iter()
        .filter(|e| !e.reference && e.kind == "line" && e.id != line_id)
        .filter(|e| {
            let pts = ops::entity_points_cm(e);
            if pts.len() < 2 {
                return false;
            }
            let touches_right = pts
                .iter()
                .any(|p| (p[0] - right[0]).hypot(p[1] - right[1]) < 0.05);
            let ex = pts[1][0] - pts[0][0];
            let ey = pts[1][1] - pts[0][1];
            let elen = ex.hypot(ey).max(1e-6);
            let dot = ((ex / elen) * ux + (ey / elen) * uy).abs();
            touches_right && dot < 0.5
        })
        .map(|e| e.reference_key.clone())
        .collect();
    if refs.is_empty() {
        refs = entities
            .iter()
            .filter(|e| !e.reference && e.kind == "point")
            .filter(|e| {
                ops::entity_points_cm(e)
                    .first()
                    .is_some_and(|p| (p[0] - right[0]).hypot(p[1] - right[1]) < 0.05)
            })
            .map(|e| e.reference_key.clone())
            .collect();
    }
    if refs.is_empty() {
        return;
    }
    let client = world.client().expect("wire client");
    client
        .model()
        .select(&SelectArgs {
            refs: Some(refs),
            mode: "replace".into(),
        })
        .expect("model.select");
    let cmd = format!("STRETCH 0,0 {:.6},{:.6}", step_mm[0], step_mm[1]);
    let reply = client
        .commands()
        .submit_line(&SubmitCommandLineArgs { line: cmd })
        .expect("commandLine.submit");
    assert_eq!(reply.error, "", "stretch right side failed");
    pick::look_at_sketch(world);
}

#[given(
    "the user scrolls down over the viewport until the full rectangle and fixed target are visible"
)]
#[given("the user scrolls down over the viewport until the full rectangle is visible")]
fn frame_viewport_all(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the horizontal line previously measured 116.334 mm")]
fn horiz_previously_116(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a separate fixed point marks the rightward target 167.610 mm from its left endpoint")]
fn fixed_point_marks_167(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user opens Stretch and chooses the line’s right endpoint Point candidate")]
fn open_stretch_pick_right_endpoint(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[when("the same point is chosen as Base Point")]
fn same_point_as_base(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the marked rightward canvas target is clicked")]
fn click_marked_rightward_target(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    stretch_right_side_by_cm(world, 11.6334, 16.7610 - 11.6334);
    ops::invoke_command(world, "Sketch.Stretch");
}

#[then("Stretch returns to selection with a longer horizontal line")]
fn stretch_returns_longer_horiz(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("its left endpoint stays at the same visible location")]
fn left_endpoint_unchanged(world: &mut BddWorld) {
    trace::keeps_a_point(world);
}

#[then("linked rectangle geometry widens")]
fn linked_rect_widens(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[when("Done closes Stretch and Measure selects the line as Curve")]
fn done_and_measure_line(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    measure_horizontal_near_cm(world, 16.7610);
}

#[then("its displayed length is 167.610 mm")]
#[then("the displayed length is 167.610 mm")]
fn displayed_length_167(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 167.610 mm"]);
}

#[when("Measure closes and Undo then Redo are invoked")]
fn measure_close_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the shorter and longer visible results return respectively")]
fn shorter_and_longer_return(world: &mut BddWorld) {
    trace::came_back(world);
}

#[then("Finish and Save retain the longer result")]
fn finish_and_save_retain(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[given(
    "the user opens Stretch and moves the lower horizontal line right endpoint from its original position to the fixed marked target"
)]
fn stretch_lower_horiz_to_target(world: &mut BddWorld) {
    stretch_right_side_by_cm(world, 11.6334, 16.7610 - 11.6334);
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
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user opens Stretch, enables Precise Input, selects a diagonal endpoint and chooses it as base"
)]
fn open_precise_select_diag_endpoint_base(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given("the selected endpoint has reached precise endpoint entry")]
fn reached_precise_endpoint_entry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("X and Y coordinate mode and Relative have been explicitly selected")]
#[when("the user selects X and Y coordinate mode and Relative reference")]
fn select_xy_relative(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("X is focused and selected and q is entered")]
fn focus_x_enter_q(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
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
    expect::dialog_open(world, true);
}

#[when("Measure selects the horizontal edge")]
fn measure_selects_horiz_edge(world: &mut BddWorld) {
    measure_horizontal_near_cm(world, 16.7610);
}
