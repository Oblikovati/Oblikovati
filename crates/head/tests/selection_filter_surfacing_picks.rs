// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for M49 Product Fix 6: interactive surfacing pick gating, document geometry
//! candidate selection (`SetSurfacingPickMode`, `AddSurfacingPickCandidate`, `ClearSurfacingPicks`),
//! and associative `Surfacing` feature commit referencing existing sketches and surface bodies.

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::{
    document_sketch::SketchPlacement,
    feature::part::PartFeatureDefinition,
    history::DocumentSketchCreation,
    sketch::{SketchPlane, SketchPointInput, SketchPrimitiveCreation},
};
use oblikovati_session::files::FileWorkspace;

#[derive(Clone)]
struct PickTestWake;
impl DispatchWakeup for PickTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

type TestOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    PickTestWake,
>;

fn new_part_owner() -> TestOwner {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        PickTestWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().unwrap();
    owner
}

fn new_part_owner_with_sketches(lines: &[(&str, [f64; 2], [f64; 2])]) -> TestOwner {
    let owner = new_part_owner();
    let doc_id = owner.documents().workspace().active_document().unwrap();
    let mut workspace = owner.into_documents();
    for (name, p0, p1) in lines {
        let sketch = workspace
            .commands(doc_id)
            .unwrap()
            .create_sketch(&DocumentSketchCreation {
                name: (*name).into(),
                placement: SketchPlacement::Fixed(SketchPlane::xy()),
                orientation: None,
                project_origin: false,
            })
            .unwrap();
        let line = SketchPrimitiveCreation::Line {
            endpoints: [SketchPointInput::New(*p0), SketchPointInput::New(*p1)],
            construction: false,
            centerline: false,
        };
        workspace
            .commands(doc_id)
            .unwrap()
            .create_sketch_primitive(sketch, &line)
            .unwrap();
    }
    let observations = DesktopObservations::default();
    DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        PickTestWake,
        DesktopDispatchOptions::default(),
    )
}

#[test]
fn surfacing_pick_mode_gates_accept_until_required_picks_are_supplied() {
    use GuiAdvancedSurfacingAction as Act;

    let mut owner = new_part_owner();

    // Blank part: every tool with required_picks > 0 defaults to pick_mode == true,
    // disabling Accept (can_accept == false) and refusing AcceptSurfacingTool until picks exist.
    for (open_action, expected_tool, expected_req, expected_label) in [
        (
            Act::CreateSkin,
            GuiSurfacingToolKind::Skin,
            2,
            "section curves",
        ),
        (
            Act::CreateTrimSurface,
            GuiSurfacingToolKind::TrimSurface,
            2,
            "target surface and trimming curve",
        ),
        (
            Act::CreateSurfaceFillet,
            GuiSurfacingToolKind::SurfaceFillet,
            2,
            "two support surfaces",
        ),
        (
            Act::ReverseCurve,
            GuiSurfacingToolKind::ReverseCurve,
            1,
            "curve",
        ),
        (
            Act::MeshSmooth,
            GuiSurfacingToolKind::MeshSmooth,
            1,
            "target mesh",
        ),
    ] {
        assert!(
            owner
                .advanced_surfacing_action_from_gui(open_action)
                .unwrap()
        );
        let state = owner.gui_command_state().unwrap().advanced_surfacing;
        assert_eq!(state.active_surfacing_tool, Some(expected_tool));
        assert!(
            state.active_tool_pick_mode,
            "{expected_tool:?} must default to pick mode"
        );
        assert!(
            !state.active_tool_can_accept,
            "{expected_tool:?} must disable Accept without picks"
        );
        assert_eq!(state.active_tool_required_picks, expected_req);
        assert_eq!(state.active_tool_required_label, expected_label);

        let err = owner
            .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
            .unwrap_err();
        assert!(
            err.contains(&format!(
                "requires at least {expected_req} picked {expected_label}"
            )),
            "expected pick-gating error on {expected_tool:?}, got: {err}"
        );
    }

    // Generative tools (required_picks == 0) remain immediately acceptable on a blank part.
    for (open_action, expected_tool) in [
        (
            Act::CreateSurfacePrimitive,
            GuiSurfacingToolKind::SurfacePrimitive,
        ),
        (Act::CreateSubdSurface, GuiSurfacingToolKind::SubdSurface),
    ] {
        assert!(
            owner
                .advanced_surfacing_action_from_gui(open_action)
                .unwrap()
        );
        let state = owner.gui_command_state().unwrap().advanced_surfacing;
        assert_eq!(state.active_surfacing_tool, Some(expected_tool));
        assert!(!state.active_tool_pick_mode);
        assert!(state.active_tool_can_accept);
        assert_eq!(state.active_tool_required_picks, 0);
    }
}

