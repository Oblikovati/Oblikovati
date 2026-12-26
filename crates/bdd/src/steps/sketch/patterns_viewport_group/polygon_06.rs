// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 6) (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("the owned dialog shows six sides and Inscribed selected")]
fn then_dialog_six_inscribed(_world: &mut BddWorld) {
    expect::not_implemented("the owned dialog shows six sides and Inscribed selected");
}

#[then("the prompt requests the polygon center")]
fn then_prompt_center(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests the polygon center");
}

#[then("the prompt requests a point on the polygon")]
fn then_prompt_point_on_polygon(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests a point on the polygon");
}

#[then("no new polygon is visible at that location")]
#[then("no polygon is committed at this center")]
#[then("no polygon has been placed")]
fn then_no_new_polygon(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the new polygon disappears")]
fn then_new_polygon_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the new polygon disappears");
}

#[then("the polygon returns")]
fn then_polygon_returns(_world: &mut BddWorld) {
    expect::not_implemented("the polygon returns");
}

#[then("the dialog remains open and requests another center")]
#[then("the floating dialog remains open and the prompt requests another center")]
fn then_dialog_open_center_prompt(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Circumscribed mode is visibly selected and the count reads 4")]
fn then_circumscribed_4(_world: &mut BddWorld) {
    expect::not_implemented("the Circumscribed mode is visibly selected and the count reads 4");
}

#[then("a four-sided profile appears with the size point at the right side midpoint")]
fn then_four_sided_circumscribed_midpoint(_world: &mut BddWorld) {
    expect::not_implemented(
        "a four-sided profile appears with the size point at the right side midpoint",
    );
}

#[then("the command requests another polygon center")]
fn then_requests_another_center(_world: &mut BddWorld) {
    expect::not_implemented("the command requests another polygon center");
}

#[then("Ready is shown")]
fn then_ready_shown(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("this four-sided profile disappears")]
fn then_four_sided_disappears(_world: &mut BddWorld) {
    expect::not_implemented("this four-sided profile disappears");
}

#[then("this profile returns")]
fn then_four_sided_returns(_world: &mut BddWorld) {
    expect::not_implemented("this profile returns");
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
fn then_dialog_retains_sides_field(_world: &mut BddWorld) {
    expect::not_implemented("the floating dialog retains its side-count numeric field");
}

#[then("the menu offers Restart and Point Snaps with Autoproject checked")]
fn then_size_menu_contents(_world: &mut BddWorld) {
    expect::not_implemented("the menu offers Restart and Point Snaps with Autoproject checked");
}

#[then("no numeric geometry-size control is visible in the dialog and menu")]
fn then_no_numeric_size_control(_world: &mut BddWorld) {
    expect::not_implemented("no numeric geometry-size control is visible in the dialog and menu");
}

#[then("the floating dialog is visible and the prompt requests a center")]
fn then_dialog_visible_and_center_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the floating dialog is visible and the prompt requests a center");
}

#[then("a ribbon tooltip describes a maximum of 120 sides")]
fn then_ribbon_tooltip_120(_world: &mut BddWorld) {
    expect::not_implemented("a ribbon tooltip describes a maximum of 120 sides");
}

#[then("the floating dialog disappears")]
fn then_floating_dialog_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the floating dialog disappears");
}

#[then("the captured main-window state still shows the center prompt beneath the tooltip")]
fn then_center_prompt_remains(_world: &mut BddWorld) {
    expect::not_implemented(
        "the captured main-window state still shows the center prompt beneath the tooltip",
    );
}

#[then("the status is Ready and the context menu offers Repeat Polygon")]
fn then_ready_and_repeat_polygon(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::text_shown(world, &["Repeat Polygon"]);
}
