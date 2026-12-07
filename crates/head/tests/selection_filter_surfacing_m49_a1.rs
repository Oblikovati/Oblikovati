// SPDX-License-Identifier: GPL-2.0-only
//! M49 A1 regression tests: candidate type filtering & accurate labels, pick-cap enforcement,
//! viewport click & pre-selection carry-in, CV coordinate scale, missing pick gates, and plain
//! viewport pick-filter enforcement (#4248, #4250, #4251, #4253).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacePickFilter};
use oblikovati_head::{
    DesktopCommandNotice, DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork,
};
use oblikovati_model::{
    document_sketch::SketchPlacement,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingMeshKind, SurfacingOperation,
        },
    },
    history::DocumentSketchCreation,
    sketch::{SketchPlane, SketchPointInput, SketchPrimitiveCreation},
    surfacing::{NurbsCurve3D, mesh::TriangleMesh},
};
use oblikovati_session::files::FileWorkspace;

#[derive(Clone)]
struct A1TestWake;
impl DispatchWakeup for A1TestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

type A1Owner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    A1TestWake,
>;

fn new_seeded_owner() -> (A1Owner, u64) {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        A1TestWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().unwrap();
    let doc_id = owner.documents().workspace().active_document().unwrap();
    let mut workspace = owner.into_documents();

    for (name, p0, p1) in [
        ("Sketch1", [0.0, 0.0], [4.0, 0.0]),
        ("Sketch2", [0.0, 0.0], [0.0, 4.0]),
    ] {
        let sketch = workspace
            .commands(doc_id)
            .unwrap()
            .create_sketch(&DocumentSketchCreation {
                name: name.into(),
                placement: SketchPlacement::Fixed(SketchPlane::xy()),
                orientation: None,
                project_origin: false,
            })
            .unwrap();
        let line = SketchPrimitiveCreation::Line {
            endpoints: [SketchPointInput::New(p0), SketchPointInput::New(p1)],
            construction: false,
            centerline: false,
        };
        workspace
            .commands(doc_id)
            .unwrap()
            .create_sketch_primitive(sketch, &line)
            .unwrap();
    }

    let ops: [(&str, SurfacingOperation); 3] = [
        (
            "FloorPlane",
            SurfacingOperation::PrimitivePlane {
                origin: [0.0; 3],
                u_axis: [1.0, 0.0, 0.0],
                v_axis: [0.0, 1.0, 0.0],
                width: 6.0,
                height: 6.0,
                degree: Some(3),
                spans: Some(1),
            },
        ),
        (
            "CvCurve1",
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::CvCurve,
                curve: NurbsCurve3D::line([0.0, 0.0, 1.0], [5.0, 0.0, 1.0]),
            },
        ),
        (
            "SeedMesh",
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::MeshSmooth,
                mesh: TriangleMesh {
                    vertices: (0..16)
                        .map(|i| [10.0 + (i % 4) as f64, (i / 4) as f64, 0.0])
                        .collect(),
                    triangles: (0..3)
                        .flat_map(|y| {
                            (0..3).flat_map(move |x| {
                                let a = y * 4 + x;
                                [[a, a + 1, a + 5], [a, a + 5, a + 4]]
                            })
                        })
                        .collect(),
                },
                iterations: 1,
                factor: 0.5,
            },
        ),
    ];
    for (name, op) in ops {
        let def = SurfacingFeatureDefinition::new(op).unwrap();
        workspace
            .commands(doc_id)
            .unwrap()
            .run(&format!("Create {name}"), |snap, ids| {
                snap.create_surfacing_feature(name, def, ids)
                    .map_err(|e| oblikovati_api::Error(e.to_string()))
            })
            .unwrap();
    }

    let observations = DesktopObservations::default();
    let owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        A1TestWake,
        DesktopDispatchOptions::default(),
    );
    (owner, doc_id)
}

