// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Layer Manager selection, color, pick state,
//! toggle-unused, undo-assign, and visibility features.

use super::world::{AssignUndoRecord, MenuWs2World};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{DEFAULT_LAYER_ID, LayerPickState};
use std::collections::BTreeSet;

// --- menu-layers-pick-objects ---

#[given(regex = r#"^layer "([^"]+)" holding four surfaces$"#)]
fn given_layer_four_surfaces(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    for i in 1..=4 {
        world.add_surface(&format!("body_s{i}"), i as f64, id);
    }
    world.selected_layer_ids = BTreeSet::from([id]);
}

#[given("a layer with one visible and one invisible surface")]
fn given_layer_vis_and_invis(world: &mut MenuWs2World) {
    let id = world.ensure_layer("MixedVis");
    world.add_surface("vis_s", 0.0, id);
    world.add_surface("invis_s", 2.0, id);
    world.individually_hidden.insert("invis_s".into());
    world.selected_layer_ids = BTreeSet::from([id]);
}

#[when(regex = r#"^I pick (?:the layer's|its) objects$"#)]
fn when_pick_layer_objects(world: &mut MenuWs2World) {
    world.picked_surfaces.clear();
    let ids: Vec<u32> = world.selected_layer_ids.iter().copied().collect();
    for id in ids {
        if let Some(layer) = world.studio.layers.layer(id) {
            let members: Vec<String> = layer.members.iter().cloned().collect();
            for m in members {
                if world.is_surface_pickable(&m) {
                    world.picked_surfaces.insert(m);
                }
            }
        }
    }
}

#[then("the four surfaces are picked")]
fn then_four_surfaces_picked(world: &mut MenuWs2World) {
    assert_eq!(world.picked_surfaces.len(), 4);
}

#[then("only the visible surface is picked")]
fn then_only_visible_picked(world: &mut MenuWs2World) {
    assert_eq!(world.picked_surfaces.len(), 1);
    assert!(world.picked_surfaces.contains("vis_s"));
}

// --- menu-layers-range ---

#[given("layers numbered 1 to 10")]
fn given_layers_1_to_10(world: &mut MenuWs2World) {
    for n in 1..=10 {
        world.ensure_layer(&format!("L{n}"));
    }
}

#[when(regex = r#"^I select layer range (?:From )?(\d+) [Tt]o (\d+)$"#)]
fn when_select_layer_range(world: &mut MenuWs2World, a: u32, b: u32) {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    for n in 1..=hi.max(10) {
        world.ensure_layer(&format!("L{n}"));
    }
    world.selected_layer_ids.clear();
    for n in lo..=hi {
        let id = world
            .studio
            .layers
            .layer_by_name(&format!("L{n}"))
            .expect("Ln")
            .id;
        world.selected_layer_ids.insert(id);
    }
}

#[then("layers 3, 4, 5 and 6 are selected")]
fn then_layers_3_to_6_selected(world: &mut MenuWs2World) {
    assert_eq!(world.selected_layer_ids.len(), 4);
    for n in 3..=6 {
        let id = world
            .studio
            .layers
            .layer_by_name(&format!("L{n}"))
            .expect("Ln")
            .id;
        assert!(world.selected_layer_ids.contains(&id));
    }
}

#[then("layers L3 to L8 are selected")]
fn then_layers_l3_to_l8_selected(world: &mut MenuWs2World) {
    assert_eq!(world.selected_layer_ids.len(), 6);
    for n in 3..=8 {
        let id = world
            .studio
            .layers
            .layer_by_name(&format!("L{n}"))
            .expect("Ln")
            .id;
        assert!(world.selected_layer_ids.contains(&id));
    }
}

// --- menu-layers-select ---

#[given(regex = r#"^a picked surface on layer "([^"]+)"$"#)]
fn given_picked_surface_on_named_layer(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("picked_on_body", 0.0, id);
    world.picked_surfaces = BTreeSet::from(["picked_on_body".into()]);
}

