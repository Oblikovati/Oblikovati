// SPDX-License-Identifier: GPL-2.0-only
//! The Checkpoint panel: save a state of the document, and open a saved one again (#4405).

use super::{DesktopRuntime, choice_of, note, text_field};
use crate::runtime::{object_looks, prompt_preferences};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{OPEN_CHECKPOINT_TITLE, notice_command};
use oblikovati_workspace::DocumentFiles;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub(super) const COMMAND: &str = "File.Checkpoint";
const AUTOMATIC: &str = "File.SaveAutomaticCheckpoint";
const TITLE: &str = "Checkpoint";
const NAME: &str = "Name";
const LIMIT: &str = "Max File before Overwrite";
const LIST: &str = "Checkpoints";
const SAVE: &str = "Save a Checkpoint";
const OPEN: &str = "Open Selected";
/// The key in `options.yaml`.
const SECTION: &str = "checkpoints";
const LIMITS: [f32; 2] = [1.0, 1000.0];

/// The saved options of the user, and the checkpoint that waits for an answer.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::runtime) struct CheckpointOptions {
    /// More automatic checkpoints than this delete the oldest one.
    most_automatic: usize,
    #[serde(skip)]
    waiting: Option<PathBuf>,
}

impl Default for CheckpointOptions {
    fn default() -> Self {
        Self {
            most_automatic: 100,
            waiting: None,
        }
    }
}

/// The saved options of the user.
pub(in crate::runtime) fn load(options: &Path) -> Result<CheckpointOptions, String> {
    let stored = prompt_preferences::load_section(options, SECTION)?;
    Ok(stored.unwrap_or_default())
}

/// An automatic checkpoint can have the name that the user gave to another one.
fn row_text(name: &str, automatic: bool) -> String {
    let mark = if automatic { " (automatic)" } else { "" };
    format!("{name}{mark}")
}

fn button(label: &str, enabled: bool) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: label.into(),
        label: label.into(),
        enabled,
    }
}

