// SPDX-License-Identifier: GPL-2.0-only
//! Sketch constraint authoring, entity enumeration, dimension listing, and DOF status wire handlers.

use super::{
    decode_wire_arguments, encode_wire_reply, ok_reply,
    sketch::{active_part, active_part_id, resolve_sketch_id, sketch_err},
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Document, DocumentGuid, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId};
use std::collections::BTreeSet;

pub(super) fn constrain_add(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddConstraintArgs = decode_wire_arguments(METHOD_SKETCH_ADD_CONSTRAINT, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Add Constraint", |doc| apply_constraint(doc, &args))
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn apply_constraint(doc: &mut PartDocument, args: &AddConstraintArgs) -> Result<(), DomainError> {
    let sketch_id = resolve_sketch_id(doc, args.sketch_index)?;
    let mut geom = doc
        .sketches()
        .get(sketch_id)
        .map_err(sketch_err)?
        .geometry()
        .clone();
    let entities = args.entities.as_deref().unwrap_or_default();
    let cid = doc.base_mut().reservations_mut().allocate()?;
    add_constraint_kind(&mut geom, cid, &args.kind, entities)?;
    doc.replace_sketch_geometry(sketch_id, geom)
}

fn add_constraint_kind(
    geom: &mut Sketch2D,
    cid: u64,
    kind: &str,
    entities: &[u64],
) -> Result<(), DomainError> {
    match kind {
        "ground" => add_ground(geom, cid, entities),
        "fix" => add_fix(geom, cid, entities),
        "horizontal" => geom
            .add_horizontal_constraint(cid, line_endpoints(geom, entities)?)
            .map_err(sketch_err),
        "vertical" => geom
            .add_vertical_constraint(cid, line_endpoints(geom, entities)?)
            .map_err(sketch_err),
        "coincident" => add_coincident(geom, cid, entities),
        "pointOnCircle" | "pointOnCurve" | "onCurve" => add_point_on_curve(geom, cid, entities),
        other => Err(sketch_err(format!("unsupported constraint kind {other:?}"))),
    }
}

fn add_fix(geom: &mut Sketch2D, cid: u64, entities: &[u64]) -> Result<(), DomainError> {
    let target = *entities.first().ok_or_else(|| sketch_err("fix entity"))?;
    let pt = center_or_point(geom, SketchEntityId(target));
    geom.add_fix_point(cid, pt).map_err(sketch_err)
}

fn add_point_on_curve(geom: &mut Sketch2D, cid: u64, entities: &[u64]) -> Result<(), DomainError> {
    if entities.len() < 2 {
        return Err(sketch_err("pointOnCurve requires [point, curve]"));
    }
    geom.add_point_on_circular_curve(
        cid,
        SketchEntityId(entities[0]),
        SketchEntityId(entities[1]),
    )
    .map_err(sketch_err)
}

fn add_ground(geom: &mut Sketch2D, cid: u64, entities: &[u64]) -> Result<(), DomainError> {
    let target = *entities
        .first()
        .ok_or_else(|| sketch_err("ground entity"))?;
    let pt = center_or_point(geom, SketchEntityId(target));
    geom.add_ground_point(cid, pt).map_err(sketch_err)
}

fn add_coincident(geom: &mut Sketch2D, cid: u64, entities: &[u64]) -> Result<(), DomainError> {
    if entities.len() < 2 {
        return Err(sketch_err("coincident requires 2 points"));
    }
    let pair = [SketchEntityId(entities[0]), SketchEntityId(entities[1])];
    geom.add_coincident_constraint(cid, pair)
        .map_err(sketch_err)
}

pub(super) fn line_endpoints(
    geom: &Sketch2D,
    entities: &[u64],
) -> Result<[SketchEntityId; 2], DomainError> {
    if entities.len() >= 2 {
        return Ok([SketchEntityId(entities[0]), SketchEntityId(entities[1])]);
    }
    let target = *entities.first().ok_or_else(|| sketch_err("line entity"))?;
    geom.lines()
        .iter()
        .find(|l| l.id.0 == target)
        .map(|l| l.endpoints)
        .ok_or_else(|| sketch_err("existing line or 2 points"))
}

fn center_or_point(geom: &Sketch2D, id: SketchEntityId) -> SketchEntityId {
    geom.circles()
        .iter()
        .find(|c| c.id == id)
        .map_or(id, |c| c.center)
}

pub(super) fn sketch_entities(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_ENTITIES, request)?;
    let doc = active_part(ws)?;
    let sketch_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let placed = doc
        .sketches()
        .get(sketch_id)
        .map_err(|e| Error(e.to_string()))?;
    let rows = build_entity_infos(doc, sketch_id, placed.geometry());
    encode_wire_reply(&EnumerateEntitiesResult {
        entities: Some(rows),
    })
}

fn build_entity_infos(
    doc: &PartDocument,
    sketch_id: DocumentSketchId,
    geom: &Sketch2D,
) -> Vec<SketchEntityInfo> {
    let mut rows = Vec::new();
    let guid = doc.guid();
    append_standalone_points(&mut rows, guid, sketch_id, geom);
    append_lines(&mut rows, guid, sketch_id, geom);
    append_circles(&mut rows, guid, sketch_id, geom);
    append_arcs(&mut rows, guid, sketch_id, geom);
    append_splines(&mut rows, guid, sketch_id, geom);
    append_equation_curves(&mut rows, guid, sketch_id, geom);
    rows
}

fn owned_point_ids(geom: &Sketch2D) -> BTreeSet<SketchEntityId> {
    let mut owned = BTreeSet::new();
    for line in geom.lines() {
        owned.extend(line.endpoints);
    }
    for circle in geom.circles() {
        owned.insert(circle.center);
    }
    for arc in geom.arcs() {
        owned.extend([arc.center, arc.start, arc.end]);
    }
    owned.extend(geom.extended_owned_point_ids());
    owned
}

fn append_standalone_points(
    rows: &mut Vec<SketchEntityInfo>,
    guid: DocumentGuid,
    sketch_id: DocumentSketchId,
    geom: &Sketch2D,
) {
    let owned = owned_point_ids(geom);
    for pt in geom.points().iter().filter(|p| !owned.contains(&p.id)) {
        rows.push(SketchEntityInfo {
            id: pt.id.0,
            kind: "point".into(),
            points: Some(vec![Some(pt.position.to_vec())]),
            reference_key: entity_ref_key(guid, sketch_id, pt.id),
            ..SketchEntityInfo::default()
        });
    }
}

fn append_lines(
    rows: &mut Vec<SketchEntityInfo>,
    guid: DocumentGuid,
    sketch_id: DocumentSketchId,
    geom: &Sketch2D,
) {
    for line in geom.lines() {
        let p0 = point_coords(geom, line.endpoints[0]);
        let p1 = point_coords(geom, line.endpoints[1]);
        rows.push(SketchEntityInfo {
            id: line.id.0,
            kind: "line".into(),
            points: Some(vec![Some(p0), Some(p1)]),
            reference_key: entity_ref_key(guid, sketch_id, line.id),
            ..SketchEntityInfo::default()
        });
    }
}

fn append_circles(
    rows: &mut Vec<SketchEntityInfo>,
    guid: DocumentGuid,
    sketch_id: DocumentSketchId,
    geom: &Sketch2D,
) {
    for circle in geom.circles() {
        rows.push(SketchEntityInfo {
            id: circle.id.0,
            kind: "circle".into(),
            radius: circle.radius,
            points: Some(vec![Some(point_coords(geom, circle.center))]),
            reference_key: entity_ref_key(guid, sketch_id, circle.id),
            ..SketchEntityInfo::default()
        });
    }
}

fn append_arcs(
    rows: &mut Vec<SketchEntityInfo>,
    guid: DocumentGuid,
    sketch_id: DocumentSketchId,
    geom: &Sketch2D,
) {
    for arc in geom.arcs() {
        rows.push(SketchEntityInfo {
            id: arc.id.0,
            kind: "arc".into(),
            radius: arc_radius(geom, arc.center, arc.start),
            reference_key: entity_ref_key(guid, sketch_id, arc.id),
            ..SketchEntityInfo::default()
        });
    }
}

fn append_splines(
    rows: &mut Vec<SketchEntityInfo>,
    guid: DocumentGuid,
    sketch_id: DocumentSketchId,
    geom: &Sketch2D,
) {
    for (id, pts) in geom.spline_wire_summaries() {
        let coords = pts.into_iter().map(|p| Some(p.to_vec())).collect();
        rows.push(SketchEntityInfo {
            id: id.0,
            kind: "spline".into(),
            points: Some(coords),
            reference_key: entity_ref_key(guid, sketch_id, id),
            ..SketchEntityInfo::default()
        });
    }
}

fn append_equation_curves(
    rows: &mut Vec<SketchEntityInfo>,
    guid: DocumentGuid,
    sketch_id: DocumentSketchId,
    geom: &Sketch2D,
) {
    for (id, samples) in geom.equation_curve_wire_summaries() {
        let coords = samples.into_iter().map(|p| Some(p.to_vec())).collect();
        rows.push(SketchEntityInfo {
            id: id.0,
            kind: "equationCurve".into(),
            points: Some(coords),
            reference_key: entity_ref_key(guid, sketch_id, id),
            ..SketchEntityInfo::default()
        });
    }
}

fn point_coords(geom: &Sketch2D, id: SketchEntityId) -> Vec<f64> {
    geom.point(id)
        .map(|p| p.position.to_vec())
        .unwrap_or_default()
}

fn entity_ref_key(guid: DocumentGuid, sketch_id: DocumentSketchId, id: SketchEntityId) -> String {
    format!("{guid}:sketch:{}:entity:{}", sketch_id.0, id.0)
}

fn arc_radius(geom: &Sketch2D, center: SketchEntityId, start: SketchEntityId) -> f64 {
    let Ok(c) = geom.point(center) else {
        return 0.0;
    };
    let Ok(s) = geom.point(start) else {
        return 0.0;
    };
    (s.position[0] - c.position[0]).hypot(s.position[1] - c.position[1])
}

pub(super) fn sketch_dimensions(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_DIMENSIONS, request)?;
    let doc = active_part(ws)?;
    let sketch_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let placed = doc
        .sketches()
        .get(sketch_id)
        .map_err(|e| Error(e.to_string()))?;
    let dims = collect_dimensions(doc, placed.geometry());
    encode_wire_reply(&ListDimensionsResult {
        dimensions: Some(dims),
    })
}

