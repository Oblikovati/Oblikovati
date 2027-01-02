// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::kernel::PrismProbeLoop;
use crate::sketch::{OwnedSketchGeometry, Sketch2D, SketchEntityId};
struct DirectedEndpoints {
    line: SketchEntityId,
    start: SketchEntityId,
    end: SketchEntityId,
    position: [f64; 2],
}
pub(super) fn selected_loop(
    geometry: &Sketch2D,
    curves: &[SketchDirectedCurve],
) -> Result<PrismProbeLoop, EvaluationFailure> {
    if let Some(circle) = try_selected_circle(geometry, curves)? {
        return Ok(circle);
    }
    let resolved = curves
        .iter()
        .map(|directed| resolve_endpoints(geometry, *directed))
        .collect::<Result<Vec<_>, _>>()?;
    require_shared_closed_boundary(&resolved)?;
    Ok(PrismProbeLoop::polygon(
        resolved.iter().map(|edge| edge.line.0).collect(),
        resolved.iter().map(|edge| edge.position).collect(),
    ))
}

fn try_selected_circle(
    geometry: &Sketch2D,
    curves: &[SketchDirectedCurve],
) -> Result<Option<PrismProbeLoop>, EvaluationFailure> {
    let [directed] = curves else { return Ok(None) };
    let entity = geometry
        .read_index()
        .entity(directed.curve)
        .map_err(|e| sketch_err(directed.curve, e))?;
    match entity {
        OwnedSketchGeometry::Circle(c) => {
            Ok(Some(circle_loop(geometry, c.id, c.center, c.radius)?))
        }
        _ => Ok(None),
    }
}

fn circle_loop(
    geometry: &Sketch2D,
    id: SketchEntityId,
    center_id: SketchEntityId,
    radius: f64,
) -> Result<PrismProbeLoop, EvaluationFailure> {
    require_boundary_curve(geometry, id)?;
    let center = geometry
        .point(center_id)
        .map_err(|e| sketch_err(center_id, e))?;
    Ok(PrismProbeLoop::circle(id.0, center.position, radius))
}

fn sketch_err(id: SketchEntityId, error: crate::sketch::SketchError) -> EvaluationFailure {
    Phase::Input.sketch(Entity::SketchEntity(id.0), error)
}
fn resolve_endpoints(
    geometry: &Sketch2D,
    directed: SketchDirectedCurve,
) -> Result<DirectedEndpoints, EvaluationFailure> {
    let (line_id, [a, b]) = require_boundary_line(geometry, directed.curve)?;
    let [start, end] = if directed.reversed { [b, a] } else { [a, b] };
    let position = geometry
        .point(start)
        .map_err(|error| Phase::Input.sketch(Entity::SketchEntity(start.0), error))?
        .position;
    Ok(DirectedEndpoints {
        line: line_id,
        start,
        end,
        position,
    })
}
fn require_shared_closed_boundary(edges: &[DirectedEndpoints]) -> Result<(), EvaluationFailure> {
    for (edge, next) in edges.iter().zip(edges.iter().cycle().skip(1)) {
        if edge.end != next.start {
            return Err(Phase::Input.refused(Kind::InvalidInput, Entity::Edges(vec![edge.line.0, next.line.0]), format!(
                "sketch prism lines {:?}->{:?}, endpoints {:?}->{:?}: expected shared authored endpoint identity in a closed directed boundary; distinct coincident points require kernel profile arrangement",
                edge.line, next.line, edge.end, next.start
            )));
        }
    }
    Ok(())
}

pub(super) fn require_boundary_line(
    geometry: &Sketch2D,
    id: SketchEntityId,
) -> Result<(SketchEntityId, [SketchEntityId; 2]), EvaluationFailure> {
    let line = geometry
        .line(id)
        .map_err(|error| Phase::Input.sketch(Entity::SketchEntity(id.0), error))?;
    require_boundary_curve(geometry, line.id)?;
    Ok((line.id, line.endpoints))
}
fn require_boundary_curve(
    geometry: &Sketch2D,
    id: SketchEntityId,
) -> Result<(), EvaluationFailure> {
    if geometry
        .is_construction(id)
        .map_err(|error| Phase::Input.sketch(Entity::SketchEntity(id.0), error))?
    {
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::SketchEntity(id.0),
            format!(
                "sketch prism line {:?}: expected a non-construction boundary curve",
                id
            ),
        ));
    }
    Ok(())
}
