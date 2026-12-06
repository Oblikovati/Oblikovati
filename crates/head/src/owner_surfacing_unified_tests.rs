// SPDX-License-Identifier: GPL-2.0-only
//! Focused `DesktopOwner` unit tests for Wave 2B Unified Surfacing & Parametric CAD UX (#4248-#4261).

use crate::owner::surfacing_viewport::{
    SURFACING_EXTEND_ARROW_COLOR, SURFACING_FILLET_ARROW_COLOR, SURFACING_PREVIEW_SHADED_COLOR,
    SURFACING_TRIM_KEEP_COLOR, SURFACING_TRIM_REMOVE_COLOR,
};
use crate::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{
    GuiAdvancedSurfacingAction, GuiSurfacePrimitiveKind, GuiSurfacingToolKind,
    advanced_surfacing_ribbon_panels,
};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::identity::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_model::sketch::{Sketch2D, SketchPlane};
use oblikovati_model::surfacing::primary_surfaces::SkinCrownMode;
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

fn xy_offset_plane(z: f64) -> SketchPlane {
    SketchPlane::new([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], Default::default()).unwrap()
}

fn empty_scene() -> ViewportScene {
    ViewportScene::from_colored_triangles([0.0; 3], &[]).unwrap()
}

fn add_line_sketch(
    owner: &mut TestOwner,
    doc: u64,
    name: &str,
    plane: SketchPlane,
    start: [f64; 2],
    end: [f64; 2],
) -> oblikovati_model::document_sketch::DocumentSketchId {
    owner
        .files
        .commands(doc)
        .unwrap()
        .run(&format!("Add {name}"), |snap, ids| {
            let sid = ids
                .allocate_sketch()
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            let p0 = ids
                .allocate_sketch_entity()
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            let p1 = ids
                .allocate_sketch_entity()
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            let l0 = ids
                .allocate_sketch_entity()
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            let mut geom = Sketch2D::default();
            geom.add_point(p0, start)
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            geom.add_point(p1, end)
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            geom.add_line(l0, [p0, p1])
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            snap.sketches
                .add(sid, name, plane, geom)
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            Ok::<_, oblikovati_api::Error>(sid)
        })
        .unwrap()
}

#[test]
fn surface_ribbon_gui_and_automation_have_exact_seven_panel_one_to_one_parity() {
    let auto_tab = oblikovati_automation::ribbon::advanced_surfaces_tab();
    assert_eq!(auto_tab.name, "Surface");
    let auto_panels: Vec<(String, Vec<String>)> = auto_tab
        .panels
        .expect("automation Surface panels")
        .into_iter()
        .map(|p| {
            let items = p
                .controls
                .expect("panel controls")
                .into_iter()
                .map(|c| c.display_name)
                .collect();
            (p.name, items)
        })
        .collect();
    let gui_panels: Vec<(String, Vec<String>)> = advanced_surfacing_ribbon_panels()
        .into_iter()
        .map(|(name, items)| {
            (
                name.to_string(),
                items.into_iter().map(str::to_string).collect(),
            )
        })
        .collect();
    assert_eq!(gui_panels.len(), 7);
    assert_eq!(gui_panels, auto_panels, "GUI and Automation ribbons must match 1:1");
}