fn list_of(saved: &[(String, PathBuf)]) -> PanelControlSpec {
    let options: Vec<String> = saved.iter().map(|(row, _)| row.clone()).collect();
    let Some(selected) = options.first().cloned() else {
        return note(LIST, "No checkpoints".into());
    };
    PanelControlSpec::EnumChoice {
        id: LIST.into(),
        label: LIST.into(),
        options,
        selected,
        radio: true,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_checkpoint_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            COMMAND => {
                let panel = self.checkpoint_panel()?;
                self.open_file_panel(panel);
            }
            AUTOMATIC => self.save_automatic_checkpoint()?,
            _ if Some(command) == notice_command(OPEN_CHECKPOINT_TITLE) => {
                self.open_waiting_checkpoint()?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The checkpoints are below the settings of the user, thus an unsaved document has them too.
    fn checkpoint_root(&self) -> Result<PathBuf, String> {
        let options = self.frame.prompt_prefs_path.as_deref();
        let folder = options.map(|path| path.with_file_name("checkpoints"));
        folder.ok_or_else(|| format!("{TITLE}: expected a settings folder of the user"))
    }

    /// The row of each checkpoint in the list, and its file.
    fn saved_checkpoints(&mut self) -> Result<Vec<(String, PathBuf)>, String> {
        let (root, document) = (self.checkpoint_root()?, self.document_for_file(TITLE)?);
        let saved = self.workspace.checkpoints(&root, document);
        let saved = saved.map_err(|cause| cause.to_string())?.into_iter();
        let rows = saved.map(|it| (row_text(&it.name, it.automatic), it.path));
        Ok(rows.collect())
    }

    fn checkpoint_panel(&mut self) -> Result<PropertyPanelSpec, String> {
        let saved = self.saved_checkpoints()?;
        let limit = self.frame.checkpoints.most_automatic.to_string();
        let controls = vec![
            text_field(NAME, String::new(), false),
            button(SAVE, true),
            list_of(&saved),
            button(OPEN, !saved.is_empty()),
            text_field(LIMIT, limit, true),
        ];
        Ok(object_looks::options_panel([COMMAND, TITLE], controls))
    }

    /// Run a button of the panel; `false` for the other fields, which wait for OK.
    pub(super) fn press_checkpoint_button(
        &mut self,
        panel: &PropertyPanelSpec,
        field: &str,
    ) -> bool {
        let done = match field {
            SAVE => self.save_listed_checkpoint(panel),
            OPEN => self.ask_open_checkpoint(panel),
            _ => return false,
        };
        if let Err(cause) = done {
            self.status_message = cause;
        }
        true
    }

    fn save_listed_checkpoint(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        self.status_message = self.save_named_checkpoint(panel)?;
        let panel = self.checkpoint_panel()?;
        self.shell.update_property_panel(panel);
        Ok(())
    }

    fn save_named_checkpoint(&mut self, panel: &PropertyPanelSpec) -> Result<String, String> {
        let name = object_looks::text_of(panel, NAME)?;
        let (root, document) = (self.checkpoint_root()?, self.document_for_file(TITLE)?);
        let (version, guids) = (&self.version, &mut self.guids);
        let target = (document, name);
        let saved = self
            .workspace
            .save_checkpoint(&root, target, version, guids);
        let saved = saved.map_err(|cause| cause.to_string())?;
        Ok(format!("{TITLE} {} saved", saved.name))
    }

    /// OK keeps the limit, and it saves a checkpoint when the user typed a name.
    pub(super) fn accept_checkpoint_panel(
        &mut self,
        panel: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let limit = object_looks::number_of(panel, LIMIT, LIMITS)? as usize;
        self.keep_checkpoint_limit(limit)?;
        if object_looks::text_of(panel, NAME)?.is_empty() {
            return Ok("Ready".into());
        }
        self.save_named_checkpoint(panel)
    }

    pub(super) fn reset_checkpoint_options(&mut self) -> Result<(), String> {
        self.keep_checkpoint_limit(CheckpointOptions::default().most_automatic)
    }

    fn keep_checkpoint_limit(&mut self, limit: usize) -> Result<(), String> {
        if self.frame.checkpoints.most_automatic == limit {
            return Ok(());
        }
        self.frame.checkpoints.most_automatic = limit;
        let Some(options) = &self.frame.prompt_prefs_path else {
            return Ok(());
        };
        prompt_preferences::save_section(options, SECTION, &self.frame.checkpoints)
    }

    fn save_automatic_checkpoint(&mut self) -> Result<(), String> {
        let (root, document) = (self.checkpoint_root()?, self.document_for_file(TITLE)?);
        let is_dirty = self.workspace.documents().get(&document);
        if !is_dirty.is_some_and(|it| it.is_dirty()) {
            self.status_message = format!("{TITLE}: no changes to save");
            return Ok(());
        }
        let target = (document, self.frame.checkpoints.most_automatic);
        let (version, guids) = (&self.version, &mut self.guids);
        let saved = self
            .workspace
            .save_automatic_checkpoint(&root, target, version, guids);
        let saved = saved.map_err(|cause| cause.to_string())?;
        self.status_message = format!("{TITLE} {} saved", saved.name);
        Ok(())
    }

    /// A checkpoint replaces the document, thus unsaved changes need an answer first.
    fn ask_open_checkpoint(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let wanted = choice_of(panel, LIST).unwrap_or_default();
        let saved = self.saved_checkpoints()?.into_iter();
        let mut saved = saved.filter(|(row, _)| row == wanted);
        let missing = || format!("{TITLE} {wanted:?}: expected a saved checkpoint");
        self.frame.checkpoints.waiting = Some(saved.next().ok_or_else(missing)?.1);
        let document = self.document_for_file(TITLE)?;
        let document = self.workspace.documents().get(&document);
        if document.is_some_and(|it| it.is_dirty()) {
            let text = format!("Open {wanted}? The unsaved changes of the document go away.");
            self.ask_deletion(OPEN_CHECKPOINT_TITLE, &text);
            return Ok(());
        }
        self.open_waiting_checkpoint()
    }

    fn open_waiting_checkpoint(&mut self) -> Result<(), String> {
        let Some(path) = self.frame.checkpoints.waiting.take() else {
            return Ok(());
        };
        let document = self.document_for_file(TITLE)?;
        let opened = self.workspace.open_checkpoint(document, &path);
        opened.map_err(|cause| cause.to_string())?;
        self.shell.close_property_panel();
        self.forget_closed_document();
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        self.status_message = format!("{TITLE} {name} opened");
        self.sync_display_from_workspace().map(drop)
    }
}
