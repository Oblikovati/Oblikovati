// SPDX-License-Identifier: GPL-2.0-only
//! Accumulating surface trims onto an already-trimmed ADR-0044 `BrepBodyModel` (CAR-02, #4253).

use super::TrimExtendError;
use super::cos::{hypot2, project_curve_onto_surface};
use super::cos_intersect::surface_plane_intersection_cos;
use super::open_cut::split_uv_domain_with_open_curve;
use super::trim::{
    TrimKeepRegion, orient_uv_polygon, pcurve_loop_from_polygon, signed_area_2d,
    trim_surface_with_uv_loop, validate_and_normalize_uv_loop,
};
use super::trim_3d::{trim_surface_by_3d_curve, trim_surface_by_plane};
use super::uv_notch::{is_polygon_strictly_inside, subtract_notch_from_outer};
use super::uv_poly::{
    DEDUP_TOL, bisect_crossing, clip_polygon_convex_or_bbox, filter_holes_inside,
    insert_cos_bridge, is_closed_uv_curve, is_convex_ccw, natural_uv_polygon, push_dedup,
    sample_cos_uv, subdivide_polygon,
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLoopModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;

const AREA_TOL: f64 = 1e-10;
const PLANE_EPS: f64 = 1e-7;

/// Accumulate a plane trim onto an existing (possibly already-trimmed) `BrepBodyModel`.
pub fn trim_body_by_plane(
    body: &BrepBodyModel,
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let n_unit =
        vec3::normalize(plane_normal, crate::tolerances::SINGULARITY_TOL).ok_or_else(|| {
            TrimExtendError::InvalidInput(format!(
                "plane normal {plane_normal:?}: must be non-zero"
            ))
        })?;
    trim_each_face(body, |face, out| {
        trim_face_by_plane(face, (plane_origin, n_unit), keep, out)
    })
}

/// Trim the faces of `body`, and record the trim as a new stage of each face that it changes.
fn trim_each_face(
    body: &BrepBodyModel,
    mut trim: impl FnMut(&BrepFaceModel, &mut Vec<BrepFaceModel>) -> Result<(), TrimExtendError>,
) -> Result<BrepBodyModel, TrimExtendError> {
    let mut trimmed = Vec::new();
    for face in &body.faces {
        let first = trimmed.len();
        trim(face, &mut trimmed)?;
        for part in &mut trimmed[first..] {
            part.trim_stages = if part.loops == face.loops {
                face.trim_stages.clone()
            } else {
                face.stages_after_trim()
            };
        }
    }
    assemble_trimmed_faces(trimmed)
}

/// The outer boundary of a trimmed region, and its holes.
pub(super) type LoopPair<'a> = (&'a [[f64; 2]], &'a [Vec<[f64; 2]>]);

fn trim_face_by_plane(
    face: &BrepFaceModel,
    plane: ([f64; 3], [f64; 3]),
    keep: TrimKeepRegion,
    out: &mut Vec<BrepFaceModel>,
) -> Result<(), TrimExtendError> {
    let patch = face_patch(face)?;
    if face.loops.is_empty() {
        out.extend(trim_surface_by_plane(&patch, plane.0, plane.1, keep)?.faces);
        return Ok(());
    }
    trim_looped_face_by_plane(face, &patch, plane, keep, out)
}

fn trim_looped_face_by_plane(
    face: &BrepFaceModel,
    patch: &NurbsSurfacePatch,
    plane: ([f64; 3], [f64; 3]),
    keep: TrimKeepRegion,
    out: &mut Vec<BrepFaceModel>,
) -> Result<(), TrimExtendError> {
    let (outer, holes) = face_outer_and_holes(face, patch);
    let loops = (&outer[..], &holes[..]);
    let cos = sample_plane_cos(patch, plane);
    if let Some(pts) = cos.as_ref().filter(|p| is_closed_uv_curve(p, patch)) {
        let lp = &pts[..pts.len() - 1];
        out.extend(clip_face_with_closed_loop(patch, loops, lp, keep)?);
        return Ok(());
    }
    let slice = cos.as_deref().unwrap_or(&[]);
    push_halfspace_sides(patch, loops, plane, keep, slice, out);
    Ok(())
}

fn sample_plane_cos(
    patch: &NurbsSurfacePatch,
    plane: ([f64; 3], [f64; 3]),
) -> Option<Vec<[f64; 2]>> {
    surface_plane_intersection_cos(patch, plane.0, plane.1)
        .ok()
        .map(|c| sample_cos_uv(&c, patch, 48))
}

fn push_halfspace_sides(
    patch: &NurbsSurfacePatch,
    loops: LoopPair<'_>,
    plane: ([f64; 3], [f64; 3]),
    keep: TrimKeepRegion,
    cos_slice: &[[f64; 2]],
    out: &mut Vec<BrepFaceModel>,
) {
    for &keep_in in keep_sides(keep) {
        if let Some(f) = clip_face_with_plane_halfspace(patch, loops, plane, keep_in, cos_slice) {
            out.push(f);
        }
    }
}

fn keep_sides(keep: TrimKeepRegion) -> &'static [bool] {
    match keep {
        TrimKeepRegion::KeepInside => &[true],
        TrimKeepRegion::KeepOutside => &[false],
        TrimKeepRegion::Divide => &[true, false],
    }
}

