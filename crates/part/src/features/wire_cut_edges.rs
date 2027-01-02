// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler and associative synchronization for `sketch.projectCutEdges`.

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{FeatureId, part::feature_referenced_sketches},
    features::wire_helpers::{dto::evaluate_before_feature, wire_err},
};
use oblikovati_api::wire::{ProjectCutEdgesArgs, ProjectGeometryResult};
use oblikovati_foundation::{Document, DomainError, PlanarCurve};
use oblikovati_sketch::{DocumentSketchId, PlacedSketch, Sketch2D, SketchEntityId, SketchPlane};

type CutEdgeRecord = (FeatureId, u32, SketchEntityId, Vec<SketchEntityId>);
/// A curve of a section, and the feature that made the body.
type SectionCurve = (FeatureId, PlanarCurve);

/// Section all live evaluated Part bodies against the target sketch plane and append
/// associative `CutEdge` curves while preserving all existing authored sketch geometry.
pub(crate) fn project_cut_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ProjectCutEdgesArgs =
        serde_json::from_str(json).map_err(|e| wire_err("projectCutEdges", e))?;
    let sketch_id = resolve_sketch_id(doc, args.sketch_index)?;
    let evaluated = eval.evaluate(doc)?;
    let plane = evaluated.sketch_plane(doc, sketch_id).map_err(cut_err)?;
    let source = section_source(doc, eval, sketch_id, &evaluated)?;
    let curves = collect_section_curves(&source, plane)?;
    if curves.is_empty() {
        return Err(cut_err("the sketch plane cuts no solid or surface body"));
    }
    let created = Some(append_cut_edges(doc, sketch_id, &curves)?);
    encode_project_result(created)
}

fn encode_project_result(created: Option<Vec<u64>>) -> Result<String, DomainError> {
    serde_json::to_string(&ProjectGeometryResult {
        created,
        healthy: true,
    })
    .map_err(cut_err)
}

