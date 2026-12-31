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
    let (vertices, curves) = collect_profile_curves(sketch, &coincidence)?;
    let sources = vertices
        .keys()
        .map(|id| (id.0, coincidence.sources(SketchEntityId(id.0))))
        .collect();
    let profile = build_sketch_profile(plane, vertices.into_values().collect(), curves);
    Ok((profile, sources))
}

fn collect_profile_curves(
    sketch: &Sketch2D,
    coincidence: &incidence::CoincidentPoints,
) -> Result<(BTreeMap<ProfileVertexId, ProfileVertex>, Vec<ProfileCurve>), EvaluationFailure> {
    let index = sketch.read_index();
    let (mut vertices, mut curves) = (BTreeMap::new(), Vec::new());
    for &id in index.entity_ids() {
        let geometry = index.entity(id).map_err(|c| sketch_err(id, c))?;
        if is_non_curve_geometry(&geometry)
            || index.is_construction(id).map_err(|c| sketch_err(id, c))?
            || sketch.is_collapsed_slot_side(id)
        {
            continue;
        }
        curves.push(curve(sketch, geometry, coincidence, &mut vertices)?);
    }
    Ok((vertices, curves))
}

fn is_non_curve_geometry(geometry: &OwnedSketchGeometry<'_>) -> bool {
    matches!(
        geometry,
        OwnedSketchGeometry::Point(_) | OwnedSketchGeometry::Text(_)
    )
}

fn sketch_err(id: SketchEntityId, cause: crate::sketch::SketchError) -> EvaluationFailure {
    Phase::Input.sketch(Entity::SketchEntity(id.0), cause)
}

fn build_sketch_profile(
    plane: SketchPlane,
    vertices: Vec<ProfileVertex>,
    curves: Vec<ProfileCurve>,
) -> SketchProfile {
    let frame = plane.recipe();
    SketchProfile {
        plane: ProfilePlane {
            origin: frame.origin,
            x_direction: frame.x_axis,
            normal: plane.normal(),
        },
        vertices,
        curves,
    }
}

fn curve(
    sketch: &Sketch2D,
    geometry: OwnedSketchGeometry<'_>,
    coincidence: &incidence::CoincidentPoints,
    vertices: &mut BTreeMap<ProfileVertexId, ProfileVertex>,
) -> Result<ProfileCurve, EvaluationFailure> {
    match geometry {
        OwnedSketchGeometry::Line(l) => line_curve(sketch, l.id, coincidence, vertices),
        OwnedSketchGeometry::Circle(c) => circle_curve(sketch, c.id, c.center, c.radius),
        OwnedSketchGeometry::Ellipse(e) => {
            ellipse_curve(sketch, e.id(), e.center(), e.major_axis(), e.radii())
        }
        other => arc_or_spline_curve(sketch, other, coincidence, vertices),
    }
}

fn arc_or_spline_curve(
    sketch: &Sketch2D,
    geometry: OwnedSketchGeometry<'_>,
    coincidence: &incidence::CoincidentPoints,
    vertices: &mut BTreeMap<ProfileVertexId, ProfileVertex>,
) -> Result<ProfileCurve, EvaluationFailure> {
    match geometry {
        OwnedSketchGeometry::Arc(a) => arc_curve(
            sketch,
            (a.id, [a.start, a.end, a.center], a.counter_clockwise),
            coincidence,
            vertices,
        ),
        OwnedSketchGeometry::Spline(s) => {
            spline_curve(sketch, s.id(), s.points(), coincidence, vertices)
        }
        other => Err(unsupported_geometry(other)),
    }
}

fn unsupported_geometry(geometry: OwnedSketchGeometry<'_>) -> EvaluationFailure {
    let id = match geometry {
        OwnedSketchGeometry::OffsetSpline(spline) => spline.id(),
        OwnedSketchGeometry::EquationCurve(curve) => curve.id,
        OwnedSketchGeometry::Text(text) => text.id,
        OwnedSketchGeometry::Point(point) => point.id,
        _ => unreachable!("unsupported_geometry called on supported curve"),
    };
    unsupported(id)
}

