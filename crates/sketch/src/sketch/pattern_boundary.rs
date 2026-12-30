// SPDX-License-Identifier: GPL-2.0-only
//! Boundary inclusion geometry for sketch patterns.
use super::{PatternPlace, Sketch2D, SketchEntityId, entity_geometry};

/// Rule deciding whether a pattern occurrence is included by a boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SketchPatternBoundaryMode {
    #[default]
    Geometry,
    Centroids,
    BasePoint,
}

/// Closed planar region acting as a sketch pattern boundary.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SketchPatternBoundaryRegion {
    /// Closed polygon loop in sketch 2D coordinates.
    Polygon(Vec<[f64; 2]>),
    /// Filled circular region in sketch 2D coordinates.
    Circle { center: [f64; 2], radius: f64 },
    /// Annular region between inner and outer concentric circles.
    Annulus {
        center: [f64; 2],
        outer_radius: f64,
        inner_radius: f64,
    },
}

/// Boundary region and inclusion mode saved on a sketch pattern.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPatternBoundary {
    pub region: SketchPatternBoundaryRegion,
    /// The regions after the first one. A copy can be in each of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub more_regions: Vec<SketchPatternBoundaryRegion>,
    pub mode: SketchPatternBoundaryMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_point: Option<[f64; 2]>,
}

impl SketchPatternBoundary {
    /// All regions, in the order in which the user selected them.
    pub(crate) fn regions(&self) -> impl Iterator<Item = &SketchPatternBoundaryRegion> {
        std::iter::once(&self.region).chain(&self.more_regions)
    }

    fn contains(&self, point: [f64; 2]) -> bool {
        self.regions().any(|region| region.contains_point(point))
    }

    /// Return whether the copy at `place` is included.
    pub(crate) fn includes_occurrence(
        &self,
        sketch: &Sketch2D,
        seed: &[SketchEntityId],
        place: PatternPlace,
    ) -> bool {
        let is_in = |point: [f64; 2]| self.contains(place.copy_of_point(point));
        match self.mode {
            SketchPatternBoundaryMode::BasePoint => self.base_point.is_some_and(is_in),
            SketchPatternBoundaryMode::Centroids => seed_centroid(sketch, seed).is_some_and(is_in),
            SketchPatternBoundaryMode::Geometry => {
                let samples = seed_boundary_samples(sketch, seed);
                !samples.is_empty() && samples.into_iter().all(is_in)
            }
        }
    }
}

impl Sketch2D {
    /// The points that define these entities. A point defines itself.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::Sketch2D;
    /// assert!(Sketch2D::default().defining_points_of([4]).is_empty());
    /// ```
    pub fn defining_points_of(&self, entities: impl IntoIterator<Item = u64>) -> Vec<u64> {
        let shapes = entity_geometry::catalogue(self);
        let entities = entities.into_iter().map(SketchEntityId);
        let chosen = entities.filter_map(|id| shapes.get(&id));
        let points = chosen.flat_map(|shape| shape.points());
        points.map(|point| point.0).collect()
    }
}

impl SketchPatternBoundaryRegion {
    /// Return whether `point` lies inside or on the boundary of this region.
    pub fn contains_point(&self, point: [f64; 2]) -> bool {
        const EPS: f64 = 1e-6;
        match self {
            Self::Circle { center, radius } => {
                (point[0] - center[0]).hypot(point[1] - center[1]) <= *radius + EPS
            }
            Self::Annulus {
                center,
                outer_radius,
                inner_radius,
            } => {
                let d = (point[0] - center[0]).hypot(point[1] - center[1]);
                d <= *outer_radius + EPS && d + EPS >= *inner_radius
            }
            Self::Polygon(vertices) => point_in_polygon(point, vertices, EPS),
        }
    }
}

fn point_in_polygon(point: [f64; 2], vertices: &[[f64; 2]], eps: f64) -> bool {
    let n = vertices.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (vertices[i], vertices[(i + 1) % n]);
        if point_on_segment(point, a, b, eps) {
            return true;
        }
        if ray_crosses_edge(point, a, b) {
            inside = !inside;
        }
    }
    inside
}