/// Accumulate a 2D UV loop trim onto an existing (possibly already-trimmed) `BrepBodyModel`.
pub fn trim_body_with_uv_loop(
    body: &BrepBodyModel,
    uv_loop: &[[f64; 2]],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    trim_each_face(body, |face, out| {
        let patch = face_patch(face)?;
        if face.loops.is_empty() {
            out.extend(trim_surface_with_uv_loop(&patch, uv_loop, keep)?.faces);
            return Ok(());
        }
        let (outer, holes) = face_outer_and_holes(face, &patch);
        let loops = (&outer[..], &holes[..]);
        out.extend(clip_face_with_closed_loop(&patch, loops, uv_loop, keep)?);
        Ok(())
    })
}

/// Accumulate a 3D curve trim onto an existing (possibly already-trimmed) `BrepBodyModel`.
pub fn trim_body_by_3d_curve(
    body: &BrepBodyModel,
    curve_3d: &NurbsCurve3D,
    direction: Option<[f64; 3]>,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    trim_each_face(body, |face, out| {
        trim_face_by_3d_curve(face, curve_3d, direction, keep, out)
    })
}

fn trim_face_by_3d_curve(
    face: &BrepFaceModel,
    curve: &NurbsCurve3D,
    dir: Option<[f64; 3]>,
    keep: TrimKeepRegion,
    out: &mut Vec<BrepFaceModel>,
) -> Result<(), TrimExtendError> {
    let patch = face_patch(face)?;
    if face.loops.is_empty() {
        out.extend(trim_surface_by_3d_curve(&patch, curve, dir, keep)?.faces);
        return Ok(());
    }
    trim_looped_face_by_3d_curve(face, &patch, curve, dir, keep, out)
}

fn trim_looped_face_by_3d_curve(
    face: &BrepFaceModel,
    patch: &NurbsSurfacePatch,
    curve: &NurbsCurve3D,
    dir: Option<[f64; 3]>,
    keep: TrimKeepRegion,
    out: &mut Vec<BrepFaceModel>,
) -> Result<(), TrimExtendError> {
    let uv = sample_cos_uv(&project_curve_onto_surface(curve, patch, dir)?, patch, 48);
    let (outer, holes) = face_outer_and_holes(face, patch);
    let loops = (&outer[..], &holes[..]);
    if is_closed_uv_curve(&uv, patch) {
        let lp = &uv[..uv.len() - 1];
        out.extend(clip_face_with_closed_loop(patch, loops, lp, keep)?);
    } else {
        clip_face_by_open_curve(patch, loops, &uv, keep, out)?;
    }
    Ok(())
}

/// A cut can be curved, thus each side of it is the region without the other side.
fn clip_face_by_open_curve(
    patch: &NurbsSurfacePatch,
    loops: LoopPair<'_>,
    cut: &[[f64; 2]],
    keep: TrimKeepRegion,
    out: &mut Vec<BrepFaceModel>,
) -> Result<(), TrimExtendError> {
    let (left, right) = split_uv_domain_with_open_curve(patch, cut, loops)?;
    for &keep_left in keep_sides(keep) {
        let removed = orient_uv_polygon(if keep_left { &right } else { &left }, true);
        for part in subtract_notch_from_outer(loops.0, &removed) {
            out.push(make_bspline_face(
                patch,
                &part,
                &filter_holes_inside(loops.1, &part),
            ));
        }
    }
    Ok(())
}

fn face_patch(face: &BrepFaceModel) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let bs = face.surface.bspline.as_ref().ok_or_else(|| {
        TrimExtendError::InvalidInput("trimmed face missing bspline surface payload".into())
    })?;
    NurbsSurfacePatch::from_bspline_surface_model(bs).map_err(Into::into)
}

