// SPDX-License-Identifier: GPL-2.0-only
//! File New with its options: a blank part, or a copy of the template file of the user (#4405).

use super::{DesktopRuntime, switch, text_field};
use crate::runtime::{object_looks, prompt_preferences};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::DocumentFiles;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub(super) const COMMAND: &str = "File.NewFromTemplate";
const TITLE: &str = "File New";
const LOAD: &str = "Load Template Wire File";
const FILE: &str = "Template Wire File";
/// The group of the options file.
const SECTION: &str = "newFile";

/// The answers of the last File New. They are user preferences, not a part of a document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(in crate::runtime) struct NewFileOptions {
    load_template: bool,
    template: String,
}

impl Default for NewFileOptions {
    fn default() -> Self {
        Self {
            load_template: true,
            template: String::new(),
        }
    }
}

impl NewFileOptions {
    fn of(panel: &PropertyPanelSpec) -> Result<Self, String> {
        Ok(Self {
            load_template: object_looks::is_checked(panel, LOAD),
            template: object_looks::text_of(panel, FILE)?.into(),
        })
    }

    /// The file to copy; `None` when the new part is blank.
    fn wanted_template(&self) -> Option<&Path> {
        let is_wanted = self.load_template && !self.template.is_empty();
        is_wanted.then(|| Path::new(&self.template))
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Without an options file the last answers stay in effect for this session.
    pub(super) fn new_file_panel(&self) -> Result<PropertyPanelSpec, String> {
        let options = match &self.frame.prompt_prefs_path {
            Some(path) => prompt_preferences::load_section(path, SECTION)?.unwrap_or_default(),
            None => self.frame.new_file.clone(),
        };
        let controls = vec![
            switch(LOAD, options.load_template),
            text_field(FILE, options.template, false),
        ];
        Ok(object_looks::options_panel([COMMAND, TITLE], controls))
    }

    pub(super) fn accept_new_file(&mut self, panel: &PropertyPanelSpec) -> Result<String, String> {
        let options = NewFileOptions::of(panel)?;
        if let Some(path) = &self.frame.prompt_prefs_path {
            prompt_preferences::save_section(path, SECTION, &options)?;
        }
        let started = self.start_new_file(&options);
        self.frame.new_file = options;
        started
    }

    /// A template that cannot be read must not stop the work: the user gets a blank part and a
    /// warning.
    fn start_new_file(&mut self, options: &NewFileOptions) -> Result<String, String> {
        let Some(template) = options.wanted_template() else {
            return self.start_blank_part();
        };
        match self.copy_template(template) {
            Ok(report) => Ok(report),
            Err(cause) => {
                let blank = self.start_blank_part()?;
                Ok(format!("{blank}. Warning: {cause}"))
            }
        }
    }

    fn start_blank_part(&mut self) -> Result<String, String> {
        self.run_file_action(&GuiShellAction::NewPart)?;
        Ok(self.status_message.clone())
    }

    fn copy_template(&mut self, template: &Path) -> Result<String, String> {
        let name = self.unused_name("Part");
        let (version, guids) = (&self.version, &mut self.guids);
        let made = self
            .workspace
            .create_from_template(template, &name, version, guids);
        made.map_err(|cause| format!("{FILE} {template:?}: {cause}"))?;
        self.note_used_name("Part", &name);
        self.sync_display_from_workspace()?;
        Ok(format!("Created {name} from {}", template.display()))
    }
}

#[cfg(test)]
#[path = "new_file_tests.rs"]
mod tests;
