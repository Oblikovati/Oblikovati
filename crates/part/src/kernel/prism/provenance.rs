// SPDX-License-Identifier: GPL-2.0-only
//! Retain kernel edge and vertex history with analytic representative points.
use super::*;
use martensite_tkbo::profile_extrusion::{
    HistoryRecord, HistoryRelation, HistoryRole, HistorySource, OperationResult, ResultEntity,
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    topods::{self, Shape},
};
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
use std::collections::BTreeSet;

/// The authored identity from which an edge or vertex was produced.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum PrismHistorySource {
    Curve(u64),
    Vertex(u64),
}
/// The construction role of a named edge or vertex.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum PrismSubentityRole {
    StartEdge,
    EndEdge,
    LateralEdge,
    StartVertex,
    EndVertex,
}
/// Whether the kernel generated or modified this entity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrismHistoryRelation {
    Generated,
    Modified,
}
/// A result's parent and representative point, independent of native handle order.
#[derive(Clone, Debug, PartialEq)]
pub struct PrismSubentityProvenance {
    pub role: PrismSubentityRole,
    pub source: PrismHistorySource,
    pub relation: PrismHistoryRelation,
    pub point: [f64; 3],
}
/// Complete lower-dimensional result lineage, in semantic order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrismSubentityHistory {
    pub edges: Vec<PrismSubentityProvenance>,
    pub vertices: Vec<PrismSubentityProvenance>,
}
pub(super) fn capture(
    result: &OperationResult,
) -> Result<PrismSubentityHistory, EvaluationFailure> {
    let edges = result
        .edges()
        .iter()
        .enumerate()
        .map(|(index, edge)| record(result, ResultEntity::Edge(index), &edge.clone().into()))
        .collect::<Result<Vec<_>, _>>()?;
    let vertices = result
        .vertices()
        .iter()
        .enumerate()
        .map(|(index, vertex)| record(result, ResultEntity::Vertex(index), &vertex.clone().into()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PrismSubentityHistory {
        edges: ordered(edges)?,
        vertices: ordered(vertices)?,
    })
}
pub(super) fn source_shapes(
    result: &OperationResult,
    history: &PrismSubentityHistory,
) -> Result<Vec<Shape>, EvaluationFailure> {
    history
        .edges
        .iter()
        .chain(&history.vertices)
        .map(|wanted| find_unique_source_shape(result, wanted))
        .collect()
}

fn find_unique_source_shape(
    result: &OperationResult,
    wanted: &PrismSubentityProvenance,
) -> Result<Shape, EvaluationFailure> {
    let matches: Vec<_> = result
        .history()
        .records
        .iter()
        .filter(|r| matches_provenance(r, wanted))
        .collect();
    let [rec] = matches.as_slice() else {
        let (r, s, n) = (wanted.role, wanted.source, matches.len());
        let msg = format!("extrusion {r:?} {s:?} has {n} matching source shapes: expected one");
        return Err(history_refused(msg));
    };
    result_entity_shape(result, rec.result)
}

fn matches_provenance(record: &HistoryRecord, wanted: &PrismSubentityProvenance) -> bool {
    semantic_role(record, record.result)
        .is_ok_and(|(source, role)| source == wanted.source && role == wanted.role)
}

fn result_entity_shape(
    result: &OperationResult,
    entity: ResultEntity,
) -> Result<Shape, EvaluationFailure> {
    let found = match entity {
        ResultEntity::Edge(i) => result.edges().get(i).cloned().map(Into::into),
        ResultEntity::Vertex(i) => result.vertices().get(i).cloned().map(Into::into),
        ResultEntity::Face(_) => None,
    };
    found.ok_or_else(|| {
        history_refused(format!(
            "extrusion {entity:?}: expected an indexed edge or vertex"
        ))
    })
}

fn history_refused(message: String) -> EvaluationFailure {
    Phase::History.refused(Kind::IncompleteHistory, Entity::Body, message)
}

fn record(
    result: &OperationResult,
    entity: ResultEntity,
    shape: &Shape,
) -> Result<PrismSubentityProvenance, EvaluationFailure> {
    let rec = single_history_record(result, entity)?;
    let (source, role) = semantic_role(rec, entity)?;
    let relation = history_relation(rec.relation);
    let point = provenance_point(entity, shape)?;
    Ok(PrismSubentityProvenance {
        role,
        source,
        relation,
        point,
    })
}

fn history_relation(relation: HistoryRelation) -> PrismHistoryRelation {
    match relation {
        HistoryRelation::Generated => PrismHistoryRelation::Generated,
        HistoryRelation::Modified => PrismHistoryRelation::Modified,
    }
}

fn provenance_point(entity: ResultEntity, shape: &Shape) -> Result<[f64; 3], EvaluationFailure> {
    match entity {
        ResultEntity::Edge(_) => edge_midpoint(shape),
        _ => representative(shape, &format!("{entity:?}")),
    }
}

fn single_history_record(
    result: &OperationResult,
    entity: ResultEntity,
) -> Result<&HistoryRecord, EvaluationFailure> {
    let records: Vec<_> = result
        .history()
        .records
        .iter()
        .filter(|r| r.result == entity)
        .collect();
    let [rec] = records.as_slice() else {
        return Err(history_refused(format!(
            "extrusion {entity:?} has {} parents: expected one",
            records.len()
        )));
    };
    Ok(rec)
}

fn semantic_role(
    record: &HistoryRecord,
    entity: ResultEntity,
) -> Result<(PrismHistorySource, PrismSubentityRole), EvaluationFailure> {
    let source = map_history_source(record.source, entity)?;
    let role = map_history_role(entity, record.role)?;
    if matches!(
        role,
        PrismSubentityRole::StartEdge | PrismSubentityRole::EndEdge
    ) && !matches!(source, PrismHistorySource::Curve(_))
    {
        return Err(history_refused(format!(
            "extrusion {entity:?} role {role:?}, source {source:?}: expected a curve parent"
        )));
    }
    Ok((source, role))
}

fn map_history_source(
    source: HistorySource,
    entity: ResultEntity,
) -> Result<PrismHistorySource, EvaluationFailure> {
    match source {
        HistorySource::Curve(id) => Ok(PrismHistorySource::Curve(id.0)),
        HistorySource::Vertex(id) => Ok(PrismHistorySource::Vertex(id.0)),
        _ => Err(history_refused(format!(
            "extrusion {entity:?} source {source:?}: expected a curve or vertex"
        ))),
    }
}

fn map_history_role(
    entity: ResultEntity,
    role: HistoryRole,
) -> Result<PrismSubentityRole, EvaluationFailure> {
    match (entity, role) {
        (ResultEntity::Edge(_), HistoryRole::StartEdge) => Ok(PrismSubentityRole::StartEdge),
        (ResultEntity::Edge(_), HistoryRole::EndEdge) => Ok(PrismSubentityRole::EndEdge),
        (ResultEntity::Edge(_), HistoryRole::LateralEdge) => Ok(PrismSubentityRole::LateralEdge),
        (ResultEntity::Vertex(_), HistoryRole::StartVertex) => Ok(PrismSubentityRole::StartVertex),
        (ResultEntity::Vertex(_), HistoryRole::EndVertex) => Ok(PrismSubentityRole::EndVertex),
        _ => Err(history_refused(format!(
            "extrusion {entity:?} role {role:?}: expected a matching edge or vertex role"
        ))),
    }
}
fn edge_midpoint(shape: &Shape) -> Result<[f64; 3], EvaluationFailure> {
    let point = measure_edge_midpoint(shape).map_err(|cause| {
        Phase::Measurement.native(Entity::Body, "extrusion edge midpoint".into(), cause)
    })?;
    check_finite_representative(point, "edge midpoint")
}

fn measure_edge_midpoint(shape: &Shape) -> Result<[f64; 3], martensite_tkernel::standard::Failure> {
    let edge = topods::edge(shape)?;
    let curve = BRepAdaptorCurve::with_edge(&edge)?;
    let mid = 0.5 * curve.first_parameter()? + 0.5 * curve.last_parameter()?;
    let point = curve.value(mid)?;
    Ok([point.x(), point.y(), point.z()])
}

pub(super) fn representative(shape: &Shape, entity: &str) -> Result<[f64; 3], EvaluationFailure> {
    if let Ok(v) = martensite_tkbrep::topods::vertex(shape) {
        let p = martensite_tkbrep::brep::BRepTool::pnt(&v)
            .map_err(|c| measurement_err(entity, "vertex", c))?;
        return check_finite_representative([p.x(), p.y(), p.z()], entity);
    }
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false)
        .map_err(|c| measurement_err(entity, "analytic bounds", c))?;
    let center = match bounds.center() {
        Some(c) => [c.x(), c.y(), c.z()],
        None => degenerate_vertex_point(shape, entity)?,
    };
    check_finite_representative(center, entity)
}

