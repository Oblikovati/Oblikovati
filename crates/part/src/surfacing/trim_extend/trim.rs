// SPDX-License-Identifier: GPL-2.0-only
//! NURBS surface trimming with explicit 2D UV pcurve loops (`KeepInside`, `KeepOutside`, `Divide`)
//! and non-destructive untrimming back to the natural domain (Milestone M49 P2, #4253).

use super::TrimExtendError;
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
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let natural_ccw = vec![
        [u_min, v_min],
        [u_max, v_min],
        [u_max, v_max],
        [u_min, v_max],
    ];

    let ccw_loop = orient_uv_polygon(&cleaned, true);
    let cw_loop = orient_uv_polygon(&cleaned, false);
    let bspline = patch.to_bspline_surface_model();

    let make_face = |loops: Vec<BrepLoopModel>| BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".to_string(),
            bspline: Some(bspline.clone()),
            ..Default::default()
        },
        loops,
        ..Default::default()
    };

    let (faces, shells) = match keep {
        TrimKeepRegion::KeepInside => (
            vec![make_face(vec![pcurve_loop_from_polygon(&ccw_loop)])],
            vec![BrepShellModel { faces: vec![0] }],
        ),
        TrimKeepRegion::KeepOutside => {
            let outside_faces = build_outside_faces(
                &natural_ccw,
                &ccw_loop,
                &cw_loop,
                is_strictly_interior(&cleaned, u_min, u_max, v_min, v_max),
                &make_face,
            )?;
            let shells = (0..outside_faces.len())
                .map(|i| BrepShellModel {
                    faces: vec![i as i32],
                })
                .collect();
            (outside_faces, shells)
        }
        TrimKeepRegion::Divide => {
            let mut all_faces = vec![make_face(vec![pcurve_loop_from_polygon(&ccw_loop)])];
            let outside_faces = build_outside_faces(
                &natural_ccw,
                &ccw_loop,
                &cw_loop,
                is_strictly_interior(&cleaned, u_min, u_max, v_min, v_max),
                &make_face,
            )?;
            all_faces.extend(outside_faces);
            let shells = (0..all_faces.len())
                .map(|i| BrepShellModel {
                    faces: vec![i as i32],
                })
                .collect();
            (all_faces, shells)
        }
    };

    Ok(BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells,
            wires: Vec::new(),
        }],
    })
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

/// Restore the full untrimmed natural domain of face `face_index` in an ADR-0044 `BrepBodyModel`
/// by removing its UV trim loops while preserving the underlying NURBS surface.
///
/// Example:
/// ```ignore
/// let restored = untrim_surface(&trimmed_body, 0)?;
/// assert!(restored.faces[0].loops.is_empty());
/// ```ignore
pub fn untrim_surface(
    body: &BrepBodyModel,
    face_index: usize,
) -> Result<BrepBodyModel, TrimExtendError> {
    untrim_surface_stages(body, face_index, UntrimStages::All)
}

/// Untrim face `face_index` according to `stages`: `UntrimStages::All` removes all trim loops,
/// while `UntrimStages::Last` pops only the most recent trim stage (`untrim-20`).
pub fn untrim_surface_stages(
    body: &BrepBodyModel,
    face_index: usize,
    stages: UntrimStages,
) -> Result<BrepBodyModel, TrimExtendError> {
    let face = body.faces.get(face_index).ok_or_else(|| {
        TrimExtendError::InvalidInput(format!(
            "face_index {face_index} out of range 0..{}",
            body.faces.len()
        ))
    })?;
    if face.surface.kind != "bspline" || face.surface.bspline.is_none() {
        return Err(TrimExtendError::InvalidInput(format!(
            "face[{face_index}] has surface kind {:?}, expected \"bspline\" with payload",
            face.surface.kind
        )));
    }
    let mut restored = body.clone();
    let loops = &mut restored.faces[face_index].loops;
    match stages {
        UntrimStages::All => loops.clear(),
        UntrimStages::Last => {
            if loops.len() > 2 {
                // Multi-stage hole trim: remove only the most recently added hole loop.
                loops.pop();
            } else {
                // Single-stage trim (1 outer loop or natural outer + 1 hole): restore untrimmed.
                loops.clear();
            }
        }
    }
    Ok(restored)
}

/// Append a subsequent interior hole UV trim loop onto an already-trimmed `BrepBodyModel` face,
/// recording a second sequential trim stage that can be popped individually with `UntrimStages::Last`.
pub fn append_trim_hole_uv_loop(
    body: &BrepBodyModel,
    face_index: usize,
    patch: &NurbsSurfacePatch,
    uv_loop: &[[f64; 2]],
) -> Result<BrepBodyModel, TrimExtendError> {
    let face = body.faces.get(face_index).ok_or_else(|| {
        TrimExtendError::InvalidInput(format!(
            "face_index {face_index} out of range 0..{}",
            body.faces.len()
        ))
    })?;
    if face.surface.kind != "bspline" || face.surface.bspline.is_none() {
        return Err(TrimExtendError::InvalidInput(format!(
            "face[{face_index}] has surface kind {:?}, expected \"bspline\" with payload",
            face.surface.kind
        )));
    }
    let cleaned = validate_and_normalize_uv_loop(patch, uv_loop)?;
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    ensure_strictly_interior(&cleaned, u_min, u_max, v_min, v_max)?;
    let cw_loop = orient_uv_polygon(&cleaned, false);
    let mut out = body.clone();
    if out.faces[face_index].loops.is_empty() {
        let natural_ccw = vec![
            [u_min, v_min],
            [u_max, v_min],
            [u_max, v_max],
            [u_min, v_max],
        ];
        out.faces[face_index]
            .loops
            .push(pcurve_loop_from_polygon(&natural_ccw));
    }
    out.faces[face_index]
        .loops
        .push(pcurve_loop_from_polygon(&cw_loop));
    Ok(out)
}

