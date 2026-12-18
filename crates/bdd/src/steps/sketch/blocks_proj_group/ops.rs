// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch blocks & projection (#4306).

use crate::world::BddWorld;
use oblikovati_api::wire::{
    AddSketchBlockArgs, AddSketchImageArgs, CreateBlockDefinitionArgs, CreateSketchArgs,
    ExplodeSketchBlockArgs, ProjectCutEdgesArgs, ProjectGeometryArgs, RegionPropertiesArgs,
    SketchArgs, SketchCoordinateFrameArgs,
};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

pub(super) fn create_block(world: &mut BddWorld, name: &str) {
    let idx = ensure_active_sketch(world);
    let ids = collect_entity_ids(world, idx);
    world
        .client()
        .expect("wire client")
        .sketch()
        .create_block_definition(&CreateBlockDefinitionArgs {
            name: name.into(),
            source_sketch_index: idx,
            entity_refs: Some(ids),
        })
        .expect("sketch.createBlockDefinition");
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
    world
        .client()
        .expect("wire client")
        .sketch()
        .project(&ProjectGeometryArgs {
            sketch_index: idx,
            refs: Some(vec!["edge:0".into()]),
            mode: mode.into(),
        })
        .expect("sketch.project");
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

pub(super) fn assert_block_instances_present(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .block_instances(&SketchArgs { sketch_index: idx })
        .expect("sketch.blockInstances");
    let count = listed.instances.as_deref().map_or(0, <[_]>::len);
    assert!(count > 0, "expected at least one sketch block instance");
}

pub(super) fn assert_region_properties_valid(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let props = world
        .client()
        .expect("wire client")
        .sketch()
        .region_properties(&RegionPropertiesArgs {
            sketch_index: idx,
            profile_index: 0,
            accuracy: String::new(),
        })
        .expect("sketch.regionProperties");
    assert!(props.area.is_finite() && props.perimeter.is_finite());
}

pub(super) fn assert_coordinate_frame_valid(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let frame = world
        .client()
        .expect("wire client")
        .sketch()
        .coordinate_frame(&SketchCoordinateFrameArgs { sketch_index: idx })
        .expect("sketch.coordinateFrame");
    assert!(frame.origin.is_some() && frame.normal.is_some());
}
