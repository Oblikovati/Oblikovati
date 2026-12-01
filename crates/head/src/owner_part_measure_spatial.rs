// SPDX-License-Identifier: GPL-2.0-only
//! Picking and single/pair measurement for visible 3D sketch circles.
use oblikovati_model::history::DocumentSnapshot;

/// Picked circle in document working units (centimeters).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PickedSpatialCircle {
    pub center_cm: [f64; 3],
    pub normal: [f64; 3],
    pub radius_cm: f64,
}

/// Pick the closest visible 3D sketch circle intersected by `ray` within `depth_window`.
pub(super) fn pick_visible_spatial_circle_on_ray(
    snapshot: &DocumentSnapshot,
    ray: [[f64; 3]; 2],
    depth_window: Option<f64>,
) -> Option<PickedSpatialCircle> {
    let tolerance = depth_window.unwrap_or(0.25).max(0.25);
    let [origin, dir] = ray;
    let dir_len = dir[0].hypot(dir[1]).hypot(dir[2]);
    if !dir_len.is_finite() || dir_len <= 1.0e-12 {
        return None;
    }
    let unit_dir = [dir[0] / dir_len, dir[1] / dir_len, dir[2] / dir_len];
    let mut best: Option<(f64, PickedSpatialCircle)> = None;
    for sketch in snapshot
        .sketches
        .spatial_sketches()
        .iter()
        .filter(|s| s.visible())
    {
        for circle in sketch.circles() {
            let normal = circle.normal;
            let denom = dot3(unit_dir, normal);
            if denom.abs() <= 1.0e-9 {
                continue;
            }
            let delta = sub3(circle.center, origin);
            let t = dot3(delta, normal) / denom;
            if !t.is_finite() || t < 0.0 {
                continue;
            }
            let hit = [
                origin[0] + unit_dir[0] * t,
                origin[1] + unit_dir[1] * t,
                origin[2] + unit_dir[2] * t,
            ];
            let radial = norm3(sub3(hit, circle.center));
            let dist = (radial - circle.radius).abs();
            if dist <= tolerance && best.as_ref().is_none_or(|(best_d, _)| dist < *best_d) {
                best = Some((
                    dist,
                    PickedSpatialCircle {
                        center_cm: circle.center,
                        normal,
                        radius_cm: circle.radius,
                    },
                ));
            }
        }
    }
    best.map(|(_, picked)| picked)
}

/// Format Measure panel rows for a single picked circle.
pub(super) fn single_circle_rows(circle: PickedSpatialCircle) -> Vec<String> {
    let [cx, cy, cz] = to_mm_vec(circle.center_cm);
    let radius_mm = circle.radius_cm * 10.0;
    vec![
        "Selection 1: Curve".into(),
        format!("Center ({cx:.3}, {cy:.3}, {cz:.3}) mm"),
        format!("Diameter {:.3} mm", radius_mm * 2.0),
        format!("Radius {radius_mm:.3} mm"),
    ]
}

/// Format Measure panel rows for two picked circles, including center and minimum curve distances.
pub(super) fn pair_circle_rows(
    first: PickedSpatialCircle,
    second: PickedSpatialCircle,
) -> Vec<String> {
    let [c1x, c1y, c1z] = to_mm_vec(first.center_cm);
    let [c2x, c2y, c2z] = to_mm_vec(second.center_cm);
    let r1_mm = first.radius_cm * 10.0;
    let r2_mm = second.radius_cm * 10.0;
    let center_dist_mm = norm3(sub3(first.center_cm, second.center_cm)) * 10.0;
    let min_dist_mm = coplanar_circle_min_distance_mm(first, second);
    vec![
        "Selection 1: Curve".into(),
        format!("Center ({c1x:.3}, {c1y:.3}, {c1z:.3}) mm"),
        format!("Diameter {:.3} mm", r1_mm * 2.0),
        "Selection 2: Curve".into(),
        format!("Center ({c2x:.3}, {c2y:.3}, {c2z:.3}) mm"),
        format!("Diameter {:.3} mm", r2_mm * 2.0),
        format!("Center Distance {center_dist_mm:.3} mm"),
        format!("Minimum Distance {min_dist_mm:.3} mm"),
    ]
}

fn coplanar_circle_min_distance_mm(a: PickedSpatialCircle, b: PickedSpatialCircle) -> f64 {
    let diff = sub3(b.center_cm, a.center_cm);
    let n = normalize3(a.normal).unwrap_or([0.0, 0.0, 1.0]);
    let dz = dot3(diff, n);
    let in_plane = sub3(diff, [n[0] * dz, n[1] * dz, n[2] * dz]);
    let d = norm3(in_plane);
    let r_big = a.radius_cm.max(b.radius_cm);
    let r_small = a.radius_cm.min(b.radius_cm);
    let planar_gap = if d >= r_big + r_small {
        d - r_big - r_small
    } else if d + r_small <= r_big {
        r_big - r_small - d
    } else {
        0.0
    };
    let gap_mm = planar_gap.hypot(dz) * 10.0;
    if gap_mm.abs() < 1.0e-9 { 0.0 } else { gap_mm }
}

fn to_mm_vec(v: [f64; 3]) -> [f64; 3] {
    v.map(|c| {
        let mm = c * 10.0;
        if mm.abs() < 1.0e-9 { 0.0 } else { mm }
    })
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn norm3(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = norm3(v);
    (len.is_finite() && len > 1.0e-9).then_some([v[0] / len, v[1] / len, v[2] / len])
}
