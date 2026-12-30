// SPDX-License-Identifier: GPL-2.0-only
//! Section-view prompt modal, per-plane draft state, and persisted `PartDesignViewSection`
//! clipping transitions on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_foundation::{ApplicationPrompt, Defect, DocumentId, Vec3};
use oblikovati_gui::{
    GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewAction, GuiSectionViewMode,
    GuiSectionViewSession,
};
use oblikovati_viewport::{
    ClippedScene, SectionClipMode, SectionClipPlane, ViewClip, ViewportScene,
    clip_scene_with_section,
};
use oblikovati_workspace::DocumentFiles;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SectionPlaneDraft {
    pub(super) origin: [f64; 3],
    pub(super) normal: [f64; 3],
    pub(super) u_axis: [f64; 3],
    pub(super) offset_mm: f64,
    pub(super) angle_deg: f64,
    pub(super) flipped: bool,
    pub(super) manipulation: GuiSectionManipulationMode,
}

impl Default for SectionPlaneDraft {
    fn default() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            u_axis: [1.0, 0.0, 0.0],
            offset_mm: 0.0,
            angle_deg: 0.0,
            flipped: false,
            manipulation: GuiSectionManipulationMode::Move,
        }
    }
}

impl SectionPlaneDraft {
    fn second_default() -> Self {
        Self {
            normal: [1.0, 0.0, 0.0],
            u_axis: [0.0, 1.0, 0.0],
            ..Self::default()
        }
    }

    pub(super) fn to_transformed_axes(self) -> [[f64; 3]; 3] {
        let mut normal = if self.flipped {
            self.normal.map(|v| -v)
        } else {
            self.normal
        };
        let mut u_axis = self.u_axis;
        if self.angle_deg.abs() > 1e-9 {
            let v_axis = normalize3(Vec3::cross(normal, u_axis));
            let rad = self.angle_deg.to_radians();
            normal = normalize3(rodrigues3(normal, v_axis, rad));
            u_axis = normalize3(rodrigues3(u_axis, v_axis, rad));
        }
        let dist_cm = self.offset_mm / 10.0;
        let origin = std::array::from_fn(|i| self.origin[i] + normal[i] * dist_cm);
        [origin, normal, u_axis]
    }
}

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

    /// Apply the Section View, then the live clipping planes. Both can be active together.
    pub(super) fn clip_display_scene(&mut self, scene: ViewportScene) -> ViewportScene {
        let sectioned = match self.active_section_clip() {
            Some((mode, planes)) => clip_scene_with_section(&scene, mode, &planes),
            None => ClippedScene {
                scene,
                defects: Vec::new(),
            },
        };
        let viewed = self.clip_scene_for_design_view(sectioned);
        let clipped = self.clip_scene_for_live_planes(viewed);
        self.report_cap_defects(clipped.defects);
        self.view_mirror().scene(clipped.scene)
    }

    /// The same cut comes again with each refresh, thus the user reads its message one time.
    fn report_cap_defects(&mut self, defects: Vec<Defect>) {
        if defects == self.frame.cap_defects {
            return;
        }
        if let Some(first) = defects.first() {
            self.status_message = format!(
                "The section has {} cut(s) without a cap: {}. Expected {}.",
                defects.len(),
                first.offending,
                first.expected
            );
        }
        self.frame.cap_defects = defects;
    }

    /// The regions that the active Section View keeps; one region without planes keeps all.
    pub(super) fn active_section_regions(&self) -> Vec<Vec<ViewClip>> {
        let Some((mode, planes)) = self.active_section_clip() else {
            return vec![Vec::new()];
        };
        let clips = planes.into_iter().map(|plane| ViewClip {
            plane,
            capped: true,
        });
        match mode {
            SectionClipMode::Half => vec![clips.take(1).collect()],
            SectionClipMode::Quarter => vec![clips.collect()],
            SectionClipMode::ThreeQuarter => clips.map(|clip| vec![clip]).collect(),
        }
    }

    fn active_section_clip(&self) -> Option<(SectionClipMode, Vec<SectionClipPlane>)> {
        let (mode_name, planes) = self.workspace.active_part_section_view()?;
        let mode = match mode_name.as_str() {
            "quarter" => SectionClipMode::Quarter,
            "three_quarter" => SectionClipMode::ThreeQuarter,
            _ => SectionClipMode::Half,
        };
        let clip_planes = planes
            .into_iter()
            .map(|[origin, normal, u_axis]| SectionClipPlane {
                origin,
                normal,
                u_axis,
            })
            .collect();
        Some((mode, clip_planes))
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
            GuiSectionViewAction::SwitchTwoPlaneMode(mode) => {
                session.mode = *mode;
                self.frame.section_view.active_section = Some(*mode);
            }
            other => self.apply_section_plane_edit(&mut session, other),
        }
        self.frame.section_view.session = Some(session);
        self.sync_section_preview_clipping();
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
                apply_origin_plane_axes(slot, *kind);
                advance_section_after_pick(session);
            }
            GuiSectionViewAction::PickWorkPlane(_) => advance_section_after_pick(session),
            _ => {}
        }
        load_draft_into_session(slot, session);
    }

    fn switch_section_plane(
        &mut self,
        session: &mut GuiSectionViewSession,
        target: usize,
        advance_stage: bool,
    ) {
        let cur = session.active_plane.min(1);
        save_session_into_draft(session, &mut self.frame.section_planes[cur]);
        session.active_plane = target.min(1);
        if advance_stage {
            advance_section_next_plane(session);
            if session.stage == GuiSectionStage::PickPlane2 {
                self.status_message =
                    format!("Select a second plane or face for {}", session.mode.label());
            }
        }
        load_draft_into_session(&self.frame.section_planes[session.active_plane], session);
    }

    fn accept_section_view_session(&mut self) {
        let Some(session) = self.frame.section_view.session.clone() else {
            return;
        };
        let cur = session.active_plane.min(1);
        save_session_into_draft(&session, &mut self.frame.section_planes[cur]);
        self.apply_accepted_section_view(session.mode);
        self.frame.section_view.active_section = Some(session.mode);
        self.end_section_view_session();
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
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
        self.frame.section_view.active_section = None;
        self.frame.section_view.existing_prompt_mode = None;
        self.frame.section_view.session = None;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::ExistingSectionView);
        if self.workspace.active_document_id().is_some()
            && let Err(err) = self.workspace.set_active_part_section_view(None, &[])
        {
            self.status_message = err.to_string();
        }
        self.sync_live_clipping_from_workspace();
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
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
        if self.workspace.active_part_section_view().is_none() {
            self.frame.section_view.active_section = None;
        }
        self.sync_live_clipping_from_workspace();
    }

    fn edit_existing_section_view(&mut self) {
        self.frame.section_view.existing_prompt_mode = None;
        let Some(mode) = self.frame.section_view.active_section else {
            return;
        };
        for draft in &mut self.frame.section_planes {
            bake_section_plane_draft(draft);
        }
        let stage = if mode == GuiSectionViewMode::Half {
            GuiSectionStage::EditPlane1
        } else {
            GuiSectionStage::EditTwoPlanes
        };
        let mut session = new_section_view_session(self.active_doc_raw(), mode, stage);
        load_draft_into_session(&self.frame.section_planes[0], &mut session);
        self.frame.section_view.session = Some(session);
        self.status_message = format!("Editing {}", mode.label());
    }

    fn replace_existing_section_view(&mut self) {
        let Some(mode) = self.frame.section_view.existing_prompt_mode.take() else {
            return;
        };
        if self.workspace.active_document_id().is_some() {
            let _ = self.workspace.set_active_part_section_view(None, &[]);
        }
        self.start_section_view_pick(mode);
        self.sync_live_clipping_from_workspace();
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
        self.start_section_view_pick(mode);
    }

    fn start_section_view_pick(&mut self, mode: GuiSectionViewMode) {
        self.frame.section_planes = default_plane_pair();
        self.frame.section_view.active_section = Some(mode);
        self.frame.section_view.existing_prompt_mode = None;
        let session =
            new_section_view_session(self.active_doc_raw(), mode, GuiSectionStage::PickPlane1);
        self.frame.section_view.session = Some(session);
        self.status_message = format!("Select a plane or face for {}", mode.label());
    }

    pub(super) fn active_doc_raw(&self) -> u64 {
        self.workspace
            .active_document_id()
            .map_or(0, DocumentId::raw)
    }
}

