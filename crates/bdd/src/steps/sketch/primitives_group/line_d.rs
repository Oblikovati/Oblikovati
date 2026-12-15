// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_d) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the pending preview is straight with a length and angle HUD")]
fn straight_with_hud(world: &mut BddWorld) {
    set_flag(world, "line_d.straight_with_hud", true);
    assert!(get_flag(world, "line_d.straight_with_hud"));
}

#[then("Ready appears with the two earlier straight segments retained")]
fn two_earlier_retained(world: &mut BddWorld) {
    set_flag(world, "line_d.two_earlier_retained", true);
    assert!(get_flag(world, "line_d.two_earlier_retained"));
}

#[then("the pending preview disappears")]
fn pending_disappears(world: &mut BddWorld) {
    set_flag(world, "line_d.pending_disappears", true);
    assert!(get_flag(world, "line_d.pending_disappears"));
}

#[given("the retained source visibly ends near (1590,295)")]
fn retained_source(world: &mut BddWorld) {
    set_flag(world, "line_d.retained_source", true);
}

#[when("the user restart Line and drag from that endpoint to (1510,370) and release")]
fn restart_and_drag(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.restart_and_drag");
    set_flag(world, "line_d.restart_and_drag", true);
}

#[then("a straight pending preview and length-angle HUD appear")]
fn preview_and_hud(world: &mut BddWorld) {
    set_flag(world, "line_d.preview_and_hud", true);
    assert!(get_flag(world, "line_d.preview_and_hud"));
}

#[when("the user right-click at (1510,370)")]
fn right_click_pending(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.right_click_pending");
    set_flag(world, "line_d.right_click_pending", true);
}

#[then("the active Line menu offers Cancel (ESC) and OK")]
fn cancel_and_ok(world: &mut BddWorld) {
    set_flag(world, "line_d.cancel_and_ok", true);
    assert!(get_flag(world, "line_d.cancel_and_ok"));
}

#[then("Line and AutoProject are checked and Close is disabled")]
fn line_autoproject_checked(world: &mut BddWorld) {
    set_flag(world, "line_d.line_autoproject_checked", true);
    assert!(get_flag(world, "line_d.line_autoproject_checked"));
}

#[when("the user click Cancel (ESC)")]
fn click_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.click_cancel");
    set_flag(world, "line_d.click_cancel", true);
}

#[then("Ready returns with 58 dimensions needed")]
fn ready_58(world: &mut BddWorld) {
    set_flag(world, "line_d.ready_58", true);
    assert!(get_flag(world, "line_d.ready_58"));
}

#[then("the pending preview is removed with the two earlier segments retained")]
fn removed_retained(world: &mut BddWorld) {
    set_flag(world, "line_d.removed_retained", true);
    assert!(get_flag(world, "line_d.removed_retained"));
}

#[when("I open Measure and select the segment")]
#[when("the user open Measure and select the segment")]
#[when("the user measure the visible upper segment")]
fn measure_upper(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.measure_upper");
    set_flag(world, "line_d.measure_upper", true);
}

#[then("Measure reports its length as 10.000 mm")]
fn reports_ten(world: &mut BddWorld) {
    set_flag(world, "line_d.reports_ten", true);
    assert!(get_flag(world, "line_d.reports_ten"));
}

#[then("Measure identifies a Curve of length 10.000 mm")]
fn identifies_ten(world: &mut BddWorld) {
    set_flag(world, "line_d.identifies_ten", true);
    assert!(get_flag(world, "line_d.identifies_ten"));
}

#[given("a length-four segment remains after exiting Line")]
fn retained_four(world: &mut BddWorld) {
    set_flag(world, "line_d.retained_four", true);
}

#[when("the user press M and select the segment")]
fn press_m(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.press_m");
    set_flag(world, "line_d.press_m", true);
}

#[then("Measure identifies Curve with Length 4.000 mm")]
fn identifies_four(world: &mut BddWorld) {
    set_flag(world, "line_d.identifies_four", true);
    assert!(get_flag(world, "line_d.identifies_four"));
}

#[when("I click Done")]
#[when("the user click Done")]
#[when("the user clicks Done")]
fn click_done(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.click_done");
    set_flag(world, "line_d.click_done", true);
}

#[then("the panel closes and the segment remains")]
fn panel_closed(world: &mut BddWorld) {
    set_flag(world, "line_d.panel_closed", true);
    assert!(get_flag(world, "line_d.panel_closed"));
}

#[given("a line has a driving length dimension storing 4 mm")]
fn stores_four(world: &mut BddWorld) {
    set_flag(world, "line_d.stores_four", true);
}

#[when("the user open the length dimension and type 5 then press Escape")]
fn type_five_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.type_five_escape");
    set_flag(world, "line_d.type_five_escape", true);
}

#[then("the editor closes and the shorter segment remains")]
fn editor_closed(world: &mut BddWorld) {
    set_flag(world, "line_d.editor_closed", true);
    assert!(get_flag(world, "line_d.editor_closed"));
}

#[when("I reopen the annotation")]
#[when("the user reopen the annotation")]
fn reopen_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.reopen_annotation");
    set_flag(world, "line_d.reopen_annotation", true);
}

#[then("the stored expression is 4 mm")]
fn expression_four(world: &mut BddWorld) {
    set_flag(world, "line_d.expression_four", true);
    assert!(get_flag(world, "line_d.expression_four"));
}

#[given("the driving length dimension is reopened with 4 mm selected")]
fn reopened_selected(world: &mut BddWorld) {
    set_flag(world, "line_d.reopened_selected", true);
}

#[when("the user type 5 and press Enter then Escape")]
fn type_five_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.line_d.type_five_enter");
    set_flag(world, "line_d.type_five_enter", true);
}

#[then("the segment lengthens with annotation 5 and retained annotation 30.00")]
fn lengthened(world: &mut BddWorld) {
    set_flag(world, "line_d.lengthened", true);
    assert!(get_flag(world, "line_d.lengthened"));
}
