// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch creation and entity authoring (including 3-point curves) wire handlers.

use super::{
    decode_wire_arguments, encode_wire_reply,
    sketch_queries::{constrain_add, sketch_constraint_status, sketch_dimensions, sketch_entities},
};
use crate::{session::OpenDocument, workspace::Workspace};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DatumFeatureId, Document, DocumentId, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId, SketchPlane};
use oblikovati_storage::DocumentFiles;

pub(super) const METHODS: &[&str] = &[
    METHOD_SKETCH_CREATE,
    METHOD_SKETCH_ADD_ENTITY,
    METHOD_SKETCH_ENTITIES,
    METHOD_SKETCH_DIMENSIONS,
    METHOD_SKETCH_CONSTRAINT_STATUS,
    METHOD_SKETCH_ADD_CONSTRAINT,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_CREATE => sketch_create(ws, request),
        METHOD_SKETCH_ADD_ENTITY => sketch_add_entity(ws, request),
        METHOD_SKETCH_ENTITIES => sketch_entities(ws, request),
        METHOD_SKETCH_DIMENSIONS => sketch_dimensions(ws, request),
        METHOD_SKETCH_CONSTRAINT_STATUS => sketch_constraint_status(ws, request),
        METHOD_SKETCH_ADD_CONSTRAINT => constrain_add(ws, request),
        _ => return None,
    })
}

fn sketch_create<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: CreateSketchArgs = decode_wire_arguments(METHOD_SKETCH_CREATE, request)?;
    let id = active_part_id(ws)?;
    let (sketch_id, _) = ws
        .edit_part(id, "Create Sketch", |doc| create_placed_sketch(doc, &args))
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&CreateSketchResult {
        sketch_index: sketch_id.0 as i64,
        ..CreateSketchResult::default()
    })
}

fn create_placed_sketch(
    doc: &mut PartDocument,
    args: &CreateSketchArgs,
) -> Result<DocumentSketchId, DomainError> {
    let name = format!("Sketch{}", doc.sketches().sketches().len() + 1);
    let plane = origin_plane(&args.plane);
    let mut geom = Sketch2D::default();
    if args.work_plane_index.as_deref().copied().unwrap_or(0) <= 0 {
        add_grounded_origin(doc, &mut geom)?;
    }
    let sketch_id = doc.add_sketch(&name, plane, geom)?;
    if let Some(wp) = args.work_plane_index.as_deref().copied().filter(|&v| v > 0) {
        doc.attach_sketch_to_work_plane(sketch_id, DatumFeatureId(wp as u64))?;
    }
    Ok(sketch_id)
}

fn add_grounded_origin(doc: &mut PartDocument, geom: &mut Sketch2D) -> Result<(), DomainError> {
    let origin = alloc_entity(doc)?;
    let cid = doc.base_mut().reservations_mut().allocate()?;
    geom.add_point(origin, [0.0, 0.0]).map_err(sketch_err)?;
    geom.add_ground_point(cid, origin).map_err(sketch_err)
}

fn origin_plane(name: &str) -> SketchPlane {
    match name.trim().to_ascii_lowercase().as_str() {
        "xz" => SketchPlane::xz(),
        "yz" => SketchPlane::yz(),
        _ => SketchPlane::xy(),
    }
}

fn sketch_add_entity<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: AddSketchEntityArgs = decode_wire_arguments(METHOD_SKETCH_ADD_ENTITY, request)?;
    let id = active_part_id(ws)?;
    let (res, _) = ws
        .edit_part(id, "Add Sketch Entity", |doc| {
            add_entity_to_part(doc, &args)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&res)
}

fn add_entity_to_part(
    doc: &mut PartDocument,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let sketch_id = resolve_sketch_id(doc, args.sketch_index)?;
    let mut geom = doc
        .sketches()
        .get(sketch_id)
        .map_err(sketch_err)?
        .geometry()
        .clone();
    let res = dispatch_entity_kind(doc, &mut geom, args)?;
    doc.replace_sketch_geometry(sketch_id, geom)?;
    Ok(res)
}

fn dispatch_entity_kind(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    match args.kind.as_str() {
        "point" => add_point_entity(doc, geom, args),
        "line" => add_line_entity(doc, geom, args),
        "circle" => add_circle_entity(doc, geom, args),
        "arc" => add_arc_entity(doc, geom, args),
        other => Err(sketch_err(format!(
            "unsupported sketch entity kind {other:?}"
        ))),
    }
}

