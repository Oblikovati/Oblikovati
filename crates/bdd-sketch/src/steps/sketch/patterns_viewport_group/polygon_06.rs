// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 6) (#4306).

use super::polygon_tool;
use crate::steps::expect;
use crate::steps::sketch::{panel_checks, trace};
use crate::world::BddWorld;
use cucumber::then;

#[then("the owned dialog shows six sides and Inscribed selected")]
fn then_dialog_six_inscribed(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], true);
    panel_checks::number_is(world, "Sides", 6.0);
    expect::widget_checked(world, &["Circumscribed"], false);
}

#[then("the prompt requests the polygon center")]
fn then_prompt_center(world: &mut BddWorld) {
    expect::status(world, &["center"]);
}

#[then("the prompt requests a point on the polygon")]
fn then_prompt_point_on_polygon(world: &mut BddWorld) {
    expect::status(world, &["point on polygon"]);
}

#[then("no new polygon is visible at that location")]
#[then("no polygon is committed at this center")]
#[then("no polygon has been placed")]
fn then_no_new_polygon(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the new polygon disappears")]
fn then_new_polygon_disappears(world: &mut BddWorld) {
    trace::went_away(world);
}

#[then("the polygon returns")]
fn then_polygon_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[then("the dialog remains open and requests another center")]
#[then("the floating dialog remains open and the prompt requests another center")]
fn then_dialog_open_center_prompt(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], true);
    expect::status(world, &["center"]);
}

#[then("the Circumscribed mode is visibly selected and the count reads 4")]
fn then_circumscribed_4(world: &mut BddWorld) {
    expect::widget_checked(world, &["Circumscribed"], true);
    panel_checks::number_is(world, "Sides", 4.0);
}

#[then("a four-sided profile appears with the size point at the right side midpoint")]
fn then_four_sided_circumscribed_midpoint(world: &mut BddWorld) {
    trace::has_new(world, "line", 4);
    let [_, size] = polygon_tool::places(world);
    trace::has_line_middle(world, size);
}

#[then("the command requests another polygon center")]
fn then_requests_another_center(world: &mut BddWorld) {
    expect::status(world, &["center"]);
}

#[then("Ready is shown")]
fn then_ready_shown(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("this four-sided profile disappears")]
fn then_four_sided_disappears(world: &mut BddWorld) {
    trace::went_away(world);
}

#[then("this profile returns")]
fn then_four_sided_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[then("its tooltip reads Circumscribed")]
fn then_tooltip_circumscribed(world: &mut BddWorld) {
    expect::text_shown(world, &["Circumscribed"]);
}

#[then("its tooltip reads Inscribed")]
fn then_tooltip_inscribed(world: &mut BddWorld) {
    expect::text_shown(world, &["Inscribed"]);
}

#[then("Polygon closes and Ready returns")]
fn then_polygon_closes_ready(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], false);
    expect::status(world, &["Ready"]);
}

#[then("the floating dialog retains its side-count numeric field")]
fn then_dialog_retains_sides_field(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], true);
    expect::field_enabled(world, "Sides", true);
}

#[then("the menu offers Restart and Point Snaps with Autoproject checked")]
fn then_size_menu_contents(world: &mut BddWorld) {
    expect::text_shown(world, &["Restart", "Point Snaps"]);
    expect::widget_checked(world, &["Autoproject"], true);
}

#[then("no numeric geometry-size control is visible in the dialog and menu")]
fn then_no_numeric_size_control(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], true);
    expect::text_absent(world, &["Radius"]);
}

#[then("the floating dialog is visible and the prompt requests a center")]
fn then_dialog_visible_and_center_prompt(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], true);
    expect::status(world, &["center"]);
}

#[then("a ribbon tooltip describes a maximum of 120 sides")]
fn then_ribbon_tooltip_120(world: &mut BddWorld) {
    expect::text_shown(world, &["120 sides"]);
}

#[then("the floating dialog disappears")]
fn then_floating_dialog_disappears(world: &mut BddWorld) {
    expect::panel_open(world, &["Polygon"], false);
}

#[then("the captured main-window state still shows the center prompt beneath the tooltip")]
fn then_center_prompt_remains(world: &mut BddWorld) {
    expect::status(world, &["center"]);
}

#[then("the status is Ready and the context menu offers Repeat Polygon")]
fn then_ready_and_repeat_polygon(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::text_shown(world, &["Repeat Polygon"]);
}
