// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Thicken scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use oblikovati_model::feature::{
    freeform::{FreeformThickenDirection, FreeformThickenType},
    work_axis::WorkAxisReference,
};
use setup::{
    THICKEN_WINDOW, assert_thicken_preview_ready, click_thicken_control,
    count_blue_preview_triangles, create_default_plane_in_freeform, expand_origin_and_click,
    open_thicken_command, select_freeform_plane_body,
};

#[given("the user creates a default Plane on XY Plane and enters Freeform editing")]
fn given_creates_default_plane_and_enters_freeform(world: &mut ApplicationWorld) {
    create_default_plane_in_freeform(world);
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context after creating default Plane"
    );
}

#[when("the user chooses Thicken")]
fn when_user_chooses_thicken(world: &mut ApplicationWorld) {
    open_thicken_command(world);
}

#[then("the dialog requests a body")]
fn then_dialog_requests_a_body(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(THICKEN_WINDOW));
    assert!(
        text.contains("SelectBody"),
        "expected Select Body prompt in Thicken dialog, saw {text}"
    );
}

#[then("Sharp type, 2.5 mm thickness, and Normal direction are selected")]
fn then_defaults_are_selected(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(THICKEN_WINDOW));
    assert!(
        text.contains("Sharp"),
        "expected Sharp type in Thicken dialog, saw {text}"
    );
    assert!(
        text.contains("2.5mm"),
        "expected 2.5 mm thickness in Thicken dialog, saw {text}"
    );
    assert!(
        text.contains("Normal"),
        "expected Normal direction in Thicken dialog, saw {text}"
    );
    assert!(
        !text.contains("SelectAxis"),
        "expected Axis selector hidden when Normal direction is selected, saw {text}"
    );
}

#[given("Thicken is open")]
fn given_thicken_is_open(world: &mut ApplicationWorld) {
    open_thicken_command(world);
}

#[when("the user selects the current freeform body")]
fn when_selects_current_freeform_body(world: &mut ApplicationWorld) {
    select_freeform_plane_body(world);
}

#[then("a preview appears and OK is enabled")]
fn then_preview_appears_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_thicken_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_blue_preview_triangles(world) >= 12,
        "expected blue Freeform Thicken preview triangles"
    );
}

#[when("the user chooses Axis direction")]
fn when_chooses_axis_direction(world: &mut ApplicationWorld) {
    click_thicken_control(world, "Axis");
}

#[then("an Axis selector appears")]
fn then_axis_selector_appears(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(THICKEN_WINDOW));
    assert!(
        text.contains("SelectAxis"),
        "expected Axis selector in Thicken dialog, saw {text}"
    );
}

#[then("OK is disabled until an axis is selected")]
fn then_ok_disabled_until_axis_selected(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled until an axis is selected"
    );
}

#[when("the user selects X Axis and reverses the thickness direction")]
fn when_selects_x_axis_and_reverses(world: &mut ApplicationWorld) {
    expand_origin_and_click(world, "XAxis");
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_thicken_control(world, "Reverse Direction");
    let preview = world
        .state()
        .freeform_thicken_preview
        .expect("expected thicken preview after selecting X Axis and reversing");
    assert_eq!(
        preview.request.direction,
        FreeformThickenDirection::Axis(WorkAxisReference::OriginX)
    );
    assert!(preview.request.reverse, "expected reverse direction active");
}

#[given("the freeform body, X Axis, and thickness direction are set")]
fn given_body_x_axis_and_direction_set(world: &mut ApplicationWorld) {
    open_thicken_command(world);
    select_freeform_plane_body(world);
    click_thicken_control(world, "Axis");
    expand_origin_and_click(world, "XAxis");
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_thicken_control(world, "Reverse Direction");
    assert_thicken_preview_ready(world);
}

#[when("the user clicks OK and then Finish Freeform")]
fn when_clicks_ok_and_finish_freeform(world: &mut ApplicationWorld) {
    click_thicken_control(world, "OK");
    let finish = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(finish));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a thickened solid body is present")]
fn then_thickened_solid_body_present(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        !browser.bodies.is_empty(),
        "expected a thickened solid body in browser after Finish Freeform, saw {:?}",
        browser.bodies
    );
}

#[given("Thicken is reopened before a body is selected")]
fn given_thicken_reopened_before_body_selected(world: &mut ApplicationWorld) {
    open_thicken_command(world);
    click_thicken_control(world, "Cancel");
    open_thicken_command(world);
}

#[when("the user chooses the other Type buttons")]
fn when_chooses_other_type_buttons(world: &mut ApplicationWorld) {
    click_thicken_control(world, FreeformThickenType::Soft.label());
    click_thicken_control(world, FreeformThickenType::NoEdge.label());
}

#[then("the labels show Soft and No Edge")]
fn then_labels_show_soft_and_no_edge(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(THICKEN_WINDOW));
    assert!(
        text.contains("Soft") && text.contains("NoEdge"),
        "expected Soft and No Edge labels in Thicken dialog, saw {text}"
    );
}

#[then("the dialog closes and the form remains in Freeform")]
fn then_dialog_closes_and_remains_in_freeform(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(THICKEN_WINDOW).is_none(),
        "expected Thicken dialog to close on Cancel"
    );
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected form to remain in Freeform editing after Cancel"
    );
    world.expect_text("FinishFreeform");
}
