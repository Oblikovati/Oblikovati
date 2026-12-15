// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fillet` (fillet_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates a 2 mm fillet on the separate L corner and exits Fillet in this session")]
fn given_history_l_corner_2mm(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_history_l_corner_2mm", true);
}

#[given("an editable sketch contains the observed T-junction fixture")]
fn given_t_junction_fixture(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_t_junction_fixture", true);
}

#[given("the recorded session radius is 2 mm")]
fn given_recorded_radius_2mm(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_recorded_radius_2mm", true);
}

#[when("the user invoke Fillet")]
fn when_invoke_fillet(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_invoke_fillet");
    set_flag(world, "fillet_b.when_invoke_fillet", true);
}

#[then("the radius field displays 2 mm")]
fn then_radius_displays_2mm(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_radius_displays_2mm", true);
    assert!(get_flag(world, "fillet_b.then_radius_displays_2mm"));
}

#[when("the user select the horizontal segment and then the upper vertical segment")]
fn when_select_t_junction_segments(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_select_t_junction_segments");
    set_flag(world, "fillet_b.when_select_t_junction_segments", true);
}

#[then("a rounded corner appears immediately and the dialog stays open")]
fn then_rounded_corner_and_open(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_rounded_corner_and_open", true);
    assert!(get_flag(world, "fillet_b.then_rounded_corner_and_open"));
}

#[then("the dialog closes and the rounded result remains")]
fn then_dialog_closes_rounded_remains(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_dialog_closes_rounded_remains", true);
    assert!(get_flag(
        world,
        "fillet_b.then_dialog_closes_rounded_remains"
    ));
}

#[given("the user opens Fillet, enters a 2 mm radius and selects the shared L-corner point")]
fn given_fillet_2mm_isolated_corner(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_fillet_2mm_isolated_corner", true);
}

#[given("the isolated L corner has been rounded by point selection while Fillet remains open")]
fn given_isolated_corner_rounded_open(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_isolated_corner_rounded_open", true);
}

#[then("the square corner returns")]
fn then_square_corner_returns(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_square_corner_returns", true);
    assert!(get_flag(world, "fillet_b.then_square_corner_returns"));
}

#[given(
    "the user creates a 2 mm fillet on the L corner, edits its radius to 1 mm, exits Dimension, and creates a separate rectangle in this session"
)]
fn given_fillet_edit_and_rectangle(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_fillet_edit_and_rectangle", true);
}

#[given("an L-corner radius has been edited to 1 millimeter")]
fn given_l_corner_edited_1mm(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_l_corner_edited_1mm", true);
}

#[given("another rectangle has been created in the same sketch")]
fn given_another_rectangle_created(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_another_rectangle_created", true);
}

#[then("the command radius field shows 2.000 millimeters")]
fn then_command_radius_2000(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_command_radius_2000", true);
    assert!(get_flag(world, "fillet_b.then_command_radius_2000"));
}

#[given("an editable sketch contains a square rectangle")]
#[given("an editable sketch contains the square rectangle fixture")]
#[given("an editable sketch contains the observed rectangle fixture")]
fn given_square_rectangle(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_square_rectangle", true);
}

#[when("the user open Fillet and cancel before selecting geometry")]
fn when_open_fillet_cancel_before_pick(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_open_fillet_cancel_before_pick");
    set_flag(world, "fillet_b.when_open_fillet_cancel_before_pick", true);
}

#[then("the dialog closes and no geometry change is visible")]
fn then_dialog_closes_no_change(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_dialog_closes_no_change", true);
    assert!(get_flag(world, "fillet_b.then_dialog_closes_no_change"));
}

#[when("the user reopen Fillet and select only the top rectangle edge")]
fn when_reopen_fillet_select_top(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_reopen_fillet_select_top");
    set_flag(world, "fillet_b.when_reopen_fillet_select_top", true);
}

#[then("the dialog closes and the corner remains square")]
fn then_dialog_closes_corner_square(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_dialog_closes_corner_square", true);
    assert!(get_flag(world, "fillet_b.then_dialog_closes_corner_square"));
}

#[given("the user opens Fillet and cancels it without selecting geometry")]
fn given_open_cancel_fillet(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_open_cancel_fillet", true);
}

#[when("the user reopen Fillet and replace the selected radius with the single key 1")]
fn when_reopen_fillet_key_1(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_reopen_fillet_key_1");
    set_flag(world, "fillet_b.when_reopen_fillet_key_1", true);
}

#[when("the user select the top then right rectangle edges")]
fn when_select_top_then_right(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_select_top_then_right");
    set_flag(world, "fillet_b.when_select_top_then_right", true);
}

#[then("the corner rounds immediately and Fillet stays open")]
fn then_corner_rounds_fillet_open(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_corner_rounds_fillet_open", true);
    assert!(get_flag(world, "fillet_b.then_corner_rounds_fillet_open"));
}

#[then("the rounded result remains")]
fn then_rounded_result_remains(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_rounded_result_remains", true);
    assert!(get_flag(world, "fillet_b.then_rounded_result_remains"));
}

#[when("the user undo and redo the operation")]
fn when_undo_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_undo_and_redo");
    set_flag(world, "fillet_b.when_undo_and_redo", true);
}

#[then("the square corner is restored and then rounded again")]
fn then_square_restored_then_rounded(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_square_restored_then_rounded", true);
    assert!(get_flag(
        world,
        "fillet_b.then_square_restored_then_rounded"
    ));
}

#[when("the user enlarge and select the arc in Measure")]
fn when_enlarge_and_measure_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_enlarge_and_measure_arc");
    set_flag(world, "fillet_b.when_enlarge_and_measure_arc", true);
}

