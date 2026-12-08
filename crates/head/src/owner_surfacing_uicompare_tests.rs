// SPDX-License-Identifier: GPL-2.0-only
//! Focused `DesktopOwner` unit tests closing every live UI & geometry divergence in `UI-COMPARE.md`
//! §§1–5 (Wave 4B; #4249, #4250, #4251, #4261).

use crate::owner::surfacing_viewport::{
    SURFACING_CURVE_COLOR, SURFACING_CURVE_PREVIEW_COLOR, SURFACING_CV_COLOR, SURFACING_HULL_COLOR,
};
use crate::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::{SurfacingCurveKind, SurfacingOperation};
use oblikovati_model::identity::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, CurveEnd, measure_curve_junction_continuity,
};
use oblikovati_persistence::{
    atomic::{AtomicFiles, StagedFile},
    file_access::DocumentFiles,
    load::PackageFileReader,
};
use oblikovati_session::files::FileWorkspace;
use oblikovati_viewport::ViewportScene;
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
            .unwrap())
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
    owner.create_part_document().unwrap();
    let doc = owner.files.workspace().active_document().unwrap();
    (owner, doc)
}

fn empty_scene() -> ViewportScene {
    ViewportScene::from_colored_triangles([0.0; 3], &[]).unwrap()
}

fn add_cv_curve(owner: &mut TestOwner, pts: &[[f64; 3]]) {
    owner.advanced_surfacing_action(Act::CreateCvCurve).unwrap();
    for &[x, y, z] in pts {
        owner
            .advanced_surfacing_action(Act::AddCurvePointCoordinate {
                x,
                y,
                z,
                relative: false,
            })
            .unwrap();
    }
    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .unwrap();
}

#[test]
fn ui_compare_sec1_and_sec4_typed_abs_rel_undo_and_chord_edit_point_curve() {
    let (mut owner, doc) = new_part_owner();
    // 1. CV Curve: ABS + REL entry, Undo Last Point, live viewport preview updates immediately.
    owner.advanced_surfacing_action(Act::CreateCvCurve).unwrap();
    owner
        .advanced_surfacing_action(Act::AddCurvePointCoordinate {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            relative: false,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::AddCurvePointCoordinate {
            x: 3.0,
            y: 2.0,
            z: 0.0,
            relative: true,
        })
        .unwrap();
    let mut scene_2 = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut scene_2);
    assert!(
        scene_2
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CURVE_PREVIEW_COLOR),
        "live preview curve must appear after 2 typed points"
    );

    owner
        .advanced_surfacing_action(Act::AddCurvePointCoordinate {
            x: 99.0,
            y: -99.0,
            z: 0.0,
            relative: false,
        })
        .unwrap();
    assert_eq!(
        owner
            .gui_advanced_surfacing_state()
            .active_tool_picked_labels
            .len(),
        3
    );
    owner
        .advanced_surfacing_action(Act::UndoLastCurvePoint)
        .unwrap();
    assert_eq!(
        owner
            .gui_advanced_surfacing_state()
            .active_tool_picked_labels
            .len(),
        2
    );
    owner
        .advanced_surfacing_action(Act::AddCurvePointCoordinate {
            x: 4.0,
            y: 0.0,
            z: 0.0,
            relative: true,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::AddCurvePointCoordinate {
            x: 10.0,
            y: 0.0,
            z: 0.0,
            relative: false,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .unwrap();

    // 2. Edit-Point Curve: exact 4 points from UI-COMPARE.md §4 (cm).
    owner
        .advanced_surfacing_action(Act::CreateEditPointCurve)
        .unwrap();
    let ep_pts = [
        [-1.55759, -5.23560, 0.0],
        [1.19, -3.86, 0.0],
        [4.65, -5.93, 0.0],
        [7.39529, -4.55497, 0.0],
    ];
    for [x, y, z] in ep_pts {
        owner
            .advanced_surfacing_action(Act::AddCurvePointCoordinate {
                x,
                y,
                z,
                relative: false,
            })
            .unwrap();
    }
    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .unwrap();

    let session = owner.files.workspace().session(doc).unwrap();
    let feat = session.snapshot().work_geometry.features().last().unwrap();
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        panic!("expected EditPointCurve Surfacing feature");
    };
    let SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::EditPointCurve,
        curve,
    } = def.operation()
    else {
        panic!("expected EditPointCurve operation");
    };
    assert_eq!(curve.degree, 3);
    assert_eq!(curve.control_points.len(), 6);
    assert_eq!(curve.knots.len(), 10);
    let len_cm = curve.arc_length(64);
    assert!(
        (len_cm - 10.476).abs() < 0.10,
        "expected EditPointCurve length close to Alias 10.476 cm, got {len_cm:.6} cm"
    );
}

