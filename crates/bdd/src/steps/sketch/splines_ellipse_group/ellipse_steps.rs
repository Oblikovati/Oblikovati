// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/steps.rs`, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Ellipse and specify a center, first-axis point, and point on the ellipse")]
#[when("the user select Ellipse and specify a center, first-axis point, and point on the ellipse")]
fn create_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("a closed oval appears and the command requests another ellipse center")]
#[then("a tilted closed oval appears and the command requests another center")]
fn created_oval(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the oval remains and the sketch returns to Ready")]
fn ellipse_at_ready(_world: &mut BddWorld) {
    expect::not_implemented("the oval remains and the sketch returns to Ready");
}

#[given("Ellipse is active in an editable sketch")]
fn ellipse_active(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("I select only a center and press Escape")]
#[when("the user select only a center and press Escape")]
fn cancel_after_center(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns without an additional ellipse")]
#[then("Ready returns with no new ellipse")]
#[then("the MCAD Software returns to Ready with no new ellipse visible")]
#[then("the MCAD Software is Ready with no additional ellipse visible")]
fn cancelled_ellipse(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I invoke Ellipse again, select a center and rotated first axis, and press Escape")]
#[when("the user invoke Ellipse again, select a center and rotated first axis, and press Escape")]
fn cancel_after_axis(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("I choose Ellipse from the Circle dropdown")]
#[when("the user choose Ellipse from the Circle dropdown")]
#[when("I invoke Ellipse")]
#[when("the user invoke Ellipse")]
#[when("I open Circle dropdown and choose Ellipse")]
#[when("the user open Circle dropdown and choose Ellipse")]
fn invoke_ellipse(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Ellipse");
}

#[when("I select the fixture center")]
#[when("the user select the fixture center")]
fn select_center(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("the prompt requests the first axis point")]
fn asks_first_axis(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests the first axis point");
}

#[when("I select the fixture first-axis point")]
#[when("the user select the fixture first-axis point")]
#[when("I select a distinct first-axis point")]
#[when("the user select a distinct first-axis point")]
fn select_first_axis(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("the prompt requests a point on the ellipse")]
fn asks_perimeter(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests a point on the ellipse");
}

#[then("the prompt advances to Select point on ellipse")]
fn asks_perimeter_2(world: &mut BddWorld) {
    expect::status(world, &["Select point on ellipse"]);
}

#[given("the editable recorded fixture has clear canvas for a rotated ellipse")]
fn empty_sketch(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("I select the fixture point on the ellipse")]
#[when("the user select the fixture point on the ellipse")]
fn select_perimeter(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("the MCAD Software is Ready")]
fn ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the oval disappears")]
fn oval_removed(_world: &mut BddWorld) {
    expect::not_implemented("the oval disappears");
}

#[then("the rotated oval returns")]
fn oval_restored(_world: &mut BddWorld) {
    expect::not_implemented("the rotated oval returns");
}

#[when("I invoke Ellipse and select the fixture center")]
#[when("the user invoke Ellipse and select the fixture center")]
fn invoke_and_center(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("I select the same location again as its first-axis point")]
#[when("the user select the same location again as its first-axis point")]
fn coincident_first_axis(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("the prompt remains Select first axis point without an error dialog")]
fn first_axis_not_advanced(world: &mut BddWorld) {
    expect::status(world, &["Select first axis point without an error dialog"]);
}
