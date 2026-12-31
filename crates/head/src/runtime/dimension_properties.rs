// SPDX-License-Identifier: GPL-2.0-only
//! The values of the Dimension Properties window, and its change of the document (#4430).

use super::DesktopRuntime;
use oblikovati_api::types::{MODEL_VALUE_NOMINAL, ModelValueType, TOLERANCE_DEFAULT, Tolerance};
use oblikovati_api::wire::{METHOD_PARAMETERS_SET_SETTINGS, ParameterSettingsUpdateArgs};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_foundation::{Dimension, ToleranceFormat};
use oblikovati_gui::{
    GuiCommandState, GuiDimensionChange, GuiDimensionProperties, GuiDimensionPropertiesChange,
};
use oblikovati_workspace::{DocumentFiles, ParameterSheet};

const CHANGE: &str = "Set Dimension and Tolerance Settings";
const MILLIMETERS_PER_CENTIMETER: f64 = 10.0;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_dimension_properties(&mut self) -> Result<(), String> {
        let selected = self.workspace.selected_sketch_dimensions();
        let [(dimension, _)] = selected[..] else {
            let found = selected.len();
            return Err(format!(
                "Dimension Properties: expected one selected dimension, got {found}"
            ));
        };
        let name = self.name_of_dimension(dimension)?;
        let sheet = self.sheet_of_front()?;
        let parameter = sheet.find(&name).ok_or_else(|| {
            format!("Dimension Properties: expected a parameter for dimension {name}")
        })?;
        self.frame.dimension_properties = Some(self.dimension_values(parameter)?);
        Ok(())
    }

    fn name_of_dimension(&self, dimension: u64) -> Result<String, String> {
        let mut rows = self.frame.annotations.iter();
        let name = rows.find_map(|row| match row {
            SketchAnnotation::Dimension(label) if label.constraint == dimension => {
                Some(label.parameter.clone())
            }
            _ => None,
        });
        name.ok_or_else(|| {
            format!("Dimension Properties: expected a visible text for dimension {dimension}")
        })
    }

    /// Read the values again after a change of the document. The window closes with its dimension.
    pub(super) fn refresh_dimension_properties(&mut self) {
        let front = self.workspace.active_document_id().map(|id| id.raw());
        let Some(open) = &self.frame.dimension_properties else {
            return;
        };
        if front != Some(open.document) {
            return;
        }
        // Each API call reads the values again; only the user closes a refusal.
        let refusal = open.refusal.clone();
        let values = self.dimension_values(open.parameter).ok();
        self.frame.dimension_properties =
            values.map(|values| GuiDimensionProperties { refusal, ..values });
    }

    pub(super) fn apply_dimension_properties(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id().map(|id| id.raw());
        let open = self.frame.dimension_properties.as_ref();
        let open = open.filter(|open| Some(open.document) == front);
        commands.dimension_properties = open.cloned();
    }

    /// Give the values of the window to the document; a refusal stays in the window.
    pub(super) fn change_dimension(
        &mut self,
        change: &GuiDimensionPropertiesChange,
    ) -> Result<(), String> {
        self.require_active(change.document)?;
        if let Err(cause) = self
            .workspace
            .edit_parameters(CHANGE, |sheet, _| apply(sheet, change))
        {
            self.record_dimension_refusal(&cause);
            return Err(cause);
        }
        self.sync_display_from_workspace()?;
        self.show_dimension_change(change.close);
        Ok(())
    }

    fn show_dimension_change(&mut self, close: bool) {
        self.forget_dimension_refusal();
        if close {
            self.frame.dimension_properties = None;
        }
        self.refresh_dimension_properties();
        self.status_message = CHANGE.into();
    }

    /// Close the window. The status bar tells the name of a change only while the window is open.
    pub(super) fn close_dimension_properties(&mut self) {
        self.frame.dimension_properties = None;
        if self.status_message == CHANGE {
            self.status_message = "Ready".into();
        }
    }

    fn record_dimension_refusal(&mut self, cause: &str) {
        if let Some(open) = &mut self.frame.dimension_properties {
            open.refusal = Some(cause.to_owned());
        }
    }

    pub(super) fn forget_dimension_refusal(&mut self) {
        if let Some(open) = &mut self.frame.dimension_properties {
            open.refusal = None;
        }
    }

    /// Choose what the texts of all dimensions in the document show.
    pub(super) fn set_dimension_display(&mut self, display: &str) -> Result<(), String> {
        let change = ParameterSettingsUpdateArgs {
            dimension_display_type: Some(Box::new(display.to_owned())),
            ..Default::default()
        };
        self.run_wire_change(METHOD_PARAMETERS_SET_SETTINGS, &change)
    }

    pub(super) fn dimension_display(&self) -> Result<String, String> {
        let settings = self.sheet_of_front()?.settings_info()?;
        Ok(settings.dimension_display_type)
    }

    fn sheet_of_front(&self) -> Result<&ParameterSheet, String> {
        let document = self.workspace.active_document();
        let sheet = document.and_then(|document| document.parameters());
        sheet.ok_or_else(|| "Dimension Properties: expected a document with parameters".into())
    }

    fn dimension_values(&self, parameter: u64) -> Result<GuiDimensionProperties, String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Dimension Properties: expected an open document")?;
        let mut values = values_of(self.sheet_of_front()?, parameter)?;
        values.document = document.raw();
        values.decimal_comma = self.workspace.sketch_options().decimal_comma;
        Ok(values)
    }
}

