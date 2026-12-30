// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `trim` (trim) Cucumber steps (#4306).

use super::{boundary, common};
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::{
    assertions, curve_format,
    dimensions_group::line_tool,
    measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^The MCAD Software has `fixtures/cad/trim/(crossed-circle|controlled-line|measured-circle|isolated-line)\.opd` open(?: in an editable sketch)?$"
)]
fn open_named_trim_fixture(world: &mut BddWorld, name: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/trim/{}.opd", name));
}

#[given("the YZ sketch is viewed normal to its plane")]
fn yz_sketch_normal(world: &mut BddWorld) {
    pick::look_at_sketch(world);
}

#[given("the upper circular portion has been trimmed during scenario setup in the current session")]
fn setup_trimmed_circle(world: &mut BddWorld) {
    trim_upper_circle_step(world);
    upper_portion_disappears(world);
    common::tap_key_step(world, "Escape");
    expect::status(world, &["Ready"]);
}

#[given(
    "the portion between the vertical boundaries has been trimmed during scenario setup in the current session"
)]
fn setup_trimmed_controlled_line(world: &mut BddWorld) {
    trim_controlled_line_step(world);
    controlled_line_trimmed_with_boundaries(world);
    common::tap_key_step(world, "Escape");
    expect::status(world, &["Ready"]);
}

#[given("the user opens Measure and selects the retained line")]
fn setup_measure_retained_line(world: &mut BddWorld) {
    boundary::measure(world);
}

#[when("the user invokes Trim and click the upper circular portion")]
fn trim_upper_circle_step(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Trim");
    pick::look_at_sketch(world);
    let pt = common::first_circle_point(world, std::f64::consts::FRAC_PI_2);
    pick::click(world, Target::At(pt));
}

#[when("the user undoes then redo")]
fn undo_then_redo_circle(world: &mut BddWorld) {
    // The next step sees only the last state, thus this step sees the circle between the two.
    common::undo_step(world);
    measured_circle_full_outline_returns(world);
    common::redo_step(world);
}

#[when("the user measures the source before trimming")]
fn measure_controlled_source(world: &mut BddWorld) {
    boundary::measure(world);
}

#[when("the user invokes Trim and click the portion between those boundaries")]
fn trim_controlled_line_step(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Trim");
    pick::look_at_sketch(world);
    let at = boundary::between(world);
    pick::click(world, at);
}

#[when("the user presses Escape and measure the retained Curve")]
fn escape_and_measure_retained_line(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    expect::status(world, &["Ready"]);
    boundary::measure(world);
}

#[when("the user closes Measure and undo then measure the source")]
fn close_measure_undo_and_measure(world: &mut BddWorld) {
    boundary::close_report(world);
    common::undo_step(world);
    boundary::is_long(world, 17.022);
    boundary::measure(world);
}

#[when("the user closes Measure and redo then measure the source")]
fn close_measure_redo_and_measure(world: &mut BddWorld) {
    boundary::close_report(world);
    common::redo_step(world);
    boundary::is_reached(world, 0);
    boundary::measure(world);
}

#[when("the user invokes Trim and open its context menu")]
fn invoke_trim_and_open_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Trim");
    pick::right_click(world, Target::Empty);
}

#[when("the user chooses Cancel before selecting a curve")]
fn choose_cancel_from_trim_menu(world: &mut BddWorld) {
    curve_format::choose_row(world, "Cancel");
}

#[when("the user invokes Trim and click its upper-right portion")]
fn trim_measured_circle_upper_right(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Trim");
    pick::look_at_sketch(world);
    for angle in [
        std::f64::consts::FRAC_PI_4,
        std::f64::consts::FRAC_PI_6,
        std::f64::consts::FRAC_PI_3,
    ] {
        let pt = common::first_circle_point(world, angle);
        pick::click(world, Target::At(pt));
        let trimmed = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
            common::active_sketch_entities(world)
                .iter()
                .any(|e| e.kind == "arc")
                .then_some(())
        });
        if trimmed.is_some() {
            return;
        }
    }
}

