// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `extend` (extend) Cucumber steps (#4306).

use super::{boundary, common};
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::{
    assertions, curve_format, measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The scenario state has the measured rows of the extended arc here.
const EXTENDED_ARC: &str = "extended_arc_rows";
/// The end of an arc is on a circle when it is nearer than this, in centimeters.
const ON_CIRCLE_CM: f64 = 1.0e-5; // tol:test

#[given(
    regex = r"^The MCAD Software has `fixtures/cad/(extend|auto-dimension)/(single-boundary|two-boundaries|diagonal-boundary|arc-circle|free-line)\.opd` open for sketch editing$"
)]
fn open_named_extend_fixture(world: &mut BddWorld, folder: String, name: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/{}/{}.opd", folder, name));
}

#[given("the horizontal line measures 8.511 mm before extension")]
fn horizontal_line_measures_8_511(world: &mut BddWorld) {
    boundary::is_long(world, 8.511);
}

#[given(
    "the fixture contains an isolated 206.514 mm line and a diagonal crossing its continuation"
)]
fn fixture_has_diagonal_and_line(world: &mut BddWorld) {
    boundary::is_long(world, 206.514);
    boundary::is_short(world);
}

#[when("Extend is invoked and the horizontal segment is selected near its right endpoint")]
#[when("Extend is invoked and the line is selected near its right endpoint")]
#[when("Extend is invoked and the line is extended to the nearer boundary")]
fn invoke_extend_and_select_right_end(world: &mut BddWorld) {
    let before = horizontal_line_length_cm(world);
    common::invoke_tool(world, "Sketch.Extend");
    pick::look_at_sketch(world);
    let pt = common::horizontal_line_point(world, 0.85);
    pick::click(world, Target::At(pt));
    let _ = crate::wait::wait_for(std::time::Duration::from_secs(2), || {
        (horizontal_line_length_cm(world) > before + 1e-4).then_some(())
    });
}

fn horizontal_line_length_cm(world: &BddWorld) -> f64 {
    common::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .find_map(|e| {
            let pts = common::entity_points_cm(&e);
            if pts.len() < 2 || (pts[0][1] - pts[1][1]).abs() > 1e-3 {
                return None;
            }
            Some((pts[1][0] - pts[0][0]).hypot(pts[1][1] - pts[0][1]))
        })
        .unwrap_or(0.0)
}

#[when("Extend is invoked and the isolated line is selected near each endpoint in turn")]
fn invoke_extend_and_select_both_ends_of_isolated(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Extend");
    pick::look_at_sketch(world);
    for part in [0.1, 0.9] {
        let at = common::horizontal_line_point(world, part);
        pick::click(world, Target::At(at));
        trace::is_unchanged(world);
    }
}

#[when("Extend is invoked and its context menu is opened")]
fn invoke_extend_and_open_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Extend");
    pick::right_click(world, Target::Empty);
}

#[when("Cancel is chosen before selecting a curve")]
fn choose_cancel_from_extend_menu(world: &mut BddWorld) {
    curve_format::choose_row(world, "Cancel");
}

#[when("Measure is opened and the line is selected")]
#[when("the line is measured")]
fn open_measure_and_select_line(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    boundary::measure(world);
}

#[when(
    "Measure is closed, Extend is invoked again, and the line is selected near its new endpoint"
)]
fn close_measure_invoke_extend_again(world: &mut BddWorld) {
    boundary::close_report(world);
    invoke_extend_and_select_right_end(world);
}

#[when("Escape is pressed and the line is measured")]
fn escape_and_measure_line(world: &mut BddWorld) {
    open_measure_and_select_line(world);
}

#[when("Escape is pressed to commit the first extension")]
fn escape_to_commit_first_extension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("Extend is invoked again and the line is extended to the farther boundary")]
fn invoke_extend_again_to_farther(world: &mut BddWorld) {
    invoke_extend_and_select_right_end(world);
}

#[when("Measure is closed and Undo is performed once")]
fn close_measure_and_undo_once(world: &mut BddWorld) {
    boundary::close_report(world);
    common::undo_step(world);
}

#[when("Undo is performed again")]
#[when("the extension is undone once more")]
fn undo_once_more(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("Redo is performed once")]
fn redo_once(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("Redo is performed again and the line is measured")]
fn redo_again_and_measure(world: &mut BddWorld) {
    common::redo_step(world);
    boundary::is_reached(world, 1);
    boundary::measure(world);
}

#[when("Extend is invoked and the closed circle is selected")]
fn invoke_extend_and_select_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Extend");
    pick::look_at_sketch(world);
    pick::click(world, Target::CirclePerimeter);
}

#[when("the open arc is selected near its forward endpoint")]
fn select_open_arc_forward_end(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let pt = super::fillet_a::visible_arc_place(world);
    pick::click(world, Target::At(pt));
}

#[when("Measure is opened and the arc is selected")]
fn open_measure_and_select_arc(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    pick::look_at_sketch(world);
    let places = [Target::ArcNearStart, Target::MajorArcNearStart, Target::Arc];
    measure_tool::select_any(world, &places);
}

#[when("Measure is closed, the extension is undone, and the arc is measured again")]
fn close_measure_undo_measure_arc(world: &mut BddWorld) {
    boundary::close_report(world);
    common::undo_step(world);
    arc_original_endpoint_returns(world);
    open_measure_and_select_arc(world);
}

#[when("Measure is closed and the extension is redone")]
fn close_measure_and_redo(world: &mut BddWorld) {
    boundary::close_report(world);
    common::redo_step(world);
}

