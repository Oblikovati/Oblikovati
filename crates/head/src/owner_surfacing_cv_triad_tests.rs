// SPDX-License-Identifier: GPL-2.0-only
//! Focused `DesktopOwner` unit tests for Wave 5 interactive 3D CV Micro-Triad (`U/V/N` + `X/Y/Z`),
//! live Curve & Surface CV dragging with Undo/Redo, and Curve Endpoint Snapping (#4249, #4250, #4255).

use super::*;
use crate::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacePrimitiveKind};
use oblikovati_model::{
    feature::part::PartFeatureDefinition,
    feature::surfacing_feature::SurfacingOperation,
    identity::{DocumentGuid, GuidSource, IdentityTransitionError},
    sketch::{Sketch2D, SketchPlane},
};
use oblikovati_persistence::{
    atomic::{AtomicFiles, StagedFile},
    file_access::DocumentFiles,
    load::PackageFileReader,
};
use oblikovati_session::files::FileWorkspace;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Default)]
struct FakeFiles;
struct FakeStage;
impl PackageFileReader for FakeFiles {
    fn read(&mut self, path: &Path) -> io::Result<Vec<u8>> {
        Err(io::Error::new(io::ErrorKind::NotFound, format!("{path:?}")))
    }
}
impl DocumentFiles for FakeFiles {
    fn canonical_path(&mut self, path: &Path) -> io::Result<PathBuf> {
        Ok(path.into())
    }
    fn save_path(&mut self, path: &Path) -> io::Result<PathBuf> {
        Ok(path.into())
    }
}
impl StagedFile for FakeStage {
    fn write_contents(&mut self, _: &[u8]) -> io::Result<()> {
        Ok(())
    }
    fn synchronize(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn commit(self, _: &Path) -> io::Result<()> {
        Ok(())
    }
}
impl AtomicFiles for FakeFiles {
    type Stage = FakeStage;
    fn stage(&mut self, _: &Path) -> io::Result<FakeStage> {
        Ok(FakeStage)
    }
}

struct FakeGuids(u64);
impl GuidSource for FakeGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

#[derive(Clone)]
struct FakeWake;
impl DispatchWakeup for FakeWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

type TestOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    FakeFiles,
    FakeGuids,
    DesktopObservations,
    FakeWake,
>;

fn new_part_owner() -> (TestOwner, u64) {
    let obs = DesktopObservations::default();
    let ws = FileWorkspace::new(obs.clone(), FakeFiles);
    let mut owner = DesktopOwner::new(
        ws,
        FakeGuids(0),
        obs,
        "test".into(),
        FakeWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().expect("new part");
    let doc = owner.files.workspace().active_document().expect("doc");
    (owner, doc)
}

fn add_cv_curve(owner: &mut TestOwner, pts: &[[f64; 3]]) {
    owner
        .advanced_surfacing_action(Act::CreateCvCurve)
        .expect("create cv curve");
    for &[x, y, z] in pts {
        owner
            .advanced_surfacing_action(Act::AddCurvePointCoordinate {
                x,
                y,
                z,
                relative: false,
            })
            .expect("add point");
    }
    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .expect("accept cv curve");
}

fn has_all_triad_axes(scene: &oblikovati_viewport::ViewportScene) -> bool {
    let has = |color: [f32; 4]| scene.triangles.iter().any(|t| t.color == color);
    has(SURFACING_CV_TRIAD_U_COLOR)
        && has(SURFACING_CV_TRIAD_V_COLOR)
        && has(SURFACING_CV_TRIAD_N_COLOR)
        && has(SURFACING_CV_TRIAD_ANCHOR_COLOR)
}

#[test]
fn cv_micro_triad_emits_on_curve_and_drag_updates_in_place_with_axis_lock_and_undo_redo() {
    let (mut owner, doc) = new_part_owner();
    add_cv_curve(
        &mut owner,
        &[
            [0.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
            [4.0, 1.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
    );

    owner
        .advanced_surfacing_action(Act::StartEditCvs)
        .expect("start edit cvs");
    owner
        .advanced_surfacing_action(Act::AddSurfacingPickCandidate("curve:CvCurve1".into()))
        .expect("pick curve");
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "u_index".into(),
            value: 1.0,
        })
        .expect("select cv 1");

    let update = owner.take_scene().expect("take scene").expect("scene");
    assert!(
        has_all_triad_axes(&update.scene),
        "Edit CVs must emit visible 3D CV Micro-Triad (U/X, V/Y, N/Z + anchor)"
    );

    // Axis-locked drag along Y (axis_lock = Some(1)): X and Z components must be filtered out.
    owner
        .advanced_surfacing_action(Act::DragSelectedCv {
            delta_world: [9.0, 1.5, -4.0],
            axis_lock: Some(1),
        })
        .expect("drag curve CV with Y axis lock");
    assert_eq!(
        owner.active_surfacing_tool(),
        Some(GuiSurfacingToolKind::EditCvs),
        "Edit CVs must stay open during interactive CV drag"
    );

    let read_cv1 = |owner: &TestOwner| -> [f64; 3] {
        let s = owner.files.workspace().session(doc).expect("session");
        let PartFeatureDefinition::Surfacing(def) =
            s.snapshot().work_geometry.features()[0].definition()
        else {
            panic!("expected CvCurve1");
        };
        let SurfacingOperation::Curve3D { curve, .. } = def.operation() else {
            panic!("expected Curve3D");
        };
        curve.control_points[1]
    };

    let after_drag = read_cv1(&owner);
    assert!((after_drag[0] - 2.0).abs() < 1e-9);
    assert!((after_drag[1] - 2.5).abs() < 1e-9);
    assert!((after_drag[2] - 0.0).abs() < 1e-9);

    // Pointer ray drag hook moves the CV further along X.
    owner
        .drag_surfacing_cv_by_ray(
            doc,
            [[2.0, 2.5, 10.0], [0.0, 0.0, -1.0]],
            [[2.75, 2.5, 10.0], [0.0, 0.0, -1.0]],
            Some(0),
        )
        .expect("pointer ray drag");
    let after_ray = read_cv1(&owner);
    assert!((after_ray[0] - 2.75).abs() < 1e-9);
    assert!((after_ray[1] - 2.5).abs() < 1e-9);

    // Clean Undo / Redo.
    owner
        .files
        .commands(doc)
        .expect("cmds")
        .undo()
        .expect("undo ray");
    assert!((read_cv1(&owner)[0] - 2.0).abs() < 1e-9);
    owner
        .files
        .commands(doc)
        .expect("cmds")
        .undo()
        .expect("undo axis");
    assert!((read_cv1(&owner)[1] - 1.0).abs() < 1e-9);
    owner
        .files
        .commands(doc)
        .expect("cmds")
        .redo()
        .expect("redo axis");
    assert!((read_cv1(&owner)[1] - 2.5).abs() < 1e-9);
}

#[test]
fn cv_micro_triad_and_drag_sculpt_surface_in_local_uvn_with_undo_redo() {
    let (mut owner, doc) = new_part_owner();
    owner
        .advanced_surfacing_action(Act::CreateSurfacePrimitiveKind(
            GuiSurfacePrimitiveKind::Plane,
        ))
        .expect("stage plane");
    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .expect("commit plane");

    owner
        .advanced_surfacing_action(Act::ToggleLocalAxes)
        .expect("enable local UVN axes");
    owner
        .advanced_surfacing_action(Act::StartEditCvs)
        .expect("start edit cvs");
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "u_index".into(),
            value: 1.0,
        })
        .expect("u_index=1");
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "v_index".into(),
            value: 1.0,
        })
        .expect("v_index=1");

    let scene_update = owner.take_scene().expect("take scene").expect("scene");
    assert!(
        has_all_triad_axes(&scene_update.scene),
        "Surface Edit CVs must emit 3D UVN CV Micro-Triad"
    );

    // Drag along N axis (axis_lock = Some(2)) by +0.8 cm in Z.
    owner
        .advanced_surfacing_action(Act::DragSelectedCv {
            delta_world: [0.3, -0.4, 0.8],
            axis_lock: Some(2),
        })
        .expect("drag surface CV along N");

    {
        let s = owner.files.workspace().session(doc).expect("session");
        let feats = s.snapshot().work_geometry.features();
        assert_eq!(
            feats.len(),
            2,
            "expected committed non-destructive CvSculpt"
        );
        let PartFeatureDefinition::Surfacing(def) = feats[1].definition() else {
            panic!("expected CvSculpt feature");
        };
        let SurfacingOperation::CvSculpt { offsets, .. } = def.operation() else {
            panic!("expected CvSculpt operation");
        };
        assert_eq!(offsets.len(), 1);
        assert_eq!((offsets[0].u_index, offsets[0].v_index), (1, 1));
        assert!((offsets[0].delta_uvn[2].abs() - 0.8).abs() < 1e-6);
    }

    owner
        .files
        .commands(doc)
        .expect("cmds")
        .undo()
        .expect("undo sculpt");
    assert_eq!(
        owner
            .files
            .workspace()
            .session(doc)
            .expect("session")
            .snapshot()
            .work_geometry
            .features()
            .len(),
        1
    );
    owner
        .files
        .commands(doc)
        .expect("cmds")
        .redo()
        .expect("redo sculpt");
    assert_eq!(
        owner
            .files
            .workspace()
            .session(doc)
            .expect("session")
            .snapshot()
            .work_geometry
            .features()
            .len(),
        2
    );
}

