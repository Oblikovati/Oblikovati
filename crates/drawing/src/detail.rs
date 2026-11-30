// SPDX-License-Identifier: GPL-2.0-only
//! Magnified projection and boundary clipping for drawing detail views.
use crate::shaded::ShadedDrawingTriangle;
use oblikovati_model::drawing::{DetailFenceShape, DrawingBaseViewDefinition, DrawingDetailSpec};
use oblikovati_persistence::package::SavedDrawingLine;

/// Build a shifted temporary view definition so the fenced point projects onto the detail center.
pub fn detail_projection_view(
    detail: &DrawingBaseViewDefinition,
    parent_scale: f64,
    spec: &DrawingDetailSpec,
) -> DrawingBaseViewDefinition {
    let ratio = if parent_scale > 0. && parent_scale.is_finite() {
        detail.scale / parent_scale
    } else {
        1.
    };
    let mut shifted = detail.clone();
    shifted.center_x_mm = detail.center_x_mm - spec.fence_center_mm[0] * ratio;
    shifted.center_y_mm = detail.center_y_mm - spec.fence_center_mm[1] * ratio;
    shifted
}

/// Compute the detail view's half-extents in sheet mm given the parent view's scale.
pub fn detail_extents_mm(
    detail: &DrawingBaseViewDefinition,
    parent_scale: f64,
    spec: &DrawingDetailSpec,
) -> [f64; 2] {
    let ratio = if parent_scale > 0. && parent_scale.is_finite() {
        detail.scale / parent_scale
    } else {
        1.
    };
    [
        (spec.fence_extents_mm[0] * ratio).max(0.5),
        (spec.fence_extents_mm[1] * ratio).max(0.5),
    ]
}

/// Clip projected polylines to the detail view's circular or rectangular cutout region.
pub fn clip_detail_lines(
    lines: Vec<SavedDrawingLine>,
    center: [f64; 2],
    extents: [f64; 2],
    shape: DetailFenceShape,
) -> Vec<SavedDrawingLine> {
    let mut out = Vec::new();
    for line in lines {
        for seg in line.points.windows(2) {
            let clipped = match shape {
                DetailFenceShape::Circular => {
                    clip_segment_circle(seg[0], seg[1], center, extents[0].max(extents[1]))
                }
                DetailFenceShape::Rectangular => clip_segment_rect(seg[0], seg[1], center, extents),
            };
            if let Some([a, b]) = clipped {
                out.push(SavedDrawingLine {
                    points: vec![a, b],
                    hidden: line.hidden,
                });
            }
        }
    }
    out
}

/// Retain shaded triangles whose centroid falls inside the detail cutout boundary.
pub fn clip_detail_shaded(
    triangles: Vec<ShadedDrawingTriangle>,
    center: [f64; 2],
    extents: [f64; 2],
    shape: DetailFenceShape,
) -> Vec<ShadedDrawingTriangle> {
    let radius = extents[0].max(extents[1]);
    triangles
        .into_iter()
        .filter(|tri| {
            let cx = (tri.points[0][0] + tri.points[1][0] + tri.points[2][0]) / 3.;
            let cy = (tri.points[0][1] + tri.points[1][1] + tri.points[2][1]) / 3.;
            match shape {
                DetailFenceShape::Circular => (cx - center[0]).hypot(cy - center[1]) <= radius,
                DetailFenceShape::Rectangular => {
                    (cx - center[0]).abs() <= extents[0] && (cy - center[1]).abs() <= extents[1]
                }
            }
        })
        .collect()
}

fn clip_segment_circle(
    a: [f64; 2],
    b: [f64; 2],
    center: [f64; 2],
    radius: f64,
) -> Option<[[f64; 2]; 2]> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let fx = a[0] - center[0];
    let fy = a[1] - center[1];
    let qa = dx * dx + dy * dy;
    let r2 = radius * radius;
    if qa <= 1e-12 {
        return (fx * fx + fy * fy <= r2).then_some([a, b]);
    }
    let qb = 2. * (fx * dx + fy * dy);
    let qc = fx * fx + fy * fy - r2;
    let disc = qb * qb - 4. * qa * qc;
    if disc < 0. {
        return None;
    }
    let root = disc.sqrt();
    let t0 = ((-qb - root) / (2. * qa)).max(0.);
    let t1 = ((-qb + root) / (2. * qa)).min(1.);
    if t0 > t1 {
        return None;
    }
    Some([
        [a[0] + dx * t0, a[1] + dy * t0],
        [a[0] + dx * t1, a[1] + dy * t1],
    ])
}

fn clip_segment_rect(
    a: [f64; 2],
    b: [f64; 2],
    center: [f64; 2],
    extents: [f64; 2],
) -> Option<[[f64; 2]; 2]> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let min_x = center[0] - extents[0];
    let max_x = center[0] + extents[0];
    let min_y = center[1] - extents[1];
    let max_y = center[1] + extents[1];
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;
    for (p, q) in [
        (-dx, a[0] - min_x),
        (dx, max_x - a[0]),
        (-dy, a[1] - min_y),
        (dy, max_y - a[1]),
    ] {
        if p.abs() <= 1e-12 {
            if q < 0. {
                return None;
            }
            continue;
        }
        let t = q / p;
        if p < 0. {
            t0 = t0.max(t);
        } else {
            t1 = t1.min(t);
        }
        if t0 > t1 {
            return None;
        }
    }
    Some([
        [a[0] + dx * t0, a[1] + dy * t0],
        [a[0] + dx * t1, a[1] + dy * t1],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circular_clipping_trims_segments_to_radius() {
        let lines = vec![SavedDrawingLine {
            points: vec![[0., 0.], [20., 0.]],
            hidden: false,
        }];
        let clipped = clip_detail_lines(lines, [10., 0.], [5., 5.], DetailFenceShape::Circular);
        assert_eq!(clipped.len(), 1);
        assert!((clipped[0].points[0][0] - 5.).abs() < 1e-6);
        assert!((clipped[0].points[1][0] - 15.).abs() < 1e-6);
    }

    #[test]
    fn rectangular_clipping_trims_and_rejects_outside_segments() {
        let lines = vec![
            SavedDrawingLine {
                points: vec![[0., 10.], [30., 10.]],
                hidden: false,
            },
            SavedDrawingLine {
                points: vec![[0., 50.], [30., 50.]],
                hidden: true,
            },
        ];
        let clipped = clip_detail_lines(lines, [15., 10.], [5., 4.], DetailFenceShape::Rectangular);
        assert_eq!(clipped.len(), 1);
        assert!((clipped[0].points[0][0] - 10.).abs() < 1e-6);
        assert!((clipped[0].points[1][0] - 20.).abs() < 1e-6);
    }
}
