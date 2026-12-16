// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Assembly panel lifecycle, viewport pick routing, and commit/cancel hooks on
//! [`DesktopRuntime`] (#4302).

use super::DesktopRuntime;
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_gui::{AssemblyPanelKind, AssemblyViewportAction};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative Assembly panel in the canonical `GuiFrameEngine` and arm viewport picks.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::AssemblyPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_assembly_panel(AssemblyPanelKind::Constraint, ToolLaunchMode::Create);
    /// ```
    pub fn open_assembly_panel(&mut self, kind: AssemblyPanelKind, mode: ToolLaunchMode) {
        let spec = self.resolve_assembly_panel_spec(kind, mode);
        self.shell.open_property_panel(spec);
        self.assembly_viewport.activate(kind);
        self.status_message = kind.viewport_prompt().to_owned();
    }

    fn resolve_assembly_panel_spec(
        &mut self,
        kind: AssemblyPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
        if let Ok(spec) = self
            .workspace
            .start_command_in_repl(kind.command_id(), mode)
        {
            return spec;
        }
        let title = match mode {
            ToolLaunchMode::Create => kind.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", kind.title()),
        };
        PropertyPanelSpec::new(kind.command_id(), title)
    }

    /// Route a viewport occurrence/geometry pick through [`oblikovati_gui::AssemblyViewportInteraction`].
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _action = rt.handle_assembly_occurrence_pick(1, "face:0");
    /// ```
    pub fn handle_assembly_occurrence_pick(
        &mut self,
        occurrence_id: u64,
        entity: &str,
    ) -> AssemblyViewportAction {
        let action = self
            .assembly_viewport
            .handle_occurrence_pick(occurrence_id, entity);
        if let AssemblyViewportAction::PickGeometry { kind, .. } = &action {
            self.status_message = format!("{}: picked {entity}", kind.title());
        }
        action
    }

    /// Commit the active declarative assembly panel, optionally keeping it open for `Apply`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _action = rt.commit_assembly_panel(false);
    /// ```
    pub fn commit_assembly_panel(&mut self, keep_open: bool) -> Option<AssemblyViewportAction> {
        let action = self.assembly_viewport.commit(keep_open)?;
        if !keep_open {
            self.shell.close_property_panel();
        }
        if let AssemblyViewportAction::Commit { kind, .. } = &action {
            self.status_message = format!("Committed {}", kind.title());
        }
        Some(action)
    }

    /// Cancel any active declarative assembly panel and close the property panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _ = rt.cancel_assembly_panel();
    /// ```
    pub fn cancel_assembly_panel(&mut self) -> AssemblyViewportAction {
        let action = self.assembly_viewport.cancel();
        let _ = self.workspace.escape_command_line();
        self.shell.close_property_panel();
        self.status_message = "Ready".into();
        action
    }

    /// Return the currently open declarative assembly panel kind, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_assembly_panel(), None);
    /// ```
    pub fn active_assembly_panel(&self) -> Option<AssemblyPanelKind> {
        self.assembly_viewport.active_panel()
    }

    /// Return the active assembly panel viewport prompt, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_assembly_prompt(), None);
    /// ```
    pub fn active_assembly_prompt(&self) -> Option<&'static str> {
        self.assembly_viewport.active_prompt()
    }
}
