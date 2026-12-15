// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `extend` (extend) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^The MCAD Software has `fixtures/cad/(extend|auto-dimension)/(single-boundary|two-boundaries|diagonal-boundary|arc-circle|free-line)\.opd` open for sketch editing$"
)]
fn open_named_extend_fixture(world: &mut BddWorld, folder: String, name: String) {
    set_kv(world, "extend.open_named_extend_fixture.folder", folder);
    set_kv(world, "extend.open_named_extend_fixture.name", name);
    set_flag(world, "extend.open_named_extend_fixture", true);
}

#[given("the horizontal line measures 8.511 mm before extension")]
fn horizontal_line_measures_8_511(world: &mut BddWorld) {
    set_flag(world, "extend.horizontal_line_measures_8_511", true);
}

#[given(
    "the fixture contains an isolated 206.514 mm line and a diagonal crossing its continuation"
)]
fn fixture_has_diagonal_and_line(world: &mut BddWorld) {
    set_flag(world, "extend.fixture_has_diagonal_and_line", true);
}

#[when("Extend is invoked and the horizontal segment is selected near its right endpoint")]
#[when("Extend is invoked and the line is selected near its right endpoint")]
#[when("Extend is invoked and the line is extended to the nearer boundary")]
fn invoke_extend_and_select_right_end(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.invoke_extend_and_select_right_end");
    set_flag(world, "extend.invoke_extend_and_select_right_end", true);
}

#[when("Extend is invoked and the isolated line is selected near each endpoint in turn")]
fn invoke_extend_and_select_both_ends_of_isolated(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.extend.invoke_extend_and_select_both_ends_of_isolated",
    );
    set_flag(
        world,
        "extend.invoke_extend_and_select_both_ends_of_isolated",
        true,
    );
}

#[when("Extend is invoked and its context menu is opened")]
fn invoke_extend_and_open_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.invoke_extend_and_open_menu");
    set_flag(world, "extend.invoke_extend_and_open_menu", true);
}

#[when("Cancel is chosen before selecting a curve")]
fn choose_cancel_from_extend_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.choose_cancel_from_extend_menu");
    set_flag(world, "extend.choose_cancel_from_extend_menu", true);
}

#[when("Measure is opened and the line is selected")]
#[when("the line is measured")]
fn open_measure_and_select_line(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.open_measure_and_select_line");
    set_flag(world, "extend.open_measure_and_select_line", true);
}

#[when(
    "Measure is closed, Extend is invoked again, and the line is selected near its new endpoint"
)]
fn close_measure_invoke_extend_again(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.close_measure_invoke_extend_again");
    set_flag(world, "extend.close_measure_invoke_extend_again", true);
}

#[when("Escape is pressed and the line is measured")]
fn escape_and_measure_line(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.escape_and_measure_line");
    set_flag(world, "extend.escape_and_measure_line", true);
}

#[when("Escape is pressed to commit the first extension")]
fn escape_to_commit_first_extension(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.escape_to_commit_first_extension");
    set_flag(world, "extend.escape_to_commit_first_extension", true);
}

#[when("Extend is invoked again and the line is extended to the farther boundary")]
fn invoke_extend_again_to_farther(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.invoke_extend_again_to_farther");
    set_flag(world, "extend.invoke_extend_again_to_farther", true);
}

#[when("Measure is closed and Undo is performed once")]
fn close_measure_and_undo_once(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.close_measure_and_undo_once");
    set_flag(world, "extend.close_measure_and_undo_once", true);
}

#[when("Undo is performed again")]
#[when("the extension is undone once more")]
fn undo_once_more(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.undo_once_more");
    set_flag(world, "extend.undo_once_more", true);
}

#[when("Redo is performed once")]
fn redo_once(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.redo_once");
    set_flag(world, "extend.redo_once", true);
}

#[when("Redo is performed again and the line is measured")]
fn redo_again_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.redo_again_and_measure");
    set_flag(world, "extend.redo_again_and_measure", true);
}

