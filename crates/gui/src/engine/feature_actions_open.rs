// SPDX-License-Identifier: GPL-2.0-only
//! Exclusive draft opening helper factored out of `feature_actions.rs`.
use super::{Draft, GuiCommandState, GuiShellAction, requested_draft};

pub(in crate::engine) fn open_drafts(
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    (shell, hole, slot, combine, face_draft, delete_face, thicken, direct_edit, split): (
        &mut crate::shell_feature_dialog::ShellFeatureDialog,
        &mut crate::hole_dialog::HoleDialog,
        &mut crate::slot_dialog::SlotDialog,
        &mut crate::combine_dialog::CombineDialog,
        &mut crate::draft_dialog::DraftDialog,
        &mut crate::delete_face_dialog::DeleteFaceDialog,
        &mut crate::thicken_offset_dialog::ThickenOffsetDialog,
        &mut crate::direct_edit_dialog::DirectEditDialog,
        &mut crate::split_dialog::SplitDialog,
    ),
    (motion, blend): (
        &mut crate::move_body_dialog::MoveBodyDialog,
        &mut crate::blend_dialog::BlendDialog,
    ),
    create: &mut crate::engine::create_dialogs::CreateFeatureDialogs,
    extrude: &mut crate::extrude_dialog::ExtrudeDialog,
) {
    let requested = actions
        .iter()
        .rev()
        .find(|action| requested_draft(action).is_some());
    let last = requested
        .cloned()
        .or_else(|| extrude.requested.then_some(GuiShellAction::OpenExtrude));
    let Some(action) = last else { return };
    let Some(draft) = requested_draft(&action) else {
        return;
    };
    actions.retain(|action| {
        requested_draft(action).is_none() || *action == GuiShellAction::OpenExtrude
    });
    if draft != Draft::Extrude || matches!(action, GuiShellAction::OpenExtrudeEdit(_)) {
        extrude.close(actions);
    }
    create.close_all(actions);
    if draft != Draft::Shell {
        shell.close(actions);
    }
    if draft != Draft::Hole {
        hole.close(actions);
    }
    if draft != Draft::Slot {
        slot.close(actions);
    }
    if draft != Draft::Combine {
        combine.close(actions);
    }
    if draft != Draft::Taper {
        face_draft.close(actions);
    }
    if draft != Draft::DeleteFace {
        delete_face.close(actions);
    }
    if draft != Draft::ThickenOffset {
        thicken.close(actions);
    }
    if draft != Draft::DirectEdit {
        direct_edit.close(actions);
    }
    if draft != Draft::Split {
        split.close(actions);
    }
    if draft != Draft::MoveBody {
        motion.close(actions);
    }
    if blend.active() {
        blend.close(actions);
    }
    match action {
        GuiShellAction::OpenExtrude if state.authoring == crate::GuiAuthoringContext::Sketch => {
            extrude.close(actions);
            extrude.wait_for_sketch(state.document);
        }
        GuiShellAction::OpenExtrude => extrude.requested = true,
        GuiShellAction::OpenExtrudeEdit(f) => extrude.open_edit(state, f),
        GuiShellAction::OpenFillet => blend.open(state),
        GuiShellAction::OpenChamfer => blend.open_chamfer(state),
        GuiShellAction::OpenFilletEdit(f) => blend.open_edit(state, f),
        GuiShellAction::OpenChamferEdit(f) => blend.open_chamfer_edit(state, f),
        GuiShellAction::OpenShellFeature => shell.open(state),
        GuiShellAction::OpenShellEdit(f) => shell.open_edit(state, f),
        GuiShellAction::Hole(crate::GuiHoleAction::Open) => hole.open(state, None),
        GuiShellAction::Hole(crate::GuiHoleAction::OpenEdit(f)) => hole.open(state, Some(f)),
        GuiShellAction::Slot(crate::GuiSlotAction::Open) => slot.open(state, None),
        GuiShellAction::Slot(crate::GuiSlotAction::OpenEdit(f)) => slot.open(state, Some(f)),
        GuiShellAction::Combine(crate::GuiCombineAction::Open) => combine.open(state, None),
        GuiShellAction::Combine(crate::GuiCombineAction::OpenEdit(f)) => {
            combine.open(state, Some(f))
        }
        GuiShellAction::Draft(crate::GuiDraftAction::Open) => face_draft.open(state, None),
        GuiShellAction::Draft(crate::GuiDraftAction::OpenEdit(f)) => {
            face_draft.open(state, Some(f))
        }
        GuiShellAction::DeleteFace(crate::GuiDeleteFaceAction::Open) => {
            delete_face.open(state, None)
        }
        GuiShellAction::DeleteFace(crate::GuiDeleteFaceAction::OpenEdit(f)) => {
            delete_face.open(state, Some(f))
        }
        GuiShellAction::ThickenOffset(crate::GuiThickenOffsetAction::Open) => {
            thicken.open(state, None, actions)
        }
        GuiShellAction::ThickenOffset(crate::GuiThickenOffsetAction::OpenEdit(f)) => {
            thicken.open(state, Some(f), actions)
        }
        GuiShellAction::DirectEdit(crate::GuiDirectEditAction::Open) => {
            direct_edit.open(state, None, actions)
        }
        GuiShellAction::DirectEdit(crate::GuiDirectEditAction::OpenEdit { feature, operation }) => {
            direct_edit.open(state, Some((feature, operation)), actions)
        }
        GuiShellAction::Split(crate::GuiSplitAction::Open) => split.open(state, None),
        GuiShellAction::Split(crate::GuiSplitAction::OpenEdit(f)) => split.open(state, Some(f)),
        GuiShellAction::OpenMoveBody => motion.open(state, None, actions),
        GuiShellAction::OpenMoveBodyEdit(f) => motion.open(state, Some(f), actions),
        other => create.open_surface_or_pattern(state, other, actions),
    }
}
