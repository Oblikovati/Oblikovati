// SPDX-License-Identifier: GPL-2.0-only
//! Circular Pattern in the open sketch (#4430).

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, edited_sketch, tool_of},
    workspace_state::WorkspaceState,
};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::{PanelValue, SketchDimensionLabel};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchToolSlice};
use oblikovati_storage::DocumentFiles;
use std::{borrow::Cow, collections::BTreeSet};

/// Make or change the pattern as one step of Undo.
pub(crate) fn place_pattern(
    state: &mut WorkspaceState,
    (document, sketch): (DocumentId, DocumentSketchId),
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> Result<(), WorkspaceError> {
    state.edit_part(document, tool.undo_step_name(), |part| {
        part.edit_sketches_and_parameters(|sketches, parameters, ids, _| {
            tool.place_circular_pattern(values, (sketches, sketch), parameters, ids)
        })
    })?;
    Ok(())
}

impl<F: DocumentFiles> Workspace<F> {
    /// The values with which Circular Pattern edits the pattern `id` of the open sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.circular_pattern_values(4).is_err());
    /// ```
    pub fn circular_pattern_values(
        &self,
        id: u64,
    ) -> Result<Vec<(String, PanelValue)>, WorkspaceError> {
        let sketch = self.edited_geometry();
        let values = sketch.and_then(|it| SketchToolSlice::circular_pattern_values(it, id));
        values.ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "circular pattern {id}: expected a pattern of the open sketch"
            ))
        })
    }

    /// The angles of the circular patterns of the open sketch as labels, in sketch coordinates. A
    /// pattern that the user edits has no label, because its copies are the preview.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_pattern_labels().is_empty());
    /// ```
    pub fn sketch_pattern_labels(&self) -> Vec<SketchDimensionLabel> {
        let shown = self.sketch_before_pattern_edit();
        shown.map_or_else(Vec::new, |sketch| SketchToolSlice::pattern_labels(&sketch))
    }

    /// The entities of the open sketch that an edit of a pattern will replace. The window hides
    /// them, because the preview shows the new copies.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.replaced_pattern_copies().is_empty());
    /// ```
    pub fn replaced_pattern_copies(&self) -> BTreeSet<(u64, u64)> {
        let open = self.state.active_document_id();
        let open = open.and_then(|document| edited_sketch(&self.state, document).ok());
        let (Some(owner), Some(Cow::Owned(before)), Some(sketch)) = (
            open,
            self.sketch_before_pattern_edit(),
            self.edited_geometry(),
        ) else {
            return BTreeSet::new();
        };
        let stays = before.read_index();
        let all = sketch.read_index();
        let gone = all
            .entity_ids()
            .iter()
            .filter(|id| !stays.entity_ids().contains(id));
        gone.map(|id| (owner.0, id.0)).collect()
    }

    /// The open sketch, without the copies of the pattern that the user edits.
    fn sketch_before_pattern_edit(&self) -> Option<Cow<'_, Sketch2D>> {
        let sketch = self.edited_geometry()?;
        let active = self.state.repl.active_tool();
        let tool = active.and_then(|active| Some((tool_of(active.command_id())?, active)));
        Some(tool.map_or(Cow::Borrowed(sketch), |(tool, active)| {
            tool.without_edited_pattern(&active.commit_values(), sketch)
        }))
    }

    /// Give the click to Circular Pattern, which can have more than one kind of pick. `None` for
    /// the other tools.
    pub(crate) fn pick_for_pattern(
        &mut self,
        point: [f64; 2],
        radius: f64,
    ) -> Option<CommandLineResult> {
        let changed = self.with_active_tool(|tool, values, (sketch, parameters)| {
            tool.pattern_pick(values, (point, radius), sketch, parameters)
        })??;
        let mut step = CommandLineResult {
            awaiting: true,
            ..Default::default()
        };
        for (field, value) in changed {
            step = self.edit_active_tool_field(&field, value);
        }
        Some(step)
    }
}
