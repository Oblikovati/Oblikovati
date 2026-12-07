// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Layer Manager CRUD features
//! (assign, delete, delete-unused, delete-with-contents, duplicate, merge-duplicates)
//! — routed through `DesktopOwner::surfacing_layers_and_workspace_mut`.

use super::world::MenuWs2World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{DEFAULT_LAYER_ID, StudioGroupNode};
use std::collections::BTreeSet;

// --- menu-layers-assign ---

#[given(
    regex = r#"^two picked surfaces on the default layer and a current layer named "([^"]+)"$"#
)]
fn given_two_picked_default_current_layer(world: &mut MenuWs2World, name: String) {
    let lid = world.ensure_layer(&name);
    world
        .owner
        .studio_shell_mut()
        .layers
        .set_active_layer(lid)
        .expect("active layer");
    world.add_surface("surf_1", 0.0, DEFAULT_LAYER_ID);
    world.add_surface("surf_2", 2.0, DEFAULT_LAYER_ID);
    world.owner.surfacing_scene_mut().selection = vec!["surf_1".into(), "surf_2".into()];
}

#[given("a group with two child surfaces on layer A and current layer B")]
fn given_group_on_a_current_b(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    let b = world.ensure_layer("B");
    world
        .owner
        .studio_shell_mut()
        .layers
        .set_active_layer(b)
        .expect("active B");
    world.add_surface("child_1", 0.0, a);
    world.add_surface("child_2", 2.0, a);
    world
        .owner
        .studio_shell_mut()
        .layers
        .assign_object("group_1", a)
        .expect("assign group");
    let scene = world.owner.surfacing_scene_mut();
    scene.groups.insert(
        "group_1".into(),
        StudioGroupNode {
            children: vec!["child_1".into(), "child_2".into()],
            child_groups: Vec::new(),
            transform_mm: [0.0; 3],
        },
    );
    scene.selection = vec!["group_1".into()];
}

#[when("I assign objects")]
fn when_assign_objects(world: &mut MenuWs2World) {
    let active = world.owner.studio_shell().layers.active_layer_id();
    let targets = world.owner.surfacing_scene().selection.clone();
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.assign_objects_with_undo(layers, &targets, active)
        .expect("assign objects");
}

#[when("I assign the group")]
fn when_assign_group(world: &mut MenuWs2World) {
    let active = world.owner.studio_shell().layers.active_layer_id();
    let group = world.owner.surfacing_scene().selection[0].clone();
    let mut members = vec![group.clone()];
    if let Some(g) = world.owner.surfacing_scene().groups.get(&group) {
        members.extend(g.children.iter().cloned());
    }
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.assign_objects_with_undo(layers, &members, active)
        .expect("assign group and children");
}

#[then(regex = r#"^both surfaces belong to layer "([^"]+)"$"#)]
fn then_both_surfaces_on_layer(world: &mut MenuWs2World, name: String) {
    let layer = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name(&name)
        .expect("layer exists");
    assert!(layer.members.contains("surf_1"));
    assert!(layer.members.contains("surf_2"));
}

#[then("the group and both children are on layer B")]
fn then_group_and_children_on_b(world: &mut MenuWs2World) {
    let b = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name("B")
        .expect("layer B");
    assert!(b.members.contains("group_1"));
    assert!(b.members.contains("child_1"));
    assert!(b.members.contains("child_2"));
}

// --- menu-layers-delete-unused ---

#[given("two empty layers and one empty folder")]
fn given_two_empty_layers_and_folder(world: &mut MenuWs2World) {
    world.ensure_layer("Empty1");
    world.ensure_layer("Empty2");
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.create_folder("EmptyFolder", None, BTreeSet::new());
}

#[given("a layer whose only object is invisible")]
fn given_layer_with_invisible_object(world: &mut MenuWs2World) {
    let id = world.ensure_layer("HiddenObjLayer");
    world.add_surface("hidden_only_surf", 0.0, id);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.individually_hidden.insert("hidden_only_surf".into());
}

#[when(regex = r#"^I delete unused layers(?: and folders)?$"#)]
fn when_delete_unused(world: &mut MenuWs2World) {
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.delete_unused(layers).expect("delete unused");
}

