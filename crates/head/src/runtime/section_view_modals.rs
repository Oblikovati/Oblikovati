// SPDX-License-Identifier: GPL-2.0-only
//! Section-view prompt modal, the steps of the toolbar, and the persisted
//! `PartDesignViewSection` on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use super::section_view_planes::{SectionPlaneDraft, default_plane_pair};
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
            GuiSectionViewAction::Accept => self.accept_section_view_session(),
            GuiSectionViewAction::Cancel => self.end_section_view_session(),
            GuiSectionViewAction::PromptReplaceExisting => self.replace_existing_section_view(),
            toolbar => self.apply_section_view_toolbar_action(toolbar),
        }
    }

    fn apply_section_view_toolbar_action(&mut self, action: &GuiSectionViewAction) {
        let Some(mut session) = self.frame.section_view.session.clone() else {
            return;
        };
        match action {
            GuiSectionViewAction::NextPlane => self.switch_section_plane(&mut session, 1, true),
            GuiSectionViewAction::SelectPlane(idx) => {
                self.switch_section_plane(&mut session, (*idx).min(1), false);
            }
            GuiSectionViewAction::SwitchTwoPlaneMode(mode) => session.mode = *mode,
            other => self.apply_section_plane_edit(&mut session, other),
        }
        self.frame.section_view.session = Some(session);
        self.refresh_section_display();
    }

    fn apply_section_plane_edit(
        &mut self,
        session: &mut GuiSectionViewSession,
        action: &GuiSectionViewAction,
    ) {
        let slot = &mut self.frame.section_planes[session.active_plane.min(1)];
        match action {
            GuiSectionViewAction::Flip => slot.flipped = !slot.flipped,
            GuiSectionViewAction::SetManipulationMode(mode) => slot.manipulation = *mode,
            GuiSectionViewAction::SetOffsetMm(mm) => slot.offset_mm = *mm,
            GuiSectionViewAction::SetAngleDeg(deg) => slot.angle_deg = *deg,
            GuiSectionViewAction::PickOriginPlane(kind) => {
                *slot = SectionPlaneDraft::on_origin_plane(*kind);
                advance_section_after_pick(session);
            }
            GuiSectionViewAction::PickWorkPlane(_) => advance_section_after_pick(session),
            _ => {}
        }
        slot.load_into_session(session);
    }

    fn switch_section_plane(
        &mut self,
        session: &mut GuiSectionViewSession,
        target: usize,
        advance_stage: bool,
    ) {
        let cur = session.active_plane.min(1);
        self.frame.section_planes[cur].save_session(session);
        session.active_plane = target.min(1);
        if advance_stage {
            advance_section_next_plane(session);
            if session.stage == GuiSectionStage::PickPlane2 {
                self.status_message = "Select another work plane or face for sectioning".into();
            }
        }
        self.frame.section_planes[session.active_plane].load_into_session(session);
    }

    fn accept_section_view_session(&mut self) {
        let Some(session) = self.frame.section_view.session.clone() else {
            return;
        };
        let cur = session.active_plane.min(1);
        self.frame.section_planes[cur].save_session(&session);
        self.apply_accepted_section_view(session.mode);
        self.end_section_view_session();
    }

    fn apply_accepted_section_view(&mut self, mode: GuiSectionViewMode) {
        let planes = self.build_accepted_planes(mode);
        let mode_str = gui_mode_to_wire(mode);
        if self.workspace.active_document_id().is_some()
            && let Err(e) = self
                .workspace
                .set_active_part_section_view(Some(mode_str), &planes)
        {
            self.status_message = e.to_string();
        }
    }

    fn build_accepted_planes(&self, mode: GuiSectionViewMode) -> Vec<[[f64; 3]; 3]> {
        let mut planes = vec![self.frame.section_planes[0].to_transformed_axes()];
        if mode != GuiSectionViewMode::Half {
            planes.push(self.frame.section_planes[1].to_transformed_axes());
        }
        planes
    }

    fn delete_section_view(&mut self) {
        if self.workspace.active_document_id().is_some()
            && let Err(err) = self.workspace.set_active_part_section_view(None, &[])
        {
            self.status_message = err.to_string();
        }
        self.end_section_view_session();
    }

    fn cancel_existing_section_prompt(&mut self) {
        self.frame.section_view.existing_prompt_mode = None;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::ExistingSectionView);
    }

    fn end_section_view_session(&mut self) {
        self.cancel_existing_section_prompt();
        self.frame.section_view.session = None;
        self.refresh_section_display();
    }

    fn edit_existing_section_view(&mut self) {
        self.frame.section_view.existing_prompt_mode = None;
        let Some((mode, planes)) = self.saved_section() else {
            return;
        };
        // The saved section, because Cancel can leave planes that nobody accepted, and a document
        // that was opened again has no planes of this session.
        for (draft, axes) in self.frame.section_planes.iter_mut().zip(planes) {
            *draft = SectionPlaneDraft::on_axes(axes);
        }
        let stage = match mode {
            GuiSectionViewMode::Half => GuiSectionStage::EditPlane1,
            _ => GuiSectionStage::EditTwoPlanes,
        };
        let mut session = new_section_view_session(self.active_doc_raw(), mode, stage);
        self.frame.section_planes[0].load_into_session(&mut session);
        self.frame.section_view.session = Some(session);
        self.status_message = format!("Editing {}", mode.label());
        self.refresh_section_display();
    }

    fn replace_existing_section_view(&mut self) {
        let Some(mode) = self.frame.section_view.existing_prompt_mode.take() else {
            return;
        };
        if self.workspace.active_document_id().is_some() {
            let _ = self.workspace.set_active_part_section_view(None, &[]);
        }
        self.start_section_view_pick(mode);
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::ExistingSectionView);
    }

    fn request_section_view_mode(&mut self, mode: GuiSectionViewMode) {
        let has_section =
            self.frame.section_view.session.is_some() || self.saved_section().is_some();
        if has_section && !self.should_suppress_prompt(ApplicationPrompt::ExistingSectionView) {
            self.frame.section_view.existing_prompt_mode = Some(mode);
            return;
        }
        self.start_section_view_pick(mode);
    }

    fn start_section_view_pick(&mut self, mode: GuiSectionViewMode) {
        self.frame.section_planes = default_plane_pair();
        self.frame.section_view.existing_prompt_mode = None;
        let session =
            new_section_view_session(self.active_doc_raw(), mode, GuiSectionStage::PickPlane1);
        self.frame.section_view.session = Some(session);
        self.status_message = "Select a work plane or face for sectioning".into();
        self.refresh_section_display();
    }

    pub(super) fn active_doc_raw(&self) -> u64 {
        self.workspace
            .active_document_id()
            .map_or(0, DocumentId::raw)
    }
}

fn gui_mode_to_wire(mode: GuiSectionViewMode) -> &'static str {
    match mode {
        GuiSectionViewMode::Half => "half",
        GuiSectionViewMode::Quarter => "quarter",
        GuiSectionViewMode::ThreeQuarter => "three_quarter",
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

pub(super) fn advance_section_after_pick(session: &mut GuiSectionViewSession) {
    session.stage = match session.stage {
        GuiSectionStage::PickPlane1 => GuiSectionStage::EditPlane1,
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
        plane_outline: Vec::new(),
    }
}
