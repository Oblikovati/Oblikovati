// SPDX-License-Identifier: GPL-2.0-only

//! The selected entities of the open sketch, and the commands that use them (#4308).

use crate::{
    selection::{SelectionItem, SelectionKind},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::edited_sketch,
};
use oblikovati_api::{
    types::{INFERENCE_SCOPE_ALL_GEOMETRY, SketchFormatModes},
    wire::{CommandLineResult, SketchInferenceScopeView},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, ToolPick};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};
use oblikovati_storage::DocumentFiles;

/// These tools use the position of the click, thus a selection is not sufficient for them.
const CLICKED_POSITION_TOOLS: [&str; 3] = ["Sketch.Trim", "Sketch.Extend", "Sketch.Split"];

impl<F: DocumentFiles> Workspace<F> {
    /// Select the entity of the open sketch at `point`. `extend` adds it to the selection or takes
    /// it away; without `extend`, a click on nothing clears the selection.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.select_sketch_entity_at([0.0; 2], 0.1, false);
    /// assert!(ws.selected_sketch_entities().is_empty());
    /// ```
    pub fn select_sketch_entity_at(&mut self, point: [f64; 2], radius: f64, extend: bool) {
        let entity = self.sketch_entity_near(point, radius).map(|(id, _)| id);
        let place = self.open_sketch();
        match entity.zip(place) {
            Some((entity, (document, sketch))) => {
                let item = selection_item(document, sketch, entity);
                if extend {
                    self.state.toggle_selection(item);
                } else {
                    self.state.select_single(item);
                }
            }
            None if !extend => drop(self.clear_selection()),
            None => {}
        }
    }

    /// The selected entities that the open sketch still has.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_sketch_entities().is_empty());
    /// ```
    pub fn selected_sketch_entities(&self) -> Vec<u64> {
        let Some(((document, sketch), geometry)) = self.open_sketch().zip(self.edited_geometry())
        else {
            return Vec::new();
        };
        let prefix = entity_prefix(sketch);
        let items = self.state.selection.items().iter();
        items
            .filter(|item| item.document == document)
            .filter_map(|item| item.reference_key.strip_prefix(&prefix)?.parse().ok())
            .filter(|id| geometry.entity_kind(SketchEntityId(*id)).is_ok())
            .collect()
    }

    /// Delete the selected entities, with the relations that need them, as one undo step.
    /// Returns the number of deleted entities.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.delete_selected_sketch_entities().is_err());
    /// ```
    pub fn delete_selected_sketch_entities(&mut self) -> Result<usize, WorkspaceError> {
        let entities = self.selected_sketch_entities();
        let Some((document, sketch)) = self.open_sketch().filter(|_| !entities.is_empty()) else {
            return Err(WorkspaceError::Invalid(
                "delete sketch geometry: expected selected entities in an open sketch, got none"
                    .into(),
            ));
        };
        let entities: Vec<_> = entities.into_iter().map(SketchEntityId).collect();
        let deleted = self
            .state
            .edit_part(document, "Delete Sketch Geometry", |part| {
                part.delete_sketch_entities(sketch, &entities)
            })?;
        self.clear_selection();
        Ok(deleted.0)
    }

    /// Give the selected entities to the sketch command that starts, and clear the selection.
    /// `None` when the command takes no selection. The command can finish with these picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.pick_selection_with_sketch_tool().is_none());
    /// ```
    pub fn pick_selection_with_sketch_tool(&mut self) -> Option<CommandLineResult> {
        let selected = self.selected_sketch_entities();
        if selected.is_empty() || !self.tool_takes_a_selection() {
            return None;
        }
        self.clear_selection();
        let picks: Vec<ToolPick> = selected
            .into_iter()
            .map(|id| ToolPick::Entity {
                id: id.to_string(),
                role: self.role_of(id).into(),
            })
            .collect();
        let mut step = None;
        for pick in picks {
            let taken = self.state.repl.apply_viewport_pick(pick);
            let finished = self.commit_finished_tool(taken);
            let more = finished.awaiting && finished.error.is_empty();
            step = Some(finished);
            if !more {
                break;
            }
        }
        step
    }

    /// The format that new geometry gets in the sketches of the active document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).sketch_format_modes().construction);
    /// ```
    pub fn sketch_format_modes(&self) -> SketchFormatModes {
        let document = self.state.active_document_id();
        let sessions = &self.state.session_scalars.sketch_wire_sessions;
        let session = document.and_then(|document| sessions.get(&document));
        session.map_or_else(Default::default, |session| session.format_modes().clone())
    }

    /// The geometry that the line tool may infer relations from in one sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let scope = Workspace::new(MemoryDocumentFiles::default()).sketch_inference_scope(1);
    /// assert_eq!(scope.scope, oblikovati_api::types::INFERENCE_SCOPE_ALL_GEOMETRY);
    /// ```
    pub fn sketch_inference_scope(&self, sketch: u64) -> SketchInferenceScopeView {
        let document = self.state.active_document_id();
        let sessions = &self.state.session_scalars.sketch_wire_sessions;
        let session = document.and_then(|document| sessions.get(&document));
        let stored = session.and_then(|session| session.inference_scope(sketch));
        let (scope, entities) = stored
            .cloned()
            .unwrap_or((INFERENCE_SCOPE_ALL_GEOMETRY, Vec::new()));
        SketchInferenceScopeView {
            sketch_index: i64::try_from(sketch).unwrap_or_default(),
            scope,
            entities: Some(entities),
        }
    }

    /// A new shape is construction geometry while the construction format is on.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.apply_sketch_format_to_tool();
    /// ```
    pub fn apply_sketch_format_to_tool(&mut self) {
        if self.sketch_format_modes().construction && self.tool_has_control("construction") {
            self.edit_active_tool_field("construction", PanelValue::Toggle(true));
        }
    }

    fn tool_takes_a_selection(&self) -> bool {
        let tool = self.state.repl.active_tool();
        let command = tool.map(|tool| tool.command_id()).unwrap_or_default();
        command.starts_with("Sketch.")
            && !CLICKED_POSITION_TOOLS.contains(&command)
            && self.tool_has_control("entities")
    }

    fn tool_has_control(&self, wanted: &str) -> bool {
        let spec = self.state.repl.active_tool().map(|tool| tool.panel_spec());
        let sections = spec.into_iter().flat_map(|spec| spec.sections);
        let mut controls = sections.flat_map(|section| section.controls);
        controls.any(|control| match control {
            PanelControlSpec::Selector { id, .. } | PanelControlSpec::Toggle { id, .. } => {
                id == wanted
            }
            _ => false,
        })
    }

    pub(crate) fn open_sketch(&self) -> Option<(DocumentId, DocumentSketchId)> {
        let document = self.state.active_document_id()?;
        let sketch = edited_sketch(&self.state, document).ok()?;
        Some((document, sketch))
    }
}

fn entity_prefix(sketch: DocumentSketchId) -> String {
    format!("sketch:{}/entity/", sketch.0)
}

fn selection_item(document: DocumentId, sketch: DocumentSketchId, entity: u64) -> SelectionItem {
    let reference_key = format!("{}{entity}", entity_prefix(sketch));
    SelectionItem {
        document,
        kind: SelectionKind::SketchEntity,
        label: reference_key.clone(),
        reference_key,
    }
}
