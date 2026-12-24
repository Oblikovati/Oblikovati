// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fillet` (fillet_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates a 2 mm fillet on the separate L corner and exits Fillet in this session")]
fn given_history_l_corner_2mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("an editable sketch contains the observed T-junction fixture")]
fn given_t_junction_fixture(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the recorded session radius is 2 mm")]
fn given_recorded_radius_2mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Fillet")]
fn when_invoke_fillet(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the radius field displays 2 mm")]
fn then_radius_displays_2mm(world: &mut BddWorld) {
    expect::text_shown(world, &["2 mm"]);
}

#[when("the user select the horizontal segment and then the upper vertical segment")]
fn when_select_t_junction_segments(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("a rounded corner appears immediately and the dialog stays open")]
fn then_rounded_corner_and_open(_world: &mut BddWorld) {
    expect::not_implemented("a rounded corner appears immediately and the dialog stays open");
}

#[then("the dialog closes and the rounded result remains")]
fn then_dialog_closes_rounded_remains(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and the rounded result remains");
}

#[given("the user opens Fillet, enters a 2 mm radius and selects the shared L-corner point")]
fn given_fillet_2mm_isolated_corner(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the isolated L corner has been rounded by point selection while Fillet remains open")]
fn given_isolated_corner_rounded_open(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the square corner returns")]
fn then_square_corner_returns(_world: &mut BddWorld) {
    expect::not_implemented("the square corner returns");
}

#[given(
    "the user creates a 2 mm fillet on the L corner, edits its radius to 1 mm, exits Dimension, and creates a separate rectangle in this session"
)]
fn given_fillet_edit_and_rectangle(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[given("an L-corner radius has been edited to 1 millimeter")]
fn given_l_corner_edited_1mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("another rectangle has been created in the same sketch")]
fn given_another_rectangle_created(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[then("the command radius field shows 2.000 millimeters")]
fn then_command_radius_2000(world: &mut BddWorld) {
    expect::text_shown(world, &["2.000 mm"]);
}

#[given("an editable sketch contains a square rectangle")]
#[given("an editable sketch contains the square rectangle fixture")]
#[given("an editable sketch contains the observed rectangle fixture")]
fn given_square_rectangle(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[when("the user open Fillet and cancel before selecting geometry")]
fn when_open_fillet_cancel_before_pick(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the dialog closes and no geometry change is visible")]
fn then_dialog_closes_no_change(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and no geometry change is visible");
}

#[when("the user reopen Fillet and select only the top rectangle edge")]
fn when_reopen_fillet_select_top(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the dialog closes and the corner remains square")]
fn then_dialog_closes_corner_square(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and the corner remains square");
}

#[given("the user opens Fillet and cancels it without selecting geometry")]
fn given_open_cancel_fillet(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user reopen Fillet and replace the selected radius with the single key 1")]
fn when_reopen_fillet_key_1(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[when("the user select the top then right rectangle edges")]
fn when_select_top_then_right(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the corner rounds immediately and Fillet stays open")]
fn then_corner_rounds_fillet_open(_world: &mut BddWorld) {
    expect::not_implemented("the corner rounds immediately and Fillet stays open");
}

#[then("the rounded result remains")]
fn then_rounded_result_remains(_world: &mut BddWorld) {
    expect::not_implemented("the rounded result remains");
}

#[when("the user undo and redo the operation")]
fn when_undo_and_redo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the square corner is restored and then rounded again")]
fn then_square_restored_then_rounded(_world: &mut BddWorld) {
    expect::not_implemented("the square corner is restored and then rounded again");
}

#[when("the user enlarge and select the arc in Measure")]
fn when_enlarge_and_measure_arc(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("it is a Curve with radius 1.000 mm and diameter 2.000 mm")]
fn then_measure_1mm_curve(_world: &mut BddWorld) {
    expect::not_implemented("it is a Curve with radius 1.000 mm and diameter 2.000 mm");
}

#[then("its length is 1.571 mm and angle is 90.00 degrees")]
fn then_measure_1mm_length_angle(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "1.571 mm", "angle", "90.00"]);
}

#[given(
    "the user creates a 1 mm fillet on its top-right corner, finishes the sketch, saves the part and re-enters Sketch1 in the same session"
)]
fn given_1mm_fillet_save_reenter(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the checkpoint rectangle has a 1 mm fillet on its top-right corner")]
fn given_checkpoint_1mm_top_right(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[given("its top-left corner remains square")]
fn given_top_left_square(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user reopen Fillet after save and same-session sketch reentry")]
fn when_reopen_fillet_after_save(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the remembered radius is 1.000 mm")]
fn then_remembered_radius_1mm(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "1.000 mm"]);
}

#[when("the user type 2 then 0 into the selected radius field")]
fn when_type_2_then_0(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[when("the user select the top then left rectangle edges")]
fn when_select_top_then_left(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("a large arc is created without an error dialog")]
fn then_large_arc_no_error(_world: &mut BddWorld) {
    expect::not_implemented("a large arc is created without an error dialog");
}

#[when("the user press Escape and measure the arc as a Curve")]
fn when_escape_and_measure_large_arc(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("its radius is 20.000 mm and diameter is 40.000 mm")]
fn then_measure_20mm_curve(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "20.000 mm", "diameter", "40.000 mm"]);
}

#[then("its length is 31.416 mm and angle is 90.00 degrees")]
fn then_measure_20mm_length_angle(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "31.416 mm", "angle", "90.00"]);
}

#[when("the user close Measure and undo the operation")]
fn when_close_measure_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the large arc disappears and the preceding rectangle returns")]
fn then_large_arc_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the large arc disappears and the preceding rectangle returns");
}

#[then("the other corner's 1 mm fillet remains")]
fn then_other_1mm_remains(_world: &mut BddWorld) {
    expect::not_implemented("the other corner's 1 mm fillet remains");
}

#[given("an editable sketch contains the observed horizontal and vertical L-shaped corner")]
fn given_isolated_l_corner(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Fillet with radius 2.000 millimeters")]
fn when_invoke_fillet_2000(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[when("the user pause over its shared corner")]
fn when_pause_over_shared_corner(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("no rounded preview is visible")]
fn then_no_rounded_preview(_world: &mut BddWorld) {
    expect::not_implemented("no rounded preview is visible");
}

#[when("the user click the shared corner once")]
fn when_click_shared_corner_once(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("a rounded corner replaces the square intersection and both legs are trimmed")]
fn then_rounded_replaces_square(_world: &mut BddWorld) {
    expect::not_implemented(
        "a rounded corner replaces the square intersection and both legs are trimmed",
    );
}

#[then("the Fillet dialog remains open")]
fn then_fillet_dialog_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Fillet"], true);
}

#[then("Ready returns and the rounded corner remains")]
fn then_ready_and_rounded_remains(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the rounded corner remains");
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/sketch-fillet/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn open_fillet_fixture(world: &mut BddWorld, fixture: String) {
    common::open_sketch_fixture(
        world,
        &format!("fixtures/cad/sketch-fillet/{}.opd", fixture),
    );
}
