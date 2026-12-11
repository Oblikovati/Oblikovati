// SPDX-License-Identifier: GPL-2.0-only
//! Sketch lifecycle, query, constraint/dimension maintenance, and profile/region property handlers.

use super::{
    decode_wire_arguments, encode_wire_reply, ok_reply,
    sketch::{active_part, active_part_id, resolve_sketch_id, sketch_err},
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Document, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, PlacedSketch, Sketch2D, SketchEntityId};

// tol:numerical — rank tolerance for sketch DOF structural analysis.
const SKETCH_RANK_TOL: f64 = 1.0e-9;

pub(super) const METHODS: &[&str] = &[
    METHOD_SKETCH_LIST,
    METHOD_SKETCH_GET,
    METHOD_SKETCH_DELETE,
    METHOD_SKETCH_EDIT,
    METHOD_SKETCH_EXIT_EDIT,
    METHOD_SKETCH_COPY_TO,
    METHOD_SKETCH_SET_PROPERTY,
    METHOD_SKETCH_DEPENDENTS,
    METHOD_SKETCH_SOLVE,
    METHOD_SKETCH_PROFILES,
    METHOD_SKETCH_REGION_PROPERTIES,
    METHOD_SKETCH_CONSTRAINTS,
    METHOD_SKETCH_DELETE_CONSTRAINT,
    METHOD_SKETCH_DELETE_DIMENSION,
    METHOD_SKETCH_MOVE_DIMENSION,
    METHOD_SKETCH_DRIVE_DIMENSION,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_LIST => sketch_list(ws),
        METHOD_SKETCH_GET => sketch_get(ws, request),
        METHOD_SKETCH_DELETE => sketch_delete(ws, request),
        METHOD_SKETCH_EDIT => sketch_set_edit(ws, request, true),
        METHOD_SKETCH_EXIT_EDIT => sketch_set_edit(ws, request, false),
        METHOD_SKETCH_COPY_TO => sketch_copy_to(ws, request),
        METHOD_SKETCH_SET_PROPERTY => sketch_set_property(ws, request),
        METHOD_SKETCH_DEPENDENTS => sketch_dependents(ws, request),
        METHOD_SKETCH_SOLVE => sketch_solve(ws, request),
        METHOD_SKETCH_PROFILES => super::sketch_text_and_spline::sketch_profiles(ws, request),
        METHOD_SKETCH_REGION_PROPERTIES => {
            super::sketch_text_and_spline::sketch_region_properties(ws, request)
        }
        METHOD_SKETCH_CONSTRAINTS => sketch_constraints(ws, request),
        METHOD_SKETCH_DELETE_CONSTRAINT => sketch_delete_constraint(ws, request),
        METHOD_SKETCH_DELETE_DIMENSION => sketch_delete_dimension(ws, request),
        METHOD_SKETCH_MOVE_DIMENSION => sketch_move_dimension(ws, request),
        METHOD_SKETCH_DRIVE_DIMENSION => sketch_drive_dimension(ws, request),
        _ => return None,
    })
}

fn sketch_list(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let doc = active_part(ws)?;
    let editing = ws.host_ext.sketch.editing;
    let rows: Vec<SketchInfo> = doc
        .sketches()
        .sketches()
        .iter()
        .enumerate()
        .map(|(idx, sk)| build_sketch_info(doc, idx as i64, sk, editing))
        .collect();
    encode_wire_reply(&ListSketchesResult {
        sketches: Some(rows),
    })
}

fn sketch_get(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_GET, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let sk = doc
        .sketches()
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&build_sketch_info(
        doc,
        args.sketch_index,
        sk,
        ws.host_ext.sketch.editing,
    ))
}

pub(super) fn build_sketch_info(
    doc: &PartDocument,
    index: i64,
    sk: &PlacedSketch,
    editing: Option<(u64, DocumentSketchId)>,
) -> SketchInfo {
    let dof = doc
        .analyze_sketch_constraints(sk.id(), SKETCH_RANK_TOL)
        .map(|s| s.dof)
        .unwrap_or(0);
    let geom = sk.geometry();
    let entity_count = (geom.points().len()
        + geom.lines().len()
        + geom.circles().len()
        + geom.arcs().len()
        + geom.ellipses().len()
        + geom.splines().len()) as i64;
    SketchInfo {
        index,
        name: sk.name().to_owned(),
        visible: sk.visible(),
        editing: editing == Some((doc.base().id().raw(), sk.id())),
        entity_count,
        dof,
        healthy: true,
        ..SketchInfo::default()
    }
}

fn sketch_delete(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_DELETE, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Delete Sketch", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        doc.delete_sketch(sk_id)
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn sketch_set_edit(ws: &mut WorkspaceState, request: &[u8], enter: bool) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_EDIT, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let doc_id = doc.base().id().raw();
    ws.host_ext.sketch.editing = enter.then_some((doc_id, sk_id));
    encode_wire_reply(&EditSketchResult {
        sketch_index: args.sketch_index,
        editing: enter,
    })
}

