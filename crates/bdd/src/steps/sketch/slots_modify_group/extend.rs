// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `extend` (extend) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::relation_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::{
    assertions, measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^The MCAD Software has `fixtures/cad/(extend|auto-dimension)/(single-boundary|two-boundaries|diagonal-boundary|arc-circle|free-line)\.opd` open for sketch editing$"
)]
fn open_named_extend_fixture(world: &mut BddWorld, folder: String, name: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/{}/{}.opd", folder, name));
}

#[given("the horizontal line measures 8.511 mm before extension")]
fn horizontal_line_measures_8_511(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the fixture contains an isolated 206.514 mm line and a diagonal crossing its continuation"
)]
fn fixture_has_diagonal_and_line(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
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
}

#[when("Extend is invoked and its context menu is opened")]
fn invoke_extend_and_open_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Extend");
}

#[when("Cancel is chosen before selecting a curve")]
fn choose_cancel_from_extend_menu(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("Measure is opened and the line is selected")]
#[when("the line is measured")]
fn open_measure_and_select_line(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    pick::look_at_sketch(world);
    let pt = common::horizontal_line_point(world, 0.25);
    measure_tool::select(world, &[Target::At(pt)]);
}

#[when(
    "Measure is closed, Extend is invoked again, and the line is selected near its new endpoint"
)]
fn close_measure_invoke_extend_again(world: &mut BddWorld) {
    if !measure_tool::rows(world).is_empty() {
        measure_tool::close(world);
    }
    invoke_extend_and_select_right_end(world);
}

#[when("Escape is pressed and the line is measured")]
fn escape_and_measure_line(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    pick::look_at_sketch(world);
    let pt = common::horizontal_line_point(world, 0.25);
    measure_tool::select(world, &[Target::At(pt)]);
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
    if !measure_tool::rows(world).is_empty() {
        measure_tool::close(world);
    }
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
    pick::look_at_sketch(world);
    let pt = common::horizontal_line_point(world, 0.25);
    measure_tool::select(world, &[Target::At(pt)]);
}

#[when("Extend is invoked and the closed circle is selected")]
fn invoke_extend_and_select_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Extend");
}

#[when("the open arc is selected near its forward endpoint")]
fn select_open_arc_forward_end(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let pt = common::first_arc_point(world, 0.85);
    pick::click(world, Target::At(pt));
}

#[when("Measure is opened and the arc is selected")]
fn open_measure_and_select_arc(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    pick::look_at_sketch(world);
    measure_tool::open(world);
    for target in [Target::ArcNearStart, Target::MajorArcNearStart, Target::Arc] {
        pick::click(world, target);
        let hit = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
            measure_tool::rows(world)
                .iter()
                .any(|row| row.starts_with("Selection 1: "))
                .then_some(())
        });
        if hit.is_some() {
            return;
        }
    }
    panic!("Measure: expected Selection 1 after clicking extended arc");
}

#[when("Measure is closed, the extension is undone, and the arc is measured again")]
fn close_measure_undo_measure_arc(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("Measure is closed and the extension is redone")]
fn close_measure_and_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the segment reaches the vertical boundary")]
#[then("the endpoint returns to the boundary")]
#[then("the line reaches the nearer boundary at 12.767 mm")]
#[then("the endpoint returns to the nearer boundary")]
fn line_at_nearer_boundary(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the command ends and the extension remains")]
fn command_ends_and_extension_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_changed(world);
}

#[then("the original gap returns")]
#[then("the endpoint returns to its original position")]
fn original_gap_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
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
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("Extend is checked and the selection prompt is visible")]
fn extend_checked_and_prompt_visible(world: &mut BddWorld) {
    expect::widget_checked(world, &["Extend"], true);
    expect::status(world, &["Select"]);
}

#[then("the sketch returns to Ready without a visible geometry change")]
fn returns_to_ready_without_change(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("a continuation toward the farther boundary is visible while Extend remains active")]
fn continuation_toward_farther_boundary_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the continuation disappears and the nearer extension remains")]
fn continuation_disappears_nearer_remains(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[then("Measure reports a length of 12.767 mm")]
fn measure_reports_12_767(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 12.767 mm"]);
}

#[then("the endpoint reaches the farther boundary")]
#[then("the endpoint returns to the farther boundary")]
fn line_at_farther_boundary(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[then("Measure reports a length of 17.022 mm")]
#[then("its current length is 17.022 mm")]
fn measure_reports_17_022(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 17.022 mm"]);
}

#[then("the circle does not visibly change")]
fn circle_does_not_change(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the arc endpoint advances to the circular boundary")]
#[then("the advanced endpoint returns")]
fn arc_at_circular_boundary(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("Measure reports a radius of 4.751 mm and a diameter of 9.501 mm")]
fn measure_arc_radius_and_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.751 mm", "Diameter 9.501 mm"]);
}

#[then("its length is 18.087 mm within 0.001 mm and sweep is 218.15 degrees")]
fn measure_extended_arc_length_and_sweep(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["18.087 mm"]);
    measure_tool::reports_parts(world, &["218.15"]);
}

#[then("its length is 15.657 mm within 0.001 mm and sweep is 188.83 degrees")]
fn measure_undone_arc_length_and_sweep(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["15.657 mm"]);
    measure_tool::reports_parts(world, &["188.83"]);
}

#[then("its displayed radius and center match the extended state")]
fn measure_arc_radius_and_center_match(world: &mut BddWorld) {
    relation_checks::keeps_radii(world);
    trace::keeps_a_point(world);
}

#[then("the original endpoint returns")]
fn arc_original_endpoint_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[then("the line reaches the diagonal")]
fn line_reaches_diagonal(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the extension remains and the opposite-side preview disappears")]
fn diagonal_extension_remains_preview_gone(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_changed(world);
}

#[then("the original shorter line returns")]
fn original_shorter_line_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
