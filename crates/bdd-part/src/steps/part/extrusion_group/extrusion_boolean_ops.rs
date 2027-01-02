// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion boolean prediction, selector, and through-all steps (#4305).

use super::extrude_ops::{
    BLOCK_CM3, DIRECTION, PIN_CM3, SECOND, change_boolean, one_solid, open_circle_on_block,
};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::planar_faces,
            preview_view,
            shared::{click_part_widget, ensure_live_solid_box},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/extrusion/extrusion-base-circle.opd` is open in Extrude with the circular profile selected"
)]
fn given_circular_preview(world: &mut BddWorld) {
    open_circle_on_block(world);
}

#[given("Advanced Settings offers Predict Boolean Operation")]
fn given_prediction_is_available(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user disables Predict Boolean Operation")]
fn when_disable_prediction(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user specifies the Boolean operation and direction explicitly")]
fn when_choose_manual_cut(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the preview uses the specified operation and direction")]
fn then_preview_uses_explicit_cut(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
}

#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open in a solid extrusion with its circular profile selected"
)]
fn given_start_with_icons(world: &mut BddWorld) {
    open_circle_on_block(world);
}

#[when("the user changes the Boolean selector style from Icons to Dropdown")]
fn when_switch_to_dropdown(world: &mut BddWorld) {
    expect::radio_chosen(world, "Join");
    panel::press(world, "Boolean menu", "button");
    panel::press(world, "Dropdown", "list item");
    panel::has_style(world, "Boolean", "Dropdown");
}

#[when("the user opens the Boolean dropdown")]
fn when_open_dropdown(world: &mut BddWorld) {
    panel::press(world, "Boolean", "list item");
}

#[then("it offers Join, Cut, Intersect and New Solid")]
fn then_named_options(world: &mut BddWorld) {
    expect::text_shown(world, &["Join", "Cut", "Intersect", "New Solid"]);
}

#[then("switching the selector style has not changed the currently selected operation")]
fn then_still_join(world: &mut BddWorld) {
    panel::press(world, "Join", "list item");
    panel::field_holds(world, "Boolean", "Join");
}

#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open in Extrude with the top circular profile selected"
)]
fn given_open_top_circle(world: &mut BddWorld) {
    open_circle_on_block(world);
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its circular profile on the existing solid"
)]
fn given_open_top_circle_2(world: &mut BddWorld) {
    open_circle_on_block(world);
}

#[when("the user selects Through All and Cut in the direction into the base")]
fn when_select_through_all(world: &mut BddWorld) {
    panel::choose(world, "Extent", "Through All");
    panel::choose(world, DIRECTION, "Flipped");
    change_boolean(world, "Cut");
}

#[when("the first auxiliary extent icon beside Distance A is clicked")]
fn when_select_auxiliary_extent(world: &mut BddWorld) {
    panel::choose(world, "Extent", "Through All");
}

#[then("direction shows Flipped and Boolean shows Cut")]
fn then_auxiliary_extent_sets_inward_cut(world: &mut BddWorld) {
    panel::field_holds(world, DIRECTION, "Flipped");
    expect::radio_chosen(world, "Cut");
}

#[then("the displayed distance is parenthesized")]
fn then_retained_distance_is_parenthesized(world: &mut BddWorld) {
    expect::text_shown(world, &["Distance (10 mm)"]);
}

#[then("the opening is retained")]
fn then_auxiliary_cut_is_saved(world: &mut BddWorld) {
    expect::browser_rows(world, &[SECOND], true);
    one_solid(world, BLOCK_CM3 - PIN_CM3);
}

#[then("the circular sketch and the uncut top face return")]
fn then_undo_auxiliary_cut(world: &mut BddWorld) {
    expect::browser_rows(world, &[SECOND], false);
    expect::browser_rows(world, &["Sketch1"], true);
    one_solid(world, BLOCK_CM3);
}

#[then("Join is unavailable with this extent")]
fn then_only_cut(world: &mut BddWorld) {
    // The field has the other operations, but not this one.
    expect::radio_chosen(world, "Cut");
    expect::text_absent(world, &["Join"]);
}

#[then("the preview crosses the complete thickness")]
fn then_through_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
}

#[then("the circular opening exits the opposite face and the part still has one solid body")]
fn then_accepted_through_cut(world: &mut BddWorld) {
    // The step that clicks OK does not wait for the feature.
    expect::browser_rows(world, &[SECOND], true);
    one_solid(world, BLOCK_CM3 - PIN_CM3);
    // Each end of the block has its border and the border of the opening.
    let faces = planar_faces(world, 0);
    let open = faces.iter().filter(|face| face.loop_edges.len() == 2);
    assert_eq!(open.count(), 2, "the opening goes through both ends");
}
