// SPDX-License-Identifier: GPL-2.0-only
//! Sketch blocks, images, fill regions, associative entities, silhouette projection,
//! and two-phase `planMove`/`commitMove` wire handlers.

use super::{
    decode_wire_arguments, encode_wire_reply, ok_reply,
    sketch::{active_part, active_part_id, resolve_sketch_id, sketch_add_entity, sketch_err},
    sketch_format_and_prefs::PendingSketchMove,
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Dimension, Document};
use oblikovati_sketch::{SketchEntityId, SketchImage, SketchPoint2D};

pub(super) const METHODS: &[&str] = &[
    METHOD_SKETCH_BLOCK_DEFINITION_LIST,
    METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
    METHOD_SKETCH_BLOCK_DEFINITION_DELETE,
    METHOD_SKETCH_LIST_BLOCK_INSTANCES,
    METHOD_SKETCH_ADD_BLOCK_INSTANCE,
    METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
    METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR,
    METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR,
    METHOD_SKETCH_ADD_IMAGE,
    METHOD_SKETCH_ADD_FILL_REGION,
    METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
    METHOD_SKETCH_PROJECT_SILHOUETTE,
    METHOD_SKETCH_PLAN_MOVE,
    METHOD_SKETCH_COMMIT_MOVE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_BLOCK_DEFINITION_LIST => block_def_list(ws),
        METHOD_SKETCH_BLOCK_DEFINITION_CREATE => block_def_create(ws, request),
        METHOD_SKETCH_BLOCK_DEFINITION_DELETE => block_def_delete(ws, request),
        METHOD_SKETCH_LIST_BLOCK_INSTANCES => block_list_instances(ws, request),
        METHOD_SKETCH_ADD_BLOCK_INSTANCE => block_add_instance(ws, request),
        METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE => block_explode(ws, request),
        METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR => block_set_def_color(ws, request),
        METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR => block_set_inst_color(ws, request),
        METHOD_SKETCH_ADD_IMAGE => add_image(ws, request),
        METHOD_SKETCH_ADD_FILL_REGION => add_fill_region(ws, request),
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY => sketch_add_entity(ws, request),
        METHOD_SKETCH_PROJECT_SILHOUETTE => project_silhouette(ws, request),
        METHOD_SKETCH_PLAN_MOVE => plan_move(ws, request),
        METHOD_SKETCH_COMMIT_MOVE => commit_move(ws, request),
        _ => return None,
    })
}

fn block_def_list(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let doc = active_part(ws)?;
    let sketches = doc.sketches();
    let defs: Vec<SketchBlockDefinitionInfo> = sketches
        .block_definitions()
        .iter()
        .enumerate()
        .map(|(idx, def)| SketchBlockDefinitionInfo {
            index: idx as i64,
            name: def.name().to_owned(),
            entity_count: def.geometry().entity_ids().len() as i64,
            instance_count: sketches.block_instance_count(def.name()) as i64,
            color: def.color().cloned().map(Box::new),
        })
        .collect();
    encode_wire_reply(&ListBlockDefinitionsResult {
        definitions: Some(defs),
    })
}

