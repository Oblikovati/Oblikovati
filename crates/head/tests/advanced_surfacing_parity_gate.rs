// SPDX-License-Identifier: GPL-2.0-only
//! M49 Advanced Surfacing Acceptance Gates #1, #3, and #4 (#4261):
//! - Gate #1: Strict `OBK_BDD_ROOT` / `OBK_BDD_STRICT=1` fail-closed resolution.
//! - Gate #3: 34-tool real end-to-end GUI, pick-gating, feature-operation, and viewport smoke test.
//! - Gate #4: Automated `FUNCTIONAL.md` option-window inventory audit for core surfacing tools.

#[path = "advanced_surfacing_options_gate.rs"]
mod options_gate;
#[path = "advanced_surfacing_parity_audit.rs"]
mod option_audit;

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::{
    document_sketch::SketchPlacement,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingMeshKind, SurfacingOperation},
    },
    history::DocumentSketchCreation,
    sketch::{SketchPlane, SketchPointInput, SketchPrimitiveCreation},
    surfacing::mesh::TriangleMesh,
};
use oblikovati_session::files::FileWorkspace;

#[derive(Clone)]
struct ParityTestWake;
impl DispatchWakeup for ParityTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

type ParityOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    ParityTestWake,
>;

/// Create a real Part document seeded with 4 closed-loop boundary sketches and 2 perpendicular
/// cubic NURBS surface primitives so every pick-requiring surfacing tool has real geometry.
fn new_seeded_part_owner() -> ParityOwner {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        ParityTestWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().unwrap();
    let doc_id = owner.documents().workspace().active_document().unwrap();
    let mut workspace = owner.into_documents();

    // 4 closed-loop boundary lines on XY plane meeting at (2,0), (6,0), (2,4), (6,4).
    let sketch_lines = [
        ("Sketch1", [2.0, 0.0], [6.0, 0.0]),
        ("Sketch2", [2.0, 4.0], [6.0, 4.0]),
        ("Sketch3", [2.0, 0.0], [2.0, 4.0]),
        ("Sketch4", [6.0, 0.0], [6.0, 4.0]),
    ];
    for (name, p0, p1) in sketch_lines {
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
    // 1 closed interior circle sketch on XY plane inside FloorPlane [0..6]x[0..6] for Trim / ProjectCos.
    let trim_sketch = workspace
        .commands(doc_id)
        .unwrap()
        .create_sketch(&DocumentSketchCreation {
            name: "SketchTrim".into(),
            placement: SketchPlacement::Fixed(SketchPlane::xy()),
            orientation: None,
            project_origin: false,
        })
        .unwrap();
    workspace
        .commands(doc_id)
        .unwrap()
        .create_sketch_primitive(
            trim_sketch,
            &SketchPrimitiveCreation::Circle {
                center: SketchPointInput::New([3.0, 3.0]),
                radius: 0.8,
                construction: false,
            },
        )
        .unwrap();

    // 2 perpendicular cubic NURBS planes (FloorPlane on XY, WallPlane on YZ) meeting along Y.
    for (name, u_axis, v_axis) in [
        ("FloorPlane", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ("WallPlane", [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    ] {
        let def = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
            origin: [0.0, 0.0, 0.0],
            u_axis,
            v_axis,
            width: 6.0,
            height: 6.0,
            degree: Some(3),
            spans: Some(1),
        })
        .unwrap();
        workspace
            .commands(doc_id)
            .unwrap()
            .run(&format!("Create {name}"), |snapshot, ids| {
                snapshot
                    .create_surfacing_feature(name, def, ids)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))
            })
            .unwrap();
    }

    // 1 seeded mesh feature (4x4 grid = 16 vertices) so Mesh tools have a valid Mesh candidate.
    let mut mesh_verts = Vec::with_capacity(16);
    for iy in 0..4 {
        for ix in 0..4 {
            mesh_verts.push([ix as f64, iy as f64, 0.0]);
        }
    }
    let mut mesh_tris = Vec::with_capacity(18);
    for iy in 0..3 {
        for ix in 0..3 {
            let a = iy * 4 + ix;
            mesh_tris.push([a, a + 1, a + 5]);
            mesh_tris.push([a, a + 5, a + 4]);
        }
    }
    let seed_mesh = SurfacingFeatureDefinition::new(SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::MeshSmooth,
        mesh: TriangleMesh {
            vertices: mesh_verts,
            triangles: mesh_tris,
        },
        iterations: 1,
        factor: 0.5,
    })
    .unwrap();
    workspace
        .commands(doc_id)
        .unwrap()
        .run("Create SeedMesh", |snapshot, ids| {
            snapshot
                .create_surfacing_feature("SeedMesh", seed_mesh, ids)
                .map_err(|cause| oblikovati_api::Error(cause.to_string()))
        })
        .unwrap();

    let observations = DesktopObservations::default();
    DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        ParityTestWake,
        DesktopDispatchOptions::default(),
    )
}

