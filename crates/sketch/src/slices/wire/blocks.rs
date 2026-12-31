// SPDX-License-Identifier: GPL-2.0-only
//! Sketch block definition and block instance wire handlers.

use super::{
    SketchWireContext, all_entity_ids, alloc_entity, decode_args, encode_reply,
    extract_vec2_or_origin, get_sketch, ok_reply, parse_angle_rad, resolve_sketch_id,
};
use crate::{
    document_sketch::{DocumentSketchId, SketchBlockDefinition, SketchBlockInstance},
    sketch::{Sketch2D, SketchEntityId, SketchSelectionTransform},
};
use oblikovati_api::{
    Error,
    types::{OVERRIDE_COLOR_SOURCE, SketchEntityFormat},
    wire::*,
};

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_BLOCK_DEFINITION_CREATE => create_block_def(ctx, request),
        METHOD_SKETCH_BLOCK_DEFINITION_DELETE => delete_block_def(ctx, request),
        METHOD_SKETCH_BLOCK_DEFINITION_LIST => list_block_defs(ctx),
        METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR => set_block_def_color(ctx, request),
        METHOD_SKETCH_ADD_BLOCK_INSTANCE => add_block_instance(ctx, request),
        METHOD_SKETCH_LIST_BLOCK_INSTANCES => list_block_instances(ctx, request),
        METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE => explode_block_instance(ctx, request),
        METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR => set_block_instance_color(ctx, request),
        _ => return None,
    })
}

fn create_block_def(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CreateBlockDefinitionArgs =
        decode_args(METHOD_SKETCH_BLOCK_DEFINITION_CREATE, request)?;
    let idx = register_block_def(ctx, &args)?;
    let def = ctx.sketches.block_definitions().get(idx).ok_or_else(|| {
        Error(format!(
            "block definition {:?} at index {idx}: expected registered definition",
            args.name
        ))
    })?;
    encode_reply(&block_def_info(ctx, idx, def))
}

fn register_block_def(
    ctx: &mut SketchWireContext<'_>,
    args: &CreateBlockDefinitionArgs,
) -> Result<usize, Error> {
    let entities = parse_entity_refs(args.entity_refs.as_deref());
    // The contract omits index zero, thus only the entities tell that there is a selection.
    if entities.is_empty() {
        return ctx
            .sketches
            .define_empty_block(&args.name)
            .map_err(|e| Error(e.to_string()));
    }
    let sk_id = resolve_sketch_id(ctx.sketches, args.source_sketch_index)?;
    ctx.sketches
        .capture_block_definition(&args.name, sk_id, &entities)
        .map_err(|e| Error(e.to_string()))
}

fn parse_entity_refs(refs: Option<&[u64]>) -> Vec<SketchEntityId> {
    refs.unwrap_or_default()
        .iter()
        .copied()
        .map(SketchEntityId)
        .collect()
}

fn delete_block_def(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeleteBlockDefinitionArgs =
        decode_args(METHOD_SKETCH_BLOCK_DEFINITION_DELETE, request)?;
    ctx.sketches
        .delete_block_definition(&args.name)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn list_block_defs(ctx: &SketchWireContext<'_>) -> Result<Vec<u8>, Error> {
    let defs = ctx
        .sketches
        .block_definitions()
        .iter()
        .enumerate()
        .map(|(i, def)| block_def_info(ctx, i, def))
        .collect();
    encode_reply(&ListBlockDefinitionsResult {
        definitions: Some(defs),
    })
}

fn set_block_def_color(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetBlockDefinitionColorArgs =
        decode_args(METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR, request)?;
    ctx.sketches
        .set_block_definition_color(&args.name, args.color.map(|c| *c))
        .map_err(|e| Error(e.to_string()))?;
    let (idx, def) = find_block_def(ctx, &args.name)?;
    encode_reply(&block_def_info(ctx, idx, def))
}

fn find_block_def<'a>(
    ctx: &'a SketchWireContext<'_>,
    name: &str,
) -> Result<(usize, &'a SketchBlockDefinition), Error> {
    ctx.sketches
        .block_definitions()
        .iter()
        .enumerate()
        .find(|(_, d)| d.name() == name)
        .ok_or_else(|| {
            Error(format!(
                "block definition {name:?}: expected existing definition"
            ))
        })
}

fn add_block_instance(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddSketchBlockArgs = decode_args(METHOD_SKETCH_ADD_BLOCK_INSTANCE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let id = alloc_entity(ctx.allocator)?;
    let pos = extract_vec2_or_origin(args.position.as_deref());
    let rot = parse_angle_rad(&args.rotation_angle, &ctx.units, 0.0)?;
    let scale = if args.scale == 0.0 { 1.0 } else { args.scale };
    let inst = SketchBlockInstance::new(id, &args.definition, pos, rot, scale)
        .map_err(|e| Error(e.to_string()))?;
    ctx.sketches
        .insert_block_instance(sk_id, inst)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AddSketchBlockResult { entity_id: id.0 })
}

fn list_block_instances(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_LIST_BLOCK_INSTANCES, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    let instances = placed
        .block_instances()
        .iter()
        .enumerate()
        .map(|(idx, inst)| block_instance_info(ctx, idx, inst))
        .collect();
    encode_reply(&ListBlockInstancesResult {
        instances: Some(instances),
    })
}

