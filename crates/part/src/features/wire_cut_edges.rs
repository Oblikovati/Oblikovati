// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `sketch.projectCutEdges` intersecting live Part bodies with a sketch plane.

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::wire_helpers::wire_err,
    kernel::CutEdgeCurve2D,
};
use oblikovati_api::wire::ProjectCutEdgesArgs;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId, SketchPlacement, SketchPlane};

/// Section all live evaluated Part bodies against the target sketch plane and insert cut-edge curves.
pub(crate) fn project_cut_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ProjectCutEdgesArgs =
        serde_json::from_str(json).map_err(|e| wire_err("projectCutEdges", e))?;
    let sketch_id = resolve_sketch_id(doc, args.sketch_index)?;
    let evaluated = eval.evaluate(doc)?;
    let plane = resolve_sketch_plane(doc, &evaluated, sketch_id)?;
    let (created, next_geom) = build_projected_geometry(doc, &evaluated, sketch_id, plane)?;
    doc.replace_sketch_geometry(sketch_id, next_geom)?;
    serde_json::to_string(&serde_json::json!({
        "healthy": true,
        "created": created,
    }))
    .map_err(|e| wire_err("projectCutEdges", e))
}

fn resolve_sketch_id(doc: &PartDocument, raw: i64) -> Result<DocumentSketchId, DomainError> {
    let sketches = doc.sketches().sketches();
    if raw > 0
        && let Some(found) = sketches.iter().find(|s| s.id().0 == raw as u64)
    {
        return Ok(found.id());
    }
    sketches
        .get(raw.max(0) as usize)
        .or_else(|| sketches.last())
        .map(|s| s.id())
        .ok_or_else(|| wire_err("projectCutEdges", "an existing sketch"))
}

fn resolve_sketch_plane(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    sketch_id: DocumentSketchId,
) -> Result<SketchPlane, DomainError> {
    let placed = doc
        .sketches()
        .get(sketch_id)
        .map_err(|e| wire_err("projectCutEdges", e))?;
    match placed.placement() {
        SketchPlacement::Fixed(plane) => Ok(plane),
        SketchPlacement::WorkPlane(fid) => evaluated.datum_plane(crate::feature::FeatureId(fid.0)),
        _ => Ok(SketchPlane::xy()),
    }
}

fn build_projected_geometry(
    doc: &mut PartDocument,
    evaluated: &EvaluatedPart,
    sketch_id: DocumentSketchId,
    plane: SketchPlane,
) -> Result<(Vec<u64>, Sketch2D), DomainError> {
    let _ = doc.sketches().get(sketch_id).map_err(cut_err)?;
    let mut geom = Sketch2D::default();
    let mut created = Vec::new();
    for (_, solid) in evaluated.evaluation().ordered_body_slots() {
        let curves = solid
            .section_curves_on_plane(evaluated.scope(), evaluated.document_guid(), plane)
            .map_err(cut_err)?;
        for curve in curves {
            created.push(insert_curve(doc, &mut geom, curve)?.0);
        }
    }
    Ok((created, geom))
}

fn cut_err(e: impl std::fmt::Display) -> DomainError {
    wire_err("projectCutEdges", e)
}

fn insert_curve(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    curve: CutEdgeCurve2D,
) -> Result<SketchEntityId, DomainError> {
    match curve {
        CutEdgeCurve2D::Line { start, end } => insert_line(doc, geom, start, end),
        CutEdgeCurve2D::Circle { center, radius } => insert_circle(doc, geom, center, radius),
        CutEdgeCurve2D::Arc {
            center,
            start,
            end,
            counter_clockwise,
        } => insert_arc(doc, geom, center, start, end, counter_clockwise),
    }
}

fn insert_line(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    start: [f64; 2],
    end: [f64; 2],
) -> Result<SketchEntityId, DomainError> {
    let p0 = SketchEntityId(doc.allocate_id()?);
    let p1 = SketchEntityId(doc.allocate_id()?);
    let lid = SketchEntityId(doc.allocate_id()?);
    geom.add_point(p0, start)
        .map_err(|e| wire_err("projectCutEdges", e))?;
    geom.add_point(p1, end)
        .map_err(|e| wire_err("projectCutEdges", e))?;
    geom.add_line(lid, [p0, p1])
        .map_err(|e| wire_err("projectCutEdges", e))?;
    Ok(lid)
}

fn insert_circle(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    center: [f64; 2],
    radius: f64,
) -> Result<SketchEntityId, DomainError> {
    let pc = SketchEntityId(doc.allocate_id()?);
    let cid = SketchEntityId(doc.allocate_id()?);
    geom.add_point(pc, center)
        .map_err(|e| wire_err("projectCutEdges", e))?;
    geom.add_circle(cid, pc, radius)
        .map_err(|e| wire_err("projectCutEdges", e))?;
    Ok(cid)
}

fn insert_arc(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
    ccw: bool,
) -> Result<SketchEntityId, DomainError> {
    let pc = SketchEntityId(doc.allocate_id()?);
    let ps = SketchEntityId(doc.allocate_id()?);
    let pe = SketchEntityId(doc.allocate_id()?);
    let aid = SketchEntityId(doc.allocate_id()?);
    geom.add_point(pc, center).map_err(cut_err)?;
    geom.add_point(ps, start).map_err(cut_err)?;
    geom.add_point(pe, end).map_err(cut_err)?;
    geom.add_arc(aid, pc, [ps, pe], ccw).map_err(cut_err)?;
    Ok(aid)
}
