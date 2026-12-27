// SPDX-License-Identifier: GPL-2.0-only
//! Analytic source conversion in authored order; unsupported curves decline before construction.
use super::super::*;
use crate::sketch::{OwnedSketchGeometry, Sketch2D, SketchEntityId, SketchPlane};
use martensite_tkbo::profile_extrusion::{
    ArcSense, ProfileCurve, ProfileCurveId, ProfilePlane, ProfileVertex, ProfileVertexId,
    SketchProfile,
};
use std::collections::BTreeMap;

/// Convert a 2D sketch on `plane` into a `SketchProfile` and curve-to-entity provenance map.
pub fn profile(
    sketch: &Sketch2D,
    plane: SketchPlane,
) -> Result<(SketchProfile, BTreeMap<u64, Vec<u64>>), EvaluationFailure> {
    let coincidence = incidence::CoincidentPoints::new(sketch);
    let index = sketch.read_index();
    let mut vertices = BTreeMap::new();
    let mut curves = Vec::new();
    for &id in index.entity_ids() {
        let geometry = index
            .entity(id)
            .map_err(|cause| Phase::Input.sketch(Entity::SketchEntity(id.0), cause))?;
        if matches!(
            geometry,
            OwnedSketchGeometry::Point(_) | OwnedSketchGeometry::Text(_)
        ) || index
            .is_construction(id)
            .map_err(|cause| Phase::Input.sketch(Entity::SketchEntity(id.0), cause))?
        {
            continue;
        }
        curves.push(curve(sketch, geometry, &coincidence, &mut vertices)?);
    }
    let frame = plane.recipe();
    let sources = vertices
        .keys()
        .map(|id| (id.0, coincidence.sources(SketchEntityId(id.0))))
        .collect();
    Ok((
        SketchProfile {
            plane: ProfilePlane {
                origin: frame.origin,
                x_direction: frame.x_axis,
                normal: plane.normal(),
            },
            vertices: vertices.into_values().collect(),
            curves,
        },
        sources,
    ))
}
fn curve(
    sketch: &Sketch2D,
    geometry: OwnedSketchGeometry<'_>,
    coincidence: &incidence::CoincidentPoints,
    vertices: &mut BTreeMap<ProfileVertexId, ProfileVertex>,
) -> Result<ProfileCurve, EvaluationFailure> {
    match geometry {
        OwnedSketchGeometry::Line(line) => certified::profile_line(
            sketch,
            SketchDirectedCurve {
                curve: line.id,
                reversed: false,
            },
            coincidence,
            vertices,
        ),
        OwnedSketchGeometry::Circle(circle) => Ok(ProfileCurve::Circle {
            id: ProfileCurveId(circle.id.0),
            center: point(sketch, circle.center)?,
            radius: circle.radius,
        }),
        OwnedSketchGeometry::Arc(arc) => arc_curve(
            sketch,
            arc.id,
            [arc.start, arc.end, arc.center],
            arc.counter_clockwise,
            coincidence,
            vertices,
        ),
        OwnedSketchGeometry::Ellipse(ellipse) => {
            let major = ellipse.radii()[0];
            Ok(ProfileCurve::Ellipse {
                id: ProfileCurveId(ellipse.id().0),
                center: point(sketch, ellipse.center())?,
                major_axis: ellipse.major_axis().map(|value| value * major),
                minor_radius: ellipse.radii()[1],
            })
        }
        OwnedSketchGeometry::Spline(spline) => {
            spline_curve(sketch, spline.id(), spline.points(), coincidence, vertices)
        }
        OwnedSketchGeometry::OffsetSpline(spline) => Err(unsupported(spline.id())),
        OwnedSketchGeometry::EquationCurve(curve) => Err(unsupported(curve.id)),
        OwnedSketchGeometry::Text(text) => Err(unsupported(text.id)),
        OwnedSketchGeometry::Point(point) => Err(unsupported(point.id)),
    }
}
fn arc_curve(
    sketch: &Sketch2D,
    id: SketchEntityId,
    [start, end, center]: [SketchEntityId; 3],
    counter_clockwise: bool,
    coincidence: &incidence::CoincidentPoints,
    vertices: &mut BTreeMap<ProfileVertexId, ProfileVertex>,
) -> Result<ProfileCurve, EvaluationFailure> {
    Ok(ProfileCurve::Arc {
        id: ProfileCurveId(id.0),
        start: certified::profile_vertex(coincidence, vertices, start)?,
        end: certified::profile_vertex(coincidence, vertices, end)?,
        center: point(sketch, center)?,
        sense: if counter_clockwise {
            ArcSense::CounterClockwise
        } else {
            ArcSense::Clockwise
        },
    })
}
fn spline_curve(
    sketch: &Sketch2D,
    id: SketchEntityId,
    points: &[SketchEntityId],
    coincidence: &incidence::CoincidentPoints,
    vertices: &mut BTreeMap<ProfileVertexId, ProfileVertex>,
) -> Result<ProfileCurve, EvaluationFailure> {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return Err(unsupported(id));
    };
    let Some(def) = oblikovati_sketch::SketchKernelService::resolve_spline_definition(sketch, id)
        .map_err(|cause| {
        Phase::Input.refused(Kind::InvalidInput, Entity::SketchEntity(id.0), cause)
    })?
    else {
        return Err(unsupported(id));
    };
    if def.periodic || def.degree < 1 {
        return Err(unsupported(id));
    }
    let degree = u32::try_from(def.degree).map_err(|_| unsupported(id))?;
    let mut knots = Vec::new();
    for (&knot, &mult) in def.knots.iter().zip(def.multiplicities.iter()) {
        let count = usize::try_from(mult).map_err(|_| unsupported(id))?;
        knots.extend(std::iter::repeat_n(knot, count));
    }
    if knots.len() != def.poles.len() + degree as usize + 1 {
        return Err(unsupported(id));
    }
    let start = certified::profile_vertex(coincidence, vertices, first)?;
    let end = certified::profile_vertex(coincidence, vertices, last)?;
    Ok(ProfileCurve::Spline {
        id: ProfileCurveId(id.0),
        start,
        end,
        degree,
        poles: def.poles,
        weights: def.weights,
        knots,
    })
}
fn point(sketch: &Sketch2D, id: SketchEntityId) -> Result<[f64; 2], EvaluationFailure> {
    sketch
        .point(id)
        .map(|point| point.position)
        .map_err(|cause| Phase::Input.sketch(Entity::SketchEntity(id.0), cause))
}
fn unsupported(id: SketchEntityId) -> EvaluationFailure {
    Phase::Input.refused(Kind::Unsupported, Entity::SketchEntity(id.0), format!("sketch curve {id:?}: expected a line, circle, arc, or ellipse for certified region input"))
}

#[cfg(test)]
#[path = "region_input_tests.rs"]
mod tests;
