// SPDX-License-Identifier: GPL-2.0-only
//! The preview of an open Freeform panel (#4405).
//!
//! The panel makes its change in an open transaction, the view gets a picture of the result, and
//! the transaction rolls back. Thus the preview shows what OK gives, and it adds no undo step.

use super::is_freeform;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_TRANSACTION_ABORT, METHOD_TRANSACTION_BEGIN};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot};
use serde_json::json;
use std::collections::BTreeMap;

/// The panels whose OK changes the shape of a body.
const CHANGES_SHAPE: [&str; 8] = [
    "Freeform.Subdivide",
    "Freeform.Crease",
    "Freeform.Uncrease",
    "Freeform.ModifyCrease",
    "Freeform.Flatten",
    "Freeform.Thicken",
    "Freeform.MatchEdge",
    ALIGN_FORM,
];

/// This panel belongs to the command line, thus its selections are not in the shell.
const ALIGN_FORM: &str = "Freeform.AlignForm";

/// Everything that can change the preview.
#[derive(Clone, Debug, PartialEq)]
struct PreviewKey {
    document: (DocumentId, u64),
    clipping: u64,
    panel: PropertyPanelSpec,
    items: Vec<String>,
    values: BTreeMap<String, PanelValue>,
}

#[derive(Default)]
pub(in crate::runtime) struct FreeformPreviewState {
    key: Option<PreviewKey>,
    is_drawn: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Draw the model with the change of the open Freeform panel. It gives `false` when no such
    /// panel is complete.
    pub(in crate::runtime) fn refresh_freeform_preview(&mut self) -> Result<bool, String> {
        self.drop_refs_of_other_document();
        let key = self.freeform_preview_key();
        let has_input = key.is_some();
        if self.frame.freeform_preview.key != key {
            self.frame.freeform_preview.key.clone_from(&key);
            self.draw_freeform_preview(key.map(|key| key.panel))?;
            // Match Edge writes its tolerance into the panel, and that is no new input.
            self.frame.freeform_preview.key = self.freeform_preview_key();
        }
        Ok(has_input)
    }

    fn freeform_preview_key(&self) -> Option<PreviewKey> {
        let panel = self.shell.property_panel().active_spec()?;
        let changes = CHANGES_SHAPE.contains(&panel.command_id.as_str());
        if !is_freeform(panel) || !changes || !panel.is_valid() {
            return None;
        }
        let document = self.workspace.active_document()?;
        Some(PreviewKey {
            document: (document.id(), document.generation()),
            clipping: self.workspace.live_clipping().1,
            panel: panel.clone(),
            items: self.frame.pending_freeform_refs.clone(),
            values: self.command_line_values(),
        })
    }

    fn command_line_values(&self) -> BTreeMap<String, PanelValue> {
        let tool = self.workspace.repl().active_tool();
        tool.map(|tool| tool.commit_values()).unwrap_or_default()
    }

    /// Move the form as OK does. The caller has an open transaction, which takes it back.
    fn preview_alignment(&mut self) -> Result<String, String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Align Form: expected an open part")?;
        let values = self.command_line_values();
        let aligned = self.workspace.edit_part(document, "Preview", |part| {
            part.adopt_editor(ALIGN_FORM, &values)
        });
        aligned.map_err(|cause| cause.to_string())?;
        Ok("Aligned the form".into())
    }

    fn draw_freeform_preview(&mut self, panel: Option<PropertyPanelSpec>) -> Result<(), String> {
        let changed = panel.map(|panel| self.changed_snapshot(&panel)).transpose();
        let changed = changed.unwrap_or_else(|cause| {
            self.status_message = format!("No preview: {cause}");
            None
        });
        let was_drawn = self.frame.freeform_preview.is_drawn;
        self.frame.freeform_preview.is_drawn = changed.is_some();
        match changed {
            Some(snapshot) => self.show_scene_of(&snapshot),
            None if was_drawn => self.show_accepted_scene()?,
            None => {}
        }
        Ok(())
    }

    /// The model after OK in `panel`. The document stays as it is.
    fn changed_snapshot(
        &mut self,
        panel: &PropertyPanelSpec,
    ) -> Result<WorkspaceDisplaySnapshot, String> {
        let before = self.present_snapshot()?;
        self.call_freeform_wire(METHOD_TRANSACTION_BEGIN, &json!({ "label": "Preview" }))?;
        let changed = match panel.command_id.as_str() {
            "Freeform.MatchEdge" => self.preview_edge_match(panel),
            ALIGN_FORM => self.preview_alignment(),
            _ => self.dispatch_freeform_commit(panel),
        };
        let changed = changed.and_then(|_| self.present_snapshot());
        self.call_freeform_wire(METHOD_TRANSACTION_ABORT, &json!({}))?;
        let mut changed = changed?;
        match changed.tint_added_faces(&before) {
            0 => Err("the change gives no new face".into()),
            _ => Ok(changed),
        }
    }

    fn present_snapshot(&mut self) -> Result<WorkspaceDisplaySnapshot, String> {
        let shown = self.workspace.active_display_snapshot();
        let shown = shown.map_err(|cause| cause.to_string())?;
        shown.ok_or_else(|| "expected an open document".into())
    }
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