#[test]
fn ok_disabled_until_picks_satisfied_and_apply_and_new_commits_while_staying_open() {
    let (mut owner, doc) = new_part_owner();
    add_line_sketch(&mut owner, doc, "Sketch1", SketchPlane::xy(), [0.0, 0.0], [4.0, 0.0]);
    add_line_sketch(&mut owner, doc, "Sketch2", xy_offset_plane(4.0), [0.0, 0.0], [4.0, 0.0]);

    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSkin).unwrap();
    let state = owner.gui_advanced_surfacing_state();
    assert!(state.active_tool_pick_mode);
    assert!(!state.active_tool_can_accept);
    assert!(
        owner
            .advanced_surfacing_action(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
            .is_err()
    );

    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(
            "sketch:Sketch1".into(),
        ))
        .unwrap();
    assert!(!owner.gui_advanced_surfacing_state().active_tool_can_accept);
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(
            "sketch:Sketch2".into(),
        ))
        .unwrap();
    assert!(owner.gui_advanced_surfacing_state().active_tool_can_accept);

    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::SetSurfacingToolParam {
            key: "crown".into(),
            value: 0.4,
        })
        .unwrap();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::ApplyAndNewSurfacingTool)
        .unwrap();

    let after = owner.gui_advanced_surfacing_state();
    assert_eq!(after.active_surfacing_tool, Some(GuiSurfacingToolKind::Skin));
    assert_eq!(after.active_tool_params.get("crown"), Some(&0.4));
    assert!(after.active_tool_picked_labels.is_empty());
    assert!(!after.active_tool_can_accept);
    let count = owner.files.workspace().session(doc).unwrap().snapshot().work_geometry.features().len();
    assert_eq!(count, 1);
}

#[test]
fn browser_edit_feature_reopens_and_updates_skin_in_place_with_expression() {
    let (mut owner, doc) = new_part_owner();
    add_line_sketch(&mut owner, doc, "Sketch1", SketchPlane::xy(), [0.0, 0.0], [4.0, 0.0]);
    add_line_sketch(&mut owner, doc, "Sketch2", xy_offset_plane(4.0), [0.0, 0.0], [4.0, 0.0]);

    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSkin).unwrap();
    for key in ["sketch:Sketch1", "sketch:Sketch2"] {
        owner
            .advanced_surfacing_action(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(key.into()))
            .unwrap();
    }
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::AcceptSurfacingTool).unwrap();

    let browser = owner.gui_browser_snapshot(doc).unwrap();
    let skin_id = browser.features[0].id;
    assert!(browser.surfacing_edits.contains(&skin_id));

    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::EditSurfacingFeature(skin_id))
        .unwrap();
    let state = owner.gui_advanced_surfacing_state();
    assert_eq!(state.active_surfacing_tool, Some(GuiSurfacingToolKind::Skin));
    assert_eq!(state.active_tool_editing_feature, Some(skin_id));
    assert_eq!(state.active_tool_picked_labels.len(), 2);

    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::SetSurfacingParamExpression {
            key: "crown".into(),
            expression: "1.25 cm".into(),
        })
        .unwrap();
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::AcceptSurfacingTool).unwrap();

    let session = owner.files.workspace().session(doc).unwrap();
    let features = session.snapshot().work_geometry.features();
    assert_eq!(features.len(), 1);
    assert_eq!(features[0].id(), skin_id);
    let PartFeatureDefinition::Surfacing(def) = features[0].definition() else {
        panic!("expected Surfacing feature");
    };
    assert_eq!(
        def.input_refs().parameter_expressions.get("crown").map(String::as_str),
        Some("1.25 cm")
    );
    let SurfacingOperation::Skin { options, .. } = def.operation() else {
        panic!("expected Skin operation");
    };
    assert_eq!(options.as_ref().map(|o| o.crown), Some(SkinCrownMode::Absolute(1.25)));
}

