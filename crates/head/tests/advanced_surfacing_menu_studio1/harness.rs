// SPDX-License-Identifier: GPL-2.0-only
//! Shared DesktopOwner, geometry, viewport, and camera helpers for M49 Wave 11-C
//! Studio Menu (Part 1) BDD scenarios (#4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_api::types::ProjectionTypeEnum;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_session::files::FileWorkspace;
use oblikovati_viewport::{ViewportScene, ViewportTriangle};
use std::path::PathBuf;

#[derive(Clone, Default)]
pub(super) struct MenuStudioTestWake;

impl DispatchWakeup for MenuStudioTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type MenuStudioOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    MenuStudioTestWake,
>;

pub(super) fn new_part_owner() -> (MenuStudioOwner, MemoryDocumentFiles) {
    let observations = DesktopObservations::default();
    let files = MemoryDocumentFiles::default();
    let workspace = FileWorkspace::new(observations.clone(), files.clone());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        MenuStudioTestWake,
        DesktopDispatchOptions::default(),
    );
    owner
        .create_part_document()
        .expect("create active part document");
    (owner, files)
}

pub(super) fn bdd_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let p = PathBuf::from(root);
        assert!(p.is_dir(), "OBK_BDD_ROOT does not exist: {}", p.display());
        return Some(p);
    }
    let fallback = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios");
    fallback.is_dir().then_some(fallback)
}

pub(super) fn resolve_feature_path(rel_feature: &str) -> Option<PathBuf> {
    let root = bdd_root()?;
    let path = root.join(rel_feature);
    if std::env::var_os("OBK_BDD_ROOT").is_some() {
        assert!(
            path.is_file(),
            "OBK_BDD_ROOT is set, but {} does not exist",
            path.display()
        );
    }
    path.is_file().then_some(path)
}

/// Construct a smooth bicubic NURBS patch over `[0..10] x [0..10]` cm with crown offset.
pub(super) fn default_bicubic_patch(z_offset_cm: f64) -> NurbsSurfacePatch {
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let x = (iu as f64) * (10.0 / 3.0);
            let y = (iv as f64) * (10.0 / 3.0);
            let crown = if (1..=2).contains(&iu) && (1..=2).contains(&iv) {
                0.8
            } else {
                0.0
            };
            row.push([x, y, z_offset_cm + crown]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid bicubic patch")
}

/// Construct a cubic NURBS curve of exact length `length_mm` along the X axis (in cm).
pub(super) fn straight_nurbs_curve_mm(length_mm: f64, y_cm: f64, z_cm: f64) -> NurbsCurve3D {
    let len_cm = length_mm * 0.1;
    let pts = vec![
        [0.0, y_cm, z_cm],
        [len_cm / 3.0, y_cm, z_cm],
        [2.0 * len_cm / 3.0, y_cm, z_cm],
        [len_cm, y_cm, z_cm],
    ];
    NurbsCurve3D::from_explicit(
        3,
        pts,
        Some(vec![1.0, 1.0, 1.0, 1.0]),
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
    )
    .expect("valid straight cubic NURBS curve")
}

/// Compute axis-aligned bounding box `[min, max]` (in cm) of a `NurbsSurfacePatch`.
pub(super) fn patch_bbox_cm(patch: &NurbsSurfacePatch, grid: usize) -> ([f64; 3], [f64; 3]) {
    let n = grid.max(4);
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for iu in 0..n {
        let u = u0 + (iu as f64 / (n - 1) as f64) * (u1 - u0);
        for iv in 0..n {
            let v = v0 + (iv as f64 / (n - 1) as f64) * (v1 - v0);
            let p = patch.eval(u, v);
            for a in 0..3 {
                min[a] = min[a].min(p[a]);
                max[a] = max[a].max(p[a]);
            }
        }
    }
    (min, max)
}

/// Tessellate a `NurbsSurfacePatch` on a `grid x grid` UV mesh into a `ViewportScene`.
pub(super) fn tessellate_patch_to_scene(
    patch: &NurbsSurfacePatch,
    grid: usize,
    color: [f32; 4],
) -> ViewportScene {
    let n = grid.max(4);
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let mut pts = vec![vec![[0.0f32; 3]; n]; n];
    for (iu, row) in pts.iter_mut().enumerate() {
        let u = u0 + (iu as f64 / (n - 1) as f64) * (u1 - u0);
        for (iv, slot) in row.iter_mut().enumerate() {
            let v = v0 + (iv as f64 / (n - 1) as f64) * (v1 - v0);
            let p = patch.eval(u, v);
            *slot = [p[0] as f32, p[1] as f32, p[2] as f32];
        }
    }
    let mut triangles = Vec::with_capacity(2 * (n - 1) * (n - 1));
    for iu in 0..(n - 1) {
        for iv in 0..(n - 1) {
            let p00 = pts[iu][iv];
            let p10 = pts[iu + 1][iv];
            let p11 = pts[iu + 1][iv + 1];
            let p01 = pts[iu][iv + 1];
            triangles.push(ViewportTriangle {
                positions: [p00, p10, p11],
                normals: None,
                color,
                face_index: Some(0),
            });
            triangles.push(ViewportTriangle {
                positions: [p00, p11, p01],
                normals: None,
                color,
                face_index: Some(0),
            });
        }
    }
    ViewportScene {
        background: [0.15, 0.16, 0.18],
        triangles,
    }
}

/// Build a validated orthographic or perspective `NamedViewCamera` for standard Studio views.
pub(super) fn studio_view_camera(kind: &str) -> NamedViewCamera {
    let cam = match kind {
        "Top" => NamedViewCamera {
            eye: [0.0, 0.0, 20.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            fov: 35.0,
            projection: ProjectionTypeEnum(86274),
        },
        "Front" => NamedViewCamera {
            eye: [0.0, -20.0, 0.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            fov: 35.0,
            projection: ProjectionTypeEnum(86274),
        },
        "Right" | "Side" => NamedViewCamera {
            eye: [20.0, 0.0, 0.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            fov: 35.0,
            projection: ProjectionTypeEnum(86274),
        },
        _ => NamedViewCamera {
            eye: [14.0, -14.0, 10.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            fov: 45.0,
            projection: ProjectionTypeEnum(86273),
        },
    };
    cam.validate().expect("valid studio view camera");
    cam
}
