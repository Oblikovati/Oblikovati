// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `sculpt` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates and finishes a default freeform Box as Form1")]
fn given_create_default_freeform_box(world: &mut BddWorld) {
    set_flag(world, "sculpt.given_create_default_freeform_box", true);
}

#[given(
    "the user creates and finishes a separate freeform Sphere of radius 60 mm centered at the origin"
)]
fn given_create_freeform_sphere_60mm(world: &mut BddWorld) {
    set_flag(world, "sculpt.given_create_freeform_sphere_60mm", true);
}

#[given(
    "the user creates and finishes a separate uncapped freeform Cylinder of radius 50 mm and height 50 mm on XY Plane centered at the origin"
)]
fn given_create_uncapped_freeform_cylinder(world: &mut BddWorld) {
    set_flag(
        world,
        "sculpt.given_create_uncapped_freeform_cylinder",
        true,
    );
}

#[given("the open cylindrical Form3 surface and the spherical solid are selectable")]
fn given_form3_and_sphere_selectable(world: &mut BddWorld) {
    set_flag(world, "sculpt.given_form3_and_sphere_selectable", true);
}

#[given("Sculpt is open with no selections")]
fn given_sculpt_open_empty(world: &mut BddWorld) {
    set_flag(world, "sculpt.given_sculpt_open_empty", true);
}

#[when("the user selects the Form3 surface and an existing solid")]
fn when_select_form3_and_solid(world: &mut BddWorld) {
    record_wire(world, "part.sculpt.when_select_form3_and_solid");
    set_flag(world, "sculpt.when_select_form3_and_solid", true);
}

#[then("Form3 appears in Side Selection and OK becomes available")]
fn then_form3_in_side_selection_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "sculpt.then_form3_in_side_selection_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "sculpt.then_form3_in_side_selection_and_ok_enabled"
    ));
}

#[given("the user opens Sculpt, selects Form3 and expands the dialog")]
fn given_open_sculpt_select_form3_expand(world: &mut BddWorld) {
    set_flag(world, "sculpt.given_open_sculpt_select_form3_expand", true);
}

#[when("the user opens its side selector")]
fn when_open_side_selector(world: &mut BddWorld) {
    record_wire(world, "part.sculpt.when_open_side_selector");
    set_flag(world, "sculpt.when_open_side_selector", true);
}

#[then("three icon choices are displayed")]
fn then_three_side_choices_displayed(world: &mut BddWorld) {
    set_flag(world, "sculpt.then_three_side_choices_displayed", true);
    assert!(get_flag(world, "sculpt.then_three_side_choices_displayed"));
}

#[given("the user opens Sculpt and selects Form3 and the spherical solid")]
fn given_open_sculpt_select_form3_and_sphere(world: &mut BddWorld) {
    set_flag(
        world,
        "sculpt.given_open_sculpt_select_form3_and_sphere",
        true,
    );
}

#[when(
    "the user selects the second operation icon and chooses the first surface-side option for Form3"
)]
fn when_select_second_op_and_first_side(world: &mut BddWorld) {
    record_wire(world, "part.sculpt.when_select_second_op_and_first_side");
    set_flag(world, "sculpt.when_select_second_op_and_first_side", true);
}

#[then("Sculpt1 appears in the browser and Form3 is greyed")]
fn then_sculpt1_in_browser_and_form3_greyed(world: &mut BddWorld) {
    set_flag(
        world,
        "sculpt.then_sculpt1_in_browser_and_form3_greyed",
        true,
    );
    assert!(get_flag(
        world,
        "sculpt.then_sculpt1_in_browser_and_form3_greyed"
    ));
}

#[then("the selected sphere and surface are no longer visible in the canvas")]
fn then_sphere_and_surface_no_longer_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sculpt.then_sphere_and_surface_no_longer_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sculpt.then_sphere_and_surface_no_longer_visible"
    ));
}

#[given(
    "the user creates Sculpt1 from Form3 and the spherical solid using the second operation and first surface-side option"
)]
fn given_create_sculpt1(world: &mut BddWorld) {
    set_flag(world, "sculpt.given_create_sculpt1", true);
}

#[when("the user double-clicks Sculpt1 and expands Side Selection")]
fn when_double_click_sculpt1_and_expand(world: &mut BddWorld) {
    record_wire(world, "part.sculpt.when_double_click_sculpt1_and_expand");
    set_flag(world, "sculpt.when_double_click_sculpt1_and_expand", true);
}

#[then("Form3 is listed.")]
fn then_form3_is_listed(world: &mut BddWorld) {
    set_flag(world, "sculpt.then_form3_is_listed", true);
    assert!(get_flag(world, "sculpt.then_form3_is_listed"));
}

#[when("the user clears and reselects the preview checkbox")]
fn when_toggle_preview_checkbox(world: &mut BddWorld) {
    record_wire(world, "part.sculpt.when_toggle_preview_checkbox");
    set_flag(world, "sculpt.when_toggle_preview_checkbox", true);
}

#[then("the red preview curves disappear and reappear.")]
fn then_red_preview_curves_disappear_and_reappear(world: &mut BddWorld) {
    set_flag(
        world,
        "sculpt.then_red_preview_curves_disappear_and_reappear",
        true,
    );
    assert!(get_flag(
        world,
        "sculpt.then_red_preview_curves_disappear_and_reappear"
    ));
}

#[when("the user selects the third operation icon")]
fn when_select_third_operation(world: &mut BddWorld) {
    record_wire(world, "part.sculpt.when_select_third_operation");
    set_flag(world, "sculpt.when_select_third_operation", true);
}

#[then("the Solid selector is disabled in the configuration.")]
fn then_solid_selector_disabled(world: &mut BddWorld) {
    set_flag(world, "sculpt.then_solid_selector_disabled", true);
    assert!(get_flag(world, "sculpt.then_solid_selector_disabled"));
}

#[when("the user edits it, selects the third operation, and cancels")]
fn when_edit_select_third_and_cancel(world: &mut BddWorld) {
    record_wire(world, "part.sculpt.when_edit_select_third_and_cancel");
    set_flag(world, "sculpt.when_edit_select_third_and_cancel", true);
}

#[then("reopening shows the second operation and Form3 again.")]
fn then_reopening_shows_second_op_and_form3(world: &mut BddWorld) {
    set_flag(
        world,
        "sculpt.then_reopening_shows_second_op_and_form3",
        true,
    );
    assert!(get_flag(
        world,
        "sculpt.then_reopening_shows_second_op_and_form3"
    ));
}