fn add_point_entity(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pts = extract_points(args);
    let pos = *pts
        .first()
        .ok_or_else(|| sketch_err("point requires 1 point"))?;
    let id = alloc_entity(doc)?;
    geom.add_point(id, pos).map_err(sketch_err)?;
    Ok(entity_reply(id, "point", vec![id.0]))
}

fn add_line_entity(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pts = extract_points(args);
    if pts.len() < 2 {
        return Err(sketch_err("line requires 2 points"));
    }
    let p0 = find_or_add_point(doc, geom, pts[0])?;
    let p1 = find_or_add_point(doc, geom, pts[1])?;
    let line_id = alloc_entity(doc)?;
    geom.add_line(line_id, [p0, p1]).map_err(sketch_err)?;
    Ok(entity_reply(line_id, "line", vec![p0.0, p1.0]))
}

fn find_or_add_point(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    pos: [f64; 2],
) -> Result<SketchEntityId, DomainError> {
    if let Some(existing) = geom
        .points()
        .iter()
        .find(|p| (p.position[0] - pos[0]).hypot(p.position[1] - pos[1]) < 1e-6)
    {
        return Ok(existing.id);
    }
    let id = alloc_entity(doc)?;
    geom.add_point(id, pos).map_err(sketch_err)?;
    Ok(id)
}

fn add_circle_entity(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pts = extract_points(args);
    if args.variant == "threePoint" {
        return add_three_point_circle(doc, geom, &pts);
    }
    let center_pos = *pts
        .first()
        .ok_or_else(|| sketch_err("circle requires center"))?;
    let (radius_cm, bound_param) = resolve_radius(doc, &args.radius)?;
    insert_circle(doc, geom, center_pos, radius_cm, bound_param)
}

fn insert_circle(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    center_pos: [f64; 2],
    radius_cm: f64,
    bound_param: Option<u64>,
) -> Result<AddSketchEntityResult, DomainError> {
    let (center, circle_id) = (alloc_entity(doc)?, alloc_entity(doc)?);
    geom.add_point(center, center_pos).map_err(sketch_err)?;
    geom.add_circle(circle_id, center, radius_cm)
        .map_err(sketch_err)?;
    if let Some(param_id) = bound_param {
        let dim_id = doc.base_mut().reservations_mut().allocate()?;
        geom.add_radius_constraint(dim_id, circle_id, param_id)
            .map_err(sketch_err)?;
    }
    Ok(entity_reply(circle_id, "circle", vec![center.0]))
}

fn add_three_point_circle(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
) -> Result<AddSketchEntityResult, DomainError> {
    if pts.len() < 3 {
        return Err(sketch_err("threePoint circle requires 3 points"));
    }
    let (center_pt, radius) = circumcircle_cm(pts[0], pts[1], pts[2])?;
    insert_circle(doc, geom, center_pt, radius, None)
}

fn add_arc_entity(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pts = extract_points(args);
    if pts.len() < 3 {
        return Err(sketch_err("arc requires 3 points"));
    }
    let (center_pt, start_pt, end_pt, ccw) = if args.variant == "threePoint" {
        let (c, _) = circumcircle_cm(pts[0], pts[1], pts[2])?;
        let (s, m, e) = (mm_to_cm(pts[0]), mm_to_cm(pts[1]), mm_to_cm(pts[2]));
        (c, s, e, arc_is_ccw(c, s, m, e))
    } else {
        (pts[0], pts[1], pts[2], true)
    };
    insert_arc_geometry(doc, geom, [center_pt, start_pt, end_pt], ccw)
}

fn insert_arc_geometry(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    pts: [[f64; 2]; 3],
    ccw: bool,
) -> Result<AddSketchEntityResult, DomainError> {
    let (pc, ps, pe) = (alloc_entity(doc)?, alloc_entity(doc)?, alloc_entity(doc)?);
    let arc_id = alloc_entity(doc)?;
    geom.add_point(pc, pts[0]).map_err(sketch_err)?;
    geom.add_point(ps, pts[1]).map_err(sketch_err)?;
    geom.add_point(pe, pts[2]).map_err(sketch_err)?;
    geom.add_arc(arc_id, pc, [ps, pe], ccw)
        .map_err(sketch_err)?;
    Ok(entity_reply(arc_id, "arc", vec![pc.0, ps.0, pe.0]))
}

