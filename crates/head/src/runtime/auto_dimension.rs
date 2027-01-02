// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Automatic Dimensions and Constraints with the live sketch (#4430): the number of
//! dimensions that the sketch needs, and Remove, which deletes the dimensions that Apply made.

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_workspace::DocumentFiles;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const AUTO_DIMENSION: &str = "Sketch.AutoDimension";
// tol:numerical — the rank tolerance of sketch.constraintStatus, thus both give the same number.
const RANK_TOLERANCE_CM: f64 = 1.0e-9;

/// The dimensions that Apply made in each sketch. An identity is not used again, thus the numbers
/// of deleted dimensions do no harm, and Undo can bring a dimension back.
pub(super) type MadeDimensions = BTreeMap<(DocumentId, DocumentSketchId), BTreeSet<u64>>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the number of dimensions that the sketch needs above the buttons.
    pub(super) fn refine_auto_dimension_panel(&self, spec: &mut PropertyPanelSpec) {
        if spec.command_id != AUTO_DIMENSION {
            return;
        }
        let needed = self.dimensions_required();
        if let Some((section, needed)) = spec.sections.first_mut().zip(needed) {
            section.controls.insert(0, required_note(needed));
        }
    }

    fn dimensions_required(&self) -> Option<i64> {
        let sketch = self.active_sketch()?;
        let part = self.workspace.active_document()?.as_part()?.document();
        let status = part.analyze_sketch_constraints(sketch, RANK_TOLERANCE_CM);
        status.ok().map(|status| status.dof)
    }

    /// The document changed, for example with Undo: the open panel shows the new number.
    pub(super) fn refresh_auto_dimension_panel(&mut self) {
        if self.active_sketch_tool().as_deref() != Some(AUTO_DIMENSION) {
            return;
        }
        if let Some(spec) = self.active_tool_panel_spec() {
            self.shell.update_property_panel(spec);
        }
    }

    /// The dimensions of the open sketch before Apply; `None` for a different tool.
    pub(super) fn dimensions_before_apply(&self, command: &str) -> Option<BTreeSet<u64>> {
        (command == AUTO_DIMENSION).then(|| self.open_sketch_dimensions())
    }

    /// Keep the dimensions that are not in `before`, for Remove.
    pub(super) fn note_made_dimensions(&mut self, before: Option<BTreeSet<u64>>) {
        let key = self
            .workspace
            .active_document_id()
            .zip(self.active_sketch());
        let Some((before, key)) = before.zip(key) else {
            return;
        };
        let now = self.open_sketch_dimensions();
        let made = now.difference(&before).copied();
        let known = &mut self.frame.sketch_input.made_dimensions;
        known.entry(key).or_default().extend(made);
    }

    fn open_sketch_dimensions(&self) -> BTreeSet<u64> {
        let find = || {
            let sketch = self.active_sketch()?;
            let part = self.workspace.active_document()?.as_part()?.document();
            let placed = part.sketches().get(sketch).ok()?;
            let rows = placed.geometry().dimension_parameters().into_iter();
            Some(rows.map(|(dimension, _)| dimension).collect())
        };
        find().unwrap_or_default()
    }

    /// The dimensions that Apply made and that the open sketch still has.
    fn made_dimensions_left(&self) -> Vec<u64> {
        let key = self
            .workspace
            .active_document_id()
            .zip(self.active_sketch());
        let known = key.and_then(|key| self.frame.sketch_input.made_dimensions.get(&key));
        let now = self.open_sketch_dimensions();
        known.map_or_else(Vec::new, |known| {
            known.intersection(&now).copied().collect()
        })
    }

    /// Delete the dimensions that Apply made, as one step of Undo. The constraints stay.
    pub(super) fn remove_made_dimensions(&mut self) -> bool {
        let made = self.made_dimensions_left();
        if made.is_empty() {
            self.status_message = "Remove: this sketch has no automatic dimension".into();
            return true;
        }
        let removed = self.remove_sketch_relations(&made);
        self.show_sketch_tool_panel();
        if let Err(cause) = removed {
            self.status_message = cause;
        }
        true
    }
}

fn required_note(needed: i64) -> PanelControlSpec {
    let unit = if needed == 1 {
        "Dimension"
    } else {
        "Dimensions"
    };
    PanelControlSpec::Note {
        id: "dimensions_required".into(),
        text: format!("{needed} {unit} Required"),
    }
}
