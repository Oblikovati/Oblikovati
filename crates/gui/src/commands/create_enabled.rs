// SPDX-License-Identifier: GPL-2.0-only
//! Enablement checks for Part Create feature dialog actions.
use crate::{GuiCommandState, GuiShellAction};

pub(crate) fn enabled(action: &GuiShellAction, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        GuiShellAction::OpenTeamWebInBrowser(_)
        | GuiShellAction::ProjectFile(_)
        | GuiShellAction::DismissConstraintDialog
        | GuiShellAction::DismissSketchContext { .. }
        | GuiShellAction::SetMarkingMenu(_)
        | GuiShellAction::SetMarkingMenuPreferences(..)
        | GuiShellAction::SetKeymap(_)
        | GuiShellAction::NewPart
        | GuiShellAction::Home => true,
        GuiShellAction::PreviewDrawingProjectedViews(request) => match request {
            None => true,
            Some(req) => {
                state.document == Some(req.drawing)
                    && !state.drawing_updates_deferred
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                    && !state.transaction_open
                    && !req.parent_view.trim().is_empty()
                    && !req.staged.is_empty()
            }
        },
        GuiShellAction::CreateDrawingProjectedViews(req) => {
            state.document == Some(req.drawing)
                && !state.drawing_updates_deferred
                && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                && !state.transaction_open
                && !req.parent_view.trim().is_empty()
                && !req.staged.is_empty()
        }
        GuiShellAction::SetDrawingViewAlignment(req) => {
            state.document == Some(req.drawing)
                && !state.drawing_updates_deferred
                && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                && !state.transaction_open
                && !req.view_name.trim().is_empty()
        }
        GuiShellAction::CreateDrawingDetailView(request) => {
            state.document == Some(request.drawing)
                && !state.drawing_updates_deferred
                && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                && !state.transaction_open
                && !request.parent_view.trim().is_empty()
                && !request.identifier.trim().is_empty()
                && request.scale.is_finite()
                && request.scale > 0.
                && request.center.iter().all(|value| value.is_finite())
                && request
                    .fence_center_mm
                    .iter()
                    .all(|value| value.is_finite())
                && request
                    .fence_extents_mm
                    .iter()
                    .all(|value| value.is_finite() && *value > 0.)
        }
        GuiShellAction::EditDrawingDetailProperties(request) => {
            state.document == Some(request.drawing)
                && !state.drawing_updates_deferred
                && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                && !state.transaction_open
                && !request.view_name.trim().is_empty()
        }
        GuiShellAction::DrawingSection(action) => action.enabled(state),
        GuiShellAction::DrawingBreak(action) => action.enabled(state),
        GuiShellAction::DrawingBreakOut(action) => action.enabled(state),
        GuiShellAction::DrawingSlice(action) => action.enabled(state),
        GuiShellAction::DrawingOverlay(action) => action.enabled(state),
        GuiShellAction::DrawingCrop(action) => action.enabled(state),
        GuiShellAction::DrawingSheet(action) => action.enabled(state),
        GuiShellAction::Revolve(action) => action.enabled(state),
        GuiShellAction::Sweep(action) => action.enabled(state),
        GuiShellAction::Loft(action) => action.enabled(state),
        GuiShellAction::Coil(action) => action.enabled(state),
        GuiShellAction::Emboss(action) => action.enabled(state),
        GuiShellAction::ContentCenterFeature(action) => action.enabled(state),
        GuiShellAction::Derive(action) => action.enabled(state),
        GuiShellAction::Rib(action) => action.enabled(state),
        GuiShellAction::Decal(action) => action.enabled(state),
        GuiShellAction::Import(action) => action.enabled(state),
        GuiShellAction::Unwrap(action) => action.enabled(state),
        GuiShellAction::Hole(action) => action.enabled(state),
        GuiShellAction::Slot(action) => action.enabled(state),
        GuiShellAction::Combine(action) => action.enabled(state),
        GuiShellAction::Draft(action) => action.enabled(state),
        GuiShellAction::Thread(action) => action.enabled(state),
        GuiShellAction::DeleteFace(action) => action.enabled(state),
        GuiShellAction::ReplaceFace(action) => action.enabled(state),
        GuiShellAction::ThickenOffset(action) => action.enabled(state),
        GuiShellAction::Stitch(action) => action.enabled(state),
        GuiShellAction::DirectEdit(action) => action.enabled(state),
        GuiShellAction::Split(action) => action.enabled(state),
        GuiShellAction::SurfaceTrim(action) => action.enabled(state),
        GuiShellAction::Sculpt(action) => action.enabled(state),
        GuiShellAction::Mark(action) => action.enabled(state),
        GuiShellAction::Finish(action) => action.enabled(state),
        GuiShellAction::IMate(action) => action.enabled(state),
        GuiShellAction::ExportObjects(action) => action.enabled(state),
        GuiShellAction::ExtractIFeature(action) => action.enabled(state),
        GuiShellAction::InsertIFeature(action) => action.enabled(state),
        GuiShellAction::RuledSurface(action) => action.enabled(state),
        GuiShellAction::WorkAxis(action) => action.enabled(state),
        GuiShellAction::Ucs(action) => action.enabled(state),
        GuiShellAction::WorkPoint(action) => action.enabled(state),
        GuiShellAction::WorkPlane(action) => action.enabled(state),
        GuiShellAction::ExtendSurface(action) => action.enabled(state),
        GuiShellAction::BoundaryPatch(action) => action.enabled(state),
        GuiShellAction::CircularPattern(action) => action.enabled(state),
        GuiShellAction::Mirror(action) => action.enabled(state),
        GuiShellAction::AssemblyConstraint(action) => action.enabled(state),
        GuiShellAction::AssemblyJoint(action) => action.enabled(state),
        GuiShellAction::AssemblyMirror(action) => action.enabled(state),
        GuiShellAction::AssemblyPattern(action) => action.enabled(state),
        GuiShellAction::FitMeshFace(action) => action.enabled(state),
        GuiShellAction::FreeformBox(action) => action.enabled(state),
        GuiShellAction::FreeformSphere(action) => action.enabled(state),
        GuiShellAction::FreeformCylinder(action) => action.enabled(state),
        GuiShellAction::FreeformTorus(action) => action.enabled(state),
        GuiShellAction::FreeformQuadball(action) => action.enabled(state),
        GuiShellAction::FreeformPlane(action) => action.enabled(state),
        GuiShellAction::FreeformFace(action) => action.enabled(state),
        GuiShellAction::FreeformThicken(action) => action.enabled(state),
        GuiShellAction::FreeformFlatten(action) => action.enabled(state),
        GuiShellAction::Freeform(action) => action.enabled(state),
        GuiShellAction::Simplify(action) => action.enabled(state),
        GuiShellAction::ShapeGenerator(action) => action.enabled(state),
        GuiShellAction::RectangularPattern(action) => action.enabled(state),
        GuiShellAction::SketchDrivenPattern(action) => action.enabled(state),
        GuiShellAction::CopyComponents(action) => action.enabled(state),
        GuiShellAction::CopyObject(action) => action.enabled(state),
        GuiShellAction::BendPart(action) => action.enabled(state),
        GuiShellAction::RepairBodies(action) => action.enabled(state),
        GuiShellAction::Ipart(action) => action.enabled(state),
        GuiShellAction::FilletV2(action) => action.enabled(state),
        GuiShellAction::ChamferV2(action) => action.enabled(state),
        GuiShellAction::ShellV2(action) => action.enabled(state),
        _ => return None,
    })
}

pub(crate) fn jump_history_enabled(state: &GuiCommandState, document: u64, position: i64) -> bool {
    !state.transaction_open
        && state.histories.iter().any(|history| {
            history.document == document
                && position >= 0
                && usize::try_from(position)
                    .ok()
                    .is_some_and(|pos| pos <= history.entries.as_ref().map_or(0, Vec::len))
        })
}
