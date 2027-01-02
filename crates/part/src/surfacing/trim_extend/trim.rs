// SPDX-License-Identifier: GPL-2.0-only
//! NURBS surface trimming with explicit 2D UV pcurve loops (`KeepInside`, `KeepOutside`, `Divide`)
//! and non-destructive untrimming back to the natural domain (Milestone M49 P2, #4253).

use super::TrimExtendError;
use super::straight_runs::without_straight_points;
use super::uv_notch::subtract_notch_from_outer;
use super::uv_poly::clip_uv_polygon_to_domain;
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel, BrepLumpModel, BrepShellModel,
    BrepSurfaceModel, BsplineCurve2dModel, BsplinePoint2,
};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use serde::{Deserialize, Serialize};

const DOMAIN_TOL: f64 = 1e-9;
const AREA_EPS: f64 = 1e-12;

/// Which region(s) of a NURBS surface to retain when trimming with a closed UV loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrimKeepRegion {
    /// Keep only the interior enclosed by the UV trim loop.
    KeepInside,
    /// Keep the outer natural domain with the UV trim loop punched as an inner hole.
    KeepOutside,
    /// Divide the surface into two faces: `[0]` inside the loop and `[1]` outside with a hole.
    Divide,
}

/// Trim a NURBS surface patch using a closed 2D UV polygon loop (`uv_loop`) and produce an
/// ADR-0044 `BrepBodyModel` with explicit 2D UV `pcurve` loop orientation.
///
/// Example:
/// ```ignore
/// let body = trim_surface_with_uv_loop(
///     &patch,
///     &[[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
///     TrimKeepRegion::KeepInside,
/// )?;
/// ```ignore
pub fn trim_surface_with_uv_loop(
    patch: &NurbsSurfacePatch,
    uv_loop: &[[f64; 2]],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let cleaned = validate_and_normalize_uv_loop(patch, uv_loop)?;
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let natural_ccw = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    let (ccw, cw) = (
        orient_uv_polygon(&cleaned, true),
        orient_uv_polygon(&cleaned, false),
    );
    let bspline = patch.to_bspline_surface_model();
    let interior = is_strictly_interior(&cleaned, u0, u1, v0, v1);
    let make_face = |loops| bspline_face_with_loops(&bspline, loops);
    let faces = collect_trim_faces(keep, &natural_ccw, (&ccw, &cw), interior, &make_face)?;
    Ok(sheet_body_from_faces(faces))
}

/// The boundary and the holes of one face, as polygons in the parameters of its surface.
pub(crate) struct UvRegion {
    pub(crate) outer: Vec<[f64; 2]>,
    pub(crate) holes: Vec<Vec<[f64; 2]>>,
}

/// One face of `patch` for each region.
pub(crate) fn trim_surface_to_regions(
    patch: &NurbsSurfacePatch,
    regions: &[UvRegion],
) -> Result<BrepBodyModel, TrimExtendError> {
    let bspline = patch.to_bspline_surface_model();
    let mut faces = Vec::with_capacity(regions.len());
    for region in regions {
        let holes = region
            .holes
            .iter()
            .map(|hole| trim_loop(patch, hole, false));
        let loops = std::iter::once(trim_loop(patch, &region.outer, true)).chain(holes);
        let loops = loops.collect::<Result<_, _>>()?;
        faces.push(bspline_face_with_loops(&bspline, loops));
    }
    Ok(sheet_body_from_faces(faces))
}

fn trim_loop(
    patch: &NurbsSurfacePatch,
    polygon: &[[f64; 2]],
    is_outer: bool,
) -> Result<BrepLoopModel, TrimExtendError> {
    let cleaned = validate_and_normalize_uv_loop(patch, polygon)?;
    let oriented = orient_uv_polygon(&cleaned, is_outer);
    Ok(pcurve_loop_from_polygon(&oriented))
}

fn collect_trim_faces<F: Fn(Vec<BrepLoopModel>) -> BrepFaceModel>(
    keep: TrimKeepRegion,
    nat: &[[f64; 2]],
    (ccw, cw): (&[[f64; 2]], &[[f64; 2]]),
    interior: bool,
    make: &F,
) -> Result<Vec<BrepFaceModel>, TrimExtendError> {
    let mut all = Vec::new();
    if matches!(keep, TrimKeepRegion::KeepInside | TrimKeepRegion::Divide) {
        all.push(make(vec![pcurve_loop_from_polygon(ccw)]));
    }
    if matches!(keep, TrimKeepRegion::KeepOutside | TrimKeepRegion::Divide) {
        all.extend(build_outside_faces(nat, ccw, cw, interior, make)?);
    }
    Ok(all)
}

