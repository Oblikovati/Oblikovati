// SPDX-License-Identifier: GPL-2.0-only
//! Geometry for a linear dimension's displayed measurement line.
use oblikovati_model::sketch::{DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId};

pub(in crate::owner) struct MeasurementLine {
    pub line: [[f64; 2]; 2],
    pub witnesses: Option<[[f64; 2]; 2]>,
}
pub(in crate::owner) fn distance_line(
    geometry: &Sketch2D,
    id: SketchConstraintId,
    label: [f64; 2],
) -> Option<MeasurementLine> {
    let relation = &geometry
        .constraints()
        .iter()
        .find(|row| row.id == id)?
        .relation;
    match relation {
        PlanarConstraint::Distance {
            points, measure, ..
        } => {
            let [a, b] = points.map(|id| geometry.point(id).ok().map(|point| point.position));
            let [a, b] = [a?, b?];
            Some(MeasurementLine {
                line: line_at_label(a, b, *measure, label)?,
                witnesses: Some([a, b]),
            })
        }
        PlanarConstraint::Offset {
            point,
            line,
            linear_diameter,
            ..
        } => offset_line(geometry, *point, *line, label, *linear_diameter),
        PlanarConstraint::Radius { curve, .. } => radial_line(geometry, *curve, label),
        PlanarConstraint::Diameter { curve, .. } => diameter_line(geometry, *curve, label),
        PlanarConstraint::Angle { lines, .. } => angle_line(geometry, *lines, label),
        PlanarConstraint::ArcLength { arc, .. } => arc_length_line(geometry, *arc, label),
        PlanarConstraint::CircleOffset { source, offset, .. } => {
            circle_offset_line(geometry, *source, *offset, label)
        }
        _ => None,
    }
}
pub(in crate::owner) fn angle_line(
    geometry: &Sketch2D,
    lines: [oblikovati_model::sketch::SketchEntityId; 2],
    label: [f64; 2],
) -> Option<MeasurementLine> {
    let (p1a, p1b, p2a, p2b, inter, u1, u2, c1, c2) = angle_sector_basis(geometry, lines, label)?;
    let r = (label[0] - inter[0]).hypot(label[1] - inter[1]).max(0.25);
    let r1 = if c1 >= 0. { u1 } else { [-u1[0], -u1[1]] };
    let r2 = if c2 >= 0. { u2 } else { [-u2[0], -u2[1]] };
    let arc_p1 = [inter[0] + r * r1[0], inter[1] + r * r1[1]];
    let arc_p2 = [inter[0] + r * r2[0], inter[1] + r * r2[1]];
    let closer = |a: [f64; 2], b: [f64; 2], target: [f64; 2]| {
        let da = (a[0] - target[0]).hypot(a[1] - target[1]);
        let db = (b[0] - target[0]).hypot(b[1] - target[1]);
        if da <= db { a } else { b }
    };
    Some(MeasurementLine {
        line: [arc_p1, arc_p2],
        witnesses: Some([closer(p1a, p1b, arc_p1), closer(p2a, p2b, arc_p2)]),
    })
}
pub(in crate::owner) fn angle_sector_radians(
    geometry: &Sketch2D,
    lines: [oblikovati_model::sketch::SketchEntityId; 2],
    label: [f64; 2],
) -> Option<f64> {
    let (_, _, _, _, _, u1, u2, c1, c2) = angle_sector_basis(geometry, lines, label)?;
    let dot = (u1[0] * u2[0] + u1[1] * u2[1]).clamp(-1., 1.);
    let oriented = dot.acos();
    if c1 * c2 >= 0. {
        Some(oriented)
    } else {
        Some(std::f64::consts::PI - oriented)
    }
}
#[allow(clippy::type_complexity)]
fn angle_sector_basis(
    geometry: &Sketch2D,
    lines: [oblikovati_model::sketch::SketchEntityId; 2],
    label: [f64; 2],
) -> Option<(
    [f64; 2],
    [f64; 2],
    [f64; 2],
    [f64; 2],
    [f64; 2],
    [f64; 2],
    [f64; 2],
    f64,
    f64,
)> {
    let [a1, b1] = geometry.line(lines[0]).ok()?.endpoints;
    let [a2, b2] = geometry.line(lines[1]).ok()?.endpoints;
    let p1a = geometry.point(a1).ok()?.position;
    let p1b = geometry.point(b1).ok()?.position;
    let p2a = geometry.point(a2).ok()?.position;
    let p2b = geometry.point(b2).ok()?.position;
    let d1 = [p1b[0] - p1a[0], p1b[1] - p1a[1]];
    let d2 = [p2b[0] - p2a[0], p2b[1] - p2a[1]];
    let l1 = d1[0].hypot(d1[1]);
    let l2 = d2[0].hypot(d2[1]);
    if l1 <= 1e-9 || l2 <= 1e-9 {
        return None;
    }
    let u1 = [d1[0] / l1, d1[1] / l1];
    let u2 = [d2[0] / l2, d2[1] / l2];
    let det = u1[0] * u2[1] - u1[1] * u2[0];
    if det.abs() <= 1e-9 {
        return None;
    }
    let rhs = [p2a[0] - p1a[0], p2a[1] - p1a[1]];
    let t = (rhs[0] * u2[1] - rhs[1] * u2[0]) / det;
    let inter = [p1a[0] + t * u1[0], p1a[1] + t * u1[1]];
    let w = [label[0] - inter[0], label[1] - inter[1]];
    let c1 = (w[0] * u2[1] - w[1] * u2[0]) / det;
    let c2 = (u1[0] * w[1] - u1[1] * w[0]) / det;
    Some((p1a, p1b, p2a, p2b, inter, u1, u2, c1, c2))
}
pub(in crate::owner) fn offset_line(
    geometry: &Sketch2D,
    point: oblikovati_model::sketch::SketchEntityId,
    line: oblikovati_model::sketch::SketchEntityId,
    label: [f64; 2],
    linear_diameter: bool,
) -> Option<MeasurementLine> {
    let p = geometry.point(point).ok()?.position;
    let [a, b] = geometry.line(line).ok()?.endpoints;
    let [pa, pb] = [
        geometry.point(a).ok()?.position,
        geometry.point(b).ok()?.position,
    ];
    let dir = [pb[0] - pa[0], pb[1] - pa[1]];
    let len_sq = dir[0] * dir[0] + dir[1] * dir[1];
    if !len_sq.is_finite() || len_sq == 0. {
        return None;
    }
    let t = ((p[0] - pa[0]) * dir[0] + (p[1] - pa[1]) * dir[1]) / len_sq;
    let foot = [pa[0] + t * dir[0], pa[1] + t * dir[1]];
    let other = if linear_diameter {
        [2. * foot[0] - p[0], 2. * foot[1] - p[1]]
    } else {
        foot
    };
    Some(MeasurementLine {
        line: aligned_line(p, other, label)?,
        witnesses: Some([p, other]),
    })
}
pub(in crate::owner) fn diameter_line(
    geometry: &Sketch2D,
    curve: oblikovati_model::sketch::SketchEntityId,
    label: [f64; 2],
) -> Option<MeasurementLine> {
    let (center, radius) = if let Ok(arc) = geometry.arc(curve) {
        let c = geometry.point(arc.center).ok()?.position;
        let s = geometry.point(arc.start).ok()?.position;
        (c, (s[0] - c[0]).hypot(s[1] - c[1]))
    } else {
        let circle = geometry.circle(curve).ok()?;
        (geometry.point(circle.center).ok()?.position, circle.radius)
    };
    if !radius.is_finite() || radius <= 0. {
        return None;
    }
    let dx = label[0] - center[0];
    let dy = label[1] - center[1];
    let dist = dx.hypot(dy);
    let (ux, uy) = if dist > 1e-9 {
        (dx / dist, dy / dist)
    } else {
        (1., 0.)
    };
    let opposite = [center[0] - radius * ux, center[1] - radius * uy];
    let far = if dist >= radius {
        label
    } else {
        [center[0] + radius * ux, center[1] + radius * uy]
    };
    Some(MeasurementLine {
        line: [opposite, far],
        witnesses: None,
    })
}
fn circle_offset_line(
    geometry: &Sketch2D,
    source: oblikovati_model::sketch::SketchEntityId,
    offset: oblikovati_model::sketch::SketchEntityId,
    label: [f64; 2],
) -> Option<MeasurementLine> {
    let src = geometry.circle(source).ok()?;
    let off = geometry.circle(offset).ok()?;
    let center = geometry.point(src.center).ok()?.position;
    let dx = label[0] - center[0];
    let dy = label[1] - center[1];
    let dist = dx.hypot(dy);
    let (ux, uy) = if dist > 1e-9 {
        (dx / dist, dy / dist)
    } else {
        (1., 0.)
    };
    let a = [center[0] + src.radius * ux, center[1] + src.radius * uy];
    let b = [center[0] + off.radius * ux, center[1] + off.radius * uy];
    Some(MeasurementLine {
        line: [a, b],
        witnesses: None,
    })
}
pub(in crate::owner) fn arc_length_line(
    geometry: &Sketch2D,
    curve: oblikovati_model::sketch::SketchEntityId,
    label: [f64; 2],
) -> Option<MeasurementLine> {
    let arc = geometry.arc(curve).ok()?;
    let center = geometry.point(arc.center).ok()?.position;
    let start = geometry.point(arc.start).ok()?.position;
    let end = geometry.point(arc.end).ok()?.position;
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    if !radius.is_finite() || radius <= 1e-9 {
        return None;
    }
    let offset_r = (label[0] - center[0])
        .hypot(label[1] - center[1])
        .max(radius * 1.15);
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    let dim_start = [
        center[0] + offset_r * a0.cos(),
        center[1] + offset_r * a0.sin(),
    ];
    let dim_end = [
        center[0] + offset_r * a1.cos(),
        center[1] + offset_r * a1.sin(),
    ];
    Some(MeasurementLine {
        line: [dim_start, dim_end],
        witnesses: Some([start, end]),
    })
}
pub(in crate::owner) fn radial_line(
    geometry: &Sketch2D,
    curve: oblikovati_model::sketch::SketchEntityId,
    label: [f64; 2],
) -> Option<MeasurementLine> {
    if let Ok(arc) = geometry.arc(curve) {
        let center = geometry.point(arc.center).ok()?.position;
        let start = geometry.point(arc.start).ok()?.position;
        let end = geometry.point(arc.end).ok()?.position;
        let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
        if !radius.is_finite() || radius <= 0. {
            return None;
        }
        let junction =
            arc_leader_junction(center, start, end, radius, arc.counter_clockwise, label);
        return Some(MeasurementLine {
            line: [junction, label],
            witnesses: None,
        });
    }
    let circle = geometry.circle(curve).ok()?;
    let center = geometry.point(circle.center).ok()?.position;
    let dx = label[0] - center[0];
    let dy = label[1] - center[1];
    let dist = dx.hypot(dy);
    let angle = if dist > 1e-9 { dy.atan2(dx) } else { 0. };
    let junction = [
        center[0] + circle.radius * angle.cos(),
        center[1] + circle.radius * angle.sin(),
    ];
    Some(MeasurementLine {
        line: [junction, label],
        witnesses: None,
    })
}
fn arc_leader_junction(
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
    radius: f64,
    ccw: bool,
    label: [f64; 2],
) -> [f64; 2] {
    let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
    let sweep = arc_sweep(start_angle, end_angle, ccw);
    let dx = label[0] - center[0];
    let dy = label[1] - center[1];
    let target = if dx.hypot(dy) > 1e-9 {
        dy.atan2(dx)
    } else {
        start_angle + sweep * 0.5
    };
    let delta = directed_delta(start_angle, target, ccw);
    let angle = if delta.abs() <= sweep.abs() {
        target
    } else {
        start_angle + sweep * 0.5
    };
    [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ]
}
fn arc_sweep(start: f64, end: f64, ccw: bool) -> f64 {
    let mut delta = end - start;
    if ccw {
        if delta <= 0. {
            delta += std::f64::consts::TAU;
        }
    } else if delta >= 0. {
        delta -= std::f64::consts::TAU;
    }
    delta
}
fn directed_delta(start: f64, angle: f64, ccw: bool) -> f64 {
    let mut delta = angle - start;
    if ccw {
        delta = delta.rem_euclid(std::f64::consts::TAU);
    } else {
        delta = -((-delta).rem_euclid(std::f64::consts::TAU));
    }
    delta
}
fn line_at_label(
    a: [f64; 2],
    b: [f64; 2],
    measure: DistanceMeasure,
    label: [f64; 2],
) -> Option<[[f64; 2]; 2]> {
    match measure {
        DistanceMeasure::Horizontal => Some([[a[0], label[1]], [b[0], label[1]]]),
        DistanceMeasure::Vertical => Some([[label[0], a[1]], [label[0], b[1]]]),
        DistanceMeasure::Aligned => aligned_line(a, b, label),
    }
}
fn aligned_line(a: [f64; 2], b: [f64; 2], label: [f64; 2]) -> Option<[[f64; 2]; 2]> {
    let vector = [b[0] - a[0], b[1] - a[1]];
    let length = vector[0].hypot(vector[1]);
    if !length.is_finite() || length == 0. {
        return None;
    }
    let normal = [-vector[1] / length, vector[0] / length];
    let offset = (label[0] - a[0]) * normal[0] + (label[1] - a[1]) * normal[1];
    Some([a, b].map(|point| [point[0] + offset * normal[0], point[1] + offset * normal[1]]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_and_aligned_lines_follow_the_label() {
        let a = [0., 0.];
        let b = [3., 4.];
        assert_eq!(
            line_at_label(a, b, DistanceMeasure::Horizontal, [1., 6.]),
            Some([[0., 6.], [3., 6.]])
        );
        assert_eq!(
            line_at_label(a, b, DistanceMeasure::Vertical, [6., 1.]),
            Some([[6., 0.], [6., 4.]])
        );
        assert_eq!(aligned_line(a, a, [1., 1.]), None);
        let [first, second] = aligned_line(a, b, [-4., 3.]).unwrap();
        assert_eq!(first, [-4., 3.]);
        assert_eq!(second, [-1., 7.]);
    }
    #[test]
    fn radial_leader_meets_arc_curve() {
        let junction = arc_leader_junction([0., 0.], [4., 0.], [0., 4.], 4., true, [6., 6.]);
        let expected = 4. / 2.0_f64.sqrt();
        assert!((junction[0] - expected).abs() < 1e-9);
        assert!((junction[1] - expected).abs() < 1e-9);
    }
}
