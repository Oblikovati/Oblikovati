// SPDX-License-Identifier: GPL-2.0-only
//! Freeform control-cage face extraction, ray picking, and Bridge preview/committed span mesh (#3918).
use super::mesh::{
    SUBDIVISION_LINE_COLOR, build_box_control_cage, local_to_world, push_ribbon_segment,
};
use oblikovati_model::{feature::freeform::FreeformBoxSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;
use std::f64::consts::TAU;

/// Bright teal highlight for Side 1 selected face(s) (#3918).
pub(crate) const SIDE1_HIGHLIGHT_COLOR: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
/// Bright sky-blue highlight for Side 2 selected face(s) (#3918).
pub(crate) const SIDE2_HIGHLIGHT_COLOR: [f32; 4] = [0.24, 0.65, 0.98, 1.0];
/// Green preview control marker tint shown when both sides form a valid bridge (#3918).
pub(crate) const BRIDGE_PREVIEW_CONTROL_COLOR: [f32; 4] = [0.18, 0.85, 0.36, 1.0];
/// Shaded metallic grey-blue for finished bridged geometry in 3D Model view (#3918).
pub(crate) const FINISHED_BRIDGE_COLOR: [f32; 4] = [0.64, 0.68, 0.74, 1.0];

/// Stable topology key for a control-cage quad face: `(primitive_index, quad_index)`.
pub(crate) type FreeformFaceId = (usize, usize);

/// World-space control-cage quad face with centroid and unit outward normal.
#[derive(Clone, Debug)]
pub(crate) struct FreeformQuadFace {
    pub(crate) id: FreeformFaceId,
    pub(crate) corners: [[f64; 3]; 4],
    pub(crate) center: [f64; 3],
    pub(crate) normal: [f64; 3],
}

/// Extract world-space control-cage quad faces for a Freeform Box primitive.
pub(crate) fn extract_box_control_faces(
    primitive_index: usize,
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
) -> Vec<FreeformQuadFace> {
    let (verts, quads) = build_box_control_cage(spec);
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    quads
        .iter()
        .enumerate()
        .map(|(qi, q)| {
            let corners = [
                to_world(verts[q[0]]),
                to_world(verts[q[1]]),
                to_world(verts[q[2]]),
                to_world(verts[q[3]]),
            ];
            let center = scale3(
                add3(add3(corners[0], corners[1]), add3(corners[2], corners[3])),
                0.25,
            );
            let e1 = sub3(corners[1], corners[0]);
            let e2 = sub3(corners[3], corners[0]);
            let normal = normalize3(cross3(e1, e2));
            FreeformQuadFace {
                id: (primitive_index, qi),
                corners,
                center,
                normal,
            }
        })
        .collect()
}

/// Find the closest quad face intersected by a 3D viewing ray.
pub(crate) fn pick_nearest_face(
    line: [[f64; 3]; 2],
    faces: &[FreeformQuadFace],
) -> Option<FreeformFaceId> {
    let origin = line[0];
    let dir = normalize3(sub3(line[1], line[0]));
    let mut best: Option<(f64, FreeformFaceId)> = None;
    for face in faces {
        let c = face.corners;
        let hit = ray_triangle_t(origin, dir, c[0], c[1], c[2])
            .or_else(|| ray_triangle_t(origin, dir, c[0], c[2], c[3]));
        if let Some(t) = hit
            && best.is_none_or(|(best_t, _)| t < best_t)
        {
            best = Some((t, face.id));
        }
    }
    best.map(|(_, id)| id)
}

/// Emit an outward-offset highlight quad for a selected bridge face.
pub(crate) fn push_face_highlight(
    out: &mut Vec<ViewportTriangle>,
    face: &FreeformQuadFace,
    color: [f32; 4],
) {
    let offset = scale3(face.normal, 0.045);
    let p = [
        add3(face.corners[0], offset),
        add3(face.corners[1], offset),
        add3(face.corners[2], offset),
        add3(face.corners[3], offset),
    ];
    push_tri(out, p[0], p[1], p[2], color);
    push_tri(out, p[0], p[2], p[3], color);
}

/// Emit a multi-segment curved bridge span connecting `side1` and `side2`.
pub(crate) fn push_bridge_span_triangles(
    out: &mut Vec<ViewportTriangle>,
    side1: &FreeformQuadFace,
    side2: &FreeformQuadFace,
    faces: u32,
    twists: f64,
    surface_color: [f32; 4],
    with_preview_controls: bool,
) {
    let segs = faces.clamp(1, 32) as usize;
    let chord = len3(sub3(side2.center, side1.center)).max(0.5);
    let arch = (chord * 0.45).max(1.2);
    let p0 = side1.center;
    let p1 = add3(side1.center, scale3(side1.normal, arch));
    let p2 = add3(side2.center, scale3(side2.normal, arch));
    let p3 = side2.center;

    let radius1 = average_corner_radius(side1);
    let radius2 = average_corner_radius(side2);

    let mut rings: Vec<[[f64; 3]; 4]> = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let t = i as f64 / segs as f64;
        let center = cubic_bezier(p0, p1, p2, p3, t);
        let tangent = normalize3(cubic_bezier_tangent(p0, p1, p2, p3, t));
        let (u_axis, v_axis) = orthonormal_frame(tangent);
        let angle = twists * TAU * t;
        let radius = radius1 * (1.0 - t) + radius2 * t;
        let mut ring = [[0.0; 3]; 4];
        for (k, corner) in ring.iter_mut().enumerate() {
            let theta = angle + (k as f64) * (TAU * 0.25) + std::f64::consts::FRAC_PI_4;
            let local = add3(
                scale3(u_axis, radius * theta.cos()),
                scale3(v_axis, radius * theta.sin()),
            );
            *corner = add3(center, local);
        }
        rings.push(ring);
    }

    for seg in 0..segs {
        let a = rings[seg];
        let b = rings[seg + 1];
        for k in 0..4 {
            let kn = (k + 1) % 4;
            push_tri(out, a[k], a[kn], b[kn], surface_color);
            push_tri(out, a[k], b[kn], b[k], surface_color);
            push_ribbon_segment(out, a[k], b[k], 0.025, SUBDIVISION_LINE_COLOR);
        }
    }
    for ring in &rings {
        for k in 0..4 {
            let kn = (k + 1) % 4;
            push_ribbon_segment(out, ring[k], ring[kn], 0.025, SUBDIVISION_LINE_COLOR);
        }
    }
    if with_preview_controls {
        for &idx in &[0, segs / 2, segs] {
            let ring = rings[idx];
            for k in 0..4 {
                let kn = (k + 1) % 4;
                push_ribbon_segment(out, ring[k], ring[kn], 0.06, BRIDGE_PREVIEW_CONTROL_COLOR);
            }
        }
    }
}

