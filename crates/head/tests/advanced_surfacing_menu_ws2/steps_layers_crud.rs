// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Layer Manager CRUD features
//! (assign, delete, delete-unused, delete-with-contents, duplicate, merge-duplicates,
//! new, new-folder, new-from-selected).

use super::world::{LayerFolder, MenuWs2World};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::DEFAULT_LAYER_ID;
use std::collections::{BTreeMap, BTreeSet};

// --- menu-layers-assign ---

#[given(
    regex = r#"^two picked surfaces on the default layer and a current layer named "([^"]+)"$"#
)]
fn given_two_picked_default_current_layer(world: &mut MenuWs2World, name: String) {
    let lid = world.ensure_layer(&name);
    world
        .studio
        .layers
        .set_active_layer(lid)
        .expect("active layer");
    world.add_surface("surf_1", 0.0, DEFAULT_LAYER_ID);
    world.add_surface("surf_2", 2.0, DEFAULT_LAYER_ID);
    world.picked_surfaces.insert("surf_1".into());
    world.picked_surfaces.insert("surf_2".into());
}

#[given("a group with two child surfaces on layer A and current layer B")]
fn given_group_on_a_current_b(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    let b = world.ensure_layer("B");
    world.studio.layers.set_active_layer(b).expect("active B");
    world.add_surface("child_1", 0.0, a);
    world.add_surface("child_2", 2.0, a);
    world
        .studio
        .layers
        .assign_object("group_1", a)
        .expect("assign group");
    world
        .groups
        .insert("group_1".into(), vec!["child_1".into(), "child_2".into()]);
    world.picked_group = Some("group_1".into());
}

#[when("I assign objects")]
fn when_assign_objects(world: &mut MenuWs2World) {
    let active = world.studio.layers.active_layer_id();
    let targets: Vec<String> = world.picked_surfaces.iter().cloned().collect();
    for s in targets {
        world
            .studio
            .layers
            .assign_object(&s, active)
            .expect("assign");
    }
}

#[when("I assign the group")]
fn when_assign_group(world: &mut MenuWs2World) {
    let active = world.studio.layers.active_layer_id();
    let group = world.picked_group.clone().expect("picked group");
    world
        .studio
        .layers
        .assign_object(&group, active)
        .expect("assign group");
    let children = world.groups.get(&group).cloned().unwrap_or_default();
    for child in children {
        world
            .studio
            .layers
            .assign_object(&child, active)
            .expect("assign child");
    }
}

#[then(regex = r#"^both surfaces belong to layer "([^"]+)"$"#)]
fn then_both_surfaces_on_layer(world: &mut MenuWs2World, name: String) {
    let layer = world
        .studio
        .layers
        .layer_by_name(&name)
        .expect("layer exists");
    assert!(layer.members.contains("surf_1"));
    assert!(layer.members.contains("surf_2"));
}

#[then("the group and both children are on layer B")]
fn then_group_and_children_on_b(world: &mut MenuWs2World) {
    let b = world.studio.layers.layer_by_name("B").expect("layer B");
    assert!(b.members.contains("group_1"));
    assert!(b.members.contains("child_1"));
    assert!(b.members.contains("child_2"));
}

// --- menu-layers-delete-unused ---

#[given("two empty layers and one empty folder")]
fn given_two_empty_layers_and_folder(world: &mut MenuWs2World) {
    world.ensure_layer("Empty1");
    world.ensure_layer("Empty2");
    world.folders.insert(
        "EmptyFolder".into(),
        LayerFolder {
            name: "EmptyFolder".into(),
            parent: None,
            layer_ids: BTreeSet::new(),
        },
    );
}

#[given("a layer whose only object is invisible")]
fn given_layer_with_invisible_object(world: &mut MenuWs2World) {
    let id = world.ensure_layer("HiddenObjLayer");
    world.add_surface("hidden_only_surf", 0.0, id);
    world.individually_hidden.insert("hidden_only_surf".into());
}

#[when(regex = r#"^I delete unused layers(?: and folders)?$"#)]
fn when_delete_unused(world: &mut MenuWs2World) {
    let empty_ids: Vec<u32> = world
        .studio
        .layers
        .layers()
        .filter(|l| l.id != DEFAULT_LAYER_ID && l.members.is_empty())
        .map(|l| l.id)
        .collect();
    for id in empty_ids {
        world
            .studio
            .layers
            .delete_layer(id)
            .expect("delete empty layer");
    }
    world.folders.retain(|_, f| !f.layer_ids.is_empty());
}

