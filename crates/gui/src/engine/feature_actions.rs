// SPDX-License-Identifier: GPL-2.0-only
//! Keep exclusive part feature drafts consistent with the dock lifecycle.
#[path = "feature_actions_open.rs"]
mod open;
use super::*;
pub(super) use open::open_drafts;

impl GuiFrameEngine {
    /// Attach Sweep presets to the active desktop preference profile.
    /// Example: `engine.set_sweep_preset_store(store)?`.
    pub fn set_sweep_preset_store(
        &mut self,
        store: Box<dyn crate::GuiSweepPresetStore>,
    ) -> Result<(), String> {
        self.create_dialogs.sweep.set_preset_store(store)
    }

    /// Open a revolution draft for the active part. Example: `engine.request_revolve()`.
    pub fn request_revolve(&mut self) {
        self.create_dialogs.revolve.request_open();
    }
}

pub(super) fn sync_drawing_browser_requests(
    view: &mut crate::application::workspace_layout::browser_view::BrowserView,
    workspaces: &mut crate::application::document_creation::workspaces::DocumentWorkspaces,
    state: &GuiCommandState,
) {
    workspaces.set_selected_drawing_view(view.selected_drawing_view.as_deref());
    workspaces.crop_tools.selected_sketch = view.selected_drawing_sketch.clone();
    workspaces.crop_tools.highlighted_crop = view.highlighted_drawing_crop.clone();
    if let Some((view_name, sketch_name)) = view.edit_drawing_sketch.take() {
        workspaces.crop_tools.crop_view.cancel();
        workspaces
            .crop_tools
            .drawing_sketch
            .open_edit(state, &view_name, &sketch_name);
    }
    if std::mem::take(&mut view.repeat_drawing_crop) {
        workspaces.crop_tools.drawing_sketch.cancel();
        workspaces.crop_tools.break_out.cancel();
        workspaces.crop_tools.crop_view.repeat(state);
    }
    if let Some((view_name, break_out_name)) = view.edit_drawing_break_out.take() {
        workspaces.crop_tools.crop_view.cancel();
        workspaces.crop_tools.drawing_sketch.cancel();
        workspaces
            .crop_tools
            .break_out
            .open_edit(state, &view_name, &break_out_name);
    }
    if std::mem::take(&mut view.repeat_drawing_break_out) {
        workspaces.crop_tools.crop_view.cancel();
        workspaces.crop_tools.slice_view.cancel();
        workspaces.crop_tools.drawing_sketch.cancel();
        workspaces.crop_tools.break_out.repeat(state);
    }
    if let Some((view_name, slice_name)) = view.edit_drawing_slice.take() {
        workspaces.crop_tools.crop_view.cancel();
        workspaces.crop_tools.break_out.cancel();
        workspaces.crop_tools.drawing_sketch.cancel();
        workspaces
            .crop_tools
            .slice_view
            .open_edit(state, &view_name, &slice_name);
    }
    if std::mem::take(&mut view.repeat_drawing_slice) {
        workspaces.crop_tools.crop_view.cancel();
        workspaces.crop_tools.break_out.cancel();
        workspaces.crop_tools.drawing_sketch.cancel();
        workspaces.crop_tools.slice_view.repeat(state);
    }
}

type DrawModifyDialogs<'a> = (
    &'a mut crate::blend_dialog::BlendDialog,
    &'a mut crate::hole_dialog::HoleDialog,
    &'a mut crate::slot_dialog::SlotDialog,
    &'a mut crate::combine_dialog::CombineDialog,
    &'a mut crate::draft_dialog::DraftDialog,
    &'a mut crate::delete_face_dialog::DeleteFaceDialog,
    &'a mut crate::thicken_offset_dialog::ThickenOffsetDialog,
    &'a mut crate::direct_edit_dialog::DirectEditDialog,
    &'a mut crate::split_dialog::SplitDialog,
    &'a mut crate::shell_feature_dialog::ShellFeatureDialog,
    &'a mut crate::move_body_dialog::MoveBodyDialog,
    &'a mut crate::offset_plane::OffsetPlaneDialog,
);