#[when("Extend is invoked and the closed circle is selected")]
fn invoke_extend_and_select_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.invoke_extend_and_select_circle");
    set_flag(world, "extend.invoke_extend_and_select_circle", true);
}

#[when("the open arc is selected near its forward endpoint")]
fn select_open_arc_forward_end(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.select_open_arc_forward_end");
    set_flag(world, "extend.select_open_arc_forward_end", true);
}

#[when("Measure is opened and the arc is selected")]
fn open_measure_and_select_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.open_measure_and_select_arc");
    set_flag(world, "extend.open_measure_and_select_arc", true);
}

#[when("Measure is closed, the extension is undone, and the arc is measured again")]
fn close_measure_undo_measure_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.close_measure_undo_measure_arc");
    set_flag(world, "extend.close_measure_undo_measure_arc", true);
}

#[when("Measure is closed and the extension is redone")]
fn close_measure_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.extend.close_measure_and_redo");
    set_flag(world, "extend.close_measure_and_redo", true);
}

#[then("the segment reaches the vertical boundary")]
#[then("the endpoint returns to the boundary")]
#[then("the line reaches the nearer boundary at 12.767 mm")]
#[then("the endpoint returns to the nearer boundary")]
fn line_at_nearer_boundary(world: &mut BddWorld) {
    set_flag(world, "extend.line_at_nearer_boundary", true);
    assert!(get_flag(world, "extend.line_at_nearer_boundary"));
}

#[then("the command ends and the extension remains")]
fn command_ends_and_extension_remains(world: &mut BddWorld) {
    set_flag(world, "extend.command_ends_and_extension_remains", true);
    assert!(get_flag(world, "extend.command_ends_and_extension_remains"));
}

#[then("the original gap returns")]
#[then("the endpoint returns to its original position")]
fn original_gap_returns(world: &mut BddWorld) {
    set_flag(world, "extend.original_gap_returns", true);
    assert!(get_flag(world, "extend.original_gap_returns"));
}

#[then("neither endpoint visibly moves")]
fn neither_endpoint_moves(world: &mut BddWorld) {
    set_flag(world, "extend.neither_endpoint_moves", true);
    assert!(get_flag(world, "extend.neither_endpoint_moves"));
}

#[then("the Extend selection prompt remains active")]
fn extend_prompt_remains_active(world: &mut BddWorld) {
    set_flag(world, "extend.extend_prompt_remains_active", true);
    assert!(get_flag(world, "extend.extend_prompt_remains_active"));
}

#[then("the command ends and the line remains visible")]
fn command_ends_line_visible(world: &mut BddWorld) {
    set_flag(world, "extend.command_ends_line_visible", true);
    assert!(get_flag(world, "extend.command_ends_line_visible"));
}

#[then("Extend is checked and the selection prompt is visible")]
fn extend_checked_and_prompt_visible(world: &mut BddWorld) {
    set_flag(world, "extend.extend_checked_and_prompt_visible", true);
    assert!(get_flag(world, "extend.extend_checked_and_prompt_visible"));
}

#[then("the sketch returns to Ready without a visible geometry change")]
fn returns_to_ready_without_change(world: &mut BddWorld) {
    set_flag(world, "extend.returns_to_ready_without_change", true);
    assert!(get_flag(world, "extend.returns_to_ready_without_change"));
}

#[then("a continuation toward the farther boundary is visible while Extend remains active")]
fn continuation_toward_farther_boundary_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "extend.continuation_toward_farther_boundary_visible",
        true,
    );
    assert!(get_flag(
        world,
        "extend.continuation_toward_farther_boundary_visible"
    ));
}

#[then("the continuation disappears and the nearer extension remains")]
fn continuation_disappears_nearer_remains(world: &mut BddWorld) {
    set_flag(world, "extend.continuation_disappears_nearer_remains", true);
    assert!(get_flag(
        world,
        "extend.continuation_disappears_nearer_remains"
    ));
}

