// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch blocks & projection (#4306).

use crate::{a11y::find_widget_by_name, steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::wire::{
    AddSketchBlockArgs, AddSketchImageArgs, CreateBlockDefinitionArgs, CreateSketchArgs,
    ExecuteCommandArgs, ExplodeSketchBlockArgs, ProjectCutEdgesArgs, ProjectGeometryArgs,
    RegionPropertiesArgs, SketchArgs, SketchCoordinateFrameArgs,
};

pub(super) fn active_sketch_index(world: &BddWorld) -> i64 {
    world.sketch.active_sketch_index.unwrap_or(0)
}

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
    let idx = resolve_or_create_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .edit(&SketchArgs { sketch_index: idx })
        .expect("sketch.edit");
    sync_sketch_metrics(world, idx);
}

pub(super) fn ensure_active_sketch(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world.launch_app(&[]).expect("launch live oblikovati");
    }
    let idx = resolve_or_create_sketch(world);
    sync_sketch_metrics(world, idx);
    idx
}

fn resolve_or_create_sketch(world: &BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    if let Some(first) = listed.sketches.as_deref().and_then(|s| s.first()) {
        return first.index;
    }
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create")
        .sketch_index
}

fn sync_sketch_metrics(world: &mut BddWorld, idx: i64) {
    let client = world.client().expect("wire client");
    let entities = client
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: idx })
        .expect("sketch.constraintStatus");
    world.sketch.active_sketch_index = Some(idx);
    world.sketch.entity_count = entities.entities.as_deref().map_or(0, <[_]>::len);
    world.sketch.last_dof = Some(status.dof);
}

pub(super) fn invoke_command(world: &mut BddWorld, id: &str) {
    ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() })
        .unwrap_or_else(|e| panic!("commands.execute({id:?}) failed: {e}"));
}

pub(super) fn click_ui(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"));
}

pub(super) fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key:?}) failed: {e}"));
}

pub(super) fn type_value(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
}

pub(super) fn undo(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
}

pub(super) fn redo(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo");
}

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

fn collect_entity_ids(world: &BddWorld, idx: i64) -> Vec<u64> {
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    listed
        .entities
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.id)
        .collect()
}

pub(super) fn assert_widget_closed(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query_widgets");
    assert!(
        find_widget_by_name(&nodes, label).is_none(),
        "expected widget {label:?} to be closed"
    );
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

pub(super) fn assert_entities_present(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let listed = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities");
    let count = listed.entities.as_deref().map_or(0, <[_]>::len);
    assert!(count > 0, "expected sketch entities to be present");
}

pub(super) fn assert_sketch_healthy(world: &BddWorld) {
    let idx = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let info = client
        .sketch()
        .get(&SketchArgs { sketch_index: idx })
        .expect("sketch.get");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: idx })
        .expect("sketch.constraintStatus");
    assert!(info.healthy && status.dof >= 0, "expected healthy sketch");
}

pub(super) fn assert_status_ready(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let inter = client.interaction().state().expect("interaction.state");
    let status = client.status().text().expect("status.text");
    assert!(
        !inter.busy && !status.text.is_empty(),
        "expected Ready status"
    );
}
