// SPDX-License-Identifier: GPL-2.0-only
//! What a window shows over its model while another window is in front (#4422).

use crate::{
    DocumentFiles, Workspace, WorkspaceError,
    client_graphics::{DrawnGraphics, GraphicsColors},
    workspace_work_overlay::DatumShape,
};
use oblikovati_foundation::DocumentId;

impl<F: DocumentFiles> Workspace<F> {
    /// The work features of the window `window`, as [`Self::shown_datums`] gives them for the
    /// active document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.window_datums(7).is_err());
    /// ```
    pub fn window_datums(&mut self, window: u64) -> Result<Vec<DatumShape>, WorkspaceError> {
        let document = self.window_document(window)?;
        self.datums_of(document)
    }

    /// The client graphics of the window `window`, as [`Self::drawn_client_graphics`] gives them
    /// for the active document.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_workspace::{GraphicsColors, MemoryDocumentFiles, Workspace};
    /// # fn example(ws: &mut Workspace<MemoryDocumentFiles>, colors: &dyn GraphicsColors) {
    /// assert!(ws.window_client_graphics(7, colors).is_err());
    /// # }
    /// ```
    pub fn window_client_graphics(
        &mut self,
        window: u64,
        colors: &dyn GraphicsColors,
    ) -> Result<DrawnGraphics, WorkspaceError> {
        let document = self.window_document(window)?;
        self.state.drawn_client_graphics(document, colors)
    }

    /// Give each shown scan point of the window `window` to `draw`, as
    /// [`Self::draw_point_clouds`] does for the active part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.draw_window_point_clouds(7, &mut |_, _| ()).is_err());
    /// ```
    pub fn draw_window_point_clouds(
        &self,
        window: u64,
        draw: &mut dyn FnMut([f64; 3], [u8; 3]),
    ) -> Result<(), WorkspaceError> {
        let document = self.document(self.window_document(window)?);
        if let Some(part) = document.and_then(|document| document.as_part()) {
            part.document().draw_point_clouds(draw);
        }
        Ok(())
    }

    fn window_document(&self, window: u64) -> Result<DocumentId, WorkspaceError> {
        Ok(self.state.window_place(window)?.0)
    }
}
