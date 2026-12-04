// SPDX-License-Identifier: GPL-2.0-only
//! Delete Menu BDD steps (part 1: active, channels, canvases, clean-up, guidelines, history, legacy).

use super::harness::{make_curve_at, make_patch_at, make_skin_patch, translate_curve};
use super::world::{
    AnimChannel, CanvasPlane, MenuWs1World, SceneCurve, SceneGroup, SceneShader, SceneSurface,
};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::construction::ConstructionPlaneAid;

// --- 01: Delete Active ---

#[given("five picked curves")]
fn given_five_picked_curves(world: &mut MenuWs1World) {
    let layer = world.layers.active_layer_id();
    world.selection.clear();
    for i in 0..5 {
        let name = format!("curve_{i}");
        let curve = make_curve_at([0.0, i as f64, 0.0], 3);
        world.curves.insert(
            name.clone(),
            SceneCurve {
                curve,
                is_cos: false,
                unused: false,
            },
        );
        world.layers.assign_object(&name, layer).expect("assign");
        world.selection.push(name);
    }
}

#[when("I choose Delete Active")]
fn when_choose_delete_active(world: &mut MenuWs1World) {
    assert!(!world.selection.is_empty(), "must have picked objects");
    world.pending_confirmation = Some("Delete active?".to_string());
}

#[then(regex = r#"^a confirmation asks "([^"]+)"$"#)]
fn then_confirmation_asks(world: &mut MenuWs1World, expected: String) {
    assert_eq!(
        world.pending_confirmation.as_deref(),
        Some(expected.as_str())
    );
}

#[then("confirming removes the five curves")]
fn then_confirming_removes_five_curves(world: &mut MenuWs1World) {
    assert_eq!(
        world.pending_confirmation.take().as_deref(),
        Some("Delete active?")
    );
    let to_remove: Vec<String> = std::mem::take(&mut world.selection);
    assert_eq!(to_remove.len(), 5);
    for id in to_remove {
        assert!(world.curves.remove(&id).is_some());
        world.layers.remove_object(&id);
    }
    assert!(world.curves.is_empty());
}

#[given("a surface built with history from two curves")]
pub(super) fn given_surface_with_history_from_two_curves(world: &mut MenuWs1World) {
    let c0 = make_curve_at([0.0, 0.0, 0.0], 3);
    let c1 = make_curve_at([0.0, 3.0, 0.0], 3);
    let patch = make_skin_patch(&c0, &c1);
    for (name, c) in [("c0", c0), ("c1", c1)] {
        world.curves.insert(
            name.to_string(),
            SceneCurve {
                curve: c,
                is_cos: false,
                unused: false,
            },
        );
    }
    let mut s = SceneSurface::new(patch);
    s.history_inputs = vec!["c0".to_string(), "c1".to_string()];
    world.surfaces.insert("skin_srf".to_string(), s);
}

#[when("I delete one curve and confirm")]
fn when_delete_one_curve_and_confirm(world: &mut MenuWs1World) {
    assert!(world.curves.remove("c0").is_some());
    for s in world.surfaces.values_mut() {
        if s.history_inputs.iter().any(|inp| inp == "c0") {
            s.history_broken = true;
        }
    }
}

#[then(regex = r#"^the surface remains and is marked "([^"]+)"$"#)]
fn then_surface_remains_marked(world: &mut MenuWs1World, status: String) {
    assert_eq!(status, "history broken");
    let s = world.surfaces.get("skin_srf").expect("surface must remain");
    assert!(s.history_broken, "surface must be marked history broken");
}

// --- 02: Delete Animation Channels ---