pub(super) fn draw_feature_dialogs(
    (ui, commands, area, icons, parameters): (
        &imgui::Ui,
        &GuiCommandState,
        crate::application::document_creation::workspaces::WorkspaceArea,
        &crate::icons::GuiRibbonIcons,
        &mut crate::parameters::GuiParameterEditor,
    ),
    (extrude, plane_selection, popup_was_open, browser_plane): (
        &mut crate::extrude_dialog::ExtrudeDialog,
        bool,
        bool,
        Option<String>,
    ),
    (create, picked_axis): (
        &mut super::create_dialogs::CreateFeatureDialogs,
        Option<oblikovati_model::feature::work_axis::WorkAxisReference>,
    ),
    (
        blend,
        hole,
        slot,
        combine,
        draft,
        delete_face,
        thicken,
        direct_edit,
        split,
        shell,
        motion,
        offset,
    ): DrawModifyDialogs<'_>,
    selected: &mut Vec<GuiShellAction>,
) {
    let hole_plane = browser_plane.clone();
    extrude.panel(
        ui,
        commands,
        plane_selection,
        selected,
        crate::extrude_dialog::ExtrudePanelControls {
            icons,
            parameters,
            popup_was_open,
            browser_plane,
            area,
        },
    );
    create.draw(
        ui,
        commands,
        (area, icons, parameters, picked_axis),
        selected,
    );
    blend.panel(ui, commands, selected, area);
    hole.panel(ui, commands, area, icons, hole_plane.as_deref(), selected);
    slot.panel(ui, commands, area, icons, hole_plane.as_deref(), selected);
    combine.panel(ui, commands, area, icons, selected);
    draft.panel(ui, commands, area, icons, hole_plane.as_deref(), selected);
    delete_face.panel(ui, commands, area, icons, selected);
    thicken.panel(ui, commands, area, icons, selected);
    direct_edit.panel(ui, commands, area, selected);
    split.panel(ui, commands, area, icons, hole_plane.as_deref(), selected);
    create
        .surface_trim
        .panel(ui, commands, area, hole_plane.as_deref(), selected);
    shell.panel(ui, commands, area, selected);
    motion.panel(ui, commands, area, picked_axis, selected);
    offset.panel(ui, commands, area, selected);
    let browser_picks = super::work_plane::parse_browser_picks(hole_plane.as_deref(), picked_axis);
    create
        .work_plane
        .sync_and_draw(ui, commands, area, browser_picks, selected);
}

pub(super) fn resolve_menu_extrude(commands: &GuiCommandState, actions: &mut [GuiShellAction]) {
    for action in actions {
        if *action == GuiShellAction::OpenExtrude {
            *action = crate::extrude_dialog::start_action(commands);
        }
    }
}