#[test]
fn edit_cvs_commits_non_destructive_cv_sculpt_superseding_target_and_surviving_sketch_edit() {
    let (mut owner, doc) = new_part_owner();
    let sk1 = add_line_sketch(&mut owner, doc, "Sketch1", SketchPlane::xy(), [0.0, 0.0], [4.0, 0.0]);
    let _sk2 = add_line_sketch(&mut owner, doc, "Sketch2", xy_offset_plane(4.0), [0.0, 0.0], [4.0, 0.0]);
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSkin).unwrap();
    for key in ["sketch:Sketch1", "sketch:Sketch2"] {
        owner
            .advanced_surfacing_action(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(key.into()))
            .unwrap();
    }
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::AcceptSurfacingTool).unwrap();
    let skin_id = owner.files.workspace().session(doc).unwrap().snapshot().work_geometry.features()[0].id();

    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::StartEditCvs).unwrap();
    assert_eq!(owner.surfacing_overlay_flags(), (true, true));
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CommitCvSculpt {
            u_index: 1,
            v_index: 1,
            delta_uvn: [0.0, 0.0, 0.75],
        })
        .unwrap();

    let (sculpt_id, sculpt_def) = {
        let session = owner.files.workspace().session(doc).unwrap();
        let features = session.snapshot().work_geometry.features();
        assert_eq!(features.len(), 2);
        let PartFeatureDefinition::Surfacing(def) = features[1].definition() else {
            panic!("expected CvSculpt Surfacing feature");
        };
        assert_eq!(def.in_place_target_feature_id(), Some(skin_id));
        (features[1].id(), (**def).clone())
    };

    owner
        .files
        .commands(doc)
        .unwrap()
        .run("Move Sketch1", |snap, _| {
            let mut geom = snap.sketches.get(sk1).unwrap().geometry().clone();
            let pts: Vec<_> = geom.points().iter().map(|p| (p.id, p.position)).collect();
            for (pid, cur) in pts {
                geom.set_position(pid, [cur[0], cur[1] + 2.0]).unwrap();
            }
            snap.sketches
                .replace_geometry(sk1, geom)
                .map_err(|e| oblikovati_api::Error(e.to_string()))?;
            Ok::<_, oblikovati_api::Error>(())
        })
        .unwrap();

    let snap = owner.files.workspace().session(doc).unwrap().snapshot();
    let part_snap = snap.part_eval_snapshot();
    let resolved = sculpt_def
        .resolve_with_snapshot(&part_snap, Some(sculpt_id))
        .unwrap();
    let patch = resolved.build_patch().unwrap();
    assert!(patch.eval(0.0, 0.0)[1] > 1.5);
}

#[test]
fn realize_mirror_commits_undoable_associative_mirror_across_xz_plane() {
    let (mut owner, doc) = new_part_owner();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
            GuiSurfacePrimitiveKind::Plane,
        ))
        .unwrap();
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::AcceptSurfacingTool).unwrap();
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::ToggleSymmetry).unwrap();
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSymmetricGeometry).unwrap();

    {
        let features = owner.files.workspace().session(doc).unwrap().snapshot().work_geometry.features();
        assert_eq!(features.len(), 2);
        let PartFeatureDefinition::Mirror(mirror) = features[1].definition() else {
            panic!("expected associative PartFeatureDefinition::Mirror");
        };
        assert_eq!(mirror.recipe().normal, [0.0, 1.0, 0.0]);
    }
    owner.files.commands(doc).unwrap().undo().unwrap();
    assert_eq!(owner.files.workspace().session(doc).unwrap().snapshot().work_geometry.features().len(), 1);
    owner.files.commands(doc).unwrap().redo().unwrap();
    assert_eq!(owner.files.workspace().session(doc).unwrap().snapshot().work_geometry.features().len(), 2);
}

