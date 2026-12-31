// SPDX-License-Identifier: GPL-2.0-only

//! The center point format of the selected sketch points (#4422), and the line type, the weight,
//! and the color of the selected curves and of the next ones (#4430).

use crate::{types::WorkspaceError, workspace::Workspace, workspace_sketch_commit::sketch_error};
use oblikovati_api::types::SketchEntityFormat;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId, SketchWireSession};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Turn the selected points of the open sketch into center points as one undo step. When all
    /// of them are center points, turn them back. Returns whether they are center points now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.toggle_selected_center_points().is_err());
    /// ```
    pub fn toggle_selected_center_points(&mut self) -> Result<bool, WorkspaceError> {
        let selected = self.selected_sketch_entities().into_iter();
        let entities: Vec<_> = selected.map(SketchEntityId).collect();
        let (document, sketch) = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "center point: expected an open sketch, got none for {entities:?}"
            ))
        })?;
        self.state
            .edit_sketch_owner(document, "Center Point", |part| {
                part.edit_sketches(|sketches, _, _| {
                    let changed = sketches.toggle_center_points(sketch, &entities);
                    changed.map_err(sketch_error)
                })
            })
    }

    /// The format of each selected curve of the open sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_curve_formats().is_empty());
    /// ```
    pub fn selected_curve_formats(&self) -> Vec<SketchEntityFormat> {
        let Some((sketch, curves)) = self.curves_of_selection() else {
            return Vec::new();
        };
        let format = |id| sketch.entity_format(id).ok().flatten().cloned();
        let formats = curves.into_iter().map(format);
        formats.map(Option::unwrap_or_default).collect()
    }

    /// The format that the next curve of the active document gets.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.next_curve_format(), Default::default());
    /// ```
    pub fn next_curve_format(&self) -> SketchEntityFormat {
        let document = self.state.active_document_id();
        let sessions = &self.state.session_scalars.sketch.sketch_wire_sessions;
        let session = document.and_then(|document| sessions.get(&document));
        session.map_or_else(Default::default, |session| session.curve_format().clone())
    }

    /// Change the selected curves as one undo step, and the format of the next curves. The next
    /// curves are not in the document yet, thus Undo does not change their format.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.format_curves(|format| format.line_weight = 0.61).is_err());
    /// ```
    pub fn format_curves(
        &mut self,
        change: impl Fn(&mut SketchEntityFormat),
    ) -> Result<(), WorkspaceError> {
        let target = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid("geometry format: expected an open sketch, got none".into())
        })?;
        let curves = self.curves_of_selection().map(|(_, curves)| curves);
        if let Some(curves) = curves {
            self.format_owned_items("Geometry Format", target, &curves, &change)?;
        }
        let mut next = self.next_curve_format();
        change(&mut next);
        self.sketch_session_mut(target.0).set_curve_format(next);
        Ok(())
    }

    fn format_owned_items(
        &mut self,
        label: &str,
        (document, sketch): (DocumentId, DocumentSketchId),
        items: &[SketchEntityId],
        change: &impl Fn(&mut SketchEntityFormat),
    ) -> Result<(), WorkspaceError> {
        self.state.edit_sketch_owner(document, label, |part| {
            part.edit_sketches(|sketches, _, _| {
                let changed = items.iter().try_for_each(|item| {
                    let geometry = sketches.get(sketch)?.geometry();
                    let mut format = geometry.entity_format(*item)?.cloned().unwrap_or_default();
                    change(&mut format);
                    sketches.set_entity_format(sketch, *item, format)
                });
                changed.map_err(sketch_error)
            })
        })
    }

    /// The format of each point and curve that the open sketch has; other numbers give nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_item_formats(&[7]).is_empty());
    /// ```
    pub fn sketch_item_formats(&self, items: &[u64]) -> Vec<SketchEntityFormat> {
        let Some(sketch) = self.edited_geometry() else {
            return Vec::new();
        };
        let formats = items
            .iter()
            .map(|id| sketch.entity_format(SketchEntityId(*id)));
        let known = formats.filter_map(Result::ok);
        known
            .map(|format| format.cloned().unwrap_or_default())
            .collect()
    }

    /// Change the format of points and curves of the open sketch, as one undo step. The format of
    /// the next curves stays.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.format_sketch_items(&[7], |format| format.line_weight = 0.61).is_err());
    /// ```
    pub fn format_sketch_items(
        &mut self,
        items: &[u64],
        change: impl Fn(&mut SketchEntityFormat),
    ) -> Result<(), WorkspaceError> {
        let target = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "geometry properties: expected an open sketch, got none for {items:?}"
            ))
        })?;
        let items: Vec<_> = items.iter().copied().map(SketchEntityId).collect();
        self.format_owned_items("Geometry Properties", target, &items, &change)
    }

    /// The name and the description of each line type in the text of a `.lin` file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.line_types_in("*DOT,. . .\nA,0,-.25")[0].0, "DOT");
    /// ```
    pub fn line_types_in(&self, content: &str) -> Vec<(String, String)> {
        SketchWireSession::line_types_in(content)
    }

    fn sketch_session_mut(&mut self, document: DocumentId) -> &mut SketchWireSession {
        let sessions = &mut self.state.session_scalars.sketch.sketch_wire_sessions;
        sessions.entry(document).or_default()
    }

    /// The names of the line types that the open sketch has from files, the last one first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.loaded_line_types().is_empty());
    /// ```
    pub fn loaded_line_types(&self) -> Vec<&str> {
        let placed = self
            .open_sketch()
            .and_then(|(document, sketch)| self.state.sketches_of(document)?.get(sketch).ok());
        let types = placed.into_iter().flat_map(|it| it.drafting().line_types());
        types.map(|loaded| loaded.name.as_str()).collect()
    }
}
