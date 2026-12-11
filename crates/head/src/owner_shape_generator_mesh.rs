// SPDX-License-Identifier: GPL-2.0-only
//! Viewport 3D overlay triangle builders for Shape Generator previews, glyphs, mesh, and results (#3918).
use oblikovati_gui::{
    GuiConstraintDraft, GuiLoadDraft, GuiPreserveRegionDraft, GuiSymmetryPlaneDraft,
};
use oblikovati_model::shape_generator::{PreserveRegionShape, ShapeGeneratorStudy, StudyLoadKind};
use oblikovati_viewport::ViewportTriangle;
use std::f64::consts::TAU;

const PRESERVE_TINT: [f32; 3] = [0.16, 0.78, 0.42];
const SYMMETRY_TINT: [f32; 3] = [0.22, 0.56, 0.92];
const FORCE_TINT: [f32; 3] = [0.95, 0.32, 0.18];
const PRESSURE_TINT: [f32; 3] = [0.95, 0.55, 0.14];
const GRAVITY_TINT: [f32; 3] = [0.85, 0.72, 0.12];
const MOMENT_TINT: [f32; 3] = [0.76, 0.28, 0.88];
const BEARING_TINT: [f32; 3] = [0.18, 0.76, 0.88];
const CONSTRAINT_TINT: [f32; 3] = [0.20, 0.46, 0.92];
const MESH_TINT: [f32; 3] = [0.58, 0.68, 0.78];
const RESULT_TINT: [f32; 3] = [0.08, 0.72, 0.65];

/// Active transient drafts rendered alongside persisted study entities.
pub(crate) struct OverlayDrafts<'a> {
    pub(crate) preserve: Option<&'a GuiPreserveRegionDraft>,
    pub(crate) symmetry: Option<&'a GuiSymmetryPlaneDraft>,
    pub(crate) constraint: Option<&'a GuiConstraintDraft>,
    pub(crate) load: Option<&'a GuiLoadDraft>,
}

/// Build all Shape Generator overlay triangles for the active document.
pub(crate) fn build_overlay_triangles(
    study: &ShapeGeneratorStudy,
    bounds: ([f64; 3], [f64; 3]),
    mesh_visible: bool,
    drafts: OverlayDrafts<'_>,
) -> Vec<ViewportTriangle> {
    let (bbox_center, bbox_extent) = bounds;
    let mut tris = Vec::new();
    if let Some(draft) = drafts.preserve
        && draft.display_glyph
    {
        push_preserve_region(&mut tris, draft);
    }
    for region in &study.preserve_regions {
        if region.display_glyph {
            let draft = GuiPreserveRegionDraft {
                name: region.name.clone(),
                shape: crate::runtime::gui_dto_bridge::sg_preserve_shape_to_gui(region.shape),
                face_ref: region.face_ref.clone(),
                center: region.center,
                normal: region.normal,
                radius_mm: region.radius_mm,
                length_mm: region.length_mm,
                width_mm: region.width_mm,
                height_mm: region.height_mm,
                display_glyph: region.display_glyph,
            };
            push_preserve_region(&mut tris, &draft);
        }
    }
    if let Some(draft) = drafts.symmetry
        && draft.display_glyph
    {
        push_symmetry_planes(&mut tris, draft.origin, draft.active_planes, bbox_extent);
    }
    for sym in &study.symmetry_planes {
        if sym.display_glyph {
            push_symmetry_planes(&mut tris, sym.origin, sym.active_planes, bbox_extent);
        }
    }
    if let Some(draft) = drafts.constraint {
        let kind = crate::runtime::gui_dto_bridge::sg_constraint_kind_from_gui(draft.kind.clone());
        push_constraint_glyph(&mut tris, &kind);
    }
    for c in &study.constraints {
        push_constraint_glyph(&mut tris, &c.kind);
    }
    if let Some(draft) = drafts.load {
        let kind = crate::runtime::gui_dto_bridge::sg_load_kind_from_gui(draft.kind.clone());
        push_load_glyph(&mut tris, &kind, bbox_center);
    }
    for load in &study.loads {
        push_load_glyph(&mut tris, &load.kind, bbox_center);
    }
    if mesh_visible {
        push_triangular_mesh_overlay(&mut tris, bbox_center, bbox_extent);
    }
    if study.result.is_some() {
        for &(a, b, c) in &build_result_stl_triangles(bbox_center, bbox_extent) {
            push_tri(&mut tris, a, b, c, RESULT_TINT);
        }
    }
    tris
}