fn default_plane_pair() -> [SectionPlaneDraft; 2] {
    [
        SectionPlaneDraft::default(),
        SectionPlaneDraft::second_default(),
    ]
}

fn save_session_into_draft(session: &GuiSectionViewSession, draft: &mut SectionPlaneDraft) {
    draft.offset_mm = session.offset_mm;
    draft.angle_deg = session.angle_deg;
    draft.flipped = session.flipped;
    draft.manipulation = session.manipulation;
}

pub(super) fn load_draft_into_session(
    draft: &SectionPlaneDraft,
    session: &mut GuiSectionViewSession,
) {
    session.offset_mm = draft.offset_mm;
    session.angle_deg = draft.angle_deg;
    session.flipped = draft.flipped;
    session.manipulation = draft.manipulation;
}

pub(super) fn apply_origin_plane_axes(
    draft: &mut SectionPlaneDraft,
    kind: oblikovati_gui::GuiOriginPlaneKind,
) {
    match kind {
        oblikovati_gui::GuiOriginPlaneKind::Yz => {
            draft.normal = [1.0, 0.0, 0.0];
            draft.u_axis = [0.0, 1.0, 0.0];
        }
        oblikovati_gui::GuiOriginPlaneKind::Xz => {
            draft.normal = [0.0, 1.0, 0.0];
            draft.u_axis = [1.0, 0.0, 0.0];
        }
        oblikovati_gui::GuiOriginPlaneKind::Xy => {
            draft.normal = [0.0, 0.0, 1.0];
            draft.u_axis = [1.0, 0.0, 0.0];
        }
    }
}

fn bake_section_plane_draft(draft: &mut SectionPlaneDraft) {
    let [origin, normal, u_axis] = draft.to_transformed_axes();
    draft.origin = origin;
    draft.normal = normal;
    draft.u_axis = u_axis;
    draft.offset_mm = 0.0;
    draft.angle_deg = 0.0;
    draft.flipped = false;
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
    }
}

fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let len = Vec3::norm(v);
    if len <= 1e-12 {
        return [0.0, 0.0, 1.0];
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

fn rodrigues3(v: [f64; 3], axis: [f64; 3], rad: f64) -> [f64; 3] {
    let (c, s) = (rad.cos(), rad.sin());
    let kxv = Vec3::cross(axis, v);
    let kdv = axis[0] * v[0] + axis[1] * v[1] + axis[2] * v[2];
    [
        v[0] * c + kxv[0] * s + axis[0] * kdv * (1.0 - c),
        v[1] * c + kxv[1] * s + axis[1] * kdv * (1.0 - c),
        v[2] * c + kxv[2] * s + axis[2] * kdv * (1.0 - c),
    ]
}
