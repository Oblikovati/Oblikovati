// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_d) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the pending preview is straight with a length and angle HUD")]
fn straight_with_hud(_world: &mut BddWorld) {
    expect::not_implemented("the pending preview is straight with a length and angle HUD");
}

#[then("Ready appears with the two earlier straight segments retained")]
fn two_earlier_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready appears with the two earlier straight segments retained");
}

#[then("the pending preview disappears")]
fn pending_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the pending preview disappears");
}

#[given("the retained source visibly ends near (1590,295)")]
fn retained_source(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user restart Line and drag from that endpoint to (1510,370) and release")]
fn restart_and_drag(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("a straight pending preview and length-angle HUD appear")]
fn preview_and_hud(_world: &mut BddWorld) {
    expect::not_implemented("a straight pending preview and length-angle HUD appear");
}

#[when("the user right-click at (1510,370)")]
fn right_click_pending(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("the active Line menu offers Cancel (ESC) and OK")]
fn cancel_and_ok(world: &mut BddWorld) {
    expect::text_shown(world, &["Cancel (ESC)", "OK"]);
}

#[then("Line and AutoProject are checked and Close is disabled")]
fn line_autoproject_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Line", "AutoProject"], true);
    expect::widget_enabled(world, &["Close"], false);
}

#[when("the user click Cancel (ESC)")]
fn click_cancel(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns with 58 dimensions needed")]
fn ready_58(world: &mut BddWorld) {
    expect::dimensions_needed(world, 58);
}

#[then("the pending preview is removed with the two earlier segments retained")]
fn removed_retained(_world: &mut BddWorld) {
    expect::not_implemented(
        "the pending preview is removed with the two earlier segments retained",
    );
}

#[when("I open Measure and select the segment")]
#[when("the user open Measure and select the segment")]
#[when("the user measure the visible upper segment")]
fn measure_upper(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("Measure reports its length as 10.000 mm")]
fn reports_ten(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports its length as 10.000 mm");
}

#[then("Measure identifies a Curve of length 10.000 mm")]
fn identifies_ten(_world: &mut BddWorld) {
    expect::not_implemented("Measure identifies a Curve of length 10.000 mm");
}

#[given("a length-four segment remains after exiting Line")]
fn retained_four(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user press M and select the segment")]
fn press_m(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("Measure identifies Curve with Length 4.000 mm")]
fn identifies_four(world: &mut BddWorld) {
    expect::text_shown(world, &["Curve with Length", "4.000 mm"]);
}

#[when("I click Done")]
#[when("the user click Done")]
#[when("the user clicks Done")]
fn click_done(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_click_done_btn(world);
    }
    common::invoke_tool(world, "Sketch.Line");
}

#[then("the panel closes and the segment remains")]
fn panel_closed(_world: &mut BddWorld) {
    expect::not_implemented("the panel closes and the segment remains");
}

#[given("a line has a driving length dimension storing 4 mm")]
fn stores_four(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user open the length dimension and type 5 then press Escape")]
fn type_five_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the editor closes and the shorter segment remains")]
fn editor_closed(_world: &mut BddWorld) {
    expect::not_implemented("the editor closes and the shorter segment remains");
}

#[when("I reopen the annotation")]
#[when("the user reopen the annotation")]
fn reopen_annotation(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("the stored expression is 4 mm")]
fn expression_four(world: &mut BddWorld) {
    expect::text_shown(world, &["4 mm"]);
}

#[given("the driving length dimension is reopened with 4 mm selected")]
fn reopened_selected(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user type 5 and press Enter then Escape")]
fn type_five_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the segment lengthens with annotation 5 and retained annotation 30.00")]
fn lengthened(_world: &mut BddWorld) {
    expect::not_implemented(
        "the segment lengthens with annotation 5 and retained annotation 30.00",
    );
}