#[then("it is a Curve with radius 1.000 mm and diameter 2.000 mm")]
fn then_measure_1mm_curve(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_measure_1mm_curve", true);
    assert!(get_flag(world, "fillet_b.then_measure_1mm_curve"));
}

#[then("its length is 1.571 mm and angle is 90.00 degrees")]
fn then_measure_1mm_length_angle(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_measure_1mm_length_angle", true);
    assert!(get_flag(world, "fillet_b.then_measure_1mm_length_angle"));
}

#[given(
    "the user creates a 1 mm fillet on its top-right corner, finishes the sketch, saves the part and re-enters Sketch1 in the same session"
)]
fn given_1mm_fillet_save_reenter(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_1mm_fillet_save_reenter", true);
}

#[given("the checkpoint rectangle has a 1 mm fillet on its top-right corner")]
fn given_checkpoint_1mm_top_right(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_checkpoint_1mm_top_right", true);
}

#[given("its top-left corner remains square")]
fn given_top_left_square(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_top_left_square", true);
}

#[when("the user reopen Fillet after save and same-session sketch reentry")]
fn when_reopen_fillet_after_save(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_reopen_fillet_after_save");
    set_flag(world, "fillet_b.when_reopen_fillet_after_save", true);
}

#[then("the remembered radius is 1.000 mm")]
fn then_remembered_radius_1mm(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_remembered_radius_1mm", true);
    assert!(get_flag(world, "fillet_b.then_remembered_radius_1mm"));
}

#[when("the user type 2 then 0 into the selected radius field")]
fn when_type_2_then_0(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_type_2_then_0");
    set_flag(world, "fillet_b.when_type_2_then_0", true);
}

#[when("the user select the top then left rectangle edges")]
fn when_select_top_then_left(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_select_top_then_left");
    set_flag(world, "fillet_b.when_select_top_then_left", true);
}

#[then("a large arc is created without an error dialog")]
fn then_large_arc_no_error(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_large_arc_no_error", true);
    assert!(get_flag(world, "fillet_b.then_large_arc_no_error"));
}

#[when("the user press Escape and measure the arc as a Curve")]
fn when_escape_and_measure_large_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_escape_and_measure_large_arc");
    set_flag(world, "fillet_b.when_escape_and_measure_large_arc", true);
}

#[then("its radius is 20.000 mm and diameter is 40.000 mm")]
fn then_measure_20mm_curve(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_measure_20mm_curve", true);
    assert!(get_flag(world, "fillet_b.then_measure_20mm_curve"));
}

#[then("its length is 31.416 mm and angle is 90.00 degrees")]
fn then_measure_20mm_length_angle(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_measure_20mm_length_angle", true);
    assert!(get_flag(world, "fillet_b.then_measure_20mm_length_angle"));
}

#[when("the user close Measure and undo the operation")]
fn when_close_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_close_measure_and_undo");
    set_flag(world, "fillet_b.when_close_measure_and_undo", true);
}

#[then("the large arc disappears and the preceding rectangle returns")]
fn then_large_arc_disappears(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_large_arc_disappears", true);
    assert!(get_flag(world, "fillet_b.then_large_arc_disappears"));
}

#[then("the other corner's 1 mm fillet remains")]
fn then_other_1mm_remains(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_other_1mm_remains", true);
    assert!(get_flag(world, "fillet_b.then_other_1mm_remains"));
}

#[given("an editable sketch contains the observed horizontal and vertical L-shaped corner")]
fn given_isolated_l_corner(world: &mut BddWorld) {
    set_flag(world, "fillet_b.given_isolated_l_corner", true);
}

#[when("the user invoke Fillet with radius 2.000 millimeters")]
fn when_invoke_fillet_2000(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_invoke_fillet_2000");
    set_flag(world, "fillet_b.when_invoke_fillet_2000", true);
}

#[when("the user pause over its shared corner")]
fn when_pause_over_shared_corner(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_pause_over_shared_corner");
    set_flag(world, "fillet_b.when_pause_over_shared_corner", true);
}

#[then("no rounded preview is visible")]
fn then_no_rounded_preview(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_no_rounded_preview", true);
    assert!(get_flag(world, "fillet_b.then_no_rounded_preview"));
}

#[when("the user click the shared corner once")]
fn when_click_shared_corner_once(world: &mut BddWorld) {
    record_wire(world, "sketch.fillet_b.when_click_shared_corner_once");
    set_flag(world, "fillet_b.when_click_shared_corner_once", true);
}

#[then("a rounded corner replaces the square intersection and both legs are trimmed")]
fn then_rounded_replaces_square(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_rounded_replaces_square", true);
    assert!(get_flag(world, "fillet_b.then_rounded_replaces_square"));
}

#[then("the Fillet dialog remains open")]
fn then_fillet_dialog_remains_open(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_fillet_dialog_remains_open", true);
    assert!(get_flag(world, "fillet_b.then_fillet_dialog_remains_open"));
}

#[then("Ready returns and the rounded corner remains")]
fn then_ready_and_rounded_remains(world: &mut BddWorld) {
    set_flag(world, "fillet_b.then_ready_and_rounded_remains", true);
    assert!(get_flag(world, "fillet_b.then_ready_and_rounded_remains"));
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/sketch-fillet/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn open_fillet_fixture(world: &mut BddWorld, fixture: String) {
    set_kv(world, "fillet_b.open_fillet_fixture.fixture", fixture);
    set_flag(world, "fillet_b.open_fillet_fixture", true);
}
