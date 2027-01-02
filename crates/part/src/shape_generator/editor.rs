// SPDX-License-Identifier: GPL-2.0-only
//! Declarative document editor for the Shape Generator study attached to a part (#4424).

use super::{
    ShapeGeneratorMeshSettings, ShapeGeneratorSettings, ShapeGeneratorStudy,
    solver::evaluate_readiness, types::MassTargetMode,
};
use crate::{
    PartDocument,
    document_editor::{DocumentEditor, EditorTool, EditorValues},
    eval::EvaluatedPart,
};
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec,
};
use oblikovati_foundation::{Diagnostic, DomainError, Severity};

pub(crate) const COMMAND: &str = "Manage.ShapeGenerator";

const MODE_REDUCE: &str = "Reduce Mass By (%)";
const MODE_TARGET: &str = "Target Mass (kg)";
const MODES: [&str; 2] = [MODE_REDUCE, MODE_TARGET];

const FIELD_NAME: &str = "name";
const FIELD_MODE: &str = "target_mode";
const FIELD_REDUCTION: &str = "target_reduction_percent";
const FIELD_TARGET_MASS: &str = "target_mass_kg";
const FIELD_MIN_MEMBER_ON: &str = "minimum_member_size_enabled";
const FIELD_MIN_MEMBER_MM: &str = "minimum_member_size_mm";
const FIELD_MESH_RES: &str = "mesh_resolution_percent";
const FIELD_AVG_ELEM: &str = "average_element_size";
const FIELD_MIN_ELEM: &str = "minimum_element_size";
const FIELD_GRADING: &str = "grading_factor";
const FIELD_TURN_ANGLE: &str = "maximum_turn_angle_deg";

impl PartDocument {
    pub(crate) fn shape_generator_editor(
        &self,
        evaluated: &EvaluatedPart,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        let study = self.shape_generator_study().cloned().unwrap_or_default();
        let solids = evaluated
            .evaluation()
            .ordered_bodies()
            .filter(|body| !body.is_surface())
            .count();
        Ok(Box::new(EditorTool(ShapeGeneratorEditor {
            study,
            solid_body_count: solids,
        })))
    }

    /// Store the edited Shape Generator study settings on this part document.
    pub(crate) fn adopt_shape_generator(
        &mut self,
        values: &EditorValues,
    ) -> Result<(), DomainError> {
        let mut study = self.shape_generator_study().cloned().unwrap_or_default();
        apply_editor_values(&mut study, values)?;
        validate_study_inputs(&study).map_err(|cause| DomainError::Validation {
            subject: "shapeGenerator".into(),
            expected: cause,
        })?;
        self.set_shape_generator_study(Some(study));
        Ok(())
    }
}

struct ShapeGeneratorEditor {
    study: ShapeGeneratorStudy,
    solid_body_count: usize,
}

impl ShapeGeneratorEditor {
    fn study_section(&self) -> PanelSection {
        let readiness = evaluate_readiness(&self.study, self.solid_body_count);
        let note = readiness_note(&readiness.status, &readiness.warnings);
        let mut controls = study_controls(&self.study);
        controls.push(PanelControlSpec::Note {
            id: "readiness".into(),
            text: note,
        });
        PanelSection {
            id: "study".into(),
            title: "Study".into(),
            collapsed: false,
            controls,
        }
    }

    fn mesh_section(&self) -> PanelSection {
        PanelSection {
            id: "mesh".into(),
            title: "Mesh Settings".into(),
            collapsed: true,
            controls: mesh_controls(&self.study.mesh_settings),
        }
    }
}

fn study_controls(study: &ShapeGeneratorStudy) -> Vec<PanelControlSpec> {
    let s = &study.settings;
    let mut controls = vec![
        text_input(FIELD_NAME, "Study Name", &study.name, true),
        mode_choice(s.target_mode),
        num_input(FIELD_REDUCTION, "Reduction (%)", s.target_reduction_percent),
        num_input(FIELD_TARGET_MASS, "Target Mass (kg)", s.target_mass_kg),
    ];
    controls.extend(member_controls(s));
    controls
}

fn member_controls(s: &ShapeGeneratorSettings) -> [PanelControlSpec; 3] {
    let on = s.minimum_member_size_enabled;
    let mm = s.minimum_member_size_mm;
    let res = s.mesh_resolution_percent;
    [
        toggle(FIELD_MIN_MEMBER_ON, "Minimum Member Size", on),
        text_input(FIELD_MIN_MEMBER_MM, "Member Size", &format_size(mm), false),
        num_input(FIELD_MESH_RES, "Mesh Resolution (%)", res),
    ]
}

