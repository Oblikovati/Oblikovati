// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Shape Generator (Analysis) environment mode, persisted study commits, and panels (#4432).

use super::{
    DesktopRuntime, analysis_specs,
    analysis_study::{
        ANALYSIS_BROWSER_ID_BASE, AnalysisItemKind, parse_leading_number, patch_typed_study_item,
        push_typed_study_item, study_err,
    },
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_workspace::DocumentFiles;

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
        if self
            .shell
            .property_panel()
            .active_spec()
            .is_some_and(|spec| spec.command_id.starts_with("Analysis."))
        {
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
        Err(format!(
            "Analysis.GenerateShape refused (original mass {orig_kg:.3} kg): FEA topology optimization solver is not yet implemented"
        ))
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
            other => match AnalysisItemKind::from_command_id(other) {
                Some(kind) => self.commit_study_item(spec, kind),
                None => Err(format!("{other} is not yet implemented for panel commit")),
            },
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
        if choice_of(spec, "dest").unwrap_or("Current Part File") == "Current Part File" {
            return self.promote_shape_to_current_part();
        }
        self.export_promoted_stl(spec)
    }

    fn promote_shape_to_current_part(&mut self) -> Result<String, String> {
        let doc_id = self.active_part_id()?;
        self.workspace
            .edit_part(doc_id, "Shape Generator: Promote Shape", |part| {
                let mut study = part.shape_generator_study().cloned().unwrap_or_default();
                let res = study.result.as_mut().ok_or_else(|| {
                    study_err("Promote Shape refused: run Generate Shape before promoting")
                })?;
                res.promoted_to_part = true;
                res.promoted_name = Some("Shape Generator Mesh".into());
                part.set_shape_generator_study(Some(study));
                Ok(())
            })
            .map_err(|e| e.to_string())?;
        self.sync_analysis_study_from_active_part();
        self.frame.in_shape_generator = false;
        Ok("Promoted shape added to part browser".into())
    }

    fn export_promoted_stl(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let filename = text_of(spec, "filename").unwrap_or("").trim().to_owned();
        if filename.is_empty() {
            return Err("Promote Shape refused: specify a non-empty STL filename".into());
        }
        Err(format!(
            "Analysis.PromoteShape STL export ({filename}) is not yet implemented: optimized topology mesh generation is not yet available"
        ))
    }

    fn commit_mesh_settings(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let [avg, min, grad, angle] = parse_mesh_settings(spec)?;
        let doc_id = self.active_part_id()?;
        self.workspace
            .edit_part(doc_id, "Shape Generator: Mesh Settings", |part| {
                let mut study = part.shape_generator_study().cloned().unwrap_or_default();
                study.mesh_settings.average_element_size = avg;
                study.mesh_settings.minimum_element_size = min;
                study.mesh_settings.grading_factor = grad;
                study.mesh_settings.maximum_turn_angle_deg = angle;
                part.set_shape_generator_study(Some(study));
                Ok(())
            })
            .map_err(|e| e.to_string())?;
        self.sync_analysis_study_from_active_part();
        Ok("Saved Mesh Settings".into())
    }

    fn commit_study_item(
        &mut self,
        spec: &PropertyPanelSpec,
        kind: AnalysisItemKind,
    ) -> Result<String, String> {
        let face_ref = std::mem::take(&mut self.frame.analysis_study.pending_refs)
            .into_iter()
            .next()
            .unwrap_or_default();
        let mag = parse_leading_number(text_of(spec, "magnitude").unwrap_or_default());
        let custom = text_of(spec, "name").map(str::to_owned);
        let editing_id = self.frame.analysis_study.editing_id.take();
        let name = self.save_study_item(editing_id, kind, &face_ref, mag, custom.as_deref())?;
        self.sync_analysis_study_from_active_part();
        self.frame.analysis_study.last_run_error = None;
        Ok(format!("Saved {name}"))
    }

    fn save_study_item(
        &mut self,
        editing_id: Option<u64>,
        kind: AnalysisItemKind,
        face_ref: &str,
        mag: f64,
        custom: Option<&str>,
    ) -> Result<String, String> {
        if let Some(bid) = editing_id
            && let Some(existing) = self.update_study_item((kind, bid, face_ref, mag))?
        {
            return Ok(existing);
        }
        self.insert_study_item(kind, face_ref, mag, custom)
    }

    fn update_study_item(
        &mut self,
        (kind, bid, face_ref, mag): (AnalysisItemKind, u64, &str, f64),
    ) -> Result<Option<String>, String> {
        let target_id = bid.saturating_sub(ANALYSIS_BROWSER_ID_BASE);
        let doc_id = self.active_part_id()?;
        let label = format!("Shape Generator: {}", kind.label_prefix());
        let (updated, _) = self
            .workspace
            .edit_part(doc_id, &label, |part| {
                let mut study = part.shape_generator_study().cloned().unwrap_or_default();
                let name = patch_typed_study_item!(&mut study, target_id, face_ref, mag)?;
                if name.is_some() {
                    part.set_shape_generator_study(Some(study));
                }
                Ok(name)
            })
            .map_err(|e| e.to_string())?;
        Ok(updated)
    }

    fn insert_study_item(
        &mut self,
        kind: AnalysisItemKind,
        face_ref: &str,
        mag: f64,
        custom: Option<&str>,
    ) -> Result<String, String> {
        let label = format!("Shape Generator: {}", kind.label_prefix());
        let doc_id = self.active_part_id()?;
        let (name, _) = self
            .workspace
            .edit_part(doc_id, &label, |part| {
                let mut study = part.shape_generator_study().cloned().unwrap_or_default();
                let name = push_typed_study_item!(&mut study, kind, face_ref, mag, custom)?;
                part.set_shape_generator_study(Some(study));
                Ok(name)
            })
            .map_err(|e| e.to_string())?;
        Ok(name)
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

    fn active_part_body_count(&mut self) -> usize {
        self.active_body_rows().map_or(0, |rows| rows.len())
    }
}

fn parse_mesh_settings(spec: &PropertyPanelSpec) -> Result<[f64; 4], String> {
    let vals = [
        parse_leading_number(text_of(spec, "avg_size").unwrap_or("0.1")),
        parse_leading_number(text_of(spec, "min_size").unwrap_or("0.2")),
        parse_leading_number(text_of(spec, "grading").unwrap_or("1.5")),
        parse_leading_number(text_of(spec, "turn_angle").unwrap_or("60")),
    ];
    if vals.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err("Mesh Settings refused: all values must be finite and positive".into());
    }
    Ok(vals)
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