#[given("surfaces on layers A and B are picked")]
fn given_surfaces_on_a_and_b_picked(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    let b = world.ensure_layer("B");
    world.add_surface("surf_on_a", 0.0, a);
    world.add_surface("surf_on_b", 2.0, b);
    world.picked_surfaces = BTreeSet::from(["surf_on_a".into(), "surf_on_b".into()]);
}

#[when(regex = r#"^I (?:select layers picked by objects|choose Layers Picked By Objects)$"#)]
fn when_select_layers_by_picked(world: &mut MenuWs2World) {
    world.selected_layer_ids.clear();
    for surf in &world.picked_surfaces {
        if let Some(layer) = world.studio.layers.layer_of_object(surf) {
            world.selected_layer_ids.insert(layer.id);
        }
    }
}

#[then(regex = r#"^layer "([^"]+)" is selected$"#)]
fn then_named_layer_selected(world: &mut MenuWs2World, name: String) {
    let id = world.studio.layers.layer_by_name(&name).expect("layer").id;
    assert!(world.selected_layer_ids.contains(&id));
}

#[then("layers A and B are selected")]
fn then_layers_a_b_selected(world: &mut MenuWs2World) {
    let a = world.studio.layers.layer_by_name("A").expect("A").id;
    let b = world.studio.layers.layer_by_name("B").expect("B").id;
    assert!(world.selected_layer_ids.contains(&a));
    assert!(world.selected_layer_ids.contains(&b));
}

// --- menu-layers-set-colors ---

#[given("three layers without colours")]
fn given_three_uncolored_layers(world: &mut MenuWs2World) {
    world.ensure_layer("C1");
    world.ensure_layer("C2");
    world.ensure_layer("C3");
    world.colored_layer_ids.clear();
}

#[given("layer A has a red colour and layer B has none")]
fn given_a_red_b_none(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.ensure_layer("B");
    world
        .studio
        .layers
        .set_color(a, [1.0, 0.0, 0.0, 1.0])
        .expect("set red");
    world.colored_layer_ids.insert(a);
}

#[when("I assign random layer colours")]
fn when_assign_random_colors(world: &mut MenuWs2World) {
    let palette: [[f32; 4]; 6] = [
        [0.1, 0.6, 0.9, 1.0],
        [0.2, 0.8, 0.3, 1.0],
        [0.9, 0.6, 0.1, 1.0],
        [0.7, 0.2, 0.8, 1.0],
        [0.1, 0.8, 0.8, 1.0],
        [0.9, 0.3, 0.5, 1.0],
    ];
    let uncolored: Vec<u32> = world
        .studio
        .layers
        .layers()
        .filter(|l| l.id != DEFAULT_LAYER_ID && !world.colored_layer_ids.contains(&l.id))
        .map(|l| l.id)
        .collect();
    for (idx, id) in uncolored.into_iter().enumerate() {
        let color = palette[idx % palette.len()];
        world.studio.layers.set_color(id, color).expect("set color");
        world.colored_layer_ids.insert(id);
    }
}

#[then("each layer receives a distinct colour")]
fn then_each_layer_distinct_color(world: &mut MenuWs2World) {
    let mut colors = Vec::new();
    for name in ["C1", "C2", "C3"] {
        let c = world
            .studio
            .layers
            .layer_by_name(name)
            .expect(name)
            .color_rgba;
        assert!(!colors.contains(&c), "duplicate color {c:?}");
        colors.push(c);
    }
}

#[then("A stays red and B gets a colour")]
fn then_a_red_b_colored(world: &mut MenuWs2World) {
    let a = world.studio.layers.layer_by_name("A").expect("A");
    let b = world.studio.layers.layer_by_name("B").expect("B");
    assert_eq!(a.color_rgba, [1.0, 0.0, 0.0, 1.0]);
    assert!(world.colored_layer_ids.contains(&b.id));
    assert_ne!(b.color_rgba, [0.5, 0.5, 0.5, 1.0]);
}