fn explode_block_instance(
    ctx: &mut SketchWireContext<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ExplodeSketchBlockArgs = decode_args(METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let inst_id = SketchEntityId(args.instance_id);
    let created = explode_block_geometry(ctx, sk_id, inst_id)?;
    ctx.sketches
        .remove_block_instances(sk_id, &[inst_id])
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&ExplodeSketchBlockResult {
        entity_refs: Some(created),
    })
}

fn explode_block_geometry(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    inst_id: SketchEntityId,
) -> Result<Vec<u64>, Error> {
    let (_, inst) = find_block_instance(ctx, sk_id, inst_id)?;
    let inst = inst.clone();
    let (_, def) = find_block_def(ctx, inst.definition())?;
    let def_geom = formatted_geometry(def)?;
    let entities = all_entity_ids(&def_geom);
    if entities.is_empty() {
        return Ok(Vec::new());
    }
    apply_exploded_geometry(ctx, sk_id, &def_geom, &entities, &inst)
}

/// The curves of a definition with its properties. A curve with a property of its own keeps it,
/// and the others would lose the look of the block when the block disappears (explode-block-06).
fn formatted_geometry(def: &SketchBlockDefinition) -> Result<Sketch2D, Error> {
    let mut geometry = def.geometry().clone();
    for entity in all_entity_ids(def.geometry()) {
        let own = geometry.entity_format_overrides().get(&entity).cloned();
        let format = with_definition_style(own.unwrap_or_default(), def);
        geometry
            .set_entity_format(entity, format)
            .map_err(|e| Error(format!("explode block {:?}: {e}", def.name())))?;
    }
    Ok(geometry)
}

fn with_definition_style(
    mut format: SketchEntityFormat,
    def: &SketchBlockDefinition,
) -> SketchEntityFormat {
    if format.override_color.source != OVERRIDE_COLOR_SOURCE
        && let Some(color) = def.color()
    {
        format.override_color = color.clone();
    }
    if format.line_type.0.is_empty() {
        format.line_type.0 = def.line_type().unwrap_or_default().to_owned().into();
    }
    if format.line_weight == 0.0 {
        format.line_weight = def.line_weight().map_or(0.0, f64::from);
    }
    format
}

fn find_block_instance<'a>(
    ctx: &'a SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    inst_id: SketchEntityId,
) -> Result<(usize, &'a SketchBlockInstance), Error> {
    let placed = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    placed
        .block_instances()
        .iter()
        .enumerate()
        .find(|(_, b)| b.id() == inst_id)
        .ok_or_else(|| {
            Error(format!(
                "block instance {}: expected existing instance in sketch {}",
                inst_id.0, sk_id.0
            ))
        })
}

fn apply_exploded_geometry(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    def_geom: &crate::sketch::Sketch2D,
    entities: &[SketchEntityId],
    inst: &SketchBlockInstance,
) -> Result<Vec<u64>, Error> {
    let placed = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let mut target = placed.geometry().clone();
    let xform = block_similarity_transform(inst);
    let mut alloc = || ctx.allocator.allocate().map(SketchEntityId);
    let report = target
        .copy_transformed_selection(def_geom, entities, xform, &mut alloc)
        .map_err(|e| Error(format!("explode block {}: {e}", inst.id().0)))?;
    ctx.sketches
        .replace_geometry(sk_id, target)
        .map_err(|e| Error(e.to_string()))?;
    Ok(report.copies.into_iter().map(|id| id.0).collect())
}

fn block_similarity_transform(inst: &SketchBlockInstance) -> SketchSelectionTransform {
    SketchSelectionTransform::Similarity {
        position: inst.position(),
        radians: inst.rotation(),
        scale: inst.scale(),
    }
}

fn set_block_instance_color(
    ctx: &mut SketchWireContext<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SetBlockInstanceColorArgs =
        decode_args(METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let inst_id = SketchEntityId(args.instance_id);
    ctx.sketches
        .set_block_instance_color(sk_id, inst_id, args.color.map(|c| *c))
        .map_err(|e| Error(e.to_string()))?;
    let (idx, inst) = find_block_instance(ctx, sk_id, inst_id)?;
    encode_reply(&block_instance_info(ctx, idx, inst))
}

fn block_def_info(
    ctx: &SketchWireContext<'_>,
    index: usize,
    def: &SketchBlockDefinition,
) -> SketchBlockDefinitionInfo {
    SketchBlockDefinitionInfo {
        index: index as i64,
        name: def.name().to_owned(),
        entity_count: all_entity_ids(def.geometry()).len() as i64,
        instance_count: ctx.sketches.block_instance_count(def.name()) as i64,
        color: def.color().cloned().map(Box::new),
    }
}

fn block_instance_info(
    ctx: &SketchWireContext<'_>,
    index: usize,
    inst: &SketchBlockInstance,
) -> SketchBlockInfo {
    SketchBlockInfo {
        index: index as i64,
        id: inst.id().0,
        definition: inst.definition().to_owned(),
        position: Some(inst.position().to_vec()),
        rotation: inst.rotation(),
        scale: inst.scale(),
        entity_count: count_block_def_entities(ctx, inst.definition()),
        color: inst.color().cloned().map(Box::new),
    }
}

fn count_block_def_entities(ctx: &SketchWireContext<'_>, name: &str) -> i64 {
    ctx.sketches
        .block_definitions()
        .iter()
        .find(|d| d.name() == name)
        .map_or(0, |d| all_entity_ids(d.geometry()).len() as i64)
}
