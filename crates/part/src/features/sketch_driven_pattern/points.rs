// SPDX-License-Identifier: GPL-2.0-only
//! The sketch points that a request names, by number or by position.
//!
//! The contract has positions in space. The feature keeps the sketch points at these positions,
//! so the pattern follows the sketch when a point moves.
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    features::{
        feature_args::optional_index_arg,
        wire_helpers::{sketch_at_index, wire_err},
    },
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) type SketchPoints = (DocumentSketchId, Vec<SketchEntityId>);

/// Read `points`, or `sketchIndex` with an optional `pointEntities`.
pub(super) fn pattern_points(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
) -> Result<SketchPoints, DomainError> {
    let sketch = optional_index_arg(v, "sketchIndex")?;
    let sketch = sketch
        .map(|index| sketch_at_index(doc, index))
        .transpose()?;
    let positions: Vec<[f64; 3]> = list(v, "points")?;
    let entities: Vec<u64> = list(v, "pointEntities")?;
    match (sketch, positions.is_empty(), entities.is_empty()) {
        (_, false, true) => at_positions(doc, part, sketch, &positions),
        (Some(sketch), true, _) => in_sketch(doc, sketch, &entities),
        _ => Err(wire_err(
            "patternSketchDriven points",
            "points, or a sketchIndex with an optional pointEntities",
        )),
    }
}

fn list<T: serde::de::DeserializeOwned>(v: &Value, key: &str) -> Result<Vec<T>, DomainError> {
    let raw = v.get(key).cloned().unwrap_or_default();
    let items: Result<Option<Vec<T>>, _> = serde_json::from_value(raw);
    let items = items.map_err(|cause| wire_err(format!("patternSketchDriven {key}"), cause))?;
    Ok(items.unwrap_or_default())
}

fn resolve_sketch_points(
    geometry: &Sketch2D,
    entities: &[u64],
) -> Result<Vec<SketchEntityId>, DomainError> {
    let ids = entities.iter().copied().map(SketchEntityId);
    if let Some(wrong) = ids.clone().find(|id| geometry.point(*id).is_err()) {
        let subject = format!("patternSketchDriven pointEntities item {}", wrong.0);
        return Err(wire_err(subject, "a point of the sketch"));
    }
    Ok(if entities.is_empty() {
        single_points(geometry)
    } else {
        ids.collect()
    })
}

fn in_sketch(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    entities: &[u64],
) -> Result<SketchPoints, DomainError> {
    let placed = doc
        .sketches()
        .get(sketch)
        .map_err(|cause| wire_err("patternSketchDriven sketchIndex", cause))?;
    let points = resolve_sketch_points(placed.geometry(), entities)?;
    if points.is_empty() {
        let subj = format!("patternSketchDriven sketch {}", sketch.0);
        return Err(wire_err(
            subj,
            "a sketch with at least one point that is not a part of a curve",
        ));
    }
    Ok((sketch, points))
}

/// The points that the user drew as points: no curve uses them.
fn single_points(sketch: &Sketch2D) -> Vec<SketchEntityId> {
    let index = sketch.read_index();
    let curves = sketch.entity_ids().iter().copied();
    let curves = curves.filter(|id| sketch.point(*id).is_err());
    let of_curve = |id| {
        index
            .entity(id)
            .map(|curve| curve.points())
            .unwrap_or_default()
    };
    let used: BTreeSet<SketchEntityId> = curves.flat_map(of_curve).collect();
    let points = sketch.entity_ids().iter().copied();
    points
        .filter(|id| sketch.point(*id).is_ok() && !used.contains(id))
        .collect()
}

/// Find the one sketch that has a point at each position.
fn at_positions(
    doc: &PartDocument,
    part: &EvaluatedPart,
    only: Option<DocumentSketchId>,
    positions: &[[f64; 3]],
) -> Result<SketchPoints, DomainError> {
    let mut found = matching_sketches(doc, part, only, positions);
    if found.len() == 1 {
        return Ok(found.remove(0));
    }
    let msg = format!(
        "points of exactly one sketch, got {} sketches; use sketchIndex",
        found.len()
    );
    Err(wire_err(
        format!("patternSketchDriven points {positions:?}"),
        msg,
    ))
}

fn matching_sketches(
    doc: &PartDocument,
    part: &EvaluatedPart,
    only: Option<DocumentSketchId>,
    positions: &[[f64; 3]],
) -> Vec<SketchPoints> {
    let snapshot = doc.to_eval_snapshot();
    let datums = part.evaluation().datum_evaluation();
    doc.sketches()
        .sketches()
        .iter()
        .filter(|p| only.is_none_or(|only| only == p.id()))
        .filter_map(|p| match_sketch_positions(p, &snapshot, &datums, positions))
        .collect()
}

fn match_sketch_positions(
    placed: &oblikovati_sketch::PlacedSketch,
    snapshot: &crate::history::DocumentSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    positions: &[[f64; 3]],
) -> Option<SketchPoints> {
    let id = placed.id();
    // A sketch that has no plane now has no positions in space.
    let plane = snapshot.resolve_sketch_plane_with_datums(id, datums).ok()?;
    let points: Option<Vec<_>> = positions
        .iter()
        .map(|at| point_at(placed.geometry(), plane, *at))
        .collect();
    Some((id, points?))
}

fn point_at(sketch: &Sketch2D, plane: SketchPlane, at: [f64; 3]) -> Option<SketchEntityId> {
    let is_there = |position: [f64; 2]| {
        let there = plane.to_model(position).ok();
        there.is_some_and(|there| {
            let gap = std::array::from_fn(|i| there[i] - at[i]);
            crate::vec3::norm(gap) <= GEOMETRIC_COINCIDENCE_TOL
        })
    };
    let mut points = sketch.points().iter();
    points
        .find(|point| is_there(point.position))
        .map(|point| point.id)
}
