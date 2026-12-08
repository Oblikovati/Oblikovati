// SPDX-License-Identifier: GPL-2.0-only
//! Continuation of Wave 2B Unified Surfacing `DesktopOwner` unit tests (#4248-#4261).

use super::*;

#[test]
fn realize_mirror_commits_undoable_associative_mirror_across_xz_plane() {
    let (mut owner, doc) = new_part_owner();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
            GuiSurfacePrimitiveKind::Plane,
        ))
        .unwrap();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
        .unwrap();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::ToggleSymmetry)
        .unwrap();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSymmetricGeometry)
        .unwrap();

    {
        let features = owner
            .files
            .workspace()
            .session(doc)
            .unwrap()
            .snapshot()
            .work_geometry
            .features();
        assert_eq!(features.len(), 2);
        let PartFeatureDefinition::Mirror(mirror) = features[1].definition() else {
            panic!("expected associative PartFeatureDefinition::Mirror");
        };
        assert_eq!(mirror.recipe().normal, [0.0, 1.0, 0.0]);
    }
    owner.files.commands(doc).unwrap().undo().unwrap();
    assert_eq!(
        owner
            .files
            .workspace()
            .session(doc)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .len(),
        1
    );
    owner.files.commands(doc).unwrap().redo().unwrap();
    assert_eq!(
        owner
            .files
            .workspace()
            .session(doc)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .len(),
        2
    );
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
    assert!(
        scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_PREVIEW_SHADED_COLOR)
    );
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
        .unwrap();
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

    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateExtendSurface)
        .unwrap();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(
            plane_key.clone(),
        ))
        .unwrap();
    let mut ext_scene = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut ext_scene);
    assert!(
        ext_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_EXTEND_ARROW_COLOR)
    );

    add_line_sketch(
        &mut owner,
        doc,
        "TrimSketch",
        SketchPlane::xy(),
        [2.0, 0.0],
        [2.0, 4.0],
    );
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateTrimSurface)
        .unwrap();
    for key in [plane_key.as_str(), "sketch:TrimSketch"] {
        owner
            .advanced_surfacing_action(GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(
                key.into(),
            ))
            .unwrap();
    }
    let mut trim_scene = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut trim_scene);
    assert!(
        trim_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_TRIM_KEEP_COLOR)
    );
    assert!(
        trim_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_TRIM_REMOVE_COLOR)
    );

    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CreateSurfaceFillet)
        .unwrap();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::SetSurfacingPickMode(false))
        .unwrap();
    let mut fillet_scene = empty_scene();
    owner.append_surfacing_viewport_overlays(&mut fillet_scene);
    assert!(
        fillet_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_FILLET_ARROW_COLOR)
    );

    let browser = owner.gui_browser_snapshot(doc).unwrap();
    assert_eq!(browser.layers.len(), 1);
    assert!(browser.layers[0].visible && !browser.layers[0].is_reference);
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::ToggleBrowserLayerVisibility(0))
        .unwrap();
    owner
        .advanced_surfacing_action(GuiAdvancedSurfacingAction::CycleBrowserLayerLock(0))
        .unwrap();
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
        .freeform_box_command(GuiFreeformBoxAction::Commit(Box::new(
            GuiFreeformBoxRequest {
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
            },
        )))
        .unwrap();
    assert!(owner.active_freeform_for(doc).is_some());

    owner
        .freeform_command(GuiFreeformAction::ConvertToNurbs)
        .unwrap();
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
    assert_eq!(
        owner
            .files
            .workspace()
            .session(doc)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .len(),
        1
    );
    owner.files.commands(doc).unwrap().redo().unwrap();
    assert_eq!(
        owner
            .files
            .workspace()
            .session(doc)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .len(),
        2
    );
}
