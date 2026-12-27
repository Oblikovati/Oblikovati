// SPDX-License-Identifier: GPL-2.0-only
//! The Document Settings panel shows the settings of the active document and changes only them.

use super::DesktopRuntime;
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        DocumentUnitsInfo, GetDisplaySettingsArgs, ListDisplayModesResult,
        METHOD_DOCUMENT_GET_DISPLAY_SETTINGS, METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS, METHOD_DOCUMENTS_GET_UNITS,
        METHOD_DOCUMENTS_SET_UNITS, METHOD_PARAMETERS_GET_SETTINGS, METHOD_PARAMETERS_SET_SETTINGS,
        METHOD_VIEW_LIST_DISPLAY_MODES, ParameterSettingsInfo, ParameterSettingsUpdateArgs,
        SetDisplaySettingsArgs, SetDocumentUnitsArgs, SetSketchSettingsArgs,
    },
};
use oblikovati_command_core::{PanelLifecycleActions, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiDocumentSettings, document_settings_pages, read_document_settings};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Without this, the panel shows millimetres for each document, and OK writes them.
    pub(super) fn fill_document_settings_panel(&mut self) {
        let Some(mut spec) = self.shell.property_panel().spec().cloned() else {
            return;
        };
        match self.document_settings() {
            Ok(settings) => spec.sections = document_settings_pages(&settings),
            Err(reason) => self.status_message = reason,
        }
        spec.actions = unchanged_actions();
        self.shell.update_property_panel(spec);
    }

    /// The first change of the user gives the panel its buttons OK, Apply, and Cancel.
    pub(super) fn offer_changed_document_settings(&mut self) {
        if let Some(mut spec) = self.shell.property_panel().spec().cloned() {
            spec.actions = PanelLifecycleActions::default();
            self.shell.update_property_panel(spec);
        }
    }

    pub(super) fn apply_document_settings(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let panel = spec.ok_or("Document Settings: expected an open panel, got none")?;
        let document = self.settings_document()?;
        let before = self.document_settings()?;
        let after = read_document_settings(panel, before.clone())?;
        if after.display != before.display {
            self.write_display_settings(&after.display)?;
        }
        self.write_document_settings(document, &before, &after)?;
        self.apply_non_undo_settings(&before, &after);
        Ok(format!(
            "Applied Document Settings ({}/{})",
            after.units.length_unit, after.units.angle_unit
        ))
    }

    fn write_display_settings(
        &mut self,
        settings: &oblikovati_api::wire::DisplaySettingsView,
    ) -> Result<(), String> {
        let args = SetDisplaySettingsArgs {
            settings: settings.clone(),
            ..Default::default()
        };
        self.call_workspace_json(METHOD_DOCUMENT_SET_DISPLAY_SETTINGS, &args)
            .map(drop)
    }

    fn apply_non_undo_settings(
        &mut self,
        before: &GuiDocumentSettings,
        after: &GuiDocumentSettings,
    ) {
        self.workspace
            .preferences_mut()
            .options
            .auto_recompute_downstream = after.recompute;
        if after.defer_updates != before.defer_updates {
            self.set_drawing_defers_updates(after.defer_updates == Some(true));
        }
    }

    /// The settings that the file keeps change in one undo step.
    fn write_document_settings(
        &mut self,
        document: DocumentId,
        before: &GuiDocumentSettings,
        after: &GuiDocumentSettings,
    ) -> Result<(), String> {
        let units = (after.units != before.units).then_some(&after.units);
        let sketch = changed(&before.sketch, &after.sketch);
        let tolerances = changed(&before.tolerances, &after.tolerances);
        if units.is_none() && sketch.is_none() && tolerances.is_none() {
            return Ok(());
        }
        self.in_one_step("Document Settings", |rt| {
            rt.commit_settings_step(document, units, sketch, tolerances)
        })
    }

    fn commit_settings_step(
        &mut self,
        document: DocumentId,
        units: Option<&DocumentUnitsInfo>,
        sketch: Option<&oblikovati_api::types::SketchSettings>,
        tolerances: Option<&ParameterSettingsInfo>,
    ) -> Result<(), String> {
        if let Some(units) = units {
            self.call_workspace_json(METHOD_DOCUMENTS_SET_UNITS, &unit_changes(units))?;
        }
        if let Some(settings) = sketch {
            self.commit_sketch_settings(document, settings)?;
        }
        if let Some(settings) = tolerances {
            let changes = tolerance_changes(settings);
            self.call_workspace_json(METHOD_PARAMETERS_SET_SETTINGS, &changes)?;
        }
        Ok(())
    }

    fn commit_sketch_settings(
        &mut self,
        document: DocumentId,
        settings: &oblikovati_api::types::SketchSettings,
    ) -> Result<(), String> {
        let args = SetSketchSettingsArgs {
            document: document.raw(),
            settings: settings.clone(),
        };
        self.call_workspace_json(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, &args)?;
        Ok(())
    }

    fn settings_document(&self) -> Result<DocumentId, String> {
        let document = self.workspace.active_document_id();
        document.ok_or_else(|| "Document Settings: expected an open document, got none".into())
    }

    fn document_settings(&mut self) -> Result<GuiDocumentSettings, String> {
        self.settings_document()?;
        let nothing = EmptyObject::default();
        let defer_updates = self.drawing_defers_updates();
        let tolerances = self.read_tolerance_settings(defer_updates)?;
        let recompute = self
            .workspace
            .preferences()
            .options
            .auto_recompute_downstream;
        Ok(GuiDocumentSettings {
            display: self.read_display_settings()?,
            display_modes: self.read_display_mode_list()?,
            units: self.read_reply(METHOD_DOCUMENTS_GET_UNITS, &nothing)?,
            sketch: self.active_sketch_settings(),
            recompute,
            tolerances,
            defer_updates,
        })
    }

    fn read_tolerance_settings(
        &mut self,
        defer_updates: Option<bool>,
    ) -> Result<Option<ParameterSettingsInfo>, String> {
        match defer_updates {
            Some(_) => Ok(None),
            None => self
                .read_reply(METHOD_PARAMETERS_GET_SETTINGS, &EmptyObject::default())
                .map(Some),
        }
    }

    fn read_display_settings(
        &mut self,
    ) -> Result<oblikovati_api::wire::DisplaySettingsView, String> {
        self.read_reply(
            METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
            &GetDisplaySettingsArgs::default(),
        )
    }

    fn read_display_mode_list(
        &mut self,
    ) -> Result<Vec<(String, oblikovati_api::types::DisplayModeEnum)>, String> {
        let modes: ListDisplayModesResult =
            self.read_reply(METHOD_VIEW_LIST_DISPLAY_MODES, &EmptyObject::default())?;
        Ok(modes
            .modes
            .unwrap_or_default()
            .into_iter()
            .map(|it| (it.name, it.mode))
            .collect())
    }
}

