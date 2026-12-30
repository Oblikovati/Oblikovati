// SPDX-License-Identifier: GPL-2.0-only
//! The preview of an open Freeform panel (#4405).
//!
//! The panel makes its change in an open transaction, the view gets a picture of the result, and
//! the transaction rolls back. Thus the preview shows what OK gives, and it adds no undo step.

use super::is_freeform;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_TRANSACTION_ABORT, METHOD_TRANSACTION_BEGIN};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot, WorkspaceFaceMesh};
use serde_json::json;
use std::collections::BTreeMap;

/// The linear color of the faces that the change makes, as for the panel of a part feature.
const CHANGED_RGBA: [f32; 4] = [0.30, 0.72, 0.42, 1.0];
/// The panels whose OK changes the shape of a body.
const CHANGES_SHAPE: [&str; 5] = [
    "Freeform.Subdivide",
    "Freeform.Crease",
    "Freeform.Uncrease",
    "Freeform.Flatten",
    "Freeform.Thicken",
];

/// Everything that can change the preview.
#[derive(Clone, Debug, PartialEq)]
struct PreviewKey {
    document: (DocumentId, u64),
    clipping: u64,
    panel: PropertyPanelSpec,
    items: Vec<String>,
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
        })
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
        let changed = self.dispatch_freeform_commit(panel);
        let changed = changed.and_then(|_| self.present_snapshot());
        self.call_freeform_wire(METHOD_TRANSACTION_ABORT, &json!({}))?;
        let mut changed = changed?;
        match tint_changes(&before.faces, &mut changed.faces) {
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

/// Give a color to each face that the model does not have in this form, and count these faces.
fn tint_changes(before: &[WorkspaceFaceMesh], after: &mut [WorkspaceFaceMesh]) -> usize {
    let known = before.iter().map(|face| (&face.face_key, &face.triangles));
    let known: BTreeMap<_, _> = known.collect();
    let is_new = |face: &&mut WorkspaceFaceMesh| {
        !face.is_overlay && known.get(&face.face_key) != Some(&&face.triangles)
    };
    let new = after.iter_mut().filter(is_new);
    new.map(|face| face.color = Some(CHANGED_RGBA)).count()
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
