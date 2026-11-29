// SPDX-License-Identifier: GPL-2.0-only
//! 3D cutting-plane slicing, cross-hatching, and finite-depth clipping for drawing section views.
use crate::shaded::ShadedDrawingTriangle;
use oblikovati_api::types::{
    DrawingViewStyle, HIDDEN_LINE_REMOVED_VIEW_STYLE, SHADED_VIEW_STYLE, WIREFRAME_VIEW_STYLE,
};
use oblikovati_martensite::{BodyPresentationSource, EvaluationFailure, NamedSolid};
use oblikovati_model::{
    drawing::{
        DrawingBaseViewDefinition, DrawingSectionSpec, SectionDepthMode,
        section_frame_from_cutting_line,
    },
    feature::part::PartFeatureEvaluation,
};
use oblikovati_persistence::package::SavedDrawingLine;

const EPS: f64 = 1e-6;
const HATCH_SPACING_MM: f64 = 3.5;

/// Section-projected curves (cut profile, 45-degree hatch lines, and depth-clipped slab edges).
pub struct SectionProjectionOutput {
    pub lines: Vec<SavedDrawingLine>,
    pub shaded_triangles: Vec<ShadedDrawingTriangle>,
    pub max_depth_mm: f64,
}

/// Slice and project an evaluated part for a drawing section view.
pub fn project_section_view(
    view: &DrawingBaseViewDefinition,
    parent_scale: f64,
    spec: &DrawingSectionSpec,
    style: DrawingViewStyle,
    part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) -> Result<SectionProjectionOutput, String> {
    let raw_triangles = collect_part_triangles(part)?;
    if raw_triangles.is_empty() {
        return Ok(SectionProjectionOutput {
            lines: Vec::new(),
            shaded_triangles: Vec::new(),
            max_depth_mm: 0.0,
        });
    }
    let origin = triangles_center(&raw_triangles);
    let basis = section_basis(view, spec)?;
    let plane_origin = cutting_plane_origin(origin, parent_scale, spec, basis);
    let max_depth_cm = match spec.depth_mode {
        SectionDepthMode::Full => None,
        SectionDepthMode::Distance => Some((spec.depth_distance_mm / 10.0).max(1e-4)),
    };
    Ok(slice_and_project_triangles(
        &raw_triangles,
        view,
        spec,
        style,
        origin,
        plane_origin,
        basis,
        max_depth_cm,
    ))
}

fn collect_part_triangles(
    part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) -> Result<Vec<[[f64; 3]; 3]>, String> {
    let mut tris = Vec::new();
    for body in part.ordered_bodies() {
        for face in body.body_face_display_triangles(crate::DISPLAY_MESH)? {
            for tri in face {
                tris.push(tri.positions);
            }
        }
    }
    Ok(tris)
}

fn triangles_center(tris: &[[[f64; 3]; 3]]) -> [f64; 3] {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for tri in tris {
        for p in tri {
            for axis in 0..3 {
                min[axis] = min[axis].min(p[axis]);
                max[axis] = max[axis].max(p[axis]);
            }
        }
    }
    std::array::from_fn(|axis| 0.5 * (min[axis] + max[axis]))
}

fn section_basis(
    view: &DrawingBaseViewDefinition,
    spec: &DrawingSectionSpec,
) -> Result<[[f64; 3]; 3], String> {
    let frame = match view.auxiliary_frame {
        Some(frame) => frame,
        None => section_frame_from_cutting_line(view.orientation, spec)
            .map_err(|cause| cause.to_string())?,
    };
    let z = normalize(frame.normal);
    let x = normalize(frame.x_direction);
    let y = normalize(cross(z, x));
    Ok([x, y, z])
}

