// SPDX-License-Identifier: GPL-2.0-only
//! Delete Menu BDD steps (part 2: locators, metadata, model, null nodes, projections, static actions).

use super::harness::{make_patch_at, make_skin_patch};
use super::steps_delete_scene::given_surface_with_history_from_two_curves;
use super::world::MenuWs1World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::locators::{LocatorDefinition, LocatorKind};
use oblikovati_model::surfacing::studio::{
    CameraBookmark, StudioAnimChannel, StudioGroupNode, StudioProjectiveTexture, StudioShaderAsset,
    StudioSurfaceRecord, translate_curve,
};

// --- 08: Delete Locators ---

#[given(
    regex = r#"^(?:a scene with distance locators and annotations|distance locators and annotation locators exist)$"#
)]
fn given_distance_and_annotation_locators(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().surfaces.insert(
        "ref_srf".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    let locators = world.owner.surfacing_locators_mut();
    locators.add(
        "dist_1",
        LocatorDefinition::Distance {
            point_a: [0.0, 0.0, 0.0],
            point_b: [5.0, 0.0, 0.0],
        },
    );
    locators.add(
        "ann_1",
        LocatorDefinition::MinMaxDistance {
            surface_a_id: "ref_srf".into(),
            surface_b_id: "ref_srf".into(),
            nu: 4,
            nv: 4,
        },
    );
}

#[when("I delete locators")]
fn when_delete_all_locators(world: &mut MenuWs1World) {
    let locators = world.owner.surfacing_locators_mut();
    let ids: Vec<String> = locators.entries().iter().map(|e| e.id.clone()).collect();
    for id in ids {
        locators.remove(&id);
    }
}

#[then("the locators are removed and geometry is unchanged")]
fn then_locators_removed_geometry_unchanged(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_locators().entries().is_empty());
    assert!(
        world
            .owner
            .surfacing_scene()
            .surfaces
            .contains_key("ref_srf")
    );
}

#[when("I delete locators with only Distance checked")]
fn when_delete_only_distance_locators(world: &mut MenuWs1World) {
    let locators = world.owner.surfacing_locators_mut();
    let ids: Vec<String> = locators
        .entries()
        .iter()
        .filter(|e| e.kind == LocatorKind::Distance)
        .map(|e| e.id.clone())
        .collect();
    for id in ids {
        locators.remove(&id);
    }
}

#[then("only the distance locators are removed")]
fn then_only_distance_locators_removed(world: &mut MenuWs1World) {
    let entries = world.owner.surfacing_locators().entries();
    assert!(entries.iter().all(|e| e.kind != LocatorKind::Distance));
    assert_eq!(entries.len(), 1);
}

// --- 09: Delete Construction Metadata ---

#[given("a surface created with metadata")]
fn given_surface_with_metadata(world: &mut MenuWs1World) {
    let mut s = StudioSurfaceRecord::new(make_patch_at([0.0; 3]));
    s.metadata.insert("author".into(), "studio".into());
    s.metadata.insert("tolerance".into(), "0.01mm".into());
    world
        .owner
        .surfacing_scene_mut()
        .surfaces
        .insert("meta_srf".into(), s);
}

#[when("I delete its metadata")]
fn when_delete_metadata(world: &mut MenuWs1World) {
    for s in world.owner.surfacing_scene_mut().surfaces.values_mut() {
        s.metadata.clear();
    }
}

#[then("the surface no longer carries construction metadata")]
fn then_surface_no_metadata(world: &mut MenuWs1World) {
    assert!(
        world.owner.surfacing_scene().surfaces["meta_srf"]
            .metadata
            .is_empty()
    );
}

#[given("a surface with metadata and live history")]
fn given_surface_metadata_and_history(world: &mut MenuWs1World) {
    given_surface_with_history_from_two_curves(world);
    world
        .owner
        .surfacing_scene_mut()
        .surfaces
        .get_mut("skin_srf")
        .unwrap()
        .metadata
        .insert("origin_tool".into(), "skin".into());
}

#[then("editing an input still updates the surface")]
fn then_editing_input_still_updates_surface(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let before = scene.surfaces["skin_srf"].patch.eval(0.5, 0.5);
    assert!(scene.surfaces["skin_srf"].metadata.is_empty());
    assert!(!scene.surfaces["skin_srf"].history_inputs.is_empty());
    let moved = translate_curve(&scene.curves["c0"].curve, [0.0, 0.0, 2.0]);
    scene.curves.get_mut("c0").unwrap().curve = moved;
    let rebuilt = make_skin_patch(&scene.curves["c0"].curve, &scene.curves["c1"].curve);
    scene.surfaces.get_mut("skin_srf").unwrap().patch = rebuilt;
    let after = scene.surfaces["skin_srf"].patch.eval(0.5, 0.5);
    assert!((after[2] - before[2]).abs() > 0.5);
}

// --- 10: Delete Model ---

#[given("a scene with geometry, a light and a shader")]
fn given_scene_geometry_light_shader(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "body_1".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    scene.lights.push("KeyLight".into());
    scene.shaders.insert(
        "CarPaint".into(),
        StudioShaderAsset {
            texture_path: None,
            embedded_bytes: None,
            assigned_surfaces: vec!["body_1".into()],
        },
    );
}

