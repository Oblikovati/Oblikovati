// SPDX-License-Identifier: GPL-2.0-only
//! Commands of the File group and of the application: numbered saves, checkpoints, exports of the
//! picked bodies, resets of the tools, and the report about the system (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

mod cage_file;
pub(in crate::runtime) mod checkpoints;
mod cloud_import;
mod exports;
pub(in crate::runtime) mod new_file;
pub(in crate::runtime) mod show_image;
pub(in crate::runtime) mod system_report;
mod tool_resets;
mod vector_file;
pub(in crate::runtime) use vector_file::view_directions;
pub(in crate::runtime) mod window_image;

const SAVE_NEXT: &str = "File.SaveNextVersion";
/// The label of the field, which is also its name.
const FILE_NAME: &str = "File Name";
const PANELS: [&str; 12] = [
    show_image::COMMAND,
    window_image::COMMAND,
    new_file::COMMAND,
    cloud_import::COMMAND,
    system_report::COMMAND,
    tool_resets::COMMAND,
    cage_file::COMMAND,
    vector_file::COMMAND,
    checkpoints::COMMAND,
    exports::ACTIVE,
    exports::PROTOTYPE,
    exports::CONTOURS,
];

fn text_field(label: &str, value: String, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: label.into(),
        label: label.into(),
        value,
        required,
    }
}

fn note(id: &str, text: String) -> PanelControlSpec {
    PanelControlSpec::Note {
        id: id.into(),
        text,
    }
}

fn switch(label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: label.into(),
        label: label.into(),
        checked,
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

/// The selected entry of the list `field`; `None` when the panel does not have that list.
fn choice_of<'a>(panel: &'a PropertyPanelSpec, field: &str) -> Option<&'a str> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == field => Some(&**selected),
        _ => None,
    })
}

/// Add the ending of the format to a name without an ending.
fn with_ending(file: &str, ending: &str) -> String {
    match Path::new(file).extension() {
        Some(_) => file.into(),
        None => format!("{file}.{ending}"),
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_file_tool_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            SAVE_NEXT => self.save_next_version()?,
            cage_file::COMMAND => self.open_cage_panel()?,
            cloud_import::COMMAND => self.open_file_panel(cloud_import::panel()),
            vector_file::COMMAND => self.open_file_panel(vector_file::panel()),
            window_image::COMMAND => self.open_file_panel(window_image::panel()),
            system_report::COMMAND => self.open_file_panel(self.system_report_panel()),
            show_image::COMMAND => self.open_file_panel(show_image::panel()),
            show_image::CLOSE => self.close_image(),
            new_file::COMMAND => self.open_file_panel(self.new_file_panel()?),
            _ => {
                return Ok(self.try_image_channel(command)
                    || self.try_checkpoint_command(command)?
                    || self.try_reset_command(command)?
                    || self.try_export_command(command)?);
            }
        }
        Ok(true)
    }

    fn open_file_panel(&mut self, panel: PropertyPanelSpec) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.shell.open_property_panel(panel);
    }

    /// The panels that read or write the files of the scene, or change the picture of the view.
    pub(in crate::runtime) fn scene_file_panel_is_open(&self) -> bool {
        self.canvas_panel_is_open() || self.file_panel_is_open() || self.studio_panel_is_open()
    }

    pub(in crate::runtime) fn file_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|it| PANELS.contains(&it.command_id.as_str()))
    }

    /// Give a field to the open panel of this module; `false` when the field waits for OK.
    pub(in crate::runtime) fn edit_file_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.file_panel_is_open()) else {
            return false;
        };
        match panel.command_id.as_str() {
            checkpoints::COMMAND => self.press_checkpoint_button(&panel, field),
            exports::ACTIVE => self.change_export_format(&panel, field, value),
            tool_resets::COMMAND => self.press_reset_button(field),
            _ => false,
        }
    }

    /// Accept the panel; `false` when another panel is open. A refusal keeps it open.
    pub(in crate::runtime) fn commit_file_panel(&mut self) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.file_panel_is_open()) else {
            return false;
        };
        match self.accept_file_panel(&panel) {
            Ok(report) => {
                self.shell.close_property_panel();
                self.status_message = report;
            }
            Err(cause) => self.status_message = cause,
        }
        true
    }

    fn accept_file_panel(&mut self, panel: &PropertyPanelSpec) -> Result<String, String> {
        match panel.command_id.as_str() {
            checkpoints::COMMAND => self.accept_checkpoint_panel(panel),
            cage_file::COMMAND => self.export_cages(panel),
            cloud_import::COMMAND => self.import_cloud(panel),
            vector_file::COMMAND => self.export_vector_file(panel),
            new_file::COMMAND => self.accept_new_file(panel),
            window_image::COMMAND => self.export_window_image(panel),
            show_image::COMMAND => self.show_image(panel),
            // These panels have no value that waits for OK.
            system_report::COMMAND | tool_resets::COMMAND => Ok("Ready".into()),
            _ => self.export_from_panel(panel),
        }
    }

    fn document_for_file(&self, tool: &str) -> Result<DocumentId, String> {
        let document = self.workspace.active_document_id();
        document.ok_or_else(|| format!("{tool}: expected an open document"))
    }

    /// An unsaved document has no name to count from, thus it goes to Save As.
    fn save_next_version(&mut self) -> Result<(), String> {
        let document = self.document_for_file("Increment and Save")?;
        let has_path = self.workspace.documents().get(&document);
        if has_path.is_none_or(|it| it.path().is_none()) {
            return self.save_or_prompt_save_as(document);
        }
        if self.guard_sketch_before_save(document) {
            return Ok(());
        }
        let (version, guids) = (&self.version, &mut self.guids);
        let written = self.workspace.save_next_version(document, version, guids);
        let path = written.map_err(|cause| cause.to_string())?;
        self.status_message = format!("Saved {}", path.display());
        Ok(())
    }
}

#[cfg(test)]
#[path = "file_tools_tests.rs"]
mod tests;
