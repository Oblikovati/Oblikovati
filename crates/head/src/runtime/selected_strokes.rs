// SPDX-License-Identifier: GPL-2.0-only
//! The selected construction curves, spline handles, and control polygons of a 3D sketch. A full outline would cover
//! their dashes, thus their own strokes get the color of the selection (#4430).

use super::DesktopRuntime;
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{SketchRenderItem, SketchRenderPrimitive};
use oblikovati_foundation::SketchLocalEntityId;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

/// The start of the name of a selected spline handle; its number follows.
pub(super) const SPLINE_HANDLE_KEY: &str = "occurrence:spline_handle:";

/// The start of the name of a selected helix axis; the number of its helix follows.
pub(super) const HELIX_AXIS_KEY: &str = "occurrence:helix_axis:";

/// The start of the name of a selected control polygon; the number of its spline follows.
pub(super) const SPLINE_POLYGON_KEY: &str = "occurrence:spline_polygon:";

/// The width of the outline of a selected item.
pub(super) const SELECTED_WIDTH: f32 = 3.0;

/// The strokes in the color of the selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SelectedStrokes {
    /// The sketch and the entity of each stroke.
    curves: BTreeSet<(u64, u64)>,
    /// The sketch and the helix of each axis. An axis has the entity key of its helix.
    axes: BTreeSet<(u64, u64)>,
    color: Rgba,
    width: f32,
}

impl SelectedStrokes {
    /// The line type of each stroke stays.
    pub(super) fn paint(&self, items: &mut [SketchRenderItem]) {
        for item in items {
            if self.holds(item)
                && let SketchRenderPrimitive::Paths3D { color, width, .. } = &mut item.primitive
            {
                *color = self.color.clone();
                *width = width.max(f64::from(self.width));
            }
        }
    }

    fn holds(&self, item: &SketchRenderItem) -> bool {
        let is_axis = || matches!(&item.primitive, SketchRenderPrimitive::Paths3D { paths, .. } if is_segment(paths));
        item.entity_key
            .is_some_and(|key| self.curves.contains(&key) || self.axes.contains(&key) && is_axis())
    }
}

/// An axis is one segment. Its helix has many more points.
fn is_segment(paths: &[Vec<[f64; 3]>]) -> bool {
    matches!(paths, [path] if path.len() == 2)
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

    /// The stroke of a selected control polygon in the open 3D sketch.
    fn polygon_stroke(&self, item: &str) -> Option<(u64, u64)> {
        let id = item.strip_prefix(SPLINE_POLYGON_KEY)?.parse().ok()?;
        let part = self.workspace.active_document()?.as_part()?;
        let sketches = part.document().sketches().spatial_sketches();
        let sketch = sketches.iter().find(|sketch| sketch.editing())?;
        Some(sketch.control_polygon_stroke(id))
    }

    /// The sketch and the helix of a selected helix axis in the open 3D sketch.
    fn helix_axis_stroke(&self, item: &str) -> Option<(u64, u64)> {
        let id = item.strip_prefix(HELIX_AXIS_KEY)?.parse::<u64>().ok()?;
        let part = self.workspace.active_document()?.as_part()?;
        let sketches = part.document().sketches().spatial_sketches();
        let sketch = sketches.iter().find(|sketch| sketch.editing())?;
        let has_helix = sketch.helices().iter().any(|helix| helix.id.0 == id);
        has_helix.then_some((sketch.id().0, id))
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
        let curves = self.strokes_of_selection(|item| {
            let handle = self.handle_stroke(item);
            let help = handle.or_else(|| self.polygon_stroke(item));
            let own = help.or_else(|| self.construction_stroke(item));
            own.into_iter().chain(self.projection_strokes(item))
        });
        let axes = self.strokes_of_selection(|item| self.helix_axis_stroke(item));
        let is_empty = curves.is_empty() && axes.is_empty();
        let color = self.outline_color().filter(|_| !is_empty);
        color.map_or_else(SelectedStrokes::default, |color| SelectedStrokes {
            curves,
            axes,
            color,
            width: self.workspace.view_looks().picked_width,
        })
    }

    /// The strokes that `stroke_of` finds for the items in the color of the selection.
    fn strokes_of_selection<I: IntoIterator<Item = (u64, u64)>>(
        &self,
        stroke_of: impl Fn(&str) -> I,
    ) -> BTreeSet<(u64, u64)> {
        let formatted = &self.frame.sketches.formatted;
        let items = self.items_in_selection_color().into_iter();
        let items = items.filter(|item| !formatted.contains(item));
        items.flat_map(|item| stroke_of(&item)).collect()
    }
}

#[cfg(test)]
#[path = "tests/selected_strokes_tests.rs"]
mod tests;