fn line_curve(
    sketch: &Sketch2D,
    id: SketchEntityId,
    coincidence: &incidence::CoincidentPoints,
    vertices: &mut BTreeMap<ProfileVertexId, ProfileVertex>,
) -> Result<ProfileCurve, EvaluationFailure> {
    let directed = SketchDirectedCurve {
        curve: id,
        reversed: false,
    };
    certified::profile_line(sketch, directed, coincidence, vertices)
}

fn circle_curve(
    sketch: &Sketch2D,
    id: SketchEntityId,
    center: SketchEntityId,
    radius: f64,
) -> Result<ProfileCurve, EvaluationFailure> {
    Ok(ProfileCurve::Circle {
        id: ProfileCurveId(id.0),
        center: point(sketch, center)?,
        radius,
    })
}

fn ellipse_curve(
    sketch: &Sketch2D,
    id: SketchEntityId,
    center: SketchEntityId,
    major_axis: [f64; 2],
    radii: [f64; 2],
) -> Result<ProfileCurve, EvaluationFailure> {
    Ok(ProfileCurve::Ellipse {
        id: ProfileCurveId(id.0),
        center: point(sketch, center)?,
        major_axis: major_axis.map(|value| value * radii[0]),
        minor_radius: radii[1],
    })
}
fn arc_curve(
    sketch: &Sketch2D,
    (id, [start, end, center], counter_clockwise): (SketchEntityId, [SketchEntityId; 3], bool),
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
    let [first, last] = spline_endpoints(points, id)?;
    let data = resolve_open_spline(sketch, id)?;
    let start = certified::profile_vertex(coincidence, vertices, first)?;
    let end = certified::profile_vertex(coincidence, vertices, last)?;
    Ok(build_profile_spline(id, [start, end], data))
}

fn build_profile_spline(
    id: SketchEntityId,
    [start, end]: [ProfileVertexId; 2],
    (degree, poles, weights, knots): ResolvedSplineData,
) -> ProfileCurve {
    ProfileCurve::Spline {
        id: ProfileCurveId(id.0),
        start,
        end,
        degree,
        poles,
        weights,
        knots,
    }
}

fn spline_endpoints(
    points: &[SketchEntityId],
    id: SketchEntityId,
) -> Result<[SketchEntityId; 2], EvaluationFailure> {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return Err(unsupported(id));
    };
    Ok([first, last])
}

type ResolvedSplineData = (u32, Vec<[f64; 2]>, Option<Vec<f64>>, Vec<f64>);

fn resolve_open_spline(
    sketch: &Sketch2D,
    id: SketchEntityId,
) -> Result<ResolvedSplineData, EvaluationFailure> {
    let def = oblikovati_sketch::SketchKernelService::resolve_spline_definition(sketch, id)
        .map_err(|cause| {
            Phase::Input.refused(Kind::InvalidInput, Entity::SketchEntity(id.0), cause)
        })?
        .ok_or_else(|| unsupported(id))?;
    if def.periodic || def.degree < 1 {
        return Err(unsupported(id));
    }
    let degree = u32::try_from(def.degree).map_err(|_| unsupported(id))?;
    let knots = expand_spline_knots(id, &def.knots, &def.multiplicities, def.poles.len(), degree)?;
    Ok((degree, def.poles, def.weights, knots))
}

fn expand_spline_knots(
    id: SketchEntityId,
    unique_knots: &[f64],
    multiplicities: &[i32],
    pole_count: usize,
    degree: u32,
) -> Result<Vec<f64>, EvaluationFailure> {
    let mut knots = Vec::new();
    for (&knot, &mult) in unique_knots.iter().zip(multiplicities.iter()) {
        let count = usize::try_from(mult).map_err(|_| unsupported(id))?;
        knots.extend(std::iter::repeat_n(knot, count));
    }
    if knots.len() != pole_count + degree as usize + 1 {
        return Err(unsupported(id));
    }
    Ok(knots)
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
