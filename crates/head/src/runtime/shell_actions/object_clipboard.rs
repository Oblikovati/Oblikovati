// SPDX-License-Identifier: GPL-2.0-only
//! Copy, Cut and Paste for the picked surfaces and curves of a part (#4405).

use super::{WireRequest, scene_delete::is_whole};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{BodyInfo, METHOD_MODEL_SELECT, SelectArgs};
use oblikovati_foundation::{DatumFeatureId, DocumentId};
use oblikovati_workspace::DocumentFiles;

const COPY: &str = "Edit.Copy";
const CUT: &str = "Edit.Cut";
const PASTE: &str = "Edit.Paste";
/// The tools that start with the objects that the user picked before.
const OBJECT_TOOLS: [&str; 2] = ["Edit.DuplicateObject", "Edit.DuplicateMirror"];
const NOTHING: &str = "Nothing to copy: pick surfaces or curves";
const EMPTY: &str = "Nothing to paste: the clipboard is empty";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command, or when a sketch is
    /// open, because the geometry of a sketch has its own clipboard.
    pub(super) fn try_object_clipboard_command(&mut self, command: &str) -> Result<bool, String> {
        if self.frame.in_sketch || !self.is_active_part() {
            return Ok(false);
        }
        match command {
            COPY => {
                self.copy_picks()?;
            }
            CUT => self.cut_picks()?,
            PASTE => self.paste_copied()?,
            _ => return self.try_expand_instances_command(command),
        }
        Ok(true)
    }

    /// Copy can take the present picks; a sketch gives its own answer.
    pub(in crate::runtime) fn can_copy_picks(&self) -> bool {
        self.frame.in_sketch || !self.selected_model_items().is_empty()
    }

    /// Put the picked surfaces and curves into the panel of a tool that duplicates objects.
    pub(in crate::runtime) fn use_objects_in_panel(&mut self, command: &str) {
        if !OBJECT_TOOLS.contains(&command) {
            return;
        }
        let Ok(bodies) = self.whole_picks() else {
            return;
        };
        let rows = bodies.iter().map(|body| format!("body/{}", body.index));
        self.select_items(rows.collect());
        self.use_selection_in_panel();
    }

    /// The surfaces and the curves that are picked as a whole.
    fn whole_picks(&mut self) -> Result<Vec<BodyInfo>, String> {
        let items = self.picked_items()?;
        let mut bodies = self.listed_bodies()?;
        bodies.retain(|body| is_whole(body, &items));
        Ok(bodies)
    }

    /// The number of copied objects. Without a pick the clipboard keeps its objects.
    fn copy_picks(&mut self) -> Result<usize, String> {
        let bodies = self.whole_picks()?;
        let keys: Vec<String> = bodies.into_iter().map(|body| body.key).collect();
        let copied = self.workspace.copy_objects(self.clipboard_part()?, &keys);
        copied.map_err(|cause| cause.to_string())?;
        self.status_message = match keys.len() {
            0 => NOTHING.into(),
            count => format!("{count} objects copied"),
        };
        Ok(keys.len())
    }

    fn cut_picks(&mut self) -> Result<(), String> {
        match self.copy_picks()? {
            0 => Ok(()),
            _ => self.delete_active("Cut"),
        }
    }

    fn paste_copied(&mut self) -> Result<(), String> {
        let pasted = self.workspace.paste_objects(self.clipboard_part()?);
        let pasted = pasted.map_err(|cause| cause.to_string())?;
        if pasted.is_empty() {
            self.status_message = EMPTY.into();
            return Ok(());
        }
        self.sync_display_from_workspace()?;
        self.pick_pasted(&pasted)?;
        self.status_message = format!("{} objects pasted", pasted.len());
        Ok(())
    }

    /// The user can move the pasted objects immediately.
    fn pick_pasted(&mut self, pasted: &[DatumFeatureId]) -> Result<(), String> {
        let mut bodies = self.listed_bodies()?;
        bodies.retain(|body| pasted.iter().any(|it| it.0 == body.feature_id));
        let args = SelectArgs {
            refs: Some(bodies.into_iter().map(|body| body.key).collect()),
            mode: "replace".into(),
        };
        self.run_request(&WireRequest::new(METHOD_MODEL_SELECT, &args)?)
    }

    fn clipboard_part(&self) -> Result<DocumentId, String> {
        let active = self.workspace.active_document_id();
        active.ok_or_else(|| "clipboard: expected an open part".into())
    }
}

#[cfg(test)]
#[path = "object_clipboard_tests.rs"]
mod tests;
