// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch creation and entity authoring (including 3-point curves) wire handlers.

use super::{
    decode_wire_arguments, encode_wire_reply,
    sketch_queries::{constrain_add, sketch_constraint_status, sketch_dimensions, sketch_entities},
};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DatumFeatureId, Dimension, Document, DocumentId, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId, SketchPlane};

// tol:geometric — 2D sketch endpoint snap window (cm) when reusing an existing sketch point.
const SKETCH_POINT_SNAP_TOL_CM: f64 = 1.0e-6;
// tol:numerical — determinant threshold for detecting collinear 3-point circle/arc inputs.
const CIRCUMCIRCLE_COLLINEAR_TOL: f64 = 1.0e-12;
// tol:geometric — minimum positive circumcircle radius floor (cm).
const MIN_CIRCLE_RADIUS_CM: f64 = 1.0e-9;
// tol:numerical — sketch constraint solver DOF analysis tolerance (cm).
pub(super) const SKETCH_SOLVE_TOL_CM: f64 = 1.0e-9;

pub(super) const METHODS: &[&str] = &[
    METHOD_SKETCH_CREATE,
    METHOD_SKETCH_ADD_ENTITY,
    METHOD_SKETCH_ENTITIES,
    METHOD_SKETCH_DIMENSIONS,
    METHOD_SKETCH_CONSTRAINT_STATUS,
    METHOD_SKETCH_ADD_CONSTRAINT,
    METHOD_SKETCH_ADD_DIMENSION,
    METHOD_SKETCH_RECTANGLE,
    METHOD_SKETCH_TRANSFORM,
    METHOD_SKETCH_PLAN_MOVE,
    METHOD_SKETCH_COMMIT_MOVE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if let Some(res) = super::sketch_lifecycle::try_dispatch(ws, method, request) {
        return Some(res);
    }
    if let Some(res) = super::sketch_format_and_prefs::try_dispatch(ws, method, request) {
        return Some(res);
    }
    if let Some(res) = super::sketch_blocks_and_media::try_dispatch(ws, method, request) {
        return Some(res);
    }
    if let Some(res) = super::sketch_text_and_spline::try_dispatch(ws, method, request) {
        return Some(res);
    }
    Some(match method {
        METHOD_SKETCH_CREATE => sketch_create(ws, request),
        METHOD_SKETCH_ADD_ENTITY => sketch_add_entity(ws, request),
        METHOD_SKETCH_ENTITIES => sketch_entities(ws, request),
        METHOD_SKETCH_DIMENSIONS => sketch_dimensions(ws, request),
        METHOD_SKETCH_CONSTRAINT_STATUS => sketch_constraint_status(ws, request),
        METHOD_SKETCH_ADD_CONSTRAINT => constrain_add(ws, request),
        METHOD_SKETCH_ADD_DIMENSION => super::sketch_dimensions::sketch_add_dimension(ws, request),
        METHOD_SKETCH_RECTANGLE => super::sketch_dimensions::sketch_rectangle(ws, request),
        METHOD_SKETCH_TRANSFORM => super::sketch_drag::sketch_transform(ws, request),
        METHOD_SKETCH_PLAN_MOVE => super::sketch_drag::plan_sketch_move(ws, request),
        METHOD_SKETCH_COMMIT_MOVE => super::sketch_drag::commit_sketch_move(ws, request),
        _ => return None,
    })
}

fn sketch_create(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CreateSketchArgs = decode_wire_arguments(METHOD_SKETCH_CREATE, request)?;
    let id = active_part_id(ws)?;
    if let Some(reply) = super::sketch_placement::try_create_face_sketch(ws, id, &args)? {
        return encode_wire_reply(&reply);
    }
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
    let target = resolve_sketch_plane_target(doc, args)?;
    let (plane, work_plane_id) = match target {
        SketchPlaneTarget::Origin(p) => (p, None),
        SketchPlaneTarget::WorkPlane(wp) => (SketchPlane::xy(), Some(wp)),
    };
    let mut geom = Sketch2D::default();
    if work_plane_id.is_none() {
        add_grounded_origin(doc, &mut geom)?;
    }
    let sketch_id = doc.add_sketch(&name, plane, geom)?;
    if let Some(wp) = work_plane_id {
        doc.attach_sketch_to_work_plane(sketch_id, wp)?;
    }
    Ok(sketch_id)
}

fn add_grounded_origin(doc: &mut PartDocument, geom: &mut Sketch2D) -> Result<(), DomainError> {
    let origin = alloc_entity(doc)?;
    let cid = doc.base_mut().reservations_mut().allocate()?;
    geom.add_point(origin, [0.0, 0.0]).map_err(sketch_err)?;
    geom.add_ground_point(cid, origin).map_err(sketch_err)
}

enum SketchPlaneTarget {
    Origin(SketchPlane),
    WorkPlane(DatumFeatureId),
}

fn resolve_sketch_plane_target(
    doc: &PartDocument,
    args: &CreateSketchArgs,
) -> Result<SketchPlaneTarget, DomainError> {
    if let Some(wp) = args.work_plane_index.as_deref().copied().filter(|&v| v > 0) {
        return Ok(SketchPlaneTarget::WorkPlane(DatumFeatureId(wp as u64)));
    }
    let trimmed = args.plane.trim();
    if let Some(origin) = parse_origin_plane(trimmed) {
        return Ok(SketchPlaneTarget::Origin(origin));
    }
    resolve_custom_work_plane(doc, trimmed).map(SketchPlaneTarget::WorkPlane)
}

