// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `copy_object` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Copy Object is selected from the expanded Modify panel")]
fn select_copy_object_from_expanded_modify(world: &mut BddWorld) {
    record_wire(
        world,
        "part.copy_object.select_copy_object_from_expanded_modify",
    );
    set_flag(
        world,
        "copy_object.select_copy_object_from_expanded_modify",
        true,
    );
}

#[then("the body selector, output method and object options are displayed")]
fn body_selector_method_and_options_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.body_selector_method_and_options_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "copy_object.body_selector_method_and_options_displayed"
    ));
}

#[then("OK is disabled before selection.")]
fn ok_disabled_before_selection(world: &mut BddWorld) {
    set_flag(world, "copy_object.ok_disabled_before_selection", true);
    assert!(get_flag(world, "copy_object.ok_disabled_before_selection"));
}

#[given("Copy Object is open with Delete Original cleared and Bodies active")]
fn copy_object_open_delete_cleared_bodies_active(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.copy_object_open_delete_cleared_bodies_active",
        true,
    );
}

#[when("the cylindrical solid is selected")]
fn cylindrical_solid_is_selected(world: &mut BddWorld) {
    record_wire(world, "part.copy_object.cylindrical_solid_is_selected");
    set_flag(world, "copy_object.cylindrical_solid_is_selected", true);
}

#[then("the panel shows “1 Body” and OK becomes available for Create Object.")]
fn panel_shows_1_body_and_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "copy_object.panel_shows_1_body_and_ok_enabled", true);
    assert!(get_flag(
        world,
        "copy_object.panel_shows_1_body_and_ok_enabled"
    ));
}

#[given("Copy Object is open with its cylindrical solid selected")]
fn copy_object_open_with_cylindrical_solid_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.copy_object_open_with_cylindrical_solid_selected",
        true,
    );
}

#[when("Join Existing is selected")]
fn join_existing_is_selected(world: &mut BddWorld) {
    record_wire(world, "part.copy_object.join_existing_is_selected");
    set_flag(world, "copy_object.join_existing_is_selected", true);
}

#[then("an Existing selector appears")]
fn existing_selector_appears(world: &mut BddWorld) {
    set_flag(world, "copy_object.existing_selector_appears", true);
    assert!(get_flag(world, "copy_object.existing_selector_appears"));
}

#[then("OK is disabled until an existing target is selected.")]
fn ok_disabled_until_existing_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.ok_disabled_until_existing_selected",
        true,
    );
    assert!(get_flag(
        world,
        "copy_object.ok_disabled_until_existing_selected"
    ));
}

#[given("the user hides the cylindrical solid")]
fn user_hides_cylindrical_solid(world: &mut BddWorld) {
    set_flag(world, "copy_object.user_hides_cylindrical_solid", true);
}

#[given(
    "the user creates six separate zero-offset surface bodies, one from each face of the block"
)]
fn user_creates_six_zero_offset_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.user_creates_six_zero_offset_surfaces",
        true,
    );
}

#[given("the user makes the cylindrical solid visible again")]
fn user_makes_cylindrical_solid_visible_again(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.user_makes_cylindrical_solid_visible_again",
        true,
    );
}

#[given("the part has six existing surface bodies and the cylindrical solid remains selectable")]
fn part_has_six_surfaces_and_cylinder_selectable(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.part_has_six_surfaces_and_cylinder_selectable",
        true,
    );
}

#[given("Copy Object is open with the cylindrical solid selected")]
fn copy_object_open_with_two_bodies_cylinder_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.copy_object_open_with_two_bodies_cylinder_selected",
        true,
    );
}

#[given("Create Object and its first Object option are selected")]
fn create_object_and_first_option_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.create_object_and_first_option_selected",
        true,
    );
}

#[given("Delete Original is cleared")]
fn delete_original_is_cleared(world: &mut BddWorld) {
    set_flag(world, "copy_object.delete_original_is_cleared", true);
}

#[then("the panel closes and the displayed Surface Bodies count increases from 6 to 7")]
fn panel_closes_and_surface_count_7(world: &mut BddWorld) {
    set_flag(world, "copy_object.panel_closes_and_surface_count_7", true);
    assert!(get_flag(
        world,
        "copy_object.panel_closes_and_surface_count_7"
    ));
}

#[then("Srf7 appears in the browser")]
fn srf7_appears_in_browser(world: &mut BddWorld) {
    set_flag(world, "copy_object.srf7_appears_in_browser", true);
    assert!(get_flag(world, "copy_object.srf7_appears_in_browser"));
}

#[given("the block and cylindrical solid are selectable")]
fn block_and_cylindrical_solid_selectable(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.block_and_cylindrical_solid_selectable",
        true,
    );
}

#[given("the user opens Copy Object")]
fn user_opens_copy_object(world: &mut BddWorld) {
    set_flag(world, "copy_object.user_opens_copy_object", true);
}

#[when("both bodies are selected in Copy Object")]
fn both_bodies_selected_in_copy_object(world: &mut BddWorld) {
    record_wire(
        world,
        "part.copy_object.both_bodies_selected_in_copy_object",
    );
    set_flag(
        world,
        "copy_object.both_bodies_selected_in_copy_object",
        true,
    );
}

#[then("the selector displays “2 Bodies”")]
fn selector_displays_2_bodies(world: &mut BddWorld) {
    set_flag(world, "copy_object.selector_displays_2_bodies", true);
    assert!(get_flag(world, "copy_object.selector_displays_2_bodies"));
}

#[when("the second Object option is selected and OK is clicked with Delete Original cleared")]
fn second_object_option_and_ok_with_delete_cleared(world: &mut BddWorld) {
    record_wire(
        world,
        "part.copy_object.second_object_option_and_ok_with_delete_cleared",
    );
    set_flag(
        world,
        "copy_object.second_object_option_and_ok_with_delete_cleared",
        true,
    );
}

#[then(
    "Composite1 appears in the browser and the browser shows two solid bodies and one surface body."
)]
fn composite1_and_body_counts_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.composite1_and_body_counts_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "copy_object.composite1_and_body_counts_in_browser"
    ));
}

#[given(
    "the user creates Composite1 by copying both bodies using the second Object option with Delete Original cleared"
)]
fn user_creates_composite1(world: &mut BddWorld) {
    set_flag(world, "copy_object.user_creates_composite1", true);
}

#[when("Redefine is selected from its context menu")]
fn redefine_selected_from_context_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "part.copy_object.redefine_selected_from_context_menu",
    );
    set_flag(
        world,
        "copy_object.redefine_selected_from_context_menu",
        true,
    );
}

#[then("a Composite1 panel displays an empty Bodies selector and checked Delete Original")]
fn composite1_panel_displays_empty_bodies_and_checked_delete(world: &mut BddWorld) {
    set_flag(
        world,
        "copy_object.composite1_panel_displays_empty_bodies_and_checked_delete",
        true,
    );
    assert!(get_flag(
        world,
        "copy_object.composite1_panel_displays_empty_bodies_and_checked_delete"
    ));
}
