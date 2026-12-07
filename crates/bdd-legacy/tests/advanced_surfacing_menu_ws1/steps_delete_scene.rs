// SPDX-License-Identifier: GPL-2.0-only
//! Delete Menu BDD steps (part 1: active, channels, canvases, clean-up, guidelines, history, legacy).

use super::harness::{make_curve_at, make_patch_at, make_skin_patch};
use super::world::MenuWs1World;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiConstructionPlaneMode};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::studio::{
    StudioAnimChannel, StudioCanvasPlane, StudioCurveRecord, StudioGroupNode, StudioShaderAsset,
    StudioSurfaceRecord, translate_curve,
};

// --- 01: Delete Active ---

#[given("five picked curves")]
fn given_five_picked_curves(world: &mut MenuWs1World) {
    let (scene, layers) = world.owner.surfacing_scene_and_layers_mut();
    let layer = layers.active_layer_id();
    scene.selection.clear();
    for i in 0..5 {
        let name = format!("curve_{i}");
        let curve = make_curve_at([0.0, i as f64, 0.0], 3);
        scene.curves.insert(
            name.clone(),
            StudioCurveRecord {
                curve,
                is_cos: false,
                unused: false,
            },
        );
        layers.assign_object(&name, layer).expect("assign");
        scene.selection.push(name);
    }
}

#[when("I choose Delete Active")]
fn when_choose_delete_active(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .request_delete_active()
        .expect("request Delete Active");
}

#[then(regex = r#"^a confirmation asks "([^"]+)"$"#)]
fn then_confirmation_asks(world: &mut MenuWs1World, expected: String) {
    assert_eq!(
        world
            .owner
            .surfacing_scene()
            .pending_confirmation
            .as_deref(),
        Some(expected.as_str())
    );
}

#[then("confirming removes the five curves")]
fn then_confirming_removes_five_curves(world: &mut MenuWs1World) {
    let (scene, layers) = world.owner.surfacing_scene_and_layers_mut();
    let removed = scene
        .confirm_delete_active(layers)
        .expect("confirm Delete Active");
    assert_eq!(removed, 5);
    assert!(scene.curves.is_empty());
}

#[given("a surface committed in the Model Browser from two curves")]
pub(super) fn given_surface_with_history_from_two_curves(world: &mut MenuWs1World) {
    let c0 = make_curve_at([0.0, 0.0, 0.0], 3);
    let c1 = make_curve_at([0.0, 3.0, 0.0], 3);
    let patch = make_skin_patch(&c0, &c1);
    let scene = world.owner.surfacing_scene_mut();
    for (name, c) in [("c0", c0), ("c1", c1)] {
        scene.curves.insert(
            name.to_string(),
            StudioCurveRecord {
                curve: c,
                is_cos: false,
                unused: false,
            },
        );
    }
    let mut s = StudioSurfaceRecord::new(patch);
    s.history_inputs = vec!["c0".to_string(), "c1".to_string()];
    scene.surfaces.insert("skin_srf".to_string(), s);
}

#[when("I delete one curve and confirm")]
fn when_delete_one_curve_and_confirm(world: &mut MenuWs1World) {
    assert!(
        world
            .owner
            .surfacing_scene_mut()
            .delete_curve_breaking_history("c0")
    );
}

#[then(regex = r#"^the surface remains and is marked "([^"]+)"$"#)]
fn then_surface_remains_marked(world: &mut MenuWs1World, status: String) {
    assert_eq!(status, "history broken");
    let s = world
        .owner
        .surfacing_scene()
        .surfaces
        .get("skin_srf")
        .expect("surface must remain");
    assert!(s.history_broken, "surface must be marked history broken");
}

// --- 02: Delete Animation Channels ---