#[test]
fn picking_document_sketches_and_surfaces_enables_accept_and_commits_associative_features() {
    use GuiAdvancedSurfacingAction as Act;

    let mut owner = new_part_owner_with_sketches(&[
        ("Sketch1", [0.0, 0.0], [4.0, 0.0]),
        ("Sketch2", [0.0, 3.0], [4.0, 3.0]),
    ]);

    // Opening Skin in a document with existing sketches exposes candidates and enables pick gating.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::CreateSkin)
            .unwrap()
    );
    let initial = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(initial.active_tool_pick_mode);
    assert!(!initial.active_tool_can_accept);
    assert_eq!(
        initial.available_pick_candidates,
        vec![
            ("sketch:Sketch1".into(), "Sketch: Sketch1".into()),
            ("sketch:Sketch2".into(), "Sketch: Sketch2".into()),
        ]
    );

    // Pick first sketch -> still gated (1 / 2), Accept still refused.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "sketch:Sketch1".into()
            ))
            .unwrap()
    );
    let one_pick = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(one_pick.active_tool_picked_labels, vec!["Sketch: Sketch1"]);
    assert!(!one_pick.active_tool_can_accept);
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
            .is_err()
    );

    // Pick second sketch -> Accept enabled; ClearSurfacingPicks resets back to gated.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "sketch:Sketch2".into()
            ))
            .unwrap()
    );
    let two_picks = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(
        two_picks.active_tool_picked_labels,
        vec!["Sketch: Sketch1", "Sketch: Sketch2"]
    );
    assert!(two_picks.active_tool_can_accept);

    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::ClearSurfacingPicks)
            .unwrap()
    );
    let cleared = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(cleared.active_tool_picked_labels.is_empty());
    assert!(!cleared.active_tool_can_accept);

    // Re-pick both sketches and commit Skin1 -> associative Surfacing feature with 2 sketchCurveRefs.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "sketch:Sketch1".into()
            ))
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "sketch:Sketch2".into()
            ))
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
            .unwrap()
    );

    let doc_id = owner.documents().workspace().active_document().unwrap();
    let skin_refs = {
        let snap = owner
            .documents()
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot();
        let skin = snap
            .work_geometry
            .features()
            .iter()
            .find(|f| f.name() == "Skin1")
            .expect("Skin1 committed");
        match skin.definition() {
            PartFeatureDefinition::Surfacing(def) => def.input_refs().clone(),
            other => panic!("expected Surfacing feature, got {other:?}"),
        }
    };
    assert_eq!(skin_refs.sketch_curve_refs.len(), 2);

    // Add an interior circle sketch on XY plane inside Skin1 [0..4]x[0..4] for TrimSurface.
    let mut workspace = owner.into_documents();
    let trim_sketch = workspace.commands(doc_id).unwrap().create_sketch(&DocumentSketchCreation {
        name: "SketchTrim".into(),
        placement: SketchPlacement::Fixed(SketchPlane::xy()),
        orientation: None,
        project_origin: false,
    }).unwrap();
    workspace.commands(doc_id).unwrap().create_sketch_primitive(
        trim_sketch,
        &SketchPrimitiveCreation::Circle {
            center: SketchPointInput::New([2.0, 2.0]),
            radius: 1.0,
            construction: false,
        },
    ).unwrap();
    let obs = DesktopObservations::default();
    let mut owner = DesktopOwner::new(workspace, OwnerThreadGuids::default(), obs, "test".into(), super::TestWake, DesktopDispatchOptions::default());

    // Now open TrimSurface -> Skin1 appears as a surface candidate; pick it + SketchTrim and commit TrimSurface1.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::CreateTrimSurface)
            .unwrap()
    );
    let trim_state = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(trim_state.active_tool_pick_mode);
    assert!(!trim_state.active_tool_can_accept);
    assert!(
        trim_state
            .available_pick_candidates
            .contains(&("surface:Skin1".into(), "Surface: Skin1".into()))
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "surface:Skin1".into()
            ))
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                "sketch:SketchTrim".into()
            ))
            .unwrap()
    );
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .active_tool_can_accept
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
            .unwrap()
    );

    let snap = owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let trim = snap
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == "TrimSurface1")
        .expect("TrimSurface1 committed");
    match trim.definition() {
        PartFeatureDefinition::Surfacing(def) => assert_eq!(def.input_refs().body_refs.len(), 1),
        other => panic!("expected Surfacing feature, got {other:?}"),
    }
}

