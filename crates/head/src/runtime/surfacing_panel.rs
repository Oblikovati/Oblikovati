// SPDX-License-Identifier: GPL-2.0-only
//! Declarative surfacing and visual-diagnostic panel lifecycle on [`DesktopRuntime`] (#4304).

use super::DesktopRuntime;
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_gui::SurfacingPanelKind;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative Surfacing or visual-diagnostic panel in `GuiFrameEngine`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::SurfacingPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_surfacing_panel(SurfacingPanelKind::BoundaryPatch, ToolLaunchMode::Create);
    /// ```
    pub fn open_surfacing_panel(&mut self, kind: SurfacingPanelKind, mode: ToolLaunchMode) {
        let spec = self.resolve_surfacing_panel_spec(kind, mode);
        self.shell.open_property_panel(spec);
        self.active_surfacing_panel = Some(kind);
        self.status_message = kind.viewport_prompt().to_owned();
    }

    /// Return the currently open declarative surfacing or diagnostic panel, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_surfacing_panel(), None);
    /// ```
    pub fn active_surfacing_panel(&self) -> Option<SurfacingPanelKind> {
        self.active_surfacing_panel
    }

    /// Close any active declarative surfacing or diagnostic panel and clear its status.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.close_surfacing_panel();
    /// ```
    pub fn close_surfacing_panel(&mut self) {
        self.active_surfacing_panel = None;
        self.shell.close_property_panel();
    }

    fn resolve_surfacing_panel_spec(
        &mut self,
        kind: SurfacingPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
        if let Some(diag_spec) = kind.diagnostic_panel_spec() {
            return diag_spec;
        }
        if let Ok(spec) = self
            .workspace
            .start_command_in_repl(kind.slice_command_id(), mode)
        {
            return spec;
        }
        let title = match mode {
            ToolLaunchMode::Create => kind.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", kind.title()),
        };
        PropertyPanelSpec::new(kind.command_id(), title)
    }
}
