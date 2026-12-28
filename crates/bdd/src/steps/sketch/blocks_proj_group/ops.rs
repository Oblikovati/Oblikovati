// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch blocks & projection (#4306).

use crate::world::BddWorld;
use oblikovati_api::wire::{
    AddSketchBlockArgs, AddSketchImageArgs, CreateBlockDefinitionArgs, CreateSketchArgs,
    ExplodeSketchBlockArgs, ProjectCutEdgesArgs, ProjectGeometryArgs, SketchArgs,
};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

pub(super) fn create_block(world: &mut BddWorld, name: &str) {
    let idx = ensure_active_sketch(world);
    let ids = collect_entity_ids(world, idx);
    let client = world.client().expect("wire client");
    let exists = client
        .sketch()
        .block_definitions()
        .ok()
        .and_then(|r| r.definitions)
        .unwrap_or_default()
        .iter()
        .any(|d| d.name == name);
    if !exists {
        client
            .sketch()
            .create_block_definition(&CreateBlockDefinitionArgs {
                name: name.into(),
                source_sketch_index: idx,
                entity_refs: Some(ids),
            })
            .expect("sketch.createBlockDefinition");
    }
}

pub(super) fn add_circle(world: &mut BddWorld, center: [f64; 2], radius: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&oblikovati_api::wire::AddSketchEntityArgs {
            sketch_index: idx,
            kind: "circle".into(),
            points: Some(vec![Some(vec![center[0], center[1]])]),
            radius: radius.into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(circle)");
}

pub(super) fn create_and_place_block(world: &mut BddWorld, name: &str) {
    create_block(world, name);
    let idx = ensure_active_sketch(world);
    let has_instance = world
        .client()
        .expect("wire client")
        .sketch()
        .block_instances(&SketchArgs { sketch_index: idx })
        .ok()
        .and_then(|r| r.instances)
        .unwrap_or_default()
        .iter()
        .any(|b| b.definition == name);
    if !has_instance {
        place_block(world, name);
    }
}

pub(super) fn place_block(world: &mut BddWorld, name: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_block_instance(&AddSketchBlockArgs {
            sketch_index: idx,
            definition: name.into(),
            position: Some(vec![0.0, 0.0]),
            ..Default::default()
        })
        .expect("sketch.addBlockInstance");
}

pub(super) fn explode_block(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    let listed = client
        .sketch()
        .block_instances(&SketchArgs { sketch_index: idx })
        .expect("sketch.blockInstances");
    let instance_id = listed
        .instances
        .as_deref()
        .and_then(|s| s.first())
        .map_or(1, |b| b.id);
    client
        .sketch()
        .explode_block_instance(&ExplodeSketchBlockArgs {
            sketch_index: idx,
            instance_id,
        })
        .expect("sketch.explodeBlockInstance");
}

pub(super) fn project_geometry(world: &mut BddWorld, mode: &str) {
    let idx = ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    let sketch_refs = other_sketch_curve_refs(world, idx);
    if !sketch_refs.is_empty()
        && client
            .sketch()
            .project(&ProjectGeometryArgs {
                sketch_index: idx,
                refs: Some(sketch_refs),
                mode: mode.into(),
            })
            .is_ok()
    {
        return;
    }
    if client
        .sketch()
        .project(&ProjectGeometryArgs {
            sketch_index: idx,
            refs: Some(vec!["edge/0".into()]),
            mode: mode.into(),
        })
        .is_ok()
    {
        return;
    }
    client
        .sketch()
        .project(&ProjectGeometryArgs {
            sketch_index: idx,
            refs: Some(vec!["origin".into()]),
            mode: mode.into(),
        })
        .expect("sketch.project");
}

fn other_sketch_curve_refs(world: &BddWorld, active_idx: i64) -> Vec<String> {
    let client = world.client().expect("wire client");
    let mut out = Vec::new();
    if let Ok(sketches) = client.sketch().list() {
        for (i, _) in sketches.sketches.unwrap_or_default().iter().enumerate() {
            let s_idx = i as i64;
            if s_idx == active_idx {
                continue;
            }
            if let Ok(listed) = client.sketch().entities(&SketchArgs {
                sketch_index: s_idx,
            }) {
                out.extend(
                    listed
                        .entities
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|e| !e.reference && e.kind != "point")
                        .map(|e| e.id.to_string()),
                );
            }
        }
    }
    out
}

pub(super) fn project_cut_edges(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .project_cut_edges(&ProjectCutEdgesArgs { sketch_index: idx })
        .expect("sketch.projectCutEdges");
}

pub(super) fn add_image(world: &mut BddWorld, path: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_image(&AddSketchImageArgs {
            sketch_index: idx,
            ref_: path.into(),
            anchor: Some(vec![0.0, 0.0]),
            width: "50 mm".into(),
            height: "50 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addImage");
}

pub(super) fn create_sketch_on_plane(world: &mut BddWorld, plane: &str) {
    ensure_active_sketch(world);
    let res = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("sketch.create");
    world.sketch.active_sketch_index = Some(res.sketch_index);
}

pub(super) fn assert_block_definitions_present(world: &BddWorld) {
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .block_definitions()
        .expect("sketch.blockDefinitions");
    let count = listed.definitions.as_deref().map_or(0, <[_]>::len);
    assert!(count > 0, "expected at least one sketch block definition");
}
