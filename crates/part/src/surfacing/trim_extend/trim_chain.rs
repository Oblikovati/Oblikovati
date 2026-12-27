// SPDX-License-Identifier: GPL-2.0-only
//! Accumulating surface trims onto an already-trimmed ADR-0044 `BrepBodyModel` (CAR-02, #4253).

use super::TrimExtendError;
use super::cos::{hypot2, project_curve_onto_surface};
use super::cos_intersect::surface_plane_intersection_cos;
use super::trim::{
    TrimKeepRegion, orient_uv_polygon, pcurve_loop_from_polygon, signed_area_2d,
    trim_surface_with_uv_loop, validate_and_normalize_uv_loop,
};
use super::trim_3d::{trim_surface_by_3d_curve, trim_surface_by_plane};
use super::uv_notch::{is_polygon_strictly_inside, subtract_notch_from_outer};
use super::uv_poly::{
    DEDUP_TOL, bisect_crossing, clip_polygon_convex_or_bbox, filter_holes_inside,
    insert_cos_bridge, is_closed_uv_curve, is_convex_ccw, push_dedup, sample_cos_uv,
    subdivide_polygon,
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
    let mut out_faces = Vec::new();
    for face in &body.faces {
        let patch = face_patch(face)?;
        if face.loops.is_empty() {
            let trimmed = trim_surface_by_plane(&patch, plane_origin, n_unit, keep)?;
            out_faces.extend(trimmed.faces);
            continue;
        }
        let (outer, holes) = face_outer_and_holes(face, &patch);
        let cos_pts = surface_plane_intersection_cos(&patch, plane_origin, n_unit)
            .ok()
            .map(|cos| sample_cos_uv(&cos, &patch, 48));
        if cos_pts
            .as_ref()
            .is_some_and(|pts| is_closed_uv_curve(pts, &patch))
        {
            let pts = cos_pts.expect("checked");
            out_faces.extend(clip_face_with_closed_loop(
                &patch,
                &outer,
                &holes,
                &pts[..pts.len() - 1],
                keep,
            )?);
            continue;
        }
        let cos_slice = cos_pts.as_deref().unwrap_or(&[]);
        let sides: &[bool] = match keep {
            TrimKeepRegion::KeepInside => &[true],
            TrimKeepRegion::KeepOutside => &[false],
            TrimKeepRegion::Divide => &[true, false],
        };
        for &keep_inside in sides {
            if let Some(f) = clip_face_with_plane_halfspace(
                &patch,
                &outer,
                &holes,
                plane_origin,
                n_unit,
                keep_inside,
                cos_slice,
            ) {
                out_faces.push(f);
            }
        }
    }
    assemble_trimmed_faces(out_faces)
}

/// Accumulate a 2D UV loop trim onto an existing (possibly already-trimmed) `BrepBodyModel`.
pub fn trim_body_with_uv_loop(
    body: &BrepBodyModel,
    uv_loop: &[[f64; 2]],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let mut out_faces = Vec::new();
    for face in &body.faces {
        let patch = face_patch(face)?;
        if face.loops.is_empty() {
            let trimmed = trim_surface_with_uv_loop(&patch, uv_loop, keep)?;
            out_faces.extend(trimmed.faces);
            continue;
        }
        let (outer, holes) = face_outer_and_holes(face, &patch);
        out_faces.extend(clip_face_with_closed_loop(
            &patch, &outer, &holes, uv_loop, keep,
        )?);
    }
    assemble_trimmed_faces(out_faces)
}

