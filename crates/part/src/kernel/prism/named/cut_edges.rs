// SPDX-License-Identifier: GPL-2.0-only
//! Exact plane-solid sectioning for 2D Sketch Project Cut Edges.
use super::NamedSolid;
use crate::kernel::body_queries::{collect_unique_shapes, sample_edge_polyline};
use crate::{history::DocumentEditHistory, identity::DocumentGuid, sketch::SketchPlane};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISection;
use martensite_tkbrep::{brep_adaptor::BRepAdaptorCurve, topods};
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::ShapeEnum};
use martensite_tkmath::{
    geom_abs::CurveType,
    gp::{Direction3, Plane3, Point3},
};

/// Planar section curve produced by intersecting a solid body with a sketch plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CutEdgeCurve2D {
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
    Circle {
        center: [f64; 2],
        radius: f64,
    },
    Arc {
        center: [f64; 2],
        start: [f64; 2],
        end: [f64; 2],
        counter_clockwise: bool,
    },
}

const MIN_SEGMENT_LEN: f64 = 1e-6;
const DEDUP_TOL: f64 = 1e-5;

impl NamedSolid {
    /// Intersect this named solid with `plane` and return exact 2D cut-edge curves on `plane`.
    pub fn section_curves_on_plane(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        plane: SketchPlane,
    ) -> Result<Vec<CutEdgeCurve2D>, String> {
        let shape = self.native_shape(history, document)?;
        let plane3 = native_section_plane(plane)?;
        let section = BRepAlgoAPISection::from_shape_plane(shape, plane3, true)
            .map_err(|c| format!("project cut edges section: {c}"))?;
        let raw = section.shape().to_shape();
        let mut curves = Vec::new();
        for edge in collect_unique_shapes(&raw, ShapeEnum::Edge, ShapeEnum::Shape)? {
            extract_edge_curves(&edge, plane, plane.normal(), &mut curves)?;
        }
        Ok(dedup_and_sort(curves))
    }
}

fn native_section_plane(plane: SketchPlane) -> Result<Plane3, String> {
    let origin = plane.recipe().origin;
    let normal = plane.normal();
    let dir = Direction3::new(normal[0], normal[1], normal[2])
        .map_err(|c| format!("project cut edges plane normal: {c}"))?;
    Plane3::new(Point3::new(origin[0], origin[1], origin[2]), dir)
        .map_err(|c| format!("project cut edges plane: {c}"))
}

fn extract_edge_curves(
    edge_shape: &martensite_tkbrep::topods::Shape,
    plane: SketchPlane,
    plane_normal: [f64; 3],
    out: &mut Vec<CutEdgeCurve2D>,
) -> Result<(), String> {
    let edge = topods::edge(edge_shape).map_err(|cause| cause.to_string())?;
    let adaptor = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let first = adaptor
        .first_parameter()
        .map_err(|cause| cause.to_string())?;
    let last = adaptor
        .last_parameter()
        .map_err(|cause| cause.to_string())?;
    if !first.is_finite()
        || !last.is_finite()
        || (last - first).abs() < crate::tolerances::DIRECTION_TOL
    {
        return Ok(());
    }
    match adaptor.get_type().map_err(|cause| cause.to_string())? {
        CurveType::Line => {
            let p0 = adaptor.value(first).map_err(|cause| cause.to_string())?;
            let p1 = adaptor.value(last).map_err(|cause| cause.to_string())?;
            let start = plane
                .to_sketch([p0.x(), p0.y(), p0.z()])
                .map_err(|cause| cause.to_string())?;
            let end = plane
                .to_sketch([p1.x(), p1.y(), p1.z()])
                .map_err(|cause| cause.to_string())?;
            if dist2(start, end) >= MIN_SEGMENT_LEN {
                out.push(CutEdgeCurve2D::Line { start, end });
            }
        }
        CurveType::Circle => {
            let circle = adaptor.circle().map_err(|cause| cause.to_string())?;
            let loc = circle.location();
            let center = plane
                .to_sketch([loc.x(), loc.y(), loc.z()])
                .map_err(|cause| cause.to_string())?;
            let radius = circle.radius();
            if radius < MIN_SEGMENT_LEN {
                return Ok(());
            }
            if (last - first).abs() >= std::f64::consts::TAU - 1e-4 {
                out.push(CutEdgeCurve2D::Circle { center, radius });
            } else {
                let p0 = adaptor.value(first).map_err(|cause| cause.to_string())?;
                let p1 = adaptor.value(last).map_err(|cause| cause.to_string())?;
                let start = plane
                    .to_sketch([p0.x(), p0.y(), p0.z()])
                    .map_err(|cause| cause.to_string())?;
                let end = plane
                    .to_sketch([p1.x(), p1.y(), p1.z()])
                    .map_err(|cause| cause.to_string())?;
                let ax = circle.axis().direction();
                let dot =
                    ax.x() * plane_normal[0] + ax.y() * plane_normal[1] + ax.z() * plane_normal[2];
                let counter_clockwise = (dot >= 0.0) == (last > first);
                out.push(CutEdgeCurve2D::Arc {
                    center,
                    start,
                    end,
                    counter_clockwise,
                });
            }
        }
        _ => {
            let pts = sample_edge_polyline(edge_shape, 1e-3)?;
            for pair in pts.windows(2) {
                let start = plane
                    .to_sketch(pair[0])
                    .map_err(|cause| cause.to_string())?;
                let end = plane
                    .to_sketch(pair[1])
                    .map_err(|cause| cause.to_string())?;
                if dist2(start, end) >= MIN_SEGMENT_LEN {
                    out.push(CutEdgeCurve2D::Line { start, end });
                }
            }
        }
    }
    Ok(())
}