#[then("they are removed")]
fn then_unused_removed(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    assert!(layers.layer_by_name("Empty1").is_none());
    assert!(layers.layer_by_name("Empty2").is_none());
    assert!(
        !world
            .owner
            .surfacing_layer_workspace()
            .folders
            .contains_key("EmptyFolder")
    );
}

#[then("the layer is kept")]
fn then_layer_kept(world: &mut MenuWs2World) {
    assert!(
        world
            .owner
            .studio_shell()
            .layers
            .layer_by_name("HiddenObjLayer")
            .is_some()
    );
}

// --- menu-layers-delete & menu-layers-delete-with-contents & menu-layers-duplicate ---

#[given(regex = r#"^layer "([^"]+)" with two surfaces$"#)]
fn given_layer_with_two_surfaces(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("body_s1", 0.0, id);
    world.add_surface("body_s2", 2.0, id);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[given("a folder with a subfolder containing a layer with a surface")]
fn given_nested_folder_with_surface(world: &mut MenuWs2World) {
    let lid = world.ensure_layer("NestedLayer");
    world.add_surface("nested_surf", 0.0, lid);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.create_folder("ParentFolder", None, BTreeSet::new());
    ws.create_folder(
        "SubFolder",
        Some("ParentFolder".into()),
        BTreeSet::from([lid]),
    );
}

#[given("layer A is current and contains a surface")]
fn given_layer_a_current_with_surface(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world
        .owner
        .studio_shell_mut()
        .layers
        .set_active_layer(a)
        .expect("active A");
    world.add_surface("a_surf", 0.0, a);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids.insert(a);
}

#[given(regex = r#"^a layer "([^"]+)"$"#)]
fn given_a_layer(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("body_obj", 0.0, id);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[when("I delete the layer with its contents")]
fn when_delete_layer_with_contents(world: &mut MenuWs2World) {
    let ids: Vec<u32> = world
        .owner
        .surfacing_layer_workspace()
        .selected_layer_ids
        .iter()
        .copied()
        .collect();
    let mut removed_objs = Vec::new();
    {
        let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
        for id in ids {
            removed_objs.extend(
                ws.delete_layer_with_contents(layers, id)
                    .expect("delete layer with contents"),
            );
        }
    }
    let surfaces = &mut world.owner.surfacing_scene_mut().surfaces;
    for obj in removed_objs {
        surfaces.remove(&obj);
    }
}

#[when("I delete the folder with contents and confirm")]
fn when_delete_folder_with_contents(world: &mut MenuWs2World) {
    let removed_objs = {
        let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
        ws.delete_folder_with_contents(layers, "ParentFolder")
    };
    let surfaces = &mut world.owner.surfacing_scene_mut().surfaces;
    for obj in removed_objs {
        surfaces.remove(&obj);
    }
}

#[when("I delete the layer")]
fn when_delete_layer_keep_contents(world: &mut MenuWs2World) {
    let ids: Vec<u32> = world
        .owner
        .surfacing_layer_workspace()
        .selected_layer_ids
        .iter()
        .copied()
        .collect();
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    for id in ids {
        layers.delete_layer(id).expect("delete layer");
        ws.selected_layer_ids.remove(&id);
    }
}

#[when("I delete layer A and confirm")]
fn when_delete_layer_a_confirm(world: &mut MenuWs2World) {
    let layers = &mut world.owner.studio_shell_mut().layers;
    let id = layers.layer_by_name("A").expect("layer A").id;
    layers.delete_layer(id).expect("delete A");
}

#[when(regex = r#"^I duplicate it(?: with contents)?$"#)]
fn when_duplicate_layer(world: &mut MenuWs2World) {
    let src_id = *world
        .owner
        .surfacing_layer_workspace()
        .selected_layer_ids
        .iter()
        .next()
        .expect("selected layer");
    let (dst_id, idx, members) = {
        let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
        ws.duplicate_layer_plan(layers, src_id)
            .expect("duplicate layer")
    };
    for (i, member) in members.iter().enumerate() {
        let dup_name = format!("{member}_copy_{idx}");
        world.add_surface(&dup_name, 4.0 + i as f64, dst_id);
    }
}

#[then("the layer and both surfaces are removed")]
fn then_layer_and_surfaces_removed(world: &mut MenuWs2World) {
    assert!(
        world
            .owner
            .studio_shell()
            .layers
            .layer_by_name("body")
            .is_none()
    );
    let surfaces = &world.owner.surfacing_scene().surfaces;
    assert!(!surfaces.contains_key("body_s1"));
    assert!(!surfaces.contains_key("body_s2"));
}

#[then("the folder, subfolder, layer and surface are all removed")]
fn then_nested_folder_removed(world: &mut MenuWs2World) {
    let ws = world.owner.surfacing_layer_workspace();
    assert!(!ws.folders.contains_key("ParentFolder"));
    assert!(!ws.folders.contains_key("SubFolder"));
    assert!(
        world
            .owner
            .studio_shell()
            .layers
            .layer_by_name("NestedLayer")
            .is_none()
    );
    assert!(
        !world
            .owner
            .surfacing_scene()
            .surfaces
            .contains_key("nested_surf")
    );
}

#[then("the layer is removed and its surfaces remain on the default layer")]
fn then_layer_removed_surfaces_on_default(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    assert!(layers.layer_by_name("body").is_none());
    let def = layers.layer(DEFAULT_LAYER_ID).expect("default");
    assert!(def.members.contains("body_s1"));
    assert!(def.members.contains("body_s2"));
}

#[then("the surface is on the Default Layer and the Default Layer is current")]
fn then_surface_on_default_and_current(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    assert_eq!(layers.active_layer_id(), DEFAULT_LAYER_ID);
    let def = layers.layer(DEFAULT_LAYER_ID).expect("default");
    assert!(def.members.contains("a_surf"));
}

#[then("a copy layer with copies of both surfaces exists")]
fn then_copy_layer_with_two_copies(world: &mut MenuWs2World) {
    let copy = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name("body#2")
        .expect("body#2");
    assert_eq!(copy.members.len(), 2);
}

#[then(regex = r#"^a layer "([^"]+)" exists with copies of its objects$"#)]
fn then_derived_layer_exists_with_copies(world: &mut MenuWs2World, name: String) {
    let copy = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name(&name)
        .expect("derived layer");
    assert!(!copy.members.is_empty());
}

// --- menu-layers-merge-duplicates ---

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)"$"#)]
fn given_two_layers_dup(world: &mut MenuWs2World, l1: String, l2: String) {
    let id1 = world.ensure_layer(&l1);
    let id2 = world.ensure_layer(&l2);
    world.add_surface("orig_surf", 0.0, id1);
    world.add_surface("dup_surf", 2.0, id2);
}

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)" and no "([^"]+)"$"#)]
fn given_orphan_duplicate_layers(world: &mut MenuWs2World, l1: String, l2: String, base: String) {
    assert!(
        world
            .owner
            .studio_shell()
            .layers
            .layer_by_name(&base)
            .is_none()
    );
    let id1 = world.ensure_layer(&l1);
    let id2 = world.ensure_layer(&l2);
    world.add_surface("orphan_s2", 0.0, id1);
    world.add_surface("orphan_s3", 2.0, id2);
}

#[when("I merge duplicate layers")]
fn when_merge_duplicate_layers(world: &mut MenuWs2World) {
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.merge_duplicate_layers(layers)
        .expect("merge duplicate layers");
}

#[then(regex = r#"^all objects are on "([^"]+)" and "([^"]+)" is deleted$"#)]
fn then_merged_onto_base(world: &mut MenuWs2World, base: String, dup: String) {
    let layers = &world.owner.studio_shell().layers;
    let b = layers.layer_by_name(&base).expect("base layer");
    assert!(b.members.contains("orig_surf"));
    assert!(b.members.contains("dup_surf"));
    assert!(layers.layer_by_name(&dup).is_none());
}

#[then(regex = r#"^one layer "([^"]+)" holds all their objects$"#)]
fn then_one_base_holds_all(world: &mut MenuWs2World, base: String) {
    let layers = &world.owner.studio_shell().layers;
    let b = layers.layer_by_name(&base).expect("base layer");
    assert!(b.members.contains("orphan_s2"));
    assert!(b.members.contains("orphan_s3"));
    assert!(layers.layer_by_name("body#2").is_none());
    assert!(layers.layer_by_name("body#3").is_none());
}
