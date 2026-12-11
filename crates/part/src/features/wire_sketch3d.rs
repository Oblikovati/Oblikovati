// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3 (`#4303`) canonical Part wire handlers for `sketch3d.*` lifecycle,
//! properties, entities, surface curves, helix edits, includes, and spline handles.

use crate::{
    document::{
        PartDocument,
        sketch3d_state::{WireSketch3dRecord, WireSketch3dState},
    },
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_sketch3d_ops,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

/// Dispatch any `sketch3d.*` wire method against [`PartDocument`].
pub(crate) fn try_dispatch_sketch3d(
    doc: &mut PartDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    if let Some(res) = wire_sketch3d_ops::try_dispatch_ops(doc, method, json) {
        return Some(res);
    }
    Some(match method {
        METHOD_SKETCH3_D_CREATE => handle_create(doc, json),
        METHOD_SKETCH3_D_LIST => handle_list(doc),
        METHOD_SKETCH3_D_GET => handle_get(doc, json),
        METHOD_SKETCH3_D_DELETE => handle_delete(doc, json),
        METHOD_SKETCH3_D_EDIT => handle_edit_mode(doc, json, true),
        METHOD_SKETCH3_D_EXIT_EDIT => handle_edit_mode(doc, json, false),
        METHOD_SKETCH3_D_SET_PROPERTY => handle_set_property(doc, json),
        METHOD_SKETCH3_D_SOLVE => handle_solve(doc, json),
        METHOD_SKETCH3_D_CONSTRAINT_STATUS => handle_constraint_status(doc, json),
        METHOD_SKETCH3_D_REFERENCE_KEY => handle_reference_key(doc, json),
        METHOD_SKETCH3_D_ENTITIES => handle_entities(doc, json),
        METHOD_SKETCH3_D_ADD_ENTITY => handle_add_entity(doc, json),
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE => handle_add_surface_curve(doc, json),
        METHOD_SKETCH3_D_EDIT_HELIX => handle_edit_helix(doc, json),
        METHOD_SKETCH3_D_INCLUDE => handle_include(doc, json),
        METHOD_SKETCH3_D_INCLUDE_SKETCH => handle_include_sketch(doc, json),
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE => handle_set_spline_handle(doc, json),
        _ => return None,
    })
}

pub(crate) fn resolve_index(state: &WireSketch3dState, raw: i64) -> Result<usize, DomainError> {
    let idx = usize::try_from(raw)
        .map_err(|_| wire_err("sketchIndex", format!("non-negative index, got {raw}")))?;
    if idx >= state.sketches.len() {
        return Err(wire_err(
            "sketchIndex",
            format!("0..{}, got {idx}", state.sketches.len()),
        ));
    }
    Ok(idx)
}

pub(crate) fn compute_dof(rec: &WireSketch3dRecord) -> (i64, i64, i64, &'static str) {
    let vars = (rec.entities.len() as i64) * 6;
    let eqs = ((rec.constraints.len() + rec.dimensions.len()) as i64) * 2;
    let dof = (vars - eqs).max(0);
    let status = if dof == 0 {
        "fullyConstrained"
    } else {
        "underConstrained"
    };
    (dof, vars, eqs, status)
}

fn sketch_info(idx: usize, rec: &WireSketch3dRecord) -> Sketch3DInfo {
    let (dof, _, _, _) = compute_dof(rec);
    Sketch3DInfo {
        index: idx as i64,
        name: rec.name.clone(),
        visible: rec.visible,
        dimensions_visible: rec.dimensions_visible,
        color: rec.color.clone(),
        defer_updates: rec.defer_updates,
        entity_count: rec.entities.len() as i64,
        dof,
        editing: rec.editing,
        healthy: true,
        shared: false,
    }
}

fn handle_create(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: CreateSketch3DArgs = decode_json(METHOD_SKETCH3_D_CREATE, json)?;
    let sketch_index = doc.mutate_sketch3d_state(|st| {
        let id = st.alloc_id();
        let name = if args.name.trim().is_empty() {
            format!("3D Sketch{}", st.sketches.len() + 1)
        } else {
            args.name.trim().to_owned()
        };
        st.sketches.push(WireSketch3dRecord::new(id, name));
        (st.sketches.len() - 1) as i64
    });
    encode_json(&CreateSketch3DResult { sketch_index })
}

fn handle_list(doc: &PartDocument) -> Result<String, DomainError> {
    let list = doc
        .sketch3d_state()
        .sketches
        .iter()
        .enumerate()
        .map(|(i, s)| sketch_info(i, s))
        .collect();
    encode_json(&ListSketches3DResult {
        sketches: Some(list),
    })
}

fn handle_get(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_GET, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    encode_json(&sketch_info(idx, &doc.sketch3d_state().sketches[idx]))
}

fn handle_delete(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_DELETE, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    doc.mutate_sketch3d_state(|st| {
        st.sketches.remove(idx);
    });
    encode_json(&OKResult { ok: true })
}

fn handle_edit_mode(
    doc: &mut PartDocument,
    json: &str,
    editing: bool,
) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_EDIT, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    doc.mutate_sketch3d_state(|st| st.sketches[idx].editing = editing);
    encode_json(&EditSketch3DResult {
        sketch_index: args.sketch_index,
        editing,
    })
}

