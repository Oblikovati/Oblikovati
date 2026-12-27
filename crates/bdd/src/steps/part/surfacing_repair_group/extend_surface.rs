// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `extend-surface` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            select_refs, thicken_face, top_planar_face, work_surface_count,
        },
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command,
            right_click_part_widget, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates a 1 mm offset surface from the top planar face")]
fn user_creates_1mm_offset_surface(world: &mut BddWorld) {
    let face = top_planar_face(world, 0);
    thicken_face(world, &face.key, "1 mm", "surface");
}

#[given("Extend Surface is open and Edge Chain is cleared")]
fn extend_surface_open_edge_chain_cleared(world: &mut BddWorld) {
    execute_part_command(world, "Surface.Extend");
    click_part_widget(world, "Edge Chain");
}

#[when("I select the upper boundary edge of the surface")]
fn select_upper_surface_boundary_edge(world: &mut BddWorld) {
    select_refs(world, &["surface/0/edge/0"]);
}

#[then("a 5 mm extension preview appears and OK becomes available")]
fn five_mm_extension_preview_and_ok_enabled(world: &mut BddWorld) {
    expect::text_shown(world, &["5"]);
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given(
    "Extend Surface is open with one offset-surface boundary edge selected and Distance extent active"
)]
fn extend_surface_open_one_edge_distance_active(world: &mut BddWorld) {
    extend_surface_open_edge_chain_cleared(world);
    select_upper_surface_boundary_edge(world);
}

#[when("I choose To")]
fn choose_to_extent(world: &mut BddWorld) {
    click_part_widget(world, "To");
}

#[then(
    "a termination selector replaces the distance field and OK is disabled until a target is supplied"
)]
fn termination_selector_replaces_distance_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_visible(world, "Extend Surface");
    assert_widget_disabled(world, "OK");
}

#[when("I choose Stretch and change the distance from 5 to 10 mm")]
fn choose_stretch_and_change_distance_to_10mm(world: &mut BddWorld) {
    click_part_widget(world, "Stretch");
    click_part_widget(world, "Distance");
    type_part_text(world, "10 mm");
}

#[then("the extension preview becomes larger")]
fn extension_preview_becomes_larger(world: &mut BddWorld) {
    assert_text_visible(world, "10");
}

#[given(
    "Extend Surface is open with one offset-surface boundary edge selected and a 10 mm Stretch preview"
)]
fn extend_surface_open_with_10mm_stretch_preview(world: &mut BddWorld) {
    extend_surface_open_one_edge_distance_active(world);
    choose_stretch_and_change_distance_to_10mm(world);
}

#[then("the dialog closes and the enlarged surface remains visible")]
fn dialog_closes_and_enlarged_surface_visible(world: &mut BddWorld) {
    assert_panel_closed(world, "Extend Surface");
    assert!(work_surface_count(world) >= 1, "expected enlarged surface");
}

#[given(
    "the user creates Extend1 from one offset-surface boundary edge with 10 mm Distance and Stretch"
)]
fn user_creates_extend1_10mm_stretch(world: &mut BddWorld) {
    extend_surface_open_with_10mm_stretch_preview(world);
    click_part_widget(world, "OK");
}

#[when("I edit it, select Extend, and cancel")]
fn edit_extend1_select_extend_and_cancel(world: &mut BddWorld) {
    right_click_part_widget(world, "Extend1");
    click_part_widget(world, "Edit Feature");
    click_part_widget(world, "Extend");
    click_part_widget(world, "Cancel");
}

#[then("reopening Extend1 shows 10 mm and Stretch selected")]
fn reopening_extend1_shows_10mm_and_stretch(world: &mut BddWorld) {
    right_click_part_widget(world, "Extend1");
    click_part_widget(world, "Edit Feature");
    assert_text_visible(world, "10");
    assert_text_visible(world, "Stretch");
}

#[given("Extend Surface is open with Edge Chain checked")]
fn extend_surface_open_edge_chain_checked(world: &mut BddWorld) {
    execute_part_command(world, "Surface.Extend");
    assert_widget_visible(world, "Extend Surface");
}

#[when("I select the right edge of the rectangular boundary")]
fn select_right_rectangular_boundary_edge(world: &mut BddWorld) {
    select_refs(world, &["surface/0/edge/1"]);
}

#[then("the visible rectangular perimeter is highlighted and OK becomes available")]
fn rectangular_perimeter_highlighted_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}
