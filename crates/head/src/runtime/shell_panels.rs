// SPDX-License-Identifier: GPL-2.0-only
//! Declarative application shell & chrome panel lifecycle and AccessKit semantics
//! on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_gui::{CONSTRAINT_SETTINGS_BUTTON, ShellPanelAction, ShellPanelKind};
use oblikovati_workspace::DocumentFiles;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) const SHELL_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(610);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) const SHELL_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(611);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const SHELL_CONTROL_BASE_ID: u64 = 612;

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
        self.dismiss_all_domain_panels(true);
        self.frame.options.below = None;
        self.shell.open_shell_panel(kind);
        match kind {
            ShellPanelKind::Projects => self.fill_projects_panel(),
            ShellPanelKind::SketchOptions => self.fill_sketch_options_panel(),
            ShellPanelKind::ConstraintSettings => self.fill_constraint_settings_panel(),
            ShellPanelKind::MaterialAppearanceBrowser => self.fill_asset_panel(""),
            ShellPanelKind::ApplicationOptions => self.fill_application_options_panel(),
            ShellPanelKind::DocumentSettings => self.fill_document_settings_panel(),
            _ => {}
        }
        self.set_shell_status(kind.status_prompt().to_owned());
        ShellPanelAction::Opened(kind)
    }

    fn fill_projects_panel(&mut self) {
        let project = self.workspace.project();
        let name = project.name().to_owned();
        let root = project
            .root()
            .or_else(|| project.file())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| ".".into());
        let _ = self
            .shell
            .property_panel_mut()
            .edit_field("project_name", PanelValue::Text(name));
        let _ = self
            .shell
            .property_panel_mut()
            .edit_field("workspace_path", PanelValue::Text(root));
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
        let action = self.shell.shell_panel_interaction_mut().select_tab(tab)?;
        self.status_message = format!("Selected tab {tab}");
        self.workspace.set_status_text(&self.status_message);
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
        self.shell.shell_panel_interaction_mut().set_filter(query);
    }

    /// Commit pending edits on the active declarative shell panel and dispatch workspace mutations.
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
        let kind = self.shell.active_shell_panel()?;
        let spec = self.active_or_committed_shell_spec();
        match self.dispatch_shell_panel_apply(kind, spec.as_ref()) {
            Ok(summary) => {
                self.set_shell_status(summary);
                self.shell.shell_panel_interaction_mut().apply()
            }
            Err(err) => {
                self.set_shell_status(err);
                None
            }
        }
    }

    fn active_or_committed_shell_spec(
        &mut self,
    ) -> Option<oblikovati_command_core::PropertyPanelSpec> {
        self.shell
            .property_panel()
            .spec()
            .cloned()
            .or_else(|| self.shell.take_committed_shell_spec())
    }

    fn set_shell_status(&mut self, message: String) {
        self.status_message = message;
        self.workspace.set_status_text(&self.status_message);
    }

    pub(super) fn commit_shell_panel(&mut self, keep_open: bool) {
        if self.apply_shell_panel().is_none() {
            return;
        }
        if !keep_open {
            self.shell.close_shell_panel();
            self.return_to_options();
            return;
        }
        // The panel stays, and shows the values that it applied.
        match self.shell.active_shell_panel() {
            Some(ShellPanelKind::DocumentSettings) => self.fill_document_settings_panel(),
            Some(ShellPanelKind::SketchOptions) => self.fill_sketch_options_panel(),
            Some(ShellPanelKind::ConstraintSettings) => self.fill_constraint_settings_panel(),
            Some(ShellPanelKind::ApplicationOptions) => self.fill_application_options_panel(),
            _ => {}
        }
    }

    pub(super) fn edit_shell_panel_field(&mut self, field_id: &str, value: PanelValue) {
        let is_assets =
            self.shell.active_shell_panel() == Some(ShellPanelKind::MaterialAppearanceBrowser);
        if let (true, "filter", PanelValue::Text(filter)) = (is_assets, field_id, &value) {
            self.set_shell_panel_filter(filter);
            return self.fill_asset_panel(filter);
        }
        if field_id == CONSTRAINT_SETTINGS_BUTTON {
            return self.open_settings_of_options();
        }
        let _ = self.shell.property_panel_mut().edit_field(field_id, value);
        self.shell.shell_panel_interaction_mut().mark_dirty();
        self.follow_settings_edit(field_id);
    }

    fn follow_settings_edit(&mut self, field_id: &str) {
        use ShellPanelKind as K;
        let kind = self.shell.active_shell_panel();
        if kind == Some(K::ConstraintSettings) {
            self.follow_constraint_settings_edit(field_id);
        }
        if let Some(
            K::DocumentSettings | K::SketchOptions | K::ConstraintSettings | K::ApplicationOptions,
        ) = kind
        {
            self.offer_changed_settings();
        }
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
        let prior = self
            .shell
            .active_shell_panel()
            .or_else(|| self.shell.take_cancelled_shell_panel());
        self.shell.close_shell_panel();
        self.set_shell_status("Ready".into());
        self.return_to_options();
        ShellPanelAction::Cancelled(prior)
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
        self.shell.active_shell_panel()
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
        self.shell.shell_panel_interaction().active_prompt()
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(super) fn append_shell_accessibility_nodes(
        &self,
        tree: &mut accesskit::TreeUpdate,
        extent: [u32; 2],
    ) {
        let Some(kind) = self.shell.active_shell_panel() else {
            return;
        };
        let spec = self.active_or_default_shell_spec(kind);
        let mut children = build_shell_control_nodes(&spec);
        let (dialog, prompt) = build_shell_accessibility_pair(kind, extent, &children);
        if let Some((_, root)) = tree.nodes.first_mut() {
            root.push_child(SHELL_PANEL_NODE);
        }
        tree.nodes.push((SHELL_PANEL_NODE, dialog));
        tree.nodes.push((SHELL_PROMPT_NODE, prompt));
        tree.nodes.append(&mut children);
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    fn active_or_default_shell_spec(&self, kind: ShellPanelKind) -> PropertyPanelSpec {
        self.shell
            .property_panel()
            .spec()
            .cloned()
            .unwrap_or_else(|| kind.build_panel_spec())
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_shell_accessibility_pair(
    kind: ShellPanelKind,
    extent: [u32; 2],
    children: &[(accesskit::NodeId, accesskit::Node)],
) -> (accesskit::Node, accesskit::Node) {
    let mut dialog = accesskit::Node::new(accesskit::Role::Dialog);
    dialog.set_label(kind.title());
    let right = 360.0_f64.min(f64::from(extent[0].max(1)));
    let bottom = f64::from(extent[1].max(64));
    dialog.set_bounds(accesskit::Rect::new(0.0, 32.0, right, bottom));
    dialog.push_child(SHELL_PROMPT_NODE);
    for (id, _) in children {
        dialog.push_child(*id);
    }
    (dialog, build_shell_prompt_node(kind))
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_shell_prompt_node(kind: ShellPanelKind) -> accesskit::Node {
    let mut prompt = accesskit::Node::new(accesskit::Role::Label);
    prompt.set_label(kind.status_prompt());
    prompt.set_value(kind.status_prompt());
    prompt.set_bounds(accesskit::Rect::new(8.0, 40.0, 352.0, 64.0));
    prompt
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_shell_control_nodes(
    spec: &PropertyPanelSpec,
) -> Vec<(accesskit::NodeId, accesskit::Node)> {
    let mut nodes = Vec::new();
    let mut next_id = SHELL_CONTROL_BASE_ID;
    for (idx, ctrl) in spec.sections.iter().flat_map(|s| &s.controls).enumerate() {
        let top = 72.0 + (idx as f64) * 32.0;
        nodes.push(accesskit_node_for_shell_control(next_id, ctrl, top));
        next_id += 1;
    }
    let btn_top = 72.0 + (nodes.len() as f64) * 32.0;
    nodes.push(build_shell_action_button(next_id, "OK", 8.0, btn_top));
    nodes.push(build_shell_action_button(
        next_id + 1,
        "Cancel",
        104.0,
        btn_top,
    ));
    nodes
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn accesskit_node_for_shell_control(
    id: u64,
    control: &PanelControlSpec,
    top: f64,
) -> (accesskit::NodeId, accesskit::Node) {
    let (role, label, value) = shell_control_semantics(control);
    let mut node = accesskit::Node::new(role);
    node.set_label(label);
    if !value.is_empty() {
        node.set_value(value);
    }
    node.set_bounds(accesskit::Rect::new(8.0, top, 352.0, top + 26.0));
    (accesskit::NodeId(id), node)
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn shell_control_semantics(control: &PanelControlSpec) -> (accesskit::Role, &str, String) {
    use PanelControlSpec as C;
    use accesskit::Role;
    match control {
        C::Toggle { label, checked, .. } => (Role::CheckBox, label.as_str(), checked.to_string()),
        C::EnumChoice {
            label, selected, ..
        } => (Role::ComboBox, label.as_str(), selected.clone()),
        C::TextInput { label, value, .. } => (Role::TextInput, label.as_str(), value.clone()),
        C::QuantityInput {
            label, expression, ..
        } => (Role::TextInput, label.as_str(), expression.clone()),
        C::Selector { label, .. } | C::Button { label, .. } => {
            (Role::Button, label.as_str(), String::new())
        }
        C::Note { text, .. } => (Role::Label, text.as_str(), String::new()),
        C::Table { id, .. } => (Role::Table, id.as_str(), String::new()),
        C::CustomView { label, .. } => (Role::GenericContainer, label.as_str(), String::new()),
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_shell_action_button(
    id: u64,
    label: &str,
    left: f64,
    top: f64,
) -> (accesskit::NodeId, accesskit::Node) {
    let mut button = accesskit::Node::new(accesskit::Role::Button);
    button.set_label(label);
    button.set_bounds(accesskit::Rect::new(left, top, left + 88.0, top + 28.0));
    (accesskit::NodeId(id), button)
}