fn cutting_plane_origin(
    body_origin: [f64; 3],
    parent_scale: f64,
    spec: &DrawingSectionSpec,
    [_x, _y, z]: [[f64; 3]; 3],
) -> [f64; 3] {
    let first = spec.line_points_mm[0];
    let last = spec.line_points_mm[spec.line_points_mm.len() - 1];
    let mid = [0.5 * (first[0] + last[0]), 0.5 * (first[1] + last[1])];
    let arrow = spec.arrow_direction();
    let offset_mm = mid[0] * arrow[0] + mid[1] * arrow[1];
    let offset_cm = offset_mm / (parent_scale.max(1e-6) * 10.0);
    [
        body_origin[0] + z[0] * offset_cm,
        body_origin[1] + z[1] * offset_cm,
        body_origin[2] + z[2] * offset_cm,
    ]
}

#[allow(clippy::too_many_arguments)]
fn slice_and_project_triangles(
    triangles: &[[[f64; 3]; 3]],
    view: &DrawingBaseViewDefinition,
    spec: &DrawingSectionSpec,
    style: DrawingViewStyle,
    origin: [f64; 3],
    plane_origin: [f64; 3],
    [x_axis, y_axis, z_axis]: [[f64; 3]; 3],
    max_depth_cm: Option<f64>,
) -> SectionProjectionOutput {
    let (sin, cos) = view.rotation_deg.to_radians().sin_cos();
    let project = |p: [f64; 3]| -> [f64; 2] {
        let rel = sub(p, origin);
        let px = dot(rel, x_axis) * view.scale * 10.0;
        let py = -dot(rel, y_axis) * view.scale * 10.0;
        [
            view.center_x_mm + (px * cos - py * sin),
            view.center_y_mm + (px * sin + py * cos),
        ]
    };
    let include_hidden = !matches!(style, HIDDEN_LINE_REMOVED_VIEW_STYLE | SHADED_VIEW_STYLE);
    let mut cut_segments_2d: Vec<[[f64; 2]; 2]> = Vec::new();
    let mut lines = Vec::new();
    let mut shaded = Vec::new();
    let mut max_depth_mm = 0.0_f64;
    let mut seen_edges: Vec<[[f64; 2]; 2]> = Vec::new();

    for &tri in triangles {
        if let Some([a, b]) = intersect_triangle_plane(tri, plane_origin, z_axis) {
            let pa = project(a);
            let pb = project(b);
            if dist2(pa, pb) > 1e-4 {
                cut_segments_2d.push([pa, pb]);
                lines.push(SavedDrawingLine {
                    points: vec![pa, pb],
                    hidden: false,
                });
            }
        }
        if spec.include_slice && spec.slice_whole_part {
            continue;
        }
        let poly = clip_polygon_halfspace(&tri, plane_origin, z_axis, 0.0, true);
        if poly.len() < 3 {
            continue;
        }
        let poly = match max_depth_cm {
            Some(depth) => clip_polygon_halfspace(&poly, plane_origin, z_axis, -depth, false),
            None => poly,
        };
        if poly.len() < 3 {
            continue;
        }
        let normal = normalize(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
        let facing = dot(normal, z_axis);
        let is_hidden = facing < -1e-4;
        for &vertex in &poly {
            let depth_mm = -dot(sub(vertex, plane_origin), z_axis) * 10.0;
            if depth_mm.is_finite() {
                max_depth_mm = max_depth_mm.max(depth_mm);
            }
        }
        for i in 1..(poly.len() - 1) {
            let pts = [project(poly[0]), project(poly[i]), project(poly[i + 1])];
            if !is_hidden {
                let shade = (0.45 + 0.45 * facing.abs()) as f32;
                shaded.push(ShadedDrawingTriangle { points: pts, shade });
            }
        }
        if !is_hidden || include_hidden {
            let mark_hidden = is_hidden && style != WIREFRAME_VIEW_STYLE;
            for idx in 0..poly.len() {
                let a3 = poly[idx];
                let b3 = poly[(idx + 1) % poly.len()];
                // Keep outer silhouette / boundary edges aligned with the face boundary.
                let pa = project(a3);
                let pb = project(b3);
                if dist2(pa, pb) > 0.25 && !edge_seen(&seen_edges, pa, pb) {
                    seen_edges.push([pa, pb]);
                    lines.push(SavedDrawingLine {
                        points: vec![pa, pb],
                        hidden: mark_hidden,
                    });
                }
            }
        }
    }

    for hatch in build_hatch_lines(&cut_segments_2d) {
        lines.push(SavedDrawingLine {
            points: vec![hatch[0], hatch[1]],
            hidden: false,
        });
    }

    SectionProjectionOutput {
        lines,
        shaded_triangles: shaded,
        max_depth_mm,
    }
}

/// Clip a 3D polygon against `dot(p - origin, normal) <= limit` (`keep_le == true`)
/// or `dot(p - origin, normal) >= limit` (`keep_le == false`).
fn clip_polygon_halfspace(
    poly: &[[f64; 3]],
    origin: [f64; 3],
    normal: [f64; 3],
    limit: f64,
    keep_le: bool,
) -> Vec<[f64; 3]> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    if poly.is_empty() {
        return out;
    }
    let signed = |p: [f64; 3]| -> f64 {
        let d = dot(sub(p, origin), normal) - limit;
        if keep_le { -d } else { d }
    };
    let mut prev = poly[poly.len() - 1];
    let mut prev_s = signed(prev);
    for &curr in poly {
        let curr_s = signed(curr);
        let prev_in = prev_s >= -EPS;
        let curr_in = curr_s >= -EPS;
        if prev_in != curr_in {
            let denom = prev_s - curr_s;
            if denom.abs() > 1e-12 {
                let t = (prev_s / denom).clamp(0.0, 1.0);
                out.push([
                    prev[0] + (curr[0] - prev[0]) * t,
                    prev[1] + (curr[1] - prev[1]) * t,
                    prev[2] + (curr[2] - prev[2]) * t,
                ]);
            }
        }
        if curr_in {
            out.push(curr);
        }
        prev = curr;
        prev_s = curr_s;
    }
    out
}