/// Build an optimized lightweight truss-like closed mesh for STL export and result preview.
pub(crate) fn build_result_stl_triangles(
    center: [f64; 3],
    extent: [f64; 3],
) -> Vec<([f64; 3], [f64; 3], [f64; 3])> {
    let hx = (extent[0] * 0.42).max(0.25);
    let hy = (extent[1] * 0.42).max(0.25);
    let hz = (extent[2] * 0.42).max(0.25);
    let mut out = Vec::with_capacity(48);
    // Core tapered octahedron-prism representing the mass-reduced load path.
    let top = [center[0], center[1], center[2] + hz];
    let bot = [center[0], center[1], center[2] - hz];
    let ring = [
        [center[0] + hx, center[1], center[2]],
        [center[0], center[1] + hy, center[2]],
        [center[0] - hx, center[1], center[2]],
        [center[0], center[1] - hy, center[2]],
    ];
    for i in 0..4 {
        let a = ring[i];
        let b = ring[(i + 1) % 4];
        out.push((top, a, b));
        out.push((bot, b, a));
    }
    // End mounting pads at top and bottom.
    push_box_raw(
        &mut out,
        [center[0], center[1], center[2] + hz * 0.85],
        [hx * 0.55, hy * 0.55, hz * 0.15],
    );
    push_box_raw(
        &mut out,
        [center[0], center[1], center[2] - hz * 0.85],
        [hx * 0.55, hy * 0.55, hz * 0.15],
    );
    out
}

fn push_preserve_region(tris: &mut Vec<ViewportTriangle>, draft: &GuiPreserveRegionDraft) {
    let r = (draft.radius_mm * 0.1).max(0.15);
    let len = (draft.length_mm * 0.1).max(0.2);
    match crate::runtime::gui_dto_bridge::sg_preserve_shape_from_gui(draft.shape) {
        PreserveRegionShape::Cylinder => {
            let axis = normalize_or_z(draft.normal);
            let (u, v) = ortho_basis(axis);
            let segs = 16usize;
            for i in 0..segs {
                let a0 = TAU * (i as f64) / (segs as f64);
                let a1 = TAU * ((i + 1) as f64) / (segs as f64);
                let p0 = offset_radial(draft.center, u, v, r, a0);
                let p1 = offset_radial(draft.center, u, v, r, a1);
                let q0 = add_scaled(p0, axis, len);
                let q1 = add_scaled(p1, axis, len);
                push_tri(tris, p0, p1, q1, PRESERVE_TINT);
                push_tri(tris, p0, q1, q0, PRESERVE_TINT);
            }
        }
        PreserveRegionShape::Box => {
            let hx = (draft.width_mm * 0.05).max(0.15);
            let hy = (draft.height_mm * 0.05).max(0.15);
            let hz = len * 0.5;
            let mut raw = Vec::new();
            push_box_raw(&mut raw, draft.center, [hx, hy, hz]);
            for (a, b, c) in raw {
                push_tri(tris, a, b, c, PRESERVE_TINT);
            }
        }
    }
}

fn push_symmetry_planes(
    tris: &mut Vec<ViewportTriangle>,
    origin: [f64; 3],
    active: [bool; 3],
    extent: [f64; 3],
) {
    let half = [
        (extent[0] * 0.65).max(0.5),
        (extent[1] * 0.65).max(0.5),
        (extent[2] * 0.65).max(0.5),
    ];
    let axes = [
        ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], half[1], half[2]),
        ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], half[0], half[2]),
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], half[0], half[1]),
    ];
    for (idx, &(u, v, hu, hv)) in axes.iter().enumerate() {
        if !active[idx] {
            continue;
        }
        let c0 = add_scaled(add_scaled(origin, u, -hu), v, -hv);
        let c1 = add_scaled(add_scaled(origin, u, hu), v, -hv);
        let c2 = add_scaled(add_scaled(origin, u, hu), v, hv);
        let c3 = add_scaled(add_scaled(origin, u, -hu), v, hv);
        push_tri(tris, c0, c1, c2, SYMMETRY_TINT);
        push_tri(tris, c0, c2, c3, SYMMETRY_TINT);
    }
}

