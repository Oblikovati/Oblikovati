// SPDX-License-Identifier: GPL-2.0-only
use super::*;

pub(crate) fn feature_edit_action(
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
) -> GuiShellAction {
    if let Some(edit) = loft_edit_action(feature) {
        return edit;
    }
    if browser.sweep_edits.contains_key(&feature.id) {
        return GuiShellAction::Sweep(crate::GuiSweepAction::OpenEdit(feature.id));
    }
    if browser.revolve_edits.contains_key(&feature.id) {
        return GuiShellAction::Revolve(crate::GuiRevolveAction::OpenEdit(feature.id));
    }
    if browser.coil_edits.contains_key(&feature.id) {
        return GuiShellAction::Coil(crate::GuiCoilAction::OpenEdit(feature.id));
    }
    if browser.emboss_edits.contains_key(&feature.id) {
        return GuiShellAction::Emboss(crate::GuiEmbossAction::OpenEdit(feature.id));
    }
    if browser.derive_edits.contains_key(&feature.id) {
        return GuiShellAction::Derive(crate::GuiDeriveAction::OpenEdit(feature.id));
    }
    if browser.rib_edits.contains_key(&feature.id) {
        return GuiShellAction::Rib(crate::GuiRibAction::OpenEdit(feature.id));
    }
    if browser.decal_edits.contains_key(&feature.id) {
        return GuiShellAction::Decal(crate::GuiDecalAction::OpenEdit(feature.id));
    }
    if browser.import_edits.contains_key(&feature.id) {
        return GuiShellAction::Import(crate::GuiImportAction::OpenEdit(feature.id));
    }
    if browser.unwrap_edits.contains_key(&feature.id) {
        return GuiShellAction::Unwrap(crate::GuiUnwrapAction::OpenEdit(feature.id));
    }
    if browser.hole_edits.contains_key(&feature.id) {
        return GuiShellAction::Hole(crate::GuiHoleAction::OpenEdit(feature.id));
    }
    if browser.slot_edits.contains_key(&feature.id) {
        return GuiShellAction::Slot(crate::GuiSlotAction::OpenEdit(feature.id));
    }
    if browser.combine_edits.contains_key(&feature.id) {
        return GuiShellAction::Combine(crate::GuiCombineAction::OpenEdit(feature.id));
    }
    if browser.draft_edits.contains_key(&feature.id) {
        return GuiShellAction::Draft(crate::GuiDraftAction::OpenEdit(feature.id));
    }
    if browser.delete_face_edits.contains_key(&feature.id) {
        return GuiShellAction::DeleteFace(crate::GuiDeleteFaceAction::OpenEdit(feature.id));
    }
    if browser.replace_face_edits.contains_key(&feature.id) {
        return GuiShellAction::ReplaceFace(crate::GuiReplaceFaceAction::OpenEdit(feature.id));
    }
    if browser.direct_edit_edits.contains_key(&feature.id) {
        return GuiShellAction::DirectEdit(crate::GuiDirectEditAction::OpenEdit {
            feature: feature.id,
            operation: None,
        });
    }
    if browser.split_edits.contains_key(&feature.id) {
        return GuiShellAction::Split(crate::GuiSplitAction::OpenEdit(feature.id));
    }
    if browser.surface_trim_edits.contains_key(&feature.id) {
        return GuiShellAction::SurfaceTrim(crate::GuiSurfaceTrimAction::OpenEdit(feature.id));
    }
    if browser.sculpt_edits.contains_key(&feature.id) {
        return GuiShellAction::Sculpt(crate::GuiSculptAction::OpenEdit(feature.id));
    }
    if browser.finish_edits.contains_key(&feature.id) {
        return GuiShellAction::Finish(crate::GuiFinishAction::OpenEdit(feature.id));
    }
    if browser.imate_edits.contains_key(&feature.id) {
        return GuiShellAction::IMate(crate::GuiIMateAction::OpenEdit(feature.id));
    }
    if browser.extend_surface_edits.contains_key(&feature.id) {
        return GuiShellAction::ExtendSurface(crate::GuiExtendSurfaceAction::OpenEdit(feature.id));
    }
    if browser.boundary_patch_edits.contains_key(&feature.id) {
        return GuiShellAction::BoundaryPatch(crate::GuiBoundaryPatchAction::OpenEdit(feature.id));
    }
    if browser.ruled_surface_edits.contains_key(&feature.id) {
        return GuiShellAction::RuledSurface(crate::GuiRuledSurfaceAction::OpenEdit(feature.id));
    }
    if browser.circular_pattern_edits.contains_key(&feature.id) {
        return GuiShellAction::CircularPattern(crate::GuiCircularPatternAction::OpenEdit(
            feature.id,
        ));
    }
    if browser.mirror_edits.contains_key(&feature.id) {
        return GuiShellAction::Mirror(crate::GuiMirrorAction::OpenEdit(feature.id));
    }
    if browser.fit_mesh_face_edits.contains_key(&feature.id) {
        return GuiShellAction::FitMeshFace(crate::GuiFitMeshFaceAction::OpenEdit(feature.id));
    }
    if browser.freeform_features.contains(&feature.id) {
        return GuiShellAction::Freeform(crate::GuiFreeformAction::OpenEdit(feature.id));
    }
    if browser.surfacing_edits.contains(&feature.id) {
        return GuiShellAction::AdvancedSurfacing(
            crate::GuiAdvancedSurfacingAction::EditSurfacingFeature(feature.id),
        );
    }
    if browser.simplify_edits.contains_key(&feature.id) {
        return GuiShellAction::Simplify(crate::GuiSimplifyAction::OpenEdit(feature.id));
    }
    if browser
        .part_rectangular_pattern_edits
        .contains_key(&feature.id)
    {
        return GuiShellAction::RectangularPattern(crate::GuiRectangularPatternAction::OpenEdit(
            feature.id,
        ));
    }
    if browser
        .sketch_driven_pattern_edits
        .contains_key(&feature.id)
    {
        return GuiShellAction::SketchDrivenPattern(crate::GuiSketchDrivenPatternAction::OpenEdit(
            feature.id,
        ));
    }
    if browser.move_body_edits.contains_key(&feature.id) {
        return GuiShellAction::OpenMoveBodyEdit(feature.id);
    }
    if browser.bend_part_edits.contains_key(&feature.id) {
        return GuiShellAction::BendPart(crate::GuiBendPartAction::OpenEdit(feature.id));
    }
    if browser.repair_bodies_entries.contains_key(&feature.id) {
        return GuiShellAction::RepairBodies(crate::GuiRepairBodiesAction::EnterEnvironment(
            feature.id,
        ));
    }
    if browser.shell_v2_edits.contains_key(&feature.id) {
        return GuiShellAction::OpenShellEdit(feature.id);
    }
    if browser.thread_edits.contains_key(&feature.id) {
        return GuiShellAction::Thread(crate::GuiThreadAction::OpenEdit(feature.id));
    }
    if browser.thicken_offset_edits.contains_key(&feature.id) {
        return GuiShellAction::ThickenOffset(crate::GuiThickenOffsetAction::OpenEdit(feature.id));
    }
    if browser.stitch_edits.contains_key(&feature.id) {
        return GuiShellAction::Stitch(crate::GuiStitchAction::OpenEdit(feature.id));
    }
    if browser.mark_edits.contains_key(&feature.id) {
        return GuiShellAction::Mark(crate::GuiMarkAction::OpenEdit(feature.id));
    }
    if browser.chamfer_edits.contains_key(&feature.id) {
        return GuiShellAction::OpenChamferEdit(feature.id);
    }
    if browser.fillet_edits.contains_key(&feature.id) {
        return GuiShellAction::OpenFilletEdit(feature.id);
    }
    GuiShellAction::OpenExtrudeEdit(feature.id)
}

