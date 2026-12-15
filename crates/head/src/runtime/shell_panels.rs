// SPDX-License-Identifier: GPL-2.0-only
//! Declarative application shell & chrome panel lifecycle and AccessKit semantics on
//! [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::{ShellPanelAction, ShellPanelKind};
use oblikovati_workspace::DocumentFiles;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const SHELL_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(510);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const SHELL_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(511);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative application shell & chrome panel in the canonical `GuiFrameEngine`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::ShellPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_shell_panel(ShellPanelKind::ApplicationOptions);
    /// ```
    pub fn open_shell_panel(&mut self, kind: ShellPanelKind) -> ShellPanelAction {
        let spec = PropertyPanelSpec::new(kind.command_id(), kind.title());
        self.shell.open_property_panel(spec);
        let action = self.shell_panels.open(kind);
        self.status_message = kind.status_prompt().to_owned();
        action
    }

    /// Select a named tab or section inside the active declarative shell panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::ShellPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_shell_panel(ShellPanelKind::ApplicationOptions);
    /// let _ = rt.select_shell_panel_tab("Display");
    /// ```
    pub fn select_shell_panel_tab(&mut self, tab: &str) -> Option<ShellPanelAction> {
        let action = self.shell_panels.select_tab(tab)?;
        self.status_message = format!("Selected tab {tab}");
        Some(action)
    }

    /// Update the live filter text for the active declarative shell panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.set_shell_panel_filter("Steel");
    /// ```
    pub fn set_shell_panel_filter(&mut self, query: &str) {
        self.shell_panels.set_filter(query);
    }

    /// Commit pending edits on the active declarative shell panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::ShellPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_shell_panel(ShellPanelKind::DocumentSettings);
    /// let _ = rt.apply_shell_panel();
    /// ```
    pub fn apply_shell_panel(&mut self) -> Option<ShellPanelAction> {
        let action = self.shell_panels.apply()?;
        if let Some(kind) = self.shell_panels.active_panel() {
            self.status_message = format!("Applied {}", kind.title());
        }
        Some(action)
    }

    /// Cancel and close the active declarative shell panel, restoring `"Ready"` status.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _ = rt.cancel_shell_panel();
    /// ```
    pub fn cancel_shell_panel(&mut self) -> ShellPanelAction {
        let action = self.shell_panels.cancel();
        self.shell.close_property_panel();
        self.status_message = "Ready".into();
        action
    }

    /// Return the currently open declarative shell panel kind, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_shell_panel(), None);
    /// ```
    pub fn active_shell_panel(&self) -> Option<ShellPanelKind> {
        self.shell_panels.active_panel()
    }

    /// Return the status-bar prompt for the currently open shell panel, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_shell_panel_prompt(), None);
    /// ```
    pub fn active_shell_panel_prompt(&self) -> Option<&'static str> {
        self.shell_panels.active_prompt()
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(super) fn append_shell_accessibility_nodes(
        &self,
        tree: &mut accesskit::TreeUpdate,
        extent: [u32; 2],
    ) {
        let Some(kind) = self.shell_panels.active_panel() else {
            return;
        };
        let (dialog, prompt) = build_shell_accessibility_pair(kind, extent);
        tree.nodes.push((SHELL_PANEL_NODE, dialog));
        tree.nodes.push((SHELL_PROMPT_NODE, prompt));
        if let Some((_, root)) = tree.nodes.first_mut() {
            root.push_child(SHELL_PANEL_NODE);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_shell_accessibility_pair(
    kind: ShellPanelKind,
    extent: [u32; 2],
) -> (accesskit::Node, accesskit::Node) {
    let mut dialog = accesskit::Node::new(accesskit::Role::Dialog);
    dialog.set_label(kind.title());
    dialog.set_bounds(accesskit::Rect::new(
        0.0,
        32.0,
        360.0_f64.min(f64::from(extent[0].max(1))),
        f64::from(extent[1].max(64)),
    ));
    dialog.push_child(SHELL_PROMPT_NODE);
    let mut prompt = accesskit::Node::new(accesskit::Role::Label);
    prompt.set_value(kind.status_prompt());
    prompt.set_bounds(accesskit::Rect::new(8.0, 40.0, 352.0, 64.0));
    (dialog, prompt)
}
