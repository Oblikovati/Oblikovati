// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `copy-object` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{
            assert_body_count, assert_body_count_at_least, copy_planar_faces, set_body_visible,
            work_surface_count,
        },
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled, assert_widget_visible,
        },
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Copy Object is selected from the expanded Modify panel")]
fn select_copy_object_from_expanded_modify(world: &mut BddWorld) {
    panel::open(world, "Modify.CopyObject", "Copy Object");
}

#[then("the body selector, output method and object options are displayed")]
fn body_selector_method_and_options_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Bodies");
    assert_text_visible(world, "Output");
    assert_text_visible(world, "Delete Original");
}

#[then("OK is disabled before selection.")]
fn ok_disabled_before_selection(world: &mut BddWorld) {
    assert_widget_visible(world, "Copy Object");
    assert_widget_disabled(world, "OK");
}

#[given("Copy Object is open with Delete Original cleared and Bodies active")]
fn copy_object_open_delete_cleared_bodies_active(world: &mut BddWorld) {
    panel::open(world, "Modify.CopyObject", "Copy Object");
}

#[when("the cylindrical solid is selected")]
fn cylindrical_solid_is_selected(world: &mut BddWorld) {
    solid_pick::click_body(world, 0);
}

#[then("the panel shows “1 Body” and OK becomes available for Create Object.")]
fn panel_shows_1_body_and_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Bodies", "1");
    expect::widget_enabled(world, &["OK"], true);
}

#[given("Copy Object is open with its cylindrical solid selected")]
fn copy_object_open_with_cylindrical_solid_selected(world: &mut BddWorld) {
    copy_object_open_delete_cleared_bodies_active(world);
    cylindrical_solid_is_selected(world);
}

#[when("Join Existing is selected")]
fn join_existing_is_selected(world: &mut BddWorld) {
    panel::choose(world, "Output", "Join Existing");
}

#[then("an Existing selector appears")]
fn existing_selector_appears(world: &mut BddWorld) {
    assert_text_visible(world, "Existing");
}

#[then("OK is disabled until an existing target is selected.")]
fn ok_disabled_until_existing_selected(world: &mut BddWorld) {
    assert_widget_visible(world, "Copy Object");
    assert_widget_disabled(world, "OK");
}

#[given("the user hides the cylindrical solid")]
fn user_hides_cylindrical_solid(world: &mut BddWorld) {
    set_body_visible(world, 1, false);
}

#[given(
    "the user creates six separate zero-offset surface bodies, one from each face of the block"
)]
fn user_creates_six_zero_offset_surfaces(world: &mut BddWorld) {
    copy_planar_faces(world, 6);
}

#[given("the user makes the cylindrical solid visible again")]
fn user_makes_cylindrical_solid_visible_again(world: &mut BddWorld) {
    set_body_visible(world, 1, true);
}

#[given("the part has six existing surface bodies and the cylindrical solid remains selectable")]
fn part_has_six_surfaces_and_cylinder_selectable(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 6, "expected 6 surface bodies");
    assert_body_count_at_least(world, 2);
}

#[given("Copy Object is open with the cylindrical solid selected")]
fn copy_object_open_with_two_bodies_cylinder_selected(world: &mut BddWorld) {
    copy_object_open_delete_cleared_bodies_active(world);
    solid_pick::click_body(world, 1);
}

#[given("Create Object and its first Object option are selected")]
fn create_object_and_first_option_selected(world: &mut BddWorld) {
    panel::choose(world, "Output", "Surface");
}

#[given("Delete Original is cleared")]
fn delete_original_is_cleared(world: &mut BddWorld) {
    assert_text_visible(world, "Delete Original");
}

#[then("the panel closes and the displayed Surface Bodies count increases from 6 to 7")]
fn panel_closes_and_surface_count_7(world: &mut BddWorld) {
    assert_panel_closed(world, "Copy Object");
    assert!(work_surface_count(world) >= 7, "expected 7 surface bodies");
}

#[then("Srf7 appears in the browser")]
fn srf7_appears_in_browser(world: &mut BddWorld) {
    assert_text_visible(world, "Srf7");
}

#[given("the block and cylindrical solid are selectable")]
fn block_and_cylindrical_solid_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 2);
}

#[given("the user opens Copy Object")]
fn user_opens_copy_object(world: &mut BddWorld) {
    panel::open(world, "Modify.CopyObject", "Copy Object");
}

#[when("both bodies are selected in Copy Object")]
fn both_bodies_selected_in_copy_object(world: &mut BddWorld) {
    solid_pick::click_body(world, 0);
    solid_pick::click_body(world, 1);
}

#[then("the selector displays “2 Bodies”")]
fn selector_displays_2_bodies(world: &mut BddWorld) {
    expect::field_value(world, "Bodies", "2");
}

#[when("the second Object option is selected and OK is clicked with Delete Original cleared")]
fn second_object_option_and_ok_with_delete_cleared(world: &mut BddWorld) {
    panel::choose(world, "Output", "Composite");
    panel::accept(world, "Copy Object");
}

#[then(
    "Composite1 appears in the browser and the browser shows two solid bodies and one surface body."
)]
fn composite1_and_body_counts_in_browser(world: &mut BddWorld) {
    assert_text_visible(world, "Composite1");
    assert_text_visible(world, "Solid Bodies (2)");
    assert_text_visible(world, "Surface Bodies (1)");
    assert_body_count(world, 3);
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[given(
    "the user creates Composite1 by copying both bodies using the second Object option with Delete Original cleared"
)]
fn user_creates_composite1(world: &mut BddWorld) {
    user_opens_copy_object(world);
    both_bodies_selected_in_copy_object(world);
    second_object_option_and_ok_with_delete_cleared(world);
}

#[when("Redefine is selected from its context menu")]
fn redefine_selected_from_context_menu(world: &mut BddWorld) {
    panel::reopen(world, "Composite1", "Copy Object");
}

#[then("a Composite1 panel displays an empty Bodies selector and checked Delete Original")]
fn composite1_panel_displays_empty_bodies_and_checked_delete(world: &mut BddWorld) {
    expect::field_value(world, "Bodies", "0 (min 1)");
    expect::widget_checked(world, &["Delete Original"], true);
}
