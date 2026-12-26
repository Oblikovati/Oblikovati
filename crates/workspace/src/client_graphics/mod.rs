// SPDX-License-Identifier: GPL-2.0-only
//! Client graphics: the overlay geometry that an add-in puts in the 3D view of a document (#4389).
//!
//! A group belongs to the document that was active when the client sent it. The window reads the
//! graphics as plain triangles, lines, points, and labels, and it asks here for a pick.

mod check;
mod colors;
mod legends;
mod owners;
mod pick;
mod shapes;
mod store;
mod updates;

pub use colors::GraphicsColors;
pub use owners::GraphicsOwners;
pub use pick::GraphicsPick;
pub use shapes::{DrawnGraphic, DrawnGraphics, DrawnShape, GraphicsCorner};
pub(crate) use store::{ClientGraphicsStore, GraphicsGroup};

use crate::{
    workspace::{Workspace, WorkspaceError},
    workspace_state::WorkspaceState,
};
use oblikovati_api::wire::ViewportLegendSpec;
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// A number that changes with each change of the client graphics, their colors, and legends.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.client_graphics_revision(), 0);
    /// ```
    pub fn client_graphics_revision(&self) -> u64 {
        self.state.client_graphics.revision()
    }

    /// Remove the graphics that clients left, in all open documents. The delete methods of the
    /// contract reach only the active document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{GraphicsOwners, MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.forget_client_graphics(&GraphicsOwners::<u64>::default());
    /// assert_eq!(ws.client_graphics_revision(), 0);
    /// ```
    pub fn forget_client_graphics<K: PartialEq>(&mut self, left: &GraphicsOwners<K>) {
        self.state.client_graphics.forget_left(left);
    }

    /// The visible client graphics of the active document, in model coordinates. `colors` gives
    /// the colors that depend on the theme of the window.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::{OverlayColorRole, ThemeToken};
    /// use oblikovati_workspace::{GraphicsColors, MemoryDocumentFiles, Workspace};
    /// struct NoColors;
    /// impl GraphicsColors for NoColors {
    ///     fn token(&self, _: &ThemeToken) -> Option<[f32; 4]> { None }
    ///     fn role(&self, _: &OverlayColorRole) -> Option<[f32; 4]> { None }
    ///     fn colormap(&self, _: &str, _: f32) -> Option<[f32; 4]> { None }
    /// }
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.drawn_client_graphics(&NoColors).unwrap().graphics.is_empty());
    /// ```
    pub fn drawn_client_graphics(
        &mut self,
        colors: &dyn GraphicsColors,
    ) -> Result<DrawnGraphics, WorkspaceError> {
        let Some(id) = self.active_document_id() else {
            return Ok(DrawnGraphics::default());
        };
        self.state.drawn_client_graphics(id, colors)
    }

    /// The selectable client graphic of the active document that the view line hits. `line`,
    /// `spans`, and `aperture` are as in [`Self::pick_active_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let picked = ws.pick_client_graphics(line, &[([0.0, 100.0], false)], [0.1, 0.0]);
    /// assert!(picked.unwrap().is_none());
    /// ```
    pub fn pick_client_graphics(
        &mut self,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<GraphicsPick>, WorkspaceError> {
        let drawn = self.drawn_client_graphics(&colors::Uncolored)?;
        Ok(pick::nearest(&drawn.graphics, line, spans, aperture))
    }

    /// The legends of the active document that the view shows, each with the colors of its bar
    /// from the least to the greatest value. `colors` is as in [`Self::drawn_client_graphics`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_workspace::{GraphicsColors, MemoryDocumentFiles, Workspace};
    /// fn count(ws: &Workspace<MemoryDocumentFiles>, theme: &dyn GraphicsColors) -> usize {
    ///     ws.shown_viewport_legends(theme).len()
    /// }
    /// ```
    pub fn shown_viewport_legends(
        &self,
        colors: &dyn GraphicsColors,
    ) -> Vec<(ViewportLegendSpec, Vec<[f32; 4]>)> {
        let store = &self.state.client_graphics;
        let id = self.active_document_id();
        id.map(|id| store.shown_legends(id, colors))
            .unwrap_or_default()
    }
}

impl WorkspaceState {
    pub(crate) fn drawn_client_graphics(
        &mut self,
        id: DocumentId,
        colors: &dyn GraphicsColors,
    ) -> Result<DrawnGraphics, WorkspaceError> {
        let wanted = self.client_graphics.host_shape_keys(id);
        let (host, missing) = self.host_shapes(id, &wanted)?;
        let graphics = self.client_graphics.drawn(id, colors, &host);
        Ok(DrawnGraphics { graphics, missing })
    }
}