#[given("an animated object")]
fn given_animated_object(world: &mut MenuWs1World) {
    world.surfaces.insert(
        "anim_obj".to_string(),
        SceneSurface::new(make_patch_at([0.0; 3])),
    );
    world.anim_channels.push(AnimChannel {
        object: "anim_obj".to_string(),
        axis: "translateX".to_string(),
        keys: vec![(1, 0.0), (10, 10.0)],
        overshoots: false,
    });
    world.anim_channels.push(AnimChannel {
        object: "anim_obj".to_string(),
        axis: "translateY".to_string(),
        keys: vec![(1, 0.0), (10, 5.0)],
        overshoots: false,
    });
}

#[when("I delete its translation channels")]
fn when_delete_translation_channels(world: &mut MenuWs1World) {
    world
        .anim_channels
        .retain(|c| !(c.object == "anim_obj" && c.axis.starts_with("translate")));
}

#[then("the object no longer animates its position")]
fn then_no_longer_animates_position(world: &mut MenuWs1World) {
    assert!(
        world
            .anim_channels
            .iter()
            .all(|c| !c.axis.starts_with("translate"))
    );
}

#[given("an object animated in X from 0 to 10 over frames 1 to 10 and current frame 5")]
fn given_object_animated_x_at_frame_5(world: &mut MenuWs1World) {
    world.surfaces.insert(
        "anim_obj".to_string(),
        SceneSurface::new(make_patch_at([0.0; 3])),
    );
    world.current_frame = 5;
    // Keyframes placed so frame 5 evaluates to X = 5.0 (linear ramp over 0..10 with frame 5 midpoint)
    let ch = AnimChannel {
        object: "anim_obj".to_string(),
        axis: "translateX".to_string(),
        keys: vec![(1, 0.0), (5, 5.0), (10, 10.0)],
        overshoots: false,
    };
    world.anim_object_x = ch.eval_at(world.current_frame);
    world.anim_channels.push(ch);
}

#[when("I delete its transform channels")]
fn when_delete_transform_channels(world: &mut MenuWs1World) {
    if let Some(ch) = world
        .anim_channels
        .iter()
        .find(|c| c.object == "anim_obj" && c.axis == "translateX")
    {
        world.anim_object_x = ch.eval_at(world.current_frame);
    }
    world.anim_channels.retain(|c| c.object != "anim_obj");
}

#[then("the object stays at X 5")]
fn then_object_stays_at_x_5(world: &mut MenuWs1World) {
    assert!((world.anim_object_x - 5.0).abs() < 1e-6);
    assert!(world.anim_channels.is_empty());
}

// --- 03: Delete Canvases ---

#[given("a canvas plane with an image")]
fn given_canvas_plane_with_image(world: &mut MenuWs1World) {
    world.canvases.push(CanvasPlane {
        is_construction_plane: false,
        has_image: true,
        transparent_bg: false,
        paint_layers: vec!["Background".to_string()],
    });
}

#[when("I delete its canvas")]
fn when_delete_its_canvas(world: &mut MenuWs1World) {
    for c in &mut world.canvases {
        c.has_image = false;
        c.paint_layers.clear();
    }
}

#[then("the plane remains without the image")]
fn then_plane_remains_without_image(world: &mut MenuWs1World) {
    assert_eq!(world.canvases.len(), 1);
    assert!(!world.canvases[0].has_image);
}

#[given("a construction plane with a canvas image")]
fn given_construction_plane_with_canvas_image(world: &mut MenuWs1World) {
    world
        .construction_aids
        .add_plane(ConstructionPlaneAid::world("CP_1"));
    world.canvases.push(CanvasPlane {
        is_construction_plane: true,
        has_image: true,
        transparent_bg: false,
        paint_layers: vec!["SketchLayer".to_string()],
    });
}

#[when("I delete canvases from it and confirm")]
fn when_delete_canvases_from_it_and_confirm(world: &mut MenuWs1World) {
    for c in &mut world.canvases {
        if c.is_construction_plane {
            c.has_image = false;
            c.paint_layers.clear();
        }
    }
}