pub(super) fn finish_frame_capture(
    capture: &mut crate::GuiInputCapture,
    ribbon: &crate::ribbon::DocumentRibbon,
    events: &[crate::GuiInputEvent],
    (popup_open, dock_escape): (bool, bool),
    pointer_flags: (bool, bool, bool),
) {
    let has_text = events
        .iter()
        .any(|event| matches!(event, crate::GuiInputEvent::Text(_)));
    capture.text |= ribbon.tips.consumed || (ribbon.tips.active() && has_text);
    capture.popup = popup_open
        || dock_escape
        || ribbon.tips.consumed
        || ribbon.customization.escape_consumed
        || ribbon.display.temporary_escape_consumed;
    capture.pointer |= pointer_flags.0 || pointer_flags.1 || pointer_flags.2;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Draft {
    Extrude,
    Revolve,
    Coil,
    Emboss,
    ContentCenterFeature,
    Derive,
    Rib,
    Decal,
    Import,
    Unwrap,
    Sweep,
    Loft,
    Blend,
    Shell,
    Hole,
    Slot,
    Combine,
    Taper,
    Thread,
    DeleteFace,
    ReplaceFace,
    ThickenOffset,
    DirectEdit,
    Split,
    Sculpt,
    SurfaceTrim,
    Mark,
    Finish,
    IMate,
    ExportObjects,
    ExtractIFeature,
    InsertIFeature,
    ExtendSurface,
    BoundaryPatch,
    RuledSurface,
    Stitch,
    Mirror,
    AssemblyMirror,
    AssemblyPattern,
    FitMeshFace,
    Simplify,
    RectangularPattern,
    CircularPattern,
    SketchDrivenPattern,
    CopyObject,
    BendPart,
    FreeformBox,
    RepairBodies,
    AssemblyBom,
    Ipart,
    FreeformSphere,
    FreeformCylinder,
    FreeformTorus,
    FreeformQuadball,
    FreeformPlane,
    FreeformFace,
    FreeformEditForm,
    FreeformAddDistance,
    FreeformCrease,
    FreeformThicken,
    FreeformBridge,
    FreeformConvert,
    FreeformMergeEdges,
    FreeformInsertEdge,
    FreeformSymmetry,
    FreeformFlatten,
    FreeformSubdivide,
    FreeformMatchEdge,
    FreeformWeldVertices,
    FreeformMakeUniform,
    FreeformAlignForm,
    FreeformMirror,
    ShapeGenerator,
    MoveBody,
}

fn requested_draft(action: &GuiShellAction) -> Option<Draft> {
    Some(match action {
        GuiShellAction::Revolve(
            crate::GuiRevolveAction::Open | crate::GuiRevolveAction::OpenEdit(_),
        ) => Draft::Revolve,
        GuiShellAction::Coil(crate::GuiCoilAction::Open | crate::GuiCoilAction::OpenEdit(_)) => {
            Draft::Coil
        }
        GuiShellAction::Emboss(
            crate::GuiEmbossAction::Open | crate::GuiEmbossAction::OpenEdit(_),
        ) => Draft::Emboss,
        GuiShellAction::ContentCenterFeature(crate::GuiContentCenterAction::Open) => {
            Draft::ContentCenterFeature
        }
        GuiShellAction::Derive(
            crate::GuiDeriveAction::Open | crate::GuiDeriveAction::OpenEdit(_),
        ) => Draft::Derive,
        GuiShellAction::Rib(crate::GuiRibAction::Open | crate::GuiRibAction::OpenEdit(_)) => {
            Draft::Rib
        }
        GuiShellAction::Decal(crate::GuiDecalAction::Open | crate::GuiDecalAction::OpenEdit(_)) => {
            Draft::Decal
        }
        GuiShellAction::Import(
            crate::GuiImportAction::Open | crate::GuiImportAction::OpenEdit(_),
        ) => Draft::Import,
        GuiShellAction::Unwrap(
            crate::GuiUnwrapAction::Open | crate::GuiUnwrapAction::OpenEdit(_),
        ) => Draft::Unwrap,
        GuiShellAction::Sweep(crate::GuiSweepAction::Open | crate::GuiSweepAction::OpenEdit(_)) => {
            Draft::Sweep
        }
        GuiShellAction::Loft(crate::GuiLoftAction::Open | crate::GuiLoftAction::OpenEdit(_)) => {
            Draft::Loft
        }
        GuiShellAction::OpenExtrude | GuiShellAction::OpenExtrudeEdit(_) => Draft::Extrude,
        GuiShellAction::OpenFillet
        | GuiShellAction::OpenChamfer
        | GuiShellAction::OpenFilletEdit(_)
        | GuiShellAction::OpenChamferEdit(_) => Draft::Blend,
        GuiShellAction::OpenShellFeature | GuiShellAction::OpenShellEdit(_) => Draft::Shell,
        GuiShellAction::Hole(crate::GuiHoleAction::Open | crate::GuiHoleAction::OpenEdit(_)) => {
            Draft::Hole
        }
        GuiShellAction::Slot(crate::GuiSlotAction::Open | crate::GuiSlotAction::OpenEdit(_)) => {
            Draft::Slot
        }
        GuiShellAction::Combine(
            crate::GuiCombineAction::Open | crate::GuiCombineAction::OpenEdit(_),
        ) => Draft::Combine,
        GuiShellAction::Draft(crate::GuiDraftAction::Open | crate::GuiDraftAction::OpenEdit(_)) => {
            Draft::Taper
        }
        GuiShellAction::Thread(
            crate::GuiThreadAction::Open | crate::GuiThreadAction::OpenEdit(_),
        ) => Draft::Thread,
        GuiShellAction::DeleteFace(
            crate::GuiDeleteFaceAction::Open | crate::GuiDeleteFaceAction::OpenEdit(_),
        ) => Draft::DeleteFace,
        GuiShellAction::ReplaceFace(
            crate::GuiReplaceFaceAction::Open | crate::GuiReplaceFaceAction::OpenEdit(_),
        ) => Draft::ReplaceFace,
        GuiShellAction::ThickenOffset(
            crate::GuiThickenOffsetAction::Open | crate::GuiThickenOffsetAction::OpenEdit(_),
        ) => Draft::ThickenOffset,
        GuiShellAction::DirectEdit(
            crate::GuiDirectEditAction::Open | crate::GuiDirectEditAction::OpenEdit { .. },
        ) => Draft::DirectEdit,
        GuiShellAction::Split(crate::GuiSplitAction::Open | crate::GuiSplitAction::OpenEdit(_)) => {
            Draft::Split
        }
        GuiShellAction::SurfaceTrim(
            crate::GuiSurfaceTrimAction::Open | crate::GuiSurfaceTrimAction::OpenEdit(_),
        ) => Draft::SurfaceTrim,
        GuiShellAction::Sculpt(
            crate::GuiSculptAction::Open | crate::GuiSculptAction::OpenEdit(_),
        ) => Draft::Sculpt,
        GuiShellAction::Mark(crate::GuiMarkAction::Open | crate::GuiMarkAction::OpenEdit(_)) => {
            Draft::Mark
        }
        GuiShellAction::Finish(
            crate::GuiFinishAction::Open | crate::GuiFinishAction::OpenEdit(_),
        ) => Draft::Finish,
        GuiShellAction::IMate(crate::GuiIMateAction::Open | crate::GuiIMateAction::OpenEdit(_)) => {
            Draft::IMate
        }
        GuiShellAction::ExportObjects(crate::GuiExportObjectsAction::Open) => Draft::ExportObjects,
        GuiShellAction::ExtractIFeature(crate::GuiExtractIFeatureAction::Open) => {
            Draft::ExtractIFeature
        }
        GuiShellAction::InsertIFeature(
            crate::GuiInsertIFeatureAction::Open | crate::GuiInsertIFeatureAction::OpenCatalog(_),
        ) => Draft::InsertIFeature,
        GuiShellAction::ExtendSurface(
            crate::GuiExtendSurfaceAction::Open | crate::GuiExtendSurfaceAction::OpenEdit(_),
        ) => Draft::ExtendSurface,
        GuiShellAction::BoundaryPatch(
            crate::GuiBoundaryPatchAction::Open | crate::GuiBoundaryPatchAction::OpenEdit(_),
        ) => Draft::BoundaryPatch,
        GuiShellAction::RuledSurface(
            crate::GuiRuledSurfaceAction::Open | crate::GuiRuledSurfaceAction::OpenEdit(_),
        ) => Draft::RuledSurface,
        GuiShellAction::Stitch(
            crate::GuiStitchAction::Open | crate::GuiStitchAction::OpenEdit(_),
        ) => Draft::Stitch,
        GuiShellAction::Mirror(
            crate::GuiMirrorAction::Open | crate::GuiMirrorAction::OpenEdit(_),
        ) => Draft::Mirror,
        GuiShellAction::AssemblyMirror(crate::GuiAssemblyMirrorAction::Open) => {
            Draft::AssemblyMirror
        }
        GuiShellAction::AssemblyPattern(
            crate::GuiAssemblyPatternAction::Open | crate::GuiAssemblyPatternAction::OpenEdit(_),
        ) => Draft::AssemblyPattern,
        GuiShellAction::FitMeshFace(
            crate::GuiFitMeshFaceAction::Open
            | crate::GuiFitMeshFaceAction::OpenEdit(_)
            | crate::GuiFitMeshFaceAction::OpenRepeat
            | crate::GuiFitMeshFaceAction::OpenRedefine(_),
        ) => Draft::FitMeshFace,
        GuiShellAction::RectangularPattern(
            crate::GuiRectangularPatternAction::Open
            | crate::GuiRectangularPatternAction::OpenEdit(_),
        ) => Draft::RectangularPattern,
        GuiShellAction::CircularPattern(
            crate::GuiCircularPatternAction::Open | crate::GuiCircularPatternAction::OpenEdit(_),
        ) => Draft::CircularPattern,
        GuiShellAction::SketchDrivenPattern(
            crate::GuiSketchDrivenPatternAction::Open
            | crate::GuiSketchDrivenPatternAction::OpenEdit(_),
        ) => Draft::SketchDrivenPattern,
        GuiShellAction::CopyObject(
            crate::GuiCopyObjectAction::Open | crate::GuiCopyObjectAction::OpenRedefine(_),
        ) => Draft::CopyObject,
        GuiShellAction::OpenMoveBody | GuiShellAction::OpenMoveBodyEdit(_) => Draft::MoveBody,
        GuiShellAction::BendPart(
            crate::GuiBendPartAction::Open | crate::GuiBendPartAction::OpenEdit(_),
        ) => Draft::BendPart,
        GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open) => Draft::FreeformBox,
        GuiShellAction::RepairBodies(crate::GuiRepairBodiesAction::Open) => Draft::RepairBodies,
        GuiShellAction::Simplify(
            crate::GuiSimplifyAction::Open | crate::GuiSimplifyAction::OpenEdit(_),
        ) => Draft::Simplify,
        GuiShellAction::OpenAssemblyBom => Draft::AssemblyBom,
        GuiShellAction::Ipart(crate::GuiIpartAction::Open) => Draft::Ipart,
        GuiShellAction::FreeformSphere(crate::GuiFreeformSphereAction::Open) => {
            Draft::FreeformSphere
        }
        GuiShellAction::FreeformCylinder(crate::GuiFreeformCylinderAction::Open) => {
            Draft::FreeformCylinder
        }
        GuiShellAction::FreeformTorus(crate::GuiFreeformTorusAction::Open) => Draft::FreeformTorus,
        GuiShellAction::FreeformQuadball(crate::GuiFreeformQuadballAction::Open) => {
            Draft::FreeformQuadball
        }
        GuiShellAction::FreeformPlane(crate::GuiFreeformPlaneAction::Open) => Draft::FreeformPlane,
        GuiShellAction::FreeformFace(crate::GuiFreeformFaceAction::Open) => Draft::FreeformFace,
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenEditForm) => Draft::FreeformEditForm,
        GuiShellAction::Freeform(crate::GuiFreeformAction::AddDistance(
            crate::GuiFreeformAddDistanceAction::Open,
        )) => Draft::FreeformAddDistance,
        GuiShellAction::Freeform(
            crate::GuiFreeformAction::OpenCrease | crate::GuiFreeformAction::OpenUncrease,
        ) => Draft::FreeformCrease,
        GuiShellAction::FreeformThicken(crate::GuiFreeformThickenAction::Open) => {
            Draft::FreeformThicken
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenBridge) => Draft::FreeformBridge,
        GuiShellAction::Freeform(crate::GuiFreeformAction::Convert(
            crate::GuiFreeformConvertAction::Open,
        )) => Draft::FreeformConvert,
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenMergeEdges) => {
            Draft::FreeformMergeEdges
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::InsertEdge(
            crate::GuiFreeformInsertEdgeAction::Open,
        )) => Draft::FreeformInsertEdge,
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenSymmetry) => Draft::FreeformSymmetry,
        GuiShellAction::FreeformFlatten(crate::GuiFreeformFlattenAction::Open) => {
            Draft::FreeformFlatten
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::Subdivide(
            crate::GuiFreeformSubdivideAction::Open,
        )) => Draft::FreeformSubdivide,
        GuiShellAction::Freeform(crate::GuiFreeformAction::MatchEdge(
            crate::GuiFreeformMatchEdgeAction::Open,
        )) => Draft::FreeformMatchEdge,
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenWeldVertices) => {
            Draft::FreeformWeldVertices
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenMakeUniform) => {
            Draft::FreeformMakeUniform
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenAlignForm) => {
            Draft::FreeformAlignForm
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::Mirror(
            crate::GuiFreeformMirrorAction::Open,
        )) => Draft::FreeformMirror,
        GuiShellAction::ShapeGenerator(
            crate::GuiShapeGeneratorAction::OpenSettings
            | crate::GuiShapeGeneratorAction::OpenPreserveRegion
            | crate::GuiShapeGeneratorAction::OpenSymmetryPlane
            | crate::GuiShapeGeneratorAction::OpenMeshSettings
            | crate::GuiShapeGeneratorAction::OpenFixedConstraint
            | crate::GuiShapeGeneratorAction::OpenFrictionlessConstraint
            | crate::GuiShapeGeneratorAction::OpenPinConstraint
            | crate::GuiShapeGeneratorAction::OpenForce
            | crate::GuiShapeGeneratorAction::OpenPressure
            | crate::GuiShapeGeneratorAction::OpenGravity
            | crate::GuiShapeGeneratorAction::OpenMoment
            | crate::GuiShapeGeneratorAction::OpenBearingLoad
            | crate::GuiShapeGeneratorAction::OpenEditLoad(_)
            | crate::GuiShapeGeneratorAction::OpenGenerateShape
            | crate::GuiShapeGeneratorAction::OpenPromoteShape
            | crate::GuiShapeGeneratorAction::OpenReport,
        ) => Draft::ShapeGenerator,
        _ => return None,
    })
}