fn open_action_for(kind: GuiSurfacingToolKind) -> Act {
    use GuiSurfacingToolKind as K;
    match kind {
        K::Skin => Act::CreateSkin,
        K::Rail => Act::CreateRail,
        K::Square => Act::CreateSquare,
        K::SurfaceRevolve => Act::CreateSurfaceRevolve,
        K::SurfacePrimitive => Act::CreateSurfacePrimitive,
        K::SurfaceFillet => Act::CreateSurfaceFillet,
        K::TrimSurface => Act::CreateTrimSurface,
        K::UntrimSurface => Act::CreateUntrimSurface,
        K::ExtendSurface => Act::CreateExtendSurface,
        K::AlignSurface => Act::CreateAlignSurface,
        K::RebuildSurface => Act::CreateRebuildSurface,
        K::FairSurface => Act::CreateFairSurface,
        K::SubdSurface => Act::CreateSubdSurface,
        K::CvCurve => Act::CreateCvCurve,
        K::EditPointCurve => Act::CreateEditPointCurve,
        K::BlendCurve => Act::CreateBlendCurve,
        K::KeypointCurve => Act::CreateKeypointCurve,
        K::CurveFillet => Act::CreateCurveFillet,
        K::ReverseCurve => Act::ReverseCurve,
        K::RebuildCurve => Act::RebuildCurve,
        K::FairCurve => Act::FairCurve,
        K::PlanarizeCurve => Act::PlanarizeCurve,
        K::ProjectCos => Act::ProjectCos,
        K::OffsetCurve => Act::OffsetCurve,
        K::LatticeFfd => Act::DeformLatticeFfd,
        K::BendDeform => Act::DeformBend,
        K::TwistDeform => Act::DeformTwist,
        K::TaperDeform => Act::DeformTaper,
        K::StretchDeform => Act::DeformStretch,
        K::NurbsToMesh => Act::NurbsToMesh,
        K::MeshSmooth => Act::MeshSmooth,
        K::MeshReduce => Act::MeshReduce,
        K::MeshHoleFill => Act::MeshHoleFill,
        K::MeshOffset => Act::MeshOffset,
        K::FitNurbsFromMesh => Act::FitNurbsFromMesh,
        K::EditCvs => Act::StartEditCvs,
    }
}

fn picks_for_tool(kind: GuiSurfacingToolKind) -> &'static [&'static str] {
    use GuiSurfacingToolKind as K;
    match kind {
        K::Skin => &["sketch:Sketch1", "sketch:Sketch2"],
        K::Rail => &["sketch:Sketch3", "sketch:Sketch1"],
        K::Square => &[
            "sketch:Sketch1",
            "sketch:Sketch2",
            "sketch:Sketch3",
            "sketch:Sketch4",
        ],
        K::SurfaceRevolve => &["sketch:Sketch1"],
        K::BlendCurve => &["sketch:Sketch1", "sketch:Sketch2"],
        K::CurveFillet => &["sketch:Sketch1", "sketch:Sketch3"],
        K::SurfaceFillet | K::AlignSurface => &["surface:FloorPlane", "surface:WallPlane"],
        K::TrimSurface => &["surface:FloorPlane", "sketch:SketchTrim"],
        K::ProjectCos => &["sketch:SketchTrim", "surface:FloorPlane"],
        K::UntrimSurface
        | K::ExtendSurface
        | K::RebuildSurface
        | K::FairSurface
        | K::LatticeFfd
        | K::BendDeform
        | K::TwistDeform
        | K::TaperDeform
        | K::StretchDeform
        | K::NurbsToMesh
        | K::EditCvs => &["surface:FloorPlane"],
        K::MeshSmooth
        | K::MeshReduce
        | K::MeshHoleFill
        | K::MeshOffset
        | K::FitNurbsFromMesh => &["mesh:SeedMesh"],
        K::ReverseCurve
        | K::RebuildCurve
        | K::FairCurve
        | K::PlanarizeCurve
        | K::OffsetCurve => &["sketch:Sketch1"],
        K::SurfacePrimitive
        | K::SubdSurface
        | K::CvCurve
        | K::EditPointCurve
        | K::KeypointCurve => &[],
    }
}