#[when("the user presses Escape and measure the remaining Curve")]
fn escape_and_measure_remaining_arc(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    pick::look_at_sketch(world);
    let pt = common::first_arc_point(world, 0.25);
    measure_tool::select(world, &[Target::At(pt)]);
}

#[when("the user closes Measure and undo")]
fn close_measure_and_undo(world: &mut BddWorld) {
    boundary::close_report(world);
    common::undo_step(world);
}

#[when("the user undoes again")]
fn undo_again(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user selects its isolated curve in Measure")]
fn measure_isolated_line(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    measure_tool::select(world, &[line_tool::curve(world, 0)]);
}

#[when("the user closes Measure and start Trim")]
fn close_measure_and_start_trim(world: &mut BddWorld) {
    boundary::close_report(world);
    common::invoke_tool(world, "Sketch.Trim");
}

#[when("the user presses Escape before selecting the line")]
fn escape_before_selecting_line(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the upper portion disappears immediately")]
fn upper_portion_disappears(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[then("the lower arc and crossing line remain")]
fn lower_arc_and_line_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the full-circle outline returns followed by the lower arc")]
fn full_circle_then_lower_arc(world: &mut BddWorld) {
    lower_arc_and_line_remain(world);
}

#[then("Measure reports the selected curve length as 17.022 mm")]
fn measure_reports_controlled_line_length(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["17.022 mm"]);
}

#[then("that portion disappears while both vertical boundary curves remain visible")]
fn controlled_line_trimmed_with_boundaries(world: &mut BddWorld) {
    boundary::is_reached(world, 0);
    trace::is_changed(world);
}

#[then("its length is 12.767 mm and its endpoint is at the nearer boundary")]
fn retained_line_measured_at_near_boundary(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["12.767 mm"]);
    boundary::is_reached(world, 0);
}

#[then("the far endpoint and 17.022 mm length return")]
fn far_endpoint_returns(world: &mut BddWorld) {
    boundary::is_reached(world, 1);
    measure_tool::reports_parts(world, &["17.022 mm"]);
}

#[then("the near endpoint and 12.767 mm length return")]
fn near_endpoint_returns(world: &mut BddWorld) {
    boundary::is_reached(world, 0);
    measure_tool::reports_parts(world, &["12.767 mm"]);
}

#[then("the menu offers Extend, Trim and Split with Trim checked")]
fn trim_context_menu_offers_items(world: &mut BddWorld) {
    for row in ["Extend", "Trim", "Split"] {
        curve_format::row_is_offered(world, row);
    }
    curve_format::row_is_checked(world, "Trim");
}

#[then("the curve-portion selection prompt is visible")]
fn trim_prompt_visible(world: &mut BddWorld) {
    expect::status(world, &["curve"]);
}

#[then("the prompt returns to Ready without a visible geometry change")]
fn trim_cancelled_to_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[then("a lower arc with endpoint markers appears")]
fn measured_circle_lower_arc_appears(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("its radius is 4.187 mm and diameter is 8.375 mm")]
fn measured_arc_radius_and_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 8.375 mm"]);
    let rows = measure_tool::rows(world);
    assert!(
        rows.iter()
            .any(|row| row == "Radius 4.187 mm" || row == "Radius 4.188 mm"),
        "Measure: expected Radius 4.187/4.188 mm (within 0.001 mm), found {rows:?}"
    );
}

#[then("its length is 7.867 mm and angle is 107.64 degrees")]
fn measured_arc_length_and_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 7.867 mm", "Angle 107.64 deg"]);
}

#[then("its center is X 0.000 Y 27.574 Z -85.283 mm")]
fn measured_arc_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "27.574", "-85.283"]);
}

#[then("the full circle outline returns")]
#[then("the original circle outline remains")]
fn measured_circle_full_outline_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the lower arc outline returns")]
fn measured_circle_lower_arc_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("Measure reports a length of 206.514 mm")]
fn measure_reports_isolated_line_length(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "206.514 mm"]);
}

#[then("Trim closes and the isolated line remains intact")]
fn trim_closes_isolated_line_intact(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}
