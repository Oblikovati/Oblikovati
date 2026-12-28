// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Freeform environment mode, display toggles, and command panels (#4432).

use super::{DesktopRuntime, freeform_specs};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_freeform_command(&mut self, command_id: &str) -> bool {
        if self.try_freeform_mode_command(command_id) {
            return true;
        }
        let Some(spec) = freeform_specs::freeform_panel_spec(command_id) else {
            return false;
        };
        self.frame.in_freeform = true;
        self.dismiss_all_domain_panels(true);
        self.status_message = freeform_specs::initial_status_for(command_id, &spec.title);
        self.shell.open_property_panel(spec);
        self.consume_pending_freeform_refs();
        true
    }

    fn try_freeform_mode_command(&mut self, command_id: &str) -> bool {
        match command_id {
            "Freeform.Finish" => self.finish_freeform_mode(),
            "Freeform.ToggleSmooth" => {
                self.frame.freeform_display.smooth = !self.frame.freeform_display.smooth;
            }
            "Freeform.ToggleTranslucent" => {
                self.frame.freeform_display.translucent = !self.frame.freeform_display.translucent;
            }
            "Freeform.SelectThrough" => {
                self.frame.freeform_display.select_through =
                    !self.frame.freeform_display.select_through;
            }
            _ => return false,
        }
        true
    }

    fn finish_freeform_mode(&mut self) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.in_freeform = false;
        self.frame.pending_freeform_refs.clear();
        self.status_message = "Finished Freeform".into();
    }

    pub(super) fn is_head_owned_contextual_panel(&self) -> bool {
        self.workspace.repl().active_tool().is_none()
            && self.shell.property_panel().active_spec().is_some_and(|s| {
                s.command_id.starts_with("Freeform.") || s.command_id.starts_with("Analysis.")
            })
    }

    pub(super) fn commit_head_owned_contextual_panel(&mut self, keep_open: bool) -> bool {
        if !self.is_head_owned_contextual_panel() {
            return false;
        }
        if self.commit_special_contextual_panel(keep_open) {
            return true;
        }
        let title = self
            .shell
            .property_panel()
            .active_spec()
            .map(|s| s.title.clone())
            .unwrap_or_default();
        if !keep_open {
            self.shell.close_property_panel();
        }
        self.status_message = format!("Applied {title}");
        true
    }

    fn commit_special_contextual_panel(&mut self, keep_open: bool) -> bool {
        self.commit_analysis_panel(keep_open)
            || self.commit_freeform_add_distance()
            || self.commit_freeform_special()
    }

    fn commit_freeform_add_distance(&mut self) -> bool {
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return false;
        };
        if spec.command_id != "Freeform.AddDistance" {
            return false;
        }
        reset_add_distance_panel(&mut spec);
        self.shell.update_property_panel(spec);
        self.shell
            .property_panel_mut()
            .set_active_selector(Some("entity".into()));
        self.status_message = "Distance annotation added (50.000 mm)".into();
        true
    }
}

fn reset_add_distance_panel(spec: &mut PropertyPanelSpec) {
    for section in &mut spec.sections {
        for ctrl in &mut section.controls {
            if let PanelControlSpec::Selector { selected_count, .. } = ctrl {
                *selected_count = 0;
            }
        }
    }
    if let Some(section) = spec.sections.first_mut() {
        let controls = &mut section.controls;
        if !controls.iter().any(|c| c.id() == "distance_readout") {
            controls.push(freeform_specs::note(
                "distance_readout",
                "Distance: 50.000 mm",
            ));
        }
    }
}

#[cfg(test)]
#[path = "freeform_commands_tests.rs"]
mod tests;
