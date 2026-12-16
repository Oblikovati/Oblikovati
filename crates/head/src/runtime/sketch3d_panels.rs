// SPDX-License-Identifier: GPL-2.0-only
//! Declarative 3D Sketch tool panel lifecycle, viewport pick routing, triad drag, and OK/Apply
//! commit execution on [`DesktopRuntime`] (#4303).

use super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{
    Sketch3DPanelKind, Sketch3DTriadAxis, Sketch3DTriadDrag, Sketch3DViewportAction,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative 3D Sketch tool panel in `GuiFrameEngine` and arm its prompt.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::Sketch3DPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_sketch3d_panel(Sketch3DPanelKind::HelicalCurve, ToolLaunchMode::Create);
    /// ```
    pub fn open_sketch3d_panel(&mut self, kind: Sketch3DPanelKind, mode: ToolLaunchMode) {
        let spec = kind.panel_spec(mode);
        self.shell.open_property_panel(spec);
        self.sketch3d_panels.activate(kind);
        self.status_message = kind.prompt().to_owned();
    }

    /// Route a 3D viewport entity/point pick into the active declarative 3D Sketch panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.handle_sketch3d_viewport_pick("vertex:1", [1.0, 2.0, 3.0]).is_none());
    /// ```
    pub fn handle_sketch3d_viewport_pick(
        &mut self,
        entity: &str,
        point: [f64; 3],
    ) -> Option<Sketch3DViewportAction> {
        let action = self.sketch3d_panels.handle_viewport_pick(entity, point)?;
        if let Sketch3DViewportAction::Pick {
            kind, pick_count, ..
        } = &action
        {
            self.status_message = format!("{}: picked {entity} ({pick_count})", kind.title());
        }
        Some(action)
    }

    /// Begin a 3D Triad drag gesture along `axis` starting at `origin`.
    pub fn begin_sketch3d_triad_drag(&mut self, axis: Sketch3DTriadAxis, origin: [f64; 3]) -> bool {
        if !self.sketch3d_panels.begin_triad_drag(axis, origin) {
            return false;
        }
        self.status_message = format!("3D Triad drag ({axis:?})");
        true
    }

    /// Update the active 3D Triad drag cursor position and return its constrained action.
    pub fn update_sketch3d_triad_drag(
        &mut self,
        point: [f64; 3],
    ) -> Option<Sketch3DViewportAction> {
        let action = self.sketch3d_panels.update_triad_drag(point)?;
        if let Sketch3DViewportAction::TriadDrag { kind, axis, delta } = &action {
            self.status_message = format!(
                "{}: triad {axis:?} [{:.2}, {:.2}, {:.2}]",
                kind.title(),
                delta[0],
                delta[1],
                delta[2]
            );
        }
        Some(action)
    }

    /// Finish the active 3D Triad drag and return its final constrained displacement.
    pub fn end_sketch3d_triad_drag(&mut self) -> Option<[f64; 3]> {
        self.sketch3d_panels.end_triad_drag()
    }

    /// Commit the active declarative 3D Sketch panel (`keep_open == true` for `Apply`, `false` for `OK`).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.commit_sketch3d_panel(false).is_none());
    /// ```
    pub fn commit_sketch3d_panel(&mut self, keep_open: bool) -> Option<Sketch3DViewportAction> {
        let action = self.sketch3d_panels.commit(keep_open)?;
        if !keep_open {
            self.shell.close_property_panel();
        }
        if let Sketch3DViewportAction::Commit { kind, .. } = &action {
            self.status_message = format!("Committed {}", kind.title());
        }
        Some(action)
    }

    /// Cancel the active declarative 3D Sketch panel and close the `Properties` dock.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(!rt.cancel_sketch3d_panel());
    /// ```
    pub fn cancel_sketch3d_panel(&mut self) -> bool {
        if !self.sketch3d_panels.cancel() {
            return false;
        }
        self.shell.close_property_panel();
        self.status_message = "Ready".into();
        true
    }

    /// Return the currently active declarative 3D Sketch panel, if any.
    pub fn active_sketch3d_panel(&self) -> Option<Sketch3DPanelKind> {
        self.sketch3d_panels.active_panel()
    }

    /// Return the active 3D Sketch tool status prompt, if any.
    pub fn active_sketch3d_prompt(&self) -> Option<&'static str> {
        self.sketch3d_panels.active_prompt()
    }

    /// Return the active or most recent 3D Triad drag state, if any.
    pub fn sketch3d_triad_drag(&self) -> Option<&Sketch3DTriadDrag> {
        self.sketch3d_panels.triad_drag()
    }
}