fn parse_origin_plane(trimmed: &str) -> Option<SketchPlane> {
    match trimmed.to_ascii_lowercase().as_str() {
        "" | "xy" | "xy plane" => Some(SketchPlane::xy()),
        "xz" | "xz plane" => Some(SketchPlane::xz()),
        "yz" | "yz plane" => Some(SketchPlane::yz()),
        _ => None,
    }
}

fn resolve_custom_work_plane(
    doc: &PartDocument,
    spec: &str,
) -> Result<DatumFeatureId, DomainError> {
    if let Some(raw_id) = spec.strip_prefix("plane/") {
        let id = raw_id.parse::<u64>().map_err(|_| {
            sketch_err(format!(
                "plane {spec:?}: expected positive numeric work-plane id after \"plane/\""
            ))
        })?;
        return find_work_plane_by_id(doc, DatumFeatureId(id), spec);
    }
    find_work_plane_by_name(doc, spec)
}

fn find_work_plane_by_name(doc: &PartDocument, spec: &str) -> Result<DatumFeatureId, DomainError> {
    doc.features()
        .features()
        .iter()
        .find(|f| f.definition().kind() == "work-plane" && f.name().eq_ignore_ascii_case(spec))
        .map(|f| f.id())
        .ok_or_else(|| {
            sketch_err(format!(
                "plane {spec:?}: expected XY, XZ, YZ, plane/<id>, or an existing work plane name"
            ))
        })
}

fn find_work_plane_by_id(
    doc: &PartDocument,
    target: DatumFeatureId,
    spec: &str,
) -> Result<DatumFeatureId, DomainError> {
    doc.features()
        .features()
        .iter()
        .find(|f| f.definition().kind() == "work-plane" && f.id() == target)
        .map(|f| f.id())
        .ok_or_else(|| {
            sketch_err(format!(
                "plane {spec:?}: expected an existing work plane with id {}",
                target.0
            ))
        })
}

pub(super) fn sketch_add_entity(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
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
    if let Some(reply) = super::sketch_shapes::try_add_advanced_shape(doc, geom, args) {
        return reply;
    }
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
    let pts = extract_points(doc, args)?;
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
    let pts = extract_points(doc, args)?;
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
        .find(|p| (p.position[0] - pos[0]).hypot(p.position[1] - pos[1]) < SKETCH_POINT_SNAP_TOL_CM)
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
    let pts = extract_points(doc, args)?;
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
    let pts = extract_points(doc, args)?;
    if pts.len() < 3 {
        return Err(sketch_err("arc requires 3 points"));
    }
    let (center_pt, start_pt, end_pt, ccw) = if args.variant == "threePoint" {
        let (c, _) = circumcircle_cm(pts[0], pts[1], pts[2])?;
        (c, pts[0], pts[2], arc_is_ccw(c, pts[0], pts[1], pts[2]))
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
    let qty = doc
        .parameters()
        .evaluate_expression(trimmed)
        .map_err(|_| sketch_err("valid circle radius"))?;
    let val = match qty.dimension {
        Dimension::Length => qty.value,
        Dimension::Unitless => {
            doc.parameters()
                .units()
                .from_preferred(qty.value, Dimension::Length)
                .value
        }
        _ => return Err(sketch_err("valid circle radius length")),
    };
    Ok((val, None))
}

fn circumcircle_cm(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Result<([f64; 2], f64), DomainError> {
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < CIRCUMCIRCLE_COLLINEAR_TOL {
        return Err(sketch_err("three points must not be collinear"));
    }
    let (a2, b2, c2) = (
        a[0] * a[0] + a[1] * a[1],
        b[0] * b[0] + b[1] * b[1],
        c[0] * c[0] + c[1] * c[1],
    );
    let ux = (a2 * (b[1] - c[1]) + b2 * (c[1] - a[1]) + c2 * (a[1] - b[1])) / d;
    let uy = (a2 * (c[0] - b[0]) + b2 * (a[0] - c[0]) + c2 * (b[0] - a[0])) / d;
    let r = (ux - a[0]).hypot(uy - a[1]).max(MIN_CIRCLE_RADIUS_CM);
    Ok(([ux, uy], r))
}

fn arc_is_ccw(c: [f64; 2], s: [f64; 2], m: [f64; 2], e: [f64; 2]) -> bool {
    let ang = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
    let tau = std::f64::consts::TAU;
    let norm = |a: f64| a.rem_euclid(tau);
    norm(ang(m) - ang(s)) < norm(ang(e) - ang(s))
}

pub(super) fn extract_points(
    doc: &PartDocument,
    args: &AddSketchEntityArgs,
) -> Result<Vec<[f64; 2]>, DomainError> {
    let units = doc.parameters().units();
    let mut out = Vec::new();
    for entry in args.points.as_deref().unwrap_or_default() {
        let Some(coords) = entry else { continue };
        if coords.len() < 2 {
            continue;
        }
        let x = units.from_preferred(coords[0], Dimension::Length).value;
        let y = units.from_preferred(coords[1], Dimension::Length).value;
        if !coords[0].is_finite() || !coords[1].is_finite() || !x.is_finite() || !y.is_finite() {
            return Err(sketch_err("finite sketch point coordinates"));
        }
        out.push([x, y]);
    }
    Ok(out)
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

pub(super) fn active_part_id(ws: &WorkspaceState) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("sketch: no active document".into()))?;
    if ws.document(id).and_then(OpenDocument::as_part).is_none() {
        return Err(Error("sketch: active document must be a Part".into()));
    }
    Ok(id)
}

pub(super) fn active_part(ws: &WorkspaceState) -> Result<&PartDocument, Error> {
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
