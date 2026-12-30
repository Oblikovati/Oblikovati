// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_b) Cucumber steps (#4306).

use super::{common, mirror_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{measure_tool, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// From the center of the oblique ellipse of the fixture to a place on its boundary, away from
/// the ends of its axes, in centimeters. The contract gives only the center.
const ON_ELLIPSE: [f64; 2] = [-0.5952, -0.0634];

#[given("the independent source segment and separate vertical mirror edge are selected")]
fn given_segment_and_edge_selected(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], true);
    mirror_tool::picks_are(world, 2);
}

#[given("Apply is available but has not been clicked")]
fn given_apply_available_not_clicked(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    trace::is_unchanged(world);
}

#[given("the independent straight segment is selected as source")]
fn given_independent_segment_selected(world: &mut BddWorld) {
    mirror_tool::picks_are(world, 1);
}

#[given(
    regex = r"^the user mirrors the independent source segment across the rectangle edge and closes Mirror(?: in this session)?$"
)]
fn given_mirror_segment_and_close(world: &mut BddWorld) {
    mirror_tool::reflect_source(world);
}

#[given("the user have applied Mirror to the seed and closed the dialog")]
#[given("a segment reflected about the separate vertical edge")]
fn given_reflected_segment_present(world: &mut BddWorld) {
    trace::has_new(world, "line", 1);
    expect::panel_open(world, &["Mirror"], false);
}

#[when("the user select the ellipse and mirror line, then click Apply")]
fn when_select_ellipse_and_mirror_line_apply(world: &mut BddWorld) {
    let [x, y] = common::entity_points_cm(
        common::active_sketch_entities(world)
            .iter()
            .find(|row| row.kind == "ellipse")
            .expect("the ellipse of the fixture"),
    )[0];
    let boundary = Target::At([x + ON_ELLIPSE[0], y + ON_ELLIPSE[1]]);
    let edge = mirror_tool::edge(world);
    mirror_tool::select(world, &[boundary, edge]);
    common::click_ui(world, "Apply");
}

#[then("the mirrored geometry is reflected about the selected line and source geometry remains")]
fn then_ellipse_reflected_and_source_remains(world: &mut BddWorld) {
    trace::has_new(world, "ellipse", 1);
}

#[then("the ellipse result remains")]
fn then_ellipse_result_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], false);
    trace::has_new(world, "ellipse", 1);
}

#[when("the user activate Mirror line and click a circle edge")]
fn when_activate_mirror_line_click_circle(world: &mut BddWorld) {
    pick::click(world, Target::CirclePerimeter);
}

#[then("Apply remains disabled and no error appears")]
fn then_apply_disabled_no_error(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    expect::no_dialog_except(world, &["Mirror"]);
}

#[when("the user select the separate vertical rectangle edge")]
fn when_select_vertical_rectangle_edge(world: &mut BddWorld) {
    let edge = mirror_tool::edge(world);
    pick::click(world, edge);
}

#[then("Mirror closes without creating a reflected segment")]
fn then_mirror_closes_no_reflected_segment(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], false);
    trace::is_unchanged(world);
}

#[when("the user reopen Mirror")]
fn when_reopen_mirror(world: &mut BddWorld) {
    mirror_tool::open(world);
}

#[then("source and reference selection are reset and Apply is unavailable")]
fn then_mirror_reset_and_apply_unavailable(world: &mut BddWorld) {
    mirror_tool::is_reset(world);
}

#[then("the reflected outlines disappear while the source remains")]
fn then_reflected_disappears_source_remains(world: &mut BddWorld) {
    trace::went_away(world);
    expect::sketch_has(world, "line", 1);
}

#[then("the reflected outlines return")]
fn then_reflected_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[then("a separate reflected segment is created and the source remains")]
fn then_separate_reflected_segment_created(world: &mut BddWorld) {
    trace::has_new(world, "line", 1);
}

#[then("Mirror remains open with reset selections and Apply unavailable")]
fn then_mirror_remains_open_reset(world: &mut BddWorld) {
    mirror_tool::is_reset(world);
}

#[then("the applied reflected segment remains")]
fn then_applied_reflected_segment_remains(world: &mut BddWorld) {
    trace::has_new(world, "line", 1);
}

#[when("the user measure the source and reflected midpoints")]
#[when("the user open Measure and select the reflected and source midpoints")]
fn when_measure_source_and_reflected_midpoints(world: &mut BddWorld) {
    mirror_tool::measure_middles(world);
}

#[then("their displayed global X and Y match and their separation is 82.656 mm for this fixture")]
fn then_midpoints_match_and_separation(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["82.656 mm"]);
    line_tool::deltas(world, &[("X", "0.000"), ("Y", "0.000")]);
}

#[then("the reflected midpoint is X 0.000, Y 13.005, Z 15.355 mm")]
fn then_reflected_midpoint_coords(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, 13.005, 15.355"]);
}

#[then("the source midpoint is X 0.000, Y 13.005, Z -67.301 mm")]
fn then_source_midpoint_coords(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, 13.005, -67.301"]);
}

#[then("Measure reports minimum distance 82.656 mm")]
fn then_measure_reports_min_distance(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Minimum Distance 82.656 mm"]);
}

#[when("the user choose that same segment as Mirror line")]
fn when_choose_same_segment_as_mirror_line(world: &mut BddWorld) {
    let source = mirror_tool::source(world);
    pick::click(world, source);
}

#[then("Apply is available and Self Symmetric remains disabled")]
#[then("Apply becomes enabled and Self Symmetric remains disabled")]
fn then_apply_enabled_self_sym_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    expect::widget_enabled(world, &["Self Symmetric"], false);
}

#[then("Mirror resets its selection without a visible error")]
fn then_mirror_resets_without_error(world: &mut BddWorld) {
    mirror_tool::picks_are(world, 0);
    expect::no_dialog_except(world, &["Mirror"]);
}

#[then("no distinct new outline is visible")]
fn then_no_distinct_new_outline(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("a diagonal line and a separate near-vertical line in the recorded fixture")]
fn given_two_source_lines(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 6);
}

#[when("the user open Mirror and click each source separately without modifier keys")]
fn when_open_mirror_click_each_source(world: &mut BddWorld) {
    let sources = [4, 5].map(|number| line_tool::curve(world, number));
    mirror_tool::select(world, &sources);
}

#[when("choose a rounded rectangle vertical edge as Mirror line")]
fn when_choose_rounded_rect_mirror_line(world: &mut BddWorld) {
    // The right edge of the rounded rectangle is at the right of the two sources.
    let edge = line_tool::curve(world, 2);
    pick::click(world, edge);
}

#[then("two distinct blue reflected lines appear to the right of the reference")]
fn then_two_reflected_lines_appear(world: &mut BddWorld) {
    trace::has_new(world, "line", 2);
    let ends = [6, 7].map(|number| line_tool::ends(world, number));
    assert!(
        ends.iter().flatten().all(|end| end[0] > 1.2),
        "lines: expected them at the right of the edge at 1.2 cm, got {ends:?} (cm)"
    );
}

#[then("both original source lines remain")]
fn then_both_source_lines_remain(world: &mut BddWorld) {
    trace::has_new(world, "line", 2);
    expect::sketch_has(world, "line", 8);
}