#[test]
fn curve3d_viewport_click_placement_live_preview_rendering_and_browser_folder() {
    use GuiAdvancedSurfacingAction as Act;
    use oblikovati_head::{
        HeadWork, SURFACING_CURVE_COLOR, SURFACING_CURVE_PREVIEW_COLOR, SURFACING_CV_COLOR,
        SURFACING_HULL_COLOR,
    };

    let mut owner = new_part_owner_with_sketches(&[]);
    let doc_id = owner.documents().workspace().active_document().unwrap();

    // 1. Open CV Curve: requires >= 2 placed control points before Accept (unless Demo Defaults).
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::CreateCvCurve)
            .unwrap()
    );
    let initial = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(initial.active_surfacing_tool, Some(GuiSurfacingToolKind::CvCurve));
    assert!(initial.active_tool_pick_mode);
    assert!(!initial.active_tool_can_accept);
    assert_eq!(initial.active_tool_required_picks, 2);

    // 2. Click 3 points in the viewport (rays `[origin, dir]` aimed down -Z onto XY plane).
    let ray_at = |x: f64, y: f64| [[x, y, 10.0], [0.0, 0.0, -1.0]];
    assert!(owner.click_model_with_modifiers(doc_id, ray_at(0.0, 0.0), None, false).unwrap());
    let after_one = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(!after_one.active_tool_can_accept, "1 point must not enable Accept");
    assert_eq!(after_one.active_tool_picked_labels.len(), 1);

    assert!(owner.click_model_with_modifiers(doc_id, ray_at(2.0, 1.5), None, false).unwrap());
    let after_two = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(after_two.active_tool_can_accept, "2 points must enable Accept");
    assert_eq!(after_two.active_tool_picked_labels.len(), 2);

    assert!(owner.click_model_with_modifiers(doc_id, ray_at(5.0, 0.0), None, false).unwrap());

    // 3. Live viewport preview before Accept must emit CV markers, hull, and preview curve.
    let preview_scene = owner
        .take_scene()
        .unwrap()
        .expect("live curve preview must produce a scene update")
        .scene;
    assert!(
        preview_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CV_COLOR),
        "live preview must draw CV markers"
    );
    assert!(
        preview_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_HULL_COLOR),
        "live preview must draw control-polygon hull"
    );
    assert!(
        preview_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CURVE_PREVIEW_COLOR),
        "live preview must draw evaluated curve polyline"
    );

    // 4. Accept commits CvCurve1 as a Curve3D body, filed under Curves (NOT Solid Bodies).
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
            .unwrap()
    );
    let _ = owner.take_scene().unwrap();
    let browser = owner.gui_command_state().unwrap().browser.unwrap();
    assert!(
        browser.bodies.is_empty(),
        "CvCurve1 must NOT be filed under Solid Bodies, got: {:?}",
        browser.bodies
    );
    assert!(
        browser.surface_bodies.is_empty(),
        "CvCurve1 must NOT be filed under Surface Bodies"
    );
    assert_eq!(
        browser.curve_bodies.len(),
        1,
        "CvCurve1 must be filed under Curves folder"
    );

    // 5. Committed Curve3D must render in the viewport with curve polyline + optional CVs/hulls.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::ToggleCvDisplay)
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::ToggleHullDisplay)
            .unwrap()
    );
    let committed_scene = owner
        .take_scene()
        .unwrap()
        .expect("committed Curve3D must produce a scene update")
        .scene;
    assert!(
        committed_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CURVE_COLOR && t.face_index.is_none()),
        "committed Curve3D must emit unshaded curve polyline triangles"
    );
    assert!(
        committed_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CV_COLOR && t.face_index.is_none()),
        "committed Curve3D must emit CV markers when show_cvs is enabled"
    );
    assert!(
        committed_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_HULL_COLOR && t.face_index.is_none()),
        "committed Curve3D must emit hull lines when show_hulls is enabled"
    );
}