fn assemble_trimmed_faces(faces: Vec<BrepFaceModel>) -> Result<BrepBodyModel, TrimExtendError> {
    if faces.is_empty() {
        return Err(TrimExtendError::NoIntersection(
            "chained trim discarded the entire surface".into(),
        ));
    }
    let lumps = vec![BrepLumpModel {
        shells: single_face_shells(faces.len()),
        wires: Vec::new(),
    }];
    Ok(BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps,
    })
}

fn single_face_shells(count: usize) -> Vec<BrepShellModel> {
    (0..count)
        .map(|i| BrepShellModel {
            faces: vec![i as i32],
        })
        .collect()
}

fn make_bspline_face(
    patch: &NurbsSurfacePatch,
    outer_ccw: &[[f64; 2]],
    holes_cw: &[Vec<[f64; 2]>],
) -> BrepFaceModel {
    let mut loops = vec![pcurve_loop_from_polygon(&orient_uv_polygon(
        outer_ccw, true,
    ))];
    for h in holes_cw {
        loops.push(pcurve_loop_from_polygon(&orient_uv_polygon(h, false)));
    }
    BrepFaceModel {
        surface: bspline_surface_model(patch),
        loops,
        ..Default::default()
    }
}

fn bspline_surface_model(patch: &NurbsSurfacePatch) -> BrepSurfaceModel {
    BrepSurfaceModel {
        kind: "bspline".to_string(),
        bspline: Some(patch.to_bspline_surface_model()),
        ..Default::default()
    }
}

fn extract_loop_uv_polygon(lp: &BrepLoopModel) -> Option<Vec<[f64; 2]>> {
    let mut pts = Vec::with_capacity(lp.uses.len());
    for u in &lp.uses {
        let pcurve = u.pcurve.as_ref()?;
        let p0 = if u.opposed {
            pcurve.poles.last()?
        } else {
            pcurve.poles.first()?
        };
        let pt = [p0.x, p0.y];
        if pts.last().is_none_or(|prev| hypot2(pt, *prev) > DEDUP_TOL) {
            pts.push(pt);
        }
    }
    if pts.len() >= 2 && hypot2(pts[0], *pts.last().expect("non-empty")) <= DEDUP_TOL {
        pts.pop();
    }
    (pts.len() >= 3).then_some(pts)
}

fn face_outer_and_holes(
    face: &BrepFaceModel,
    patch: &NurbsSurfacePatch,
) -> (Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>) {
    let natural = natural_uv_polygon(patch).to_vec();
    let outer = face
        .loops
        .first()
        .and_then(extract_loop_uv_polygon)
        .map_or(natural, |p| orient_uv_polygon(&p, true));
    let holes = face
        .loops
        .iter()
        .skip(1)
        .filter_map(extract_loop_uv_polygon)
        .map(|p| orient_uv_polygon(&p, false))
        .collect();
    (outer, holes)
}

fn clip_face_with_plane_halfspace(
    patch: &NurbsSurfacePatch,
    (outer, holes): LoopPair<'_>,
    (origin, n): ([f64; 3], [f64; 3]),
    keep_in: bool,
    cos_pts: &[[f64; 2]],
) -> Option<BrepFaceModel> {
    let s = if keep_in { -1.0 } else { 1.0 };
    let eval = |uv: [f64; 2]| s * vec3::dot(vec3::sub(patch.eval(uv[0], uv[1]), origin), n);
    let sub = subdivide_polygon(outer, patch);
    let vals: Vec<f64> = sub.iter().map(|&p| eval(p)).collect();
    match min_max_slice(&vals) {
        (_, max_s) if max_s <= PLANE_EPS => None,
        (min_s, _) if min_s >= -PLANE_EPS => Some(make_bspline_face(patch, outer, holes)),
        _ => {
            let clipped = walk_halfspace_clip(&sub, &vals, (outer, cos_pts), &eval);
            finish_halfspace_face(patch, holes, clipped)
        }
    }
}

fn finish_halfspace_face(
    patch: &NurbsSurfacePatch,
    holes: &[Vec<[f64; 2]>],
    c: Vec<[f64; 2]>,
) -> Option<BrepFaceModel> {
    (c.len() >= 3 && signed_area_2d(&c).abs() > AREA_TOL)
        .then(|| make_bspline_face(patch, &c, &filter_holes_inside(holes, &c)))
}

fn min_max_slice(vals: &[f64]) -> (f64, f64) {
    vals.iter()
        .copied()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(v), b.max(v))
        })
}