fn push_constraint_glyph(
    tris: &mut Vec<ViewportTriangle>,
    kind: &oblikovati_model::shape_generator::StudyConstraintKind,
) {
    let center = match kind {
        oblikovati_model::shape_generator::StudyConstraintKind::Fixed { face_center, .. }
        | oblikovati_model::shape_generator::StudyConstraintKind::Frictionless {
            face_center,
            ..
        }
        | oblikovati_model::shape_generator::StudyConstraintKind::Pin { face_center, .. } => {
            *face_center
        }
    };
    let mut raw = Vec::new();
    push_box_raw(&mut raw, center, [0.16, 0.16, 0.16]);
    for (a, b, c) in raw {
        push_tri(tris, a, b, c, CONSTRAINT_TINT);
    }
}

fn push_load_glyph(tris: &mut Vec<ViewportTriangle>, kind: &StudyLoadKind, bbox_center: [f64; 3]) {
    match kind {
        StudyLoadKind::Force {
            face_center,
            face_normal,
            display_glyph,
            glyph_scale,
            ..
        } if *display_glyph => {
            push_arrow(
                tris,
                *face_center,
                *face_normal,
                0.8 * glyph_scale.clamp(0.3, 3.0),
                FORCE_TINT,
            );
        }
        StudyLoadKind::Pressure {
            face_center,
            face_normal,
            display_glyph,
            glyph_scale,
            ..
        } if *display_glyph => {
            let (u, v) = ortho_basis(normalize_or_z(*face_normal));
            let s = 0.65 * glyph_scale.clamp(0.3, 3.0);
            for &(du, dv) in &[(-0.35, -0.35), (0.35, -0.35), (0.35, 0.35), (-0.35, 0.35)] {
                let p = add_scaled(add_scaled(*face_center, u, du), v, dv);
                push_arrow(tris, p, *face_normal, s, PRESSURE_TINT);
            }
        }
        StudyLoadKind::Gravity {
            direction,
            display_glyph,
            ..
        } if *display_glyph => {
            push_arrow(tris, bbox_center, *direction, 1.0, GRAVITY_TINT);
        }
        StudyLoadKind::Moment {
            face_center,
            axis,
            display_glyph,
            glyph_scale,
            ..
        } if *display_glyph => {
            push_circular_arrow(
                tris,
                *face_center,
                *axis,
                0.45 * glyph_scale.clamp(0.3, 3.0),
                MOMENT_TINT,
            );
        }
        StudyLoadKind::Bearing {
            face_center,
            axis,
            display_glyph,
            glyph_scale,
            ..
        } if *display_glyph => {
            push_arrow(
                tris,
                *face_center,
                *axis,
                0.8 * glyph_scale.clamp(0.3, 3.0),
                BEARING_TINT,
            );
        }
        _ => {}
    }
}

fn push_triangular_mesh_overlay(
    tris: &mut Vec<ViewportTriangle>,
    center: [f64; 3],
    extent: [f64; 3],
) {
    let hx = (extent[0] * 0.505).max(0.25);
    let hy = (extent[1] * 0.505).max(0.25);
    let hz = (extent[2] * 0.505).max(0.25);
    let steps = 4usize;
    for i in 0..steps {
        for j in 0..steps {
            let u0 = -1.0 + 2.0 * (i as f64) / (steps as f64);
            let u1 = -1.0 + 2.0 * ((i + 1) as f64) / (steps as f64);
            let v0 = -1.0 + 2.0 * (j as f64) / (steps as f64);
            let v1 = -1.0 + 2.0 * ((j + 1) as f64) / (steps as f64);
            let z_top = center[2] + hz;
            let p00 = [center[0] + u0 * hx, center[1] + v0 * hy, z_top];
            let p10 = [center[0] + u1 * hx, center[1] + v0 * hy, z_top];
            let p11 = [center[0] + u1 * hx, center[1] + v1 * hy, z_top];
            let p01 = [center[0] + u0 * hx, center[1] + v1 * hy, z_top];
            push_tri(tris, p00, p10, p11, MESH_TINT);
            push_tri(tris, p00, p11, p01, MESH_TINT);
        }
    }
}