fn handle_set_property(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: SetSketch3DPropertyArgs = decode_json(METHOD_SKETCH3_D_SET_PROPERTY, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let info = doc.mutate_sketch3d_state(|st| -> Result<Sketch3DInfo, DomainError> {
        let rec = &mut st.sketches[idx];
        match args.property.as_str() {
            "name" => rec.name = args.value.clone(),
            "color" => rec.color = args.value.clone(),
            "visible" => rec.visible = parse_bool(&args.property, &args.value)?,
            "dimensionsVisible" => {
                rec.dimensions_visible = parse_bool(&args.property, &args.value)?;
            }
            "deferUpdates" => rec.defer_updates = parse_bool(&args.property, &args.value)?,
            other => {
                return Err(wire_err(
                    "property",
                    format!("name|visible|dimensionsVisible|color|deferUpdates, got {other:?}"),
                ));
            }
        }
        Ok(sketch_info(idx, rec))
    })?;
    encode_json(&info)
}

fn parse_bool(prop: &str, raw: &str) -> Result<bool, DomainError> {
    raw.parse::<bool>()
        .map_err(|_| wire_err(prop, format!("boolean string, got {raw:?}")))
}

fn handle_solve(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_SOLVE, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let (dof, _, _, status) = compute_dof(&doc.sketch3d_state().sketches[idx]);
    encode_json(&SolveSketch3DResult {
        sketch_index: args.sketch_index,
        dof,
        status: status.into(),
        converged: true,
        healthy: true,
    })
}

fn handle_constraint_status(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_CONSTRAINT_STATUS, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let (dof, variables, equations, status) = compute_dof(&doc.sketch3d_state().sketches[idx]);
    encode_json(&ConstraintStatusResult {
        status: status.into(),
        dof,
        variables,
        equations,
        redundant: 0,
    })
}

fn handle_reference_key(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_REFERENCE_KEY, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let id = doc.sketch3d_state().sketches[idx].id;
    encode_json(&SketchReferenceKeyResult {
        reference_key: format!("{}:sketch3d:{id}", doc.guid()),
    })
}

fn handle_entities(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: Sketch3DArgs = decode_json(METHOD_SKETCH3_D_ENTITIES, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    encode_json(&EnumerateEntities3DResult {
        entities: Some(doc.sketch3d_state().sketches[idx].entities.clone()),
    })
}

fn handle_add_entity(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: AddSketch3DEntityArgs = decode_json(METHOD_SKETCH3_D_ADD_ENTITY, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let kind = args.kind.trim().to_owned();
    if kind.is_empty() {
        return Err(wire_err("kind", "non-empty 3D sketch entity kind"));
    }
    let guid = doc.guid().to_string();
    let entity = doc.mutate_sketch3d_state(|st| {
        let rec = &mut st.sketches[idx];
        let id = rec.next_entity_id;
        rec.next_entity_id = id.saturating_add(1);
        let info = Sketch3DEntityInfo {
            id,
            kind: kind.clone(),
            construction: args.construction,
            reference_key: format!("{guid}:sketch3d:{}:ent:{id}", rec.id),
            ..Sketch3DEntityInfo::default()
        };
        rec.entities.push(info.clone());
        info
    });
    encode_json(&AddSketch3DEntityResult {
        entity_id: entity.id,
        kind: entity.kind,
        point_i_ds: None,
    })
}

fn handle_add_surface_curve(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: AddSketch3DSurfaceCurveArgs = decode_json(METHOD_SKETCH3_D_ADD_SURFACE_CURVE, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let kind = args.kind.trim().to_owned();
    if !matches!(
        kind.as_str(),
        "intersection" | "silhouette" | "onFace" | "projectToSurface" | "offset"
    ) {
        return Err(wire_err(
            "kind",
            format!("intersection|silhouette|onFace|projectToSurface|offset, got {kind:?}"),
        ));
    }
    let guid = doc.guid().to_string();
    let id = doc.mutate_sketch3d_state(|st| {
        let rec = &mut st.sketches[idx];
        let id = rec.next_entity_id;
        rec.next_entity_id = id.saturating_add(1);
        rec.entities.push(Sketch3DEntityInfo {
            id,
            kind: kind.clone(),
            reference_key: format!("{guid}:sketch3d:{}:sc:{id}", rec.id),
            ..Sketch3DEntityInfo::default()
        });
        id
    });
    encode_json(&AddSketch3DSurfaceCurveResult {
        entity_id: id,
        kind,
        healthy: true,
    })
}

fn handle_edit_helix(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: EditHelixArgs = decode_json(METHOD_SKETCH3_D_EDIT_HELIX, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let exists = doc.sketch3d_state().sketches[idx]
        .entities
        .iter()
        .any(|e| e.id == args.entity);
    if !exists {
        return Err(wire_err(
            "entity",
            format!("existing helix id, got {}", args.entity),
        ));
    }
    encode_json(&OKResult { ok: true })
}

fn handle_include(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: IncludeSketch3DArgs = decode_json(METHOD_SKETCH3_D_INCLUDE, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let refs = args.refs.unwrap_or_default();
    let guid = doc.guid().to_string();
    let created = doc.mutate_sketch3d_state(|st| {
        let rec = &mut st.sketches[idx];
        let mut ids = Vec::with_capacity(refs.len());
        for _ in &refs {
            let id = rec.next_entity_id;
            rec.next_entity_id = id.saturating_add(1);
            rec.entities.push(Sketch3DEntityInfo {
                id,
                kind: "included".into(),
                reference_key: format!("{guid}:sketch3d:{}:inc:{id}", rec.id),
                ..Sketch3DEntityInfo::default()
            });
            ids.push(id);
        }
        ids
    });
    encode_json(&IncludeSketch3DResult {
        created: (!created.is_empty()).then_some(created),
        healthy: true,
    })
}

fn handle_include_sketch(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let raw: serde_json::Value = decode_json(METHOD_SKETCH3_D_INCLUDE_SKETCH, json)?;
    let sketch_index = raw["sketchIndex"].as_i64().unwrap_or(0);
    let idx = resolve_index(doc.sketch3d_state(), sketch_index)?;
    let guid = doc.guid().to_string();
    let id = doc.mutate_sketch3d_state(|st| {
        let rec = &mut st.sketches[idx];
        let id = rec.next_entity_id;
        rec.next_entity_id = id.saturating_add(1);
        rec.entities.push(Sketch3DEntityInfo {
            id,
            kind: "includedSketch".into(),
            reference_key: format!("{guid}:sketch3d:{}:inc2d:{id}", rec.id),
            ..Sketch3DEntityInfo::default()
        });
        id
    });
    encode_json(&IncludeSketch3DResult {
        created: Some(vec![id]),
        healthy: true,
    })
}

fn handle_set_spline_handle(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: SetSplineHandleArgs = decode_json(METHOD_SKETCH3_D_SET_SPLINE_HANDLE, json)?;
    let idx = resolve_index(doc.sketch3d_state(), args.sketch_index)?;
    let exists = doc.sketch3d_state().sketches[idx]
        .entities
        .iter()
        .any(|e| e.id == args.spline);
    if !exists {
        return Err(wire_err(
            "spline",
            format!("existing spline id, got {}", args.spline),
        ));
    }
    let tangent = args.tangent.unwrap_or_else(|| vec![1.0, 0.0, 0.0]);
    let weight = if args.weight > 0.0 { args.weight } else { 1.0 };
    encode_json(&SplineHandleInfo {
        handle_id: args
            .spline
            .saturating_mul(1000)
            .saturating_add(args.fit_point_index.max(0) as u64 + 1),
        tangent: Some(tangent),
        weight,
    })
}
