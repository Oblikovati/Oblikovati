// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Part feature/datum panel lifecycle and AccessKit semantics on [`DesktopRuntime`] (#4305).

use super::DesktopRuntime;
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_gui::PartPanelKind;
use oblikovati_workspace::DocumentFiles;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const PART_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(510);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const PART_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(511);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative Part feature or datum panel in `GuiFrameEngine` and arm its viewport prompt.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::PartPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_part_panel(PartPanelKind::Extrude, ToolLaunchMode::Create);
    /// ```
    pub fn open_part_panel(&mut self, kind: PartPanelKind, mode: ToolLaunchMode) {
        let spec = self.resolve_part_panel_spec(kind, mode);
        self.shell.open_property_panel(spec);
        self.part_panel.activate(kind);
        self.status_message = kind.viewport_prompt().to_owned();
    }

    fn resolve_part_panel_spec(
        &mut self,
        kind: PartPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
        // Prefer the registered `oblikovati-part` vertical slice when one exists for this panel kind.
        if let Some(slice_id) = kind.slice_command_id()
            && let Ok(spec) = self.workspace.start_command_in_repl(slice_id, mode)
        {
            return spec;
        }
        let title = match mode {
            ToolLaunchMode::Create => kind.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", kind.title()),
        };
        kind.declarative_panel_spec(title)
    }

    /// Record a viewport entity pick for the active Part panel and trigger preview refresh.
    pub fn pick_part_viewport_entity(&mut self, entity_ref: &str) -> bool {
        if !self.part_panel.record_pick(entity_ref) {
            return false;
        }
        let _ = self.sync_display_from_workspace();
        self.part_panel.clear_preview_dirty();
        true
    }

    /// Dismiss the active declarative Part feature panel and clear its viewport prompt.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.cancel_part_panel().is_none());
    /// ```
    pub fn cancel_part_panel(&mut self) -> Option<PartPanelKind> {
        let _ = self.workspace.escape_command_line();
        self.shell.close_property_panel();
        let dismissed = self.part_panel.cancel();
        self.status_message = "Ready".into();
        dismissed
    }

    /// Return the currently armed declarative Part feature panel kind, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.active_part_panel().is_none());
    /// ```
    pub fn active_part_panel(&self) -> Option<PartPanelKind> {
        self.part_panel.active_panel()
    }

    /// Return the live viewport prompt text when a declarative Part feature panel is active.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.active_part_prompt().is_none());
    /// ```
    pub fn active_part_prompt(&self) -> Option<&'static str> {
        self.part_panel.active_prompt()
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(super) fn append_part_accessibility_nodes(
        &self,
        tree: &mut accesskit::TreeUpdate,
        extent: [u32; 2],
    ) {
        let Some(kind) = self.part_panel.active_panel() else {
            return;
        };
        let (dialog, prompt) = build_part_accessibility_pair(kind, extent);
        if let Some((_, root)) = tree.nodes.first_mut() {
            root.push_child(PART_PANEL_NODE);
        }
        tree.nodes.push((PART_PANEL_NODE, dialog));
        tree.nodes.push((PART_PROMPT_NODE, prompt));
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_part_accessibility_pair(
    kind: PartPanelKind,
    extent: [u32; 2],
) -> (accesskit::Node, accesskit::Node) {
    let mut dialog = accesskit::Node::new(accesskit::Role::Dialog);
    dialog.set_label(kind.title());
    dialog.set_bounds(accesskit::Rect::new(
        0.0,
        32.0,
        320.0_f64.min(f64::from(extent[0].max(1))),
        f64::from(extent[1].max(64)),
    ));
    dialog.push_child(PART_PROMPT_NODE);
    let mut prompt = accesskit::Node::new(accesskit::Role::Label);
    prompt.set_value(kind.viewport_prompt());
    prompt.set_bounds(accesskit::Rect::new(8.0, 40.0, 312.0, 64.0));
    (dialog, prompt)
}
