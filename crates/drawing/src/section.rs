// SPDX-License-Identifier: GPL-2.0-only
//! 3D cutting-plane slicing, cross-hatching, and finite-depth clipping for drawing section views.
use crate::{
    codec::SavedDrawingLine,
    model::{
        DrawingBaseViewDefinition, DrawingSectionSpec, SectionDepthMode,
        section_frame_from_cutting_line,
    },
    shaded::{ShadedDrawingTriangle, collect_evaluated_part_triangles},
    tolerances::{GEOM_EPS, MIN_SECTION_DEPTH_CM, NORM_EPS, SLICE_BOUNDARY_EPS},
};
use oblikovati_api::types::{
    DrawingViewStyle, HIDDEN_LINE_REMOVED_VIEW_STYLE, SHADED_VIEW_STYLE, WIREFRAME_VIEW_STYLE,
};
use oblikovati_assembly::EvaluatedAssembly;
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

const EPS: f64 = GEOM_EPS;
const HATCH_SPACING_MM: f64 = 3.5;

/// Section-projected curves (cut profile, 45-degree hatch lines, and depth-clipped slab edges).
pub struct SectionProjectionOutput {
    pub lines: Vec<SavedDrawingLine>,
    pub shaded_triangles: Vec<ShadedDrawingTriangle>,
    pub max_depth_mm: f64,
}

/// Slice and project an immutable [`EvaluatedPart`] for a drawing section view.
pub fn project_section_view(
    view: &DrawingBaseViewDefinition,
    parent_scale: f64,
    spec: &DrawingSectionSpec,
    style: DrawingViewStyle,
    part: &EvaluatedPart,
) -> Result<SectionProjectionOutput, DomainError> {
    let raw = collect_evaluated_part_triangles(part)?;
    project_section_from_meshes(view, parent_scale, spec, style, &raw).map_err(section_err)
}

/// Slice and project an immutable [`EvaluatedAssembly`] for a drawing section view.
pub fn project_section_assembly(
    view: &DrawingBaseViewDefinition,
    parent_scale: f64,
    spec: &DrawingSectionSpec,
    style: DrawingViewStyle,
    assembly: &EvaluatedAssembly,
) -> Result<SectionProjectionOutput, DomainError> {
    let raw = assembly.world_display_triangles(crate::DISPLAY_MESH)?;
    project_section_from_meshes(view, parent_scale, spec, style, &raw).map_err(section_err)
}

const CUT_SEG_MIN_DIST2: f64 = 1.0e-4;
const FACING_HIDDEN_TOL: f64 = -1.0e-4;
const BOUNDARY_MIN_DIST2: f64 = 0.25;

struct SectionProjector {
    origin: [f64; 3],
    plane_origin: [f64; 3],
    basis: [[f64; 3]; 3],
    scale_mm: f64,
    center_mm: [f64; 2],
    rot: (f64, f64),
    max_depth_cm: Option<f64>,
    include_hidden: bool,
    wireframe: bool,
    slice_only: bool,
}

impl SectionProjector {
    fn new(
        view: &DrawingBaseViewDefinition,
        parent_scale: f64,
        spec: &DrawingSectionSpec,
        style: DrawingViewStyle,
        origin: [f64; 3],
    ) -> Result<Self, String> {
        let basis = section_basis(view, spec)?;
        let plane_origin = cutting_plane_origin(origin, parent_scale, spec, basis);
        Ok(Self::from_frame(
            view,
            spec,
            style,
            [origin, plane_origin],
            basis,
        ))
    }

    fn from_frame(
        view: &DrawingBaseViewDefinition,
        spec: &DrawingSectionSpec,
        style: DrawingViewStyle,
        [origin, plane_origin]: [[f64; 3]; 2],
        basis: [[f64; 3]; 3],
    ) -> Self {
        Self {
            origin,
            plane_origin,
            basis,
            scale_mm: view.scale * 10.0,
            center_mm: [view.center_x_mm, view.center_y_mm],
            rot: view.rotation_deg.to_radians().sin_cos(),
            max_depth_cm: section_depth_limit(spec),
            include_hidden: !matches!(style, HIDDEN_LINE_REMOVED_VIEW_STYLE | SHADED_VIEW_STYLE),
            wireframe: style == WIREFRAME_VIEW_STYLE,
            slice_only: spec.include_slice && spec.slice_whole_part,
        }
    }

    fn project(&self, p: [f64; 3]) -> [f64; 2] {
        let rel = sub(p, self.origin);
        let px = dot(rel, self.basis[0]) * self.scale_mm;
        let py = -dot(rel, self.basis[1]) * self.scale_mm;
        let (sin, cos) = self.rot;
        [
            self.center_mm[0] + (px * cos - py * sin),
            self.center_mm[1] + (px * sin + py * cos),
        ]
    }
}

#[derive(Default)]
struct SectionAccum {
    cut_segments_2d: Vec<[[f64; 2]; 2]>,
    lines: Vec<SavedDrawingLine>,
    shaded: Vec<ShadedDrawingTriangle>,
    seen_edges: Vec<[[f64; 2]; 2]>,
    max_depth_mm: f64,
}

/// Pure 3D cutting-plane slicing, cross-hatching, and slab projection from pre-tessellated triangles.
pub fn project_section_from_meshes(
    view: &DrawingBaseViewDefinition,
    parent_scale: f64,
    spec: &DrawingSectionSpec,
    style: DrawingViewStyle,
    raw_triangles: &[[[f64; 3]; 3]],
) -> Result<SectionProjectionOutput, String> {
    if raw_triangles.is_empty() {
        return Ok(empty_section_output());
    }
    let origin = triangles_center(raw_triangles);
    let proj = SectionProjector::new(view, parent_scale, spec, style, origin)?;
    Ok(slice_and_project_triangles(raw_triangles, &proj))
}

