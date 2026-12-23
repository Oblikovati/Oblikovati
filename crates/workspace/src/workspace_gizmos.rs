// SPDX-License-Identifier: GPL-2.0-only
//! What the add-ins put on the model for the window: the triad, the handles, the pointer on them,
//! and the rows of the context menus (#4423).

use crate::{Workspace, client_graphics::GraphicsColors};
use oblikovati_api::wire::{ContextMenuItemSpec, DragContext};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// The context menu rows of the add-ins, each with the kind of its browser node.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.context_menu_rows().is_empty());
    /// ```
    pub fn context_menu_rows(&self) -> Vec<(String, ContextMenuItemSpec)> {
        let menus = self.state.shell.stores.context_menus.iter();
        let rows = menus.flat_map(|((_, kind), items)| {
            let items = items.iter().cloned();
            items.map(move |item| (kind.clone(), item))
        });
        rows.collect()
    }

    /// The lines of the visible gizmos in model coordinates, each with a color and a name at its
    /// first point. `pixel` gives the size of a pixel at a point, thus a gizmo keeps its size.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_workspace::{GraphicsColors, MemoryDocumentFiles, Workspace};
    /// fn count(ws: &Workspace<MemoryDocumentFiles>, theme: &dyn GraphicsColors) -> usize {
    ///     ws.gizmo_strokes(&|_| 0.01, theme).len()
    /// }
    /// ```
    pub fn gizmo_strokes(
        &self,
        pixel: &dyn Fn([f64; 3]) -> f64,
        colors: &dyn GraphicsColors,
    ) -> Vec<(Vec<[f64; 3]>, [f32; 4], String)> {
        self.state
            .wire_extensions
            .scene_gizmos
            .strokes(pixel, colors)
    }

    /// Follow the pointer line without a button; true when a gizmo is under it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::DragContext;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.hover_gizmo(&DragContext::default(), &|_| 0.01));
    /// ```
    pub fn hover_gizmo(&mut self, pointer: &DragContext, pixel: &dyn Fn([f64; 3]) -> f64) -> bool {
        let gizmos = &mut self.state.wire_extensions.scene_gizmos;
        let (over, events) = gizmos.hover(pointer, pixel);
        self.tell_gizmo_events(&events);
        over
    }

    /// Take the gizmo under the pointer line; false when there is none. The gizmo snaps to the
    /// visible work points of the active part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::DragContext;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.press_gizmo(&DragContext::default(), &|_| 0.01));
    /// ```
    pub fn press_gizmo(&mut self, pointer: &DragContext, pixel: &dyn Fn([f64; 3]) -> f64) -> bool {
        // Most clicks do not hit a gizmo, thus they must not read the work points.
        if !self.hover_gizmo(pointer, pixel) {
            return false;
        }
        let points = self.snap_points();
        let gizmos = &mut self.state.wire_extensions.scene_gizmos;
        let events = gizmos.press(pointer, pixel, points);
        self.tell_gizmo_events(events.as_deref().unwrap_or_default());
        events.is_some()
    }

    /// Move the taken gizmo to the pointer line; `last` lets it go. False when none is taken.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::DragContext;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.drag_gizmo(&DragContext::default(), true));
    /// ```
    pub fn drag_gizmo(&mut self, pointer: &DragContext, last: bool) -> bool {
        let events = self.state.wire_extensions.scene_gizmos.drag(pointer, last);
        self.tell_gizmo_events(&events);
        !events.is_empty()
    }

    fn snap_points(&mut self) -> Vec<[f64; 3]> {
        if !self.object_visibility().work_points {
            return Vec::new();
        }
        // A part that cannot be evaluated shows no work point, thus there is nothing to snap to.
        let datums = self.shown_datums().unwrap_or_default().into_iter();
        let points = datums.filter_map(|(_, shape)| <[_; 1]>::try_from(shape).ok());
        points.map(|[point]| point).collect()
    }

    fn tell_gizmo_events(&mut self, events: &[serde_json::Value]) {
        for event in events {
            self.publish_addin_event(event);
        }
    }
}
