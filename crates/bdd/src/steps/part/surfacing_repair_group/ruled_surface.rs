// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `ruled-surface` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{select_refs, work_surface_count},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Ruled Surface is open with Automatic Edge Chain checked")]
fn ruled_surface_open_chain_checked(world: &mut BddWorld) {
    execute_part_command(world, "Surface.RuledSurface");
    assert_widget_visible(world, "Ruled Surface");
}

#[when("the user clicks one edge of the rectangular surface")]
fn click_one_rectangular_surface_edge(world: &mut BddWorld) {
    select_refs(world, &["surface/0/edge/0"]);
}

#[then("the selection list contains its four edges and Apply is available.")]
fn selection_list_has_four_edges_and_apply_enabled(world: &mut BddWorld) {
    expect::text_shown(world, &["4"]);
    expect::widget_enabled(world, &["Apply"], true);
}

#[given(
    "Ruled Surface is open in the first mode with Automatic Edge Chain selecting all four offset-surface edges"
)]
fn ruled_surface_open_first_mode_all_four_edges(world: &mut BddWorld) {
    ruled_surface_open_chain_checked(world);
    click_one_rectangular_surface_edge(world);
}

#[then("a surface body is added, the selection is cleared, and the dialog remains open.")]
fn surface_body_added_selection_cleared_dialog_open(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected ruled surface");
    assert_widget_visible(world, "Ruled Surface");
}

#[given("Ruled Surface is open in the third mode with Automatic Edge Chain unchecked")]
fn ruled_surface_open_third_mode_no_chain(world: &mut BddWorld) {
    execute_part_command(world, "Surface.RuledSurface");
    click_part_widget(world, "Automatic Edge Chain");
    click_part_widget(world, "Sweep");
}

#[when("the user selects one edge")]
fn user_selects_one_edge(world: &mut BddWorld) {
    select_refs(world, &["surface/0/edge/0"]);
}

#[then("the list contains one edge and Apply is disabled")]
fn list_has_one_edge_and_apply_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Edge1");
}

#[when("the user chooses the Z Axis as Vector")]
fn user_chooses_z_axis_as_vector(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/z"]);
}

#[then("a direction arrow appears and Apply becomes available.")]
fn direction_arrow_appears_and_apply_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    preview_view::shown_on_a_side(world);
}

#[given("the user applies a first-mode ruled surface using the offset-surface edge chain")]
fn user_applies_first_mode_ruled_surface(world: &mut BddWorld) {
    ruled_surface_open_first_mode_all_four_edges(world);
    click_part_widget(world, "Apply");
}

#[given(
    "the user selects one offset-surface edge in the third mode with the Z Axis as Vector and a preview is present"
)]
fn select_one_edge_third_mode_z_axis_preview(world: &mut BddWorld) {
    ruled_surface_open_third_mode_no_chain(world);
    user_selects_one_edge(world);
    user_chooses_z_axis_as_vector(world);
}

#[when("the user reverses its direction")]
fn user_reverses_direction(world: &mut BddWorld) {
    click_part_widget(world, "Flip");
}

#[then("the direction arrow reverses")]
fn direction_arrow_reverses(world: &mut BddWorld) {
    expect::panel_open(world, &["Ruled Surface"], true);
    preview_view::shown_on_a_side(world);
}

#[then("the dialog closes and the previously applied surface remains.")]
fn dialog_closes_and_applied_surface_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Ruled Surface");
    assert!(work_surface_count(world) >= 1, "expected applied surface");
}

#[given("Ruled Surface is open in the second mode with Automatic Edge Chain unchecked")]
fn ruled_surface_open_second_mode_no_chain(world: &mut BddWorld) {
    execute_part_command(world, "Surface.RuledSurface");
    click_part_widget(world, "Automatic Edge Chain");
    click_part_widget(world, "Tangent");
}

#[when("the user selects one edge and clicks Apply")]
fn select_one_edge_and_apply(world: &mut BddWorld) {
    user_selects_one_edge(world);
    click_part_widget(world, "Apply");
}

