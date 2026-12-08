// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Layer Manager selection, color, pick state,
//! toggle-unused, undo-assign, and visibility features — routed through `DesktopOwner`.

use super::world::MenuWs2World;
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
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[given("a layer with one visible and one invisible surface")]
fn given_layer_vis_and_invis(world: &mut MenuWs2World) {
    let id = world.ensure_layer("MixedVis");
    world.add_surface("vis_s", 0.0, id);
    world.add_surface("invis_s", 2.0, id);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.individually_hidden.insert("invis_s".into());
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[when(regex = r#"^I pick (?:the layer's|its) objects$"#)]
fn when_pick_layer_objects(world: &mut MenuWs2World) {
    let picked: Vec<String> = world
        .owner
        .surfacing_layer_workspace()
        .pickable_objects_in_selected_layers(&world.owner.studio_shell().layers)
        .into_iter()
        .collect();
    world.owner.surfacing_scene_mut().selection = picked;
}

#[then("the four surfaces are picked")]
fn then_four_surfaces_picked(world: &mut MenuWs2World) {
    assert_eq!(world.owner.surfacing_scene().selection.len(), 4);
}

#[then("only the visible surface is picked")]
fn then_only_visible_picked(world: &mut MenuWs2World) {
    let sel = &world.owner.surfacing_scene().selection;
    assert_eq!(sel.len(), 1);
    assert!(sel.contains(&"vis_s".to_string()));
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
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.select_numbered_range(layers, a, b)
        .expect("select layer range");
}

#[then("layers 3, 4, 5 and 6 are selected")]
fn then_layers_3_to_6_selected(world: &mut MenuWs2World) {
    let selected = &world.owner.surfacing_layer_workspace().selected_layer_ids;
    let layers = &world.owner.studio_shell().layers;
    assert_eq!(selected.len(), 4);
    for n in 3..=6 {
        let id = layers.layer_by_name(&format!("L{n}")).expect("Ln").id;
        assert!(selected.contains(&id));
    }
}

#[then("layers L3 to L8 are selected")]
fn then_layers_l3_to_l8_selected(world: &mut MenuWs2World) {
    let selected = &world.owner.surfacing_layer_workspace().selected_layer_ids;
    let layers = &world.owner.studio_shell().layers;
    assert_eq!(selected.len(), 6);
    for n in 3..=8 {
        let id = layers.layer_by_name(&format!("L{n}")).expect("Ln").id;
        assert!(selected.contains(&id));
    }
}

// --- menu-layers-select ---

#[given(regex = r#"^a picked surface on layer "([^"]+)"$"#)]
fn given_picked_surface_on_named_layer(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("picked_on_body", 0.0, id);
    world.owner.surfacing_scene_mut().selection = vec!["picked_on_body".into()];
}

#[given("surfaces on layers A and B are picked")]
fn given_surfaces_on_a_and_b_picked(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    let b = world.ensure_layer("B");
    world.add_surface("surf_on_a", 0.0, a);
    world.add_surface("surf_on_b", 2.0, b);
    world.owner.surfacing_scene_mut().selection = vec!["surf_on_a".into(), "surf_on_b".into()];
}

#[when(regex = r#"^I (?:select layers picked by objects|choose Layers Picked By Objects)$"#)]
fn when_select_layers_by_picked(world: &mut MenuWs2World) {
    let picked: BTreeSet<String> = world
        .owner
        .surfacing_scene()
        .selection
        .iter()
        .cloned()
        .collect();
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.select_layers_of_objects(layers, &picked);
}

#[then(regex = r#"^layer "([^"]+)" is selected$"#)]
fn then_named_layer_selected(world: &mut MenuWs2World, name: String) {
    let id = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name(&name)
        .expect("layer")
        .id;
    assert!(
        world
            .owner
            .surfacing_layer_workspace()
            .selected_layer_ids
            .contains(&id)
    );
}

#[then("layers A and B are selected")]
fn then_layers_a_b_selected(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    let a = layers.layer_by_name("A").expect("A").id;
    let b = layers.layer_by_name("B").expect("B").id;
    let sel = &world.owner.surfacing_layer_workspace().selected_layer_ids;
    assert!(sel.contains(&a) && sel.contains(&b));
}

// --- menu-layers-set-colors ---

#[given("three layers without colours")]
fn given_three_uncolored_layers(world: &mut MenuWs2World) {
    world.ensure_layer("C1");
    world.ensure_layer("C2");
    world.ensure_layer("C3");
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.colored_layer_ids.clear();
}

#[given("layer A has a red colour and layer B has none")]
fn given_a_red_b_none(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.ensure_layer("B");
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.set_explicit_color(layers, a, [1.0, 0.0, 0.0, 1.0])
        .expect("set red");
}

#[when("I assign random layer colours")]
fn when_assign_random_colors(world: &mut MenuWs2World) {
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.assign_random_colors(layers)
        .expect("assign random colors");
}

#[then("each layer receives a distinct colour")]
fn then_each_layer_distinct_color(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    let mut colors = Vec::new();
    for name in ["C1", "C2", "C3"] {
        let c = layers.layer_by_name(name).expect(name).color_rgba;
        assert!(!colors.contains(&c), "duplicate color {c:?}");
        colors.push(c);
    }
}

#[then("A stays red and B gets a colour")]
fn then_a_red_b_colored(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    let a = layers.layer_by_name("A").expect("A");
    let b = layers.layer_by_name("B").expect("B");
    assert_eq!(a.color_rgba, [1.0, 0.0, 0.0, 1.0]);
    assert!(
        world
            .owner
            .surfacing_layer_workspace()
            .colored_layer_ids
            .contains(&b.id)
    );
    assert_ne!(b.color_rgba, [0.5, 0.5, 0.5, 1.0]);
}

// --- menu-layers-set-state ---

#[given("a pickable layer")]
fn given_pickable_layer(world: &mut MenuWs2World) {
    let id = world.ensure_layer("PickableLayer");
    world.add_surface("ref_test_surf", 0.0, id);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[given("a picked surface on layer A")]
fn given_picked_surface_on_a(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.add_surface("surf_a", 0.0, a);
    world.owner.surfacing_scene_mut().selection = vec!["surf_a".into()];
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([a]);
}

#[when("I set it to the reference state")]
fn when_set_selected_to_reference(world: &mut MenuWs2World) {
    {
        let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
        ws.set_selected_pick_state(layers, LayerPickState::Reference)
            .expect("reference state");
    }
    world.prune_unpickable_selection();
}

#[when("I set layer A to Reference")]
fn when_set_a_to_reference(world: &mut MenuWs2World) {
    {
        let layers = &mut world.owner.studio_shell_mut().layers;
        let a = layers.layer_by_name("A").expect("A").id;
        layers
            .set_pick_state(a, LayerPickState::Reference)
            .expect("reference");
    }
    world.prune_unpickable_selection();
}

#[then("its objects are visible but cannot be picked")]
fn then_visible_not_pickable(world: &mut MenuWs2World) {
    assert!(world.is_surface_drawn("ref_test_surf"));
    assert!(!world.is_surface_pickable("ref_test_surf"));
}

#[then("the surface is deselected")]
fn then_surface_deselected(world: &mut MenuWs2World) {
    assert!(
        !world
            .owner
            .surfacing_scene()
            .selection
            .contains(&"surf_a".to_string())
    );
}

// --- menu-layers-toggle-unused ---

#[given("an empty layer appears in the layer bar")]
fn given_empty_layer_in_bar(world: &mut MenuWs2World) {
    let id = world.ensure_layer("UnusedLayer");
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.hide_unused_layers = false;
    assert!(world.is_layer_visible_in_bar(id));
}

#[given("unused layers are hidden and layer A is empty")]
fn given_unused_hidden_a_empty(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.hide_unused_layers = true;
    assert!(!world.is_layer_visible_in_bar(a));
}

#[when("I toggle unused layers")]
fn when_toggle_unused_layers(world: &mut MenuWs2World) {
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.hide_unused_layers = !ws.hide_unused_layers;
}

#[when("I assign a surface to layer A")]
fn when_assign_surface_to_a(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    world.add_surface("surf_for_a", 0.0, a);
}

#[then("the empty layer is hidden from the layer bar")]
fn then_empty_layer_hidden_in_bar(world: &mut MenuWs2World) {
    let id = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name("UnusedLayer")
        .expect("UnusedLayer")
        .id;
    assert!(!world.is_layer_visible_in_bar(id));
}

#[then("layer A appears in the Layer Bar")]
fn then_a_appears_in_layer_bar(world: &mut MenuWs2World) {
    let a = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name("A")
        .expect("A")
        .id;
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
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.assign_objects_with_undo(layers, &["u_surf1".into(), "u_surf2".into()], dst)
        .expect("assign with undo");
}

#[given("a surface moved from layer A to B and layer A then deleted")]
fn given_moved_a_to_b_a_deleted(world: &mut MenuWs2World) {
    let a = world.ensure_layer("A");
    let b = world.ensure_layer("B");
    world.add_surface("moved_surf", 0.0, a);
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.assign_objects_with_undo(layers, &["moved_surf".into()], b)
        .expect("move to B");
    layers.delete_layer(a).expect("delete A");
}

#[when(regex = r#"^I undo (?:the assignment|assign)$"#)]
fn when_undo_assign(world: &mut MenuWs2World) {
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    assert!(ws.undo_assign(layers).expect("undo assign"));
}

#[then("the surfaces return to their previous layers")]
fn then_surfaces_return_previous_layers(world: &mut MenuWs2World) {
    let layers = &world.owner.studio_shell().layers;
    assert_eq!(layers.layer_of_object("u_surf1").unwrap().name, "Prev1");
    assert_eq!(layers.layer_of_object("u_surf2").unwrap().name, "Prev2");
}

#[then("the surface goes to the Default Layer")]
fn then_surface_goes_to_default(world: &mut MenuWs2World) {
    assert_eq!(
        world
            .owner
            .studio_shell()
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
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    layers.set_visibility(id, true).expect("visible");
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[given("a layer with an individually invisible surface")]
fn given_layer_individually_invisible(world: &mut MenuWs2World) {
    let id = world.ensure_layer("IndVisLayer");
    world.add_surface("indiv_hidden_surf", 0.0, id);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.individually_hidden.insert("indiv_hidden_surf".into());
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[when("I hide it")]
fn when_hide_layer(world: &mut MenuWs2World) {
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    let id = *ws.selected_layer_ids.iter().next().expect("layer");
    layers.set_visibility(id, false).expect("hide");
}

#[when("I hide and then show the layer")]
fn when_hide_and_show_layer(world: &mut MenuWs2World) {
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    let id = *ws.selected_layer_ids.iter().next().expect("layer");
    layers.set_visibility(id, false).expect("hide");
    layers.set_visibility(id, true).expect("show");
}

#[then("its objects are not drawn and showing it restores them")]
fn then_hidden_and_restored(world: &mut MenuWs2World) {
    assert!(!world.is_surface_drawn("vis_body_s"));
    let (layers, ws) = world.owner.surfacing_layers_and_workspace_mut();
    let id = *ws.selected_layer_ids.iter().next().expect("layer");
    layers.set_visibility(id, true).expect("show");
    assert!(world.is_surface_drawn("vis_body_s"));
}

#[then("that surface is still invisible")]
fn then_surface_still_invisible(world: &mut MenuWs2World) {
    assert!(!world.is_surface_drawn("indiv_hidden_surf"));
}
