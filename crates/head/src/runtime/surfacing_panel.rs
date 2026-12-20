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
    /// let _ = rt.open_surfacing_panel(SurfacingPanelKind::ZebraAnalysis, ToolLaunchMode::Create);
    /// ```
    pub fn open_surfacing_panel(
        &mut self,
        kind: SurfacingPanelKind,
        mode: ToolLaunchMode,
    ) -> Result<(), String> {
        self.open_surfacing_panel_for_command(kind, kind.slice_command_id(), mode)
    }

    pub(super) fn open_surfacing_panel_for_command(
        &mut self,
        kind: SurfacingPanelKind,
        slice_command_id: &str,
        mode: ToolLaunchMode,
    ) -> Result<(), String> {
        let spec = self.resolve_surfacing_panel_spec(kind, slice_command_id, mode)?;
        self.dismiss_all_domain_panels(false);
        self.shell.open_surfacing_panel(kind, spec);
        self.status_message = kind.viewport_prompt().to_owned();
        Ok(())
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
        self.shell.active_surfacing_panel()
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
        self.shell.close_surfacing_panel();
    }

    fn resolve_surfacing_panel_spec(
        &mut self,
        kind: SurfacingPanelKind,
        slice_command_id: &str,
        mode: ToolLaunchMode,
    ) -> Result<PropertyPanelSpec, String> {
        // Stitch resolves through the workspace command catalog, which owns its only spec.
        if let Some(diagnostic_spec) = kind.diagnostic_panel_spec() {
            self.workspace.install_panel_spec_tool(
                diagnostic_spec.clone(),
                kind.viewport_prompt(),
                mode,
            );
            return Ok(diagnostic_spec);
        }
        self.workspace
            .start_command_in_repl(slice_command_id, mode)
            .map_err(|err| format!("open surfacing panel {}: {err}", kind.command_id()))
    }
}