#[test]
fn all_35_surfacing_tools_end_to_end_gui_pick_gating_operation_and_viewport_smoke() {
    assert_eq!(
        GuiSurfacingToolKind::ALL.len(),
        36,
        "expected all 36 GuiSurfacingToolKind variants"
    );

    for kind in GuiSurfacingToolKind::ALL {
        let mut owner = new_seeded_part_owner();
        let doc_id = owner.documents().workspace().active_document().unwrap();
        let initial_feature_count = owner
            .documents()
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .len();

        // Prime baseline viewport scene for seeded geometry.
        let baseline_scene = owner
            .take_scene()
            .expect("baseline scene rebuild")
            .expect("baseline scene update");
        let baseline_triangles = baseline_scene.scene.triangles.len();
        let baseline_surface_bodies = owner
            .gui_command_state()
            .unwrap()
            .browser
            .unwrap()
            .surface_bodies
            .len();
        assert!(
            baseline_triangles > 0,
            "seeded FloorPlane/WallPlane must emit baseline viewport triangles"
        );

        // 1. Open tool via real GUI action on DesktopOwner.
        assert!(
            owner
                .advanced_surfacing_action_from_gui(open_action_for(kind))
                .unwrap_or_else(|e| panic!("{kind:?}: failed to open tool: {e}")),
            "{kind:?}: open action should report state change"
        );

        // 2. Verify active session in gui_command_state().advanced_surfacing.
        let opened = owner.gui_command_state().unwrap().advanced_surfacing;
        assert_eq!(
            opened.active_surfacing_tool,
            Some(kind),
            "{kind:?}: active_surfacing_tool mismatch"
        );
        assert!(
            !opened.active_tool_params.is_empty(),
            "{kind:?}: active_tool_params must be populated"
        );

        // 3. Verify pick-gating for every tool with required_picks > 0.
        if opened.active_tool_required_picks > 0 {
            assert!(
                opened.active_tool_pick_mode,
                "{kind:?}: tool with required_picks > 0 must start in pick mode"
            );
            assert!(
                !opened.active_tool_can_accept,
                "{kind:?}: can_accept must be false before picks"
            );
            assert!(
                owner
                    .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
                    .is_err(),
                "{kind:?}: AcceptSurfacingTool must fail before required picks are supplied"
            );
            let after_refused = owner
                .documents()
                .workspace()
                .session(doc_id)
                .unwrap()
                .snapshot()
                .work_geometry
                .features()
                .len();
            assert_eq!(
                after_refused, initial_feature_count,
                "{kind:?}: refused Accept must not commit an empty feature"
            );
        }

        // 4. Supply real picks (or viewport clicks for point-placement curves) and accept.
        if matches!(
            kind,
            GuiSurfacingToolKind::CvCurve
                | GuiSurfacingToolKind::EditPointCurve
                | GuiSurfacingToolKind::KeypointCurve
        ) {
            let ray_at = |x: f64, y: f64| [[x, y, 10.0], [0.0, 0.0, -1.0]];
            for (x, y) in [(0.0, 0.0), (2.0, 1.5), (5.0, 0.0)] {
                assert!(
                    owner
                        .click_model_with_modifiers(doc_id, ray_at(x, y), None, false)
                        .unwrap_or_else(|e| panic!("{kind:?}: viewport click failed: {e}")),
                    "{kind:?}: viewport click should place a curve point"
                );
            }
        } else {
            let picks = picks_for_tool(kind);
            assert!(
                picks.len() >= opened.active_tool_required_picks,
                "{kind:?}: test harness must supply at least {} picks",
                opened.active_tool_required_picks
            );
            for key in picks {
                assert!(
                    owner
                        .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(
                            (*key).into()
                        ))
                        .unwrap_or_else(|e| panic!("{kind:?}: pick {key} failed: {e}")),
                    "{kind:?}: pick {key} should mutate session"
                );
            }
        }
        let ready = owner.gui_command_state().unwrap().advanced_surfacing;
        assert!(
            ready.active_tool_can_accept,
            "{kind:?}: can_accept must be true after supplying required picks"
        );
        assert!(
            owner
                .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
                .unwrap_or_else(|e| panic!("{kind:?}: AcceptSurfacingTool failed: {e}")),
            "{kind:?}: AcceptSurfacingTool must commit feature"
        );
        assert_eq!(
            owner.active_surfacing_tool(),
            None,
            "{kind:?}: session must close after Accept"
        );

        // 5. Assert exact expected SurfacingOperation variant in the Part document.
        let created_op = {
            let snap = owner
                .documents()
                .workspace()
                .session(doc_id)
                .unwrap()
                .snapshot();
            let features = snap.work_geometry.features();
            assert_eq!(
                features.len(),
                initial_feature_count + 1,
                "{kind:?}: expected exactly 1 newly committed feature"
            );
            match features.last().unwrap().definition() {
                PartFeatureDefinition::Surfacing(def) => def.operation().clone(),
                other => panic!("{kind:?}: expected Surfacing feature, got {other:?}"),
            }
        };
        option_audit::assert_expected_operation(kind, &created_op);

        // 6. Assert clean document rebuild + body geometry + viewport scene geometry.
        let body = created_op
            .build_body_model()
            .unwrap_or_else(|e| panic!("{kind:?}: build_body_model failed: {e}"));
        let scene_update = owner
            .take_scene()
            .unwrap_or_else(|e| panic!("{kind:?}: viewport scene rebuild failed: {e}"))
            .unwrap_or_else(|| panic!("{kind:?}: expected updated viewport scene after commit"));
        if matches!(created_op, SurfacingOperation::Curve3D { .. }) {
            assert!(
                !body.edges.is_empty(),
                "{kind:?}: Curve3D body must contain >= 1 edge"
            );
            assert!(
                scene_update.scene.triangles.len() > baseline_triangles,
                "{kind:?}: Curve3D viewport scene must render curve polyline triangles (baseline={baseline_triangles}, after={})",
                scene_update.scene.triangles.len()
            );
            let browser = owner.gui_command_state().unwrap().browser.unwrap();
            assert!(
                !browser.curve_bodies.is_empty(),
                "{kind:?}: Curve3D must be filed under Curves browser folder"
            );
        } else {
            let browser = owner.gui_command_state().unwrap().browser.unwrap();
            assert!(
                !body.faces.is_empty(),
                "{kind:?}: surface/deform/mesh body must contain >= 1 face"
            );
            let edited_surface_in_place = created_op.is_in_place_edit()
                && picks_for_tool(kind)
                    .iter()
                    .any(|p| p.starts_with("surface:") || p.starts_with("mesh:"));
            if edited_surface_in_place {
                assert_eq!(
                    browser.surface_bodies.len(),
                    baseline_surface_bodies,
                    "{kind:?}: in-place edit must keep seeded surface/mesh body count unchanged"
                );
                assert!(
                    !scene_update.scene.triangles.is_empty(),
                    "{kind:?}: viewport scene must remain non-empty after in-place surface edit"
                );
            } else {
                assert!(
                    scene_update.scene.triangles.len() > baseline_triangles,
                    "{kind:?}: viewport scene must contain additional triangles for committed feature (baseline={baseline_triangles}, after={})",
                    scene_update.scene.triangles.len()
                );
            }
        }
    }
}
