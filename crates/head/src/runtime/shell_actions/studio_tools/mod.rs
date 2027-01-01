// SPDX-License-Identifier: GPL-2.0-only
//! The tools for the picture of the view: hidden lines, the camera editor, and the lights (#4405).

mod camera_editor;
mod four_view;
mod hidden_line;
mod light_editor;
mod light_list;
mod light_source;
mod new_camera;

use crate::runtime::DesktopRuntime;
use oblikovati_api::types::DisplayModeEnum;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use std::collections::{BTreeMap, BTreeSet};

const PANELS: [&str; 4] = [
    camera_editor::COMMAND,
    light_list::COMMAND,
    light_editor::COMMAND,
    light_source::COMMAND,
];

/// What the tools keep between two commands. No part of it goes into a document.
#[derive(Clone, Debug, Default)]
pub(in crate::runtime) struct StudioTools {
    /// The mode of each window before Hidden Line.
    modes: BTreeMap<u64, DisplayModeEnum>,
    /// The places of the selected lights in the list of the lights.
    selected_lights: BTreeSet<usize>,
    source: light_source::LightSource,
    /// The field of the camera editor that the user changed last.
    camera_field: Option<&'static str>,
}

fn text_field(label: &str, value: String) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: label.into(),
        label: label.into(),
        value,
        required: true,
    }
}

fn button(label: &str, enabled: bool) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: label.into(),
        label: label.into(),
        enabled,
    }
}

fn choice(label: &str, options: Vec<String>, selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: label.into(),
        label: label.into(),
        options,
        selected: selected.into(),
        radio: false,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_studio_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            four_view::COMMAND => self.show_four_views()?,
            new_camera::COMMAND => self.create_camera()?,
            hidden_line::COMMAND => self.toggle_hidden_line()?,
            camera_editor::COMMAND => self.open_camera_editor()?,
            light_list::COMMAND => self.open_light_list(),
            light_list::DELETE_ALL => self.ask_to_delete_lights()?,
            light_list::DELETE_ALL_CONFIRMED => self.delete_all_lights(),
            light_editor::COMMAND => self.open_light_editor()?,
            light_source::COMMAND => self.open_light_source(),
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn open_studio_panel(&mut self, panel: PropertyPanelSpec) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.shell.open_property_panel(panel);
    }

    pub(in crate::runtime) fn studio_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|it| PANELS.contains(&it.command_id.as_str()))
    }

    /// Give a field to the open panel of this module; `false` when the field waits for OK.
    pub(in crate::runtime) fn edit_studio_panel(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.studio_panel_is_open()) else {
            return false;
        };
        match panel.command_id.as_str() {
            camera_editor::COMMAND => self.edit_camera_field(panel, field, value),
            light_list::COMMAND => self.press_light_list(field, value),
            light_source::COMMAND => self.choose_light_source(field, value),
            _ => false,
        }
    }

    /// Accept the panel; `false` when another panel is open. A refusal keeps it open.
    pub(in crate::runtime) fn commit_studio_panel(&mut self) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.studio_panel_is_open()) else {
            return false;
        };
        let accepted = match panel.command_id.as_str() {
            camera_editor::COMMAND => self.accept_camera(&panel),
            light_editor::COMMAND => self.accept_light_editor(&panel),
            // These panels have no value that waits for OK.
            _ => Ok("Ready".into()),
        };
        match accepted {
            Ok(report) => {
                self.shell.close_property_panel();
                self.status_message = report;
            }
            Err(cause) => self.status_message = cause,
        }
        true
    }
}

#[cfg(test)]
mod tests;
