// SPDX-License-Identifier: GPL-2.0-only
//! Pure 3D ray/point/segment/arc geometry math helpers for 3D Sketch picking.
use super::intersect_ray_with_xy_or_fallback;
use oblikovati_viewport::ViewportPhysicalKey;

pub(in crate::owner) fn intersect_ray_with_plane(
    [origin, dir]: [[f64; 3]; 2],
    plane_origin: [f64; 3],
    normal: [f64; 3],
) -> [f64; 3] {
    let denom = dot3(dir, normal);
    if denom.abs() > 1e-6 {
        let diff = [
            plane_origin[0] - origin[0],
            plane_origin[1] - origin[1],
            plane_origin[2] - origin[2],
        ];
        let t = dot3(diff, normal) / denom;
        if t.is_finite() {
            return [
                origin[0] + dir[0] * t,
                origin[1] + dir[1] * t,
                origin[2] + dir[2] * t,
            ];
        }
    }
    intersect_ray_with_xy_or_fallback([origin, dir])
}

pub(in crate::owner) fn distance3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub(in crate::owner) fn parse_leading_number(text: &str) -> Option<f64> {
    let token = text.split_whitespace().next()?;
    token.parse::<f64>().ok().filter(|v| v.is_finite())
}

pub(in crate::owner) fn numeric_key_char(key: ViewportPhysicalKey) -> Option<char> {
    use ViewportPhysicalKey::*;
    Some(match key {
        Alpha0 => '0',
        Alpha1 => '1',
        Alpha2 => '2',
        Alpha3 => '3',
        Alpha4 => '4',
        Alpha5 => '5',
        Alpha6 => '6',
        Alpha7 => '7',
        Alpha8 => '8',
        Alpha9 => '9',
        Period => '.',
        Minus => '-',
        _ => return None,
    })
}

pub(in crate::owner) fn ray_distance_to_point([origin, dir]: [[f64; 3]; 2], pt: [f64; 3]) -> f64 {
    let diff = [pt[0] - origin[0], pt[1] - origin[1], pt[2] - origin[2]];
    let len_sq = dot3(dir, dir);
    if len_sq < 1e-12 {
        return distance3(origin, pt);
    }
    let t = dot3(diff, dir) / len_sq;
    let closest = [
        origin[0] + dir[0] * t,
        origin[1] + dir[1] * t,
        origin[2] + dir[2] * t,
    ];
    distance3(closest, pt)
}

pub(super) fn closest_point_on_segment_to_ray(
    [origin, dir]: [[f64; 3]; 2],
    a: [f64; 3],
    b: [f64; 3],
    tol: f64,
) -> Option<[f64; 3]> {
    let seg = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let w0 = [origin[0] - a[0], origin[1] - a[1], origin[2] - a[2]];
    let aa = dot3(dir, dir);
    let bb = dot3(dir, seg);
    let cc = dot3(seg, seg);
    let dd = dot3(dir, w0);
    let ee = dot3(seg, w0);
    let denom = aa * cc - bb * bb;
    let s = if denom.abs() < 1e-12 {
        0.5
    } else {
        ((aa * ee - bb * dd) / denom).clamp(0.05, 0.95)
    };
    let pt = [a[0] + seg[0] * s, a[1] + seg[1] * s, a[2] + seg[2] * s];
    (ray_distance_to_point([origin, dir], pt) <= tol).then_some(pt)
}

pub(in crate::owner) fn point_distance_to_segment(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let seg = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len_sq = dot3(seg, seg);
    if len_sq < 1e-12 {
        return distance3(p, a);
    }
    let t = (dot3([p[0] - a[0], p[1] - a[1], p[2] - a[2]], seg) / len_sq).clamp(0.0, 1.0);
    let proj = [a[0] + seg[0] * t, a[1] + seg[1] * t, a[2] + seg[2] * t];
    distance3(p, proj)
}

pub(super) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(in crate::owner) fn ray_hits_arc(
    ray: [[f64; 3]; 2],
    sketch: &oblikovati_model::spatial_sketch::SpatialSketch,
    arc: &oblikovati_model::spatial_sketch::SpatialSketchArc,
    tol: f64,
) -> Option<[f64; 3]> {
    let (center, start, _) = sketch.arc_points(arc)?;
    let pts = arc.sample_points(center, start, 24);
    for seg in pts.windows(2) {
        if super::super::owner_sweep::ray_hits_segment(ray, [seg[0], seg[1]], tol) {
            return Some([
                (seg[0][0] + seg[1][0]) * 0.5,
                (seg[0][1] + seg[1][1]) * 0.5,
                (seg[0][2] + seg[1][2]) * 0.5,
            ]);
        }
    }
    None
}

pub(in crate::owner) fn point_distance_to_arc(
    p: [f64; 3],
    sketch: &oblikovati_model::spatial_sketch::SpatialSketch,
    arc: &oblikovati_model::spatial_sketch::SpatialSketchArc,
) -> f64 {
    let Some((center, start, _)) = sketch.arc_points(arc) else {
        return f64::INFINITY;
    };
    let pts = arc.sample_points(center, start, 24);
    pts.windows(2)
        .map(|seg| point_distance_to_segment(p, seg[0], seg[1]))
        .fold(f64::INFINITY, f64::min)
}
