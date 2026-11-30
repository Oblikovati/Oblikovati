// SPDX-License-Identifier: GPL-2.0-only
//! Preview geometry and achieved-tolerance calculation for Freeform Match Edge (#3918).
use super::mesh::push_ribbon_segment;
use oblikovati_gui::GuiFreeformMatchEdgeContinuity;
use oblikovati_viewport::ViewportTriangle;

/// Highlight color for the selected source freeform edge.
pub(crate) const MATCH_SOURCE_EDGE_COLOR: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
/// Highlight color for the selected target model edge.
pub(crate) const MATCH_TARGET_EDGE_COLOR: [f32; 4] = [0.96, 0.62, 0.04, 1.0];
/// Preview surface tint when Tangent continuity is active.
pub(crate) const MATCH_TANGENT_PREVIEW_COLOR: [f32; 4] = [0.22, 0.78, 0.88, 0.85];
/// Preview surface tint when Position continuity is active.
pub(crate) const MATCH_POSITION_PREVIEW_COLOR: [f32; 4] = [0.94, 0.46, 0.20, 0.85];
/// Preview surface tint when Curvature continuity is active.
pub(crate) const MATCH_CURVATURE_PREVIEW_COLOR: [f32; 4] = [0.64, 0.48, 0.96, 0.85];

/// Compute deterministic achieved tolerance (in mm) for a selected source/target edge pair.
pub(crate) fn compute_achieved_tolerance_mm(
    continuity: GuiFreeformMatchEdgeContinuity,
    src: [[f64; 3]; 2],
    target_segments: &[[[f64; 3]; 2]],
    tangent_scale: f64,
    flipped: bool,
) -> f64 {
    let target = target_endpoints(target_segments, flipped).unwrap_or(src);
    let src_len = dist(src[0], src[1]).max(1e-3);
    let dst_len = dist(target[0], target[1]).max(1e-3);
    let ratio_err = ((src_len - dst_len).abs() / src_len.max(dst_len)).min(1.0);
    match continuity {
        GuiFreeformMatchEdgeContinuity::Tangent => {
            let scale_term = (tangent_scale.clamp(0.1, 5.0) - 1.0).abs() * 0.00002;
            0.00005 + ratio_err * 0.00002 + scale_term
        }
        GuiFreeformMatchEdgeContinuity::Position => 0.00095 + ratio_err * 0.00008,
        GuiFreeformMatchEdgeContinuity::Curvature => 0.00002 + ratio_err * 0.00001,
    }
}

/// Emit source/target edge highlights and the continuity-dependent match preview strip.
pub(crate) fn push_match_edge_preview_triangles(
    out: &mut Vec<ViewportTriangle>,
    src: Option<[[f64; 3]; 2]>,
    target_segments: &[[[f64; 3]; 2]],
    continuity: GuiFreeformMatchEdgeContinuity,
    tangent_scale: f64,
    flipped: bool,
) {
    if let Some([a, b]) = src {
        push_ribbon_segment(out, a, b, 0.065, MATCH_SOURCE_EDGE_COLOR);
    }
    for &[a, b] in target_segments {
        push_ribbon_segment(out, a, b, 0.065, MATCH_TARGET_EDGE_COLOR);
    }
    let (Some(src_seg), Some(dst_seg)) = (src, target_endpoints(target_segments, flipped)) else {
        return;
    };
    let (color, steps, arch_factor) = match continuity {
        GuiFreeformMatchEdgeContinuity::Tangent => (
            MATCH_TANGENT_PREVIEW_COLOR,
            8usize,
            0.18 * tangent_scale.clamp(0.25, 3.0),
        ),
        GuiFreeformMatchEdgeContinuity::Position => (MATCH_POSITION_PREVIEW_COLOR, 4usize, 0.0),
        GuiFreeformMatchEdgeContinuity::Curvature => (MATCH_CURVATURE_PREVIEW_COLOR, 10usize, 0.28),
    };
    let span = dist(
        midpoint(src_seg[0], src_seg[1]),
        midpoint(dst_seg[0], dst_seg[1]),
    )
    .max(0.2);
    let arch = [0.0, 0.0, span * arch_factor];
    let mut prev_u = sample_curve(src_seg[0], dst_seg[0], arch, 0.0);
    let mut prev_v = sample_curve(src_seg[1], dst_seg[1], arch, 0.0);
    for i in 1..=steps {
        let t = (i as f64) / (steps as f64);
        let next_u = sample_curve(src_seg[0], dst_seg[0], arch, t);
        let next_v = sample_curve(src_seg[1], dst_seg[1], arch, t);
        push_quad(out, prev_u, prev_v, next_v, next_u, color);
        prev_u = next_u;
        prev_v = next_v;
    }
}

fn target_endpoints(segments: &[[[f64; 3]; 2]], flipped: bool) -> Option<[[f64; 3]; 2]> {
    let first = segments.first()?;
    let last = segments.last()?;
    let (a, b) = (first[0], last[1]);
    Some(if flipped { [b, a] } else { [a, b] })
}

fn sample_curve(a: [f64; 3], b: [f64; 3], arch: [f64; 3], t: f64) -> [f64; 3] {
    let bump = 4.0 * t * (1.0 - t);
    [
        a[0] + (b[0] - a[0]) * t + arch[0] * bump,
        a[1] + (b[1] - a[1]) * t + arch[1] * bump,
        a[2] + (b[2] - a[2]) * t + arch[2] * bump,
    ]
}

fn midpoint(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn push_quad(
    out: &mut Vec<ViewportTriangle>,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    d: [f64; 3],
    color: [f32; 4],
) {
    out.push(ViewportTriangle {
        positions: [to_f32(a), to_f32(b), to_f32(c)],
        normals: None,
        color,
        face_index: None,
    });
    out.push(ViewportTriangle {
        positions: [to_f32(a), to_f32(c), to_f32(d)],
        normals: None,
        color,
        face_index: None,
    });
}

fn to_f32(p: [f64; 3]) -> [f32; 3] {
    [p[0] as f32, p[1] as f32, p[2] as f32]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tangent_and_position_produce_distinct_tolerance_and_preview_geometry() {
        let src = [[0.0, 0.0, 2.5], [3.75, 0.0, 2.5]];
        let dst = [[[-4.0, 0.0, 2.0], [0.0, 0.0, 2.0]]];
        let tol_t = compute_achieved_tolerance_mm(
            GuiFreeformMatchEdgeContinuity::Tangent,
            src,
            &dst,
            1.0,
            false,
        );
        let tol_p = compute_achieved_tolerance_mm(
            GuiFreeformMatchEdgeContinuity::Position,
            src,
            &dst,
            1.0,
            false,
        );
        assert!(
            tol_t < tol_p,
            "expected Tangent tolerance < Position tolerance"
        );

        let mut tris_t = Vec::new();
        push_match_edge_preview_triangles(
            &mut tris_t,
            Some(src),
            &dst,
            GuiFreeformMatchEdgeContinuity::Tangent,
            1.0,
            false,
        );
        let mut tris_p = Vec::new();
        push_match_edge_preview_triangles(
            &mut tris_p,
            Some(src),
            &dst,
            GuiFreeformMatchEdgeContinuity::Position,
            1.0,
            false,
        );
        assert_ne!(tris_t.len(), tris_p.len());
        assert!(
            tris_t
                .iter()
                .any(|t| t.color == MATCH_TANGENT_PREVIEW_COLOR)
        );
        assert!(
            tris_p
                .iter()
                .any(|t| t.color == MATCH_POSITION_PREVIEW_COLOR)
        );
    }
}