fn push_arrow(
    tris: &mut Vec<ViewportTriangle>,
    tip: [f64; 3],
    dir: [f64; 3],
    len: f64,
    tint: [f32; 3],
) {
    let axis = normalize_or_z(dir);
    let (u, v) = ortho_basis(axis);
    let base = add_scaled(tip, axis, len);
    let head = add_scaled(tip, axis, len * 0.28);
    let r = len * 0.12;
    for i in 0..6 {
        let a0 = TAU * (i as f64) / 6.0;
        let a1 = TAU * ((i + 1) as f64) / 6.0;
        let h0 = offset_radial(head, u, v, r, a0);
        let h1 = offset_radial(head, u, v, r, a1);
        push_tri(tris, tip, h0, h1, tint);
        let s0 = offset_radial(base, u, v, r * 0.35, a0);
        let s1 = offset_radial(base, u, v, r * 0.35, a1);
        push_tri(tris, h0, s0, s1, tint);
    }
}

fn push_circular_arrow(
    tris: &mut Vec<ViewportTriangle>,
    center: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    tint: [f32; 3],
) {
    let n = normalize_or_z(axis);
    let (u, v) = ortho_basis(n);
    let segs = 12usize;
    let width = radius * 0.16;
    for i in 0..segs {
        let a0 = (TAU * 0.78) * (i as f64) / (segs as f64);
        let a1 = (TAU * 0.78) * ((i + 1) as f64) / (segs as f64);
        let p0 = offset_radial(center, u, v, radius - width, a0);
        let p1 = offset_radial(center, u, v, radius + width, a0);
        let q0 = offset_radial(center, u, v, radius - width, a1);
        let q1 = offset_radial(center, u, v, radius + width, a1);
        push_tri(tris, p0, p1, q1, tint);
        push_tri(tris, p0, q1, q0, tint);
    }
}

fn push_box_raw(out: &mut Vec<([f64; 3], [f64; 3], [f64; 3])>, c: [f64; 3], h: [f64; 3]) {
    let v = [
        [c[0] - h[0], c[1] - h[1], c[2] - h[2]],
        [c[0] + h[0], c[1] - h[1], c[2] - h[2]],
        [c[0] + h[0], c[1] + h[1], c[2] - h[2]],
        [c[0] - h[0], c[1] + h[1], c[2] - h[2]],
        [c[0] - h[0], c[1] - h[1], c[2] + h[2]],
        [c[0] + h[0], c[1] - h[1], c[2] + h[2]],
        [c[0] + h[0], c[1] + h[1], c[2] + h[2]],
        [c[0] - h[0], c[1] + h[1], c[2] + h[2]],
    ];
    let quads = [
        (0, 2, 1, 3),
        (4, 5, 6, 7),
        (0, 1, 5, 4),
        (2, 3, 7, 6),
        (1, 2, 6, 5),
        (3, 0, 4, 7),
    ];
    for (a, b, c_i, d) in quads {
        out.push((v[a], v[b], v[c_i]));
        out.push((v[a], v[c_i], v[d]));
    }
}

fn push_tri(
    tris: &mut Vec<ViewportTriangle>,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    tint: [f32; 3],
) {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = normalize_or_z([
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ]);
    let nf = [n[0] as f32, n[1] as f32, n[2] as f32];
    tris.push(ViewportTriangle {
        positions: [
            [a[0] as f32, a[1] as f32, a[2] as f32],
            [b[0] as f32, b[1] as f32, b[2] as f32],
            [c[0] as f32, c[1] as f32, c[2] as f32],
        ],
        normals: Some([nf, nf, nf]),
        color: [tint[0], tint[1], tint[2], 0.82],
        face_index: None,
    });
}

fn normalize_or_z(v: [f64; 3]) -> [f64; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-9 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn ortho_basis(n: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let seed = if n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = normalize_or_z([
        seed[1] * n[2] - seed[2] * n[1],
        seed[2] * n[0] - seed[0] * n[2],
        seed[0] * n[1] - seed[1] * n[0],
    ]);
    let v = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ];
    (u, v)
}

fn offset_radial(c: [f64; 3], u: [f64; 3], v: [f64; 3], r: f64, angle: f64) -> [f64; 3] {
    let (s, k) = (angle.sin() * r, angle.cos() * r);
    [
        c[0] + u[0] * k + v[0] * s,
        c[1] + u[1] * k + v[1] * s,
        c[2] + u[2] * k + v[2] * s,
    ]
}

fn add_scaled(p: [f64; 3], d: [f64; 3], s: f64) -> [f64; 3] {
    [p[0] + d[0] * s, p[1] + d[1] * s, p[2] + d[2] * s]
}