fn empty_section_output() -> SectionProjectionOutput {
    SectionProjectionOutput {
        lines: Vec::new(),
        shaded_triangles: Vec::new(),
        max_depth_mm: 0.0,
    }
}

fn section_depth_limit(spec: &DrawingSectionSpec) -> Option<f64> {
    match spec.depth_mode {
        SectionDepthMode::Full => None,
        SectionDepthMode::Distance => {
            Some((spec.depth_distance_mm / 10.0).max(MIN_SECTION_DEPTH_CM))
        }
    }
}

fn section_err(detail: String) -> DomainError {
    DomainError::Validation {
        subject: "drawing.section".into(),
        expected: detail,
    }
}

fn triangles_center(tris: &[[[f64; 3]; 3]]) -> [f64; 3] {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in tris.iter().flatten() {
        for axis in 0..3 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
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
    let offset_cm = offset_mm / (parent_scale.max(GEOM_EPS) * 10.0);
    [
        body_origin[0] + z[0] * offset_cm,
        body_origin[1] + z[1] * offset_cm,
        body_origin[2] + z[2] * offset_cm,
    ]
}

fn slice_and_project_triangles(
    triangles: &[[[f64; 3]; 3]],
    proj: &SectionProjector,
) -> SectionProjectionOutput {
    let mut acc = SectionAccum::default();
    for &tri in triangles {
        process_section_triangle(tri, proj, &mut acc);
    }
    append_hatch_lines(&mut acc);
    SectionProjectionOutput {
        lines: acc.lines,
        shaded_triangles: acc.shaded,
        max_depth_mm: acc.max_depth_mm,
    }
}

fn process_section_triangle(tri: [[f64; 3]; 3], proj: &SectionProjector, acc: &mut SectionAccum) {
    record_cut_segment(tri, proj, acc);
    if proj.slice_only {
        return;
    }
    let Some(poly) = clip_slab_polygon(tri, proj) else {
        return;
    };
    let normal = normalize(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
    let facing = dot(normal, proj.basis[2]);
    let is_hidden = facing < FACING_HIDDEN_TOL;
    update_max_depth(&poly, proj, &mut acc.max_depth_mm);
    if !is_hidden {
        push_shaded_polygon(&poly, facing, proj, &mut acc.shaded);
    }
    if !is_hidden || proj.include_hidden {
        push_boundary_edges(&poly, is_hidden && !proj.wireframe, proj, acc);
    }
}

fn record_cut_segment(tri: [[f64; 3]; 3], proj: &SectionProjector, acc: &mut SectionAccum) {
    let Some([a, b]) = intersect_triangle_plane(tri, proj.plane_origin, proj.basis[2]) else {
        return;
    };
    let (pa, pb) = (proj.project(a), proj.project(b));
    if dist2(pa, pb) > CUT_SEG_MIN_DIST2 {
        acc.cut_segments_2d.push([pa, pb]);
        acc.lines.push(SavedDrawingLine {
            points: vec![pa, pb],
            hidden: false,
        });
    }
}

fn clip_slab_polygon(tri: [[f64; 3]; 3], proj: &SectionProjector) -> Option<Vec<[f64; 3]>> {
    let z = proj.basis[2];
    let poly = clip_polygon_halfspace(&tri, proj.plane_origin, z, 0.0, true);
    if poly.len() < 3 {
        return None;
    }
    let poly = match proj.max_depth_cm {
        Some(depth) => clip_polygon_halfspace(&poly, proj.plane_origin, z, -depth, false),
        None => poly,
    };
    (poly.len() >= 3).then_some(poly)
}

fn update_max_depth(poly: &[[f64; 3]], proj: &SectionProjector, max_depth_mm: &mut f64) {
    for &vertex in poly {
        let depth_mm = -dot(sub(vertex, proj.plane_origin), proj.basis[2]) * 10.0;
        if depth_mm.is_finite() {
            *max_depth_mm = max_depth_mm.max(depth_mm);
        }
    }
}

fn push_shaded_polygon(
    poly: &[[f64; 3]],
    facing: f64,
    proj: &SectionProjector,
    shaded: &mut Vec<ShadedDrawingTriangle>,
) {
    let shade = (0.45 + 0.45 * facing.abs()) as f32;
    let p0 = proj.project(poly[0]);
    for i in 1..(poly.len() - 1) {
        let pts = [p0, proj.project(poly[i]), proj.project(poly[i + 1])];
        shaded.push(ShadedDrawingTriangle { points: pts, shade });
    }
}

fn push_boundary_edges(
    poly: &[[f64; 3]],
    mark_hidden: bool,
    proj: &SectionProjector,
    acc: &mut SectionAccum,
) {
    for idx in 0..poly.len() {
        let pa = proj.project(poly[idx]);
        let pb = proj.project(poly[(idx + 1) % poly.len()]);
        if dist2(pa, pb) > BOUNDARY_MIN_DIST2 && !edge_seen(&acc.seen_edges, pa, pb) {
            acc.seen_edges.push([pa, pb]);
            acc.lines.push(SavedDrawingLine {
                points: vec![pa, pb],
                hidden: mark_hidden,
            });
        }
    }
}

fn append_hatch_lines(acc: &mut SectionAccum) {
    for hatch in build_hatch_lines(&acc.cut_segments_2d) {
        acc.lines.push(SavedDrawingLine {
            points: vec![hatch[0], hatch[1]],
            hidden: false,
        });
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
            if denom.abs() > NORM_EPS {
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
        .find(|p| dist3(a, *p) > SLICE_BOUNDARY_EPS)?;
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
    if len <= NORM_EPS {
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
#[path = "section_tests.rs"]
mod tests;
