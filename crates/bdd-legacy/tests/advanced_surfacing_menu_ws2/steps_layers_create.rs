// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Layer Manager creation features
//! (new, new-folder, new-from-selected) — routed through `DesktopOwner`.

use super::world::MenuWs2World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::DEFAULT_LAYER_ID;
use std::collections::BTreeSet;

#[given("three layers")]
fn given_three_layers(world: &mut MenuWs2World) {
    world.ensure_layer("L1");
    world.ensure_layer("L2");
    world.ensure_layer("L3");
}

#[given("layers A and B are selected")]
fn given_layers_a_b_selected(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    let b = world.ensure_layer("B");
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([a, b]);
}

#[given("two picked surfaces")]
fn given_two_picked_surfaces(world: &mut MenuWs2World) {
    world.add_surface("sel_s1", 0.0, DEFAULT_LAYER_ID);
    world.add_surface("sel_s2", 2.0, DEFAULT_LAYER_ID);
    world.owner.surfacing_scene_mut().selection = vec!["sel_s1".into(), "sel_s2".into()];
}

#[given("two surfaces are picked and layer A is selected")]
fn given_two_picked_and_layer_a_selected(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.add_surface("other_on_a", 5.0, a);
    world.add_surface("picked_s1", 0.0, DEFAULT_LAYER_ID);
    world.add_surface("picked_s2", 2.0, DEFAULT_LAYER_ID);
    world.owner.surfacing_scene_mut().selection = vec!["picked_s1".into(), "picked_s2".into()];
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([a]);
}

#[given("only the default layer exists")]
fn given_only_default_layer(world: &mut MenuWs2World) {
    assert_eq!(world.owner.studio_shell().layers.len(), 1);
}

#[when("I create a folder and move two layers into it")]
fn when_create_folder_and_move_two(world: &mut MenuWs2World) {
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    let l1 = layers.layer_by_name("L1").expect("L1").id;
    let l2 = layers.layer_by_name("L2").expect("L2").id;
    ws.create_folder("Folder1", None, BTreeSet::from([l1, l2]));
}

#[when("I create a new folder")]
fn when_create_new_folder(world: &mut MenuWs2World) {
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    let moved = ws.selected_layer_ids.clone();
    ws.create_folder("Folder1", None, moved);
}

#[when(regex = r#"^I create a new layer from selected(?: objects)?$"#)]
fn when_new_layer_from_selected(world: &mut MenuWs2World) {
    let picked = world.owner.surfacing_scene().selection.clone();
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.create_layer_from_objects(layers, "SelectedLayer", &picked)
        .expect("create layer from selected");
}

#[when("I create a new layer")]
fn when_create_new_layer(world: &mut MenuWs2World) {
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.create_auto_layer(layers).expect("create auto layer");
}

#[then("the folder contains the two layers")]
fn then_folder_contains_two(world: &mut MenuWs2World) {
    assert_eq!(
        world.owner.surfacing_layer_workspace().folders["Folder1"]
            .layer_ids
            .len(),
        2
    );
}

#[then("A and B are inside the new folder")]
fn then_a_b_inside_folder(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    let a = layers.layer_by_name("A").expect("A").id;
    let b = layers.layer_by_name("B").expect("B").id;
    let f = &world.owner.surfacing_layer_workspace().folders["Folder1"];
    assert!(f.layer_ids.contains(&a) && f.layer_ids.contains(&b));
}

#[then("a new layer containing those surfaces is created")]
fn then_new_layer_contains_surfaces(world: &mut MenuWs2World) {
    let l = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name("SelectedLayer")
        .expect("SelectedLayer");
    assert!(l.members.contains("sel_s1") && l.members.contains("sel_s2"));
}

#[then("only the two surfaces move to the new layer")]
fn then_only_two_move_to_new_layer(world: &mut MenuWs2World) {
    let l = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name("SelectedLayer")
        .expect("SelectedLayer");
    assert_eq!(l.members.len(), 2);
    assert!(l.members.contains("picked_s1") && l.members.contains("picked_s2"));
    assert!(!l.members.contains("other_on_a"));
}

#[then(
    "a new collection layer appears under Collections / Layers in the Model Browser and becomes active"
)]
fn then_new_layer_tab_current(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    assert!(layers.len() >= 2);
    assert_ne!(layers.active_layer_id(), DEFAULT_LAYER_ID);
}

#[then(regex = r#"^layer "([^"]+)" exists and is the current layer$"#)]
fn then_named_layer_current(world: &mut MenuWs2World, name: String) {
    let layers = &world.owner.studio_shell().layers;
    let l = layers.layer_by_name(&name).expect("layer exists");
    assert_eq!(layers.active_layer_id(), l.id);
}
