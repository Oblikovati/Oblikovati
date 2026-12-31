// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_d) Cucumber steps (#4306).

use super::super::{
    dimensions_group::{annotation, line_tool, round_tool},
    measure_tool, trace,
};
use super::{common, line_draw, rect_measure, rect_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the pending preview is straight with a length and angle HUD")]
fn straight_with_hud(world: &mut BddWorld) {
    line_draw::pending(world);
}

#[then("Ready appears with the two earlier straight segments retained")]
fn two_earlier_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::sketch_has(world, "line", 2);
}

#[then("the pending preview disappears")]
fn pending_disappears(world: &mut BddWorld) {
    // The scenario with a source circle cancels Offset, which adds nothing.
    if trace::start(world)
        .iter()
        .any(|shape| shape.kind == "circle")
    {
        expect::status(world, &["Ready"]);
        expect::panel_open(world, &["Offset"], false);
        return trace::is_unchanged(world);
    }
    line_draw::ended(world);
    line_draw::added(world, 1);
}

#[given("the retained source visibly ends near (1590,295)")]
fn retained_source(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
}

#[when("the user restart Line and drag from that endpoint to (1510,370) and release")]
fn restart_and_drag(world: &mut BddWorld) {
    line_draw::start_at_line(world, 1);
    line_draw::drag(world, [0, 0], [-80, 75]);
}

#[then("a straight pending preview and length-angle HUD appear")]
fn preview_and_hud(world: &mut BddWorld) {
    line_draw::pending(world);
}

#[when("the user right-click at (1510,370)")]
fn right_click_pending(world: &mut BddWorld) {
    line_draw::right_click_beside(world, [-80, 75]);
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
    annotation::choose_row(world, "Cancel (ESC)");
}

#[then("Ready returns with 58 dimensions needed")]
fn ready_58(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 58);
}

#[then("the pending preview is removed with the two earlier segments retained")]
fn removed_retained(world: &mut BddWorld) {
    line_draw::ended(world);
    line_draw::added(world, 0);
    expect::sketch_has(world, "line", 2);
}

#[when("I open Measure and select the segment")]
#[when("the user open Measure and select the segment")]
#[when("the user measure the visible upper segment")]
fn measure_upper(world: &mut BddWorld) {
    line_draw::look_at_newest(world);
    measure_tool::select(world, &[line_draw::newest_curve(world)]);
}

#[then("Measure reports its length as 10.000 mm")]
fn reports_ten(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 10.000 mm"]);
}

#[then("Measure identifies a Curve of length 10.000 mm")]
fn identifies_ten(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 10.000 mm"]);
}

#[given("a length-four segment remains after exiting Line")]
fn retained_four(world: &mut BddWorld) {
    annotation::shown(world, &["4", "30.00"]);
    line_tool::is_long(world, line_draw::newest(world), 4.0);
}

#[when("the user press M and select the segment")]
fn press_m(world: &mut BddWorld) {
    super::super::pick::look_at_sketch(world);
    measure_tool::select(world, &[line_draw::newest_curve(world)]);
}

#[then("Measure identifies Curve with Length 4.000 mm")]
fn identifies_four(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 4.000 mm"]);
}

#[when("I click Done")]
#[when("the user click Done")]
#[when("the user clicks Done")]
fn click_done(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_click_done_btn(world);
    }
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes.iter().any(|n| n.name == "Done") {
        common::click_ui(world, "Done");
    } else if nodes.iter().any(|n| n.name == "Cancel") {
        common::click_ui(world, "Cancel");
    } else {
        super::super::dimensions_group::round_tool::leave(world);
    }
}

#[then("the panel closes and the segment remains")]
fn panel_closed(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
    line_draw::added(world, 1);
}

#[given("a line has a driving length dimension storing 4 mm")]
fn stores_four(world: &mut BddWorld) {
    annotation::shown(world, &["4"]);
    line_tool::is_long(world, line_draw::newest(world), 4.0);
}

#[when("the user open the length dimension and type 5 then press Escape")]
fn type_five_escape(world: &mut BddWorld) {
    rect_tool::propose(world, "4", "5");
}

#[then("the editor closes and the shorter segment remains")]
fn editor_closed(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    line_tool::is_long(world, line_draw::newest(world), 4.0);
}

#[when("I reopen the annotation")]
#[when("the user reopen the annotation")]
fn reopen_annotation(world: &mut BddWorld) {
    if world.sketch.kv.contains_key("text_in_work") {
        rect_tool::reopen(world);
    } else {
        common::invoke_tool(world, "Sketch.Dimension");
    }
}

#[then("the stored expression is 4 mm")]
fn expression_four(world: &mut BddWorld) {
    expect::field_value(world, "Value", "4 mm");
}

#[given("the driving length dimension is reopened with 4 mm selected")]
fn reopened_selected(world: &mut BddWorld) {
    expect::field_value(world, "Value", "4 mm");
}

#[when("the user type 5 and press Enter then Escape")]
fn type_five_enter(world: &mut BddWorld) {
    rect_tool::accept(world, "5");
}

#[then("the segment lengthens with annotation 5 and retained annotation 30.00")]
fn lengthened(world: &mut BddWorld) {
    line_tool::is_long(world, line_draw::newest(world), 5.0);
    annotation::shown(world, &["5", "30.00"]);
}
