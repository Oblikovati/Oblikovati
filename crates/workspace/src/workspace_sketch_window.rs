// SPDX-License-Identifier: GPL-2.0-only
//! Select all entities of the open sketch, or those in a window that the user drags (#4429).

use crate::{
    DocumentFiles, Workspace,
    workspace_sketch_queries::expand_entity_ids,
    workspace_sketch_selection::{entity_prefix, sketch_item},
};
use oblikovati_api::types::{SKETCH_ENTITY_POINT, SKETCH_ENVIRONMENT};
use oblikovati_command_core::{
    BindableOperation, BindingError, BindingScope, KeyboardRouter, ShortcutChord, TriggerMode,
};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchKernelService};
use std::collections::BTreeSet;

const SELECT_ALL: &str = "Sketch.SelectAll";
const SELECT_ALL_CHORD: &str = "Ctrl+A";

/// The key works only in an open sketch.
pub(crate) fn register_select_all_key(router: &mut KeyboardRouter) -> Result<(), BindingError> {
    router.register_operation(BindableOperation {
        operation_id: SELECT_ALL.into(),
        command_id: SELECT_ALL.into(),
        display_name: "Select All".into(),
        scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
        trigger: TriggerMode::PressOnce,
        default_chord: ShortcutChord::parse(SELECT_ALL_CHORD).ok(),
    })
}

/// A window on the sketch plane, in sketch centimeters.
struct SketchWindow {
    corners: [[f64; 2]; 4],
    crossing: bool,
    deflection: f64,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Select each curve, each text, and each free point of the open sketch. The end points and
    /// the centers belong to their curves. The answer is the number of selected entities.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.select_all_sketch_entities(), 0, "no sketch is open");
    /// ```
    pub fn select_all_sketch_entities(&mut self) -> usize {
        let all = self.edited_geometry().map(selectable_entities);
        self.select_sketch_entities(&all.unwrap_or_default(), false)
    }

    /// Select the entities of the open sketch in a window. The view can turn, thus the window has
    /// four free `corners`, in order, in sketch centimeters. `crossing` takes also the entities
    /// that cross the border, and `extend` keeps the selected ones. `deflection` is the largest
    /// distance between a curve and its drawn chords. The answer is the number of selected
    /// entities.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let corners = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    /// assert_eq!(ws.select_sketch_window(corners, false, 0.01, false), 0, "no sketch is open");
    /// ```
    pub fn select_sketch_window(
        &mut self,
        corners: [[f64; 2]; 4],
        crossing: bool,
        deflection: f64,
        extend: bool,
    ) -> usize {
        let window = SketchWindow {
            corners,
            crossing,
            deflection,
        };
        let found = self.edited_geometry().map(|sketch| {
            let mut entities = selectable_entities(sketch);
            entities.retain(|entity| window.takes(sketch, *entity));
            entities
        });
        self.select_sketch_entities(&found.unwrap_or_default(), extend)
    }

    fn select_sketch_entities(&mut self, entities: &[SketchEntityId], extend: bool) -> usize {
        let Some((document, sketch)) = self.open_sketch() else {
            return 0;
        };
        let prefix = entity_prefix(sketch);
        let keys = entities
            .iter()
            .map(|entity| format!("{prefix}{}", entity.0));
        self.choose_sketch_items(document, keys, extend);
        self.selected_sketch_entities().len()
    }

    /// Add-ins hear about the new selection only one time.
    fn choose_sketch_items(
        &mut self,
        document: DocumentId,
        keys: impl Iterator<Item = String>,
        extend: bool,
    ) {
        if !extend {
            self.state.selection.clear();
        }
        for key in keys {
            self.state.selection.add(sketch_item(document, key));
        }
        self.state.tell_selection_change();
    }
}

fn selectable_entities(sketch: &Sketch2D) -> Vec<SketchEntityId> {
    let is_point = |id: &SketchEntityId| {
        let kind = sketch.entity_kind(*id);
        kind.is_ok_and(|kind| kind == SKETCH_ENTITY_POINT)
    };
    let all = sketch.entity_ids().iter().copied();
    let (points, mut chosen): (Vec<_>, Vec<_>) = all.partition(is_point);
    let curves: Vec<u64> = chosen.iter().map(|id| id.0).collect();
    let owned: BTreeSet<_> = expand_entity_ids(sketch, &curves).into_iter().collect();
    chosen.extend(points.into_iter().filter(|id| !owned.contains(id)));
    chosen
}

impl SketchWindow {
    fn takes(&self, sketch: &Sketch2D, entity: SketchEntityId) -> bool {
        // An entity that cannot be drawn is not in any window.
        let paths = SketchKernelService::sample_entity(sketch, entity, self.deflection);
        let paths = paths.unwrap_or_default();
        let mut points = paths.iter().flatten().peekable();
        if points.peek().is_none() {
            return false;
        }
        if points.all(|at| self.contains(*at)) {
            return true;
        }
        self.crossing && paths.iter().any(|path| self.touches(path))
    }

    /// Each edge of the window has the point on the side of the window.
    fn contains(&self, at: [f64; 2]) -> bool {
        let sides = self.edges().map(|[from, to]| side(from, to, at));
        sides.iter().all(|it| *it >= 0.) || sides.iter().all(|it| *it <= 0.)
    }

    fn touches(&self, path: &[[f64; 2]]) -> bool {
        let is_inside = path.iter().any(|at| self.contains(*at));
        let crosses = |ends: &[[f64; 2]]| {
            let mut edges = self.edges().into_iter();
            edges.any(|edge| segments_cross(edge, [ends[0], ends[1]]))
        };
        is_inside || path.windows(2).any(crosses)
    }

    fn edges(&self) -> [[[f64; 2]; 2]; 4] {
        std::array::from_fn(|at| [self.corners[at], self.corners[(at + 1) % 4]])
    }
}

/// Positive when `at` is left of the line, negative when it is right of it.
fn side(from: [f64; 2], to: [f64; 2], at: [f64; 2]) -> f64 {
    (to[0] - from[0]) * (at[1] - from[1]) - (to[1] - from[1]) * (at[0] - from[0])
}

fn segments_cross([a, b]: [[f64; 2]; 2], [c, d]: [[f64; 2]; 2]) -> bool {
    let is_split = |from, to, one, other| side(from, to, one) * side(from, to, other) <= 0.;
    is_split(a, b, c, d) && is_split(c, d, a, b)
}

#[cfg(test)]
#[path = "workspace_sketch_window_tests.rs"]
mod tests;