pub(super) fn bspline_face_with_loops(
    bspline: &crate::feature::non_parametric_base::BsplineSurfaceModel,
    loops: Vec<BrepLoopModel>,
) -> BrepFaceModel {
    BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".to_string(),
            bspline: Some(bspline.clone()),
            ..Default::default()
        },
        loops,
        trim_stages: BrepFaceModel::default().stages_after_trim(),
        ..Default::default()
    }
}

pub(super) fn sheet_body_from_faces(faces: Vec<BrepFaceModel>) -> BrepBodyModel {
    let shells = (0..faces.len())
        .map(|i| BrepShellModel {
            faces: vec![i as i32],
        })
        .collect();
    BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells,
            wires: Vec::new(),
        }],
    }
}

/// Which trim stages to undo during an untrim operation (`untrim-02`, `untrim-20`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UntrimStages {
    /// Remove only the most recent trim stage, preserving earlier trims.
    #[default]
    Last,
    /// Remove all trim stages and restore the full natural UV domain.
    All,
}

/// Untrim face `face_index` according to `stages`, and keep its NURBS surface: `UntrimStages::All`
/// restores the full natural domain, and `UntrimStages::Last` restores the boundary before the
/// newest trim (`untrim-20`). A face without a record of its trims refuses `Last`.
///
/// Example: `untrim_surface_stages(&body, 0, UntrimStages::Last)?;`
pub fn untrim_surface_stages(
    body: &BrepBodyModel,
    face_index: usize,
    stages: UntrimStages,
) -> Result<BrepBodyModel, TrimExtendError> {
    require_nurbs_face(body, face_index)?;
    let mut restored = body.clone();
    let face = &mut restored.faces[face_index];
    match stages {
        UntrimStages::Last => restore_last_stage(face, face_index)?,
        UntrimStages::All => {
            face.loops.clear();
            face.trim_stages.clear();
        }
    }
    Ok(restored)
}

fn require_nurbs_face(body: &BrepBodyModel, face_index: usize) -> Result<(), TrimExtendError> {
    let face = body.faces.get(face_index).ok_or_else(|| {
        let len = body.faces.len();
        TrimExtendError::InvalidInput(format!("face_index {face_index} out of range 0..{len}"))
    })?;
    if face.surface.kind != "bspline" || face.surface.bspline.is_none() {
        let kind = &face.surface.kind;
        let msg = format!(
            "face[{face_index}] has surface kind {kind:?}, expected \"bspline\" with payload"
        );
        return Err(TrimExtendError::InvalidInput(msg));
    }
    Ok(())
}

fn restore_last_stage(face: &mut BrepFaceModel, face_index: usize) -> Result<(), TrimExtendError> {
    let count = face.loops.len();
    let before = face.trim_stages.pop().ok_or_else(|| {
        TrimExtendError::InvalidInput(format!(
            "face[{face_index}] has {count} trim loops and no record of its trims, expected one \
             trim stage or more: remove all trims"
        ))
    })?;
    face.loops = before.loops;
    Ok(())
}

pub(super) fn validate_and_normalize_uv_loop(
    patch: &NurbsSurfacePatch,
    uv_loop: &[[f64; 2]],
) -> Result<Vec<[f64; 2]>, TrimExtendError> {
    check_uv_loop_vertices(uv_loop)?;
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let pts = clip_uv_polygon_to_domain(uv_loop, u0, u1, v0, v1);
    if pts.len() < 3 {
        let n = pts.len();
        return Err(TrimExtendError::InvalidInput(format!(
            "UV trim loop does not intersect patch domain [{u0}, {u1}] x [{v0}, {v1}] (clipped to {n} vertices)"
        )));
    }
    if signed_area_2d(&pts).abs() < AREA_EPS {
        return Err(TrimExtendError::InvalidInput(format!(
            "UV trim loop has zero enclosed area inside patch domain [{u0}, {u1}] x [{v0}, {v1}]"
        )));
    }
    Ok(pts)
}

fn check_uv_loop_vertices(uv_loop: &[[f64; 2]]) -> Result<(), TrimExtendError> {
    if uv_loop.len() < 3 {
        let msg = format!(
            "UV trim loop needs at least 3 vertices, got {}",
            uv_loop.len()
        );
        return Err(TrimExtendError::InvalidInput(msg));
    }
    for (idx, &p) in uv_loop.iter().enumerate() {
        if !p[0].is_finite() || !p[1].is_finite() {
            let msg = format!("UV loop vertex[{idx}] {p:?} must be finite");
            return Err(TrimExtendError::InvalidInput(msg));
        }
    }
    Ok(())
}

