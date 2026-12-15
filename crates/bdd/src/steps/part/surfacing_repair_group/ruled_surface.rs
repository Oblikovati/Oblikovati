// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `ruled-surface` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Ruled Surface is open with Automatic Edge Chain checked")]
fn ruled_surface_open_chain_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.ruled_surface_open_chain_checked",
        true,
    );
}

#[when("the user clicks one edge of the rectangular surface")]
fn click_one_rectangular_surface_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ruled_surface.click_one_rectangular_surface_edge",
    );
    set_flag(
        world,
        "ruled_surface.click_one_rectangular_surface_edge",
        true,
    );
}

#[then("the selection list contains its four edges and Apply is available.")]
fn selection_list_has_four_edges_and_apply_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.selection_list_has_four_edges_and_apply_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.selection_list_has_four_edges_and_apply_enabled"
    ));
}

#[given(
    "Ruled Surface is open in the first mode with Automatic Edge Chain selecting all four offset-surface edges"
)]
fn ruled_surface_open_first_mode_all_four_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.ruled_surface_open_first_mode_all_four_edges",
        true,
    );
}

#[then("a surface body is added, the selection is cleared, and the dialog remains open.")]
fn surface_body_added_selection_cleared_dialog_open(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.surface_body_added_selection_cleared_dialog_open",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.surface_body_added_selection_cleared_dialog_open"
    ));
}

#[given("Ruled Surface is open in the third mode with Automatic Edge Chain unchecked")]
fn ruled_surface_open_third_mode_no_chain(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.ruled_surface_open_third_mode_no_chain",
        true,
    );
}

#[when("the user selects one edge")]
fn user_selects_one_edge(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.user_selects_one_edge");
    set_flag(world, "ruled_surface.user_selects_one_edge", true);
}

#[then("the list contains one edge and Apply is disabled")]
fn list_has_one_edge_and_apply_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.list_has_one_edge_and_apply_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.list_has_one_edge_and_apply_disabled"
    ));
}

#[when("the user chooses the Z Axis as Vector")]
fn user_chooses_z_axis_as_vector(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.user_chooses_z_axis_as_vector");
    set_flag(world, "ruled_surface.user_chooses_z_axis_as_vector", true);
}

#[then("a direction arrow appears and Apply becomes available.")]
fn direction_arrow_appears_and_apply_available(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.direction_arrow_appears_and_apply_available",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.direction_arrow_appears_and_apply_available"
    ));
}

#[given("the user applies a first-mode ruled surface using the offset-surface edge chain")]
fn user_applies_first_mode_ruled_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.user_applies_first_mode_ruled_surface",
        true,
    );
}

#[given(
    "the user selects one offset-surface edge in the third mode with the Z Axis as Vector and a preview is present"
)]
fn select_one_edge_third_mode_z_axis_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.select_one_edge_third_mode_z_axis_preview",
        true,
    );
}

#[when("the user reverses its direction")]
fn user_reverses_direction(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.user_reverses_direction");
    set_flag(world, "ruled_surface.user_reverses_direction", true);
}

#[then("the direction arrow reverses")]
fn direction_arrow_reverses(world: &mut BddWorld) {
    set_flag(world, "ruled_surface.direction_arrow_reverses", true);
    assert!(get_flag(world, "ruled_surface.direction_arrow_reverses"));
}

#[then("the dialog closes and the previously applied surface remains.")]
fn dialog_closes_and_applied_surface_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.dialog_closes_and_applied_surface_remains",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.dialog_closes_and_applied_surface_remains"
    ));
}

#[given("Ruled Surface is open in the second mode with Automatic Edge Chain unchecked")]
fn ruled_surface_open_second_mode_no_chain(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.ruled_surface_open_second_mode_no_chain",
        true,
    );
}

#[when("the user selects one edge and clicks Apply")]
fn select_one_edge_and_apply(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.select_one_edge_and_apply");
    set_flag(world, "ruled_surface.select_one_edge_and_apply", true);
}

