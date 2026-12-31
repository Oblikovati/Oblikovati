// SPDX-License-Identifier: GPL-2.0-only
//! The geometry that stays blue after a click on a relation mark (#4430).
//!
//! The click selects only the relation, thus Delete removes only the relation. The geometry that
//! was selected before keeps its color, thus the user does not lose the place of the work.

use super::{DesktopRuntime, edited_sketch::EditedSketch};
use oblikovati_workspace::DocumentFiles;

/// The highlighted geometry, and the selection for which it is valid.
#[derive(Debug)]
pub(super) struct GeometryBesideMark {
    sketch: EditedSketch,
    relations: Vec<u64>,
    entities: Vec<u64>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The geometry that is blue now: the selected one, or else the one that an earlier click on a
    /// mark kept.
    pub(super) fn geometry_to_keep(&self) -> Vec<u64> {
        let selected = self.workspace.selected_sketch_entities();
        if selected.is_empty() {
            return self.geometry_beside_mark();
        }
        selected
    }

    /// Keep the color of `entities` while the relations that are selected now stay selected.
    pub(super) fn keep_beside_mark(&mut self, entities: Vec<u64>) {
        let sketch = self.frame.edited_sketch.filter(|_| !entities.is_empty());
        self.frame.marks.beside = sketch.map(|sketch| GeometryBesideMark {
            sketch,
            relations: self.workspace.selected_sketch_constraints(),
            entities,
        });
    }

    /// The kept geometry. Each other selection, a tool, or a different sketch ends it.
    pub(super) fn geometry_beside_mark(&self) -> Vec<u64> {
        let beside = self.frame.marks.beside.as_ref();
        let is_valid = |beside: &&GeometryBesideMark| {
            Some(beside.sketch) == self.frame.edited_sketch
                && beside.relations == self.workspace.selected_sketch_constraints()
                && self.workspace.selected_sketch_entities().is_empty()
                && self.workspace.repl().active_tool().is_none()
        };
        let valid = beside.filter(is_valid);
        valid.map_or_else(Vec::new, |beside| beside.entities.clone())
    }

    /// The same relation can be selected again later, but then the old geometry must not come back.
    pub(super) fn drop_old_geometry_beside_mark(&mut self) {
        if self.frame.marks.beside.is_some() && self.geometry_beside_mark().is_empty() {
            self.frame.marks.beside = None;
        }
    }

    /// False when no geometry was kept.
    pub(super) fn clear_geometry_beside_mark(&mut self) -> bool {
        self.frame.marks.beside.take().is_some()
    }
}