#[test]
fn ui_compare_sec2_visible_curve_cv_handles_and_direct_single_cv_move_with_undo_redo() {
    let (mut owner, doc) = new_part_owner();
    // Exact 4-CV cubic test curve from UI-COMPARE.md §§1–2 (cm).
    let orig_cvs = [
        [-2.53927, -2.52618, 0.0],
        [0.86387, -0.13089, 0.0],
        [4.21466, -0.13089, 0.0],
        [7.59162, -2.52618, 0.0],
    ];
    add_cv_curve(&mut owner, &orig_cvs);

    let orig_knots = {
        let s = owner.files.workspace().session(doc).unwrap();
        let PartFeatureDefinition::Surfacing(def) =
            s.snapshot().work_geometry.features()[0].definition()
        else {
            panic!("expected CvCurve1");
        };
        let SurfacingOperation::Curve3D { curve, .. } = def.operation() else {
            panic!("expected Curve3D");
        };
        curve.knots.clone()
    };

    // Start Edit CVs -> visible CV handles and control polygon are drawn on the curve!
    owner.advanced_surfacing_action(Act::StartEditCvs).unwrap();
    let mut scene = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut scene);
    assert!(
        scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CURVE_COLOR)
    );
    assert!(
        scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CV_COLOR),
        "Edit CVs must draw visible CV handle markers on curves"
    );
    assert!(
        scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_HULL_COLOR),
        "Edit CVs must draw visible control polygon hulls on curves"
    );

    // Pick the curve and move CV 2 (0-based index 1) in Y from -0.13089 to 1.16522 cm.
    let dy = 1.16522 - (-0.13089);
    owner
        .advanced_surfacing_action(Act::AddSurfacingPickCandidate("curve:CvCurve1".into()))
        .unwrap();
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "u_index".into(),
            value: 1.0,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "delta_u".into(),
            value: 0.0,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "delta_v".into(),
            value: dy,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "delta_n".into(),
            value: 0.0,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .unwrap();

    // Verify in-place mutation: still 1 feature, degree=3, 4 CVs, knots unchanged, ONLY CV index 1 changed!
    let check_curve = |owner: &TestOwner| {
        let s = owner.files.workspace().session(doc).unwrap();
        assert_eq!(s.snapshot().work_geometry.features().len(), 1);
        let PartFeatureDefinition::Surfacing(def) =
            s.snapshot().work_geometry.features()[0].definition()
        else {
            panic!("expected CvCurve1");
        };
        let SurfacingOperation::Curve3D { curve, .. } = def.operation() else {
            panic!("expected Curve3D");
        };
        curve.clone()
    };

    let moved = check_curve(&owner);
    assert_eq!(moved.degree, 3);
    assert_eq!(moved.control_points.len(), 4);
    assert_eq!(moved.knots, orig_knots);
    assert_eq!(moved.control_points[0], orig_cvs[0]);
    assert!((moved.control_points[1][0] - 0.86387).abs() < 1e-12);
    assert!((moved.control_points[1][1] - 1.16522).abs() < 1e-12);
    assert_eq!(moved.control_points[2], orig_cvs[2]);
    assert_eq!(moved.control_points[3], orig_cvs[3]);

    // Undo restores exact original CV 2; Redo reapplies the move!
    owner.files.commands(doc).unwrap().undo().unwrap();
    let undone = check_curve(&owner);
    assert!((undone.control_points[1][1] - (-0.13089)).abs() < 1e-12);

    owner.files.commands(doc).unwrap().redo().unwrap();
    let redone = check_curve(&owner);
    assert!((redone.control_points[1][1] - 1.16522).abs() < 1e-12);
}