pub(super) fn validate_and_normalize_uv_loop(
    patch: &NurbsSurfacePatch,
    uv_loop: &[[f64; 2]],
) -> Result<Vec<[f64; 2]>, TrimExtendError> {
    if uv_loop.len() < 3 {
        return Err(TrimExtendError::InvalidInput(format!(
            "UV trim loop needs at least 3 vertices, got {}",
            uv_loop.len()
        )));
    }
    for (idx, &p) in uv_loop.iter().enumerate() {
        if !p[0].is_finite() || !p[1].is_finite() {
            return Err(TrimExtendError::InvalidInput(format!(
                "UV loop vertex[{idx}] {p:?} must be finite"
            )));
        }
    }
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let pts = clip_uv_polygon_to_domain(uv_loop, u_min, u_max, v_min, v_max);
    if pts.len() < 3 {
        return Err(TrimExtendError::InvalidInput(format!(
            "UV trim loop does not intersect patch domain [{u_min}, {u_max}] x [{v_min}, {v_max}] (clipped to {} vertices)",
            pts.len()
        )));
    }
    if signed_area_2d(&pts).abs() < AREA_EPS {
        return Err(TrimExtendError::InvalidInput(format!(
            "UV trim loop has zero enclosed area inside patch domain [{u_min}, {u_max}] x [{v_min}, {v_max}]"
        )));
    }
    Ok(pts)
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
        return Ok(vec![make_face(vec![
            pcurve_loop_from_polygon(natural_ccw),
            pcurve_loop_from_polygon(cw_loop),
        ])]);
    }
    let notched = subtract_notch_from_outer(natural_ccw, ccw_loop);
    if notched.is_empty() {
        return Err(TrimExtendError::NoIntersection(
            "UV trim loop covers the entire patch domain".into(),
        ));
    }
    Ok(notched
        .into_iter()
        .map(|outer| make_face(vec![pcurve_loop_from_polygon(&outer)]))
        .collect())
}

fn ensure_strictly_interior(
    pts: &[[f64; 2]],
    u_min: f64,
    u_max: f64,
    v_min: f64,
    v_max: f64,
) -> Result<(), TrimExtendError> {
    for (idx, p) in pts.iter().enumerate() {
        if p[0] <= u_min + DOMAIN_TOL
            || p[0] >= u_max - DOMAIN_TOL
            || p[1] <= v_min + DOMAIN_TOL
            || p[1] >= v_max - DOMAIN_TOL
        {
            return Err(TrimExtendError::InvalidInput(format!(
                "hole UV loop vertex[{idx}] {p:?} must lie strictly inside ({u_min}, {u_max}) x ({v_min}, {v_max})"
            )));
        }
    }
    Ok(())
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

pub(crate) fn pcurve_loop_from_polygon(pts: &[[f64; 2]]) -> BrepLoopModel {
    let n = pts.len();
    let mut uses = Vec::with_capacity(n);
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        uses.push(BrepEdgeUseModel {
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
        });
    }
    BrepLoopModel { uses }
}

/// Build an ADR-0044 `BrepBodyModel` from two complementary UV polygons produced by an open
/// splitting curve (`KeepInside` -> `loop_a`, `KeepOutside` -> `loop_b`, `Divide` -> both).
pub(crate) fn build_split_trimmed_body(
    patch: &NurbsSurfacePatch,
    loop_a: &[[f64; 2]],
    loop_b: &[[f64; 2]],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let clean_a = validate_and_normalize_uv_loop(patch, loop_a)?;
    let clean_b = validate_and_normalize_uv_loop(patch, loop_b)?;
    let ccw_a = orient_uv_polygon(&clean_a, true);
    let ccw_b = orient_uv_polygon(&clean_b, true);
    let bspline = patch.to_bspline_surface_model();

    let make_face = |loops: Vec<BrepLoopModel>| BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "bspline".to_string(),
            bspline: Some(bspline.clone()),
            ..Default::default()
        },
        loops,
        ..Default::default()
    };

    let (faces, shells) = match keep {
        TrimKeepRegion::KeepInside => (
            vec![make_face(vec![pcurve_loop_from_polygon(&ccw_a)])],
            vec![BrepShellModel { faces: vec![0] }],
        ),
        TrimKeepRegion::KeepOutside => (
            vec![make_face(vec![pcurve_loop_from_polygon(&ccw_b)])],
            vec![BrepShellModel { faces: vec![0] }],
        ),
        TrimKeepRegion::Divide => (
            vec![
                make_face(vec![pcurve_loop_from_polygon(&ccw_a)]),
                make_face(vec![pcurve_loop_from_polygon(&ccw_b)]),
            ],
            vec![
                BrepShellModel { faces: vec![0] },
                BrepShellModel { faces: vec![1] },
            ],
        ),
    };

    Ok(BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells,
            wires: Vec::new(),
        }],
    })
}