fn intersect_triangle_plane(
    tri: [[f64; 3]; 3],
    origin: [f64; 3],
    normal: [f64; 3],
) -> Option<[[f64; 3]; 2]> {
    let d = [
        dot(sub(tri[0], origin), normal),
        dot(sub(tri[1], origin), normal),
        dot(sub(tri[2], origin), normal),
    ];
    let mut pts = Vec::with_capacity(3);
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        if d[i].abs() <= EPS {
            pts.push(tri[i]);
        } else if (d[i] > 0.0) != (d[j] > 0.0) {
            let t = d[i] / (d[i] - d[j]);
            pts.push([
                tri[i][0] + (tri[j][0] - tri[i][0]) * t,
                tri[i][1] + (tri[j][1] - tri[i][1]) * t,
                tri[i][2] + (tri[j][2] - tri[i][2]) * t,
            ]);
        }
    }
    if pts.len() < 2 {
        return None;
    }
    let a = pts[0];
    let b = pts
        .iter()
        .copied()
        .skip(1)
        .find(|p| dist3(a, *p) > 1e-5)?;
    Some([a, b])
}

fn build_hatch_lines(segments: &[[[f64; 2]; 2]]) -> Vec<[[f64; 2]; 2]> {
    if segments.len() < 3 {
        return Vec::new();
    }
    let mut min_c = f64::INFINITY;
    let mut max_c = f64::NEG_INFINITY;
    for &[a, b] in segments {
        for p in [a, b] {
            let c = p[0] - p[1];
            min_c = min_c.min(c);
            max_c = max_c.max(c);
        }
    }
    if !min_c.is_finite() || max_c - min_c < HATCH_SPACING_MM {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut c = min_c + HATCH_SPACING_MM;
    while c < max_c && out.len() < 256 {
        let mut hits = Vec::new();
        for &[a, b] in segments {
            let fa = a[0] - a[1] - c;
            let fb = b[0] - b[1] - c;
            if (fa <= 0.0 && fb > 0.0) || (fb <= 0.0 && fa > 0.0) {
                let t = fa / (fa - fb);
                let x = a[0] + (b[0] - a[0]) * t;
                let y = a[1] + (b[1] - a[1]) * t;
                hits.push([x, y]);
            }
        }
        hits.sort_by(|p, q| (p[0] + p[1]).total_cmp(&(q[0] + q[1])));
        for &[p0, p1] in hits.as_chunks::<2>().0 {
            if dist2(p0, p1) > 0.25 {
                out.push([p0, p1]);
            }
        }
        c += HATCH_SPACING_MM;
    }
    out
}

fn edge_seen(seen: &[[[f64; 2]; 2]], a: [f64; 2], b: [f64; 2]) -> bool {
    seen.iter().any(|&[p, q]| {
        (dist2(p, a) < 1e-2 && dist2(q, b) < 1e-2) || (dist2(p, b) < 1e-2 && dist2(q, a) < 1e-2)
    })
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = dot(v, v).sqrt();
    if len <= 1e-12 {
        [0., 0., 1.]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}
fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::{BASE_VIEW_FRONT, HIDDEN_LINE_VIEW_STYLE};
    use oblikovati_model::drawing::{SectionArrowheadStyle, SectionCutEdges, SectionMethod};

    fn unit_box_triangles() -> Vec<[[f64; 3]; 3]> {
        // 4cm x 3cm x 2cm box centered at origin: x in [-2, 2], y in [-1.5, 1.5], z in [-1, 1]
        let v = [
            [-2., -1.5, -1.],
            [2., -1.5, -1.],
            [2., 1.5, -1.],
            [-2., 1.5, -1.],
            [-2., -1.5, 1.],
            [2., -1.5, 1.],
            [2., 1.5, 1.],
            [-2., 1.5, 1.],
        ];
        let quads = [
            [0, 3, 2, 1],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 4, 7, 3],
            [1, 2, 6, 5],
        ];
        let mut tris = Vec::new();
        for [a, b, c, d] in quads {
            tris.push([v[a], v[b], v[c]]);
            tris.push([v[a], v[c], v[d]]);
        }
        tris
    }

    fn sample_spec(depth_mode: SectionDepthMode, depth_distance_mm: f64) -> DrawingSectionSpec {
        DrawingSectionSpec {
            identifier: "A".into(),
            sketch_name: "Sketch1".into(),
            line_points_mm: vec![[0., -20.], [0., 20.]],
            reversed: false,
            show_entire_line: true,
            depth_mode,
            depth_distance_mm,
            include_slice: false,
            slice_whole_part: false,
            method: SectionMethod::Projected,
            cut_edges: SectionCutEdges::Smooth,
            view_projection: SectionMethod::Projected,
            first_arrowhead: SectionArrowheadStyle::ByStyle,
            second_arrowhead: SectionArrowheadStyle::ByStyle,
            scale_from_base: true,
        }
    }

    #[test]
    fn finite_depth_clips_back_wall_triangles() {
        let tris = unit_box_triangles();
        let full_spec = sample_spec(SectionDepthMode::Full, 10.0);
        let dist_spec = sample_spec(SectionDepthMode::Distance, 10.0);
        let view = DrawingBaseViewDefinition::new_section(
            "SECTION:1",
            "VIEW:1",
            BASE_VIEW_FRONT,
            1.0,
            HIDDEN_LINE_VIEW_STYLE,
            [220., 120.],
            full_spec.clone(),
            None,
        )
        .unwrap();
        let origin = triangles_center(&tris);
        let basis = section_basis(&view, &full_spec).unwrap();
        let plane = cutting_plane_origin(origin, 1.0, &full_spec, basis);

        let full = slice_and_project_triangles(
            &tris,
            &view,
            &full_spec,
            HIDDEN_LINE_VIEW_STYLE,
            origin,
            plane,
            basis,
            None,
        );
        let finite = slice_and_project_triangles(
            &tris,
            &view,
            &dist_spec,
            HIDDEN_LINE_VIEW_STYLE,
            origin,
            plane,
            basis,
            Some(1.0),
        );
        assert!(
            full.max_depth_mm > finite.max_depth_mm + 5.0,
            "expected full depth ({}) > finite depth ({})",
            full.max_depth_mm,
            finite.max_depth_mm
        );
        assert!((finite.max_depth_mm - 10.0).abs() < 1e-6);
        assert!(!full.lines.is_empty());
        assert!(!finite.lines.is_empty());
    }
}