#[test]
fn ui_compare_sec3_skin_accepts_three_sections_and_full_crown_controls() {
    let (mut owner, doc) = new_part_owner();
    // Three cubic curves at y = 0, 100, 200 mm (0, 10, 20 cm).
    let y_vals = [0.0, 10.0, 20.0];
    let z_peaks = [0.0, 2.0, 0.5];
    for (&y, &zp) in y_vals.iter().zip(z_peaks.iter()) {
        add_cv_curve(
            &mut owner,
            &[[0.0, y, 0.0], [3.0, y, zp], [7.0, y, zp], [10.0, y, 0.0]],
        );
    }

    owner.advanced_surfacing_action(Act::CreateSkin).unwrap();
    assert_eq!(
        owner.gui_advanced_surfacing_state().active_tool_max_picks,
        None
    );
    for key in ["curve:CvCurve1", "curve:CvCurve2", "curve:CvCurve3"] {
        owner
            .advanced_surfacing_action(Act::AddSurfacingPickCandidate(key.into()))
            .unwrap();
    }
    let state = owner.gui_advanced_surfacing_state();
    assert_eq!(
        state.active_surfacing_tool,
        Some(GuiSurfacingToolKind::Skin)
    );
    assert_eq!(state.active_tool_picked_labels.len(), 3);
    assert!(state.active_tool_can_accept);
    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .unwrap();

    let s = owner.files.workspace().session(doc).unwrap();
    let feat = s.snapshot().work_geometry.features().last().unwrap();
    let PartFeatureDefinition::Surfacing(def) = feat.definition() else {
        panic!("expected Skin feature");
    };
    let patch = def.operation().build_patch().expect("3-section Skin patch");
    assert_eq!(patch.u_degree, 3);
    assert_eq!(patch.v_degree, 2);
    // Passes through y=0, y=10 (z>1.0 at mid u), and y=20.
    assert!((patch.eval(0.5, 0.0)[1] - 0.0).abs() < 1e-6);
    assert!((patch.eval(0.5, 1.0)[1] - 20.0).abs() < 1e-6);
    assert!(patch.eval(0.5, 0.5)[2] > 1.2);
}

#[test]
fn ui_compare_sec5_blend_curve_closest_endpoints_and_per_side_g1_g2_continuity() {
    let (mut owner, doc) = new_part_owner();
    // Curve 1: x in [-6, 0]; Curve 2 drawn reversed: x in [10, 4] so closest endpoints are (End, End).
    add_cv_curve(
        &mut owner,
        &[
            [-6.0, 0.0, 0.0],
            [-4.0, 1.5, 0.0],
            [-2.0, 1.5, 0.0],
            [0.0, 0.5, 0.0],
        ],
    );
    add_cv_curve(
        &mut owner,
        &[
            [10.0, 0.5, 0.0],
            [8.0, -1.0, 0.0],
            [6.0, -1.5, 0.0],
            [4.0, 0.0, 0.0],
        ],
    );

    owner
        .advanced_surfacing_action(Act::CreateBlendCurve)
        .unwrap();
    // Default continuity must be G1 (1.0) on both sides.
    let init_params = owner.gui_advanced_surfacing_state().active_tool_params;
    assert_eq!(init_params.get("start_continuity"), Some(&1.0));
    assert_eq!(init_params.get("end_continuity"), Some(&1.0));

    owner
        .advanced_surfacing_action(Act::AddSurfacingPickCandidate("curve:CvCurve1".into()))
        .unwrap();
    owner
        .advanced_surfacing_action(Act::AddSurfacingPickCandidate("curve:CvCurve2".into()))
        .unwrap();
    // Independent Start G1 (1.0) and End G2 (2.0).
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "start_continuity".into(),
            value: 1.0,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::SetSurfacingToolParam {
            key: "end_continuity".into(),
            value: 2.0,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(Act::AcceptSurfacingTool)
        .unwrap();

    let s = owner.files.workspace().session(doc).unwrap();
    let feats = s.snapshot().work_geometry.features();
    let extract_curve = |idx: usize| {
        let PartFeatureDefinition::Surfacing(def) = feats[idx].definition() else {
            panic!("expected Surfacing feature");
        };
        let SurfacingOperation::Curve3D { curve, .. } = def.operation() else {
            panic!("expected Curve3D");
        };
        curve.clone()
    };
    let c1 = extract_curve(0);
    let c2 = extract_curve(1);
    let blend = extract_curve(2);

    assert_eq!(blend.degree, 5);
    let len = blend.arc_length(32);
    assert!(
        len > 3.9 && len < 6.0,
        "closest-endpoint blend must not jump/loop to far end (got {len:.3} cm)"
    );
    let tol = ClassAContinuityTolerances::default();
    let ja = measure_curve_junction_continuity(&c1, CurveEnd::End, &blend, CurveEnd::Start);
    let jb = measure_curve_junction_continuity(&blend, CurveEnd::End, &c2, CurveEnd::End);
    assert!(
        ja.satisfies(ContinuityOrder::G1Tangent, tol),
        "start G1: {ja:?}"
    );
    assert!(
        jb.satisfies(ContinuityOrder::G2Curvature, tol),
        "end G2: {jb:?}"
    );
}
