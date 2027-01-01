// SPDX-License-Identifier: GPL-2.0-only
//! Exact analytic edge and revolved-surface axis queries for Work Axis (#3918).
use super::*;
use crate::kernel::body_queries::edge_length::{length_to, part_at_length};
use crate::{feature::work_axis::WorkAxisLine, tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods,
};
use martensite_tkg3d::adaptor3d::{Adaptor3dCurve, Adaptor3dSurface};
use martensite_tkmath::geom_abs::{CurveType, SurfaceType};

/// A spline is straight when this number of places at equal steps are on one line. It is more than
/// two times the largest degree of a span, thus one span that bends cannot hide.
const STRAIGHT_STEPS: i32 = 64;

/// Distinguishes straight edges from circular/elliptical edges when resolving an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalyticEdgeAxisKind {
    Straight,
    CircularOrElliptical,
}

/// Exact analytic axis extracted from a named solid edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalyticEdgeAxis {
    pub kind: AnalyticEdgeAxisKind,
    pub line: WorkAxisLine,
}

impl NamedSolid {
    /// Extract the analytic axis line of a straight, circular, or elliptical named edge.
    /// Example: `body.edge_axis(&history, document, key)?`.
    pub fn edge_axis(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Option<AnalyticEdgeAxis>, String> {
        let shape = self.native_edge(history, document, key)?;
        analytic_edge_axis(shape)
    }

    /// Extract the exact revolution axis of a cylindrical, conical, toroidal, or revolved face.
    /// Example: `body.revolved_face_axis(&history, document, key)?`.
    pub fn revolved_face_axis(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Option<WorkAxisLine>, String> {
        let shape = self.native_face(history, document, key)?;
        analytic_revolved_face_axis(shape)
    }
}

impl PartKernelEvaluator<'_> {
    /// The axis of a named edge, or a refusal that names what is necessary.
    pub(crate) fn resolve_edge_axis(
        &self,
        body: &NamedSolid,
        key: &[u8],
    ) -> Result<WorkAxisLine, String> {
        let axis = body.edge_axis(self.history, self.document, key)?;
        axis.map(|axis| axis.line).ok_or_else(|| {
            "work axis edge: expected a straight, circular, or elliptical edge".into()
        })
    }

    /// The middle of the length of a named edge.
    pub(crate) fn resolve_edge_midpoint(
        &self,
        body: &NamedSolid,
        key: &[u8],
    ) -> Result<[f64; 3], String> {
        edge_midpoint(body.native_edge(self.history, self.document, key)?)
    }

    /// The center of a named sphere or torus.
    pub(crate) fn resolve_face_center(
        &self,
        body: &NamedSolid,
        key: &[u8],
    ) -> Result<[f64; 3], String> {
        face_center(body.native_face(self.history, self.document, key)?)
    }

    /// The center axis of a named face, or a refusal that names what is necessary.
    pub(crate) fn resolve_revolved_face_axis(
        &self,
        body: &NamedSolid,
        key: &[u8],
    ) -> Result<WorkAxisLine, String> {
        let axis = body.revolved_face_axis(self.history, self.document, key)?;
        axis.ok_or_else(|| {
            "work axis face: expected a cylinder, cone, torus, or revolved face".into()
        })
    }
}

fn edge_midpoint(shape: &Shape) -> Result<[f64; 3], String> {
    let edge = topods::edge(shape).map_err(|c| c.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|c| c.to_string())?;
    let kind = curve.get_type().map_err(|c| c.to_string())?;
    // Only on these curves is the middle parameter the middle of the length.
    let part = match kind {
        CurveType::Line | CurveType::Circle => 0.5,
        _ => part_at_length(shape, 0.5 * length_to(shape, 1.0)?)?,
    };
    let first = curve.first_parameter().map_err(|c| c.to_string())?;
    let last = curve.last_parameter().map_err(|c| c.to_string())?;
    let middle = curve.value(first + part * (last - first));
    middle.map(point_coords).map_err(|c| c.to_string())
}

fn face_center(shape: &Shape) -> Result<[f64; 3], String> {
    let face = topods::face(shape).map_err(|c| c.to_string())?;
    let surface = BRepAdaptorSurface::with_face(&face, false).map_err(|c| c.to_string())?;
    let center = match surface.get_type().map_err(|c| c.to_string())? {
        SurfaceType::Sphere => surface.sphere().map_err(|c| c.to_string())?.location(),
        SurfaceType::Torus => surface.torus().map_err(|c| c.to_string())?.location(),
        other => {
            return Err(format!(
                "work point center of face {other:?}: expected a sphere or a torus"
            ));
        }
    };
    Ok(point_coords(center))
}

fn analytic_edge_axis(shape: &Shape) -> Result<Option<AnalyticEdgeAxis>, String> {
    let edge = topods::edge(shape).map_err(|c| c.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|c| c.to_string())?;
    let Some((kind, origin, dir)) = extract_curve_axis(&curve)? else {
        return Ok(None);
    };
    let line = WorkAxisLine::new(origin, dir).map_err(|c| c.to_string())?;
    Ok(Some(AnalyticEdgeAxis { kind, line }))
}

type CurveAxisSample = (AnalyticEdgeAxisKind, [f64; 3], [f64; 3]);

fn extract_curve_axis(curve: &BRepAdaptorCurve) -> Result<Option<CurveAxisSample>, String> {
    use AnalyticEdgeAxisKind::{CircularOrElliptical as Circ, Straight};
    Ok(match curve.get_type().map_err(|c| c.to_string())? {
        CurveType::Line => {
            let l = curve.line().map_err(|c| c.to_string())?;
            Some(axis_sample(Straight, l.location(), l.direction()))
        }
        CurveType::Circle => {
            let c = curve.circle().map_err(|e| e.to_string())?;
            Some(axis_sample(Circ, c.location(), c.axis().direction()))
        }
        CurveType::Ellipse => {
            let e = curve.ellipse().map_err(|err| err.to_string())?;
            Some(axis_sample(Circ, e.location(), e.axis().direction()))
        }
        CurveType::BezierCurve | CurveType::BSplineCurve => straight_spline(curve)?,
        _ => None,
    })
}

/// A curve that a surface tool makes is a spline, also when it is straight (#4405).
fn straight_spline(curve: &BRepAdaptorCurve) -> Result<Option<CurveAxisSample>, String> {
    let range = [curve.first_parameter(), curve.last_parameter()];
    let [first, last] = range.map(|end| end.map_err(|c| c.to_string()));
    let (first, last) = (first?, last?);
    let at = |step: i32| {
        let part = f64::from(step) / f64::from(STRAIGHT_STEPS);
        let place = curve.value(first + part * (last - first));
        place.map(point_coords).map_err(|c| c.to_string())
    };
    let places = (0..=STRAIGHT_STEPS)
        .map(at)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(line_through(&places).map(|(from, along)| (AnalyticEdgeAxisKind::Straight, from, along)))
}

/// The start and the direction of the line that contains all `places`.
fn line_through(places: &[[f64; 3]]) -> Option<([f64; 3], [f64; 3])> {
    let from = *places.first()?;
    let along = vec3::normalize(vec3::sub(*places.last()?, from), GEOMETRIC_COINCIDENCE_TOL)?;
    let is_on_line = |at: &[f64; 3]| {
        let to = vec3::sub(*at, from);
        vec3::dist(to, vec3::scale(along, vec3::dot(to, along))) <= GEOMETRIC_COINCIDENCE_TOL
    };
    places.iter().all(is_on_line).then_some((from, along))
}

fn axis_sample(
    kind: AnalyticEdgeAxisKind,
    loc: martensite_tkmath::gp::Point3,
    dir: martensite_tkmath::gp::Direction3,
) -> CurveAxisSample {
    (kind, point_coords(loc), *dir.coordinates())
}

fn analytic_revolved_face_axis(shape: &Shape) -> Result<Option<WorkAxisLine>, String> {
    let face = topods::face(shape).map_err(|cause| cause.to_string())?;
    let adaptor = BRepAdaptorSurface::with_face(&face, false).map_err(|cause| cause.to_string())?;
    let surface = adaptor.get_type().map_err(|cause| cause.to_string())?;
    let axis = match surface {
        SurfaceType::Cylinder => adaptor.cylinder().map_err(|e| e.to_string())?.axis(),
        SurfaceType::Cone => adaptor.cone().map_err(|e| e.to_string())?.axis(),
        SurfaceType::Torus => adaptor.torus().map_err(|e| e.to_string())?.axis(),
        SurfaceType::SurfaceOfRevolution => {
            adaptor.axe_of_revolution().map_err(|e| e.to_string())?
        }
        _ => return Ok(None),
    };
    let origin = point_coords(axis.location());
    let direction = *axis.direction().coordinates();
    WorkAxisLine::new(origin, direction)
        .map(Some)
        .map_err(|cause| cause.to_string())
}

fn point_coords(point: martensite_tkmath::gp::Point3) -> [f64; 3] {
    [point.x(), point.y(), point.z()]
}

#[cfg(test)]
#[path = "work_axis_queries_tests.rs"]
mod tests;
