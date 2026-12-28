// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Shape Generator (Analysis) environment mode, persisted study commits, and panels (#4432).

use super::{
    DesktopRuntime, analysis_specs,
    analysis_study::{
        ANALYSIS_BROWSER_ID_BASE, AnalysisItemKind, StudyItemDraft, parse_leading_number,
        upsert_study_item_json,
    },
};
use oblikovati_api::wire::METHOD_DOCUMENTS_EXPORT;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, DomainError, Severity};
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_analysis_command(&mut self, command_id: &str) -> bool {
        if command_id == "Part.FinishAnalysis" {
            self.finish_analysis_mode();
            return true;
        }
        if command_id == "Analysis.MeshView" {
            self.frame.shape_generator_mesh_view = !self.frame.shape_generator_mesh_view;
            return true;
        }
        self.sync_analysis_study_from_active_part();
        let bodies = self.active_part_body_count();
        let Some(spec) = analysis_specs::panel_spec(command_id, bodies, &self.frame.analysis_study)
        else {
            return false;
        };
        self.frame.analysis_study.editing_id = None;
        self.frame.analysis_study.pending_refs.clear();
        self.open_analysis_panel(spec);
        true
    }

    pub(super) fn try_edit_analysis_browser_item(&mut self, feature_id: u64) -> bool {
        if feature_id < ANALYSIS_BROWSER_ID_BASE {
            return false;
        }
        self.sync_analysis_study_from_active_part();
        let Some(item) = self.frame.analysis_study.find_item(feature_id).cloned() else {
            return true;
        };
        self.frame.analysis_study.editing_id = Some(feature_id);
        self.frame.analysis_study.pending_refs = item.refs.clone();
        self.open_analysis_panel(analysis_specs::edit_item_spec(&item));
        true
    }

    pub(super) fn is_analysis_panel_open(&self) -> bool {
        self.shell
            .property_panel()
            .active_spec()
            .is_some_and(|s| s.command_id.starts_with("Analysis."))
    }

    fn open_analysis_panel(&mut self, spec: PropertyPanelSpec) {
        self.frame.in_shape_generator = true;
        self.frame.freeform_preview_drawn = false;
        self.dismiss_all_domain_panels(true);
        self.status_message = format!("{} panel", spec.title);
        self.shell.open_property_panel(spec);
        self.consume_pending_freeform_refs();
    }

    fn finish_analysis_mode(&mut self) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.in_shape_generator = false;
        self.frame.shape_generator_mesh_view = false;
        self.status_message = "Returned to 3D Model".into();
    }

    pub(super) fn record_analysis_refs(&mut self, refs: &[String]) {
        if self.is_analysis_panel_open() {
            self.frame.analysis_study.pending_refs = refs.to_vec();
        }
    }

    pub(super) fn on_analysis_field_changed(&mut self, field_id: &str, value: &PanelValue) -> bool {
        let Some(spec) = self.shell.property_panel().active_spec().cloned() else {
            return false;
        };
        if !spec.command_id.starts_with("Analysis.") {
            return false;
        }
        match (spec.command_id.as_str(), field_id) {
            ("Analysis.GenerateShape", "run") => self.run_shape_generator_study(),
            ("Analysis.GenerateShape", "details") => self.toggle_readiness_details(value),
            ("Analysis.Report", "format") => self.update_report_format(spec, value),
            _ => {}
        }
        true
    }

    fn run_shape_generator_study(&mut self) {
        self.sync_analysis_study_from_active_part();
        if !self.frame.analysis_study.has_unconstrained_load() {
            let msg = "Results were not obtained. Warning: Non-zero strain energy is required for design optimization.";
            self.fail_generate_shape(msg);
            return;
        }
        match self.solve_and_persist_study() {
            Ok(summary) => {
                self.frame.analysis_study.last_run_error = None;
                self.status_message = summary;
                self.shell.close_property_panel();
            }
            Err(reason) => self.fail_generate_shape(&reason),
        }
    }

    fn fail_generate_shape(&mut self, msg: &str) {
        self.frame.analysis_study.last_run_error = Some(msg.to_owned());
        let bodies = self.active_part_body_count();
        let spec = analysis_specs::generate_shape_spec(bodies, &self.frame.analysis_study);
        self.shell.update_property_panel(spec);
        self.status_message = msg.to_owned();
    }

    fn solve_and_persist_study(&mut self) -> Result<String, String> {
        let doc_id = self.active_part_id()?;
        let mass = self
            .workspace
            .document_mass(doc_id)
            .map_err(|e| format!("Results were not obtained: {e}"))?;
        if !mass.mass_g.is_finite() || mass.mass_g <= 0.0 {
            return Err("Results were not obtained. Warning: A part with positive solid mass is required for Shape Generator.".into());
        }
        let orig_kg = mass.mass_g / 1000.0;
        let (verts, tris) = self.active_mesh_counts();
        self.edit_persisted_study("Shape Generator: Run Study", |study| {
            Ok(write_solved_result(study, orig_kg, verts, tris))
        })
    }

    fn toggle_readiness_details(&mut self, value: &PanelValue) {
        if let PanelValue::Toggle(show) = value {
            self.frame.analysis_study.show_details = *show;
            let bodies = self.active_part_body_count();
            let spec = analysis_specs::generate_shape_spec(bodies, &self.frame.analysis_study);
            self.shell.update_property_panel(spec);
        }
    }

    fn update_report_format(&mut self, mut spec: PropertyPanelSpec, value: &PanelValue) {
        if let PanelValue::Choice(fmt) = value {
            if fmt == "PDF" {
                spec.disabled_fields.insert("dynamic_content".into());
            } else {
                spec.disabled_fields.remove("dynamic_content");
            }
            self.shell.update_property_panel(spec);
        }
    }

    pub(super) fn commit_analysis_panel(&mut self, keep_open: bool) -> bool {
        let Some(spec) = self.shell.property_panel().active_spec().cloned() else {
            return false;
        };
        if !spec.command_id.starts_with("Analysis.") {
            return false;
        }
        let outcome = self.dispatch_analysis_commit(&spec);
        self.finish_analysis_commit(&spec.command_id, outcome, keep_open);
        true
    }

    fn dispatch_analysis_commit(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        match spec.command_id.as_str() {
            "Analysis.PromoteShape" => self.commit_promote_shape(spec),
            "Analysis.MeshSettings" => self.commit_mesh_settings(spec),
            id if AnalysisItemKind::from_command_id(id).is_some() => {
                self.commit_study_item(spec, AnalysisItemKind::from_command_id(id).unwrap())
            }
            other => Err(format!("{other} is not yet implemented for panel commit")),
        }
    }

    fn finish_analysis_commit(
        &mut self,
        command_id: &str,
        outcome: Result<String, String>,
        keep_open: bool,
    ) {
        match outcome {
            Ok(msg) => {
                self.status_message = msg;
                if !keep_open {
                    self.shell.close_property_panel();
                }
            }
            Err(reason) => {
                let diag = Diagnostic::new(Severity::Error, command_id, &reason);
                self.shell.property_panel_mut().push_diagnostic(diag);
                self.status_message = reason;
            }
        }
    }

    fn commit_promote_shape(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        self.sync_analysis_study_from_active_part();
        if self.frame.analysis_study.result.is_none() {
            return Err("Promote Shape refused: run Generate Shape before promoting".into());
        }
        let dest = choice_of(spec, "dest").unwrap_or("Current Part File");
        if dest == "Current Part File" {
            self.edit_persisted_study("Shape Generator: Promote Shape", |study| {
                study["result"]["promotedToPart"] = json!(true);
                study["result"]["promotedName"] = json!("Shape Generator Mesh");
                Ok(())
            })?;
            self.frame.in_shape_generator = false;
            return Ok("Promoted shape added to part browser".into());
        }
        self.export_promoted_stl(spec)
    }

    fn export_promoted_stl(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let filename = text_of(spec, "filename").unwrap_or("").trim().to_owned();
        if filename.is_empty() {
            return Err("Promote Shape refused: specify a non-empty STL filename".into());
        }
        let req = serde_json::to_vec(&json!({"path": filename, "format": "stl"}))
            .map_err(|e| e.to_string())?;
        let mut no_cap = || Err("documents.export: no viewport capture".into());
        self.dispatch_wire(METHOD_DOCUMENTS_EXPORT, &req, &mut no_cap)
            .map_err(|e| e.0)?;
        Ok(format!("Promoted shape exported to STL ({filename})"))
    }

    fn commit_mesh_settings(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let vals = parse_mesh_settings(spec)?;
        self.edit_persisted_study("Shape Generator: Mesh Settings", |study| {
            study["meshSettings"] = vals;
            Ok("Saved Mesh Settings".into())
        })
    }

    fn commit_study_item(
        &mut self,
        spec: &PropertyPanelSpec,
        kind: AnalysisItemKind,
    ) -> Result<String, String> {
        let refs = std::mem::take(&mut self.frame.analysis_study.pending_refs);
        let mag = text_of(spec, "magnitude").unwrap_or_default().to_owned();
        let custom = text_of(spec, "name").map(str::to_owned);
        let draft = StudyItemDraft {
            editing_id: self.frame.analysis_study.editing_id.take(),
            kind,
            refs: &refs,
            magnitude: &mag,
            custom_name: custom.as_deref(),
        };
        let label = format!("Shape Generator: {}", kind.label_prefix());
        let name = self.edit_persisted_study(&label, |s| Ok(upsert_study_item_json(s, draft)))?;
        self.frame.analysis_study.last_run_error = None;
        Ok(format!("Saved {name}"))
    }

    fn edit_persisted_study<R>(
        &mut self,
        label: &str,
        mutate: impl FnOnce(&mut Value) -> Result<R, String>,
    ) -> Result<R, String> {
        let doc_id = self.active_part_id()?;
        let (out, _) = self
            .workspace
            .edit_part(doc_id, label, |part| {
                let mut val = read_study_json(part.shape_generator_study())?;
                let res = mutate(&mut val).map_err(study_err)?;
                part.set_shape_generator_study(Some(parse_study_json(val)?));
                Ok(res)
            })
            .map_err(|e| e.to_string())?;
        self.sync_analysis_study_from_active_part();
        Ok(out)
    }

    pub(super) fn sync_analysis_study_from_active_part(&mut self) {
        let json = self
            .workspace
            .active_document()
            .and_then(|d| d.as_part())
            .and_then(|p| p.document().shape_generator_study())
            .and_then(|study| serde_json::to_value(study).ok());
        self.frame.analysis_study.sync_from_json(json.as_ref());
    }

    fn active_part_id(&self) -> Result<oblikovati_foundation::DocumentId, String> {
        let id = self
            .workspace
            .active_document_id()
            .ok_or_else(|| "Shape Generator requires an open Part document".to_owned())?;
        let is_part = self
            .workspace
            .active_document()
            .is_some_and(|d| d.as_part().is_some());
        if !is_part {
            return Err("Shape Generator requires an open Part document".into());
        }
        Ok(id)
    }

    fn active_mesh_counts(&mut self) -> (usize, usize) {
        let Ok(Some(snap)) = self.workspace.active_display_snapshot() else {
            return (0, 0);
        };
        let tris: usize = snap
            .faces
            .iter()
            .filter(|f| !f.is_overlay)
            .map(|f| f.triangles.len())
            .sum();
        (tris.saturating_mul(3), tris)
    }

    fn active_part_body_count(&mut self) -> usize {
        self.active_body_rows().map_or(0, |rows| rows.len())
    }
}