/// Accumulate a 3D curve trim onto an existing (possibly already-trimmed) `BrepBodyModel`.
pub fn trim_body_by_3d_curve(
    body: &BrepBodyModel,
    curve_3d: &NurbsCurve3D,
    direction: Option<[f64; 3]>,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let mut out_faces = Vec::new();
    for face in &body.faces {
        let patch = face_patch(face)?;
        if face.loops.is_empty() {
            let trimmed = trim_surface_by_3d_curve(&patch, curve_3d, direction, keep)?;
            out_faces.extend(trimmed.faces);
            continue;
        }
        let cos = project_curve_onto_surface(curve_3d, &patch, direction)?;
        let uv_pts = sample_cos_uv(&cos, &patch, 48);
        let (outer, holes) = face_outer_and_holes(face, &patch);
        if is_closed_uv_curve(&uv_pts, &patch) {
            out_faces.extend(clip_face_with_closed_loop(
                &patch,
                &outer,
                &holes,
                &uv_pts[..uv_pts.len() - 1],
                keep,
            )?);
        } else {
            let split_body = trim_surface_by_3d_curve(&patch, curve_3d, direction, keep)?;
            for split_face in &split_body.faces {
                if let Some(split_outer) =
                    split_face.loops.first().and_then(extract_loop_uv_polygon)
                {
                    let clipped = clip_polygon_convex_or_bbox(&outer, &split_outer);
                    if clipped.len() >= 3 && signed_area_2d(&clipped).abs() > AREA_TOL {
                        let kept_holes = filter_holes_inside(&holes, &clipped);
                        out_faces.push(make_bspline_face(&patch, &clipped, &kept_holes));
                    }
                }
            }
        }
    }
    assemble_trimmed_faces(out_faces)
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
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let natural = vec![[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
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
    outer: &[[f64; 2]],
    holes: &[Vec<[f64; 2]>],
    origin: [f64; 3],
    n_unit: [f64; 3],
    keep_inside: bool,
    cos_pts: &[[f64; 2]],
) -> Option<BrepFaceModel> {
    let sign = if keep_inside { -1.0 } else { 1.0 };
    let eval_s = |uv: [f64; 2]| -> f64 {
        let p = patch.eval(uv[0], uv[1]);
        sign * vec3::dot(vec3::sub(p, origin), n_unit)
    };
    let subdivided = subdivide_polygon(outer, patch);
    let vals: Vec<f64> = subdivided.iter().map(|&p| eval_s(p)).collect();
    let max_s = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min_s = vals.iter().copied().fold(f64::INFINITY, f64::min);
    if max_s <= PLANE_EPS {
        return None;
    }
    if min_s >= -PLANE_EPS {
        return Some(make_bspline_face(patch, outer, holes));
    }

    let n = subdivided.len();
    let mut clipped: Vec<[f64; 2]> = Vec::with_capacity(n + cos_pts.len());
    let mut pending_exit: Option<[f64; 2]> = None;
    for i in 0..n {
        let a = subdivided[i];
        let b = subdivided[(i + 1) % n];
        let sa = vals[i];
        let sb = vals[(i + 1) % n];
        if sa >= 0.0 {
            push_dedup(&mut clipped, a);
        }
        if (sa > 0.0 && sb < 0.0) || (sa < 0.0 && sb > 0.0) {
            let x = bisect_crossing(a, b, sa, &eval_s);
            if sa > 0.0 {
                push_dedup(&mut clipped, x);
                pending_exit = Some(x);
            } else {
                if let Some(exit_pt) = pending_exit.take() {
                    insert_cos_bridge(&mut clipped, exit_pt, x, outer, cos_pts);
                }
                push_dedup(&mut clipped, x);
            }
        }
    }
    if let Some(exit_pt) = pending_exit.take()
        && let Some(&first_pt) = clipped.first()
    {
        insert_cos_bridge(&mut clipped, exit_pt, first_pt, outer, cos_pts);
    }
    if clipped.len() >= 2 && hypot2(clipped[0], *clipped.last().expect("non-empty")) <= DEDUP_TOL {
        clipped.pop();
    }
    if clipped.len() < 3 || signed_area_2d(&clipped).abs() <= AREA_TOL {
        return None;
    }
    let kept_holes = filter_holes_inside(holes, &clipped);
    Some(make_bspline_face(patch, &clipped, &kept_holes))
}

fn clip_face_with_closed_loop(
    patch: &NurbsSurfacePatch,
    outer: &[[f64; 2]],
    holes: &[Vec<[f64; 2]>],
    uv_loop: &[[f64; 2]],
    keep: TrimKeepRegion,
) -> Result<Vec<BrepFaceModel>, TrimExtendError> {
    let cleaned = validate_and_normalize_uv_loop(patch, uv_loop)?;
    let ccw_loop = orient_uv_polygon(&cleaned, true);
    let cw_loop = orient_uv_polygon(&cleaned, false);
    let mut faces = Vec::new();
    let build_inside = || -> Option<BrepFaceModel> {
        let inter = if is_convex_ccw(&ccw_loop) {
            clip_polygon_convex_or_bbox(outer, &ccw_loop)
        } else if is_convex_ccw(outer) {
            clip_polygon_convex_or_bbox(&ccw_loop, outer)
        } else {
            clip_polygon_convex_or_bbox(outer, &ccw_loop)
        };
        if inter.len() >= 3 && signed_area_2d(&inter).abs() > AREA_TOL {
            let kept_holes = filter_holes_inside(holes, &inter);
            Some(make_bspline_face(patch, &inter, &kept_holes))
        } else {
            None
        }
    };
    let build_outside = || -> Result<Vec<BrepFaceModel>, TrimExtendError> {
        if is_polygon_strictly_inside(&ccw_loop, outer) {
            let mut next_holes = holes.to_vec();
            next_holes.push(cw_loop.clone());
            return Ok(vec![make_bspline_face(patch, outer, &next_holes)]);
        }
        let notched = subtract_notch_from_outer(outer, &ccw_loop);
        if notched.is_empty() {
            return Err(TrimExtendError::NoIntersection(
                "chained UV trim loop discarded the entire face".into(),
            ));
        }
        Ok(notched
            .into_iter()
            .map(|new_outer| {
                let kept_holes = filter_holes_inside(holes, &new_outer);
                make_bspline_face(patch, &new_outer, &kept_holes)
            })
            .collect())
    };
    match keep {
        TrimKeepRegion::KeepInside => {
            if let Some(f) = build_inside() {
                faces.push(f);
            }
        }
        TrimKeepRegion::KeepOutside => faces.extend(build_outside()?),
        TrimKeepRegion::Divide => {
            if let Some(f) = build_inside() {
                faces.push(f);
            }
            faces.extend(build_outside()?);
        }
    }
    Ok(faces)
}