/// Before a change there is nothing to apply and nothing to cancel, only a panel to close.
fn unchanged_actions() -> PanelLifecycleActions {
    PanelLifecycleActions {
        can_apply: false,
        can_cancel: false,
        ok_label: "Close",
        ..PanelLifecycleActions::default()
    }
}

fn unit_changes(units: &DocumentUnitsInfo) -> SetDocumentUnitsArgs {
    SetDocumentUnitsArgs {
        length_unit: Some(Box::new(units.length_unit.clone())),
        angle_unit: Some(Box::new(units.angle_unit.clone())),
        length_display_precision: Some(Box::new(units.length_display_precision)),
        angle_display_precision: Some(Box::new(units.angle_display_precision)),
        ..SetDocumentUnitsArgs::default()
    }
}

fn tolerance_changes(settings: &ParameterSettingsInfo) -> ParameterSettingsUpdateArgs {
    ParameterSettingsUpdateArgs {
        linear_standard_tolerance: Some(Box::new(settings.linear_standard_tolerance.clone())),
        angular_standard_tolerance: Some(Box::new(settings.angular_standard_tolerance.clone())),
        use_standard_tolerances: Some(Box::new(settings.use_standard_tolerances)),
        export_standard_tolerances: Some(Box::new(settings.export_standard_tolerances)),
        linear_dimension_precision: Some(Box::new(settings.linear_dimension_precision)),
        angular_dimension_precision: Some(Box::new(settings.angular_dimension_precision)),
        ..ParameterSettingsUpdateArgs::default()
    }
}

/// The new value of a group of settings, when it is different.
fn changed<'a, T: PartialEq>(before: &Option<T>, after: &'a Option<T>) -> Option<&'a T> {
    after.as_ref().filter(|_| after != before)
}