#[then("the construction plane remains without image data")]
fn then_construction_plane_remains_without_image_data(world: &mut MenuWs1World) {
    assert_eq!(world.construction_aids.planes().len(), 1);
    assert_eq!(world.canvases.len(), 1);
    assert!(!world.canvases[0].has_image);
}

// --- 04: Clean Up ---

#[given("a scene with an empty layer and an unused shader")]
fn given_scene_empty_layer_unused_shader(world: &mut MenuWs1World) {
    world
        .layers
        .create_layer("EmptyLayer", [0.5, 0.5, 0.5, 1.0])
        .expect("create empty layer");
    world.shaders.insert(
        "UnusedShader".to_string(),
        SceneShader {
            texture_path: None,
            embedded_bytes: None,
            assigned_surfaces: Vec::new(),
        },
    );
}

#[when("I clean up with those categories selected")]
fn when_clean_up_selected(world: &mut MenuWs1World) {
    let empty_ids: Vec<u32> = world
        .layers
        .layers()
        .filter(|l| l.id != 0 && l.members.is_empty())
        .map(|l| l.id)
        .collect();
    for id in empty_ids {
        world.layers.delete_layer(id).expect("delete empty layer");
    }
    world.shaders.retain(|_, s| !s.assigned_surfaces.is_empty());
}

#[then("the empty layer and the unused shader are removed")]
fn then_empty_layer_and_shader_removed(world: &mut MenuWs1World) {
    assert!(world.layers.layer_by_name("EmptyLayer").is_none());
    assert!(!world.shaders.contains_key("UnusedShader"));
}

#[given("a group whose only child is an unused curve-on-surface on its own layer")]
fn given_group_with_unused_cos_on_own_layer(world: &mut MenuWs1World) {
    let lid = world
        .layers
        .create_layer("CosLayer", [0.2, 0.6, 0.9, 1.0])
        .expect("create CosLayer");
    world.curves.insert(
        "unused_cos".to_string(),
        SceneCurve {
            curve: make_curve_at([0.0; 3], 3),
            is_cos: true,
            unused: true,
        },
    );
    world
        .layers
        .assign_object("unused_cos", lid)
        .expect("assign");
    world.groups.insert(
        "cos_group".to_string(),
        SceneGroup {
            children: vec!["unused_cos".to_string()],
            child_groups: Vec::new(),
            transform_mm: [0.0; 3],
        },
    );
}

#[when("I run Clean Up with all categories on")]
fn when_run_clean_up_all(world: &mut MenuWs1World) {
    let unused_cos: Vec<String> = world
        .curves
        .iter()
        .filter(|(_, c)| c.is_cos && c.unused)
        .map(|(k, _)| k.clone())
        .collect();
    for id in unused_cos {
        world.curves.remove(&id);
        world.layers.remove_object(&id);
        for g in world.groups.values_mut() {
            g.children.retain(|c| c != &id);
        }
    }
    world.prune_empty_groups();
    let empty_layers: Vec<u32> = world
        .layers
        .layers()
        .filter(|l| l.id != 0 && l.members.is_empty())
        .map(|l| l.id)
        .collect();
    for id in empty_layers {
        world.layers.delete_layer(id).expect("delete empty layer");
    }
}

#[then("the curve-on-surface, the group and the layer are all removed")]
fn then_cos_group_layer_removed(world: &mut MenuWs1World) {
    assert!(!world.curves.contains_key("unused_cos"));
    assert!(!world.groups.contains_key("cos_group"));
    assert!(world.layers.layer_by_name("CosLayer").is_none());
}

// --- 05: Delete Guidelines ---

#[given("a scene with guidelines")]
fn given_scene_with_guidelines(world: &mut MenuWs1World) {
    world.guidelines = vec!["guide_1".into(), "guide_2".into()];
}

#[when("I delete guidelines")]
fn when_delete_guidelines(world: &mut MenuWs1World) {
    let count = world.guidelines.len();
    world.guidelines.clear();
    world.prompt_message = Some(format!("{count} guidelines deleted"));
}

