// SPDX-License-Identifier: GPL-2.0-only
//! The exact image of a B-rep edge on a plane (#4397).

use super::prism::curve_parameters;
use crate::tolerances::CONFUSION_TOL;
use martensite_tkbrep::{brep_adaptor::BRepAdaptorCurve, topods, topods::Shape};
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
use martensite_tkmath::{geom_abs::CurveType, gp::Axis2};
use oblikovati_foundation::PlanarCurve;

/// A parallel projection of model points to the coordinates of a plane.
pub(crate) type PlaneMap<'a> = &'a dyn Fn([f64; 3]) -> Result<[f64; 2], String>;

/// Project `edge`. A line and a conic keep their type; another curve becomes points on the curve
/// with a chord error of `deflection`.
pub(crate) fn project_edge(
    edge: &Shape,
    map: PlaneMap<'_>,
    deflection: f64,
) -> Result<PlanarCurve, String> {
    let edge_ref = topods::edge(edge).map_err(|c| c.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge_ref).map_err(|c| c.to_string())?;
    let range = finite_range(&curve)?;
    if let Some((position, radii)) = conic_of(&curve)? {
        return project_conic(position, radii, range, map);
    }
    if curve.get_type().map_err(|c| c.to_string())? == CurveType::Line {
        let start = point_at(&curve, map, range[0])?;
        return Ok(PlanarCurve::Segment {
            start,
            end: point_at(&curve, map, range[1])?,
        });
    }
    project_sampled_curve(edge, &curve, range, map, deflection)
}

fn project_sampled_curve(
    edge: &Shape,
    curve: &BRepAdaptorCurve,
    range: [f64; 2],
    map: PlaneMap<'_>,
    deflection: f64,
) -> Result<PlanarCurve, String> {
    let pts: Vec<_> = curve_parameters(edge, range, deflection)?
        .into_iter()
        .map(|t| point_at(curve, map, t))
        .collect::<Result<_, _>>()?;
    Ok(PlanarCurve::from_points(pts, CONFUSION_TOL))
}

/// The position and the two radii of a circle or of an ellipse.
fn conic_of(curve: &BRepAdaptorCurve) -> Result<Option<(Axis2, [f64; 2])>, String> {
    Ok(match curve.get_type().map_err(|cause| cause.to_string())? {
        CurveType::Circle => {
            let circle = curve.circle().map_err(|cause| cause.to_string())?;
            Some((circle.position(), [circle.radius(); 2]))
        }
        CurveType::Ellipse => {
            let ellipse = curve.ellipse().map_err(|cause| cause.to_string())?;
            let radii = [ellipse.major_radius(), ellipse.minor_radius()];
            Some((ellipse.position(), radii))
        }
        _ => None,
    })
}

fn finite_range(curve: &BRepAdaptorCurve) -> Result<[f64; 2], String> {
    let range = [
        curve.first_parameter().map_err(|cause| cause.to_string())?,
        curve.last_parameter().map_err(|cause| cause.to_string())?,
    ];
    if range.iter().any(|value| !value.is_finite()) || range[0] > range[1] {
        return Err(format!(
            "projected curve range {range:?}: expected finite ordered bounds"
        ));
    }
    Ok(range)
}

fn point_at(curve: &BRepAdaptorCurve, map: PlaneMap<'_>, at: f64) -> Result<[f64; 2], String> {
    let point = curve.value(at).map_err(|cause| cause.to_string())?;
    map([point.x(), point.y(), point.z()])
}

/// A parallel projection is affine, thus it maps the axes of the conic to conjugate radii.
fn project_conic(
    frame: Axis2,
    radii: [f64; 2],
    range: [f64; 2],
    map: PlaneMap<'_>,
) -> Result<PlanarCurve, String> {
    let at = frame.location();
    let origin = [at.x(), at.y(), at.z()];
    let center = map(origin)?;
    let axes = [frame.x_direction(), frame.y_direction()];
    let mut image = [[0.0; 2]; 2];
    for ((image, axis), radius) in image.iter_mut().zip(axes).zip(radii) {
        let axis = [axis.x(), axis.y(), axis.z()];
        let tip = map(std::array::from_fn(|k| origin[k] + radius * axis[k]))?;
        *image = [tip[0] - center[0], tip[1] - center[1]];
    }
    let [u, v] = image;
    Ok(PlanarCurve::from_conic(center, u, v, range, CONFUSION_TOL))
}
