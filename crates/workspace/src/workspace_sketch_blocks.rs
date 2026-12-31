// SPDX-License-Identifier: GPL-2.0-only
//! Create Block in the open sketch (#4430).

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, edited_sketch, tool_of},
    workspace_sketch_measure::measured_item,
    workspace_sketch_selection::entity_prefix,
    workspace_state::WorkspaceState,
};
use oblikovati_api::types::Color;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{
    DocumentSketchId, SketchEntityId, SketchError, SketchToolKind, SketchToolSlice,
};
use oblikovati_storage::DocumentFiles;

/// Group the selected geometry as one step of Undo.
pub(crate) fn group_block(
    state: &mut WorkspaceState,
    (document, sketch): (DocumentId, DocumentSketchId),
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> Result<(), WorkspaceError> {
    state.edit_part(document, tool.undo_step_name(), |part| {
        part.edit_sketches_and_parameters(|sketches, parameters, ids, _| {
            tool.group_block(values, (sketches, sketch), parameters, ids)
        })
    })?;
    Ok(())
}

impl<F: DocumentFiles> Workspace<F> {
    /// Put the geometry of a placed block of the open sketch where the sketch tools can change it.
    /// Returns the mark for [`Self::finish_sketch_block`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.open_sketch_block(4).is_err());
    /// ```
    pub fn open_sketch_block(&mut self, instance: u64) -> Result<u64, WorkspaceError> {
        let (document, sketch) = self.sketch_with_blocks()?;
        let edited = self.state.edit_part(document, "Edit Block", |part| {
            part.edit_sketches_and_parameters(|sketches, _, ids, _| {
                let opened = sketches.open_block(sketch, SketchEntityId(instance), ids);
                opened.map_err(SketchError::into_domain_error)
            })
        });
        self.state.clear_selection();
        edited.map(|(mark, _)| mark)
    }

    /// Give the changed geometry to the definition of the block.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.finish_sketch_block(4, 0).is_err());
    /// ```
    pub fn finish_sketch_block(&mut self, instance: u64, mark: u64) -> Result<(), WorkspaceError> {
        let (document, sketch) = self.sketch_with_blocks()?;
        self.state.clear_selection();
        let finished = self.state.edit_part(document, "Finish Edit Block", |part| {
            part.edit_sketches_and_parameters(|sketches, _, _, _| {
                let done = sketches.replace_edited_block(sketch, SketchEntityId(instance), mark);
                done.map_err(SketchError::into_domain_error)
            })
        });
        finished.map(|_| ())
    }

    /// Select a placed block of the open sketch in place of the present selection.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.choose_sketch_block(4);
    /// assert!(ws.selected_sketch_entities().is_empty());
    /// ```
    pub fn choose_sketch_block(&mut self, instance: u64) {
        self.state.clear_selection();
        self.select_placed_block(instance);
    }

    /// Select the placed block with a curve at `point`; false when no block is there. `extend`
    /// adds it to the selection or takes it away.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.select_sketch_block_at([0.0; 2], 0.1, false));
    /// ```
    pub fn select_sketch_block_at(&mut self, point: [f64; 2], radius: f64, extend: bool) -> bool {
        let item = measured_item(&self.state, point, radius).ok().flatten();
        let block = item.and_then(|item| item.block_instance());
        let Some((block, (document, sketch))) = block.zip(self.sketch_with_blocks().ok()) else {
            return false;
        };
        let key = format!("{}{}", entity_prefix(sketch), block.0);
        self.choose_sketch_item(document, key, extend);
        true
    }

    /// The selected placed blocks of the open sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_sketch_blocks().is_empty());
    /// ```
    pub fn selected_sketch_blocks(&self) -> Vec<u64> {
        let Ok((document, sketch)) = self.sketch_with_blocks() else {
            return Vec::new();
        };
        let part = self.state.require_part(document).ok();
        let placed = part.and_then(|part| part.document().sketches().get(sketch).ok());
        let blocks = placed.map_or(&[][..], |placed| placed.block_instances());
        let prefix = entity_prefix(sketch);
        let is_selected = |id: u64| {
            let key = format!("{prefix}{id}");
            let mut items = self.state.selection.items().iter();
            items.any(|item| item.document == document && item.reference_key == key)
        };
        let ids = blocks.iter().map(|block| block.id().0);
        ids.filter(|id| is_selected(*id)).collect()
    }

    /// Give a block definition a color and line properties, as one step of Undo.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.style_block_definition("Rib", None, (None, None, None)).is_err());
    /// ```
    pub fn style_block_definition(
        &mut self,
        name: &str,
        color: Option<Color>,
        (line_type, weight, scale): (Option<String>, Option<f32>, Option<f32>),
    ) -> Result<(), WorkspaceError> {
        let document = self.state.active_document_id();
        let document = document.ok_or_else(no_document)?;
        let styled = self.state.edit_part(document, "Block Properties", |part| {
            part.edit_sketches_and_parameters(|sketches, _, _, _| {
                let done =
                    sketches.set_block_definition_style(name, color, line_type, weight, scale);
                done.map_err(SketchError::into_domain_error)
            })
        });
        styled.map(|_| ())
    }

    /// Give one placed block of the open sketch a color and line properties, as one step of Undo.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.style_block_instance(4, None, (None, None, None)).is_err());
    /// ```
    pub fn style_block_instance(
        &mut self,
        instance: u64,
        color: Option<Color>,
        line: (Option<String>, Option<f32>, Option<f32>),
    ) -> Result<(), WorkspaceError> {
        let (document, sketch) = self.sketch_with_blocks()?;
        let styled = self.state.edit_part(document, "Block Properties", |part| {
            part.edit_sketches_and_parameters(|sketches, _, _, _| {
                let target = (sketch, SketchEntityId(instance));
                let done = sketches.set_block_instance_style(target, color, line);
                done.map_err(SketchError::into_domain_error)
            })
        });
        styled.map(|_| ())
    }

    fn sketch_with_blocks(&self) -> Result<(DocumentId, DocumentSketchId), WorkspaceError> {
        let document = self.state.active_document_id().ok_or_else(no_document)?;
        Ok((document, edited_sketch(&self.state, document)?))
    }

    /// Create Block starts with a name that no block of the document has.
    pub(crate) fn propose_block_name(&mut self) {
        let active = self.state.repl.active_tool();
        let tool = active.and_then(|tool| tool_of(tool.command_id()));
        if tool.is_none_or(|tool| tool.kind() != SketchToolKind::CreateBlock) {
            return;
        }
        let part = self
            .state
            .active_document_id()
            .map(|id| self.state.require_part(id));
        if let Some(Ok(part)) = part {
            let name = SketchToolSlice::proposed_block_name(part.document().sketches());
            let field = SketchToolSlice::BLOCK_NAME_FIELD;
            let _ = self
                .state
                .repl
                .apply_panel_edit(field, PanelValue::Text(name));
        }
    }
}

fn no_document() -> WorkspaceError {
    WorkspaceError::Invalid("sketch block: expected an active part".into())
}