fn average_corner_radius(face: &FreeformQuadFace) -> f64 {
    let sum: f64 = face
        .corners
        .iter()
        .map(|&c| len3(sub3(c, face.center)))
        .sum();
    (sum * 0.25 * 0.72).max(0.25)
}

fn cubic_bezier(p0: [f64; 3], p1: [f64; 3], p2: [f64; 3], p3: [f64; 3], t: f64) -> [f64; 3] {
    let u = 1.0 - t;
    let b0 = u * u * u;
    let b1 = 3.0 * u * u * t;
    let b2 = 3.0 * u * t * t;
    let b3 = t * t * t;
    add3(
        add3(scale3(p0, b0), scale3(p1, b1)),
        add3(scale3(p2, b2), scale3(p3, b3)),
    )
}

fn cubic_bezier_tangent(
    p0: [f64; 3],
    p1: [f64; 3],
    p2: [f64; 3],
    p3: [f64; 3],
    t: f64,
) -> [f64; 3] {
    let u = 1.0 - t;
    let d0 = scale3(sub3(p1, p0), 3.0 * u * u);
    let d1 = scale3(sub3(p2, p1), 6.0 * u * t);
    let d2 = scale3(sub3(p3, p2), 3.0 * t * t);
    add3(add3(d0, d1), d2)
}

fn orthonormal_frame(tangent: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let up = if tangent[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = normalize3(cross3(tangent, up));
    let v = normalize3(cross3(tangent, u));
    (u, v)
}

fn ray_triangle_t(
    origin: [f64; 3],
    dir: [f64; 3],
    v0: [f64; 3],
    v1: [f64; 3],
    v2: [f64; 3],
) -> Option<f64> {
    let e1 = sub3(v1, v0);
    let e2 = sub3(v2, v0);
    let h = cross3(dir, e2);
    let a = dot3(e1, h);
    if a.abs() < 1e-10 {
        return None;
    }
    let f = 1.0 / a;
    let s = sub3(origin, v0);
    let u = f * dot3(s, h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross3(s, e1);
    let v = f * dot3(dir, q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * dot3(e2, q);
    (t > 1e-6).then_some(t)
}

fn push_tri(
    out: &mut Vec<ViewportTriangle>,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    color: [f32; 4],
) {
    let n = normalize3(cross3(sub3(b, a), sub3(c, a)));
    let nf = [n[0] as f32, n[1] as f32, n[2] as f32];
    out.push(ViewportTriangle {
        positions: [
            [a[0] as f32, a[1] as f32, a[2] as f32],
            [b[0] as f32, b[1] as f32, b[2] as f32],
            [c[0] as f32, c[1] as f32, c[2] as f32],
        ],
        normals: Some([nf, nf, nf]),
        color,
        face_index: None,
    });
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn normalize3(a: [f64; 3]) -> [f64; 3] {
    let len = len3(a);
    if len > 1e-12 {
        scale3(a, 1.0 / len)
    } else {
        [0.0, 0.0, 1.0]
    }
}

#[cfg(test)]
mod tests {
    use super::super::mesh::FREEFORM_PURPLE;
    use super::*;

    #[test]
    fn default_box_extracts_twenty_four_faces_and_ray_picks_top_quad() {
        let spec = FreeformBoxSpec::default();
        let faces = extract_box_control_faces(0, &SketchPlane::xy(), &spec);
        assert_eq!(faces.len(), 24);
        let ray = [[-1.875, -1.25, 10.0], [-1.875, -1.25, -10.0]];
        let picked = pick_nearest_face(ray, &faces).expect("expected top face hit");
        let face = faces
            .iter()
            .find(|f| f.id == picked)
            .expect("picked face present");
        assert!(face.normal[2] > 0.9, "expected +Z top face normal");
    }

    #[test]
    fn bridge_span_scales_with_faces_and_emits_green_preview_controls() {
        let spec = FreeformBoxSpec::default();
        let faces = extract_box_control_faces(0, &SketchPlane::xy(), &spec);
        let side1 = &faces[0];
        let side2 = &faces[4];

        let mut preview_2 = Vec::new();
        push_bridge_span_triangles(&mut preview_2, side1, side2, 2, 0.0, FREEFORM_PURPLE, true);
        let mut preview_3 = Vec::new();
        push_bridge_span_triangles(&mut preview_3, side1, side2, 3, 0.0, FREEFORM_PURPLE, false);
        assert!(preview_3.len() > preview_2.len() - 24);
        let green_count = preview_2
            .iter()
            .filter(|t| t.color == BRIDGE_PREVIEW_CONTROL_COLOR)
            .count();
        assert!(green_count >= 12, "expected green preview control ribbons");
    }
}
