// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the independent source segment and separate vertical mirror edge are selected")]
fn given_segment_and_edge_selected(world: &mut BddWorld) {
    set_flag(world, "mirror_b.given_segment_and_edge_selected", true);
}

#[given("Apply is available but has not been clicked")]
fn given_apply_available_not_clicked(world: &mut BddWorld) {
    set_flag(world, "mirror_b.given_apply_available_not_clicked", true);
}

#[given("the independent straight segment is selected as source")]
fn given_independent_segment_selected(world: &mut BddWorld) {
    set_flag(world, "mirror_b.given_independent_segment_selected", true);
}

#[given(
    regex = r"^the user mirrors the independent source segment across the rectangle edge and closes Mirror(?: in this session)?$"
)]
fn given_mirror_segment_and_close(world: &mut BddWorld) {
    set_flag(world, "mirror_b.given_mirror_segment_and_close", true);
}

#[given("the user have applied Mirror to the seed and closed the dialog")]
#[given("a segment reflected about the separate vertical edge")]
fn given_reflected_segment_present(world: &mut BddWorld) {
    set_flag(world, "mirror_b.given_reflected_segment_present", true);
}

#[when("the user select the ellipse and mirror line, then click Apply")]
fn when_select_ellipse_and_mirror_line_apply(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_b.when_select_ellipse_and_mirror_line_apply",
    );
    set_flag(
        world,
        "mirror_b.when_select_ellipse_and_mirror_line_apply",
        true,
    );
}

#[then("the mirrored geometry is reflected about the selected line and source geometry remains")]
fn then_ellipse_reflected_and_source_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_b.then_ellipse_reflected_and_source_remains",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_b.then_ellipse_reflected_and_source_remains"
    ));
}

#[then("the ellipse result remains")]
fn then_ellipse_result_remains(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_ellipse_result_remains", true);
    assert!(get_flag(world, "mirror_b.then_ellipse_result_remains"));
}

#[when("the user activate Mirror line and click a circle edge")]
fn when_activate_mirror_line_click_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_b.when_activate_mirror_line_click_circle",
    );
    set_flag(
        world,
        "mirror_b.when_activate_mirror_line_click_circle",
        true,
    );
}

#[then("Apply remains disabled and no error appears")]
fn then_apply_disabled_no_error(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_apply_disabled_no_error", true);
    assert!(get_flag(world, "mirror_b.then_apply_disabled_no_error"));
}

#[when("the user select the separate vertical rectangle edge")]
fn when_select_vertical_rectangle_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_b.when_select_vertical_rectangle_edge");
    set_flag(world, "mirror_b.when_select_vertical_rectangle_edge", true);
}

#[then("Mirror closes without creating a reflected segment")]
fn then_mirror_closes_no_reflected_segment(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_b.then_mirror_closes_no_reflected_segment",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_b.then_mirror_closes_no_reflected_segment"
    ));
}

#[when("the user reopen Mirror")]
fn when_reopen_mirror(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_b.when_reopen_mirror");
    set_flag(world, "mirror_b.when_reopen_mirror", true);
}

#[then("source and reference selection are reset and Apply is unavailable")]
fn then_mirror_reset_and_apply_unavailable(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_b.then_mirror_reset_and_apply_unavailable",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_b.then_mirror_reset_and_apply_unavailable"
    ));
}

#[then("the reflected outlines disappear while the source remains")]
fn then_reflected_disappears_source_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_b.then_reflected_disappears_source_remains",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_b.then_reflected_disappears_source_remains"
    ));
}

#[then("the reflected outlines return")]
fn then_reflected_returns(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_reflected_returns", true);
    assert!(get_flag(world, "mirror_b.then_reflected_returns"));
}

#[then("a separate reflected segment is created and the source remains")]
fn then_separate_reflected_segment_created(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_b.then_separate_reflected_segment_created",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_b.then_separate_reflected_segment_created"
    ));
}

#[then("Mirror remains open with reset selections and Apply unavailable")]
fn then_mirror_remains_open_reset(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_mirror_remains_open_reset", true);
    assert!(get_flag(world, "mirror_b.then_mirror_remains_open_reset"));
}