#[test]
fn candidate_type_filtering_accurate_labels_and_wrong_type_rejection() {
    let (mut owner, _) = new_seeded_owner();

    // 1. Curve tool (ReverseCurve) only lists curves/sketches, labels Curve3D as "Curve: CvCurve1",
    //    excludes Surface and Mesh, and rejects surface:FloorPlane with a clear status notice.
    owner
        .advanced_surfacing_action_from_gui(Act::ReverseCurve)
        .unwrap();
    let rev_state = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(
        rev_state
            .available_pick_candidates
            .contains(&("curve:CvCurve1".into(), "Curve: CvCurve1".into())),
        "Curve3D must be labeled 'Curve: CvCurve1', got {:?}",
        rev_state.available_pick_candidates
    );
    assert!(
        rev_state
            .available_pick_candidates
            .iter()
            .all(|(_, label)| !label.starts_with("Surface:") && !label.starts_with("Mesh:")),
        "ReverseCurve must not list surfaces or meshes, got {:?}",
        rev_state.available_pick_candidates
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "surface:FloorPlane".into()
            ))
            .is_err(),
        "ReverseCurve must reject surface pick"
    );
    assert!(
        matches!(
            owner.take_command_notice(),
            Some(DesktopCommandNotice::SelectionFailed { .. })
        ),
        "wrong-type pick must emit SelectionFailed notice"
    );
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .active_tool_picked_labels
            .is_empty(),
        "rejected pick must not be added"
    );

    // 2. Mesh tool (MeshSmooth) only lists Mesh candidates and rejects surfaces/curves.
    owner
        .advanced_surfacing_action_from_gui(Act::MeshSmooth)
        .unwrap();
    let mesh_state = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(
        mesh_state.available_pick_candidates,
        vec![("mesh:SeedMesh".into(), "Mesh: SeedMesh".into())]
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "surface:FloorPlane".into()
            ))
            .is_err()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "curve:CvCurve1".into()
            ))
            .is_err()
    );
}

#[test]
fn pick_cap_enforced_refuses_two_of_one_on_bend() {
    let (mut owner, _) = new_seeded_owner();
    owner
        .advanced_surfacing_action_from_gui(Act::DeformBend)
        .unwrap();
    let initial = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(initial.active_tool_required_picks, 1);
    assert_eq!(initial.active_tool_max_picks, Some(1));

    owner
        .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
            "surface:FloorPlane".into(),
        ))
        .unwrap();
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .active_tool_picked_labels
            .len(),
        1
    );
    // Second pick beyond max_picks=1 must be rejected.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "curve:CvCurve1".into()
            ))
            .is_err(),
        "Bend must reject a 2nd pick beyond max_picks=1"
    );
    let after = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(
        after.active_tool_picked_labels.len(),
        1,
        "picked count must never exceed max_picks"
    );
    assert!(after.active_tool_can_accept);
}

#[test]
fn viewport_face_pick_and_preselection_wire_into_open_surfacing_dialog() {
    let (mut owner, doc_id) = new_seeded_owner();
    let _ = owner.take_scene().unwrap();
    let hit_ray = [[4.5, 4.5, 10.0], [0.0, 0.0, -1.0]];

    // 1. Clicking a face while Bend is open increments Picked 0/1 -> 1/1 and enables Accept.
    owner
        .advanced_surfacing_action_from_gui(Act::DeformBend)
        .unwrap();
    assert!(
        !owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .active_tool_can_accept
    );
    assert!(
        owner
            .click_model_with_modifiers(doc_id, hit_ray, Some(0.2), false)
            .unwrap()
    );
    let picked = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(
        picked.active_tool_picked_labels,
        vec!["Surface: FloorPlane"]
    );
    assert!(picked.active_tool_can_accept);

    // 2nd viewport click is rejected by max_picks=1 with SelectionFailed notice.
    assert!(
        owner
            .click_model_with_modifiers(doc_id, hit_ray, Some(0.2), false)
            .unwrap()
    );
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .active_tool_picked_labels
            .len(),
        1
    );
    assert!(matches!(
        owner.take_command_notice(),
        Some(DesktopCommandNotice::SelectionFailed { .. })
    ));
    owner
        .advanced_surfacing_action_from_gui(Act::CancelSurfacingTool)
        .unwrap();

    // 2. Pre-select FloorPlane in the viewport BEFORE opening ExtendSurface -> carried in as 1/1.
    assert!(
        owner
            .click_model_with_modifiers(doc_id, hit_ray, Some(0.2), false)
            .unwrap()
    );
    owner
        .advanced_surfacing_action_from_gui(Act::CreateExtendSurface)
        .unwrap();
    let ext = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(ext.active_tool_picked_labels, vec!["Surface: FloorPlane"]);
    assert!(ext.active_tool_can_accept);

    // 3. Opening ReverseCurve (curve-only) with a face pre-selected must NOT carry the face in.
    owner
        .advanced_surfacing_action_from_gui(Act::ReverseCurve)
        .unwrap();
    let rev = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(
        rev.active_tool_picked_labels.is_empty(),
        "incompatible pre-selected face must not carry into curve-only tool"
    );
    assert!(!rev.active_tool_can_accept);
}