fn dedup_and_sort(curves: Vec<CutEdgeCurve2D>) -> Vec<CutEdgeCurve2D> {
    let mut unique: Vec<CutEdgeCurve2D> = Vec::with_capacity(curves.len());
    for curve in curves {
        if !unique.iter().any(|existing| curves_close(*existing, curve)) {
            unique.push(curve);
        }
    }
    unique.sort_by_key(|c| curve_sort_key(*c));
    unique
}

fn curves_close(a: CutEdgeCurve2D, b: CutEdgeCurve2D) -> bool {
    match (a, b) {
        (
            CutEdgeCurve2D::Line { start: a0, end: a1 },
            CutEdgeCurve2D::Line { start: b0, end: b1 },
        ) => {
            (dist2(a0, b0) < DEDUP_TOL && dist2(a1, b1) < DEDUP_TOL)
                || (dist2(a0, b1) < DEDUP_TOL && dist2(a1, b0) < DEDUP_TOL)
        }
        (
            CutEdgeCurve2D::Circle {
                center: ca,
                radius: ra,
            },
            CutEdgeCurve2D::Circle {
                center: cb,
                radius: rb,
            },
        ) => dist2(ca, cb) < DEDUP_TOL && (ra - rb).abs() < DEDUP_TOL,
        (
            CutEdgeCurve2D::Arc {
                center: ca,
                start: sa,
                end: ea,
                counter_clockwise: ccwa,
            },
            CutEdgeCurve2D::Arc {
                center: cb,
                start: sb,
                end: eb,
                counter_clockwise: ccwb,
            },
        ) => {
            ccwa == ccwb
                && dist2(ca, cb) < DEDUP_TOL
                && dist2(sa, sb) < DEDUP_TOL
                && dist2(ea, eb) < DEDUP_TOL
        }
        _ => false,
    }
}

fn curve_sort_key(c: CutEdgeCurve2D) -> (u8, i64, i64, i64, i64) {
    let q = |v: f64| (v * 1e4).round() as i64;
    match c {
        CutEdgeCurve2D::Line { start, end } => {
            let (p0, p1) = if (q(start[0]), q(start[1])) <= (q(end[0]), q(end[1])) {
                (start, end)
            } else {
                (end, start)
            };
            (0, q(p0[0]), q(p0[1]), q(p1[0]), q(p1[1]))
        }
        CutEdgeCurve2D::Circle { center, radius } => (1, q(center[0]), q(center[1]), q(radius), 0),
        CutEdgeCurve2D::Arc {
            center, start, end, ..
        } => (2, q(center[0]), q(center[1]), q(start[0]), q(end[0])),
    }
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
