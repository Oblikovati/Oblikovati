// SPDX-License-Identifier: GPL-2.0-only
//! Delete Menu BDD steps (part 2: locators, metadata, model, null nodes, projections, static actions).

use super::harness::{make_patch_at, make_skin_patch, translate_curve};
use super::steps_delete_scene::given_surface_with_history_from_two_curves;
use super::world::{
    AnimChannel, MenuWs1World, ProjectiveTexture, SceneGroup, SceneShader, SceneSurface,
};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::locators::{LocatorDefinition, LocatorKind};
use oblikovati_model::surfacing::studio::CameraBookmark;

// --- 08: Delete Locators ---

#[given(
    regex = r#"^(?:a scene with distance locators and annotations|distance locators and annotation locators exist)$"#
)]
fn given_distance_and_annotation_locators(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("ref_srf".into(), SceneSurface::new(make_patch_at([0.0; 3])));
    world.locators.add(
        "dist_1",
        LocatorDefinition::Distance {
            point_a: [0.0, 0.0, 0.0],
            point_b: [5.0, 0.0, 0.0],
        },
    );
    world.locators.add(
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
    let ids: Vec<String> = world
        .locators
        .entries()
        .iter()
        .map(|e| e.id.clone())
        .collect();
    for id in ids {
        world.locators.remove(&id);
    }
}

#[then("the locators are removed and geometry is unchanged")]
fn then_locators_removed_geometry_unchanged(world: &mut MenuWs1World) {
    assert!(world.locators.entries().is_empty());
    assert!(world.surfaces.contains_key("ref_srf"));
}

#[when("I delete locators with only Distance checked")]
fn when_delete_only_distance_locators(world: &mut MenuWs1World) {
    let ids: Vec<String> = world
        .locators
        .entries()
        .iter()
        .filter(|e| e.kind == LocatorKind::Distance)
        .map(|e| e.id.clone())
        .collect();
    for id in ids {
        world.locators.remove(&id);
    }
}

#[then("only the distance locators are removed")]
fn then_only_distance_locators_removed(world: &mut MenuWs1World) {
    assert!(
        world
            .locators
            .entries()
            .iter()
            .all(|e| e.kind != LocatorKind::Distance)
    );
    assert_eq!(world.locators.entries().len(), 1);
}

// --- 09: Delete Construction Metadata ---

#[given("a surface created with metadata")]
fn given_surface_with_metadata(world: &mut MenuWs1World) {
    let mut s = SceneSurface::new(make_patch_at([0.0; 3]));
    s.metadata.insert("author".into(), "studio".into());
    s.metadata.insert("tolerance".into(), "0.01mm".into());
    world.surfaces.insert("meta_srf".into(), s);
}

#[when("I delete its metadata")]
fn when_delete_metadata(world: &mut MenuWs1World) {
    for s in world.surfaces.values_mut() {
        s.metadata.clear();
    }
}

#[then("the surface no longer carries construction metadata")]
fn then_surface_no_metadata(world: &mut MenuWs1World) {
    assert!(world.surfaces["meta_srf"].metadata.is_empty());
}

#[given("a surface with metadata and live history")]
fn given_surface_metadata_and_history(world: &mut MenuWs1World) {
    given_surface_with_history_from_two_curves(world);
    world
        .surfaces
        .get_mut("skin_srf")
        .unwrap()
        .metadata
        .insert("origin_tool".into(), "skin".into());
}

#[then("editing an input still updates the surface")]
fn then_editing_input_still_updates_surface(world: &mut MenuWs1World) {
    let before = world.surfaces["skin_srf"].patch.eval(0.5, 0.5);
    assert!(world.surfaces["skin_srf"].metadata.is_empty());
    assert!(!world.surfaces["skin_srf"].history_inputs.is_empty());
    let moved = translate_curve(&world.curves["c0"].curve, [0.0, 0.0, 2.0]);
    world.curves.get_mut("c0").unwrap().curve = moved;
    let rebuilt = make_skin_patch(&world.curves["c0"].curve, &world.curves["c1"].curve);
    world.surfaces.get_mut("skin_srf").unwrap().patch = rebuilt;
    let after = world.surfaces["skin_srf"].patch.eval(0.5, 0.5);
    assert!((after[2] - before[2]).abs() > 0.5);
}

// --- 10: Delete Model ---

#[given("a scene with geometry, a light and a shader")]
fn given_scene_geometry_light_shader(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("body_1".into(), SceneSurface::new(make_patch_at([0.0; 3])));
    world.lights.push("KeyLight".into());
    world.shaders.insert(
        "CarPaint".into(),
        SceneShader {
            texture_path: None,
            embedded_bytes: None,
            assigned_surfaces: vec!["body_1".into()],
        },
    );
}

#[when(regex = r#"^I delete the model(?: and confirm)?$"#)]
fn when_delete_model(world: &mut MenuWs1World) {
    world.surfaces.clear();
    world.curves.clear();
    world.groups.clear();
    world.selection.clear();
}

#[then("the geometry is removed and the light and shader remain")]
fn then_geometry_removed_light_shader_remain(world: &mut MenuWs1World) {
    assert!(world.surfaces.is_empty());
    assert_eq!(world.lights, vec!["KeyLight".to_string()]);
    assert!(world.shaders.contains_key("CarPaint"));
}

#[given("a scene with surfaces, a camera and a light")]
fn given_scene_surfaces_camera_light(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("s1".into(), SceneSurface::new(make_patch_at([0.0; 3])));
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
    world.cameras.push(cam);
    world.lights.push("StudioRim".into());
}

#[then("only the camera and the light remain")]
fn then_only_camera_and_light_remain(world: &mut MenuWs1World) {
    assert!(world.surfaces.is_empty());
    assert_eq!(world.cameras.len(), 1);
    assert_eq!(world.lights.len(), 1);
}

// --- 11: Delete Null Nodes ---

#[given("a hierarchy with two empty nodes")]
fn given_hierarchy_two_empty_nodes(world: &mut MenuWs1World) {
    world.groups.insert(
        "null_a".into(),
        SceneGroup {
            children: Vec::new(),
            child_groups: Vec::new(),
            transform_mm: [0.0; 3],
        },
    );
    world.groups.insert(
        "null_b".into(),
        SceneGroup {
            children: Vec::new(),
            child_groups: Vec::new(),
            transform_mm: [0.0; 3],
        },
    );
}

#[when("I delete null nodes")]
fn when_delete_null_nodes(world: &mut MenuWs1World) {
    let removed = world.prune_empty_groups();
    assert!(removed >= 2);
}

#[then("the empty nodes are removed")]
fn then_empty_nodes_removed(world: &mut MenuWs1World) {
    assert!(world.groups.is_empty());
}

#[given("a group containing only an empty child group")]
fn given_nested_empty_groups(world: &mut MenuWs1World) {
    world.groups.insert(
        "parent_grp".into(),
        SceneGroup {
            children: Vec::new(),
            child_groups: vec!["child_grp".into()],
            transform_mm: [0.0; 3],
        },
    );
    world.groups.insert(
        "child_grp".into(),
        SceneGroup {
            children: Vec::new(),
            child_groups: Vec::new(),
            transform_mm: [0.0; 3],
        },
    );
}

#[then("both groups are removed")]
fn then_both_groups_removed(world: &mut MenuWs1World) {
    assert!(world.groups.is_empty());
}

// --- 12: Delete Projective Textures ---

#[given("a surface with a projected texture")]
fn given_surface_projected_texture(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("panel".into(), SceneSurface::new(make_patch_at([0.0; 3])));
    world.projections.push(ProjectiveTexture {
        surface: "panel".into(),
        parent_shader: "DecalShader".into(),
    });
}

#[when("I delete projective textures")]
fn when_delete_projective_textures(world: &mut MenuWs1World) {
    world.projections.clear();
}

#[then("the projection object is removed")]
fn then_projection_removed(world: &mut MenuWs1World) {
    assert!(world.projections.is_empty());
}

#[given("a projection whose parent shader is also used by another surface")]
fn given_projection_shared_shader(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("s_a".into(), SceneSurface::new(make_patch_at([0.0; 3])));
    world.surfaces.insert(
        "s_b".into(),
        SceneSurface::new(make_patch_at([2.0, 0.0, 0.0])),
    );
    world.shaders.insert(
        "SharedShader".into(),
        SceneShader {
            texture_path: Some("decal.png".into()),
            embedded_bytes: None,
            assigned_surfaces: vec!["s_a".into(), "s_b".into()],
        },
    );
    world.projections.push(ProjectiveTexture {
        surface: "s_a".into(),
        parent_shader: "SharedShader".into(),
    });
}

#[when("I delete it with Delete Parent Shader on and Delete Shaders with Connections off")]
fn when_delete_projection_keep_connected_shader(world: &mut MenuWs1World) {
    let delete_parent_shader = true;
    let delete_connected_shaders = false;
    let removed: Vec<ProjectiveTexture> = std::mem::take(&mut world.projections);
    if delete_parent_shader {
        for p in removed {
            if let Some(sh) = world.shaders.get_mut(&p.parent_shader) {
                sh.assigned_surfaces.retain(|s| s != &p.surface);
                if sh.assigned_surfaces.is_empty() || delete_connected_shaders {
                    world.shaders.remove(&p.parent_shader);
                }
            }
        }
    }
}

#[then("the projection is removed and the shader is kept")]
fn then_projection_removed_shader_kept(world: &mut MenuWs1World) {
    assert!(world.projections.is_empty());
    assert!(world.shaders.contains_key("SharedShader"));
}

// --- 13: Delete Static Actions ---

#[given("an object with a constant-valued animation channel")]
fn given_constant_anim_channel(world: &mut MenuWs1World) {
    world.anim_channels.push(AnimChannel {
        object: "obj_const".into(),
        axis: "translateZ".into(),
        keys: vec![(1, 3.0), (5, 3.0), (10, 3.0)],
        overshoots: false,
    });
}

#[when("I delete static actions")]
fn when_delete_static_actions(world: &mut MenuWs1World) {
    world.anim_channels.retain(|c| !c.is_static());
}

#[then("the constant channel is removed")]
fn then_constant_channel_removed(world: &mut MenuWs1World) {
    assert!(world.anim_channels.is_empty());
}

#[given("a channel with two equal keys joined by smooth tangents that overshoot")]
fn given_overshoot_anim_channel(world: &mut MenuWs1World) {
    world.anim_channels.push(AnimChannel {
        object: "obj_overshoot".into(),
        axis: "translateY".into(),
        keys: vec![(1, 0.0), (10, 0.0)],
        overshoots: true,
    });
}

#[then("the channel is kept")]
fn then_channel_is_kept(world: &mut MenuWs1World) {
    assert_eq!(world.anim_channels.len(), 1);
    assert!(world.anim_channels[0].overshoots);
}
