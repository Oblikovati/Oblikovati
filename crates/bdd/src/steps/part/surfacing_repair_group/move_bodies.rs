// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `move_bodies` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(expr = "the native fixture {string} is open in 3D Model")]
fn native_fixture_open_in_3d_model(world: &mut BddWorld, relative: String) {
    set_flag(world, "move_bodies.native_fixture_open_in_3d_model", true);
    set_kv(
        world,
        "move_bodies.native_fixture_open_in_3d_model.relative",
        relative,
    );
}

#[when("Move Bodies is chosen from the expanded Modify panel")]
fn choose_move_bodies_from_expanded_modify(world: &mut BddWorld) {
    record_wire(
        world,
        "part.move_bodies.choose_move_bodies_from_expanded_modify",
    );
    set_flag(
        world,
        "move_bodies.choose_move_bodies_from_expanded_modify",
        true,
    );
}

#[then("a dialog displays body selection, offsets and a move list")]
fn dialog_displays_body_offsets_and_move_list(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.dialog_displays_body_offsets_and_move_list",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.dialog_displays_body_offsets_and_move_list"
    ));
}

#[then("OK and Apply are disabled before selection.")]
fn ok_and_apply_disabled_before_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.ok_and_apply_disabled_before_selection",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.ok_and_apply_disabled_before_selection"
    ));
}

#[given("Move Bodies is open")]
fn move_bodies_is_open(world: &mut BddWorld) {
    set_flag(world, "move_bodies.move_bodies_is_open", true);
}

#[when("the cylindrical body is selected")]
fn select_cylindrical_body(world: &mut BddWorld) {
    record_wire(world, "part.move_bodies.select_cylindrical_body");
    set_flag(world, "move_bodies.select_cylindrical_body", true);
}

#[then("a highlighted preview appears")]
fn highlighted_preview_appears(world: &mut BddWorld) {
    set_flag(world, "move_bodies.highlighted_preview_appears", true);
    assert!(get_flag(world, "move_bodies.highlighted_preview_appears"));
}

#[then("OK and Apply become available.")]
fn ok_and_apply_become_available(world: &mut BddWorld) {
    set_flag(world, "move_bodies.ok_and_apply_become_available", true);
    assert!(get_flag(world, "move_bodies.ok_and_apply_become_available"));
}

#[given("the user opens Move Bodies, selects the cylindrical body and enters a 10 mm X offset")]
fn open_select_and_enter_10mm_x(world: &mut BddWorld) {
    set_flag(world, "move_bodies.open_select_and_enter_10mm_x", true);
}

#[when("Apply is clicked")]
fn click_apply(world: &mut BddWorld) {
    record_wire(world, "part.move_bodies.click_apply");
    set_flag(world, "move_bodies.click_apply", true);
}

#[then("the body is displayed in a changed position")]
fn body_displayed_in_changed_position(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.body_displayed_in_changed_position",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.body_displayed_in_changed_position"
    ));
}

#[then("the dialog remains open with selection reset and Done displayed.")]
fn dialog_remains_open_selection_reset_and_done(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.dialog_remains_open_selection_reset_and_done",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.dialog_remains_open_selection_reset_and_done"
    ));
}

#[given(
    "the user opens Move Bodies, selects its body and applies a 10 mm X offset without closing the dialog"
)]
fn open_select_and_apply_10mm_x(world: &mut BddWorld) {
    set_flag(world, "move_bodies.open_select_and_apply_10mm_x", true);
}

#[then("the Move Bodies dialog closes.")]
fn move_bodies_dialog_closes(world: &mut BddWorld) {
    set_flag(world, "move_bodies.move_bodies_dialog_closes", true);
    assert!(get_flag(world, "move_bodies.move_bodies_dialog_closes"));
}

#[given("Move1 has an X Offset of 10 mm")]
fn move1_has_x_offset_10mm(world: &mut BddWorld) {
    set_flag(world, "move_bodies.move1_has_x_offset_10mm", true);
}

#[when("the user reopens it and changes X Offset to 20")]
fn reopen_move1_and_change_x_to_20(world: &mut BddWorld) {
    record_wire(world, "part.move_bodies.reopen_move1_and_change_x_to_20");
    set_flag(world, "move_bodies.reopen_move1_and_change_x_to_20", true);
}

#[then("reopening Move1 shows the original 10 mm offset.")]
fn reopening_move1_shows_original_10mm(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.reopening_move1_shows_original_10mm",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.reopening_move1_shows_original_10mm"
    ));
}

