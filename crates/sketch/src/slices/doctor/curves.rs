// SPDX-License-Identifier: GPL-2.0-only
//! The profile curves of a sketch with their ends, for the checks of Sketch Doctor.

use crate::{
    kernel::planar_curve::{
        PlanarCurveDefinition, PlanarGeometry,
        sketch::{SketchLineDomain, measure_sketch_curve, shape},
    },
    sketch::{OwnedSketchGeometry, Sketch2D, SketchEntityId, SketchReadIndex},
};

// tol:weld — authored ends against their analytic curve (cm).
const END_RESIDUAL: f64 = 1.0e-6;

/// An end of an open curve. An end without a point is on a derived curve, such as an offset.
#[derive(Clone, Copy, Debug)]
pub(super) struct CurveEnd {
    pub point: Option<SketchEntityId>,
    pub at: [f64; 2],
}

/// One curve that can bound a profile.
pub(super) struct ProfileCurve {
    pub id: SketchEntityId,
    pub shape: PlanarCurveDefinition,
    /// Empty for a closed curve.
    pub ends: Vec<CurveEnd>,
    /// Two corners of a box that contains the curve.
    pub limits: [[f64; 2]; 2],
}

/// The curves that can bound a profile, and the entities that have no valid curve.
pub(super) fn profile_curves(sketch: &Sketch2D) -> (Vec<ProfileCurve>, Vec<SketchEntityId>) {
    let index = sketch.read_index();
    let (mut curves, mut invalid) = (Vec::new(), Vec::new());
    for id in index.entity_ids().iter().copied() {
        if !bounds_profiles(&index, id) {
            continue;
        }
        match profile_curve(sketch, &index, id) {
            Some(curve) => curves.push(curve),
            None => invalid.push(id),
        }
    }
    (curves, invalid)
}

fn bounds_profiles(index: &SketchReadIndex<'_>, id: SketchEntityId) -> bool {
    let no_curve = matches!(
        index.entity(id),
        Err(_) | Ok(OwnedSketchGeometry::Point(_) | OwnedSketchGeometry::Text(_))
    );
    !no_curve && !index.is_construction(id).unwrap_or(false)
}

fn profile_curve(
    sketch: &Sketch2D,
    index: &SketchReadIndex<'_>,
    id: SketchEntityId,
) -> Option<ProfileCurve> {
    let resolved = shape::resolve(index, id, SketchLineDomain::Segment, END_RESIDUAL).ok()?;
    let ends = curve_ends(sketch, index, id)?;
    Some(ProfileCurve {
        id,
        limits: limits(&resolved.definition),
        shape: resolved.definition,
        ends,
    })
}

fn curve_ends(
    sketch: &Sketch2D,
    index: &SketchReadIndex<'_>,
    id: SketchEntityId,
) -> Option<Vec<CurveEnd>> {
    let geom = index.entity(id).ok()?;
    if matches!(geom, OwnedSketchGeometry::OffsetSpline(_)) {
        return derived_ends(sketch, id);
    }
    explicit_end_ids(geom)?
        .into_iter()
        .map(|point| {
            Some(CurveEnd {
                point: Some(point),
                at: index.point(point).ok()?.position,
            })
        })
        .collect()
}

fn explicit_end_ids(geom: OwnedSketchGeometry<'_>) -> Option<Vec<SketchEntityId>> {
    Some(match geom {
        OwnedSketchGeometry::Line(line) => line.endpoints.to_vec(),
        OwnedSketchGeometry::Arc(arc) => vec![arc.start, arc.end],
        OwnedSketchGeometry::Spline(s) if !s.closed() => {
            vec![*s.points().first()?, *s.points().last()?]
        }
        OwnedSketchGeometry::EquationCurve(c) => c.endpoints.map_or_else(Vec::new, |e| e.to_vec()),
        _ => Vec::new(),
    })
}

fn derived_ends(sketch: &Sketch2D, id: SketchEntityId) -> Option<Vec<CurveEnd>> {
    let ends = measure_sketch_curve(sketch, id).ok()?.endpoints;
    let ends = ends.into_iter().flatten();
    Some(ends.map(|at| CurveEnd { point: None, at }).collect())
}

/// A curve is in the box of its poles, of its two ends, or of its full circle or ellipse.
fn limits(curve: &PlanarCurveDefinition) -> [[f64; 2]; 2] {
    let around = |center: [f64; 2], reach: f64| {
        let reach = reach + curve.left_offset.abs();
        [center.map(|at| at - reach), center.map(|at| at + reach)]
    };
    match &curve.geometry {
        PlanarGeometry::Line { origin, direction } => {
            let length = direction[0].hypot(direction[1]);
            let [first, last] = curve.bounds.unwrap_or([0.0, length]);
            let at = |along: f64| {
                std::array::from_fn(|axis| origin[axis] + direction[axis] * along / length)
            };
            box_of(&[at(first), at(last)], curve.left_offset.abs())
        }
        PlanarGeometry::Circle { frame, radius } => around(frame.center, *radius),
        PlanarGeometry::Ellipse { frame, radii } => around(frame.center, radii[0].max(radii[1])),
        PlanarGeometry::Spline(spline) => box_of(&spline.poles, curve.left_offset.abs()),
    }
}

fn box_of(points: &[[f64; 2]], margin: f64) -> [[f64; 2]; 2] {
    let mut limits = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    for point in points {
        for axis in 0..2 {
            limits[0][axis] = limits[0][axis].min(point[axis] - margin);
            limits[1][axis] = limits[1][axis].max(point[axis] + margin);
        }
    }
    limits
}