fn mesh_controls(m: &ShapeGeneratorMeshSettings) -> Vec<PanelControlSpec> {
    let avg = m.average_element_size;
    let min = m.minimum_element_size;
    let grad = m.grading_factor;
    let turn = m.maximum_turn_angle_deg;
    vec![
        num_input(FIELD_AVG_ELEM, "Average Element Size", avg),
        num_input(FIELD_MIN_ELEM, "Minimum Element Size", min),
        num_input(FIELD_GRADING, "Grading Factor", grad),
        num_input(FIELD_TURN_ANGLE, "Maximum Turn Angle (deg)", turn),
    ]
}

impl DocumentEditor for ShapeGeneratorEditor {
    const COMMAND: &'static str = COMMAND;
    const NAME: &'static str = "Shape Generator";
    const PROMPT: &'static str = "Configure Shape Generator study settings for the part";
    const DONE: &'static str = "Stored Shape Generator study settings";

    fn panel(&self) -> PropertyPanelSpec {
        let mut spec = PropertyPanelSpec::new(COMMAND, Self::NAME);
        spec.actions.can_apply = false;
        spec.sections = vec![self.study_section(), self.mesh_section()];
        let settings = &self.study.settings;
        let by_percent = settings.target_mode == MassTargetMode::ReduceByPercent;
        spec.set_enabled(FIELD_REDUCTION, by_percent);
        spec.set_enabled(FIELD_TARGET_MASS, !by_percent);
        spec.set_enabled(FIELD_MIN_MEMBER_MM, settings.minimum_member_size_enabled);
        if let Err(reason) = validate_study_inputs(&self.study) {
            let reason = Diagnostic::new(Severity::Error, "P008", reason);
            match settings.minimum_member_size_invalid() {
                true => spec.refuse_field(FIELD_MIN_MEMBER_MM, reason),
                false => spec.diagnostics.push(reason),
            }
        }
        spec
    }

    fn edit(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        apply_field(&mut self.study, field, &value)
    }

    fn values(&self) -> EditorValues {
        study_to_values(&self.study)
    }
}

fn readiness_note(status: &str, warnings: &[String]) -> String {
    match warnings.first() {
        Some(first) => format!("{status}: {first}"),
        None => status.to_owned(),
    }
}

fn text_input(id: &str, label: &str, value: &str, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

fn num_input(id: &str, label: &str, value: f64) -> PanelControlSpec {
    text_input(id, label, &format_number(value), false)
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn mode_choice(mode: MassTargetMode) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: FIELD_MODE.into(),
        label: "Mass Target".into(),
        options: MODES.map(String::from).to_vec(),
        selected: mode_label(mode).into(),
        radio: true,
    }
}

fn mode_label(mode: MassTargetMode) -> &'static str {
    match mode {
        MassTargetMode::ReduceByPercent => MODE_REDUCE,
        MassTargetMode::TargetMass => MODE_TARGET,
    }
}