#[then("they are removed")]
fn then_unused_removed(world: &mut MenuWs2World) {
    assert!(world.studio.layers.layer_by_name("Empty1").is_none());
    assert!(world.studio.layers.layer_by_name("Empty2").is_none());
    assert!(!world.folders.contains_key("EmptyFolder"));
}

#[then("the layer is kept")]
fn then_layer_kept(world: &mut MenuWs2World) {
    assert!(
        world
            .studio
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
    world.selected_layer_ids.clear();
    world.selected_layer_ids.insert(id);
}

#[given("a folder with a subfolder containing a layer with a surface")]
fn given_nested_folder_with_surface(world: &mut MenuWs2World) {
    let lid = world.ensure_layer("NestedLayer");
    world.add_surface("nested_surf", 0.0, lid);
    world.folders.insert(
        "ParentFolder".into(),
        LayerFolder {
            name: "ParentFolder".into(),
            parent: None,
            layer_ids: BTreeSet::new(),
        },
    );
    world.folders.insert(
        "SubFolder".into(),
        LayerFolder {
            name: "SubFolder".into(),
            parent: Some("ParentFolder".into()),
            layer_ids: BTreeSet::from([lid]),
        },
    );
    world.target_folder = Some("ParentFolder".into());
}

#[given("layer A is current and contains a surface")]
fn given_layer_a_current_with_surface(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.studio.layers.set_active_layer(a).expect("active A");
    world.add_surface("a_surf", 0.0, a);
    world.selected_layer_ids.insert(a);
}

#[given(regex = r#"^a layer "([^"]+)"$"#)]
fn given_a_layer(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("body_obj", 0.0, id);
    world.selected_layer_ids.clear();
    world.selected_layer_ids.insert(id);
}

#[when("I delete the layer with its contents")]
fn when_delete_layer_with_contents(world: &mut MenuWs2World) {
    let ids: Vec<u32> = world.selected_layer_ids.iter().copied().collect();
    for id in ids {
        let removed = world.studio.layers.delete_layer(id).expect("delete layer");
        for m in &removed.members {
            world.surfaces.remove(m);
            world.studio.layers.remove_object(m);
        }
    }
}

#[when("I delete the folder with contents and confirm")]
fn when_delete_folder_with_contents(world: &mut MenuWs2World) {
    let root = world.target_folder.clone().expect("target folder");
    let to_remove: Vec<String> = world
        .folders
        .values()
        .filter(|f| f.name == root || f.parent.as_deref() == Some(root.as_str()))
        .map(|f| f.name.clone())
        .collect();
    for fname in to_remove {
        if let Some(folder) = world.folders.remove(&fname) {
            for lid in folder.layer_ids {
                if let Ok(removed) = world.studio.layers.delete_layer(lid) {
                    for m in &removed.members {
                        world.surfaces.remove(m);
                        world.studio.layers.remove_object(m);
                    }
                }
            }
        }
    }
}

#[when("I delete the layer")]
fn when_delete_layer_keep_contents(world: &mut MenuWs2World) {
    let ids: Vec<u32> = world.selected_layer_ids.iter().copied().collect();
    for id in ids {
        world.studio.layers.delete_layer(id).expect("delete layer");
    }
}

#[when("I delete layer A and confirm")]
fn when_delete_layer_a_confirm(world: &mut MenuWs2World) {
    let id = world.studio.layers.layer_by_name("A").expect("layer A").id;
    world.studio.layers.delete_layer(id).expect("delete A");
}

#[when(regex = r#"^I duplicate it(?: with contents)?$"#)]
fn when_duplicate_layer(world: &mut MenuWs2World) {
    let src_id = *world
        .selected_layer_ids
        .iter()
        .next()
        .expect("selected layer");
    let src = world
        .studio
        .layers
        .layer(src_id)
        .expect("src layer")
        .clone();
    let mut idx = 2u32;
    let copy_name = loop {
        let candidate = format!("{}#{idx}", src.name);
        if world.studio.layers.layer_by_name(&candidate).is_none() {
            break candidate;
        }
        idx += 1;
    };
    let dst_id = world.ensure_layer(&copy_name);
    for (i, member) in src.members.iter().enumerate() {
        let dup_name = format!("{member}_copy_{idx}");
        world.add_surface(&dup_name, 4.0 + i as f64, dst_id);
    }
}

#[then("the layer and both surfaces are removed")]
fn then_layer_and_surfaces_removed(world: &mut MenuWs2World) {
    assert!(world.studio.layers.layer_by_name("body").is_none());
    assert!(!world.surfaces.contains_key("body_s1"));
    assert!(!world.surfaces.contains_key("body_s2"));
}

#[then("the folder, subfolder, layer and surface are all removed")]
fn then_nested_folder_removed(world: &mut MenuWs2World) {
    assert!(!world.folders.contains_key("ParentFolder"));
    assert!(!world.folders.contains_key("SubFolder"));
    assert!(world.studio.layers.layer_by_name("NestedLayer").is_none());
    assert!(!world.surfaces.contains_key("nested_surf"));
}

#[then("the layer is removed and its surfaces remain on the default layer")]
fn then_layer_removed_surfaces_on_default(world: &mut MenuWs2World) {
    assert!(world.studio.layers.layer_by_name("body").is_none());
    let def = world
        .studio
        .layers
        .layer(DEFAULT_LAYER_ID)
        .expect("default");
    assert!(def.members.contains("body_s1"));
    assert!(def.members.contains("body_s2"));
}

#[then("the surface is on the Default Layer and the Default Layer is current")]
fn then_surface_on_default_and_current(world: &mut MenuWs2World) {
    assert_eq!(world.studio.layers.active_layer_id(), DEFAULT_LAYER_ID);
    let def = world
        .studio
        .layers
        .layer(DEFAULT_LAYER_ID)
        .expect("default");
    assert!(def.members.contains("a_surf"));
}

#[then("a copy layer with copies of both surfaces exists")]
fn then_copy_layer_with_two_copies(world: &mut MenuWs2World) {
    let copy = world.studio.layers.layer_by_name("body#2").expect("body#2");
    assert_eq!(copy.members.len(), 2);
}

#[then(regex = r#"^a layer "([^"]+)" exists with copies of its objects$"#)]
fn then_derived_layer_exists_with_copies(world: &mut MenuWs2World, name: String) {
    let copy = world
        .studio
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
    assert!(world.studio.layers.layer_by_name(&base).is_none());
    let id1 = world.ensure_layer(&l1);
    let id2 = world.ensure_layer(&l2);
    world.add_surface("orphan_s2", 0.0, id1);
    world.add_surface("orphan_s3", 2.0, id2);
}

#[when("I merge duplicate layers")]
fn when_merge_duplicate_layers(world: &mut MenuWs2World) {
    let mut groups: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for layer in world.studio.layers.layers() {
        if let Some((base, suffix)) = layer.name.rsplit_once('#')
            && suffix.chars().all(|c| c.is_ascii_digit())
        {
            groups.entry(base.to_string()).or_default().push(layer.id);
        }
    }
    for (base, dup_ids) in groups {
        let base_id = world.ensure_layer(&base);
        for dup_id in dup_ids {
            let members: Vec<String> = world
                .studio
                .layers
                .layer(dup_id)
                .map(|l| l.members.iter().cloned().collect())
                .unwrap_or_default();
            for m in members {
                world
                    .studio
                    .layers
                    .assign_object(&m, base_id)
                    .expect("move to base");
            }
            world
                .studio
                .layers
                .delete_layer(dup_id)
                .expect("delete dup");
        }
    }
}

#[then(regex = r#"^all objects are on "([^"]+)" and "([^"]+)" is deleted$"#)]
fn then_merged_onto_base(world: &mut MenuWs2World, base: String, dup: String) {
    let b = world
        .studio
        .layers
        .layer_by_name(&base)
        .expect("base layer");
    assert!(b.members.contains("orig_surf"));
    assert!(b.members.contains("dup_surf"));
    assert!(world.studio.layers.layer_by_name(&dup).is_none());
}

#[then(regex = r#"^one layer "([^"]+)" holds all their objects$"#)]
fn then_one_base_holds_all(world: &mut MenuWs2World, base: String) {
    let b = world
        .studio
        .layers
        .layer_by_name(&base)
        .expect("base layer");
    assert!(b.members.contains("orphan_s2"));
    assert!(b.members.contains("orphan_s3"));
    assert!(world.studio.layers.layer_by_name("body#2").is_none());
    assert!(world.studio.layers.layer_by_name("body#3").is_none());
}