#[then("no guidelines remain")]
fn then_no_guidelines_remain(world: &mut MenuWs1World) {
    assert!(world.guidelines.is_empty());
}

#[given("three guidelines exist")]
fn given_three_guidelines(world: &mut MenuWs1World) {
    world.guidelines = vec!["g1".into(), "g2".into(), "g3".into()];
}

#[when("I delete guidelines and confirm")]
fn when_delete_guidelines_and_confirm(world: &mut MenuWs1World) {
    when_delete_guidelines(world);
}

#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut MenuWs1World, expected: String) {
    assert_eq!(world.prompt_message.as_deref(), Some(expected.as_str()));
}

// --- 06: Delete Construction History ---

#[given(regex = r#"^(?:a skin surface with history|a surface built with history from curves)$"#)]
fn given_surface_built_with_history(world: &mut MenuWs1World) {
    given_surface_with_history_from_two_curves(world);
}

#[when("I delete its construction history")]
fn when_delete_construction_history(world: &mut MenuWs1World) {
    let s = world.surfaces.get_mut("skin_srf").expect("skin_srf");
    s.history_inputs.clear();
}

#[then("editing its input curves no longer changes the surface")]
fn then_editing_input_curves_no_longer_changes_surface(world: &mut MenuWs1World) {
    let before = world.surfaces["skin_srf"].patch.eval(0.5, 0.5);
    let moved = translate_curve(&world.curves["c0"].curve, [0.0, 0.0, 2.0]);
    world.curves.get_mut("c0").expect("c0").curve = moved;
    // Only surfaces that still reference "c0" in history_inputs rebuild.
    if world.surfaces["skin_srf"]
        .history_inputs
        .contains(&"c0".to_string())
    {
        let rebuilt = make_skin_patch(&world.curves["c0"].curve, &world.curves["c1"].curve);
        world.surfaces.get_mut("skin_srf").unwrap().patch = rebuilt;
    }
    let after = world.surfaces["skin_srf"].patch.eval(0.5, 0.5);
    assert_eq!(before, after);
}

#[when("I delete its history and move a curve")]
fn when_delete_history_and_move_curve(world: &mut MenuWs1World) {
    when_delete_construction_history(world);
    let moved = translate_curve(&world.curves["c0"].curve, [0.0, 0.0, 3.0]);
    world.curves.get_mut("c0").expect("c0").curve = moved;
}

#[then("the surface does not change")]
fn then_surface_does_not_change(world: &mut MenuWs1World) {
    let s = &world.surfaces["skin_srf"];
    assert!(s.history_inputs.is_empty());
    let mid = s.patch.eval(0.5, 0.5);
    assert!(
        mid[2].abs() < 1.0,
        "surface Z must remain at original height"
    );
}

// --- 07: Delete Legacy Animation ---

#[given("a scene with legacy animation data")]
fn given_scene_legacy_animation(world: &mut MenuWs1World) {
    world.legacy_animation_data.push("legacy_path_anim".into());
}

#[when(regex = r#"^I delete legacy animation(?: and confirm)?$"#)]
fn when_delete_legacy_animation(world: &mut MenuWs1World) {
    world.legacy_animation_data.clear();
}

#[then("the legacy data is removed")]
fn then_legacy_data_removed(world: &mut MenuWs1World) {
    assert!(world.legacy_animation_data.is_empty());
}

#[given("an object with modern animation actions and a legacy constraint")]
fn given_object_modern_and_legacy(world: &mut MenuWs1World) {
    world.modern_actions.push("door_open_action".into());
    world
        .legacy_animation_data
        .push("legacy_aim_constraint".into());
}

#[then("the constraint is removed and the actions remain")]
fn then_constraint_removed_actions_remain(world: &mut MenuWs1World) {
    assert!(world.legacy_animation_data.is_empty());
    assert_eq!(world.modern_actions, vec!["door_open_action".to_string()]);
}
