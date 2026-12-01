// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Insert -> ACAD (Drawing Import) command handling on `DesktopOwner`.
use super::*;
use crate::sketch_inspect::acad_import::SketchAcadImportState;
use crate::sketch_inspect::acad_import::build::{AcadImportBuildOptions, append_dxf_entities};
use crate::sketch_inspect::acad_import::dxf::{detect_dxf_unit, parse_ascii_dxf};
use crate::sketch_tool::SketchToolState;
use oblikovati_gui::{
    GuiAcadImportUnit, GuiAcadUnitMode, GuiSketchAcadImportAction, GuiSketchAcadImportStage,
    GuiSketchAcadImportState,
};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Dispatch a 2D Sketch Insert -> ACAD action from the GUI.
    pub fn sketch_acad_import_from_gui(
        &mut self,
        action: GuiSketchAcadImportAction,
    ) -> Result<bool, String> {
        use GuiSketchAcadImportAction::*;
        match action {
            Open => self.open_sketch_acad_import()?,
            SelectFile(path) => self.select_sketch_acad_file(path),
            CancelFilePicker | CancelOptions => self.cancel_sketch_acad_import(),
            SetUnitMode(mode) => self.set_acad_unit_mode(mode),
            SetUnit(unit) => self.set_acad_unit(unit),
            SetConstrainEndPoints(enabled) => self.set_acad_constrain_end_points(enabled),
            SetApplyGeometricConstraints(enabled) => {
                self.set_acad_apply_geometric_constraints(enabled)
            }
            SetImportParametricConstraints(enabled) => {
                self.set_acad_import_parametric_constraints(enabled)
            }
            Finish => self.finish_sketch_acad_import()?,
        }
        Ok(true)
    }

    /// Build the GUI snapshot for 2D Sketch Insert -> ACAD.
    pub(in crate::owner) fn gui_sketch_acad_import_state(&self) -> GuiSketchAcadImportState {
        match self.sketch_tool.as_ref() {
            Some(SketchToolState::AcadImport(tool)) => tool.to_gui(),
            _ => GuiSketchAcadImportState::default(),
        }
    }

    fn open_sketch_acad_import(&mut self) -> Result<(), String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::AcadImport(Box::new(
            SketchAcadImportState::new(edit, generation),
        )));
        self.placement_notice("Select drawing file to import".into());
        Ok(())
    }

    fn select_sketch_acad_file(&mut self, path: String) {
        let Some(SketchToolState::AcadImport(tool)) = self.sketch_tool.as_mut() else {
            return;
        };
        let detected = std::fs::read(&path)
            .map(|bytes| detect_dxf_unit(&bytes))
            .unwrap_or(GuiAcadImportUnit::Millimeters);
        tool.selected_file = path;
        tool.detected_unit = detected;
        tool.specified_unit = detected;
        tool.unit_mode = GuiAcadUnitMode::Detected;
        tool.constrain_end_points = false;
        tool.apply_geometric_constraints = false;
        tool.import_parametric_constraints = false;
        tool.error = None;
        tool.stage = GuiSketchAcadImportStage::DestinationOptions;
        self.placement_notice("Import Destination Options".into());
    }

    fn cancel_sketch_acad_import(&mut self) {
        self.sketch_tool = None;
        self.command_notice = Some(DesktopCommandNotice::Ready);
    }

    fn set_acad_unit_mode(&mut self, mode: GuiAcadUnitMode) {
        if let Some(SketchToolState::AcadImport(tool)) = self.sketch_tool.as_mut() {
            tool.unit_mode = mode;
        }
    }

    fn set_acad_unit(&mut self, unit: GuiAcadImportUnit) {
        if let Some(SketchToolState::AcadImport(tool)) = self.sketch_tool.as_mut() {
            tool.specified_unit = unit;
        }
    }

    fn set_acad_constrain_end_points(&mut self, enabled: bool) {
        if let Some(SketchToolState::AcadImport(tool)) = self.sketch_tool.as_mut() {
            tool.constrain_end_points = enabled;
            if !enabled {
                tool.apply_geometric_constraints = false;
            } else {
                tool.import_parametric_constraints = false;
            }
        }
    }

    fn set_acad_apply_geometric_constraints(&mut self, enabled: bool) {
        if let Some(SketchToolState::AcadImport(tool)) = self.sketch_tool.as_mut()
            && tool.constrain_end_points
        {
            tool.apply_geometric_constraints = enabled;
        }
    }

    fn set_acad_import_parametric_constraints(&mut self, enabled: bool) {
        if let Some(SketchToolState::AcadImport(tool)) = self.sketch_tool.as_mut()
            && !tool.constrain_end_points
        {
            tool.import_parametric_constraints = enabled;
        }
    }

    fn finish_sketch_acad_import(&mut self) -> Result<(), String> {
        let Some(SketchToolState::AcadImport(tool)) = self.sketch_tool.take() else {
            return Ok(());
        };
        let raw = match std::fs::read(&tool.selected_file) {
            Ok(bytes) => bytes,
            Err(cause) => {
                let mut tool = tool;
                tool.error = Some(format!("Unable to read drawing: {cause}"));
                self.sketch_tool = Some(SketchToolState::AcadImport(tool));
                return Ok(());
            }
        };
        let parsed = match parse_ascii_dxf(&raw) {
            Ok(parsed) => parsed,
            Err(cause) => {
                let mut tool = tool;
                tool.error = Some(cause);
                self.sketch_tool = Some(SketchToolState::AcadImport(tool));
                return Ok(());
            }
        };
        let options = AcadImportBuildOptions {
            scale_to_cm: tool.effective_unit().to_cm_factor(),
            constrain_end_points: tool.constrain_end_points,
            apply_geometric_constraints: tool.constrain_end_points
                && tool.apply_geometric_constraints,
        };
        let sketch_id = tool.edit.sketch;
        let mut commands = self
            .files
            .commands(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        commands
            .run("Import Drawing", |snapshot, ids| {
                let mut geom = snapshot
                    .sketches
                    .get(sketch_id)
                    .map_err(|cause| cause.to_string())?
                    .geometry()
                    .clone();
                let params = snapshot.parameters.clone();
                append_dxf_entities(
                    &mut geom,
                    sketch_id,
                    ids,
                    &params,
                    &parsed.entities,
                    options,
                )?;
                snapshot
                    .sketches
                    .replace_geometry(sketch_id, geom)
                    .map_err(|cause| cause.to_string())?;
                Ok::<(), String>(())
            })
            .map_err(|cause| cause.to_string())?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(())
    }

    /// Handle viewport events while 2D Sketch drawing import is active.
    pub(super) fn process_sketch_acad_import_event(
        &mut self,
        tool: Box<SketchAcadImportState>,
        event: ViewportEvent,
    ) -> bool {
        if is_cancel_event(event) {
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        self.sketch_tool = Some(SketchToolState::AcadImport(tool));
        false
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