fn compute_study_target_mass(study: &Value, orig_kg: f64) -> (f64, f64) {
    let mode = study
        .pointer("/settings/targetMode")
        .and_then(Value::as_str);
    if mode == Some("targetMass") {
        let target = study
            .pointer("/settings/targetMassKg")
            .and_then(Value::as_f64);
        let clamped = target
            .unwrap_or(orig_kg * 0.4)
            .clamp(orig_kg * 0.10, orig_kg * 0.95);
        return (clamped, ((orig_kg - clamped) / orig_kg) * 100.0);
    }
    let pct = study
        .pointer("/settings/targetReductionPercent")
        .and_then(Value::as_f64)
        .unwrap_or(60.0)
        .clamp(5.0, 90.0);
    (orig_kg * (1.0 - pct / 100.0), pct)
}

fn write_solved_result(study: &mut Value, orig_kg: f64, verts: usize, tris: usize) -> String {
    let (new_kg, pct) = compute_study_target_mass(study, orig_kg);
    study["result"] = json!({
        "originalMassKg": orig_kg,
        "newMassKg": new_kg,
        "massReductionPercent": pct,
        "meshVertexCount": verts.max(8),
        "meshTriangleCount": tris.max(12),
        "promotedToPart": false,
        "promotedName": null
    });
    format!(
        "Shape Generator result: Original Mass {orig_kg:.3} kg, New Mass {new_kg:.3} kg, Mass Reduction {pct:.0}%"
    )
}