#[test]
fn cv_curve_viewport_click_coordinates_match_model_units_not_scaled_down() {
    let (mut owner, doc_id) = new_seeded_owner();
    owner
        .advanced_surfacing_action_from_gui(Act::CreateCvCurve)
        .unwrap();

    // Simulate a viewport ray `[origin, dir]` at X = -8.0 cm (-80 mm), Y = 1.5 cm, Z = 30.0 cm
    // aimed straight down -Z onto the XY plane. Previously `ray[1] - ray[0]` shrank this to -0.26!
    let rays = [
        [[-8.0, 1.5, 30.0], [0.0, 0.0, -1.0]],
        [[-4.0, 3.0, 30.0], [0.0, 0.0, -1.0]],
        [[2.0, -1.0, 30.0], [0.0, 0.0, -1.0]],
    ];
    for ray in rays {
        assert!(
            owner
                .click_model_with_modifiers(doc_id, ray, None, false)
                .unwrap()
        );
    }
    owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .unwrap();

    let snap = owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let last = snap.work_geometry.features().last().unwrap();
    let PartFeatureDefinition::Surfacing(def) = last.definition() else {
        panic!("expected surfacing feature");
    };
    let SurfacingOperation::Curve3D { curve, .. } = def.operation() else {
        panic!("expected Curve3D operation");
    };
    assert_eq!(curve.control_points.len(), 3);
    assert!((curve.control_points[0][0] - (-8.0)).abs() < 1e-6);
    assert!((curve.control_points[0][1] - 1.5).abs() < 1e-6);
    assert!(curve.control_points[0][2].abs() < 1e-6);
    assert!((curve.control_points[1][0] - (-4.0)).abs() < 1e-6);
    assert!((curve.control_points[2][0] - 2.0).abs() < 1e-6);
}

#[test]
fn blend_curve_curve_fillet_trim_and_project_cos_enforce_two_pick_gates() {
    let (mut owner, _) = new_seeded_owner();
    let pick = |o: &mut A1Owner, k: &str| {
        o.advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(k.into()))
    };
    let can_accept = |o: &mut A1Owner| {
        o.gui_command_state()
            .unwrap()
            .advanced_surfacing
            .active_tool_can_accept
    };

    for action in [Act::CreateBlendCurve, Act::CreateCurveFillet] {
        owner.advanced_surfacing_action_from_gui(action).unwrap();
        let s0 = owner.gui_command_state().unwrap().advanced_surfacing;
        assert!(
            s0.active_tool_pick_mode
                && s0.active_tool_required_picks == 2
                && s0.active_tool_max_picks == Some(2)
        );
        assert!(!s0.active_tool_can_accept);
        pick(&mut owner, "sketch:Sketch1").unwrap();
        assert!(!can_accept(&mut owner));
        pick(&mut owner, "sketch:Sketch2").unwrap();
        assert!(can_accept(&mut owner));
        owner
            .advanced_surfacing_action_from_gui(Act::CancelSurfacingTool)
            .unwrap();
    }

    // TrimSurface: slot 0 = Surface, slot 1 = Curve.
    owner
        .advanced_surfacing_action_from_gui(Act::CreateTrimSurface)
        .unwrap();
    assert!(
        pick(&mut owner, "sketch:Sketch1").is_err(),
        "Trim slot 0 must reject curve"
    );
    pick(&mut owner, "surface:FloorPlane").unwrap();
    assert!(!can_accept(&mut owner));
    pick(&mut owner, "sketch:Sketch1").unwrap();
    assert!(can_accept(&mut owner));

    // ProjectCos: slot 0 = Curve, slot 1 = Surface.
    owner
        .advanced_surfacing_action_from_gui(Act::ProjectCos)
        .unwrap();
    assert!(
        pick(&mut owner, "surface:FloorPlane").is_err(),
        "ProjectCos slot 0 must reject surface"
    );
    pick(&mut owner, "sketch:Sketch1").unwrap();
    pick(&mut owner, "surface:FloorPlane").unwrap();
    assert!(can_accept(&mut owner));
}

#[test]
fn plain_viewport_curve_pick_filter_blocks_surface_face_selection() {
    let (mut owner, doc_id) = new_seeded_owner();
    let _ = owner.take_scene().unwrap();
    let hit_ray = [[4.5, 4.5, 10.0], [0.0, 0.0, -1.0]];

    // With Curve filter active, clicking FloorPlane must NOT select the face.
    owner
        .advanced_surfacing_action_from_gui(Act::SetPickFilter(GuiSurfacePickFilter::Curve))
        .unwrap();
    let changed = owner
        .click_model_with_modifiers(doc_id, hit_ray, Some(0.2), false)
        .unwrap();
    assert!(
        !changed,
        "Curve filter must prevent selecting a surface face"
    );
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .selected_face_appearances
            .is_empty()
    );

    // With Surface filter active, clicking FloorPlane DOES select the face.
    owner
        .advanced_surfacing_action_from_gui(Act::SetPickFilter(GuiSurfacePickFilter::Surface))
        .unwrap();
    let selected = owner
        .click_model_with_modifiers(doc_id, hit_ray, Some(0.2), false)
        .unwrap();
    assert!(
        selected,
        "Surface filter must allow selecting a surface face"
    );
    assert!(
        owner.gui_command_state().unwrap().model_pick_cue.is_some(),
        "Surface filter face click should produce a face pick cue"
    );
}
