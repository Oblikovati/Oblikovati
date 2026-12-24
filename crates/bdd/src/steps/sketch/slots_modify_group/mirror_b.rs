// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the independent source segment and separate vertical mirror edge are selected")]
fn given_segment_and_edge_selected(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("Apply is available but has not been clicked")]
fn given_apply_available_not_clicked(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the independent straight segment is selected as source")]
fn given_independent_segment_selected(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    regex = r"^the user mirrors the independent source segment across the rectangle edge and closes Mirror(?: in this session)?$"
)]
fn given_mirror_segment_and_close(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[given("the user have applied Mirror to the seed and closed the dialog")]
#[given("a segment reflected about the separate vertical edge")]
fn given_reflected_segment_present(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[when("the user select the ellipse and mirror line, then click Apply")]
fn when_select_ellipse_and_mirror_line_apply(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
}

#[then("the mirrored geometry is reflected about the selected line and source geometry remains")]
fn then_ellipse_reflected_and_source_remains(_world: &mut BddWorld) {
    expect::not_implemented(
        "the mirrored geometry is reflected about the selected line and source geometry remains",
    );
}

#[then("the ellipse result remains")]
fn then_ellipse_result_remains(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse result remains");
}

#[when("the user activate Mirror line and click a circle edge")]
fn when_activate_mirror_line_click_circle(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Apply remains disabled and no error appears")]
fn then_apply_disabled_no_error(_world: &mut BddWorld) {
    expect::not_implemented("Apply remains disabled and no error appears");
}

#[when("the user select the separate vertical rectangle edge")]
fn when_select_vertical_rectangle_edge(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
}

#[then("Mirror closes without creating a reflected segment")]
fn then_mirror_closes_no_reflected_segment(_world: &mut BddWorld) {
    expect::not_implemented("Mirror closes without creating a reflected segment");
}

#[when("the user reopen Mirror")]
fn when_reopen_mirror(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
}

#[then("source and reference selection are reset and Apply is unavailable")]
fn then_mirror_reset_and_apply_unavailable(_world: &mut BddWorld) {
    expect::not_implemented("source and reference selection are reset and Apply is unavailable");
}

#[then("the reflected outlines disappear while the source remains")]
fn then_reflected_disappears_source_remains(_world: &mut BddWorld) {
    expect::not_implemented("the reflected outlines disappear while the source remains");
}

#[then("the reflected outlines return")]
fn then_reflected_returns(_world: &mut BddWorld) {
    expect::not_implemented("the reflected outlines return");
}

#[then("a separate reflected segment is created and the source remains")]
fn then_separate_reflected_segment_created(_world: &mut BddWorld) {
    expect::not_implemented("a separate reflected segment is created and the source remains");
}

#[then("Mirror remains open with reset selections and Apply unavailable")]
fn then_mirror_remains_open_reset(_world: &mut BddWorld) {
    expect::not_implemented("Mirror remains open with reset selections and Apply unavailable");
}

#[then("the applied reflected segment remains")]
fn then_applied_reflected_segment_remains(_world: &mut BddWorld) {
    expect::not_implemented("the applied reflected segment remains");
}

#[when("the user measure the source and reflected midpoints")]
#[when("the user open Measure and select the reflected and source midpoints")]
fn when_measure_source_and_reflected_midpoints(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
}

#[then("their displayed global X and Y match and their separation is 82.656 mm for this fixture")]
fn then_midpoints_match_and_separation(_world: &mut BddWorld) {
    expect::not_implemented(
        "their displayed global X and Y match and their separation is 82.656 mm for this fixture",
    );
}

#[then("the reflected midpoint is X 0.000, Y 13.005, Z 15.355 mm")]
fn then_reflected_midpoint_coords(_world: &mut BddWorld) {
    expect::not_implemented("the reflected midpoint is X 0.000, Y 13.005, Z 15.355 mm");
}

#[then("the source midpoint is X 0.000, Y 13.005, Z -67.301 mm")]
fn then_source_midpoint_coords(_world: &mut BddWorld) {
    expect::not_implemented("the source midpoint is X 0.000, Y 13.005, Z -67.301 mm");
}

#[then("Measure reports minimum distance 82.656 mm")]
fn then_measure_reports_min_distance(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports minimum distance 82.656 mm");
}

#[when("the user choose that same segment as Mirror line")]
fn when_choose_same_segment_as_mirror_line(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
}

#[then("Apply is available and Self Symmetric remains disabled")]
#[then("Apply becomes enabled and Self Symmetric remains disabled")]
fn then_apply_enabled_self_sym_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    expect::widget_enabled(world, &["Self Symmetric"], false);
}

#[then("Mirror resets its selection without a visible error")]
fn then_mirror_resets_without_error(_world: &mut BddWorld) {
    expect::not_implemented("Mirror resets its selection without a visible error");
}

#[then("no distinct new outline is visible")]
fn then_no_distinct_new_outline(_world: &mut BddWorld) {
    expect::not_implemented("no distinct new outline is visible");
}

#[given("a diagonal line and a separate near-vertical line in the recorded fixture")]
fn given_two_source_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user open Mirror and click each source separately without modifier keys")]
fn when_open_mirror_click_each_source(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
}

#[when("choose a rounded rectangle vertical edge as Mirror line")]
fn when_choose_rounded_rect_mirror_line(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
}

#[then("two distinct blue reflected lines appear to the right of the reference")]
fn then_two_reflected_lines_appear(_world: &mut BddWorld) {
    expect::not_implemented(
        "two distinct blue reflected lines appear to the right of the reference",
    );
}

#[then("both original source lines remain")]
fn then_both_source_lines_remain(_world: &mut BddWorld) {
    expect::not_implemented("both original source lines remain");
}
