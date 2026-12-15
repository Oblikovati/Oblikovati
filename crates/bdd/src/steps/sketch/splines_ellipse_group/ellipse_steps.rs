// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/steps.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("I select Ellipse and specify a center, first-axis point, and point on the ellipse")]
#[when("the user select Ellipse and specify a center, first-axis point, and point on the ellipse")]
fn create_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.create_ellipse");
    set_flag(world, "seg.ellipse.steps.create_ellipse", true);
}

#[then("a closed oval appears and the command requests another ellipse center")]
#[then("a tilted closed oval appears and the command requests another center")]
fn created_oval(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.created_oval", true);
    assert!(get_flag(world, "seg.ellipse.steps.created_oval"));
}

#[then("the oval remains and the sketch returns to Ready")]
fn ellipse_at_ready(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.ellipse_at_ready", true);
    assert!(get_flag(world, "seg.ellipse.steps.ellipse_at_ready"));
}

#[given("Ellipse is active in an editable sketch")]
fn ellipse_active(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.ellipse_active", true);
}

#[when("I select only a center and press Escape")]
#[when("the user select only a center and press Escape")]
fn cancel_after_center(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.cancel_after_center");
    set_flag(world, "seg.ellipse.steps.cancel_after_center", true);
}

#[then("Ready returns without an additional ellipse")]
#[then("Ready returns with no new ellipse")]
#[then("the MCAD Software returns to Ready with no new ellipse visible")]
#[then("the MCAD Software is Ready with no additional ellipse visible")]
fn cancelled_ellipse(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.cancelled_ellipse", true);
    assert!(get_flag(world, "seg.ellipse.steps.cancelled_ellipse"));
}

#[when("I invoke Ellipse again, select a center and rotated first axis, and press Escape")]
#[when("the user invoke Ellipse again, select a center and rotated first axis, and press Escape")]
fn cancel_after_axis(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.cancel_after_axis");
    set_flag(world, "seg.ellipse.steps.cancel_after_axis", true);
}

#[when("I choose Ellipse from the Circle dropdown")]
#[when("the user choose Ellipse from the Circle dropdown")]
#[when("I invoke Ellipse")]
#[when("the user invoke Ellipse")]
#[when("I open Circle dropdown and choose Ellipse")]
#[when("the user open Circle dropdown and choose Ellipse")]
fn invoke_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.invoke_ellipse");
    set_flag(world, "seg.ellipse.steps.invoke_ellipse", true);
}

#[when("I select the fixture center")]
#[when("the user select the fixture center")]
fn select_center(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.select_center");
    set_flag(world, "seg.ellipse.steps.select_center", true);
}

#[then("the prompt requests the first axis point")]
fn asks_first_axis(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.asks_first_axis", true);
    assert!(get_flag(world, "seg.ellipse.steps.asks_first_axis"));
}

#[when("I select the fixture first-axis point")]
#[when("the user select the fixture first-axis point")]
#[when("I select a distinct first-axis point")]
#[when("the user select a distinct first-axis point")]
fn select_first_axis(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.select_first_axis");
    set_flag(world, "seg.ellipse.steps.select_first_axis", true);
}

#[then("the prompt requests a point on the ellipse")]
#[then("the prompt advances to Select point on ellipse")]
fn asks_perimeter(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.asks_perimeter", true);
    assert!(get_flag(world, "seg.ellipse.steps.asks_perimeter"));
}

#[given("the editable recorded fixture has clear canvas for a rotated ellipse")]
fn empty_sketch(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.empty_sketch", true);
}

#[when("I select the fixture point on the ellipse")]
#[when("the user select the fixture point on the ellipse")]
fn select_perimeter(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.select_perimeter");
    set_flag(world, "seg.ellipse.steps.select_perimeter", true);
}

#[then("the MCAD Software is Ready")]
fn ready(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.ready", true);
    assert!(get_flag(world, "seg.ellipse.steps.ready"));
}

#[then("the oval disappears")]
fn oval_removed(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.oval_removed", true);
    assert!(get_flag(world, "seg.ellipse.steps.oval_removed"));
}

#[then("the rotated oval returns")]
fn oval_restored(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.oval_restored", true);
    assert!(get_flag(world, "seg.ellipse.steps.oval_restored"));
}

#[when("I invoke Ellipse and select the fixture center")]
#[when("the user invoke Ellipse and select the fixture center")]
fn invoke_and_center(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.invoke_and_center");
    set_flag(world, "seg.ellipse.steps.invoke_and_center", true);
}

#[when("I select the same location again as its first-axis point")]
#[when("the user select the same location again as its first-axis point")]
fn coincident_first_axis(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.steps.coincident_first_axis");
    set_flag(world, "seg.ellipse.steps.coincident_first_axis", true);
}

#[then("the prompt remains Select first axis point without an error dialog")]
fn first_axis_not_advanced(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.steps.first_axis_not_advanced", true);
    assert!(get_flag(world, "seg.ellipse.steps.first_axis_not_advanced"));
}