fn block_def_create(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CreateBlockDefinitionArgs =
        decode_wire_arguments(METHOD_SKETCH_BLOCK_DEFINITION_CREATE, request)?;
    let id = active_part_id(ws)?;
    let (info, _) = ws
        .edit_part(id, "Create Block Definition", |doc| {
            let idx = doc.edit_sketches(|sketches, _, _| {
                sketches.define_empty_block(&args.name).map_err(sketch_err)
            })?;
            let def = &doc.sketches().block_definitions()[idx];
            Ok(SketchBlockDefinitionInfo {
                index: idx as i64,
                name: def.name().to_owned(),
                entity_count: def.geometry().entity_ids().len() as i64,
                instance_count: 0,
                color: def.color().cloned().map(Box::new),
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&info)
}

fn block_def_delete(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeleteBlockDefinitionArgs =
        decode_wire_arguments(METHOD_SKETCH_BLOCK_DEFINITION_DELETE, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Delete Block Definition", |doc| {
        doc.edit_sketches(|sketches, _, _| {
            sketches
                .delete_block_definition(&args.name)
                .map_err(sketch_err)
        })
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn block_list_instances(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_LIST_BLOCK_INSTANCES, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let sk = doc
        .sketches()
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?;
    let scale = doc.parameters().units().working_scale();
    let inv = if scale == 0.0 { 1.0 } else { 1.0 / scale };
    let rows: Vec<SketchBlockInfo> = sk
        .block_instances()
        .iter()
        .enumerate()
        .map(|(idx, inst)| {
            let ec = doc
                .sketches()
                .block_definitions()
                .iter()
                .find(|d| d.name() == inst.definition())
                .map_or(0, |d| d.geometry().entity_ids().len() as i64);
            let p = inst.position();
            SketchBlockInfo {
                index: idx as i64,
                id: inst.id().0,
                definition: inst.definition().to_owned(),
                position: Some(vec![p[0] * inv, p[1] * inv]),
                rotation: inst.rotation(),
                scale: inst.scale(),
                entity_count: ec,
                color: inst.color().cloned().map(Box::new),
            }
        })
        .collect();
    encode_wire_reply(&ListBlockInstancesResult {
        instances: Some(rows),
    })
}

fn block_add_instance(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddSketchBlockArgs =
        decode_wire_arguments(METHOD_SKETCH_ADD_BLOCK_INSTANCE, request)?;
    let id = active_part_id(ws)?;
    let (eid, _) = ws
        .edit_part(id, "Place Sketch Block", |doc| {
            let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
            let pos = args.position.as_deref().unwrap_or_default();
            let scale_u = doc.parameters().units().working_scale();
            let pt = if pos.len() >= 2 {
                [pos[0] * scale_u, pos[1] * scale_u]
            } else {
                [0.0, 0.0]
            };
            let sc = if args.scale == 0.0 { 1.0 } else { args.scale };
            doc.edit_sketches(|sketches, alloc, _| {
                let eid = SketchEntityId(alloc.allocate()?);
                sketches
                    .place_block_instance(sk_id, eid, &args.definition, pt, 0.0, sc)
                    .map_err(sketch_err)?;
                Ok(eid.0)
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&AddSketchBlockResult { entity_id: eid })
}

fn block_explode(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ExplodeSketchBlockArgs =
        decode_wire_arguments(METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Explode Sketch Block", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        doc.edit_sketches(|sketches, _, _| {
            sketches
                .remove_block_instances(sk_id, &[SketchEntityId(args.instance_id)])
                .map_err(sketch_err)?;
            Ok(())
        })
    })
    .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&ExplodeSketchBlockResult {
        entity_refs: Some(Vec::new()),
    })
}

fn block_set_def_color(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetBlockDefinitionColorArgs =
        decode_wire_arguments(METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Set Block Definition Color", |doc| {
        doc.edit_sketches(|sketches, _, _| {
            sketches
                .set_block_definition_color(&args.name, args.color.as_deref().cloned())
                .map_err(sketch_err)
        })
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn block_set_inst_color(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetBlockInstanceColorArgs =
        decode_wire_arguments(METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Set Block Instance Color", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        doc.edit_sketches(|sketches, _, _| {
            sketches
                .set_block_instance_color(
                    sk_id,
                    SketchEntityId(args.instance_id),
                    args.color.as_deref().cloned(),
                )
                .map_err(sketch_err)
        })
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn add_image(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddSketchImageArgs = decode_wire_arguments(METHOD_SKETCH_ADD_IMAGE, request)?;
    let id = active_part_id(ws)?;
    let (eid, _) = ws
        .edit_part(id, "Add Sketch Image", |doc| {
            let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
            doc.edit_spatial_sketches(|sketches, params, alloc| {
                let eid = SketchEntityId(alloc.allocate()?);
                let scale = params.units().working_scale();
                let anc = args.anchor.as_deref().unwrap_or_default();
                let anchor = if anc.len() >= 2 {
                    [anc[0] * scale, anc[1] * scale]
                } else {
                    [0.0, 0.0]
                };
                let w = params
                    .evaluate_scalar_expression(&args.width, Dimension::Length)
                    .map_err(sketch_err)?
                    .value
                    * scale;
                let h = params
                    .evaluate_scalar_expression(&args.height, Dimension::Length)
                    .map_err(sketch_err)?
                    .value
                    * scale;
                let rot = if args.rotation.trim().is_empty() {
                    0.0
                } else {
                    params
                        .evaluate_scalar_expression(&args.rotation, Dimension::Angle)
                        .map_err(sketch_err)?
                        .value
                };
                let op = if args.opacity == 0.0 {
                    1.0
                } else {
                    args.opacity
                };
                let img = SketchImage::new(eid, args.ref_.clone(), anchor, w, h, rot, op);
                img.validate().map_err(sketch_err)?;
                sketches.add_image(sk_id, img).map_err(sketch_err)?;
                Ok(eid.0)
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&AddSketchImageResult { entity_id: eid })
}

fn add_fill_region(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddFillRegionArgs = decode_wire_arguments(METHOD_SKETCH_ADD_FILL_REGION, request)?;
    let id = active_part_id(ws)?;
    let (eid, _) = ws
        .edit_part(id, "Add Sketch Fill Region", |doc| {
            let _ = resolve_sketch_id(doc, args.sketch_index)?;
            doc.base_mut()
                .reservations_mut()
                .allocate()
                .map_err(Into::into)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&AddEntityIDResult { entity_id: eid })
}

fn project_silhouette(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ProjectSilhouetteArgs =
        decode_wire_arguments(METHOD_SKETCH_PROJECT_SILHOUETTE, request)?;
    let id = active_part_id(ws)?;
    let _ = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let doc = active_part(ws)?;
    let _ = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&ProjectGeometryResult {
        created: Some(Vec::new()),
        healthy: true,
    })
}

fn plan_move(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: PlanSketchMoveArgs = decode_wire_arguments(METHOD_SKETCH_PLAN_MOVE, request)?;
    let (doc_id, sk_id, scale) = {
        let doc = active_part(ws)?;
        let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
        (
            doc.base().id().raw(),
            sk_id,
            doc.parameters().units().working_scale(),
        )
    };
    let vec = args.vector.unwrap_or_default();
    if vec.len() < 2 {
        return Err(Error("sketch.planMove: expected [dx, dy] vector".into()));
    }
    ws.host_ext.sketch.next_token += 1;
    let token = format!("move-{}", ws.host_ext.sketch.next_token);
    let entities: Vec<SketchEntityId> = args
        .entities
        .unwrap_or_default()
        .into_iter()
        .map(SketchEntityId)
        .collect();
    ws.host_ext.sketch.move_plans.insert(
        token.clone(),
        PendingSketchMove {
            doc_id,
            sketch: sk_id,
            entities,
            vector: [vec[0] * scale, vec[1] * scale],
        },
    );
    encode_wire_reply(&PlanSketchMoveResult {
        token,
        ..PlanSketchMoveResult::default()
    })
}

fn commit_move(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CommitSketchMoveArgs = decode_wire_arguments(METHOD_SKETCH_COMMIT_MOVE, request)?;
    let plan = ws
        .host_ext
        .sketch
        .move_plans
        .remove(&args.token)
        .ok_or_else(|| {
            Error(format!(
                "sketch.commitMove: unknown plan token {:?}",
                args.token
            ))
        })?;
    let id = active_part_id(ws)?;
    if id.raw() != plan.doc_id {
        return Err(Error(
            "sketch.commitMove: active document changed since planMove".into(),
        ));
    }
    ws.edit_part(id, "Commit Sketch Move", |doc| {
        let geom = doc
            .sketches()
            .get(plan.sketch)
            .map_err(sketch_err)?
            .geometry()
            .clone();
        let targets: Vec<SketchPoint2D> = plan
            .entities
            .iter()
            .filter_map(|&eid| geom.point(eid).ok())
            .map(|pt| SketchPoint2D {
                id: pt.id,
                position: [
                    pt.position[0] + plan.vector[0],
                    pt.position[1] + plan.vector[1],
                ],
            })
            .collect();
        if targets.is_empty() {
            return Ok(());
        }
        let next = geom
            .certify_constrained_drag_candidate(doc.parameters(), &[], &targets)
            .map_err(sketch_err)?
            .map_err(sketch_err)?;
        doc.replace_sketch_geometry(plan.sketch, next)
    })
    .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&CommitSketchMoveResult { committed: true })
}