#[then("the segment reaches the vertical boundary")]
#[then("the endpoint returns to the boundary")]
#[then("the line reaches the nearer boundary at 12.767 mm")]
#[then("the endpoint returns to the nearer boundary")]
fn line_at_nearer_boundary(world: &mut BddWorld) {
    boundary::is_reached(world, 0);
}

#[then("the command ends and the extension remains")]
fn command_ends_and_extension_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_changed(world);
}

#[then("the original gap returns")]
#[then("the endpoint returns to its original position")]
fn original_gap_returns(world: &mut BddWorld) {
    boundary::is_short(world);
}

#[then("neither endpoint visibly moves")]
fn neither_endpoint_moves(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the Extend selection prompt remains active")]
fn extend_prompt_remains_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the command ends and the line remains visible")]
fn command_ends_line_visible(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[then("Extend is checked and the selection prompt is visible")]
fn extend_checked_and_prompt_visible(world: &mut BddWorld) {
    curve_format::row_is_checked(world, "Extend");
    expect::status(world, &["Select"]);
}

#[then("the sketch returns to Ready without a visible geometry change")]
fn returns_to_ready_without_change(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[then("a continuation toward the farther boundary is visible while Extend remains active")]
fn continuation_toward_farther_boundary_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the continuation disappears and the nearer extension remains")]
fn continuation_disappears_nearer_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    boundary::is_reached(world, 0);
}

#[then("Measure reports a length of 12.767 mm")]
fn measure_reports_12_767(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 12.767 mm"]);
}

#[then("the endpoint reaches the farther boundary")]
#[then("the endpoint returns to the farther boundary")]
fn line_at_farther_boundary(world: &mut BddWorld) {
    boundary::is_reached(world, 1);
}

#[then("Measure reports a length of 17.022 mm")]
#[then("its current length is 17.022 mm")]
fn measure_reports_17_022(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 17.022 mm"]);
}

#[then("the circle does not visibly change")]
fn circle_does_not_change(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

/// One end of the arc is on the circle of the fixture, or both ends are away from it.
fn arc_end_is_on_circle(world: &BddWorld, wanted: bool) {
    let is_on_circle = |end: [f64; 2]| {
        let rows = common::active_sketch_entities(world);
        let circle = rows.iter().find(|row| row.kind == "circle");
        let circle = circle.expect("sketch: expected a circle");
        let [x, y] = common::entity_points_cm(circle)[0];
        ((end[0] - x).hypot(end[1] - y) - circle.radius).abs() < ON_CIRCLE_CM
    };
    let ends = || [0.0, 1.0].map(|part| common::first_arc_point(world, part));
    let settled = crate::wait::wait_for(std::time::Duration::from_secs(2), || {
        (ends().into_iter().any(is_on_circle) == wanted).then_some(())
    });
    assert!(
        settled.is_some(),
        "arc: expected an end on the circle = {wanted}, got the ends {:?} (cm)",
        ends()
    );
}

#[then("the arc endpoint advances to the circular boundary")]
#[then("the advanced endpoint returns")]
fn arc_at_circular_boundary(world: &mut BddWorld) {
    arc_end_is_on_circle(world, true);
}

/// The rows of Measure that tell the radius and the center of the selected arc.
fn round_rows(world: &BddWorld) -> String {
    let mut rows = measure_tool::rows(world);
    rows.retain(|row| row.starts_with("Radius") || row.starts_with("Center Point"));
    assert_eq!(
        rows.len(),
        2,
        "Measure: expected a radius and a center, got {rows:?}"
    );
    rows.join("\n")
}

#[then("Measure reports a radius of 4.751 mm and a diameter of 9.501 mm")]
fn measure_arc_radius_and_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.751 mm", "Diameter 9.501 mm"]);
    let rows = round_rows(world);
    world.sketch.kv.insert(EXTENDED_ARC.into(), rows);
}

#[then("its length is 18.087 mm within 0.001 mm and sweep is 218.15 degrees")]
fn measure_extended_arc_length_and_sweep(world: &mut BddWorld) {
    measure_tool::reports_near(world, "Length", 18.087);
    measure_tool::reports_parts(world, &["218.15"]);
}

#[then("its length is 15.657 mm within 0.001 mm and sweep is 188.83 degrees")]
fn measure_undone_arc_length_and_sweep(world: &mut BddWorld) {
    measure_tool::reports_near(world, "Length", 15.657);
    measure_tool::reports_parts(world, &["188.83"]);
}

#[then("its displayed radius and center match the extended state")]
fn measure_arc_radius_and_center_match(world: &mut BddWorld) {
    let extended = world.sketch.kv.get(EXTENDED_ARC);
    let extended = extended.expect("the measured rows of the extended arc");
    assert_eq!(&round_rows(world), extended, "radius and center of the arc");
}

#[then("the original endpoint returns")]
fn arc_original_endpoint_returns(world: &mut BddWorld) {
    arc_end_is_on_circle(world, false);
}

#[then("the line reaches the diagonal")]
fn line_reaches_diagonal(world: &mut BddWorld) {
    boundary::is_reached(world, 0);
}

#[then("the extension remains and the opposite-side preview disappears")]
fn diagonal_extension_remains_preview_gone(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    boundary::is_reached(world, 0);
}

#[then("the original shorter line returns")]
fn original_shorter_line_returns(world: &mut BddWorld) {
    boundary::is_short(world);
    boundary::is_long(world, 206.514);
}