fn ray_crosses_edge(point: [f64; 2], a: [f64; 2], b: [f64; 2]) -> bool {
    (a[1] > point[1]) != (b[1] > point[1])
        && point[0] < a[0] + (point[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
}

fn point_on_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2], eps: f64) -> bool {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= eps * eps {
        return (p[0] - a[0]).hypot(p[1] - a[1]) <= eps;
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    let proj = [a[0] + t * dx, a[1] + t * dy];
    (p[0] - proj[0]).hypot(p[1] - proj[1]) <= eps
}

pub(crate) fn seed_centroid(sketch: &Sketch2D, seed: &[SketchEntityId]) -> Option<[f64; 2]> {
    let mut sum = [0.0, 0.0];
    let mut count = 0usize;
    for &id in seed {
        if let Some(c) = entity_centroid(sketch, id) {
            sum[0] += c[0];
            sum[1] += c[1];
            count += 1;
        }
    }
    (count > 0).then(|| [sum[0] / count as f64, sum[1] / count as f64])
}

fn entity_centroid(sketch: &Sketch2D, id: SketchEntityId) -> Option<[f64; 2]> {
    if let Ok(line) = sketch.line(id) {
        let a = sketch.point(line.endpoints[0]).ok()?.position;
        let b = sketch.point(line.endpoints[1]).ok()?.position;
        return Some([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    }
    if let Ok(circle) = sketch.circle(id) {
        return Some(sketch.point(circle.center).ok()?.position);
    }
    if let Ok(arc) = sketch.arc(id) {
        let s = sketch.point(arc.start).ok()?.position;
        let e = sketch.point(arc.end).ok()?.position;
        return Some([(s[0] + e[0]) * 0.5, (s[1] + e[1]) * 0.5]);
    }
    if let Ok(ellipse) = sketch.ellipse(id) {
        return Some(sketch.point(ellipse.center()).ok()?.position);
    }
    sketch.point(id).ok().map(|pt| pt.position)
}

fn seed_boundary_samples(sketch: &Sketch2D, seed: &[SketchEntityId]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for &id in seed {
        append_entity_samples(sketch, id, &mut out);
    }
    out
}

fn append_entity_samples(sketch: &Sketch2D, id: SketchEntityId, out: &mut Vec<[f64; 2]>) {
    if let Ok(line) = sketch.line(id) {
        append_line_samples(sketch, line.endpoints, out);
    } else if let Ok(circle) = sketch.circle(id) {
        append_circle_samples(sketch, circle.center, circle.radius, out);
    } else if let Ok(arc) = sketch.arc(id) {
        if let (Ok(s), Ok(e)) = (sketch.point(arc.start), sketch.point(arc.end)) {
            out.extend([s.position, e.position]);
        }
    } else if let Ok(ellipse) = sketch.ellipse(id) {
        append_ellipse_samples(sketch, ellipse, out);
    } else if let Ok(pt) = sketch.point(id) {
        out.push(pt.position);
    }
}

fn append_line_samples(sketch: &Sketch2D, ends: [SketchEntityId; 2], out: &mut Vec<[f64; 2]>) {
    let (Ok(a), Ok(b)) = (sketch.point(ends[0]), sketch.point(ends[1])) else {
        return;
    };
    for step in 0..=8 {
        let t = f64::from(step) / 8.0;
        out.push([
            a.position[0] + (b.position[0] - a.position[0]) * t,
            a.position[1] + (b.position[1] - a.position[1]) * t,
        ]);
    }
}

fn append_circle_samples(
    sketch: &Sketch2D,
    center_id: SketchEntityId,
    radius: f64,
    out: &mut Vec<[f64; 2]>,
) {
    let Ok(center) = sketch.point(center_id) else {
        return;
    };
    let c = center.position;
    for step in 0..16 {
        let a = std::f64::consts::TAU * f64::from(step) / 16.0;
        out.push([c[0] + radius * a.cos(), c[1] + radius * a.sin()]);
    }
}

fn append_ellipse_samples(
    sketch: &Sketch2D,
    ellipse: &super::SketchEllipse2D,
    out: &mut Vec<[f64; 2]>,
) {
    let Ok(center) = sketch.point(ellipse.center()) else {
        return;
    };
    let (c, [rx, ry], axis) = (center.position, ellipse.radii(), ellipse.major_axis());
    let perp = [-axis[1], axis[0]];
    for step in 0..16 {
        let (sin, cos) = (std::f64::consts::TAU * f64::from(step) / 16.0).sin_cos();
        out.push([
            c[0] + axis[0] * rx * cos + perp[0] * ry * sin,
            c[1] + axis[1] * rx * cos + perp[1] * ry * sin,
        ]);
    }
}

/// The place of `point` after a turn of `theta` radians about `center`.
pub(crate) fn rotate_point(point: [f64; 2], center: [f64; 2], theta: f64) -> [f64; 2] {
    let dx = point[0] - center[0];
    let dy = point[1] - center[1];
    let (sin, cos) = theta.sin_cos();
    [
        center[0] + dx * cos - dy * sin,
        center[1] + dx * sin + dy * cos,
    ]
}
