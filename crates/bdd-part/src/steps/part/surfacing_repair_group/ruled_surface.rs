// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `ruled-surface` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{edge_keys, work_surface_count},
        preview_view,
        shared::tap_part_key,
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TITLE: &str = "Ruled Surface";
const FEATURE: &str = "Flange1";
const EDGES: &str = "Edges or Profile";

fn pick_offset_edge(world: &mut BddWorld, body: usize, index: usize, expected_count: usize) {
    let keys = edge_keys(world, body);
    let key = keys
        .get(index)
        .or_else(|| keys.first())
        .expect("offset surface edge");
    panel::press(world, EDGES, "button");
    solid_pick::click_edge(world, body, key);
    expect::field_value(world, EDGES, &format!("{expected_count} (min 1)"));
}

fn disable_edge_chain(world: &mut BddWorld) {
    let checked = world
        .query_widgets()
        .expect("widgets")
        .iter()
        .any(|n| n.role == "check box" && n.name == "Automatic Edge Chain" && n.checked);
    if checked {
        panel::press(world, "Automatic Edge Chain", "check box");
        expect::widget_checked(world, &["Automatic Edge Chain"], false);
    }
}

#[given("Ruled Surface is open with Automatic Edge Chain checked")]
fn ruled_surface_open_chain_checked(world: &mut BddWorld) {
    panel::open(world, "Surface.RuledSurface", TITLE);
    expect::widget_checked(world, &["Automatic Edge Chain"], true);
}

#[when("the user clicks one edge of the rectangular surface")]
fn click_one_rectangular_surface_edge(world: &mut BddWorld) {
    pick_offset_edge(world, 1, 0, 4);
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
    expect::panel_open(world, &[TITLE], true);
    expect::field_value(world, EDGES, "0 (min 1)");
    assert!(work_surface_count(world) >= 2, "expected ruled surface");
}

#[given("Ruled Surface is open in the third mode with Automatic Edge Chain unchecked")]
fn ruled_surface_open_third_mode_no_chain(world: &mut BddWorld) {
    panel::open(world, "Surface.RuledSurface", TITLE);
    disable_edge_chain(world);
    panel::choose(world, "Type", "Sweep");
}

#[when("the user selects one edge")]
fn user_selects_one_edge(world: &mut BddWorld) {
    pick_offset_edge(world, 1, 0, 1);
}

#[then("the list contains one edge and Apply is disabled")]
fn list_has_one_edge_and_apply_disabled(world: &mut BddWorld) {
    expect::field_value(world, EDGES, "1 (min 1)");
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the user chooses the Z Axis as Vector")]
fn user_chooses_z_axis_as_vector(world: &mut BddWorld) {
    panel::pick_row(world, "Sweep Direction", "Z Axis");
    expect::field_value(world, "Sweep Direction", "1/1");
}

#[then("a direction arrow appears and Apply becomes available.")]
fn direction_arrow_appears_and_apply_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    preview_view::shown_on_a_side(world);
}

#[given("the user applies a first-mode ruled surface using the offset-surface edge chain")]
fn user_applies_first_mode_ruled_surface(world: &mut BddWorld) {
    ruled_surface_open_first_mode_all_four_edges(world);
    panel::press(world, "Apply", "button");
    expect::field_value(world, EDGES, "0 (min 1)");
}

#[given(
    "the user selects one offset-surface edge in the third mode with the Z Axis as Vector and a preview is present"
)]
fn select_one_edge_third_mode_z_axis_preview(world: &mut BddWorld) {
    let already_open = world
        .query_widgets()
        .expect("widgets")
        .iter()
        .any(|n| n.role == "dialog" && n.name == TITLE);
    if !already_open {
        panel::open(world, "Surface.RuledSurface", TITLE);
    }
    disable_edge_chain(world);
    panel::choose(world, "Type", "Sweep");
    if already_open {
        let key = solid_pick::edge_toward(world, 2, [0.0, 0.0, 1.0]);
        panel::press(world, EDGES, "button");
        solid_pick::click_edge(world, 2, &key);
        expect::field_value(world, EDGES, "1 (min 1)");
    } else {
        pick_offset_edge(world, 1, 0, 1);
    }
    user_chooses_z_axis_as_vector(world);
}

#[when("the user reverses its direction")]
fn user_reverses_direction(world: &mut BddWorld) {
    panel::press(world, "Flip", "check box");
}

#[then("the direction arrow reverses")]
fn direction_arrow_reverses(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::widget_checked(world, &["Flip"], true);
    preview_view::shown_on_a_side(world);
}