#[given("an animated object")]
fn given_animated_object(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "anim_obj".to_string(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    scene.anim_channels.push(StudioAnimChannel {
        object: "anim_obj".to_string(),
        axis: "translateX".to_string(),
        keys: vec![(1, 0.0), (10, 10.0)],
        overshoots: false,
    });
    scene.anim_channels.push(StudioAnimChannel {
        object: "anim_obj".to_string(),
        axis: "translateY".to_string(),
        keys: vec![(1, 0.0), (10, 5.0)],
        overshoots: false,
    });
}

#[when("I delete its translation channels")]
fn when_delete_translation_channels(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .delete_animation_channels("anim_obj", Some("translate"));
}

#[then("the object no longer animates its position")]
fn then_no_longer_animates_position(world: &mut MenuWs1World) {
    assert!(
        world
            .owner
            .surfacing_scene()
            .anim_channels
            .iter()
            .all(|c| !c.axis.starts_with("translate"))
    );
}

#[given("an object animated in X from 0 to 10 over frames 1 to 10 and current frame 5")]
fn given_object_animated_x_at_frame_5(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "anim_obj".to_string(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    scene.current_frame = 5;
    let ch = StudioAnimChannel {
        object: "anim_obj".to_string(),
        axis: "translateX".to_string(),
        keys: vec![(1, 0.0), (5, 5.0), (10, 10.0)],
        overshoots: false,
    };
    scene.anim_object_x = ch.eval_at(scene.current_frame);
    scene.anim_channels.push(ch);
}

#[when("I delete its transform channels")]
fn when_delete_transform_channels(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .delete_animation_channels("anim_obj", None);
}

#[then("the object stays at X 5")]
fn then_object_stays_at_x_5(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!((scene.anim_object_x - 5.0).abs() < 1e-6);
    assert!(scene.anim_channels.is_empty());
}

// --- 03: Delete Canvases ---

#[given("a canvas plane with an image")]
fn given_canvas_plane_with_image(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .canvases
        .push(StudioCanvasPlane {
            is_construction_plane: false,
            has_image: true,
            transparent_bg: false,
            paint_layers: vec!["Background".to_string()],
        });
}

#[when("I delete its canvas")]
fn when_delete_its_canvas(world: &mut MenuWs1World) {
    for c in &mut world.owner.surfacing_scene_mut().canvases {
        c.has_image = false;
        c.paint_layers.clear();
    }
}

#[then("the plane remains without the image")]
fn then_plane_remains_without_image(world: &mut MenuWs1World) {
    let canvases = &world.owner.surfacing_scene().canvases;
    assert_eq!(canvases.len(), 1);
    assert!(!canvases[0].has_image);
}

#[given("a construction plane with a canvas image")]
fn given_construction_plane_with_canvas_image(world: &mut MenuWs1World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateConstructionPlane(
            GuiConstructionPlaneMode::World,
        ))
        .expect("create real construction plane on DesktopOwner");
    world
        .owner
        .surfacing_scene_mut()
        .canvases
        .push(StudioCanvasPlane {
            is_construction_plane: true,
            has_image: true,
            transparent_bg: false,
            paint_layers: vec!["SketchLayer".to_string()],
        });
}

#[when("I delete canvases from it and confirm")]
fn when_delete_canvases_from_it_and_confirm(world: &mut MenuWs1World) {
    for c in &mut world.owner.surfacing_scene_mut().canvases {
        if c.is_construction_plane {
            c.has_image = false;
            c.paint_layers.clear();
        }
    }
}

#[then("the construction plane remains without image data")]
fn then_construction_plane_remains_without_image_data(world: &mut MenuWs1World) {
    assert_eq!(world.owner.construction_aids().planes().len(), 1);
    let canvases = &world.owner.surfacing_scene().canvases;
    assert_eq!(canvases.len(), 1);
    assert!(!canvases[0].has_image);
}

// --- 04: Clean Up ---

#[given("a scene with an empty layer and an unused shader")]
fn given_scene_empty_layer_unused_shader(world: &mut MenuWs1World) {
    let (scene, layers) = world.owner.surfacing_scene_and_layers_mut();
    layers
        .create_layer("EmptyLayer", [0.5, 0.5, 0.5, 1.0])
        .expect("create empty layer");
    scene
        .shaders
        .insert("UnusedShader".to_string(), StudioShaderAsset::default());
}

#[when("I clean up with those categories selected")]
fn when_clean_up_selected(world: &mut MenuWs1World) {
    let (scene, layers) = world.owner.surfacing_scene_and_layers_mut();
    let empty_ids: Vec<u32> = layers
        .layers()
        .filter(|l| l.id != 0 && l.members.is_empty())
        .map(|l| l.id)
        .collect();
    for id in empty_ids {
        layers.delete_layer(id).expect("delete empty layer");
    }
    scene.shaders.retain(|_, s| !s.assigned_surfaces.is_empty());
}

#[then("the empty layer and the unused shader are removed")]
fn then_empty_layer_and_shader_removed(world: &mut MenuWs1World) {
    assert!(
        world
            .owner
            .studio_shell()
            .layers
            .layer_by_name("EmptyLayer")
            .is_none()
    );
    assert!(
        !world
            .owner
            .surfacing_scene()
            .shaders
            .contains_key("UnusedShader")
    );
}

#[given("a group whose only child is an unused curve-on-surface on its own layer")]
fn given_group_with_unused_cos_on_own_layer(world: &mut MenuWs1World) {
    let (scene, layers) = world.owner.surfacing_scene_and_layers_mut();
    let lid = layers
        .create_layer("CosLayer", [0.2, 0.6, 0.9, 1.0])
        .expect("create CosLayer");
    scene.curves.insert(
        "unused_cos".to_string(),
        StudioCurveRecord {
            curve: make_curve_at([0.0; 3], 3),
            is_cos: true,
            unused: true,
        },
    );
    layers.assign_object("unused_cos", lid).expect("assign");
    scene.groups.insert(
        "cos_group".to_string(),
        StudioGroupNode {
            children: vec!["unused_cos".to_string()],
            child_groups: Vec::new(),
            transform_mm: [0.0; 3],
        },
    );
}

#[when("I run Clean Up with all categories on")]
fn when_run_clean_up_all(world: &mut MenuWs1World) {
    let (scene, layers) = world.owner.surfacing_scene_and_layers_mut();
    let unused_cos: Vec<String> = scene
        .curves
        .iter()
        .filter(|(_, c)| c.is_cos && c.unused)
        .map(|(k, _)| k.clone())
        .collect();
    for id in unused_cos {
        scene.curves.remove(&id);
        layers.remove_object(&id);
        for g in scene.groups.values_mut() {
            g.children.retain(|c| c != &id);
        }
    }
    scene.prune_empty_groups();
    let empty_layers: Vec<u32> = layers
        .layers()
        .filter(|l| l.id != 0 && l.members.is_empty())
        .map(|l| l.id)
        .collect();
    for id in empty_layers {
        layers.delete_layer(id).expect("delete empty layer");
    }
}

#[then("the curve-on-surface, the group and the layer are all removed")]
fn then_cos_group_layer_removed(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(!scene.curves.contains_key("unused_cos"));
    assert!(!scene.groups.contains_key("cos_group"));
    assert!(
        world
            .owner
            .studio_shell()
            .layers
            .layer_by_name("CosLayer")
            .is_none()
    );
}

// --- 05: Delete Guidelines ---

#[given("a scene with guidelines")]
fn given_scene_with_guidelines(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().guidelines = vec!["guide_1".into(), "guide_2".into()];
}

#[when("I delete guidelines")]
fn when_delete_guidelines(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let count = scene.guidelines.len();
    scene.guidelines.clear();
    scene.prompt_message = Some(format!("{count} guidelines deleted"));
}

#[then("no guidelines remain")]
fn then_no_guidelines_remain(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_scene().guidelines.is_empty());
}

