// SPDX-License-Identifier: GPL-2.0-only
//! Dimension Visibility of a sketch in the Model Browser (#4429). A 3D sketch keeps the choice in
//! the document. The API has no such property for a 2D sketch, thus the window keeps that choice
//! until it closes.

use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_SKETCH3_D_SET_PROPERTY, SetSketch3DPropertyArgs};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_gui::GuiBrowserSketch;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

/// The 2D sketches whose dimensions the user hid.
#[derive(Debug, Default)]
pub(in crate::runtime) struct HiddenDimensions {
    sketches: BTreeSet<(DocumentId, DocumentSketchId)>,
    /// The sketch that was open at the last look; an open sketch shows its dimensions.
    open: Option<DocumentSketchId>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show or hide the dimensions of a visible sketch that is not open.
    pub(in crate::runtime) fn show_sketch_dimensions(
        &mut self,
        sketch: DocumentSketchId,
        shown: bool,
    ) -> Result<(), String> {
        let spatial = self.spatial_sketches();
        if let Some(index) = spatial.iter().position(|(id, ..)| *id == sketch) {
            return self.show_spatial_dimensions(index, shown);
        }
        let document = self.workspace.active_document_id();
        let refused = || format!("sketch {}: expected an open document", sketch.0);
        let document = document.ok_or_else(refused)?;
        self.keep_hidden((document, sketch), !shown);
        // The rows of the browser have the check mark, and the labels come back from the document.
        self.frame.projection.key = None;
        self.refresh_sketch_annotations();
        Ok(())
    }

    fn keep_hidden(&mut self, key: (DocumentId, DocumentSketchId), hides: bool) {
        let hidden = &mut self.frame.hidden_dimensions.sketches;
        let _changes = if hides {
            hidden.insert(key)
        } else {
            hidden.remove(&key)
        };
    }

    fn show_spatial_dimensions(&mut self, index: usize, shown: bool) -> Result<(), String> {
        let args = SetSketch3DPropertyArgs {
            sketch_index: i64::try_from(index).map_err(|cause| cause.to_string())?,
            property: "dimensionsVisible".into(),
            value: shown.to_string(),
        };
        self.run_wire_change(METHOD_SKETCH3_D_SET_PROPERTY, &args)
    }

    pub(super) fn mark_hidden_dimensions(&self, rows: &mut [GuiBrowserSketch]) {
        for row in rows {
            row.dimensions_shown = !self.hides_dimensions(row.id);
        }
    }

    fn hides_dimensions(&self, sketch: DocumentSketchId) -> bool {
        let document = self.workspace.active_document_id();
        let hidden = &self.frame.hidden_dimensions.sketches;
        document.is_some_and(|document| hidden.contains(&(document, sketch)))
    }

    /// Take the labels of the hidden dimensions out of the ones that the last read brought.
    pub(super) fn drop_hidden_dimensions(&mut self) {
        if self.frame.hidden_dimensions.sketches.is_empty() {
            return;
        }
        let open = self.active_sketch();
        if self.frame.hidden_dimensions.open != open {
            self.frame.hidden_dimensions.open = open;
            self.refresh_sketch_annotations();
        }
        let mut labels = std::mem::take(&mut self.frame.annotations);
        labels.retain(|label| {
            let SketchAnnotation::Dimension(label) = label else {
                return true;
            };
            let sketch = DocumentSketchId(label.sketch);
            open == Some(sketch) || !self.hides_dimensions(sketch)
        });
        self.frame.annotations = labels;
    }
}
