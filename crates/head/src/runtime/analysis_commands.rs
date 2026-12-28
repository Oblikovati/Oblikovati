// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Shape Generator (Analysis) environment mode, study commits, and command panels (#4432).

use super::{
    DesktopRuntime, analysis_specs,
    analysis_study::{ANALYSIS_BROWSER_ID_BASE, AnalysisItemKind},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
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
        let body_count = self.active_part_body_count();
        let Some(spec) =
            analysis_specs::panel_spec(command_id, body_count, &self.frame.analysis_study)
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
        let is_analysis = self
            .shell
            .property_panel()
            .active_spec()
            .is_some_and(|s| s.command_id.starts_with("Analysis."));
        if is_analysis {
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
        if !self.frame.analysis_study.has_unconstrained_load() {
            let msg = "Results were not obtained. Warning: Non-zero strain energy is required for design optimization.";
            self.frame.analysis_study.last_run_error = Some(msg.into());
            let bodies = self.active_part_body_count();
            let spec = analysis_specs::generate_shape_spec(bodies, &self.frame.analysis_study);
            self.shell.update_property_panel(spec);
            self.status_message = msg.into();
            return;
        }
        self.status_message = self.frame.analysis_study.record_success();
        self.shell.close_property_panel();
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
        if spec.command_id == "Analysis.PromoteShape" {
            self.commit_promote_shape(&spec);
            return true;
        }
        self.commit_analysis_item_or_status(&spec, keep_open);
        true
    }

    fn commit_promote_shape(&mut self, spec: &PropertyPanelSpec) {
        let dest = choice_of(spec, "dest").unwrap_or("Current Part File");
        self.shell.close_property_panel();
        if dest == "Current Part File" {
            self.frame.analysis_study.promoted = true;
            self.frame.analysis_study.bump();
            self.frame.in_shape_generator = false;
            self.status_message = "Promoted shape added to part browser".into();
        } else {
            self.status_message = "Promoted shape exported to STL".into();
        }
    }

    fn commit_analysis_item_or_status(&mut self, spec: &PropertyPanelSpec, keep_open: bool) {
        if let Some(kind) = AnalysisItemKind::from_command_id(&spec.command_id) {
            let refs = std::mem::take(&mut self.frame.analysis_study.pending_refs);
            let mag = text_of(spec, "magnitude").unwrap_or_default().to_owned();
            let custom = text_of(spec, "name").map(str::to_owned);
            let name = self
                .frame
                .analysis_study
                .upsert_item(kind, refs, mag, custom);
            self.status_message = format!("Saved {name}");
        } else {
            self.status_message = format!("Completed {}", spec.title);
        }
        if !keep_open {
            self.shell.close_property_panel();
        }
    }

    pub(super) fn should_draw_analysis_preview(&self) -> bool {
        let Some(spec) = self.shell.property_panel().active_spec() else {
            return false;
        };
        if !spec.command_id.starts_with("Analysis.") {
            return false;
        }
        spec_has_selection(spec)
            || !self.frame.analysis_study.pending_refs.is_empty()
            || (spec.command_id == "Analysis.SymmetryPlane" && toggle_of(spec, "center_bbox"))
    }

    fn active_part_body_count(&mut self) -> usize {
        self.active_body_rows().map_or(1, |rows| rows.len())
    }
}

fn spec_has_selection(spec: &PropertyPanelSpec) -> bool {
    spec.sections.iter().flat_map(|s| &s.controls).any(
        |c| matches!(c, PanelControlSpec::Selector { selected_count, .. } if *selected_count > 0),
    )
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

fn toggle_of(spec: &PropertyPanelSpec, id: &str) -> bool {
    spec.sections.iter().flat_map(|s| &s.controls).any(
        |c| matches!(c, PanelControlSpec::Toggle { id: cid, checked, .. } if cid == id && *checked),
    )
}

#[cfg(test)]
#[path = "analysis_commands_tests.rs"]
mod tests;