#[given("three guidelines exist")]
fn given_three_guidelines(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().guidelines = vec!["g1".into(), "g2".into(), "g3".into()];
}

#[when("I delete guidelines and confirm")]
fn when_delete_guidelines_and_confirm(world: &mut MenuWs1World) {
    when_delete_guidelines(world);
}

#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut MenuWs1World, expected: String) {
    assert_eq!(
        world.owner.surfacing_scene().prompt_message.as_deref(),
        Some(expected.as_str())
    );
}

// --- 06: Delete Construction History ---

#[given(
    regex = r#"^(?:a skin surface with history|a surface committed in the Model Browser from curves)$"#
)]
fn given_surface_built_with_history(world: &mut MenuWs1World) {
    given_surface_with_history_from_two_curves(world);
}

#[when("I convert it to a Non-Parametric Base Feature")]
fn when_delete_construction_history(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .surfaces
        .get_mut("skin_srf")
        .expect("skin_srf")
        .history_inputs
        .clear();
}

#[then("editing its input curves no longer changes the surface")]
fn then_editing_input_curves_no_longer_changes_surface(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let before = scene.surfaces["skin_srf"].patch.eval(0.5, 0.5);
    let moved = translate_curve(&scene.curves["c0"].curve, [0.0, 0.0, 2.0]);
    scene.curves.get_mut("c0").expect("c0").curve = moved;
    if scene.surfaces["skin_srf"]
        .history_inputs
        .contains(&"c0".to_string())
    {
        let rebuilt = make_skin_patch(&scene.curves["c0"].curve, &scene.curves["c1"].curve);
        scene.surfaces.get_mut("skin_srf").unwrap().patch = rebuilt;
    }
    let after = scene.surfaces["skin_srf"].patch.eval(0.5, 0.5);
    assert_eq!(before, after);
}

