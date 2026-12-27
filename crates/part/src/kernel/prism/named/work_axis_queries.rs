// SPDX-License-Identifier: GPL-2.0-only
//! Exact analytic edge and revolved-surface axis queries for Work Axis (#3918).
use super::*;
use crate::feature::work_axis::WorkAxisLine;
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods,
};
use martensite_tkg3d::adaptor3d::{Adaptor3dCurve, Adaptor3dSurface};
use martensite_tkmath::geom_abs::{CurveType, SurfaceType};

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
    use AnalyticEdgeAxisKind::{CircularOrElliptical, Straight};
    Ok(match curve.get_type().map_err(|c| c.to_string())? {
        CurveType::Line => {
            let l = curve.line().map_err(|c| c.to_string())?;
            Some((
                Straight,
                point_coords(l.location()),
                *l.direction().coordinates(),
            ))
        }
        CurveType::Circle => {
            let c = curve.circle().map_err(|e| e.to_string())?;
            Some((
                CircularOrElliptical,
                point_coords(c.location()),
                *c.axis().direction().coordinates(),
            ))
        }
        CurveType::Ellipse => {
            let e = curve.ellipse().map_err(|err| err.to_string())?;
            Some((
                CircularOrElliptical,
                point_coords(e.location()),
                *e.axis().direction().coordinates(),
            ))
        }
        _ => None,
    })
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