fn format_number(value: f64) -> String {
    format!("{value:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn format_size(millimetres: f64) -> String {
    format!("{} mm", format_number(millimetres))
}

fn parse_size(value: &PanelValue) -> Result<f64, String> {
    let bare = match value {
        PanelValue::Text(text) => {
            let text = text.trim();
            PanelValue::Text(text.strip_suffix("mm").unwrap_or(text).to_owned())
        }
        other => other.clone(),
    };
    parse_number(FIELD_MIN_MEMBER_MM, &bare)
}

fn parse_number(field: &str, value: &PanelValue) -> Result<f64, String> {
    let PanelValue::Text(text) = value else {
        return Err(format!(
            "field {field:?}: expected numeric text, got {value:?}"
        ));
    };
    let parsed: f64 = text
        .trim()
        .parse()
        .map_err(|_| format!("field {field:?} {text:?}: expected a finite number"))?;
    if !parsed.is_finite() {
        return Err(format!(
            "field {field:?} {text:?}: expected a finite number"
        ));
    }
    Ok(parsed)
}

fn apply_editor_values(
    study: &mut ShapeGeneratorStudy,
    values: &EditorValues,
) -> Result<(), DomainError> {
    for (field, value) in values {
        apply_field(study, field, value).map_err(|cause| DomainError::Validation {
            subject: format!("shapeGenerator.{field}"),
            expected: cause,
        })?;
    }
    Ok(())
}

fn apply_field(
    study: &mut ShapeGeneratorStudy,
    field: &str,
    value: &PanelValue,
) -> Result<(), String> {
    match field {
        FIELD_NAME => match value {
            PanelValue::Text(name) => study.name = name.trim().to_owned(),
            other => return Err(format!("field {field:?}: expected text, got {other:?}")),
        },
        FIELD_MODE => apply_mode(&mut study.settings, value)?,
        FIELD_MIN_MEMBER_ON => match value {
            PanelValue::Toggle(on) => study.settings.minimum_member_size_enabled = *on,
            other => return Err(format!("field {field:?}: expected toggle, got {other:?}")),
        },
        _ => apply_numeric_field(study, field, value)?,
    }
    Ok(())
}

fn apply_mode(settings: &mut ShapeGeneratorSettings, value: &PanelValue) -> Result<(), String> {
    match value {
        PanelValue::Choice(choice) if choice == MODE_REDUCE => {
            settings.target_mode = MassTargetMode::ReduceByPercent;
        }
        PanelValue::Choice(choice) if choice == MODE_TARGET => {
            settings.target_mode = MassTargetMode::TargetMass;
        }
        other => return Err(format!("target_mode {other:?}: expected one of {MODES:?}")),
    }
    Ok(())
}

fn apply_numeric_field(
    study: &mut ShapeGeneratorStudy,
    field: &str,
    value: &PanelValue,
) -> Result<(), String> {
    let number = match field {
        FIELD_MIN_MEMBER_MM => parse_size(value)?,
        _ => parse_number(field, value)?,
    };
    *numeric_field(study, field)? = number;
    Ok(())
}

fn numeric_field<'a>(
    study: &'a mut ShapeGeneratorStudy,
    field: &str,
) -> Result<&'a mut f64, String> {
    let (s, m) = (&mut study.settings, &mut study.mesh_settings);
    Ok(match field {
        FIELD_REDUCTION => &mut s.target_reduction_percent,
        FIELD_TARGET_MASS => &mut s.target_mass_kg,
        FIELD_MIN_MEMBER_MM => &mut s.minimum_member_size_mm,
        FIELD_MESH_RES => &mut s.mesh_resolution_percent,
        FIELD_AVG_ELEM => &mut m.average_element_size,
        FIELD_MIN_ELEM => &mut m.minimum_element_size,
        FIELD_GRADING => &mut m.grading_factor,
        FIELD_TURN_ANGLE => &mut m.maximum_turn_angle_deg,
        _ => return Err(format!("field {field:?}: unknown Shape Generator field")),
    })
}

fn validate_study_inputs(study: &ShapeGeneratorStudy) -> Result<(), String> {
    study.validate()?;
    let s = &study.settings;
    if !(0.0..100.0).contains(&s.target_reduction_percent) || s.target_reduction_percent <= 0.0 {
        return Err("target reduction must be strictly between 0% and 100%".into());
    }
    if s.target_mass_kg <= 0.0 {
        return Err("target mass must be greater than zero".into());
    }
    if s.minimum_member_size_invalid() {
        return Err("minimum member size must be positive when enabled".into());
    }
    if !(0.0..=100.0).contains(&s.mesh_resolution_percent) {
        return Err("mesh resolution must be between 0% and 100%".into());
    }
    Ok(())
}

fn study_to_values(study: &ShapeGeneratorStudy) -> EditorValues {
    let mut values = settings_values(&study.name, &study.settings);
    values.extend(mesh_values(&study.mesh_settings));
    values
}

fn settings_values(name: &str, s: &ShapeGeneratorSettings) -> EditorValues {
    let num = |v| PanelValue::Text(format_number(v));
    let mode = PanelValue::Choice(mode_label(s.target_mode).into());
    let min_on = PanelValue::Toggle(s.minimum_member_size_enabled);
    let pairs = [
        (FIELD_NAME, PanelValue::Text(name.to_owned())),
        (FIELD_MODE, mode),
        (FIELD_REDUCTION, num(s.target_reduction_percent)),
        (FIELD_TARGET_MASS, num(s.target_mass_kg)),
        (FIELD_MIN_MEMBER_ON, min_on),
        (
            FIELD_MIN_MEMBER_MM,
            PanelValue::Text(format_size(s.minimum_member_size_mm)),
        ),
        (FIELD_MESH_RES, num(s.mesh_resolution_percent)),
    ];
    pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}

fn mesh_values(m: &ShapeGeneratorMeshSettings) -> EditorValues {
    let num = |v| PanelValue::Text(format_number(v));
    let pairs = [
        (FIELD_AVG_ELEM, num(m.average_element_size)),
        (FIELD_MIN_ELEM, num(m.minimum_element_size)),
        (FIELD_GRADING, num(m.grading_factor)),
        (FIELD_TURN_ANGLE, num(m.maximum_turn_angle_deg)),
    ];
    pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}
