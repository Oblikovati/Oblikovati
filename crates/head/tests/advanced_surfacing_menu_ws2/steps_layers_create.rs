// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Layer Manager creation features
//! (new, new-folder, new-from-selected).

use super::world::{LayerFolder, MenuWs2World};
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
    world.selected_layer_ids = BTreeSet::from([a, b]);
}

#[given("two picked surfaces")]
fn given_two_picked_surfaces(world: &mut MenuWs2World) {
    world.add_surface("sel_s1", 0.0, DEFAULT_LAYER_ID);
    world.add_surface("sel_s2", 2.0, DEFAULT_LAYER_ID);
    world.picked_surfaces = BTreeSet::from(["sel_s1".into(), "sel_s2".into()]);
}

#[given("two surfaces are picked and layer A is selected")]
fn given_two_picked_and_layer_a_selected(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.add_surface("other_on_a", 5.0, a);
    world.add_surface("picked_s1", 0.0, DEFAULT_LAYER_ID);
    world.add_surface("picked_s2", 2.0, DEFAULT_LAYER_ID);
    world.picked_surfaces = BTreeSet::from(["picked_s1".into(), "picked_s2".into()]);
    world.selected_layer_ids = BTreeSet::from([a]);
}

#[given("only the default layer exists")]
fn given_only_default_layer(world: &mut MenuWs2World) {
    assert_eq!(world.studio.layers.len(), 1);
}

#[when("I create a folder and move two layers into it")]
fn when_create_folder_and_move_two(world: &mut MenuWs2World) {
    let l1 = world.studio.layers.layer_by_name("L1").expect("L1").id;
    let l2 = world.studio.layers.layer_by_name("L2").expect("L2").id;
    world.folders.insert(
        "Folder1".into(),
        LayerFolder {
            name: "Folder1".into(),
            parent: None,
            layer_ids: BTreeSet::from([l1, l2]),
        },
    );
}

#[when("I create a new folder")]
fn when_create_new_folder(world: &mut MenuWs2World) {
    let moved = world.selected_layer_ids.clone();
    world.folders.insert(
        "Folder1".into(),
        LayerFolder {
            name: "Folder1".into(),
            parent: None,
            layer_ids: moved,
        },
    );
}

#[when(regex = r#"^I create a new layer from selected(?: objects)?$"#)]
fn when_new_layer_from_selected(world: &mut MenuWs2World) {
    let lid = world.ensure_layer("SelectedLayer");
    let picked: Vec<String> = world.picked_surfaces.iter().cloned().collect();
    for s in picked {
        world
            .studio
            .layers
            .assign_object(&s, lid)
            .expect("move picked");
    }
    world.studio.layers.set_active_layer(lid).expect("active");
}

#[when("I create a new layer")]
fn when_create_new_layer(world: &mut MenuWs2World) {
    let mut idx = 1u32;
    let name = loop {
        let candidate = format!("L{idx}");
        if world.studio.layers.layer_by_name(&candidate).is_none() {
            break candidate;
        }
        idx += 1;
    };
    let lid = world.ensure_layer(&name);
    world
        .studio
        .layers
        .set_active_layer(lid)
        .expect("set active");
}

#[then("the folder contains the two layers")]
fn then_folder_contains_two(world: &mut MenuWs2World) {
    assert_eq!(world.folders["Folder1"].layer_ids.len(), 2);
}

#[then("A and B are inside the new folder")]
fn then_a_b_inside_folder(world: &mut MenuWs2World) {
    let a = world.studio.layers.layer_by_name("A").expect("A").id;
    let b = world.studio.layers.layer_by_name("B").expect("B").id;
    let f = &world.folders["Folder1"];
    assert!(f.layer_ids.contains(&a) && f.layer_ids.contains(&b));
}

#[then("a new layer containing those surfaces is created")]
fn then_new_layer_contains_surfaces(world: &mut MenuWs2World) {
    let l = world
        .studio
        .layers
        .layer_by_name("SelectedLayer")
        .expect("SelectedLayer");
    assert!(l.members.contains("sel_s1") && l.members.contains("sel_s2"));
}

#[then("only the two surfaces move to the new layer")]
fn then_only_two_move_to_new_layer(world: &mut MenuWs2World) {
    let l = world
        .studio
        .layers
        .layer_by_name("SelectedLayer")
        .expect("SelectedLayer");
    assert_eq!(l.members.len(), 2);
    assert!(l.members.contains("picked_s1") && l.members.contains("picked_s2"));
    assert!(!l.members.contains("other_on_a"));
}

#[then("a new layer tab appears and becomes current")]
fn then_new_layer_tab_current(world: &mut MenuWs2World) {
    assert!(world.studio.layers.len() >= 2);
    assert_ne!(world.studio.layers.active_layer_id(), DEFAULT_LAYER_ID);
}

#[then(regex = r#"^layer "([^"]+)" exists and is the current layer$"#)]
fn then_named_layer_current(world: &mut MenuWs2World, name: String) {
    let l = world
        .studio
        .layers
        .layer_by_name(&name)
        .expect("layer exists");
    assert_eq!(world.studio.layers.active_layer_id(), l.id);
}