pub(super) fn push_double_click_action(
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(action) = feature_double_click_action(browser, feature)
        && action.enabled(state)
    {
        actions.push(action);
    }
}

pub(super) fn feature_double_click_action(
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
) -> Option<GuiShellAction> {
    if browser.copy_object_edits.contains_key(&feature.id) {
        return None;
    }
    if browser.derive_edits.contains_key(&feature.id) {
        return Some(GuiShellAction::Derive(crate::GuiDeriveAction::OpenSource(
            feature.id,
        )));
    }
    Some(feature_edit_action(browser, feature))
}

pub(super) fn feature_edit_label(
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
) -> &'static str {
    if browser.derive_edits.contains_key(&feature.id) {
        "Edit Derived Part"
    } else if browser.imate_edits.contains_key(&feature.id) {
        "Edit iMate"
    } else {
        "Edit Feature"
    }
}

pub(super) fn loft_edit_action(feature: &GuiBrowserFeature) -> Option<GuiShellAction> {
    (feature.kind == "Loft").then_some(GuiShellAction::Loft(crate::GuiLoftAction::OpenEdit(
        feature.id,
    )))
}

pub(super) fn datum_visibility_menu_item(
    ui: &imgui::Ui,
    state: &crate::GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    if !matches!(feature.kind, "Work Plane" | "Work Axis" | "Work Point") {
        return;
    }
    let visible = !browser.hidden_datums.contains(&feature.id);
    if ui.menu_item_config("Visibility").selected(visible).build() {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::DatumVisible {
                feature: feature.id,
                visible: !visible,
            },
        });
    }
}

pub(super) fn is_feature_selected(
    browser: &GuiModelBrowser,
    feature: oblikovati_foundation::DatumFeatureId,
) -> bool {
    browser.selected_feature == Some(feature) || browser.selected_features.contains(&feature)
}

pub(super) fn feature_click_action(
    ui: &imgui::Ui,
    document: u64,
    feature: oblikovati_foundation::DatumFeatureId,
    asks_menu: bool,
) -> GuiShellAction {
    let toggle = !asks_menu
        && !ui.is_mouse_double_clicked(imgui::MouseButton::Left)
        && (ui.io().key_shift || ui.io().key_ctrl);
    if toggle {
        GuiShellAction::BrowserChoice {
            document,
            choice: crate::GuiBrowserChoice::ToggleFeatureSelection(feature),
        }
    } else {
        GuiShellAction::SelectBrowserFeature { document, feature }
    }
}

pub(super) fn feature_delete_menu_item(
    ui: &imgui::Ui,
    state: &crate::GuiCommandState,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    let delete = GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice: crate::GuiBrowserChoice::DeleteItems {
            sketches: Vec::new(),
            features: vec![feature.id],
        },
    };
    let enabled = delete.dispatchable(state)
        && state.authoring != crate::GuiAuthoringContext::Sketch
        && state.active_spatial_sketch.is_none();
    if ui.menu_item_config("Delete").enabled(enabled).build() {
        actions.push(delete);
    }
}