fn is_strictly_interior(pts: &[[f64; 2]], u_min: f64, u_max: f64, v_min: f64, v_max: f64) -> bool {
    pts.iter().all(|p| {
        p[0] > u_min + DOMAIN_TOL
            && p[0] < u_max - DOMAIN_TOL
            && p[1] > v_min + DOMAIN_TOL
            && p[1] < v_max - DOMAIN_TOL
    })
}

fn build_outside_faces<F: Fn(Vec<BrepLoopModel>) -> BrepFaceModel>(
    natural_ccw: &[[f64; 2]],
    ccw_loop: &[[f64; 2]],
    cw_loop: &[[f64; 2]],
    strictly_interior: bool,
    make_face: &F,
) -> Result<Vec<BrepFaceModel>, TrimExtendError> {
    if strictly_interior {
        let loops = vec![
            pcurve_loop_from_polygon(natural_ccw),
            pcurve_loop_from_polygon(cw_loop),
        ];
        return Ok(vec![make_face(loops)]);
    }
    notched_outside_faces(natural_ccw, ccw_loop, make_face)
}

fn notched_outside_faces<F: Fn(Vec<BrepLoopModel>) -> BrepFaceModel>(
    natural_ccw: &[[f64; 2]],
    ccw_loop: &[[f64; 2]],
    make_face: &F,
) -> Result<Vec<BrepFaceModel>, TrimExtendError> {
    let notched = subtract_notch_from_outer(natural_ccw, ccw_loop);
    if notched.is_empty() {
        return Err(TrimExtendError::NoIntersection(
            "UV trim loop covers the entire patch domain".into(),
        ));
    }
    Ok(notched
        .into_iter()
        .map(|o| make_face(vec![pcurve_loop_from_polygon(&o)]))
        .collect())
}

/// Signed area of a 2D polygon (> 0 for CCW, < 0 for CW).
pub(crate) fn signed_area_2d(pts: &[[f64; 2]]) -> f64 {
    let n = pts.len();
    let mut sum = 0.0;
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    0.5 * sum
}

pub(crate) fn orient_uv_polygon(pts: &[[f64; 2]], want_ccw: bool) -> Vec<[f64; 2]> {
    let is_ccw = signed_area_2d(pts) > 0.0;
    let mut out = pts.to_vec();
    if is_ccw != want_ccw {
        out.reverse();
    }
    out
}

pub(crate) fn pcurve_loop_from_polygon(polygon: &[[f64; 2]]) -> BrepLoopModel {
    let pts = without_straight_points(polygon);
    let n = pts.len();
    let uses = (0..n)
        .map(|i| linear_pcurve_use(pts[i], pts[(i + 1) % n]))
        .collect();
    BrepLoopModel { uses }
}

pub(super) fn linear_pcurve_use(a: [f64; 2], b: [f64; 2]) -> BrepEdgeUseModel {
    BrepEdgeUseModel {
        edge: 0,
        opposed: false,
        pcurve: Some(BsplineCurve2dModel {
            degree: 1,
            poles: vec![
                BsplinePoint2 { x: a[0], y: a[1] },
                BsplinePoint2 { x: b[0], y: b[1] },
            ],
            weights: None,
            knots: vec![0.0, 0.0, 1.0, 1.0],
            periodic: false,
        }),
    }
}

/// Build an ADR-0044 `BrepBodyModel` from two complementary UV polygons produced by an open
/// splitting curve (`KeepInside` -> `loop_a`, `KeepOutside` -> `loop_b`, `Divide` -> both).
pub(crate) fn build_split_trimmed_body(
    patch: &NurbsSurfacePatch,
    loop_a: &[[f64; 2]],
    loop_b: &[[f64; 2]],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let ccw_a = orient_uv_polygon(&validate_and_normalize_uv_loop(patch, loop_a)?, true);
    let ccw_b = orient_uv_polygon(&validate_and_normalize_uv_loop(patch, loop_b)?, true);
    let bspline = patch.to_bspline_surface_model();
    let face =
        |pts: &[[f64; 2]]| bspline_face_with_loops(&bspline, vec![pcurve_loop_from_polygon(pts)]);
    let faces = match keep {
        TrimKeepRegion::KeepInside => vec![face(&ccw_a)],
        TrimKeepRegion::KeepOutside => vec![face(&ccw_b)],
        TrimKeepRegion::Divide => vec![face(&ccw_a), face(&ccw_b)],
    };
    Ok(sheet_body_from_faces(faces))
}