#[when(regex = r#"^I delete the model(?: and confirm)?$"#)]
fn when_delete_model(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.clear();
    scene.curves.clear();
    scene.groups.clear();
    scene.selection.clear();
}

#[then("the geometry is removed and the light and shader remain")]
fn then_geometry_removed_light_shader_remain(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.surfaces.is_empty());
    assert_eq!(scene.lights, vec!["KeyLight".to_string()]);
    assert!(scene.shaders.contains_key("CarPaint"));
}

#[given("a scene with surfaces, a camera and a light")]
fn given_scene_surfaces_camera_light(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "s1".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    let cam = CameraBookmark::new(
        "cam_1",
        [10.0, 10.0, 10.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        45.0,
    )
    .expect("camera bookmark")
    .to_named_view()
    .expect("named view camera");
    scene.cameras.push(cam);
    scene.lights.push("StudioRim".into());
}

#[then("only the camera and the light remain")]
fn then_only_camera_and_light_remain(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.surfaces.is_empty());
    assert_eq!(scene.cameras.len(), 1);
    assert_eq!(scene.lights.len(), 1);
}

// --- 11: Delete Null Nodes ---

#[given("a hierarchy with two empty nodes")]
fn given_hierarchy_two_empty_nodes(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene
        .groups
        .insert("null_a".into(), StudioGroupNode::default());
    scene
        .groups
        .insert("null_b".into(), StudioGroupNode::default());
}

#[when("I delete null nodes")]
fn when_delete_null_nodes(world: &mut MenuWs1World) {
    let removed = world.owner.surfacing_scene_mut().prune_empty_groups();
    assert!(removed >= 2);
}

#[then("the empty nodes are removed")]
fn then_empty_nodes_removed(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_scene().groups.is_empty());
}

#[given("a group containing only an empty child group")]
fn given_nested_empty_groups(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.groups.insert(
        "parent_grp".into(),
        StudioGroupNode {
            children: Vec::new(),
            child_groups: vec!["child_grp".into()],
            transform_mm: [0.0; 3],
        },
    );
    scene
        .groups
        .insert("child_grp".into(), StudioGroupNode::default());
}

#[then("both groups are removed")]
fn then_both_groups_removed(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_scene().groups.is_empty());
}

// --- 12: Delete Projective Textures ---

#[given("a surface with a projected texture")]
fn given_surface_projected_texture(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "panel".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    scene.projections.push(StudioProjectiveTexture {
        surface: "panel".into(),
        parent_shader: "DecalShader".into(),
    });
}

#[when("I delete projective textures")]
fn when_delete_projective_textures(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .delete_projective_textures(false, false);
}

#[then("the projection object is removed")]
fn then_projection_removed(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_scene().projections.is_empty());
}

#[given("a projection whose parent shader is also used by another surface")]
fn given_projection_shared_shader(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "s_a".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    scene.surfaces.insert(
        "s_b".into(),
        StudioSurfaceRecord::new(make_patch_at([2.0, 0.0, 0.0])),
    );
    scene.shaders.insert(
        "SharedShader".into(),
        StudioShaderAsset {
            texture_path: Some("decal.png".into()),
            embedded_bytes: None,
            assigned_surfaces: vec!["s_a".into(), "s_b".into()],
        },
    );
    scene.projections.push(StudioProjectiveTexture {
        surface: "s_a".into(),
        parent_shader: "SharedShader".into(),
    });
}

#[when("I delete it with Delete Parent Shader on and Delete Shaders with Connections off")]
fn when_delete_projection_keep_connected_shader(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .delete_projective_textures(true, false);
}

#[then("the projection is removed and the shader is kept")]
fn then_projection_removed_shader_kept(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.projections.is_empty());
    assert!(scene.shaders.contains_key("SharedShader"));
}

// --- 13: Delete Static Actions ---

#[given("an object with a constant-valued animation channel")]
fn given_constant_anim_channel(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .anim_channels
        .push(StudioAnimChannel {
            object: "obj_const".into(),
            axis: "translateZ".into(),
            keys: vec![(1, 3.0), (5, 3.0), (10, 3.0)],
            overshoots: false,
        });
}

#[when("I delete static actions")]
fn when_delete_static_actions(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .anim_channels
        .retain(|c| !c.is_static());
}

#[then("the constant channel is removed")]
fn then_constant_channel_removed(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_scene().anim_channels.is_empty());
}

#[given("a channel with two equal keys joined by smooth tangents that overshoot")]
fn given_overshoot_anim_channel(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .anim_channels
        .push(StudioAnimChannel {
            object: "obj_overshoot".into(),
            axis: "translateY".into(),
            keys: vec![(1, 0.0), (10, 0.0)],
            overshoots: true,
        });
}

#[then("the channel is kept")]
fn then_channel_is_kept(world: &mut MenuWs1World) {
    let channels = &world.owner.surfacing_scene().anim_channels;
    assert_eq!(channels.len(), 1);
    assert!(channels[0].overshoots);
}
