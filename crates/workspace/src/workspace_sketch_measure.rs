// SPDX-License-Identifier: GPL-2.0-only

//! The Measure command in an open sketch (#4430). It only reads, thus it makes no undo step.

use crate::{
    types::WorkspaceError, workspace::Workspace, workspace_sketch_commit::edited_sketch,
    workspace_state::WorkspaceState,
};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId, SketchMeasurePick};
use oblikovati_storage::DocumentFiles;

/// Two items are the most that one report compares.
const MOST_PICKS: usize = 2;

/// The sketch that Measure reads, and the picked items.
pub(crate) struct SketchMeasure {
    sketch: (DocumentId, DocumentSketchId),
    picks: Vec<SketchMeasurePick>,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Start Measure in the open sketch, with the selected geometry as its first items.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.start_sketch_measure().is_err());
    /// ```
    pub fn start_sketch_measure(&mut self) -> Result<(), WorkspaceError> {
        let sketch = open_sketch(&self.state).ok_or_else(|| {
            WorkspaceError::Invalid("Measure: expected an open 2D sketch; open one first".into())
        })?;
        let selected = self.selected_sketch_entities().into_iter();
        let geometry = self.edited_geometry();
        let picks = geometry.map_or_else(Vec::new, |geometry| {
            let picks =
                selected.map(|id| SketchMeasurePick::of_entity(geometry, SketchEntityId(id)));
            picks.take(MOST_PICKS).collect()
        });
        self.state.session_scalars.sketch_measure = Some(SketchMeasure { sketch, picks });
        Ok(())
    }

    /// Give a click in the sketch to Measure; the lengths are in centimeters. A third item starts
    /// a new report, and a click on nothing changes nothing. False when Measure does not run.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.pick_for_sketch_measure([0.0, 0.0], 0.1));
    /// ```
    pub fn pick_for_sketch_measure(&mut self, point: [f64; 2], radius: f64) -> bool {
        if !self.sketch_measure_runs() {
            return false;
        }
        let geometry = self.edited_geometry();
        let pick = geometry.and_then(|sketch| SketchMeasurePick::at(sketch, point, radius));
        let Some(pick) = pick else {
            // A click on the empty canvas forgets the picked items, as in each selection.
            self.clear_sketch_measure();
            return true;
        };
        if let Some(measure) = self.state.session_scalars.sketch_measure.as_mut() {
            measure.add(pick);
            self.show_measured_items();
        }
        true
    }

    /// True while Measure runs in the open sketch. A tool or another sketch ends it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).sketch_measure_runs());
    /// ```
    pub fn sketch_measure_runs(&self) -> bool {
        let measure = self.state.session_scalars.sketch_measure.as_ref();
        self.state.repl.active_tool().is_none()
            && measure.is_some_and(|measure| Some(measure.sketch) == open_sketch(&self.state))
    }

    /// The lines of the report in the units of the document; empty without an item.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_measure_report().unwrap().is_empty());
    /// ```
    pub fn sketch_measure_report(&mut self) -> Result<Vec<String>, WorkspaceError> {
        let running = self.sketch_measure_runs();
        let measure = self.state.session_scalars.sketch_measure.as_ref();
        let Some(measure) = measure.filter(|_| running) else {
            return Ok(Vec::new());
        };
        let ((document, sketch), picks) = (measure.sketch, measure.picks.clone());
        let evaluated = self.evaluate_part(document)?;
        let part = self.state.require_part(document)?.document();
        let plane = evaluated.sketch_plane(part, sketch);
        let plane = plane.map_err(WorkspaceError::Invalid)?;
        let placed = part.sketches().get(sketch);
        let placed = placed.map_err(|cause| WorkspaceError::Invalid(cause.to_string()))?;
        let output = (plane, part.parameters().units());
        SketchMeasurePick::report(&picks, placed.geometry(), output)
            .map_err(WorkspaceError::Invalid)
    }

    /// Forget the picked items; Measure still runs.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// Workspace::new(MemoryDocumentFiles::default()).clear_sketch_measure();
    /// ```
    pub fn clear_sketch_measure(&mut self) {
        if let Some(measure) = self.state.session_scalars.sketch_measure.as_mut() {
            measure.picks.clear();
            self.clear_selection();
        }
    }

    /// End Measure; false when it does not run.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).end_sketch_measure());
    /// ```
    pub fn end_sketch_measure(&mut self) -> bool {
        let ran = self.sketch_measure_runs();
        self.state.session_scalars.sketch_measure = None;
        if ran {
            self.clear_selection();
        }
        ran
    }

    /// The view shows a selected entity, thus the picked items are the selection.
    fn show_measured_items(&mut self) {
        let measure = self.state.session_scalars.sketch_measure.as_ref();
        let picks = measure.map_or_else(Vec::new, |measure| measure.picks.clone());
        self.clear_selection();
        for pick in picks {
            self.select_sketch_entity(pick.entity().0, true);
        }
    }
}

impl SketchMeasure {
    fn add(&mut self, pick: SketchMeasurePick) {
        if self.picks.contains(&pick) {
            return;
        }
        if self.picks.len() == MOST_PICKS {
            self.picks.clear();
        }
        self.picks.push(pick);
    }
}

fn open_sketch(state: &WorkspaceState) -> Option<(DocumentId, DocumentSketchId)> {
    let document = state.active_document_id()?;
    Some((document, edited_sketch(state, document).ok()?))
}
