// SPDX-License-Identifier: GPL-2.0-only
//! Copy geometry of the open sketch to the clipboard of the application, and paste it (#4430).

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{sketch_error, tool_of},
    workspace_sketch_queries::expand_entity_ids,
};
use oblikovati_api::types::SKETCH_ENVIRONMENT;
use oblikovati_command_core::{
    BindableOperation, BindingError, BindingScope, KeyboardRouter, ShortcutChord, TriggerMode,
};
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId};
use oblikovati_storage::DocumentFiles;

const PASTE: &str = "Sketch.Paste";
const PASTE_CHORD: &str = "Ctrl+V";

/// Geometry as it was at the copy. A later change of the sketch does not change it.
pub(crate) struct CopiedGeometry {
    source: Sketch2D,
    entities: Vec<SketchEntityId>,
    base: [f64; 2],
}

/// The key of Paste works only in an open sketch.
pub(crate) fn register_paste_key(router: &mut KeyboardRouter) -> Result<(), BindingError> {
    router.register_operation(BindableOperation {
        operation_id: PASTE.into(),
        command_id: PASTE.into(),
        display_name: "Paste".into(),
        scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
        trigger: TriggerMode::PressOnce,
        default_chord: ShortcutChord::parse(PASTE_CHORD).ok(),
    })
}

impl<F: DocumentFiles> Workspace<F> {
    /// Keep `entities` of the open sketch for a paste. `base` is the place, in centimeters, that a
    /// paste puts at the pointer.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.copy_sketch_geometry(&[4], [0.0; 2]).is_err(), "no sketch is open");
    /// ```
    pub fn copy_sketch_geometry(
        &mut self,
        entities: &[u64],
        base: [f64; 2],
    ) -> Result<(), WorkspaceError> {
        let source = self.edited_geometry().cloned().ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "copy sketch geometry {entities:?}: expected an open sketch"
            ))
        })?;
        let entities = entities.iter().copied().map(SketchEntityId).collect();
        self.state.aux.copied_geometry = Some(CopiedGeometry {
            source,
            entities,
            base,
        });
        Ok(())
    }

    /// Paste the copied geometry with its base at `place`, in centimeters, as one undo step.
    /// Returns the numbers of the new entities.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.paste_sketch_geometry([0.0; 2]).is_err(), "nothing was copied");
    /// ```
    pub fn paste_sketch_geometry(&mut self, place: [f64; 2]) -> Result<Vec<u64>, WorkspaceError> {
        let missing =
            |what| WorkspaceError::Invalid(format!("paste at {place:?}: expected {what}"));
        let (document, sketch) = self
            .open_sketch()
            .ok_or_else(|| missing("an open sketch"))?;
        let copied = self.state.aux.copied_geometry.take();
        let copied = copied.ok_or_else(|| missing("copied sketch geometry"))?;
        let pasted = self.state.edit_part(document, "Paste", |part| {
            part.edit_sketches_and_parameters(|sketches, _, ids, _| {
                copied.append_to((sketches, sketch), place, ids)
            })
        });
        self.state.aux.copied_geometry = Some(copied);
        Ok(pasted?.0)
    }

    /// The places of the picks of the active sketch tool, in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_tool_places().is_empty());
    /// ```
    pub fn sketch_tool_places(&self) -> Vec<[f64; 2]> {
        let places = || {
            let active = self.state.repl.active_tool()?;
            let tool = tool_of(active.command_id())?;
            let part = self.state.require_part(self.state.active_document_id()?);
            let parameters = part.ok()?.document().parameters();
            let sketch = self.edited_geometry()?;
            Some(tool.picked_places(&active.commit_values(), sketch, parameters))
        };
        places().unwrap_or_default()
    }

    /// The middle of `entities` of the open sketch, in centimeters: the center of a round curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.middle_of_sketch_entities(&[4]), None);
    /// ```
    pub fn middle_of_sketch_entities(&self, entities: &[u64]) -> Option<[f64; 2]> {
        let sketch = self.edited_geometry()?;
        let ids = expand_entity_ids(sketch, entities).into_iter();
        let places = ids.filter_map(|id| Some(sketch.point(id).ok()?.position));
        let grow = |area: Option<[[f64; 2]; 2]>, at: [f64; 2]| {
            let [low, high] = area.unwrap_or([at; 2]);
            let edge = |axis: usize| (low[axis].min(at[axis]), high[axis].max(at[axis]));
            let [x, y] = [edge(0), edge(1)];
            Some([[x.0, y.0], [x.1, y.1]])
        };
        let [low, high] = places.fold(None, grow)?;
        Some([0, 1].map(|axis| (low[axis] + high[axis]) * 0.5))
    }
}

impl CopiedGeometry {
    fn append_to(
        &self,
        (sketches, sketch): (&mut DocumentSketches, DocumentSketchId),
        place: [f64; 2],
        ids: &mut RecipeIdAllocator,
    ) -> Result<Vec<u64>, DomainError> {
        let shift = [0, 1].map(|axis| place[axis] - self.base[axis]);
        let placed = sketches.get(sketch).map_err(sketch_error)?;
        let mut target = placed.geometry().clone();
        let made = target.paste_selection(&self.source, &self.entities, shift, ids)?;
        let replaced = sketches.replace_geometry(sketch, target);
        replaced.map_err(sketch_error)?;
        Ok(made.into_iter().map(|id| id.0).collect())
    }
}