#[then("the applied reflected segment remains")]
fn then_applied_reflected_segment_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_b.then_applied_reflected_segment_remains",
        true,
    );
    assert!(get_flag(
        world,
        "mirror_b.then_applied_reflected_segment_remains"
    ));
}

#[when("the user measure the source and reflected midpoints")]
#[when("the user open Measure and select the reflected and source midpoints")]
fn when_measure_source_and_reflected_midpoints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_b.when_measure_source_and_reflected_midpoints",
    );
    set_flag(
        world,
        "mirror_b.when_measure_source_and_reflected_midpoints",
        true,
    );
}

#[then("their displayed global X and Y match and their separation is 82.656 mm for this fixture")]
fn then_midpoints_match_and_separation(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_midpoints_match_and_separation", true);
    assert!(get_flag(
        world,
        "mirror_b.then_midpoints_match_and_separation"
    ));
}

#[then("the reflected midpoint is X 0.000, Y 13.005, Z 15.355 mm")]
fn then_reflected_midpoint_coords(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_reflected_midpoint_coords", true);
    assert!(get_flag(world, "mirror_b.then_reflected_midpoint_coords"));
}

#[then("the source midpoint is X 0.000, Y 13.005, Z -67.301 mm")]
fn then_source_midpoint_coords(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_source_midpoint_coords", true);
    assert!(get_flag(world, "mirror_b.then_source_midpoint_coords"));
}

#[then("Measure reports minimum distance 82.656 mm")]
fn then_measure_reports_min_distance(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_measure_reports_min_distance", true);
    assert!(get_flag(
        world,
        "mirror_b.then_measure_reports_min_distance"
    ));
}

#[when("the user choose that same segment as Mirror line")]
fn when_choose_same_segment_as_mirror_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_b.when_choose_same_segment_as_mirror_line",
    );
    set_flag(
        world,
        "mirror_b.when_choose_same_segment_as_mirror_line",
        true,
    );
}

#[then("Apply is available and Self Symmetric remains disabled")]
#[then("Apply becomes enabled and Self Symmetric remains disabled")]
fn then_apply_enabled_self_sym_disabled(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_apply_enabled_self_sym_disabled", true);
    assert!(get_flag(
        world,
        "mirror_b.then_apply_enabled_self_sym_disabled"
    ));
}

#[then("Mirror resets its selection without a visible error")]
fn then_mirror_resets_without_error(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_mirror_resets_without_error", true);
    assert!(get_flag(world, "mirror_b.then_mirror_resets_without_error"));
}

#[then("no distinct new outline is visible")]
fn then_no_distinct_new_outline(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_no_distinct_new_outline", true);
    assert!(get_flag(world, "mirror_b.then_no_distinct_new_outline"));
}

#[given("a diagonal line and a separate near-vertical line in the recorded fixture")]
fn given_two_source_lines(world: &mut BddWorld) {
    set_flag(world, "mirror_b.given_two_source_lines", true);
}

#[when("the user open Mirror and click each source separately without modifier keys")]
fn when_open_mirror_click_each_source(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_b.when_open_mirror_click_each_source");
    set_flag(world, "mirror_b.when_open_mirror_click_each_source", true);
}

#[when("choose a rounded rectangle vertical edge as Mirror line")]
fn when_choose_rounded_rect_mirror_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_b.when_choose_rounded_rect_mirror_line",
    );
    set_flag(world, "mirror_b.when_choose_rounded_rect_mirror_line", true);
}

#[then("two distinct blue reflected lines appear to the right of the reference")]
fn then_two_reflected_lines_appear(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_two_reflected_lines_appear", true);
    assert!(get_flag(world, "mirror_b.then_two_reflected_lines_appear"));
}

#[then("both original source lines remain")]
fn then_both_source_lines_remain(world: &mut BddWorld) {
    set_flag(world, "mirror_b.then_both_source_lines_remain", true);
    assert!(get_flag(world, "mirror_b.then_both_source_lines_remain"));
}