// --- menu-layers-set-state ---

#[given("a pickable layer")]
fn given_pickable_layer(world: &mut MenuWs2World) {
    let id = world.ensure_layer("PickableLayer");
    world.add_surface("ref_test_surf", 0.0, id);
    world.selected_layer_ids = BTreeSet::from([id]);
}

#[given("a picked surface on layer A")]
fn given_picked_surface_on_a(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.add_surface("surf_a", 0.0, a);
    world.picked_surfaces = BTreeSet::from(["surf_a".into()]);
    world.selected_layer_ids = BTreeSet::from([a]);
}

#[when("I set it to the reference state")]
fn when_set_selected_to_reference(world: &mut MenuWs2World) {
    let ids: Vec<u32> = world.selected_layer_ids.iter().copied().collect();
    for id in ids {
        world
            .studio
            .layers
            .set_pick_state(id, LayerPickState::Reference)
            .expect("reference state");
    }
    world.prune_unpickable_selection();
}

#[when("I set layer A to Reference")]
fn when_set_a_to_reference(world: &mut MenuWs2World) {
    let a = world.studio.layers.layer_by_name("A").expect("A").id;
    world
        .studio
        .layers
        .set_pick_state(a, LayerPickState::Reference)
        .expect("reference");
    world.prune_unpickable_selection();
}

#[then("its objects are visible but cannot be picked")]
fn then_visible_not_pickable(world: &mut MenuWs2World) {
    assert!(world.is_surface_drawn("ref_test_surf"));
    assert!(!world.is_surface_pickable("ref_test_surf"));
}

#[then("the surface is deselected")]
fn then_surface_deselected(world: &mut MenuWs2World) {
    assert!(!world.picked_surfaces.contains("surf_a"));
}

// --- menu-layers-toggle-unused ---

#[given("an empty layer appears in the layer bar")]
fn given_empty_layer_in_bar(world: &mut MenuWs2World) {
    let id = world.ensure_layer("UnusedLayer");
    world.hide_unused_layers = false;
    assert!(world.is_layer_visible_in_bar(id));
}

#[given("unused layers are hidden and layer A is empty")]
fn given_unused_hidden_a_empty(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.hide_unused_layers = true;
    assert!(!world.is_layer_visible_in_bar(a));
}

#[when("I toggle unused layers")]
fn when_toggle_unused_layers(world: &mut MenuWs2World) {
    world.hide_unused_layers = !world.hide_unused_layers;
}

#[when("I assign a surface to layer A")]
fn when_assign_surface_to_a(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.add_surface("surf_for_a", 0.0, a);
}

#[then("the empty layer is hidden from the layer bar")]
fn then_empty_layer_hidden_in_bar(world: &mut MenuWs2World) {
    let id = world
        .studio
        .layers
        .layer_by_name("UnusedLayer")
        .expect("UnusedLayer")
        .id;
    assert!(!world.is_layer_visible_in_bar(id));
}

#[then("layer A appears in the Layer Bar")]
fn then_a_appears_in_layer_bar(world: &mut MenuWs2World) {
    let a = world.studio.layers.layer_by_name("A").expect("A").id;
    assert!(world.is_layer_visible_in_bar(a));
}

// --- menu-layers-undo-assign ---

#[given(regex = r#"^two surfaces just assigned to layer "([^"]+)"$"#)]
fn given_two_surfaces_just_assigned(world: &mut MenuWs2World, name: String) {
    let src1 = world.ensure_layer("Prev1");
    let src2 = world.ensure_layer("Prev2");
    let dst = world.ensure_layer(&name);
    world.add_surface("u_surf1", 0.0, src1);
    world.add_surface("u_surf2", 2.0, src2);
    world.undo_assign_stack.push(AssignUndoRecord {
        moves: vec![("u_surf1".into(), src1), ("u_surf2".into(), src2)],
    });
    world
        .studio
        .layers
        .assign_object("u_surf1", dst)
        .expect("assign 1");
    world
        .studio
        .layers
        .assign_object("u_surf2", dst)
        .expect("assign 2");
}

