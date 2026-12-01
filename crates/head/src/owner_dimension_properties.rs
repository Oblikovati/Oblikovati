// SPDX-License-Identifier: GPL-2.0-only
//! Owner handlers for Sketch Dimension Properties and Document Dimension Settings.
use super::super::*;
use oblikovati_api::types::TOLERANCE_DEFAULT;
use oblikovati_gui::{
    GuiDimensionPropertiesEdit, GuiDimensionPropertiesSnapshot, GuiDocumentDimensionSettings,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    parameter::{CollectionSettings, is_fit_tolerance},
    quantity::Dimension,
    sketch::SketchConstraintId,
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
    pub(super) fn open_dimension_properties(&mut self) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Err("Dimension Properties: expected an active document".into());
        };
        let Some(edit) = self.active_sketch_edit() else {
            return Err("Dimension Properties: expected an active sketch edit".into());
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let constraint_id = session
            .selected_sketch_picks(edit.sketch)
            .into_iter()
            .find_map(|pick| match pick.target() {
                oblikovati_session::selection::SketchPickTarget::Dimension(id) => Some(id),
                _ => None,
            })
            .ok_or_else(|| "Dimension Properties: expected a selected dimension".to_string())?;
        let sketch = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?;
        let (parameter, _) = sketch
            .geometry()
            .dimension_source(constraint_id)
            .map_err(|cause| cause.to_string())?;
        self.dimension_properties_target =
            Some((document, edit.sketch.0, constraint_id.0, parameter));
        Ok(true)
    }

    pub(super) fn close_dimension_properties(&mut self) -> Result<bool, String> {
        self.dimension_properties_target = None;
        Ok(true)
    }

    pub(in crate::owner) fn dimension_properties_snapshot(
        &self,
    ) -> Option<GuiDimensionPropertiesSnapshot> {
        let (document, sketch_id, constraint_id, parameter) = self.dimension_properties_target?;
        if self.files.workspace().active_document() != Some(document) {
            return None;
        }
        let session = self.files.workspace().session(document).ok()?;
        let snapshot = session.snapshot();
        let sketch = snapshot.sketches.get(DocumentSketchId(sketch_id)).ok()?;
        let quantity = sketch
            .geometry()
            .measure_dimension(SketchConstraintId(constraint_id))
            .ok()?;
        let state = snapshot.parameters.get(parameter)?;
        let nominal_qty = state.current_value().unwrap_or(quantity);
        let is_angle = nominal_qty.dimension == Dimension::Angle;
        let nominal_display = if is_angle {
            nominal_qty.value.to_degrees()
        } else {
            snapshot.parameters.units().to_preferred(nominal_qty)
        };
        let display_unit = if is_angle {
            "deg".into()
        } else {
            snapshot
                .parameters
                .units()
                .preferred_name(quantity.dimension)
                .to_owned()
        };
        let settings = snapshot.parameters.settings();
        Some(GuiDimensionPropertiesSnapshot {
            document,
            sketch: sketch_id,
            constraint: constraint_id,
            parameter,
            name: state.name.clone(),
            is_angle,
            nominal_display,
            display_unit,
            working_scale: snapshot.parameters.units().working_scale(),
            precision: state.annotations.precision,
            tolerance: state.tolerance.clone(),
            model_value_type: state.model_value_type,
            decimal_comma: self.decimal_comma,
            document_settings: GuiDocumentDimensionSettings {
                dimension_display_type: settings.dimension_display_type,
                linear_dimension_precision: settings.linear_dimension_precision,
                angular_dimension_precision: settings.angular_dimension_precision,
                use_standard_tolerances: settings.use_standard_tolerances,
                export_standard_tolerances: settings.export_standard_tolerances,
                linear_standard_tolerance: settings.linear_standard_tolerance.clone(),
                angular_standard_tolerance: settings.angular_standard_tolerance.clone(),
            },
        })
    }

    pub(super) fn apply_dimension_properties(
        &mut self,
        edit: &GuiDimensionPropertiesEdit,
    ) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let current_name = session
            .snapshot()
            .parameters
            .get(edit.parameter)
            .map(|state| state.name.clone())
            .ok_or_else(|| {
                format!(
                    "parameter {}: expected an existing parameter",
                    edit.parameter
                )
            })?;
        if edit.name != current_name {
            validate_rename(&session.snapshot().parameters, edit.parameter, &edit.name)?;
        }
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Set Dimension and Tolerance Settings", |snapshot, _| {
                if edit.name != current_name {
                    snapshot
                        .parameters
                        .rename(edit.parameter, &edit.name)
                        .map_err(|cause| cause.to_string())?;
                }
                let mut tolerance = edit.tolerance.clone();
                if is_fit_tolerance(tolerance.type_) {
                    snapshot
                        .parameters
                        .set_fits(
                            edit.parameter,
                            &tolerance.hole_tolerance,
                            &tolerance.shaft_tolerance,
                        )
                        .map_err(|cause| cause.to_string())?;
                    if let Some(resolved) = snapshot.parameters.get(edit.parameter) {
                        tolerance.upper = resolved.tolerance.upper;
                        tolerance.lower = resolved.tolerance.lower;
                    }
                }
                if tolerance.type_.0 == 0 || tolerance.type_ == TOLERANCE_DEFAULT {
                    snapshot
                        .parameters
                        .set_tolerance_default(edit.parameter)
                        .map_err(|cause| cause.to_string())?;
                } else {
                    snapshot
                        .parameters
                        .set_tolerance(edit.parameter, tolerance)
                        .map_err(|cause| cause.to_string())?;
                }
                if let Some(state) = snapshot.parameters.get(edit.parameter) {
                    let mut annotations = state.annotations.clone();
                    annotations.precision = edit.precision;
                    snapshot
                        .parameters
                        .set_annotations(edit.parameter, annotations)
                        .map_err(|cause| cause.to_string())?;
                }
                snapshot
                    .parameters
                    .set_model_value_type(edit.parameter, edit.model_value_type)
                    .map_err(|cause| cause.to_string())?;
                Ok::<(), String>(())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    pub(super) fn apply_document_dimension_settings(
        &mut self,
        settings: &GuiDocumentDimensionSettings,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Err("Document Settings: expected an active document".into());
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Document Settings", |snapshot, _| {
                let mut next = snapshot.parameters.settings().clone();
                next.dimension_display_type = settings.dimension_display_type;
                next.linear_dimension_precision = settings.linear_dimension_precision;
                next.angular_dimension_precision = settings.angular_dimension_precision;
                next.use_standard_tolerances = settings.use_standard_tolerances;
                next.export_standard_tolerances = settings.export_standard_tolerances;
                next.linear_standard_tolerance
                    .clone_from(&settings.linear_standard_tolerance);
                next.angular_standard_tolerance
                    .clone_from(&settings.angular_standard_tolerance);
                apply_settings_and_properties(snapshot, next)
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    /// Configure whether dimension values format with a decimal comma.
    pub fn set_decimal_comma(&mut self, enabled: bool) {
        self.decimal_comma = enabled;
    }

    pub(in crate::owner) fn dimension_display_type(
        &self,
    ) -> oblikovati_api::types::DimensionDisplayType {
        let Some(document) = self.files.workspace().active_document() else {
            return oblikovati_api::types::DIMENSION_DISPLAY_VALUE;
        };
        let Ok(session) = self.files.workspace().session(document) else {
            return oblikovati_api::types::DIMENSION_DISPLAY_VALUE;
        };
        session
            .snapshot()
            .parameters
            .settings()
            .dimension_display_type
    }

    pub(super) fn set_dimension_display_type(
        &mut self,
        mode: oblikovati_api::types::DimensionDisplayType,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Err("Dimension Display: expected an active document".into());
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Dimension Display", |snapshot, _| {
                let mut next = snapshot.parameters.settings().clone();
                next.dimension_display_type = mode;
                apply_settings_and_properties(snapshot, next)
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    pub(super) fn dimension_prompt(&mut self, ready: bool) {
        let message = if ready {
            "Dimension: click to place the label, or select a second line for an angle."
        } else {
            "Dimension: select points, a line, a circle, an arc, an ellipse, or two lines. Escape cancels."
        };
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: message.into(),
        });
    }
}

fn apply_settings_and_properties(
    snapshot: &mut oblikovati_model::history::DocumentSnapshot,
    next: CollectionSettings,
) -> Result<(), String> {
    snapshot
        .parameters
        .set_settings(next.clone())
        .map_err(|cause| cause.to_string())?;
    snapshot
        .properties
        .sync_standard_tolerance_properties(&next)
        .map_err(|cause| cause.to_string())
}

fn validate_rename(
    parameters: &oblikovati_model::parameter::ParameterCollection<u64>,
    id: u64,
    new_name: &str,
) -> Result<(), String> {
    let valid_chars = !new_name.is_empty()
        && new_name
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
        && new_name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    if !valid_chars {
        return Err("Variable name contains invalid characters.".into());
    }
    if parameters
        .find(new_name)
        .is_some_and(|existing| existing != id)
    {
        return Err(format!("Variable name {new_name} is already used."));
    }
    Ok(())
}