/// Synchronize associative `CutEdge` projections in place for sketches that explicitly own
/// `CutEdge` provenance records, preserving all authored entities and constraints.
pub(crate) fn sync_cut_edge_projections(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<bool, DomainError> {
    let targets = cut_edge_sketch_ids(doc);
    if targets.is_empty() {
        return Ok(false);
    }
    let evaluated = eval.evaluate(doc)?;
    let mut changed = false;
    for sketch_id in targets {
        if evaluated.sketch_plane(doc, sketch_id).is_ok() {
            let updated = follow_section(doc, eval, sketch_id, &evaluated);
            changed |= record_followed(doc, (sketch_id, "cut edges"), updated)?;
        }
    }
    Ok(changed)
}

fn follow_section(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    sketch: DocumentSketchId,
    evaluated: &EvaluatedPart,
) -> Result<bool, DomainError> {
    let plane = evaluated.sketch_plane(doc, sketch).map_err(cut_err)?;
    let source = section_source(doc, eval, sketch, evaluated)?;
    sync_single_sketch(doc, sketch, &collect_section_curves(&source, plane)?)
}

/// Keep the cause on a sketch whose linked geometry did not follow, and remove it when the
/// geometry follows again. Returns true when the part changed.
pub(super) fn record_followed(
    doc: &mut PartDocument,
    link: (DocumentSketchId, &'static str),
    followed: Result<bool, DomainError>,
) -> Result<bool, DomainError> {
    match followed {
        Ok(is_moved) => Ok(doc.set_sketch_source_failure(link, None)? || is_moved),
        Err(cause) => doc.set_sketch_source_failure(link, Some(cause)),
    }
}

/// The model that the plane of the sketch cuts: the state before the first feature that reads the
/// sketch. A later feature can put the profile of the sketch into an older body, and the section of
/// that body would then put the profile into the sketch again (#4405).
pub(super) fn section_source(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    sketch: DocumentSketchId,
    evaluated: &EvaluatedPart,
) -> Result<EvaluatedPart, DomainError> {
    let active = doc.features().effective_end();
    let mut features = doc.features().features().iter().take(active);
    let reader =
        features.find(|feature| feature_referenced_sketches(feature).any(|id| id == sketch));
    match reader {
        Some(reader) => evaluate_before_feature(doc, eval, reader.id(), "projectCutEdges"),
        None => Ok(evaluated.clone()),
    }
}

fn cut_edge_sketch_ids(doc: &PartDocument) -> Vec<DocumentSketchId> {
    doc.sketches()
        .sketches()
        .iter()
        .filter(|sk| sk.has_cut_edge_projections())
        .map(|sk| sk.id())
        .collect()
}

fn resolve_sketch_id(doc: &PartDocument, raw: i64) -> Result<DocumentSketchId, DomainError> {
    let sketch = doc.sketches().at_wire_index(raw);
    sketch.map(|item| item.id()).map_err(cut_err)
}

fn collect_section_curves(
    evaluated: &EvaluatedPart,
    plane: SketchPlane,
) -> Result<Vec<SectionCurve>, DomainError> {
    let mut out = Vec::new();
    for ((fid, _), solid) in evaluated.evaluation().ordered_body_slots() {
        let curves = solid
            .section_curves_on_plane(evaluated.scope(), evaluated.document_guid(), plane)
            .map_err(cut_err)?;
        out.extend(curves.into_iter().map(|curve| (fid, curve)));
    }
    Ok(out)
}

fn append_cut_edges(
    doc: &mut PartDocument,
    sketch_id: DocumentSketchId,
    curves: &[SectionCurve],
) -> Result<Vec<u64>, DomainError> {
    let placed = doc.sketches().get(sketch_id).map_err(cut_err)?.clone();
    let mut geom = placed.geometry().clone();
    let (added, created) = insert_missing_cut_edges(doc, &placed, &mut geom, curves)?;
    if !created.is_empty() {
        doc.replace_sketch_geometry(sketch_id, geom)?;
        doc.append_sketch_cut_edge_projections(sketch_id, added)?;
    }
    Ok(created)
}

fn insert_missing_cut_edges(
    doc: &mut PartDocument,
    placed: &PlacedSketch,
    geom: &mut Sketch2D,
    curves: &[SectionCurve],
) -> Result<(Vec<CutEdgeRecord>, Vec<u64>), DomainError> {
    let mut next_index = placed.next_cut_edge_index();
    let mut joints = points_of_cut_edges(placed, geom);
    let (mut added, mut created) = (Vec::new(), Vec::new());
    for (feature, curve) in curves {
        if has_matching_cut_edge(placed, geom, *feature, curve) {
            continue;
        }
        let (entity, points) = insert_curve(doc, geom, &mut joints, curve)?;
        added.push((*feature, next_index, entity, points));
        next_index += 1;
        created.push(entity.0);
    }
    Ok((added, created))
}

/// The points that a new cut edge can share. A point that the user made is not one of them.
fn points_of_cut_edges(placed: &PlacedSketch, geom: &Sketch2D) -> Vec<SketchEntityId> {
    let mut points = placed.cut_edge_owned_entities();
    points.retain(|id| geom.point(*id).is_ok());
    points
}

fn sync_single_sketch(
    doc: &mut PartDocument,
    sketch_id: DocumentSketchId,
    curves: &[SectionCurve],
) -> Result<bool, DomainError> {
    let placed = doc.sketches().get(sketch_id).map_err(cut_err)?.clone();
    if cut_edges_already_match(&placed, curves) {
        return Ok(false);
    }
    let mut geom = placed.geometry().clone();
    // The user can delete one projected curve, and its record stays until the next update.
    let mut old_ids = placed.cut_edge_owned_entities();
    old_ids.retain(|id| geom.entity_kind(*id).is_ok());
    geom.delete_entities(&old_ids).map_err(cut_err)?;
    let records = insert_all_cut_edges(doc, &mut geom, curves)?;
    doc.sync_sketch_cut_edges_in_place(sketch_id, geom, records)?;
    Ok(true)
}

fn insert_all_cut_edges(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    curves: &[SectionCurve],
) -> Result<Vec<CutEdgeRecord>, DomainError> {
    let mut joints = Vec::new();
    curves
        .iter()
        .enumerate()
        .map(|(idx, (feature, curve))| {
            let (entity, points) = insert_curve(doc, geom, &mut joints, curve)?;
            Ok((*feature, idx as u32, entity, points))
        })
        .collect()
}

fn cut_edges_already_match(placed: &PlacedSketch, curves: &[SectionCurve]) -> bool {
    placed.cut_edge_projection_count() == curves.len()
        && curves.iter().all(|(feature, curve)| {
            has_matching_cut_edge(placed, placed.geometry(), *feature, curve)
        })
}

fn has_matching_cut_edge(
    placed: &PlacedSketch,
    geom: &Sketch2D,
    feature: FeatureId,
    curve: &PlanarCurve,
) -> bool {
    placed
        .cut_edge_entities_for_feature(feature)
        .into_iter()
        .any(|entity| geom.has_planar_curve(entity, curve))
}

fn insert_curve(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    joints: &mut Vec<SketchEntityId>,
    curve: &PlanarCurve,
) -> Result<(SketchEntityId, Vec<SketchEntityId>), DomainError> {
    let ids = doc.base_mut().reservations_mut();
    let mut reserve = || ids.allocate().map(SketchEntityId);
    let added = geom.add_planar_curve(curve, joints, &mut reserve);
    added.map_err(cut_err)
}

fn cut_err(e: impl std::fmt::Display) -> DomainError {
    wire_err("projectCutEdges", e)
}

#[cfg(test)]
#[path = "wire_cut_edges_tests.rs"]
mod tests;
