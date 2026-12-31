// SPDX-License-Identifier: GPL-2.0-only
//! The selected construction curves and spline handles of a 3D sketch. A full outline would cover
//! their dashes, thus their own strokes get the color of the selection (#4430).

use super::DesktopRuntime;
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{SketchRenderItem, SketchRenderPrimitive};
use oblikovati_foundation::SketchLocalEntityId;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

/// The start of the name of a selected spline handle; its number follows.
pub(super) const SPLINE_HANDLE_KEY: &str = "occurrence:spline_handle:";

/// The width of the outline of a selected item.
pub(super) const SELECTED_WIDTH: f32 = 3.0;

/// The strokes in the color of the selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SelectedStrokes {
    /// The sketch and the entity of each stroke.
    curves: BTreeSet<(u64, u64)>,
    color: Rgba,
}

impl SelectedStrokes {
    /// The line type of each stroke stays.
    pub(super) fn paint(&self, items: &mut [SketchRenderItem]) {
        for item in items {
            let is_selected = item
                .entity_key
                .is_some_and(|key| self.curves.contains(&key));
            if is_selected
                && let SketchRenderPrimitive::Paths3D { color, width, .. } = &mut item.primitive
            {
                *color = self.color.clone();
                *width = width.max(f64::from(SELECTED_WIDTH));
            }
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The sketch and the number of a construction curve in the open 3D sketch.
    pub(super) fn construction_stroke(&self, item: &str) -> Option<(u64, u64)> {
        let id = item.strip_prefix("entity:")?.parse().ok()?;
        let part = self.workspace.active_document()?.as_part()?;
        let sketches = part.document().sketches().spatial_sketches();
        let sketch = sketches.iter().find(|sketch| sketch.editing())?;
        let is_construction = sketch.is_entity_construction(SketchLocalEntityId(id));
        (is_construction == Some(true)).then_some((sketch.id().0, id))
    }

    /// The sketch and the number of a spline handle in the open 3D sketch.
    fn handle_stroke(&self, item: &str) -> Option<(u64, u64)> {
        let id = item.strip_prefix(SPLINE_HANDLE_KEY)?.parse::<u64>().ok()?;
        let part = self.workspace.active_document()?.as_part()?;
        let sketches = part.document().sketches().spatial_sketches();
        let sketch = sketches.iter().find(|sketch| sketch.editing())?;
        let mut handles = sketch.spline_handles().iter();
        let handle = handles.find(|handle| handle.id.0 == id)?;
        Some((sketch.id().0, handle.id.0))
    }

    /// The curves that the user made construction show their new look until the selection changes.
    pub(super) fn show_new_format_of_selection(&mut self) {
        self.frame.sketches.formatted = self.selected_model_items().to_vec();
    }

    /// True when the window must draw other strokes in the color of the selection.
    pub(super) fn refresh_selected_strokes(&mut self) -> bool {
        if self.frame.sketches.formatted != self.selected_model_items() {
            self.frame.sketches.formatted.clear();
        }
        let selected = self.selected_strokes();
        let changed = self.frame.sketches.selected != selected;
        self.frame.sketches.selected = selected;
        changed
    }

    fn selected_strokes(&self) -> SelectedStrokes {
        let formatted = &self.frame.sketches.formatted;
        let items = self.items_in_selection_color().into_iter();
        let items = items.filter(|item| !formatted.contains(item));
        let curves: BTreeSet<_> = items
            .flat_map(|item| {
                let handle = self.handle_stroke(&item);
                let own = handle.or_else(|| self.construction_stroke(&item));
                own.into_iter().chain(self.projection_strokes(&item))
            })
            .collect();
        match self.outline_color().filter(|_| !curves.is_empty()) {
            Some(color) => SelectedStrokes { curves, color },
            None => SelectedStrokes::default(),
        }
    }
}

#[cfg(test)]
#[path = "tests/selected_strokes_tests.rs"]
mod tests;