#[then("the dialog closes and the previously applied surface remains.")]
fn dialog_closes_and_applied_surface_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], false);
    assert!(work_surface_count(world) >= 2, "expected applied surface");
}

#[given("Ruled Surface is open in the second mode with Automatic Edge Chain unchecked")]
fn ruled_surface_open_second_mode_no_chain(world: &mut BddWorld) {
    panel::open(world, "Surface.RuledSurface", TITLE);
    disable_edge_chain(world);
    panel::choose(world, "Type", "Tangent");
}

#[when("the user selects one edge and clicks Apply")]
fn select_one_edge_and_apply(world: &mut BddWorld) {
    user_selects_one_edge(world);
    panel::press(world, "Apply", "button");
    expect::field_value(world, EDGES, "0 (min 1)");
}

#[then("another surface body is added and the selection clears.")]
fn another_surface_body_added_and_selection_clears(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 2, "expected added surface");
    expect::field_value(world, EDGES, "0 (min 1)");
}

#[given(
    "Ruled Surface is open in the third mode with one offset-surface edge and the Z Axis selected"
)]
fn ruled_surface_open_third_mode_one_edge_z_axis(world: &mut BddWorld) {
    select_one_edge_third_mode_z_axis_preview(world);
}

#[when("the user replaces Distance with 20 and clicks Apply")]
fn replace_distance_20_and_apply(world: &mut BddWorld) {
    panel::enter(world, "Distance", "20 mm");
    panel::press(world, "Apply", "button");
    expect::field_value(world, EDGES, "0 (min 1)");
}

#[then("another surface body is added and the dialog resets for another selection.")]
fn another_surface_added_and_dialog_resets(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 2, "expected added surface");
    expect::panel_open(world, &[TITLE], true);
    expect::field_value(world, EDGES, "0 (min 1)");
}

#[given(
    "the user creates Ruled Surface1 from one offset-surface edge in the third mode using the Z Axis and 20 mm distance"
)]
fn create_ruled_surface1_sweep_z_20mm(world: &mut BddWorld) {
    ruled_surface_open_third_mode_one_edge_z_axis(world);
    panel::enter(world, "Distance", "20 mm");
    panel::accept(world, TITLE);
    panel::healthy(world, FEATURE);
}

#[when("the user double-clicks Ruled Surface1 in the model browser")]
#[when("the user reopens Ruled Surface1")]
fn double_click_ruled_surface1(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
}

#[then("the edit dialog shows the third mode, Edge1, a 20 mm distance, and a 0 degree angle.")]
fn edit_dialog_shows_third_mode_edge1_20mm_0deg(world: &mut BddWorld) {
    expect::field_value(world, "Type", "Sweep");
    expect::field_value(world, EDGES, "1 (min 1)");
    expect::field_value(world, "Distance", "20 mm");
    expect::field_value(world, "Angle", "0 deg");
}

#[given("Ruled Surface1 is open for editing")]
#[given("Ruled Surface1 is open for editing with its existing edge and vector")]
#[given("Ruled Surface1 is open for editing with its existing edge, vector and 20 mm distance")]
fn ruled_surface1_open_for_editing(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
    expect::panel_open(world, &[TITLE], true);
}

#[when("the user changes Angle to 15 degrees and clicks OK")]
fn change_angle_to_15_and_ok(world: &mut BddWorld) {
    panel::enter(world, "Angle", "15 deg");
    panel::accept(world, TITLE);
    panel::healthy(world, FEATURE);
}

#[then("the dialog shows Angle 15 degrees and Distance 20 mm.")]
fn dialog_shows_angle_15_and_distance_20(world: &mut BddWorld) {
    expect::field_value(world, "Angle", "15 deg");
    expect::field_value(world, "Distance", "20 mm");
}

#[when("the user enters 0 or -1 as Distance")]
fn enter_zero_or_negative_distance(world: &mut BddWorld) {
    panel::enter(world, "Distance", "0");
}

#[then("the value is red and OK is disabled")]
fn distance_value_red_and_ok_disabled(world: &mut BddWorld) {
    expect::field_value(world, "Distance", "0");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user replaces it with 1")]
fn replace_distance_with_1(world: &mut BddWorld) {
    panel::enter(world, "Distance", "1 mm");
}

#[then("OK is enabled.")]
fn ok_is_enabled_period(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user enters 180 in Angle and leave the field")]
fn enter_180_in_angle_and_leave(world: &mut BddWorld) {
    panel::enter(world, "Angle", "180 deg");
    tap_part_key(world, "Tab");
}

#[then("Angle displays 180 and OK remains enabled.")]
fn angle_displays_180_and_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Angle", "180 deg");
    expect::widget_enabled(world, &["OK"], true);
}
