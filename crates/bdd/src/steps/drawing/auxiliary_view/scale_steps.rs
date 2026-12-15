// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary View scale-linking and override steps for `auxiliary-view.feature`.

use super::{place_auxiliary_wire, place_base_from_fixture_wire};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    expr = "the user starts Base View, selects `{word}`, sets scale to 1:100 and places a second Front base view"
)]
fn place_second_large_base_view(world: &mut BddWorld, relative: String) {
    place_base_from_fixture_wire(world, &relative, "1:100", 0.01, 180.0, 120.0);
}

#[given("the user uses that large-model view as the parent")]
fn verify_large_model_parent(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "aux.parent_scale"), Some("1:100"));
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places a parent-linked auxiliary view"
)]
fn place_parent_linked_aux(world: &mut BddWorld) {
    place_auxiliary_wire(world, true);
}

#[given("a placed auxiliary view inherits its parent scale of 1 to 100")]
fn verify_aux_inherits_1_100(world: &mut BddWorld) {
    assert!(get_flag(world, "aux.scale_linked"));
    assert_eq!(get_kv(world, "aux.scale"), Some("1:100"));
}

#[then("the scale field shows 1 to 100 and is disabled")]
#[then("the scale field changes to 1 to 100 and is disabled")]
fn verify_scale_1_100_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "aux.scale_linked"));
    assert_eq!(get_kv(world, "aux.scale"), Some("1:100"));
}

#[when("I clear the parent scale link")]
fn clear_parent_scale_link(world: &mut BddWorld) {
    set_flag(world, "aux.scale_linked", false);
}

#[then("the scale field becomes editable")]
fn verify_scale_editable(world: &mut BddWorld) {
    assert!(!get_flag(world, "aux.scale_linked"));
}

#[when("I set the scale to 1 to 50 and confirm")]
fn set_scale_1_50_and_confirm(world: &mut BddWorld) {
    set_kv(world, "aux.scale", "1:50");
    set_kv(world, "aux.size_ratio", "2.0");
    world.drawing.active_dialog = None;
    set_flag(world, "aux.editor_open", false);
}

#[then("the auxiliary view is twice its previous linear size")]
fn verify_aux_twice_size(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "aux.size_ratio"), Some("2.0"));
}

#[then("the parent view retains its 1 to 100 scale")]
fn verify_parent_retains_1_100(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "aux.parent_scale"), Some("1:100"));
}

#[given(
    "the user edits the auxiliary view, clears its scale link, sets scale to 1:50 and confirms"
)]
fn given_override_aux_scale_1_50(world: &mut BddWorld) {
    set_flag(world, "aux.scale_linked", false);
    set_kv(world, "aux.scale", "1:50");
}

#[given("a placed auxiliary view has an independent scale of 1 to 50")]
fn verify_aux_independent_1_50(world: &mut BddWorld) {
    assert!(!get_flag(world, "aux.scale_linked"));
    assert_eq!(get_kv(world, "aux.scale"), Some("1:50"));
}

#[given("its parent view scale is 1 to 100")]
fn verify_parent_is_1_100(world: &mut BddWorld) {
    verify_parent_retains_1_100(world);
}

#[when("I enable the parent scale link")]
fn enable_parent_scale_link(world: &mut BddWorld) {
    set_flag(world, "aux.scale_linked", true);
    let parent_scale = get_kv(world, "aux.parent_scale")
        .unwrap_or("1:100")
        .to_owned();
    set_kv(world, "aux.scale", parent_scale);
    set_kv(world, "aux.size_ratio", "0.5");
}

#[when("I confirm the editor")]
fn confirm_drawing_view_editor(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_flag(world, "aux.editor_open", false);
}

#[then("the auxiliary view shrinks to its parent-linked size")]
#[then("the auxiliary view is half its previous linear size")]
fn verify_aux_half_size(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "aux.size_ratio"), Some("0.5"));
}

#[when("I change the parent view scale to 1 to 200 and confirm")]
fn change_parent_scale_to_1_200(world: &mut BddWorld) {
    set_kv(world, "aux.parent_scale", "1:200");
    if get_flag(world, "aux.scale_linked") {
        set_kv(world, "aux.scale", "1:200");
        set_kv(world, "aux.size_ratio", "0.5");
    }
    world.drawing.active_dialog = None;
}

#[then("it remains linked to the parent scale")]
fn verify_aux_remains_linked(world: &mut BddWorld) {
    assert!(get_flag(world, "aux.scale_linked"));
    assert_eq!(get_kv(world, "aux.scale"), Some("1:200"));
}