#[test]
fn curve_endpoint_snapping_snaps_near_curve_and_sketch_endpoints_with_feedback() {
    let (mut owner, doc) = new_part_owner();
    // 1) Existing Curve3D ending at (6.0, 0.0, 0.0).
    add_cv_curve(
        &mut owner,
        &[[0.0, 0.0, 0.0], [3.0, 1.5, 0.0], [6.0, 0.0, 0.0]],
    );
    // 2) Existing Sketch1 with point at (12.0, 4.0, 0.0).
    owner
        .files
        .commands(doc)
        .expect("cmds")
        .run("Add Sketch1", |snap, ids| {
            let sid = ids
                .allocate_sketch()
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            let p0 = ids
                .allocate_sketch_entity()
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            let mut geom = Sketch2D::default();
            geom.add_point(p0, [12.0, 4.0])
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            snap.sketches
                .add(sid, "Sketch1", SketchPlane::xy(), geom)
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            Ok::<_, oblikovati_api::Error>(sid)
        })
        .expect("add sketch");

    // Start Edit-Point Curve and pick near CvCurve1 End (within 0.25 cm snap tol).
    owner
        .advanced_surfacing_action(Act::CreateEditPointCurve)
        .expect("start edit-point curve");
    owner
        .pick_surfacing_curve_point(doc, [[6.08, -0.06, 10.0], [0.0, 0.0, -1.0]])
        .expect("viewport ray pick near curve end");
    let snap_state = owner.gui_advanced_surfacing_state();
    assert_eq!(snap_state.last_snap_label.as_deref(), Some("CvCurve1 End"));

    // Add a far middle point (no snap -> last_snap_label clears).
    owner
        .advanced_surfacing_action(Act::AddCurvePointCoordinate {
            x: 9.0,
            y: 2.0,
            z: 0.0,
            relative: false,
        })
        .expect("add mid point");
    assert_eq!(owner.gui_advanced_surfacing_state().last_snap_label, None);

    // Add a typed point near Sketch1 Pt1 -> snaps to exact (12.0, 4.0, 0.0).
    owner
        .advanced_surfacing_action(Act::AddCurvePointCoordinate {
            x: 11.92,
            y: 4.07,
            z: 0.0,
            relative: false,
        })
        .expect("add near sketch endpoint");
    assert_eq!(
        owner
            .gui_advanced_surfacing_state()
            .last_snap_label
            .as_deref(),
        Some("Sketch1 Pt1")
    );

    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .expect("accept edit-point curve");

    let s = owner.files.workspace().session(doc).expect("session");
    let feat = s.snapshot().work_geometry.features().last().expect("curve");
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        panic!("expected Surfacing feature");
    };
    let SurfacingOperation::Curve3D { curve, .. } = def.operation() else {
        panic!("expected Curve3D");
    };
    let (t0, t1) = curve.domain();
    let start = curve.eval(t0);
    let end = curve.eval(t1);
    assert!((start[0] - 6.0).abs() < 1e-9 && start[1].abs() < 1e-9);
    assert!((end[0] - 12.0).abs() < 1e-9 && (end[1] - 4.0).abs() < 1e-9);
}