fn entity_reply(id: SketchEntityId, kind: &str, pts: Vec<u64>) -> AddSketchEntityResult {
    AddSketchEntityResult {
        entity_id: id.0,
        kind: kind.into(),
        point_i_ds: Some(pts),
        ..AddSketchEntityResult::default()
    }
}

fn resolve_radius(doc: &PartDocument, raw: &str) -> Result<(f64, Option<u64>), DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok((1.0, None));
    }
    if let Some(pid) = doc.parameters().find(trimmed) {
        let val = doc
            .parameters()
            .get(pid)
            .and_then(|p| p.current_value())
            .map(|q| q.value)
            .ok_or_else(|| sketch_err(format!("parameter {trimmed:?} has no numeric value")))?;
        return Ok((val, Some(pid)));
    }
    let val = parse_length_cm(trimmed).ok_or_else(|| sketch_err("valid circle radius"))?;
    Ok((val, None))
}

fn parse_length_cm(raw: &str) -> Option<f64> {
    let mut parts = raw.split_whitespace();
    let num = parts
        .next()?
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())?;
    match parts.next().unwrap_or("cm").to_ascii_lowercase().as_str() {
        "mm" => Some(num * 0.1),
        "m" => Some(num * 100.0),
        "in" => Some(num * 2.54),
        _ => Some(num),
    }
}

fn mm_to_cm(pt: [f64; 2]) -> [f64; 2] {
    [pt[0] * 0.1, pt[1] * 0.1]
}

fn circumcircle_cm(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Result<([f64; 2], f64), DomainError> {
    let (a, b, c) = (mm_to_cm(a), mm_to_cm(b), mm_to_cm(c));
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-12 {
        return Err(sketch_err("three points must not be collinear"));
    }
    let (a2, b2, c2) = (
        a[0] * a[0] + a[1] * a[1],
        b[0] * b[0] + b[1] * b[1],
        c[0] * c[0] + c[1] * c[1],
    );
    let ux = (a2 * (b[1] - c[1]) + b2 * (c[1] - a[1]) + c2 * (a[1] - b[1])) / d;
    let uy = (a2 * (c[0] - b[0]) + b2 * (a[0] - c[0]) + c2 * (b[0] - a[0])) / d;
    let r = (ux - a[0]).hypot(uy - a[1]).max(1e-9);
    Ok(([ux, uy], r))
}

fn arc_is_ccw(c: [f64; 2], s: [f64; 2], m: [f64; 2], e: [f64; 2]) -> bool {
    let ang = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
    let tau = std::f64::consts::TAU;
    let norm = |a: f64| a.rem_euclid(tau);
    norm(ang(m) - ang(s)) < norm(ang(e) - ang(s))
}

fn extract_points(args: &AddSketchEntityArgs) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for entry in args.points.as_deref().unwrap_or_default() {
        let Some(coords) = entry else { continue };
        if coords.len() >= 2 {
            out.push([coords[0], coords[1]]);
        }
    }
    out
}

pub(super) fn resolve_sketch_id(
    doc: &PartDocument,
    raw: i64,
) -> Result<DocumentSketchId, DomainError> {
    let sketches = doc.sketches().sketches();
    if raw > 0
        && let Some(found) = sketches.iter().find(|s| s.id().0 == raw as u64)
    {
        return Ok(found.id());
    }
    sketches
        .last()
        .map(|s| s.id())
        .ok_or_else(|| sketch_err("an existing sketch"))
}

fn alloc_entity(doc: &mut PartDocument) -> Result<SketchEntityId, DomainError> {
    Ok(SketchEntityId(
        doc.base_mut().reservations_mut().allocate()?,
    ))
}

pub(super) fn active_part_id<F: DocumentFiles>(ws: &Workspace<F>) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("sketch: no active document".into()))?;
    if ws.document(id).and_then(OpenDocument::as_part).is_none() {
        return Err(Error("sketch: active document must be a Part".into()));
    }
    Ok(id)
}

pub(super) fn active_part<F: DocumentFiles>(ws: &Workspace<F>) -> Result<&PartDocument, Error> {
    ws.active_document()
        .and_then(OpenDocument::as_part)
        .map(|s| s.document())
        .ok_or_else(|| Error("sketch: active document must be a Part".into()))
}

pub(super) fn sketch_err(detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: "sketch".into(),
        expected: detail.to_string(),
    }
}
