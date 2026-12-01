// SPDX-License-Identifier: GPL-2.0-only
//! Boundary inclusion geometry for circular sketch patterns.
use super::{Sketch2D, SketchEntityId};

/// Rule deciding whether a circular pattern occurrence is included by a boundary.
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

/// Boundary region and inclusion mode saved on a circular sketch pattern.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchPatternBoundary {
    pub region: SketchPatternBoundaryRegion,
    pub mode: SketchPatternBoundaryMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_point: Option<[f64; 2]>,
}

impl SketchPatternBoundary {
    /// Return whether an occurrence rotated by `theta` around `center` is included.
    pub fn includes_occurrence(
        &self,
        sketch: &Sketch2D,
        seed: &[SketchEntityId],
        center: [f64; 2],
        theta: f64,
    ) -> bool {
        match self.mode {
            SketchPatternBoundaryMode::BasePoint => {
                let Some(base) = self.base_point else {
                    return false;
                };
                self.region
                    .contains_point(rotate_point(base, center, theta))
            }
            SketchPatternBoundaryMode::Centroids => {
                let Some(centroid) = seed_centroid(sketch, seed) else {
                    return false;
                };
                self.region
                    .contains_point(rotate_point(centroid, center, theta))
            }
            SketchPatternBoundaryMode::Geometry => {
                let samples = seed_boundary_samples(sketch, seed);
                !samples.is_empty()
                    && samples
                        .into_iter()
                        .all(|pt| self.region.contains_point(rotate_point(pt, center, theta)))
            }
        }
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
        let a = vertices[i];
        let b = vertices[(i + 1) % n];
        if point_on_segment(point, a, b, eps) {
            return true;
        }
        let cond = (a[1] > point[1]) != (b[1] > point[1]);
        if cond {
            let x_int = a[0] + (point[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            if point[0] < x_int {
                inside = !inside;
            }
        }
    }
    inside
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

fn seed_centroid(sketch: &Sketch2D, seed: &[SketchEntityId]) -> Option<[f64; 2]> {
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
        if let Ok(line) = sketch.line(id) {
            if let (Ok(a), Ok(b)) = (
                sketch.point(line.endpoints[0]),
                sketch.point(line.endpoints[1]),
            ) {
                for step in 0..=8 {
                    let t = f64::from(step) / 8.0;
                    out.push([
                        a.position[0] + (b.position[0] - a.position[0]) * t,
                        a.position[1] + (b.position[1] - a.position[1]) * t,
                    ]);
                }
            }
        } else if let Ok(circle) = sketch.circle(id) {
            if let Ok(center) = sketch.point(circle.center) {
                let c = center.position;
                for step in 0..16 {
                    let a = std::f64::consts::TAU * f64::from(step) / 16.0;
                    out.push([
                        c[0] + circle.radius * a.cos(),
                        c[1] + circle.radius * a.sin(),
                    ]);
                }
            }
        } else if let Ok(arc) = sketch.arc(id) {
            if let (Ok(s), Ok(e)) = (sketch.point(arc.start), sketch.point(arc.end)) {
                out.push(s.position);
                out.push(e.position);
            }
        } else if let Ok(ellipse) = sketch.ellipse(id) {
            if let Ok(center) = sketch.point(ellipse.center()) {
                let c = center.position;
                let [rx, ry] = ellipse.radii();
                let axis = ellipse.major_axis();
                let perp = [-axis[1], axis[0]];
                for step in 0..16 {
                    let a = std::f64::consts::TAU * f64::from(step) / 16.0;
                    let (sin, cos) = a.sin_cos();
                    out.push([
                        c[0] + axis[0] * rx * cos + perp[0] * ry * sin,
                        c[1] + axis[1] * rx * cos + perp[1] * ry * sin,
                    ]);
                }
            }
        } else if let Ok(pt) = sketch.point(id) {
            out.push(pt.position);
        }
    }
    out
}

pub(super) fn rotate_point(point: [f64; 2], center: [f64; 2], theta: f64) -> [f64; 2] {
    let dx = point[0] - center[0];
    let dy = point[1] - center[1];
    let (sin, cos) = theta.sin_cos();
    [
        center[0] + dx * cos - dy * sin,
        center[1] + dx * sin + dy * cos,
    ]
}

pub(super) fn rotate_vector(vector: [f64; 2], theta: f64) -> [f64; 2] {
    let (sin, cos) = theta.sin_cos();
    [
        vector[0] * cos - vector[1] * sin,
        vector[0] * sin + vector[1] * cos,
    ]
}