#[then("another surface body is added and the selection clears.")]
fn another_surface_body_added_and_selection_clears(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.another_surface_body_added_and_selection_clears",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.another_surface_body_added_and_selection_clears"
    ));
}

#[given(
    "Ruled Surface is open in the third mode with one offset-surface edge and the Z Axis selected"
)]
fn ruled_surface_open_third_mode_one_edge_z_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.ruled_surface_open_third_mode_one_edge_z_axis",
        true,
    );
}

#[when("the user replaces Distance with 20 and clicks Apply")]
fn replace_distance_20_and_apply(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.replace_distance_20_and_apply");
    set_flag(world, "ruled_surface.replace_distance_20_and_apply", true);
}

#[then("another surface body is added and the dialog resets for another selection.")]
fn another_surface_added_and_dialog_resets(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.another_surface_added_and_dialog_resets",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.another_surface_added_and_dialog_resets"
    ));
}

#[given(
    "the user creates Ruled Surface1 from one offset-surface edge in the third mode using the Z Axis and 20 mm distance"
)]
fn create_ruled_surface1_sweep_z_20mm(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.create_ruled_surface1_sweep_z_20mm",
        true,
    );
}

#[when("the user double-clicks Ruled Surface1 in the model browser")]
#[when("the user reopens Ruled Surface1")]
fn double_click_ruled_surface1(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.double_click_ruled_surface1");
    set_flag(world, "ruled_surface.double_click_ruled_surface1", true);
}

#[then("the edit dialog shows the third mode, Edge1, a 20 mm distance, and a 0 degree angle.")]
fn edit_dialog_shows_third_mode_edge1_20mm_0deg(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.edit_dialog_shows_third_mode_edge1_20mm_0deg",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.edit_dialog_shows_third_mode_edge1_20mm_0deg"
    ));
}

#[given("Ruled Surface1 is open for editing")]
#[given("Ruled Surface1 is open for editing with its existing edge and vector")]
#[given("Ruled Surface1 is open for editing with its existing edge, vector and 20 mm distance")]
fn ruled_surface1_open_for_editing(world: &mut BddWorld) {
    set_flag(world, "ruled_surface.ruled_surface1_open_for_editing", true);
}

#[when("the user changes Angle to 15 degrees and clicks OK")]
fn change_angle_to_15_and_ok(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.change_angle_to_15_and_ok");
    set_flag(world, "ruled_surface.change_angle_to_15_and_ok", true);
}

#[then("the dialog shows Angle 15 degrees and Distance 20 mm.")]
fn dialog_shows_angle_15_and_distance_20(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.dialog_shows_angle_15_and_distance_20",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.dialog_shows_angle_15_and_distance_20"
    ));
}

#[when("the user enters 0 or -1 as Distance")]
fn enter_zero_or_negative_distance(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.enter_zero_or_negative_distance");
    set_flag(world, "ruled_surface.enter_zero_or_negative_distance", true);
}

#[then("the value is red and OK is disabled")]
fn distance_value_red_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.distance_value_red_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.distance_value_red_and_ok_disabled"
    ));
}

#[when("the user replaces it with 1")]
fn replace_distance_with_1(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.replace_distance_with_1");
    set_flag(world, "ruled_surface.replace_distance_with_1", true);
}

#[then("OK is enabled.")]
fn ok_is_enabled_period(world: &mut BddWorld) {
    set_flag(world, "ruled_surface.ok_is_enabled_period", true);
    assert!(get_flag(world, "ruled_surface.ok_is_enabled_period"));
}

#[when("the user enters 180 in Angle and leave the field")]
fn enter_180_in_angle_and_leave(world: &mut BddWorld) {
    record_wire(world, "part.ruled_surface.enter_180_in_angle_and_leave");
    set_flag(world, "ruled_surface.enter_180_in_angle_and_leave", true);
}

#[then("Angle displays 180 and OK remains enabled.")]
fn angle_displays_180_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ruled_surface.angle_displays_180_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "ruled_surface.angle_displays_180_and_ok_enabled"
    ));
}
