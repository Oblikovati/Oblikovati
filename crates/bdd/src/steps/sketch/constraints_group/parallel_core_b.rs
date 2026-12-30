// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_core_b) Cucumber steps (#4306).

use super::super::{
    dimensions_group::{angle_tool, annotation, line_tool},
    measure_tool, pick,
};
use super::{common, parallel_core_a::requests_first_line};
use crate::steps::expect;
use crate::steps::sketch::splines_ellipse_group::ellipse_pick::is_covered;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The choices of the application for the notice, in the order of the list.
const FREQUENCIES: [&str; 4] = [
    "Always show this message",
    "Show once per operation",
    "Suppress for this session",
    "Suppress permanently",
];

#[then("their inter-line angle is 0.00 degrees")]
fn verify_inter_line_angle_zero(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 0.00 deg"]);
}

#[then("both lengths remain 16.570 mm and 17.120 mm")]
fn verify_both_lengths_remain(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 16.570 mm", "Length 17.120 mm"]);
}

#[then("both lengths remain unchanged")]
fn verify_both_lengths_remain_2(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 16.570 mm", "Length 17.120 mm"]);
}

#[when("the user close Measure and undo Parallel once")]
fn close_measure_and_undo_parallel(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[when("the user reopen Measure and select the two curves")]
fn reopen_measure_and_select_two_curves(world: &mut BddWorld) {
    measure_tool::select(world, &angle_tool::both_lines(world));
}

#[then("Measure reports the original nonzero angle of 18.71 degrees")]
fn verify_original_nonzero_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 18.71 deg"]);
}

#[when("the user close Measure and redo Parallel once")]
fn close_measure_and_redo_parallel(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
}

#[then("Measure reports 0.00 degrees again")]
fn verify_angle_zero_again(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 0.00 deg"]);
}

#[when("the user invoke Parallel and select both related segments again")]
fn parallel_select_both_related_again(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Parallel");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
}

#[then("the Create Constraint dialog reports that the sketch constraint already exists")]
fn verify_already_exists_dialog(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Create Constraint", "Sketch constraint already exists"],
    );
}

#[when("the user expand Prompts")]
fn expand_prompts_in_constraint_dialog(world: &mut BddWorld) {
    common::click_ui(world, "Prompts >>");
}

#[then("four message-frequency options are visible")]
fn four_prompt_options_visible(world: &mut BddWorld) {
    expect::text_shown(world, &FREQUENCIES);
}

#[then("Always show this message is selected")]
fn always_show_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Always show this message"], true);
}

#[then(
    "the other options offer once per operation, suppress for this session and suppress permanently"
)]
fn other_prompt_options_offered(world: &mut BddWorld) {
    expect::text_shown(world, &FREQUENCIES[1..]);
}

#[when("the user leave that option unchanged and click Cancel")]
fn leave_prompt_unchanged_and_cancel(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
}

#[then("the dialog closes and Parallel requests its first line again")]
fn dialog_closes_and_parallel_first_prompt(world: &mut BddWorld) {
    requests_first_line(world);
}

#[then("the command exits and the existing geometry remains visible")]
fn command_exits_and_geometry_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[given("`fixtures/cad/collinear/fixed-lines.opd` is open with Sketch1 being edited")]
fn open_fixed_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/fixed-lines.opd");
}

#[given("both independent nonparallel lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
    annotation::note_shape(world);
    let [from, _] = line_tool::ends(world, 0);
    pick::note_background(world, from);
}

/// A place on the line `number` that the notice does not cover. It is not in the middle, because
/// the last click left the pointer and its cue there.
fn clear_place(world: &BddWorld, number: usize) -> [f64; 2] {
    let nodes = world.query_widgets().expect("query widgets");
    let notices = nodes.iter().filter(|node| node.role.contains("dialog"));
    let areas: Vec<_> = notices.filter_map(|node| node.bounds).collect();
    let [from, to] = line_tool::ends(world, number);
    let places = [0.2, 0.8, 0.1, 0.9]
        .map(|part| [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part));
    let mut free = places
        .into_iter()
        .filter(|at| !is_covered(&areas, pick::pixel_at(world, *at)));
    free.next()
        .unwrap_or_else(|| panic!("line {number}: the notices {areas:?} cover {places:?}"))
}

#[then("both selected lines are highlighted blue")]
fn both_selected_lines_highlighted_blue(world: &mut BddWorld) {
    for number in [0, 1] {
        let place = clear_place(world, number);
        pick::has_selection_tint(world, place);
    }
}

#[then("Parallel requests its first line or ellipse axis again")]
fn parallel_requests_first_line_or_ellipse_axis(world: &mut BddWorld) {
    requests_first_line(world);
}

#[then("Ready returns and the fixed lines remain unmoved")]
fn ready_and_fixed_lines_unmoved(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    annotation::shape_unmoved(world);
}
