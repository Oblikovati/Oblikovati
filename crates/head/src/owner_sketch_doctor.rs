// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Diagnostics (Sketch Doctor) and Close Loop command handling on `DesktopOwner`.
use super::*;
use crate::sketch_inspect::sketch_doctor::{
    CloseLoopState, SketchDoctorState, diagnose::diagnose_sketch, sample_highlight,
};
use crate::sketch_tool::SketchToolState;
use oblikovati_gui::{
    GuiSketchDoctorAction, GuiSketchDoctorChecks, GuiSketchDoctorModal, GuiSketchDoctorStage,
    GuiSketchDoctorState, GuiSketchDoctorTreatment,
};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Dispatch a Sketch Diagnostics or Close Loop action from the GUI.
    pub fn sketch_doctor_from_gui(
        &mut self,
        action: GuiSketchDoctorAction,
    ) -> Result<bool, String> {
        use GuiSketchDoctorAction::*;
        match action {
            Open => self.open_sketch_doctor()?,
            OpenDiagnoseOptions => self.open_diagnose_options(),
            SetChecks(checks) => self.set_doctor_checks(checks),
            RunDiagnosis => self.run_sketch_diagnosis()?,
            CancelDiagnoseOptions => self.close_doctor_modal(),
            SelectFinding(id) => self.select_doctor_finding(id),
            SetHighlighted(shown) => self.set_doctor_highlighted(shown),
            NextStage => self.advance_doctor_stage(),
            PrevStage => self.retreat_doctor_stage(),
            SelectTreatment(treatment) => self.select_doctor_treatment(treatment),
            Finish => self.finish_sketch_doctor()?,
            AcknowledgeReturnToSketch | Cancel => self.close_sketch_doctor(),
            StartCloseLoopDirect => self.start_close_loop_direct()?,
            AcknowledgeCloseLoop => self.acknowledge_close_loop(),
            AcceptCloseLoop | CancelCloseLoop => self.finish_close_loop()?,
        }
        Ok(true)
    }

    /// Build the GUI snapshot for Sketch Diagnostics, Close Loop, and diagnostic highlight.
    pub(in crate::owner) fn gui_sketch_doctor_state(&self) -> GuiSketchDoctorState {
        match self.sketch_tool.as_ref() {
            Some(SketchToolState::SketchDoctor(tool)) => GuiSketchDoctorState {
                panel: Some(tool.to_gui_panel()),
                close_loop: None,
                highlight: self.doctor_highlight_snapshot(tool),
            },
            Some(SketchToolState::CloseLoop(tool)) => GuiSketchDoctorState {
                panel: None,
                close_loop: Some(tool.to_gui_panel()),
                highlight: None,
            },
            _ => GuiSketchDoctorState::default(),
        }
    }

    /// Highlighted entity IDs for the active Sketch Diagnostics finding, if highlight is visible.
    pub fn sketch_doctor_highlight_entities(&self) -> Option<Vec<SketchEntityId>> {
        let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_ref() else {
            return None;
        };
        if !tool.highlighted {
            return None;
        }
        tool.selected().map(|finding| finding.entities.clone())
    }

    /// Highlighted crossing points for the active Sketch Diagnostics finding, if highlight is visible.
    pub fn sketch_doctor_highlight_crossings(&self) -> Vec<[f64; 2]> {
        let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_ref() else {
            return Vec::new();
        };
        if !tool.highlighted {
            return Vec::new();
        }
        tool.selected()
            .map(|finding| finding.crossings.clone())
            .unwrap_or_default()
    }

    /// Whether Close Loop is currently in interactive curve-selection mode.
    pub fn close_loop_selecting(&self) -> bool {
        matches!(
            self.sketch_tool.as_ref(),
            Some(SketchToolState::CloseLoop(tool)) if !tool.instruction_open
        )
    }

    /// Number of curves selected in the active Close Loop session.
    pub fn close_loop_selected_curves(&self) -> Vec<SketchEntityId> {
        match self.sketch_tool.as_ref() {
            Some(SketchToolState::CloseLoop(tool)) => tool.selected_curves.clone(),
            _ => Vec::new(),
        }
    }

    fn doctor_highlight_snapshot(
        &self,
        tool: &SketchDoctorState,
    ) -> Option<oblikovati_gui::GuiSketchDoctorHighlight> {
        if !tool.highlighted {
            return None;
        }
        let finding = tool.selected()?;
        let session = self.files.workspace().session(tool.edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .ok()?
            .geometry();
        Some(sample_highlight(geometry, finding))
    }

    fn open_sketch_doctor(&mut self) -> Result<(), String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.retire_sketch_tool()?;
        self.sketch_tool = Some(SketchToolState::SketchDoctor(Box::new(
            SketchDoctorState::new(edit, generation),
        )));
        self.placement_notice("Sketch Diagnostics".into());
        Ok(())
    }

    fn open_diagnose_options(&mut self) {
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            tool.checks = GuiSketchDoctorChecks::all();
            tool.modal = Some(GuiSketchDoctorModal::DiagnoseOptions(tool.checks));
        }
    }

    fn set_doctor_checks(&mut self, checks: GuiSketchDoctorChecks) {
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            tool.checks = checks;
            if matches!(tool.modal, Some(GuiSketchDoctorModal::DiagnoseOptions(_))) {
                tool.modal = Some(GuiSketchDoctorModal::DiagnoseOptions(checks));
            }
        }
    }

    fn run_sketch_diagnosis(&mut self) -> Result<(), String> {
        let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_ref() else {
            return Ok(());
        };
        let (edit, checks) = (tool.edit, tool.checks);
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let findings = diagnose_sketch(geometry, checks);
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            tool.findings = findings;
            tool.stage = GuiSketchDoctorStage::Select;
            tool.modal = None;
            if let Some(first) = tool.findings.first() {
                tool.selected_finding = Some(first.id);
                tool.selected_treatment = first.treatments.first().copied();
                tool.highlighted = true;
            } else {
                tool.selected_finding = None;
                tool.selected_treatment = None;
                tool.highlighted = false;
            }
        }
        Ok(())
    }

    fn close_doctor_modal(&mut self) {
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            tool.modal = None;
        }
    }

    fn select_doctor_finding(&mut self, id: usize) {
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            tool.select_finding(id);
        }
    }

    fn set_doctor_highlighted(&mut self, shown: bool) {
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            tool.highlighted = shown;
        }
    }

    fn advance_doctor_stage(&mut self) {
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            if tool.selected_finding.is_none() {
                return;
            }
            tool.stage = match tool.stage {
                GuiSketchDoctorStage::Select => GuiSketchDoctorStage::Examine,
                GuiSketchDoctorStage::Examine => {
                    if tool.selected_treatment.is_none() {
                        tool.selected_treatment = tool
                            .selected()
                            .and_then(|finding| finding.treatments.first().copied());
                    }
                    GuiSketchDoctorStage::Treat
                }
                GuiSketchDoctorStage::Treat => GuiSketchDoctorStage::Treat,
            };
        }
    }

    fn retreat_doctor_stage(&mut self) {
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            tool.stage = match tool.stage {
                GuiSketchDoctorStage::Select => GuiSketchDoctorStage::Select,
                GuiSketchDoctorStage::Examine => GuiSketchDoctorStage::Select,
                GuiSketchDoctorStage::Treat => GuiSketchDoctorStage::Examine,
            };
        }
    }

    fn select_doctor_treatment(&mut self, treatment: GuiSketchDoctorTreatment) {
        if let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() {
            tool.selected_treatment = Some(treatment);
        }
    }

    fn finish_sketch_doctor(&mut self) -> Result<(), String> {
        let Some(SketchToolState::SketchDoctor(tool)) = self.sketch_tool.as_mut() else {
            return Ok(());
        };
        match tool.selected_treatment {
            Some(GuiSketchDoctorTreatment::EditSketch) => {
                tool.modal = Some(GuiSketchDoctorModal::ReturnToSketchEnvironment);
            }
            Some(GuiSketchDoctorTreatment::CloseLoop) => {
                let (edit, generation) = (tool.edit, tool.generation);
                self.sketch_tool = Some(SketchToolState::CloseLoop(Box::new(CloseLoopState::new(
                    edit, generation,
                ))));
                self.placement_notice("Select curves to close loop".into());
            }
            None => {}
        }
        Ok(())
    }

    fn close_sketch_doctor(&mut self) {
        self.sketch_tool = None;
        self.command_notice = Some(DesktopCommandNotice::Ready);
    }

    fn start_close_loop_direct(&mut self) -> Result<(), String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::CloseLoop(Box::new(CloseLoopState::new(
            edit, generation,
        ))));
        self.placement_notice("Select curves to close loop".into());
        Ok(())
    }

    fn acknowledge_close_loop(&mut self) {
        if let Some(SketchToolState::CloseLoop(tool)) = self.sketch_tool.as_mut() {
            tool.instruction_open = false;
        }
    }

    fn finish_close_loop(&mut self) -> Result<(), String> {
        if let Some(SketchToolState::CloseLoop(tool)) = self.sketch_tool.take() {
            self.clear_geometric_picks(tool.edit)?;
        }
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(())
    }

    /// Handle viewport events while Sketch Diagnostics is open.
    pub(super) fn process_sketch_doctor_event(
        &mut self,
        tool: Box<SketchDoctorState>,
        event: ViewportEvent,
    ) -> bool {
        if is_cancel_event(event) {
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        self.sketch_tool = Some(SketchToolState::SketchDoctor(tool));
        false
    }

    /// Handle viewport events while Close Loop is active.
    pub(super) fn process_close_loop_event(
        &mut self,
        mut tool: Box<CloseLoopState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if is_cancel_event(event) {
            let _ = self.clear_geometric_picks(tool.edit);
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        if tool.instruction_open {
            self.sketch_tool = Some(SketchToolState::CloseLoop(tool));
            return false;
        }
        let changed = match left_press_pixel(event) {
            Some(pixel) => self
                .close_loop_pick(&mut tool, pixel, window)
                .unwrap_or_else(|cause| {
                    self.command_notice = Some(DesktopCommandNotice::SelectionFailed { cause });
                    true
                }),
            None => false,
        };
        self.sketch_tool = Some(SketchToolState::CloseLoop(tool));
        changed
    }

    fn close_loop_pick(
        &mut self,
        tool: &mut CloseLoopState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let curves = super::sketch_picking::curve_context_candidates(
            geometry,
            tool.edit.plane,
            pixel,
            window,
        )?;
        let Some((hit, _)) = curves.first() else {
            return Ok(false);
        };
        let entity = hit.entity;
        if !tool.selected_curves.contains(&entity) {
            tool.selected_curves.push(entity);
            self.store_sketch_target(
                tool.edit,
                Some(SketchPickTarget::Entity(entity)),
                SelectionClickMode::Toggle,
            )?;
        }
        Ok(true)
    }
}

fn is_cancel_event(event: ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Escape,
            pressed: true,
            ..
        })
    )
}

fn left_press_pixel(event: ViewportEvent) -> Option<[i32; 2]> {
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            ..
        }) => Some(position),
        _ => None,
    }
}