fn sketch_copy_to(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CopySketchArgs = decode_wire_arguments(METHOD_SKETCH_COPY_TO, request)?;
    let id = active_part_id(ws)?;
    let (copied, _) = ws
        .edit_part(id, "Copy Sketch Entities", |doc| {
            let src_id = resolve_sketch_id(doc, args.source_index)?;
            let dst_id = resolve_sketch_id(doc, args.target_index)?;
            let scale = doc.parameters().units().working_scale();
            let offset = args
                .position
                .as_deref()
                .filter(|p| p.len() >= 2)
                .map_or([0.0, 0.0], |p| [p[0] * scale, p[1] * scale]);
            let src_geom = doc
                .sketches()
                .get(src_id)
                .map_err(sketch_err)?
                .geometry()
                .clone();
            let mut dst_geom = doc
                .sketches()
                .get(dst_id)
                .map_err(sketch_err)?
                .geometry()
                .clone();
            let created = copy_lines_and_circles(
                doc,
                &src_geom,
                &mut dst_geom,
                args.entity_i_ds.as_deref(),
                offset,
            )?;
            doc.replace_sketch_geometry(dst_id, dst_geom)?;
            Ok(created)
        })
        .map_err(|e| Error(e.to_string()))?;
    let count = copied.len() as i64;
    encode_wire_reply(&CopySketchResult {
        created: Some(copied),
        count,
    })
}

fn copy_lines_and_circles(
    doc: &mut PartDocument,
    src: &Sketch2D,
    dst: &mut Sketch2D,
    filter: Option<&[u64]>,
    offset: [f64; 2],
) -> Result<Vec<u64>, DomainError> {
    let want = |eid: u64| filter.is_none_or(|ids| ids.is_empty() || ids.contains(&eid));
    let mut created = Vec::new();
    for line in src.lines() {
        if !want(line.id.0) {
            continue;
        }
        if let (Ok(a), Ok(b)) = (src.point(line.endpoints[0]), src.point(line.endpoints[1])) {
            let p0 = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
            let p1 = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
            let lid = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
            let _ = dst.add_point(p0, [a.position[0] + offset[0], a.position[1] + offset[1]]);
            let _ = dst.add_point(p1, [b.position[0] + offset[0], b.position[1] + offset[1]]);
            if dst.add_line(lid, [p0, p1]).is_ok() {
                created.push(lid.0);
            }
        }
    }
    for circle in src.circles() {
        if !want(circle.id.0) {
            continue;
        }
        if let Ok(c) = src.point(circle.center) {
            let pc = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
            let cid = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
            let _ = dst.add_point(pc, [c.position[0] + offset[0], c.position[1] + offset[1]]);
            if dst.add_circle(cid, pc, circle.radius).is_ok() {
                created.push(cid.0);
            }
        }
    }
    Ok(created)
}

