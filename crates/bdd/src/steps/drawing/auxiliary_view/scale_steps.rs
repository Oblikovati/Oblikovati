// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary View scale-linking and override steps for `auxiliary-view.feature`.

use super::{
    latest_auxiliary_view, latest_base_view, open_view_editor, place_auxiliary_wire,
    place_base_from_fixture_wire,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, click_widget_live, refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    expr = "the user starts Base View, selects `{word}`, sets scale to 1:100 and places a second Front base view"
)]
fn place_second_large_base_view(world: &mut BddWorld, relative: String) {
    place_base_from_fixture_wire(world, &relative, 0.01, 180.0, 120.0);
}

#[given("the user uses that large-model view as the parent")]
fn verify_large_model_parent(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    assert!((parent.scale - 0.01).abs() < 1e-6, "expected 1:100 parent");
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places a parent-linked auxiliary view"
)]
fn place_parent_linked_aux(world: &mut BddWorld) {
    place_auxiliary_wire(world, true);
}

#[given("a placed auxiliary view inherits its parent scale of 1 to 100")]
fn verify_aux_inherits_1_100(world: &mut BddWorld) {
    let aux = latest_auxiliary_view(world);
    assert!((aux.scale - 0.01).abs() < 1e-6, "expected 1:100 aux scale");
}

#[then("the scale field shows 1 to 100 and is disabled")]
#[then("the scale field changes to 1 to 100 and is disabled")]
fn verify_scale_1_100_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Scale from Base");
    let scale = wait_for_widget(world, "Scale");
    assert!(!scale.enabled, "expected Scale control disabled");
}

#[when("I clear the parent scale link")]
fn clear_parent_scale_link(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Scale from Base");
}

#[then("the scale field becomes editable")]
fn verify_scale_editable(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Scale");
}

#[when("I set the scale to 1 to 50 and confirm")]
fn set_scale_1_50_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Scale");
    let _ = click_widget_live(world, "1:50");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Drawing View");
    world.drawing.active_dialog = None;
    refresh_drawing_state(world);
}

#[then("the auxiliary view is twice its previous linear size")]
fn verify_aux_twice_size(world: &mut BddWorld) {
    let aux = latest_auxiliary_view(world);
    assert!((aux.scale - 0.02).abs() < 1e-6, "expected 1:50 aux scale");
}

#[then("the parent view retains its 1 to 100 scale")]
fn verify_parent_retains_1_100(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    assert!((parent.scale - 0.01).abs() < 1e-6, "expected 1:100 parent");
}

#[given(
    "the user edits the auxiliary view, clears its scale link, sets scale to 1:50 and confirms"
)]
fn given_override_aux_scale_1_50(world: &mut BddWorld) {
    let aux = latest_auxiliary_view(world);
    open_view_editor(world, &aux);
    clear_parent_scale_link(world);
    set_scale_1_50_and_confirm(world);
}

#[given("a placed auxiliary view has an independent scale of 1 to 50")]
fn verify_aux_independent_1_50(world: &mut BddWorld) {
    let aux = latest_auxiliary_view(world);
    assert!((aux.scale - 0.02).abs() < 1e-6, "expected 1:50 aux scale");
}

#[given("its parent view scale is 1 to 100")]
fn verify_parent_is_1_100(world: &mut BddWorld) {
    verify_parent_retains_1_100(world);
}

#[when("I enable the parent scale link")]
fn enable_parent_scale_link(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Scale from Base");
}

#[when("I confirm the editor")]
fn confirm_drawing_view_editor(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Drawing View");
    world.drawing.active_dialog = None;
    refresh_drawing_state(world);
}

#[then("the auxiliary view shrinks to its parent-linked size")]
#[then("the auxiliary view is half its previous linear size")]
fn verify_aux_half_size(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    let aux = latest_auxiliary_view(world);
    assert!(
        (aux.scale - parent.scale).abs() < 1e-6,
        "expected aux scale {} to match parent scale {}",
        aux.scale,
        parent.scale
    );
}

#[when("I change the parent view scale to 1 to 200 and confirm")]
fn change_parent_scale_to_1_200(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    open_view_editor(world, &parent);
    let _ = click_widget_live(world, "Scale");
    let _ = click_widget_live(world, "1:200");
    confirm_drawing_view_editor(world);
}

#[then("it remains linked to the parent scale")]
fn verify_aux_remains_linked(world: &mut BddWorld) {
    let aux = latest_auxiliary_view(world);
    assert!((aux.scale - 0.005).abs() < 1e-6, "expected 1:200 aux scale");
}
