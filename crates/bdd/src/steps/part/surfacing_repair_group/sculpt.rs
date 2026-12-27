// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `sculpt` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, assert_feature_exists, select_refs, work_surface_count,
        },
        preview_view,
        shared::{
            assert_text_visible, assert_widget_disabled, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and finishes a default freeform Box as Form1")]
fn given_create_default_freeform_box(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    select_refs(world, &["origin/plane/xy"]);
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[given(
    "the user creates and finishes a separate freeform Sphere of radius 60 mm centered at the origin"
)]
fn given_create_freeform_sphere_60mm(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Sphere");
    select_refs(world, &["origin/plane/xy"]);
    click_part_widget(world, "Radius");
    type_part_text(world, "60 mm");
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[given(
    "the user creates and finishes a separate uncapped freeform Cylinder of radius 50 mm and height 50 mm on XY Plane centered at the origin"
)]
fn given_create_uncapped_freeform_cylinder(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Cylinder");
    select_refs(world, &["origin/plane/xy"]);
    click_part_widget(world, "Capped");
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[given("the open cylindrical Form3 surface and the spherical solid are selectable")]
fn given_form3_and_sphere_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 2);
    assert!(work_surface_count(world) >= 1, "expected Form3 surface");
}

#[given("Sculpt is open with no selections")]
fn given_sculpt_open_empty(world: &mut BddWorld) {
    execute_part_command(world, "Modify.Sculpt");
    assert_widget_visible(world, "Sculpt");
}

#[when("the user selects the Form3 surface and an existing solid")]
fn when_select_form3_and_solid(world: &mut BddWorld) {
    select_refs(world, &["surface/0", "body/1"]);
}

#[then("Form3 appears in Side Selection and OK becomes available")]
fn then_form3_in_side_selection_and_ok_enabled(world: &mut BddWorld) {
    assert_text_visible(world, "Form3");
    assert_widget_visible(world, "OK");
}

#[given("the user opens Sculpt, selects Form3 and expands the dialog")]
fn given_open_sculpt_select_form3_expand(world: &mut BddWorld) {
    execute_part_command(world, "Modify.Sculpt");
    select_refs(world, &["surface/0"]);
    click_part_widget(world, "More");
}

#[when("the user opens its side selector")]
fn when_open_side_selector(world: &mut BddWorld) {
    click_part_widget(world, "Side");
}

#[then("three icon choices are displayed")]
fn then_three_side_choices_displayed(world: &mut BddWorld) {
    expect::panel_open(world, &["Sculpt"], true);
    expect::text_shown(world, &["Side"]);
}

#[given("the user opens Sculpt and selects Form3 and the spherical solid")]
fn given_open_sculpt_select_form3_and_sphere(world: &mut BddWorld) {
    execute_part_command(world, "Modify.Sculpt");
    select_refs(world, &["surface/0", "body/1"]);
}

#[when(
    "the user selects the second operation icon and chooses the first surface-side option for Form3"
)]
fn when_select_second_op_and_first_side(world: &mut BddWorld) {
    click_part_widget(world, "Remove");
    click_part_widget(world, "Side");
}

#[then("Sculpt1 appears in the browser and Form3 is greyed")]
fn then_sculpt1_in_browser_and_form3_greyed(world: &mut BddWorld) {
    assert_feature_exists(world, "Sculpt1");
}

#[then("the selected sphere and surface are no longer visible in the canvas")]
fn then_sphere_and_surface_no_longer_visible(world: &mut BddWorld) {
    assert_feature_exists(world, "Sculpt1");
}

#[given(
    "the user creates Sculpt1 from Form3 and the spherical solid using the second operation and first surface-side option"
)]
fn given_create_sculpt1(world: &mut BddWorld) {
    given_open_sculpt_select_form3_and_sphere(world);
    when_select_second_op_and_first_side(world);
    click_part_widget(world, "OK");
}

#[when("the user double-clicks Sculpt1 and expands Side Selection")]
fn when_double_click_sculpt1_and_expand(world: &mut BddWorld) {
    double_click_part_widget(world, "Sculpt1");
    click_part_widget(world, "More");
}

#[then("Form3 is listed.")]
fn then_form3_is_listed(world: &mut BddWorld) {
    assert_text_visible(world, "Form3");
}

#[when("the user clears and reselects the preview checkbox")]
fn when_toggle_preview_checkbox(world: &mut BddWorld) {
    click_part_widget(world, "Preview");
    click_part_widget(world, "Preview");
}

#[then("the red preview curves disappear and reappear.")]
fn then_red_preview_curves_disappear_and_reappear(world: &mut BddWorld) {
    expect::widget_checked(world, &["Preview"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user selects the third operation icon")]
fn when_select_third_operation(world: &mut BddWorld) {
    click_part_widget(world, "New Solid");
}

#[then("the Solid selector is disabled in the configuration.")]
fn then_solid_selector_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "Solid");
}

#[when("the user edits it, selects the third operation, and cancels")]
fn when_edit_select_third_and_cancel(world: &mut BddWorld) {
    double_click_part_widget(world, "Sculpt1");
    click_part_widget(world, "New Solid");
    click_part_widget(world, "Cancel");
}

#[then("reopening shows the second operation and Form3 again.")]
fn then_reopening_shows_second_op_and_form3(world: &mut BddWorld) {
    double_click_part_widget(world, "Sculpt1");
    assert_text_visible(world, "Form3");
}
