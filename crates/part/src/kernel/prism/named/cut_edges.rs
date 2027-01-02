// SPDX-License-Identifier: GPL-2.0-only
//! Exact plane-solid sectioning for 2D Sketch Project Cut Edges.
use super::NamedSolid;
use crate::{
    history::DocumentEditHistory,
    identity::DocumentGuid,
    kernel::{body_queries::sheet_sections::plane_section_edges, edge_projection::project_edge},
    sketch::SketchPlane,
    tolerances::OUTLINE_CHORD_CM,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};
use oblikovati_foundation::{PlanarArc, PlanarCurve};

type Place = [f64; 2];

/// Twice the distance in which two ends are one sketch point.
const MIN_CURVE_SIZE_CM: f64 = 2e-6; // tol:geometric
/// Two cut edges of neighbor faces are one curve when they agree in this distance. A section with
/// less height than this is straight.
const SAME_CURVE_CM: f64 = 1e-5; // tol:geometric

impl NamedSolid {
    /// Intersect this named solid with `plane`. Each cut edge is one curve in the coordinates of
    /// `plane`: a line and a conic keep their type, and another curve has points on the section.
    pub fn section_curves_on_plane(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        plane: SketchPlane,
    ) -> Result<Vec<PlanarCurve>, String> {
        let shape = self.native_shape(history, document)?;
        let edges = plane_section_edges(shape, native_section_plane(plane)?)
            .map_err(|cause| format!("project cut edges section: {cause}"))?;
        let curves = edges.iter().map(|edge| cut_edge(edge, plane));
        let mut curves = curves.collect::<Result<Vec<_>, _>>()?;
        curves.retain(|curve| !is_small(curve));
        Ok(unique_in_order(curves))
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

/// The section of a spline surface can be straight. It is then one line.
fn cut_edge(edge: &Shape, plane: SketchPlane) -> Result<PlanarCurve, String> {
    let map = |at: [f64; 3]| plane.to_sketch(at).map_err(|cause| cause.to_string());
    Ok(match project_edge(edge, &map, OUTLINE_CHORD_CM)? {
        PlanarCurve::Path(points) => PlanarCurve::from_points(points, SAME_CURVE_CM),
        exact => exact,
    })
}

fn is_small(curve: &PlanarCurve) -> bool {
    match curve {
        PlanarCurve::Segment { start, end } => distance(*start, *end) < MIN_CURVE_SIZE_CM,
        PlanarCurve::Arc(arc) => arc.radii[0] * arc.sweep.abs().min(1.0) < MIN_CURVE_SIZE_CM,
        PlanarCurve::Path(points) => points
            .iter()
            .all(|at| distance(*at, points[0]) < MIN_CURVE_SIZE_CM),
    }
}

/// The section has an edge two times where two faces touch.
fn unique_in_order(curves: Vec<PlanarCurve>) -> Vec<PlanarCurve> {
    let mut marked: Vec<(CurveMark, PlanarCurve)> = Vec::with_capacity(curves.len());
    for curve in curves {
        let mark = CurveMark::of(&curve);
        if !marked.iter().any(|(known, _)| known.agrees(&mark)) {
            marked.push((mark, curve));
        }
    }
    marked.sort_by_key(|(mark, _)| mark.order());
    marked.into_iter().map(|(_, curve)| curve).collect()
}

/// The places that tell one cut edge from another one.
struct CurveMark {
    kind: u8,
    ends: [Place; 2],
    /// A place on an open curve, or the center of a closed conic.
    middle: Place,
    /// The radii of a conic.
    radii: Place,
}

impl CurveMark {
    fn of(curve: &PlanarCurve) -> Self {
        match curve {
            PlanarCurve::Segment { start, end } => {
                let middle = [0, 1].map(|k| 0.5 * (start[k] + end[k]));
                Self::open(0, [*start, *end], middle)
            }
            PlanarCurve::Arc(arc) => Self::of_arc(*arc),
            PlanarCurve::Path(points) => {
                let ends = [points[0], points[points.len() - 1]];
                Self::open(3, ends, halfway(points))
            }
        }
    }

    fn of_arc(arc: PlanarArc) -> Self {
        let radii = arc.radii;
        if arc.is_closed() {
            let mark = Self::open(1, [arc.center; 2], arc.center);
            return Self { radii, ..mark };
        }
        let [start, middle, end] = [0.0, 0.5, 1.0].map(|t| arc.point_at(arc.start + t * arc.sweep));
        let mark = Self::open(2, [start, end], middle);
        Self { radii, ..mark }
    }

    fn open(kind: u8, ends: [Place; 2], middle: Place) -> Self {
        Self {
            kind,
            ends: in_order(ends),
            middle,
            radii: [0.0; 2],
        }
    }

    fn places(&self) -> [Place; 4] {
        [self.ends[0], self.ends[1], self.middle, self.radii]
    }

    fn agrees(&self, other: &Self) -> bool {
        let same = |[a, b]: [Place; 2]| distance(a, b) < SAME_CURVE_CM;
        let [start, end] = other.ends;
        let has_ends = same([self.ends[0], start]) && same([self.ends[1], end])
            || same([self.ends[0], end]) && same([self.ends[1], start]);
        self.kind == other.kind
            && has_ends
            && same([self.middle, other.middle])
            && same([self.radii, other.radii])
    }

    fn order(&self) -> (u8, [[i64; 2]; 4]) {
        (self.kind, self.places().map(rounded))
    }
}

/// The order of the curves does not change with the noise of the intersection.
fn rounded(place: Place) -> [i64; 2] {
    place.map(|value| (value * 1e4).round() as i64)
}

fn in_order([start, end]: [Place; 2]) -> [Place; 2] {
    match rounded(start) <= rounded(end) {
        true => [start, end],
        false => [end, start],
    }
}

/// The place at half the length of a path.
fn halfway(points: &[Place]) -> Place {
    let lengths = points.windows(2).map(|pair| distance(pair[0], pair[1]));
    let mut left = 0.5 * lengths.sum::<f64>();
    for pair in points.windows(2) {
        let step = distance(pair[0], pair[1]);
        if step > 0.0 && left <= step {
            return [0, 1].map(|k| pair[0][k] + (pair[1][k] - pair[0][k]) * left / step);
        }
        left -= step;
    }
    points[0]
}

fn distance(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
#[path = "cut_edges_tests.rs"]
mod tests;