#[test]
fn live_preview_emits_shaded_triangles_and_3d_manipulator_cues_and_browser_layers_toggle() {
    let (mut owner, doc) = new_part_owner();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
            GuiSurfacePrimitiveKind::Plane,
        ))
        .unwrap();
    let mut scene = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut scene);
    assert!(scene.triangles.iter().any(|t| t.color == SURFACING_PREVIEW_SHADED_COLOR));
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::AcceptSurfacingTool).unwrap();
    let plane_name = owner
        .files
        .workspace()
        .session(doc)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()[0]
        .name()
        .to_string();
    let plane_key = format!("surface:{plane_name}");

    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateExtendSurface).unwrap();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(
            plane_key.clone(),
        ))
        .unwrap();
    let mut ext_scene = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut ext_scene);
    assert!(ext_scene.triangles.iter().any(|t| t.color == SURFACING_EXTEND_ARROW_COLOR));

    add_line_sketch(&mut owner, doc, "TrimSketch", SketchPlane::xy(), [2.0, 0.0], [2.0, 4.0]);
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateTrimSurface).unwrap();
    for key in [plane_key.as_str(), "sketch:TrimSketch"] {
        owner
            .advanced_surfacing_action(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(key.into()))
            .unwrap();
    }
    let mut trim_scene = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut trim_scene);
    assert!(trim_scene.triangles.iter().any(|t| t.color == SURFACING_TRIM_KEEP_COLOR));
    assert!(trim_scene.triangles.iter().any(|t| t.color == SURFACING_TRIM_REMOVE_COLOR));

    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSurfaceFillet).unwrap();
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::SetSurfacingPickMode(false)).unwrap();
    let mut fillet_scene = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut fillet_scene);
    assert!(fillet_scene.triangles.iter().any(|t| t.color == SURFACING_FILLET_ARROW_COLOR));

    let browser = owner.gui_browser_snapshot(doc).unwrap();
    assert_eq!(browser.layers.len(), 1);
    assert!(browser.layers[0].visible && !browser.layers[0].is_reference);
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::ToggleBrowserLayerVisibility(0)).unwrap();
    owner.advanced_surfacing_action(GuiAdvancedSurfacingAction::CycleBrowserLayerLock(0)).unwrap();
    let updated = owner.gui_browser_snapshot(doc).unwrap();
    assert!(!updated.layers[0].visible && updated.layers[0].is_reference);
}

#[test]
fn freeform_convert_to_nurbs_commits_conformal_bspline_surface_with_undo_redo() {
    use oblikovati_gui::{GuiFreeformAction, GuiFreeformBoxAction, GuiFreeformBoxRequest};
    use oblikovati_model::feature::freeform::FreeformBoxDirection;
    use oblikovati_model::feature::non_parametric_base::NonParametricBaseOutputType;
    use oblikovati_model::feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference};

    let (mut owner, doc) = new_part_owner();
    let generation = owner.files.workspace().session(doc).unwrap().generation();
    owner
        .freeform_box_command(GuiFreeformBoxAction::Commit(Box::new(GuiFreeformBoxRequest {
            document: doc,
            generation,
            form_id: None,
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            length_cm: 4.0,
            width_cm: 4.0,
            height_cm: 4.0,
            length_faces: 2,
            width_faces: 2,
            height_faces: 2,
            direction: FreeformBoxDirection::OneSide,
            symmetry_length: false,
            symmetry_width: false,
            symmetry_height: false,
        })))
        .unwrap();
    assert!(owner.active_freeform_for(doc).is_some());

    owner.freeform_command(GuiFreeformAction::ConvertToNurbs).unwrap();
    assert!(owner.active_freeform_for(doc).is_none());
    {
        let s = owner.files.workspace().session(doc).unwrap();
        let feats = s.snapshot().work_geometry.features();
        assert_eq!(feats.len(), 2);
        let PartFeatureDefinition::NonParametricBase(base) = feats[1].definition() else {
            panic!("expected NonParametricBase NURBS surface feature");
        };
        assert_eq!(base.output_type(), NonParametricBaseOutputType::Surface);
        let body = base.body_definition();
        assert!(!body.solid);
        assert!(body.faces.len() >= 6);
        assert!(body.faces.iter().all(|f| f.surface.bspline.is_some()));
    }
    owner.files.commands(doc).unwrap().undo().unwrap();
    assert_eq!(owner.files.workspace().session(doc).unwrap().snapshot().work_geometry.features().len(), 1);
    owner.files.commands(doc).unwrap().redo().unwrap();
    assert_eq!(owner.files.workspace().session(doc).unwrap().snapshot().work_geometry.features().len(), 2);
}
