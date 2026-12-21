// SPDX-License-Identifier: GPL-2.0-only
//! Section-view prompt modal and toolbar session state transitions on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_foundation::{ApplicationPrompt, DocumentId};
use oblikovati_gui::{
    GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewAction, GuiSectionViewMode,
    GuiSectionViewSession,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn apply_section_view_shell_action(&mut self, action: &GuiSectionViewAction) {
        match action {
            GuiSectionViewAction::RequestMode(mode) => self.request_section_view_mode(*mode),
            GuiSectionViewAction::Delete => self.delete_section_view(),
            GuiSectionViewAction::PromptEditExisting => self.edit_existing_section_view(),
            GuiSectionViewAction::PromptCancel => self.cancel_existing_section_prompt(),
            GuiSectionViewAction::Accept | GuiSectionViewAction::Cancel => {
                self.end_section_view_session();
            }
            GuiSectionViewAction::PromptReplaceExisting => self.replace_existing_section_view(),
            toolbar => self.apply_section_view_toolbar_action(toolbar),
        }
    }

    fn apply_section_view_toolbar_action(&mut self, action: &GuiSectionViewAction) {
        let Some(session) = self.frame.section_view.session.as_mut() else {
            return;
        };
        match action {
            GuiSectionViewAction::Flip => session.flipped = !session.flipped,
            GuiSectionViewAction::SetManipulationMode(mode) => session.manipulation = *mode,
            GuiSectionViewAction::SetOffsetMm(mm) => session.offset_mm = *mm,
            GuiSectionViewAction::SetAngleDeg(deg) => session.angle_deg = *deg,
            GuiSectionViewAction::NextPlane => advance_section_next_plane(session),
            GuiSectionViewAction::SelectPlane(idx) => session.active_plane = (*idx).min(1),
            GuiSectionViewAction::SwitchTwoPlaneMode(mode) => {
                session.mode = *mode;
                self.frame.section_view.active_section = Some(*mode);
            }
            GuiSectionViewAction::PickOriginPlane(_) | GuiSectionViewAction::PickWorkPlane(_) => {
                advance_section_after_pick(session);
            }
            _ => {}
        }
    }

    fn delete_section_view(&mut self) {
        self.frame.section_view.active_section = None;
        self.frame.section_view.existing_prompt_mode = None;
        self.frame.section_view.session = None;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::ExistingSectionView);
    }

    fn cancel_existing_section_prompt(&mut self) {
        self.frame.section_view.existing_prompt_mode = None;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::ExistingSectionView);
    }

    fn end_section_view_session(&mut self) {
        self.frame.section_view.existing_prompt_mode = None;
        self.frame.section_view.session = None;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::ExistingSectionView);
    }

    fn edit_existing_section_view(&mut self) {
        self.frame.section_view.existing_prompt_mode = None;
        let Some(mode) = self.frame.section_view.active_section else {
            return;
        };
        let stage = if mode == GuiSectionViewMode::Half {
            GuiSectionStage::EditPlane1
        } else {
            GuiSectionStage::EditTwoPlanes
        };
        let doc = self
            .workspace
            .active_document_id()
            .map_or(0, DocumentId::raw);
        self.frame.section_view.session = Some(new_section_view_session(doc, mode, stage));
        self.status_message = format!("Editing {}", mode.label());
    }

    fn replace_existing_section_view(&mut self) {
        let Some(mode) = self.frame.section_view.existing_prompt_mode.take() else {
            return;
        };
        self.frame.section_view.active_section = Some(mode);
        self.frame.section_view.session = None;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::ExistingSectionView);
    }

    fn request_section_view_mode(&mut self, mode: GuiSectionViewMode) {
        if self.frame.section_view.active_section.is_some()
            && !self.should_suppress_prompt(ApplicationPrompt::ExistingSectionView)
        {
            self.frame.section_view.existing_prompt_mode = Some(mode);
            return;
        }
        self.frame.section_view.active_section = Some(mode);
        self.frame.section_view.existing_prompt_mode = None;
    }
}

fn advance_section_next_plane(session: &mut GuiSectionViewSession) {
    session.active_plane = 1;
    session.stage = match session.stage {
        GuiSectionStage::PickPlane1 | GuiSectionStage::EditPlane1 => GuiSectionStage::PickPlane2,
        GuiSectionStage::PickPlane2 | GuiSectionStage::EditTwoPlanes => {
            GuiSectionStage::EditTwoPlanes
        }
    };
}

fn advance_section_after_pick(session: &mut GuiSectionViewSession) {
    session.stage = match session.stage {
        GuiSectionStage::PickPlane1 if session.mode == GuiSectionViewMode::Half => {
            GuiSectionStage::EditPlane1
        }
        GuiSectionStage::PickPlane1 => GuiSectionStage::PickPlane2,
        GuiSectionStage::PickPlane2
        | GuiSectionStage::EditPlane1
        | GuiSectionStage::EditTwoPlanes => GuiSectionStage::EditTwoPlanes,
    };
}

fn new_section_view_session(
    document: u64,
    mode: GuiSectionViewMode,
    stage: GuiSectionStage,
) -> GuiSectionViewSession {
    GuiSectionViewSession {
        document,
        mode,
        stage,
        active_plane: 0,
        manipulation: GuiSectionManipulationMode::Move,
        offset_mm: 0.0,
        angle_deg: 0.0,
        flipped: false,
        toolbar_anchor: None,
        rotate_ring: Vec::new(),
    }
}
