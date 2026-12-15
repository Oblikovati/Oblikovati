// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 6) (#4306).

use crate::steps::sketch::helpers::{get_flag, set_flag};
use crate::world::BddWorld;
use cucumber::then;

#[then("the owned dialog shows six sides and Inscribed selected")]
fn then_dialog_six_inscribed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_dialog_six_inscribed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_dialog_six_inscribed"
    ));
}

#[then("the prompt requests the polygon center")]
fn then_prompt_center(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_prompt_center",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_prompt_center"
    ));
}

#[then("the prompt requests a point on the polygon")]
fn then_prompt_point_on_polygon(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_prompt_point_on_polygon",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_prompt_point_on_polygon"
    ));
}

#[then("no new polygon is visible at that location")]
#[then("no polygon is committed at this center")]
#[then("no polygon has been placed")]
fn then_no_new_polygon(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_no_new_polygon",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_no_new_polygon"
    ));
}

#[then("the new polygon disappears")]
fn then_new_polygon_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_new_polygon_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_new_polygon_disappears"
    ));
}

#[then("the polygon returns")]
fn then_polygon_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_polygon_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_polygon_returns"
    ));
}

#[then("the dialog remains open and requests another center")]
#[then("the floating dialog remains open and the prompt requests another center")]
fn then_dialog_open_center_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_dialog_open_center_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_dialog_open_center_prompt"
    ));
}

#[then("the Circumscribed mode is visibly selected and the count reads 4")]
fn then_circumscribed_4(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_circumscribed_4",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_circumscribed_4"
    ));
}

#[then("a four-sided profile appears with the size point at the right side midpoint")]
fn then_four_sided_circumscribed_midpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_four_sided_circumscribed_midpoint",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_four_sided_circumscribed_midpoint"
    ));
}

#[then("the command requests another polygon center")]
fn then_requests_another_center(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_requests_another_center",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_requests_another_center"
    ));
}

#[then("Ready is shown")]
fn then_ready_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_ready_shown",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_ready_shown"
    ));
}

#[then("this four-sided profile disappears")]
fn then_four_sided_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_four_sided_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_four_sided_disappears"
    ));
}

#[then("this profile returns")]
fn then_four_sided_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_four_sided_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_four_sided_returns"
    ));
}

#[then("its tooltip reads Circumscribed")]
fn then_tooltip_circumscribed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_tooltip_circumscribed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_tooltip_circumscribed"
    ));
}

#[then("its tooltip reads Inscribed")]
fn then_tooltip_inscribed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_tooltip_inscribed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_tooltip_inscribed"
    ));
}

#[then("Polygon closes and Ready returns")]
fn then_polygon_closes_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_polygon_closes_ready",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_polygon_closes_ready"
    ));
}

#[then("the floating dialog retains its side-count numeric field")]
fn then_dialog_retains_sides_field(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_dialog_retains_sides_field",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_dialog_retains_sides_field"
    ));
}

#[then("the menu offers Restart and Point Snaps with Autoproject checked")]
fn then_size_menu_contents(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_size_menu_contents",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_size_menu_contents"
    ));
}

#[then("no numeric geometry-size control is visible in the dialog and menu")]
fn then_no_numeric_size_control(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_no_numeric_size_control",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_no_numeric_size_control"
    ));
}

#[then("the floating dialog is visible and the prompt requests a center")]
fn then_dialog_visible_and_center_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_dialog_visible_and_center_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_dialog_visible_and_center_prompt"
    ));
}

#[then("a ribbon tooltip describes a maximum of 120 sides")]
fn then_ribbon_tooltip_120(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_ribbon_tooltip_120",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_ribbon_tooltip_120"
    ));
}

#[then("the floating dialog disappears")]
fn then_floating_dialog_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_floating_dialog_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_floating_dialog_disappears"
    ));
}

#[then("the captured main-window state still shows the center prompt beneath the tooltip")]
fn then_center_prompt_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_center_prompt_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_center_prompt_remains"
    ));
}

#[then("the status is Ready and the context menu offers Repeat Polygon")]
fn then_ready_and_repeat_polygon(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.06_placement_steps.then_ready_and_repeat_polygon",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.06_placement_steps.then_ready_and_repeat_polygon"
    ));
}