/// The size of one display unit in the units of the model.
fn unit_size(sheet: &ParameterSheet, dimension: Dimension) -> f64 {
    sheet.units().from_preferred(1.0, dimension).value
}

fn nominal(
    sheet: &ParameterSheet,
    parameter: u64,
) -> Result<oblikovati_foundation::Quantity, String> {
    let value = sheet.get(parameter).and_then(|state| state.current_value());
    value.ok_or_else(|| format!("parameter {parameter}: expected a size without an error"))
}

fn values_of(sheet: &ParameterSheet, parameter: u64) -> Result<GuiDimensionProperties, String> {
    let nominal = nominal(sheet, parameter)?;
    let state = sheet
        .get(parameter)
        .ok_or_else(|| format!("parameter {parameter}: expected a parameter"))?;
    let size = unit_size(sheet, nominal.dimension);
    Ok(GuiDimensionProperties {
        parameter,
        name: state.name.clone(),
        is_angle: nominal.dimension == Dimension::Angle,
        nominal: sheet.units().to_preferred(nominal),
        unit: sheet.units().preferred_name(nominal.dimension).to_owned(),
        millimeters: unit_centimeters(sheet, nominal.dimension) * MILLIMETERS_PER_CENTIMETER,
        precision: state.annotations.precision,
        tolerance: scaled_tolerance(&state.tolerance, size),
        evaluated: state.model_value_type,
        settings: sheet.settings_info()?,
        ..GuiDimensionProperties::default()
    })
}

fn scaled_tolerance(tolerance: &Tolerance, size: f64) -> Tolerance {
    Tolerance {
        upper: tolerance.upper / size,
        lower: tolerance.lower / size,
        ..tolerance.clone()
    }
}

/// The length of one preferred unit. An angle has no length, thus its factor is 1.
fn unit_centimeters(sheet: &ParameterSheet, dimension: Dimension) -> f64 {
    match dimension {
        Dimension::Angle => 1.0,
        _ => unit_size(sheet, dimension) * sheet.units().working_scale(),
    }
}

fn apply(sheet: &mut ParameterSheet, change: &GuiDimensionPropertiesChange) -> Result<(), String> {
    if let Some(settings) = &change.settings {
        sheet.replace_settings(settings)?;
    }
    let Some(dimension) = &change.dimension else {
        return Ok(());
    };
    let id = change.parameter;
    rename(sheet, id, &dimension.name)?;
    let noted = sheet.edit_annotations(id, |notes| notes.precision = dimension.precision);
    noted.map_err(|cause| cause.to_string())?;
    set_tolerance(sheet, id, dimension)?;
    set_evaluated(sheet, id, dimension.evaluated)
}

fn rename(sheet: &mut ParameterSheet, id: u64, name: &str) -> Result<(), String> {
    if sheet.find(name).is_some_and(|owner| owner != id) {
        return Err(format!("Variable name {name} is already used."));
    }
    let renamed = sheet.rename(id, name);
    renamed.map_err(|_| "Variable name contains invalid characters.".to_owned())
}

fn set_tolerance(
    sheet: &mut ParameterSheet,
    id: u64,
    change: &GuiDimensionChange,
) -> Result<(), String> {
    let tolerance = &change.tolerance;
    if tolerance.type_ == TOLERANCE_DEFAULT {
        return sheet.set_tolerance_default(id).map_err(|e| e.to_string());
    }
    if ToleranceFormat::is_fit_tolerance(tolerance.type_) {
        return apply_fit_tolerance(sheet, id, tolerance);
    }
    let size = unit_size(sheet, nominal(sheet, id)?.dimension);
    let mut stored = tolerance.clone();
    (stored.upper, stored.lower) = (stored.upper * size, stored.lower * size);
    sheet.set_tolerance(id, stored).map_err(|e| e.to_string())
}

fn apply_fit_tolerance(sheet: &mut ParameterSheet, id: u64, tol: &Tolerance) -> Result<(), String> {
    sheet
        .set_fits(id, &tol.hole_tolerance, &tol.shaft_tolerance)
        .map_err(|e| e.to_string())?;
    let zone = sheet
        .get(id)
        .map(|s| s.tolerance.clone())
        .unwrap_or_default();
    let next = Tolerance {
        type_: tol.type_,
        ..zone
    };
    sheet.set_tolerance(id, next).map_err(|e| e.to_string())
}

fn set_evaluated(
    sheet: &mut ParameterSheet,
    id: u64,
    evaluated: ModelValueType,
) -> Result<(), String> {
    let chosen = if evaluated == ModelValueType::default() {
        MODEL_VALUE_NOMINAL
    } else {
        evaluated
    };
    let done = sheet.set_model_value_type(id, chosen);
    done.map_err(|cause| cause.to_string())
}