fn sketch_set_property(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchPropertyArgs = decode_wire_arguments(METHOD_SKETCH_SET_PROPERTY, request)?;
    if args.property != "visible" {
        return Err(Error(format!(
            "sketch.setProperty {:?}: expected property \"visible\"",
            args.property
        )));
    }
    let visible = oblikovati_parameters::ParameterWireService::boolean_literal(&args.value)?;
    let id = active_part_id(ws)?;
    let editing = ws.host_ext.sketch.editing;
    let (info, _) = ws
        .edit_part(id, "Set Sketch Property", |doc| {
            let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
            doc.edit_sketches(|sketches, _, _| {
                sketches.set_visible(sk_id, visible).map_err(sketch_err)
            })?;
            let sk = doc.sketches().get(sk_id).map_err(sketch_err)?;
            Ok(build_sketch_info(doc, args.sketch_index, sk, editing))
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&info)
}

fn sketch_dependents(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_DEPENDENTS, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let deps: Vec<SketchDependent> = doc
        .features()
        .features()
        .iter()
        .filter(|f| {
            f.reads()
                .keys()
                .contains(&oblikovati_foundation::FeatureReadKey::Sketch(sk_id.0))
        })
        .map(|f| SketchDependent {
            id: f.id().0,
            name: f.name().to_owned(),
            kind: f.definition().kind().to_owned(),
        })
        .collect();
    encode_wire_reply(&SketchDependentsResult {
        dependents: Some(deps),
    })
}

fn sketch_solve(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_SOLVE, request)?;
    let id = active_part_id(ws)?;
    let (status, _) = ws
        .edit_part(id, "Solve Sketch", |doc| {
            let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
            doc.solve_sketches()?;
            doc.analyze_sketch_constraints(sk_id, SKETCH_RANK_TOL)
                .map_err(sketch_err)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&SolveSketchResult {
        converged: true,
        dof: status.dof,
        ..SolveSketchResult::default()
    })
}

fn sketch_constraints(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_CONSTRAINTS, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let geom = doc
        .sketches()
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry();
    let rows: Vec<ConstraintInfo> = geom
        .geometric_constraints()
        .enumerate()
        .map(|(i, c)| ConstraintInfo {
            index: i as i64,
            kind: format!("{:?}", c.relation),
            deletable: true,
            ..ConstraintInfo::default()
        })
        .collect();
    encode_wire_reply(&ListConstraintsResult {
        constraints: Some(rows),
    })
}

fn sketch_delete_constraint(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeleteConstraintArgs =
        decode_wire_arguments(METHOD_SKETCH_DELETE_CONSTRAINT, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Delete Sketch Constraint", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        let mut geom = doc
            .sketches()
            .get(sk_id)
            .map_err(sketch_err)?
            .geometry()
            .clone();
        let idx = usize::try_from(args.constraint_index)
            .map_err(|_| sketch_err("negative constraint index"))?;
        let cid = geom
            .geometric_constraints()
            .nth(idx)
            .map(|c| c.id)
            .ok_or_else(|| sketch_err(format!("constraint index {} out of range", idx)))?;
        geom.remove_geometric_constraint(cid).map_err(sketch_err)?;
        doc.replace_sketch_geometry(sk_id, geom)
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn sketch_delete_dimension(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeleteSketchDimensionArgs =
        decode_wire_arguments(METHOD_SKETCH_DELETE_DIMENSION, request)?;
    let id = active_part_id(ws)?;
    let (dof, _) = ws
        .edit_part(id, "Delete Sketch Dimension", |doc| {
            let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
            let mut geom = doc
                .sketches()
                .get(sk_id)
                .map_err(sketch_err)?
                .geometry()
                .clone();
            let idx = usize::try_from(args.dimension_index)
                .map_err(|_| sketch_err("negative dimension index"))?;
            let cid = geom
                .dimensional_constraints()
                .nth(idx)
                .map(|(c, _)| c.id)
                .ok_or_else(|| sketch_err(format!("dimension index {} out of range", idx)))?;
            let _ = geom
                .remove_dimensional_constraint(cid)
                .map_err(sketch_err)?;
            doc.replace_sketch_geometry(sk_id, geom)?;
            Ok(doc
                .analyze_sketch_constraints(sk_id, SKETCH_RANK_TOL)
                .map_err(sketch_err)?
                .dof)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&DeleteSketchDimensionResult { dof })
}

fn sketch_move_dimension(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: MoveSketchDimensionArgs =
        decode_wire_arguments(METHOD_SKETCH_MOVE_DIMENSION, request)?;
    let id = active_part_id(ws)?;
    let pts = args.text_point.unwrap_or_default();
    if pts.len() < 2 {
        return Err(Error(
            "sketch.moveDimension: expected [x, y] textPoint".into(),
        ));
    }
    ws.edit_part(id, "Move Sketch Dimension", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        let scale = doc.parameters().units().working_scale();
        let pos = [pts[0] * scale, pts[1] * scale];
        let mut geom = doc
            .sketches()
            .get(sk_id)
            .map_err(sketch_err)?
            .geometry()
            .clone();
        let idx = usize::try_from(args.dimension_index)
            .map_err(|_| sketch_err("negative dimension index"))?;
        let cid = geom
            .dimensional_constraints()
            .nth(idx)
            .map(|(c, _)| c.id)
            .ok_or_else(|| sketch_err(format!("dimension index {} out of range", idx)))?;
        geom.set_dimension_text_point(cid, pos)
            .map_err(sketch_err)?;
        doc.replace_sketch_geometry(sk_id, geom)
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn sketch_drive_dimension(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DriveDimensionArgs = decode_wire_arguments(METHOD_SKETCH_DRIVE_DIMENSION, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Drive Sketch Dimension", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        let mut geom = doc
            .sketches()
            .get(sk_id)
            .map_err(sketch_err)?
            .geometry()
            .clone();
        let idx = usize::try_from(args.dimension_index)
            .map_err(|_| sketch_err("negative dimension index"))?;
        let (cid, param_id) = geom
            .dimensional_constraints()
            .nth(idx)
            .map(|(c, p)| (c.id, p))
            .ok_or_else(|| sketch_err(format!("dimension index {} out of range", idx)))?;
        if args.set_driven {
            geom.set_dimension_reference(cid, args.driven)
                .map_err(sketch_err)?;
        }
        doc.replace_sketch_geometry(sk_id, geom)?;
        if !args.expression.trim().is_empty()
            && let Some(param_name) = doc.parameters().get(param_id).map(|p| p.name.clone())
        {
            doc.set_parameter_expression(&param_name, &args.expression)?;
        }
        Ok(())
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}
