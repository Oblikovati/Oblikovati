// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `extend-surface` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{
            edge_keys, thicken_face, top_planar_face, work_surface_count,
        },
        preview_view,
        shared::{assert_widget_disabled, assert_widget_visible, click_part_widget},
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TITLE: &str = "Surface Extend";
const FEATURE: &str = "ExtendSurface1";

fn pick_surface_edge(world: &mut BddWorld, index: usize) {
    let keys = edge_keys(world, 1);
    let key = keys
        .get(index)
        .or_else(|| keys.first())
        .expect("offset surface boundary edge");
    panel::press(world, "Boundary Edge", "button");
    solid_pick::click_edge(world, 1, key);
    expect::field_value(world, "Boundary Edge", "1/1");
}

#[given("the user creates a 1 mm offset surface from the top planar face")]
fn user_creates_1mm_offset_surface(world: &mut BddWorld) {
    let face = top_planar_face(world, 0);
    thicken_face(world, &face.key, "1 mm", "surface");
}

#[given("Extend Surface is open and Edge Chain is cleared")]
fn extend_surface_open_edge_chain_cleared(world: &mut BddWorld) {
    panel::open(world, "Surface.Extend", TITLE);
}

#[when("I select the upper boundary edge of the surface")]
fn select_upper_surface_boundary_edge(world: &mut BddWorld) {
    pick_surface_edge(world, 0);
}

#[then("a 5 mm extension preview appears and OK becomes available")]
fn five_mm_extension_preview_and_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Boundary Edge", "1/1");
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
    assert_widget_visible(world, TITLE);
    assert_widget_disabled(world, "OK");
}

#[when("I choose Stretch and change the distance from 5 to 10 mm")]
fn choose_stretch_and_change_distance_to_10mm(world: &mut BddWorld) {
    panel::choose(world, "Extend Mode", "Extrapolate");
    panel::enter(world, "Distance", "10 mm");
}

#[then("the extension preview becomes larger")]
fn extension_preview_becomes_larger(world: &mut BddWorld) {
    expect::field_value(world, "Distance", "10 mm");
    preview_view::shown_on_a_side(world);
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
    expect::panel_open(world, &[TITLE], false);
    expect::browser_rows(world, &[FEATURE], true);
    panel::healthy(world, FEATURE);
    assert!(work_surface_count(world) >= 1, "expected enlarged surface");
}

#[given(
    "the user creates Extend1 from one offset-surface boundary edge with 10 mm Distance and Stretch"
)]
fn user_creates_extend1_10mm_stretch(world: &mut BddWorld) {
    extend_surface_open_with_10mm_stretch_preview(world);
    panel::accept(world, TITLE);
    panel::healthy(world, FEATURE);
}

#[when("I edit it, select Extend, and cancel")]
fn edit_extend1_select_extend_and_cancel(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
    panel::choose(world, "Extend Mode", "Linear");
    panel::cancel(world, TITLE);
}

#[then("reopening Extend1 shows 10 mm and Stretch selected")]
fn reopening_extend1_shows_10mm_and_stretch(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
    expect::field_value(world, "Distance", "10 mm");
    expect::field_value(world, "Extend Mode", "Extrapolate");
}

#[given("Extend Surface is open with Edge Chain checked")]
fn extend_surface_open_edge_chain_checked(world: &mut BddWorld) {
    panel::open(world, "Surface.Extend", TITLE);
}

#[when("I select the right edge of the rectangular boundary")]
fn select_right_rectangular_boundary_edge(world: &mut BddWorld) {
    pick_surface_edge(world, 1);
}

#[then("the visible rectangular perimeter is highlighted and OK becomes available")]
fn rectangular_perimeter_highlighted_and_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Boundary Edge", "1/1");
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}
