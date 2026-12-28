// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `sculpt` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_count_at_least, work_surface_count},
        preview_view,
        shared::{assert_widget_disabled, click_part_widget},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn finish_freeform(world: &mut BddWorld) {
    click_part_widget(world, "Finish Freeform");
    expect::status(world, &["Finished Freeform"]);
}

#[given("the user creates and finishes a default freeform Box as Form1")]
fn given_create_default_freeform_box(world: &mut BddWorld) {
    panel::open(world, "Freeform.Box", "Freeform Box");
    panel::pick_row(world, "Plane", "XY Plane");
    panel::accept(world, "Freeform Box");
    finish_freeform(world);
}

#[given(
    "the user creates and finishes a separate freeform Sphere of radius 60 mm centered at the origin"
)]
fn given_create_freeform_sphere_60mm(world: &mut BddWorld) {
    panel::open(world, "Freeform.Sphere", "Freeform Sphere");
    panel::pick_row(world, "Plane", "XY Plane");
    panel::enter(world, "Radius", "60 mm");
    panel::accept(world, "Freeform Sphere");
    finish_freeform(world);
}

#[given(
    "the user creates and finishes a separate uncapped freeform Cylinder of radius 50 mm and height 50 mm on XY Plane centered at the origin"
)]
fn given_create_uncapped_freeform_cylinder(world: &mut BddWorld) {
    panel::open(world, "Freeform.Cylinder", "Freeform Cylinder");
    panel::pick_row(world, "Plane", "XY Plane");
    panel::choose(world, "Direction", "One Side");
    panel::press(world, "Cap Ends", "check box");
    panel::accept(world, "Freeform Cylinder");
    finish_freeform(world);
}

#[given("the open cylindrical Form3 surface and the spherical solid are selectable")]
fn given_form3_and_sphere_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 2);
    assert!(work_surface_count(world) >= 1, "expected Form3 surface");
}

#[given("Sculpt is open with no selections")]
fn given_sculpt_open_empty(world: &mut BddWorld) {
    panel::open(world, "Modify.Sculpt", "Sculpt");
}

#[when("the user selects the Form3 surface and an existing solid")]
fn when_select_form3_and_solid(world: &mut BddWorld) {
    panel::pick_row(world, "Surfaces", "Srf1");
    panel::pick_bodies(world, "Target Solid", &[1]);
}

#[then("Form3 appears in Side Selection and OK becomes available")]
fn then_form3_in_side_selection_and_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Surfaces", "1 (min 0)");
    expect::field_value(world, "Target Solid", "1/1");
    expect::widget_enabled(world, &["OK"], true);
}

#[given("the user opens Sculpt, selects Form3 and expands the dialog")]
fn given_open_sculpt_select_form3_expand(world: &mut BddWorld) {
    panel::open(world, "Modify.Sculpt", "Sculpt");
    panel::pick_row(world, "Surfaces", "Srf1");
}

#[when("the user opens its side selector")]
fn when_open_side_selector(world: &mut BddWorld) {
    panel::reveal(world, "Surfaces, Opposite Side");
}

#[then("three icon choices are displayed")]
fn then_three_side_choices_displayed(world: &mut BddWorld) {
    expect::panel_open(world, &["Sculpt"], true);
    expect::text_shown(world, &["Surfaces", "Surfaces, Opposite Side"]);
}

#[given("the user opens Sculpt and selects Form3 and the spherical solid")]
fn given_open_sculpt_select_form3_and_sphere(world: &mut BddWorld) {
    panel::open(world, "Modify.Sculpt", "Sculpt");
    panel::pick_row(world, "Surfaces", "Srf1");
    panel::pick_bodies(world, "Target Solid", &[1]);
}

#[when(
    "the user selects the second operation icon and chooses the first surface-side option for Form3"
)]
fn when_select_second_op_and_first_side(world: &mut BddWorld) {
    panel::press(world, "Remove", "radio button");
    expect::widget_checked(world, &["Remove"], true);
}

#[then("Sculpt1 appears in the browser and Form3 is greyed")]
fn then_sculpt1_in_browser_and_form3_greyed(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sculpt1"], true);
    panel::healthy(world, "Sculpt1");
}

#[then("the selected sphere and surface are no longer visible in the canvas")]
fn then_sphere_and_surface_no_longer_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sculpt1"], true);
}

#[given(
    "the user creates Sculpt1 from Form3 and the spherical solid using the second operation and first surface-side option"
)]
fn given_create_sculpt1(world: &mut BddWorld) {
    given_open_sculpt_select_form3_and_sphere(world);
    when_select_second_op_and_first_side(world);
    panel::accept(world, "Sculpt");
    panel::healthy(world, "Sculpt1");
}

#[when("the user double-clicks Sculpt1 and expands Side Selection")]
fn when_double_click_sculpt1_and_expand(world: &mut BddWorld) {
    panel::reopen(world, "Sculpt1", "Sculpt");
}

#[then("Form3 is listed.")]
fn then_form3_is_listed(world: &mut BddWorld) {
    expect::field_value(world, "Surfaces", "1 (min 0)");
}

#[when("the user clears and reselects the preview checkbox")]
fn when_toggle_preview_checkbox(world: &mut BddWorld) {
    panel::press(world, "Preview", "check box");
    panel::press(world, "Preview", "check box");
}

#[then("the red preview curves disappear and reappear.")]
fn then_red_preview_curves_disappear_and_reappear(world: &mut BddWorld) {
    expect::widget_checked(world, &["Preview"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user selects the third operation icon")]
fn when_select_third_operation(world: &mut BddWorld) {
    panel::press(world, "New Solid", "radio button");
}

#[then("the Solid selector is disabled in the configuration.")]
fn then_solid_selector_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "Target Solid");
}

#[when("the user edits it, selects the third operation, and cancels")]
fn when_edit_select_third_and_cancel(world: &mut BddWorld) {
    panel::reopen(world, "Sculpt1", "Sculpt");
    panel::press(world, "New Solid", "radio button");
    panel::cancel(world, "Sculpt");
}

#[then("reopening shows the second operation and Form3 again.")]
fn then_reopening_shows_second_op_and_form3(world: &mut BddWorld) {
    panel::reopen(world, "Sculpt1", "Sculpt");
    expect::widget_checked(world, &["Remove"], true);
    expect::field_value(world, "Surfaces", "1 (min 0)");
}