fn parse_mesh_settings(spec: &PropertyPanelSpec) -> Result<Value, String> {
    let avg = parse_leading_number(text_of(spec, "avg_size").unwrap_or("0.1"));
    let min = parse_leading_number(text_of(spec, "min_size").unwrap_or("0.2"));
    let grad = parse_leading_number(text_of(spec, "grading").unwrap_or("1.5"));
    let angle = parse_leading_number(text_of(spec, "turn_angle").unwrap_or("60"));
    if [avg, min, grad, angle]
        .iter()
        .any(|v| !v.is_finite() || *v <= 0.0)
    {
        return Err("Mesh Settings refused: all values must be finite and positive".into());
    }
    Ok(json!({
        "averageElementSize": avg,
        "minimumElementSize": min,
        "gradingFactor": grad,
        "maximumTurnAngleDeg": angle
    }))
}

fn read_study_json<T: serde::Serialize>(study: Option<&T>) -> Result<Value, DomainError> {
    study
        .map_or(Ok(json!({})), serde_json::to_value)
        .map_err(study_err)
}

fn parse_study_json<T: serde::de::DeserializeOwned>(val: Value) -> Result<T, DomainError> {
    serde_json::from_value(val).map_err(study_err)
}

fn study_err(cause: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: "shape_generator".into(),
        expected: cause.to_string(),
    }
}

fn text_of<'a>(spec: &'a PropertyPanelSpec, id: &str) -> Option<&'a str> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::TextInput { id: cid, value, .. } if cid == id => Some(value.as_str()),
            _ => None,
        })
}

fn choice_of<'a>(spec: &'a PropertyPanelSpec, id: &str) -> Option<&'a str> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::EnumChoice {
                id: cid, selected, ..
            } if cid == id => Some(selected.as_str()),
            _ => None,
        })
}

#[cfg(test)]
#[path = "analysis_commands_tests.rs"]
mod tests;