fn collect_dimensions(doc: &PartDocument, geom: &Sketch2D) -> Vec<DimensionInfo> {
    geom.dimension_parameters()
        .into_iter()
        .enumerate()
        .map(|(index, (cid, kind, pid))| build_dim_info(doc, geom, index as i64, cid, kind, pid))
        .collect()
}

fn build_dim_info(
    doc: &PartDocument,
    geom: &Sketch2D,
    index: i64,
    cid: u64,
    kind: &str,
    pid: u64,
) -> DimensionInfo {
    let (name, expression, param_val) = read_dim_param(doc, pid);
    DimensionInfo {
        index,
        name,
        kind: kind.into(),
        expression,
        value: geom
            .measure_dimension_raw(cid)
            .map_or(param_val, |(v, _)| v),
        driven: geom.dimension_is_reference_raw(cid),
        ..DimensionInfo::default()
    }
}

fn read_dim_param(doc: &PartDocument, pid: u64) -> (String, String, f64) {
    let Some(p) = doc.parameters().get(pid) else {
        return (String::new(), String::new(), 0.0);
    };
    let val = p.current_value().map_or(0.0, |q| q.value);
    (p.name.clone(), p.source.clone(), val)
}

pub(super) fn sketch_constraint_status(
    ws: &WorkspaceState,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_CONSTRAINT_STATUS, request)?;
    let doc = active_part(ws)?;
    let sid = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let result = doc
        .analyze_sketch_constraints(sid, super::sketch::SKETCH_SOLVE_TOL_CM)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&result)
}