/// A corner that is exactly on the plane is on the kept side, for the walk and for a crossing.
fn walk_halfspace_clip<F: Fn([f64; 2]) -> f64>(
    sub: &[[f64; 2]],
    vals: &[f64],
    ctx: (&[[f64; 2]], &[[f64; 2]]),
    eval: &F,
) -> Vec<[f64; 2]> {
    let (mut clipped, mut pending) = (Vec::with_capacity(sub.len() + ctx.1.len()), None);
    for i in 0..sub.len() {
        let j = (i + 1) % sub.len();
        let (a, sa) = (sub[i], vals[i]);
        if sa >= 0.0 {
            push_dedup(&mut clipped, a);
        }
        if (sa >= 0.0) != (vals[j] >= 0.0) {
            record_halfspace_crossing(&mut clipped, &mut pending, (a, sub[j], sa), ctx, eval);
        }
    }
    finish_halfspace_clip(&mut clipped, pending, ctx.0, ctx.1);
    clipped
}

fn finish_halfspace_clip(
    clipped: &mut Vec<[f64; 2]>,
    pending: Option<[f64; 2]>,
    outer: &[[f64; 2]],
    cos_pts: &[[f64; 2]],
) {
    if let Some(exit_pt) = pending
        && let Some(&first_pt) = clipped.first()
    {
        insert_cos_bridge(clipped, exit_pt, first_pt, outer, cos_pts);
    }
    if clipped.len() >= 2 && hypot2(clipped[0], *clipped.last().expect("non-empty")) <= DEDUP_TOL {
        clipped.pop();
    }
}

fn record_halfspace_crossing<F: Fn([f64; 2]) -> f64>(
    clipped: &mut Vec<[f64; 2]>,
    pending_exit: &mut Option<[f64; 2]>,
    (a, b, sa): ([f64; 2], [f64; 2], f64),
    (outer, cos_pts): (&[[f64; 2]], &[[f64; 2]]),
    eval_s: &F,
) {
    let x = bisect_crossing(a, b, sa, eval_s);
    if sa >= 0.0 {
        push_dedup(clipped, x);
        *pending_exit = Some(x);
    } else {
        if let Some(exit_pt) = pending_exit.take() {
            insert_cos_bridge(clipped, exit_pt, x, outer, cos_pts);
        }
        push_dedup(clipped, x);
    }
}

fn clip_face_with_closed_loop(
    patch: &NurbsSurfacePatch,
    loops: LoopPair<'_>,
    uv_loop: &[[f64; 2]],
    keep: TrimKeepRegion,
) -> Result<Vec<BrepFaceModel>, TrimExtendError> {
    let cleaned = validate_and_normalize_uv_loop(patch, uv_loop)?;
    let ccw = orient_uv_polygon(&cleaned, true);
    let cw = orient_uv_polygon(&cleaned, false);
    let mut faces = Vec::new();
    if matches!(keep, TrimKeepRegion::KeepInside | TrimKeepRegion::Divide) {
        faces.extend(build_inside_face(patch, loops.0, loops.1, &ccw));
    }
    if matches!(keep, TrimKeepRegion::KeepOutside | TrimKeepRegion::Divide) {
        faces.extend(build_outside_chained_faces(patch, loops, (&ccw, &cw))?);
    }
    Ok(faces)
}

fn build_inside_face(
    patch: &NurbsSurfacePatch,
    outer: &[[f64; 2]],
    holes: &[Vec<[f64; 2]>],
    ccw_loop: &[[f64; 2]],
) -> Option<BrepFaceModel> {
    let inter = if !is_convex_ccw(ccw_loop) && is_convex_ccw(outer) {
        clip_polygon_convex_or_bbox(ccw_loop, outer)
    } else {
        clip_polygon_convex_or_bbox(outer, ccw_loop)
    };
    if inter.len() < 3 || signed_area_2d(&inter).abs() <= AREA_TOL {
        return None;
    }
    Some(make_bspline_face(
        patch,
        &inter,
        &filter_holes_inside(holes, &inter),
    ))
}

fn build_outside_chained_faces(
    patch: &NurbsSurfacePatch,
    (outer, holes): LoopPair<'_>,
    (ccw, cw): (&[[f64; 2]], &[[f64; 2]]),
) -> Result<Vec<BrepFaceModel>, TrimExtendError> {
    if is_polygon_strictly_inside(ccw, outer) {
        let mut next_holes = holes.to_vec();
        next_holes.push(cw.to_vec());
        return Ok(vec![make_bspline_face(patch, outer, &next_holes)]);
    }
    let notched = subtract_notch_from_outer(outer, ccw);
    if notched.is_empty() {
        let msg = "chained UV trim loop discarded the entire face".into();
        return Err(TrimExtendError::NoIntersection(msg));
    }
    Ok(notched
        .into_iter()
        .map(|o| make_bspline_face(patch, &o, &filter_holes_inside(holes, &o)))
        .collect())
}