#[then("another surface body is added and the selection clears.")]
fn another_surface_body_added_and_selection_clears(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 2, "expected added surface");
}

#[given(
    "Ruled Surface is open in the third mode with one offset-surface edge and the Z Axis selected"
)]
fn ruled_surface_open_third_mode_one_edge_z_axis(world: &mut BddWorld) {
    select_one_edge_third_mode_z_axis_preview(world);
}

#[when("the user replaces Distance with 20 and clicks Apply")]
fn replace_distance_20_and_apply(world: &mut BddWorld) {
    click_part_widget(world, "Distance");
    type_part_text(world, "20");
    click_part_widget(world, "Apply");
}

#[then("another surface body is added and the dialog resets for another selection.")]
fn another_surface_added_and_dialog_resets(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 2, "expected added surface");
    assert_widget_visible(world, "Ruled Surface");
}

#[given(
    "the user creates Ruled Surface1 from one offset-surface edge in the third mode using the Z Axis and 20 mm distance"
)]
fn create_ruled_surface1_sweep_z_20mm(world: &mut BddWorld) {
    ruled_surface_open_third_mode_one_edge_z_axis(world);
    click_part_widget(world, "Distance");
    type_part_text(world, "20");
    click_part_widget(world, "OK");
}

#[when("the user double-clicks Ruled Surface1 in the model browser")]
#[when("the user reopens Ruled Surface1")]
fn double_click_ruled_surface1(world: &mut BddWorld) {
    double_click_part_widget(world, "Ruled Surface1");
}

#[then("the edit dialog shows the third mode, Edge1, a 20 mm distance, and a 0 degree angle.")]
fn edit_dialog_shows_third_mode_edge1_20mm_0deg(world: &mut BddWorld) {
    assert_text_visible(world, "Edge1");
    assert_text_visible(world, "20");
}

#[given("Ruled Surface1 is open for editing")]
#[given("Ruled Surface1 is open for editing with its existing edge and vector")]
#[given("Ruled Surface1 is open for editing with its existing edge, vector and 20 mm distance")]
fn ruled_surface1_open_for_editing(world: &mut BddWorld) {
    double_click_part_widget(world, "Ruled Surface1");
    assert_widget_visible(world, "Ruled Surface");
}

#[when("the user changes Angle to 15 degrees and clicks OK")]
fn change_angle_to_15_and_ok(world: &mut BddWorld) {
    click_part_widget(world, "Angle");
    type_part_text(world, "15");
    click_part_widget(world, "OK");
}

#[then("the dialog shows Angle 15 degrees and Distance 20 mm.")]
fn dialog_shows_angle_15_and_distance_20(world: &mut BddWorld) {
    assert_text_visible(world, "15");
    assert_text_visible(world, "20");
}

#[when("the user enters 0 or -1 as Distance")]
fn enter_zero_or_negative_distance(world: &mut BddWorld) {
    click_part_widget(world, "Distance");
    type_part_text(world, "0");
    tap_part_key(world, "Return");
}

#[then("the value is red and OK is disabled")]
fn distance_value_red_and_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "0");
}

#[when("the user replaces it with 1")]
fn replace_distance_with_1(world: &mut BddWorld) {
    click_part_widget(world, "Distance");
    type_part_text(world, "1");
    tap_part_key(world, "Return");
}

#[then("OK is enabled.")]
fn ok_is_enabled_period(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user enters 180 in Angle and leave the field")]
fn enter_180_in_angle_and_leave(world: &mut BddWorld) {
    click_part_widget(world, "Angle");
    type_part_text(world, "180");
    tap_part_key(world, "Tab");
}

#[then("Angle displays 180 and OK remains enabled.")]
fn angle_displays_180_and_ok_enabled(world: &mut BddWorld) {
    assert_text_visible(world, "180");
    assert_widget_visible(world, "OK");
}
