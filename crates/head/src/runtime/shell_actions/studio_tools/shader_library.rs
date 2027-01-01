// SPDX-License-Identifier: GPL-2.0-only
//! The Shader Library: the folders with shaders that the user added (#4405). The profile of the
//! user keeps the list, and Remove changes only this list.

use super::text_field;
use crate::runtime::{DesktopRuntime, object_looks, prompt_preferences};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub(super) const COMMAND: &str = "View.ShaderLibrary";
const TITLE: &str = "Shader Library";
const ADD: &str = "Add Directory";
const SHOW: &str = "Show in Explorer";
const REMOVE: &str = "Remove";
const REMOVED: &str = "The folder is not in the library now; its files stay on the disk";
/// The start of the identity of a row; the path of the folder follows.
const ROW: &str = "folder/";
/// The key in `options.yaml`.
const SECTION: &str = "shader_library";

/// The folders of the library in the sequence in which the user added them.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::runtime) struct ShaderFolders {
    folders: Vec<PathBuf>,
}

/// The saved folders of the user.
pub(in crate::runtime) fn load(options: &Path) -> Result<ShaderFolders, String> {
    let stored = prompt_preferences::load_section(options, SECTION)?;
    Ok(stored.unwrap_or_default())
}

impl ShaderFolders {
    fn add(&mut self, text: &str) -> Result<(), String> {
        let folder = PathBuf::from(text);
        if !folder.is_dir() {
            return Err(format!("{ADD} {text:?}: expected a folder on the disk"));
        }
        if self.folders.contains(&folder) {
            return Err(format!("{ADD} {text:?}: the library has this folder"));
        }
        self.folders.push(folder);
        Ok(())
    }

    fn panel(&self) -> PropertyPanelSpec {
        let mut add = text_field(ADD, String::new());
        if let PanelControlSpec::TextInput { required, .. } = &mut add {
            *required = false;
        }
        let folders = PanelControlSpec::Table {
            id: "folders".into(),
            columns: ["Name", "Folder"].map(String::from).into(),
            rows: self.folders.iter().map(|folder| row(folder)).collect(),
            row_actions: [SHOW, REMOVE].map(String::from).into(),
        };
        object_looks::options_panel([COMMAND, TITLE], vec![add, folders])
    }
}

fn row(folder: &Path) -> (String, Vec<PanelControlSpec>) {
    let path = folder.to_string_lossy();
    let name = folder.file_name().unwrap_or(folder.as_os_str());
    let note = |column: &str, text: &str| PanelControlSpec::Note {
        id: format!("{column}/{path}"),
        text: text.into(),
    };
    let cells = vec![note("name", &name.to_string_lossy()), note("path", &path)];
    (format!("{ROW}{path}"), cells)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_shader_library(&mut self) {
        let panel = self.frame.shader_folders.panel();
        self.open_studio_panel(panel);
    }

    /// `false` leaves the field for a new folder to the panel until OK.
    pub(super) fn press_shader_library(&mut self, field: &str, value: &PanelValue) -> bool {
        let (Some(folder), PanelValue::Choice(action)) = (field.strip_prefix(ROW), value) else {
            return false;
        };
        let done = if action == REMOVE {
            self.remove_shader_folder(Path::new(folder))
        } else {
            self.frame.opener.open(folder)
        };
        if let Err(cause) = done {
            self.status_message = cause;
        }
        true
    }

    fn remove_shader_folder(&mut self, folder: &Path) -> Result<(), String> {
        let known = &mut self.frame.shader_folders;
        known.folders.retain(|it| it != folder);
        let panel = known.panel();
        self.shell.update_property_panel(panel);
        self.status_message = REMOVED.into();
        self.keep_shader_folders()
    }

    /// OK without a folder only closes the panel.
    pub(super) fn accept_shader_library(
        &mut self,
        panel: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let text = object_looks::text_of(panel, ADD)?;
        if text.is_empty() {
            return Ok("Ready".into());
        }
        self.frame.shader_folders.add(text)?;
        self.keep_shader_folders()?;
        Ok(format!("{text} is in the library now"))
    }

    /// Without an options file the folders stay for this session.
    fn keep_shader_folders(&self) -> Result<(), String> {
        let Some(options) = &self.frame.prompt_prefs_path else {
            return Ok(());
        };
        prompt_preferences::save_section(options, SECTION, &self.frame.shader_folders)
    }
}
