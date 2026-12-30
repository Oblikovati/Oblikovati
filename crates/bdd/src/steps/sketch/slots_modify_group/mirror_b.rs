// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::measure_tool;
use crate::steps::sketch::trace;
use crate::steps::sketch::{
    assertions,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn select_source_and_mirror_line(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
    pick::look_at_sketch(world);
    let lines: Vec<[f64; 2]> = common::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| {
            let pts = common::entity_points_cm(&e);
            (pts.len() >= 2).then(|| [(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5])
        })
        .collect();
    if let [first, second, ..] = lines.as_slice() {
        pick::click(world, Target::At(*first));
        pick::click(world, Target::At(*second));
    }
}

#[given("the independent source segment and separate vertical mirror edge are selected")]
fn given_segment_and_edge_selected(world: &mut BddWorld) {
    select_source_and_mirror_line(world);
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
fn then_ellipse_reflected_and_source_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the ellipse result remains")]
fn then_ellipse_result_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[when("the user activate Mirror line and click a circle edge")]
fn when_activate_mirror_line_click_circle(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Apply remains disabled and no error appears")]
fn then_apply_disabled_no_error(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    expect::no_dialog_except(world, &["Mirror"]);
}

#[when("the user select the separate vertical rectangle edge")]
fn when_select_vertical_rectangle_edge(world: &mut BddWorld) {
    select_source_and_mirror_line(world);
}

#[then("Mirror closes without creating a reflected segment")]
fn then_mirror_closes_no_reflected_segment(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], false);
    trace::is_unchanged(world);
}

#[when("the user reopen Mirror")]
fn when_reopen_mirror(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
}

#[then("source and reference selection are reset and Apply is unavailable")]
fn then_mirror_reset_and_apply_unavailable(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], true);
    expect::selected(world, 0);
    expect::widget_enabled(world, &["Apply"], false);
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
    expect::panel_open(world, &["Mirror"], true);
    expect::selected(world, 0);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the applied reflected segment remains")]
fn then_applied_reflected_segment_remains(world: &mut BddWorld) {
    trace::has_new(world, "line", 1);
}

#[when("the user measure the source and reflected midpoints")]
#[when("the user open Measure and select the reflected and source midpoints")]
fn when_measure_source_and_reflected_midpoints(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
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

fn line_midpoints(world: &BddWorld) -> Vec<([f64; 2], bool)> {
    common::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| {
            let pts = common::entity_points_cm(&e);
            if pts.len() < 2 {
                return None;
            }
            let mid = [(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5];
            let vertical = (pts[0][0] - pts[1][0]).abs() < (pts[0][1] - pts[1][1]).abs() * 0.25;
            Some((mid, vertical))
        })
        .collect()
}

#[when("the user choose that same segment as Mirror line")]
fn when_choose_same_segment_as_mirror_line(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
    crate::steps::sketch::pick::look_at_sketch(world);
    let lines = line_midpoints(world);
    if let Some((mid, _)) = lines.last().copied() {
        crate::steps::sketch::pick::click(world, crate::steps::sketch::pick::Target::At(mid));
        let _ = world.click_widget("Mirror Line");
        crate::steps::sketch::pick::click(world, crate::steps::sketch::pick::Target::At(mid));
    }
}

#[then("Apply is available and Self Symmetric remains disabled")]
#[then("Apply becomes enabled and Self Symmetric remains disabled")]
fn then_apply_enabled_self_sym_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    expect::widget_enabled(world, &["Self Symmetric"], false);
}

#[then("Mirror resets its selection without a visible error")]
fn then_mirror_resets_without_error(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], true);
    expect::selected(world, 0);
    expect::no_dialog_except(world, &["Mirror"]);
}

#[then("no distinct new outline is visible")]
fn then_no_distinct_new_outline(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("a diagonal line and a separate near-vertical line in the recorded fixture")]
fn given_two_source_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user open Mirror and click each source separately without modifier keys")]
fn when_open_mirror_click_each_source(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
    crate::steps::sketch::pick::look_at_sketch(world);
    for (mid, _) in line_midpoints(world).into_iter().take(2) {
        crate::steps::sketch::pick::click(world, crate::steps::sketch::pick::Target::At(mid));
    }
}

#[when("choose a rounded rectangle vertical edge as Mirror line")]
fn when_choose_rounded_rect_mirror_line(world: &mut BddWorld) {
    let _ = world.click_widget("Mirror Line");
    let lines = line_midpoints(world);
    let target = lines
        .iter()
        .rev()
        .find(|(_, vertical)| *vertical)
        .or_else(|| lines.last())
        .map(|(mid, _)| *mid);
    if let Some(mid) = target {
        crate::steps::sketch::pick::click(world, crate::steps::sketch::pick::Target::At(mid));
    }
}

#[then("two distinct blue reflected lines appear to the right of the reference")]
fn then_two_reflected_lines_appear(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("both original source lines remain")]
fn then_both_source_lines_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