#[given("a surface moved from layer A to B and layer A then deleted")]
fn given_moved_a_to_b_a_deleted(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    let b = world.ensure_layer("B");
    world.add_surface("moved_surf", 0.0, a);
    world.undo_assign_stack.push(AssignUndoRecord {
        moves: vec![("moved_surf".into(), a)],
    });
    world
        .studio
        .layers
        .assign_object("moved_surf", b)
        .expect("move to B");
    world.studio.layers.delete_layer(a).expect("delete A");
}

#[when(regex = r#"^I undo (?:the assignment|assign)$"#)]
fn when_undo_assign(world: &mut MenuWs2World) {
    let record = world.undo_assign_stack.pop().expect("undo assign record");
    for (obj, prev_layer) in record.moves {
        let target = if world.studio.layers.layer(prev_layer).is_some() {
            prev_layer
        } else {
            DEFAULT_LAYER_ID
        };
        world
            .studio
            .layers
            .assign_object(&obj, target)
            .expect("restore");
    }
}

#[then("the surfaces return to their previous layers")]
fn then_surfaces_return_previous_layers(world: &mut MenuWs2World) {
    assert_eq!(
        world.studio.layers.layer_of_object("u_surf1").unwrap().name,
        "Prev1"
    );
    assert_eq!(
        world.studio.layers.layer_of_object("u_surf2").unwrap().name,
        "Prev2"
    );
}

#[then("the surface goes to the Default Layer")]
fn then_surface_goes_to_default(world: &mut MenuWs2World) {
    assert_eq!(
        world
            .studio
            .layers
            .layer_of_object("moved_surf")
            .unwrap()
            .id,
        DEFAULT_LAYER_ID
    );
}

// --- menu-layers-visibility ---

#[given(regex = r#"^layer "([^"]+)" is visible$"#)]
fn given_layer_visible(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("vis_body_s", 0.0, id);
    world
        .studio
        .layers
        .set_visibility(id, true)
        .expect("visible");
    world.selected_layer_ids = BTreeSet::from([id]);
}

#[given("a layer with an individually invisible surface")]
fn given_layer_individually_invisible(world: &mut MenuWs2World) {
    let id = world.ensure_layer("IndVisLayer");
    world.add_surface("indiv_hidden_surf", 0.0, id);
    world.individually_hidden.insert("indiv_hidden_surf".into());
    world.selected_layer_ids = BTreeSet::from([id]);
}

#[when("I hide it")]
fn when_hide_layer(world: &mut MenuWs2World) {
    let id = *world.selected_layer_ids.iter().next().expect("layer");
    world.studio.layers.set_visibility(id, false).expect("hide");
}

#[when("I hide and then show the layer")]
fn when_hide_and_show_layer(world: &mut MenuWs2World) {
    let id = *world.selected_layer_ids.iter().next().expect("layer");
    world.studio.layers.set_visibility(id, false).expect("hide");
    world.studio.layers.set_visibility(id, true).expect("show");
}

#[then("its objects are not drawn and showing it restores them")]
fn then_hidden_and_restored(world: &mut MenuWs2World) {
    assert!(!world.is_surface_drawn("vis_body_s"));
    let id = *world.selected_layer_ids.iter().next().expect("layer");
    world.studio.layers.set_visibility(id, true).expect("show");
    assert!(world.is_surface_drawn("vis_body_s"));
}

#[then("that surface is still invisible")]
fn then_surface_still_invisible(world: &mut MenuWs2World) {
    assert!(!world.is_surface_drawn("indiv_hidden_surf"));
}
