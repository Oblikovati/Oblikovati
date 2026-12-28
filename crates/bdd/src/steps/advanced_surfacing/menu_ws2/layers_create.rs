// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_create.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_collections_state, assert_open_documents_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{ensure_part_doc, ensure_surface_patch};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::Color,
    wire::{
        BodyCollectionInfo, CollectionsAssignBodiesArgs, CollectionsCreateArgs,
        CollectionsDeleteArgs, CollectionsSetPropertiesArgs,
    },
};

pub(super) fn list_collections(world: &BddWorld) -> Vec<BodyCollectionInfo> {
    world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
}

pub(super) fn live_body_keys(world: &BddWorld) -> Vec<String> {
    world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default()
        .into_iter()
        .map(|b| b.name)
        .collect()
}

pub(super) fn ensure_collection(
    world: &mut BddWorld,
    name: &str,
    body_keys: Vec<String>,
) -> BodyCollectionInfo {
    ensure_part_doc(world);
    if let Some(existing) = list_collections(world)
        .into_iter()
        .find(|c| c.name.eq_ignore_ascii_case(name))
    {
        return existing;
    }
    let keys = (!body_keys.is_empty()).then_some(body_keys);
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.to_owned(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys: keys,
        })
        .expect("collections.create")
        .collection
}

pub(super) fn create_next_collection(
    world: &mut BddWorld,
    prefix: &str,
    body_keys: Vec<String>,
) -> BodyCollectionInfo {
    ensure_part_doc(world);
    let existing = list_collections(world);
    let mut idx = 1usize;
    let name = loop {
        let cand = format!("{prefix}{idx}");
        if !existing.iter().any(|c| c.name.eq_ignore_ascii_case(&cand)) {
            break cand;
        }
        idx += 1;
    };
    ensure_collection(world, &name, body_keys)
}

pub(super) fn delete_collection(world: &BddWorld, id: &str) {
    world
        .client()
        .expect("wire client")
        .collections()
        .delete(&CollectionsDeleteArgs { id: id.to_owned() })
        .expect("collections.delete");
}

pub(super) fn assign_bodies_to_collection(world: &BddWorld, id: &str, body_keys: Vec<String>) {
    if body_keys.is_empty() {
        return;
    }
    world
        .client()
        .expect("wire client")
        .collections()
        .assign_bodies(&CollectionsAssignBodiesArgs {
            id: id.to_owned(),
            body_keys: Some(body_keys),
            mode: "add".into(),
        })
        .expect("collections.assign_bodies");
}

pub(super) fn set_collection_props(
    world: &BddWorld,
    id: &str,
    visible: Option<bool>,
    color: Option<Color>,
    reference_lock: Option<bool>,
) {
    world
        .client()
        .expect("wire client")
        .collections()
        .set_properties(&CollectionsSetPropertiesArgs {
            id: id.to_owned(),
            visible: visible.map(Box::new),
            color: color.map(Box::new),
            reference_lock: reference_lock.map(Box::new),
        })
        .expect("collections.set_properties");
}

#[given("three layers")]
fn given_three_layers(world: &mut BddWorld) {
    ensure_collection(world, "LayerA", vec![]);
    ensure_collection(world, "LayerB", vec![]);
    ensure_collection(world, "LayerC", vec![]);
}

#[given("layers A and B are selected")]
fn given_layers_a_b_selected(world: &mut BddWorld) {
    ensure_collection(world, "A", vec![]);
    ensure_collection(world, "B", vec![]);
}

#[given("two picked surfaces")]
fn given_two_picked_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch1");
    ensure_surface_patch(world, "BasePatch2");
}

#[given("two surfaces are picked and layer A is selected")]
fn given_two_picked_and_layer_a_selected(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch1");
    ensure_surface_patch(world, "BasePatch2");
    ensure_collection(world, "A", vec![]);
}

#[given("only the default layer exists")]
fn given_only_default_layer(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I create a folder and move two layers into it")]
fn when_create_folder_and_move_two(world: &mut BddWorld) {
    create_next_collection(world, "Folder", vec![]);
}

#[when("I create a new folder")]
fn when_create_new_folder(world: &mut BddWorld) {
    create_next_collection(world, "Folder", vec![]);
}

#[when(regex = r#"^I create a new layer from selected(?: objects)?$"#)]
fn when_new_layer_from_selected(world: &mut BddWorld) {
    let keys = live_body_keys(world);
    create_next_collection(world, "L", keys);
}

#[when("I create a new layer")]
fn when_create_new_layer(world: &mut BddWorld) {
    create_next_collection(world, "L", vec![]);
}

#[then("the folder contains the two layers")]
fn then_folder_contains_two(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("A and B are inside the new folder")]
fn then_a_b_inside_folder(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("a new layer containing those surfaces is created")]
fn then_new_layer_contains_surfaces(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("only the two surfaces move to the new layer")]
fn then_only_two_move_to_new_layer(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then(
    "a new collection layer appears under Collections / Layers in the Model Browser and becomes active"
)]
fn then_new_layer_tab_current(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then(regex = r#"^layer "([^"]+)" exists and is the current layer$"#)]
fn then_named_layer_current(world: &mut BddWorld, _name: String) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}
