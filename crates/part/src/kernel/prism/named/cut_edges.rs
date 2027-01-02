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

/// Twice the distance in which two ends are one sketch point.
const MIN_SEGMENT_LEN: f64 = 2e-6;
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
    let Some((first, last)) = curve_parameter_span(&adaptor)? else {
        return Ok(());
    };
    match adaptor.get_type().map_err(|cause| cause.to_string())? {
        CurveType::Line => push_line_curve(&adaptor, (first, last), plane, out),
        CurveType::Circle => push_circle_curve(&adaptor, (first, last), (plane, plane_normal), out),
        _ => push_polyline_curves(edge_shape, plane, out),
    }
}

fn curve_parameter_span(adaptor: &BRepAdaptorCurve) -> Result<Option<(f64, f64)>, String> {
    let first = adaptor.first_parameter().map_err(|c| c.to_string())?;
    let last = adaptor.last_parameter().map_err(|c| c.to_string())?;
    let valid = first.is_finite()
        && last.is_finite()
        && (last - first).abs() >= crate::tolerances::DIRECTION_TOL;
    Ok(valid.then_some((first, last)))
}

fn curve_endpoint_2d(
    adaptor: &BRepAdaptorCurve,
    param: f64,
    plane: SketchPlane,
) -> Result<[f64; 2], String> {
    let pt = adaptor.value(param).map_err(|c| c.to_string())?;
    plane
        .to_sketch([pt.x(), pt.y(), pt.z()])
        .map_err(|c| c.to_string())
}

fn push_line_curve(
    adaptor: &BRepAdaptorCurve,
    (first, last): (f64, f64),
    plane: SketchPlane,
    out: &mut Vec<CutEdgeCurve2D>,
) -> Result<(), String> {
    let start = curve_endpoint_2d(adaptor, first, plane)?;
    let end = curve_endpoint_2d(adaptor, last, plane)?;
    if dist2(start, end) >= MIN_SEGMENT_LEN {
        out.push(CutEdgeCurve2D::Line { start, end });
    }
    Ok(())
}

fn push_circle_curve(
    adaptor: &BRepAdaptorCurve,
    span: (f64, f64),
    (plane, plane_normal): (SketchPlane, [f64; 3]),
    out: &mut Vec<CutEdgeCurve2D>,
) -> Result<(), String> {
    let circle = adaptor.circle().map_err(|c| c.to_string())?;
    if circle.radius() >= MIN_SEGMENT_LEN {
        out.push(circle_or_arc(adaptor, span, &circle, plane, plane_normal)?);
    }
    Ok(())
}

fn circle_or_arc(
    adaptor: &BRepAdaptorCurve,
    (first, last): (f64, f64),
    circle: &martensite_tkmath::gp::Circle3,
    plane: SketchPlane,
    plane_normal: [f64; 3],
) -> Result<CutEdgeCurve2D, String> {
    let center = plane
        .to_sketch(*circle.location().coordinates())
        .map_err(|c| c.to_string())?;
    if (last - first).abs() >= std::f64::consts::TAU - 1e-4 {
        return Ok(CutEdgeCurve2D::Circle {
            center,
            radius: circle.radius(),
        });
    }
    let ax = *circle.axis().direction().coordinates();
    build_arc_curve(adaptor, (first, last), plane, (ax, plane_normal), center)
}

fn build_arc_curve(
    adaptor: &BRepAdaptorCurve,
    (first, last): (f64, f64),
    plane: SketchPlane,
    (ax, plane_normal): ([f64; 3], [f64; 3]),
    center: [f64; 2],
) -> Result<CutEdgeCurve2D, String> {
    let dot = ax[0] * plane_normal[0] + ax[1] * plane_normal[1] + ax[2] * plane_normal[2];
    let start = curve_endpoint_2d(adaptor, first, plane)?;
    let end = curve_endpoint_2d(adaptor, last, plane)?;
    let counter_clockwise = (dot >= 0.0) == (last > first);
    Ok(CutEdgeCurve2D::Arc {
        center,
        start,
        end,
        counter_clockwise,
    })
}

fn push_polyline_curves(
    edge_shape: &martensite_tkbrep::topods::Shape,
    plane: SketchPlane,
    out: &mut Vec<CutEdgeCurve2D>,
) -> Result<(), String> {
    let points = sample_edge_polyline(edge_shape, 1e-3)?.into_iter();
    let points = points.map(|at| plane.to_sketch(at).map_err(|cause| cause.to_string()));
    let points: Vec<[f64; 2]> = points.collect::<Result<_, _>>()?;
    let corners = match straight_ends(&points) {
        Some(ends) => ends.to_vec(),
        None => points,
    };
    let pairs = corners.windows(2).map(|pair| (pair[0], pair[1]));
    let long = pairs.filter(|(start, end)| dist2(*start, *end) >= MIN_SEGMENT_LEN);
    out.extend(long.map(|(start, end)| CutEdgeCurve2D::Line { start, end }));
    Ok(())
}

/// The ends of a spline section that is straight. It is one line, and not a row of short lines.
fn straight_ends(points: &[[f64; 2]]) -> Option<[[f64; 2]; 2]> {
    let (&start, &end) = (points.first()?, points.last()?);
    let length = dist2(start, end);
    let [along, up] = [end[0] - start[0], end[1] - start[1]];
    let is_on_line = |at: &[f64; 2]| {
        let twice_area = along * (at[1] - start[1]) - up * (at[0] - start[0]);
        twice_area.abs() < DEDUP_TOL * length
    };
    (length >= MIN_SEGMENT_LEN && points.iter().all(is_on_line)).then_some([start, end])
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
    use CutEdgeCurve2D as C;
    match (a, b) {
        (C::Line { start: a0, end: a1 }, C::Line { start: b0, end: b1 }) => {
            lines_close((a0, a1), (b0, b1))
        }
        (
            C::Circle {
                center: ca,
                radius: ra,
            },
            C::Circle {
                center: cb,
                radius: rb,
            },
        ) => dist2(ca, cb) < DEDUP_TOL && (ra - rb).abs() < DEDUP_TOL,
        (a @ C::Arc { .. }, b @ C::Arc { .. }) => arcs_match(a, b),
        _ => false,
    }
}

fn arcs_match(a: CutEdgeCurve2D, b: CutEdgeCurve2D) -> bool {
    let (Some(a), Some(b)) = (as_arc(a), as_arc(b)) else {
        return false;
    };
    arcs_close(a, b)
}

type Arc2DParams = ([f64; 2], [f64; 2], [f64; 2], bool);

fn as_arc(c: CutEdgeCurve2D) -> Option<Arc2DParams> {
    match c {
        CutEdgeCurve2D::Arc {
            center,
            start,
            end,
            counter_clockwise,
        } => Some((center, start, end, counter_clockwise)),
        _ => None,
    }
}

fn lines_close((a0, a1): ([f64; 2], [f64; 2]), (b0, b1): ([f64; 2], [f64; 2])) -> bool {
    (dist2(a0, b0) < DEDUP_TOL && dist2(a1, b1) < DEDUP_TOL)
        || (dist2(a0, b1) < DEDUP_TOL && dist2(a1, b0) < DEDUP_TOL)
}

fn arcs_close(
    (ca, sa, ea, ccwa): ([f64; 2], [f64; 2], [f64; 2], bool),
    (cb, sb, eb, ccwb): ([f64; 2], [f64; 2], [f64; 2], bool),
) -> bool {
    ccwa == ccwb
        && dist2(ca, cb) < DEDUP_TOL
        && dist2(sa, sb) < DEDUP_TOL
        && dist2(ea, eb) < DEDUP_TOL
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