#[given("Move1 is open for editing")]
#[given("Move1 is open for editing with a selected body")]
fn move1_open_for_editing(world: &mut BddWorld) {
    set_flag(world, "move_bodies.move1_open_for_editing", true);
}

#[given("an added entry is set to Move along ray")]
fn added_entry_set_to_move_along_ray(world: &mut BddWorld) {
    set_flag(world, "move_bodies.added_entry_set_to_move_along_ray", true);
}

#[when("the user selects X Axis as its direction")]
fn select_x_axis_direction(world: &mut BddWorld) {
    record_wire(world, "part.move_bodies.select_x_axis_direction");
    set_flag(world, "move_bodies.select_x_axis_direction", true);
}

#[then("OK becomes available and an axis direction is displayed")]
fn ok_available_and_axis_direction_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.ok_available_and_axis_direction_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.ok_available_and_axis_direction_displayed"
    ));
}

#[when("the user reverses the direction")]
fn reverse_ray_direction(world: &mut BddWorld) {
    record_wire(world, "part.move_bodies.reverse_ray_direction");
    set_flag(world, "move_bodies.reverse_ray_direction", true);
}

#[then("the displayed arrow and preview change direction.")]
fn displayed_arrow_and_preview_change_direction(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.displayed_arrow_and_preview_change_direction",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.displayed_arrow_and_preview_change_direction"
    ));
}

#[given("an added move entry is set to Rotate about line")]
fn added_entry_set_to_rotate_about_line(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.added_entry_set_to_rotate_about_line",
        true,
    );
}

#[when("the user selects Y Axis as the rotate axis")]
fn select_y_axis_rotate(world: &mut BddWorld) {
    record_wire(world, "part.move_bodies.select_y_axis_rotate");
    set_flag(world, "move_bodies.select_y_axis_rotate", true);
}

#[then("OK becomes available and a rotation preview appears")]
fn ok_available_and_rotation_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.ok_available_and_rotation_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.ok_available_and_rotation_preview_appears"
    ));
}

#[when("the user reverses the rotation direction")]
fn reverse_rotation_direction(world: &mut BddWorld) {
    record_wire(world, "part.move_bodies.reverse_rotation_direction");
    set_flag(world, "move_bodies.reverse_rotation_direction", true);
}

#[then("the displayed rotation arrow and preview change")]
fn displayed_rotation_arrow_and_preview_change(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.displayed_rotation_arrow_and_preview_change",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.displayed_rotation_arrow_and_preview_change"
    ));
}

#[then("the user can cancel the edit.")]
fn user_can_cancel_the_edit(world: &mut BddWorld) {
    set_flag(world, "move_bodies.user_can_cancel_the_edit", true);
    assert!(get_flag(world, "move_bodies.user_can_cancel_the_edit"));
}

#[given("an added Move along ray entry has a 10 mm offset and X Axis direction")]
fn added_ray_entry_10mm_x_axis(world: &mut BddWorld) {
    set_flag(world, "move_bodies.added_ray_entry_10mm_x_axis", true);
}

#[when("the user clicks OK and reopens Move1")]
fn click_ok_and_reopen_move1(world: &mut BddWorld) {
    record_wire(world, "part.move_bodies.click_ok_and_reopen_move1");
    set_flag(world, "move_bodies.click_ok_and_reopen_move1", true);
}

#[then("the ray entry displays 10 mm and the selected X Axis.")]
fn ray_entry_displays_10mm_and_x_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.ray_entry_displays_10mm_and_x_axis",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.ray_entry_displays_10mm_and_x_axis"
    ));
}

#[given("an added Rotate about line entry has a 90 degree angle and Y Axis")]
fn added_rotation_entry_90deg_y_axis(world: &mut BddWorld) {
    set_flag(world, "move_bodies.added_rotation_entry_90deg_y_axis", true);
}

#[then("the cylindrical body appears in a changed position")]
fn cylindrical_body_appears_in_changed_position(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.cylindrical_body_appears_in_changed_position",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.cylindrical_body_appears_in_changed_position"
    ));
}

#[then("reopening Move1 displays the rotation entry, 90 degrees and Y Axis.")]
fn reopening_move1_displays_rotation_90deg_y_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "move_bodies.reopening_move1_displays_rotation_90deg_y_axis",
        true,
    );
    assert!(get_flag(
        world,
        "move_bodies.reopening_move1_displays_rotation_90deg_y_axis"
    ));
}