fn measurement_err(
    entity: &str,
    label: &str,
    cause: martensite_tkernel::standard::Failure,
) -> EvaluationFailure {
    Phase::Measurement.native(Entity::Body, format!("extrusion {entity:?} {label}"), cause)
}

fn check_finite_representative(
    point: [f64; 3],
    entity: &str,
) -> Result<[f64; 3], EvaluationFailure> {
    if point.iter().any(|value| !value.is_finite()) {
        return Err(Phase::Measurement.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!("extrusion {entity:?} center {point:?}: expected finite coordinates"),
        ));
    }
    Ok(point)
}
fn degenerate_vertex_point(shape: &Shape, entity: &str) -> Result<[f64; 3], EvaluationFailure> {
    use martensite_tkbrep::{brep::BRepTool, topexp, toptools::IndexedMapOfShape};
    use martensite_tkg3d::top_abs::ShapeEnum;
    let mut vertices = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Vertex, &mut vertices).map_err(|c| {
        Phase::Measurement.native(Entity::Body, format!("extrusion {entity:?} vertices"), c)
    })?;
    if vertices.extent() >= 1
        && let Ok(v) = vertices.find_key(1).and_then(|s| topods::vertex(s))
        && let Ok(pt) = BRepTool::pnt(&v)
    {
        return Ok([pt.x(), pt.y(), pt.z()]);
    }
    let msg = format!("extrusion {entity:?} bounds: expected a finite center");
    Err(Phase::Measurement.refused(Kind::InvalidResult, Entity::Body, msg))
}
fn ordered(
    mut records: Vec<PrismSubentityProvenance>,
) -> Result<Vec<PrismSubentityProvenance>, EvaluationFailure> {
    records.sort_by_key(|record| (record.role, record.source));
    let identities: BTreeSet<_> = records
        .iter()
        .map(|record| (record.role, record.source))
        .collect();
    if identities.len() != records.len() {
        return Err(Phase::History.refused(
            Kind::IncompleteHistory,
            Entity::Body,
            format!("extrusion subentity history {records:?}: expected unique source-role pairs"),
        ));
    }
    Ok(records)
}

#[cfg(test)]
#[path = "provenance_tests.rs"]
mod tests;