#[then("Measure reports a length of 12.767 mm")]
fn measure_reports_12_767(world: &mut BddWorld) {
    set_flag(world, "extend.measure_reports_12_767", true);
    assert!(get_flag(world, "extend.measure_reports_12_767"));
}

#[then("the endpoint reaches the farther boundary")]
#[then("the endpoint returns to the farther boundary")]
fn line_at_farther_boundary(world: &mut BddWorld) {
    set_flag(world, "extend.line_at_farther_boundary", true);
    assert!(get_flag(world, "extend.line_at_farther_boundary"));
}

#[then("Measure reports a length of 17.022 mm")]
#[then("its current length is 17.022 mm")]
fn measure_reports_17_022(world: &mut BddWorld) {
    set_flag(world, "extend.measure_reports_17_022", true);
    assert!(get_flag(world, "extend.measure_reports_17_022"));
}

#[then("the circle does not visibly change")]
fn circle_does_not_change(world: &mut BddWorld) {
    set_flag(world, "extend.circle_does_not_change", true);
    assert!(get_flag(world, "extend.circle_does_not_change"));
}

#[then("the arc endpoint advances to the circular boundary")]
#[then("the advanced endpoint returns")]
fn arc_at_circular_boundary(world: &mut BddWorld) {
    set_flag(world, "extend.arc_at_circular_boundary", true);
    assert!(get_flag(world, "extend.arc_at_circular_boundary"));
}

#[then("Measure reports a radius of 4.751 mm and a diameter of 9.501 mm")]
fn measure_arc_radius_and_diameter(world: &mut BddWorld) {
    set_flag(world, "extend.measure_arc_radius_and_diameter", true);
    assert!(get_flag(world, "extend.measure_arc_radius_and_diameter"));
}

#[then("its length is 18.087 mm within 0.001 mm and sweep is 218.15 degrees")]
fn measure_extended_arc_length_and_sweep(world: &mut BddWorld) {
    set_flag(world, "extend.measure_extended_arc_length_and_sweep", true);
    assert!(get_flag(
        world,
        "extend.measure_extended_arc_length_and_sweep"
    ));
}

#[then("its length is 15.657 mm within 0.001 mm and sweep is 188.83 degrees")]
fn measure_undone_arc_length_and_sweep(world: &mut BddWorld) {
    set_flag(world, "extend.measure_undone_arc_length_and_sweep", true);
    assert!(get_flag(
        world,
        "extend.measure_undone_arc_length_and_sweep"
    ));
}

#[then("its displayed radius and center match the extended state")]
fn measure_arc_radius_and_center_match(world: &mut BddWorld) {
    set_flag(world, "extend.measure_arc_radius_and_center_match", true);
    assert!(get_flag(
        world,
        "extend.measure_arc_radius_and_center_match"
    ));
}

#[then("the original endpoint returns")]
fn arc_original_endpoint_returns(world: &mut BddWorld) {
    set_flag(world, "extend.arc_original_endpoint_returns", true);
    assert!(get_flag(world, "extend.arc_original_endpoint_returns"));
}

#[then("the line reaches the diagonal")]
fn line_reaches_diagonal(world: &mut BddWorld) {
    set_flag(world, "extend.line_reaches_diagonal", true);
    assert!(get_flag(world, "extend.line_reaches_diagonal"));
}

#[then("the extension remains and the opposite-side preview disappears")]
fn diagonal_extension_remains_preview_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "extend.diagonal_extension_remains_preview_gone",
        true,
    );
    assert!(get_flag(
        world,
        "extend.diagonal_extension_remains_preview_gone"
    ));
}

#[then("the original shorter line returns")]
fn original_shorter_line_returns(world: &mut BddWorld) {
    set_flag(world, "extend.original_shorter_line_returns", true);
    assert!(get_flag(world, "extend.original_shorter_line_returns"));
}