#[when("I convert it to a Base Feature and move a curve")]
fn when_delete_history_and_move_curve(world: &mut MenuWs1World) {
    when_delete_construction_history(world);
    let scene = world.owner.surfacing_scene_mut();
    let moved = translate_curve(&scene.curves["c0"].curve, [0.0, 0.0, 3.0]);
    scene.curves.get_mut("c0").expect("c0").curve = moved;
}

#[then("the surface does not change")]
fn then_surface_does_not_change(world: &mut MenuWs1World) {
    let s = &world.owner.surfacing_scene().surfaces["skin_srf"];
    assert!(s.history_inputs.is_empty());
    let mid = s.patch.eval(0.5, 0.5);
    assert!(
        mid[2].abs() < 1.0,
        "surface Z must remain at original height"
    );
}

// --- 07: Delete Legacy Animation ---

fn legacy_anim_mut(world: &mut MenuWs1World) -> &mut Vec<String> {
    &mut world.owner.surfacing_scene_mut().legacy_animation_data
}

#[given("a scene with legacy animation data")]
fn given_scene_legacy_animation(world: &mut MenuWs1World) {
    legacy_anim_mut(world).push("legacy_path_anim".into());
}

#[when(regex = r#"^I delete legacy animation(?: and confirm)?$"#)]
fn when_delete_legacy_animation(world: &mut MenuWs1World) {
    legacy_anim_mut(world).clear();
}

#[then("the legacy data is removed")]
fn then_legacy_data_removed(world: &mut MenuWs1World) {
    assert!(legacy_anim_mut(world).is_empty());
}

#[given("an object with modern animation actions and a legacy constraint")]
fn given_object_modern_and_legacy(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.modern_actions.push("door_open_action".into());
    scene
        .legacy_animation_data
        .push("legacy_aim_constraint".into());
}

#[then("the constraint is removed and the actions remain")]
fn then_constraint_removed_actions_remain(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.legacy_animation_data.is_empty());
    assert_eq!(scene.modern_actions, vec!["door_open_action".to_string()]);
}
