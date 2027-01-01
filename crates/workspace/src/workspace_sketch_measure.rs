// SPDX-License-Identifier: GPL-2.0-only

//! The Measure command in an open sketch (#4430). It only reads, thus it makes no undo step.

use crate::{
    types::WorkspaceError, workspace::Workspace, workspace_sketch_commit::edited_sketch,
    workspace_state::WorkspaceState,
};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchEntityId, SketchMeasureItem};
use oblikovati_storage::DocumentFiles;

/// Two items are the most that one report compares.
const MOST_PICKS: usize = 2;

/// The sketch that Measure reads, and the picked items.
pub(crate) struct SketchMeasure {
    sketch: (DocumentId, DocumentSketchId),
    picks: Vec<SketchMeasureItem>,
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
        let geometry = measured_sketches(&self.state, sketch.0)?.measure_geometry(sketch.1);
        let geometry = geometry.map_err(refused)?;
        let picks = selected.map(|id| geometry.item_of_entity(SketchEntityId(id)));
        let picks = picks.take(MOST_PICKS).collect();
        self.state.session_scalars.sketch.measure = Some(SketchMeasure { sketch, picks });
        Ok(())
    }

    /// Give a click in the sketch to Measure; the lengths are in centimeters. A third item starts
    /// a new report, and a click on nothing changes nothing. False when Measure does not run.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.pick_for_sketch_measure([0.0, 0.0], 0.1).unwrap());
    /// ```
    pub fn pick_for_sketch_measure(
        &mut self,
        point: [f64; 2],
        radius: f64,
    ) -> Result<bool, WorkspaceError> {
        if !self.sketch_measure_runs() {
            return Ok(false);
        }
        let Some(pick) = measured_item(&self.state, point, radius)? else {
            // A click on the empty canvas forgets the picked items, as in each selection.
            self.clear_sketch_measure();
            return Ok(true);
        };
        if let Some(measure) = self.state.session_scalars.sketch.measure.as_mut() {
            measure.add(pick);
            self.show_measured_items();
        }
        Ok(true)
    }

    /// True while Measure runs in the open sketch. A tool or another sketch ends it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).sketch_measure_runs());
    /// ```
    pub fn sketch_measure_runs(&self) -> bool {
        let measure = self.state.session_scalars.sketch.measure.as_ref();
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
        let measure = self.state.session_scalars.sketch.measure.as_ref();
        let Some(measure) = measure.filter(|_| running) else {
            return Ok(Vec::new());
        };
        let (sketch, picks) = (measure.sketch, measure.picks.clone());
        self.measured_rows(sketch, &picks)
    }

    /// The length of the curve at `point` as Measure reports it, with its unit. The lengths of the
    /// input are in centimeters. `None` when the open sketch has no curve with a length there.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.measured_length([0.0, 0.0], 0.1).unwrap(), None);
    /// ```
    pub fn measured_length(
        &mut self,
        point: [f64; 2],
        radius: f64,
    ) -> Result<Option<String>, WorkspaceError> {
        let item = measured_item(&self.state, point, radius)?;
        let Some((item, sketch)) = item.zip(open_sketch(&self.state)) else {
            return Ok(None);
        };
        let rows = self.measured_rows(sketch, &[item])?;
        let mut lengths = rows.iter().filter_map(|row| row.strip_prefix("Length "));
        Ok(lengths.next().map(str::to_owned))
    }

    pub(crate) fn measured_rows(
        &mut self,
        (document, sketch): (DocumentId, DocumentSketchId),
        picks: &[SketchMeasureItem],
    ) -> Result<Vec<String>, WorkspaceError> {
        let evaluated = self.evaluate_part(document)?;
        let part = self.state.require_part(document)?.document();
        let plane = evaluated.sketch_plane(part, sketch);
        let plane = plane.map_err(WorkspaceError::Invalid)?;
        let geometry = part.sketches().measure_geometry(sketch);
        let output = (plane, part.parameters().units());
        let report = geometry.map_err(refused)?.report(picks, output);
        report.map_err(WorkspaceError::Invalid)
    }

    /// Forget the picked items; Measure still runs.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// Workspace::new(MemoryDocumentFiles::default()).clear_sketch_measure();
    /// ```
    pub fn clear_sketch_measure(&mut self) {
        if let Some(measure) = self.state.session_scalars.sketch.measure.as_mut() {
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
        self.state.session_scalars.sketch.measure = None;
        if ran {
            self.clear_selection();
        }
        ran
    }

    /// The view shows a selected entity, thus the picked items are the selection. A curve of a
    /// block shows as its placed block.
    fn show_measured_items(&mut self) {
        let measure = self.state.session_scalars.sketch.measure.as_ref();
        let picks = measure.map_or_else(Vec::new, |measure| measure.picks.clone());
        self.clear_selection();
        let mut shown = Vec::with_capacity(picks.len());
        for pick in picks {
            // Two items can be on one entity, and a second selection takes the first one away.
            let entity = pick.block_instance().unwrap_or(pick.entity());
            if shown.contains(&entity) {
                continue;
            }
            shown.push(entity);
            match pick.block_instance() {
                Some(instance) => self.select_placed_block(instance.0),
                None => drop(self.select_sketch_entity(entity.0, true)),
            }
        }
    }
}

impl SketchMeasure {
    fn add(&mut self, pick: SketchMeasureItem) {
        if self.picks.contains(&pick) {
            return;
        }
        if self.picks.len() == MOST_PICKS {
            self.picks.clear();
        }
        self.picks.push(pick);
    }
}

/// The item of the open sketch, or of one of its placed blocks, at `point`.
pub(crate) fn measured_item(
    state: &WorkspaceState,
    point: [f64; 2],
    radius: f64,
) -> Result<Option<SketchMeasureItem>, WorkspaceError> {
    let Some((document, sketch)) = open_sketch(state) else {
        return Ok(None);
    };
    let sketches = measured_sketches(state, document)?;
    let item = sketches.measured_item_at(sketch, point, radius);
    item.map_err(refused)
}

fn measured_sketches(
    state: &WorkspaceState,
    document: DocumentId,
) -> Result<&DocumentSketches, WorkspaceError> {
    state.sketches_of(document).ok_or_else(|| {
        WorkspaceError::Invalid(format!(
            "Measure: document {document:?}: expected a document with sketches"
        ))
    })
}

fn refused(cause: impl ToString) -> WorkspaceError {
    WorkspaceError::Invalid(format!("Measure: {}", cause.to_string()))
}

fn open_sketch(state: &WorkspaceState) -> Option<(DocumentId, DocumentSketchId)> {
    let document = state.active_document_id()?;
    Some((document, edited_sketch(state, document).ok()?))
}
