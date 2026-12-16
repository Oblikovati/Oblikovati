// SPDX-License-Identifier: GPL-2.0-only
//! Declarative application shell & chrome panel lifecycle, workspace mutation dispatch,
//! and AccessKit semantics on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{ShellPanelAction, ShellPanelKind};
use oblikovati_workspace::{DocumentFiles, UiScale};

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
        self.shell.open_shell_panel(kind);
        let action = self.shell_panels.open(kind);
        self.status_message = kind.status_prompt().to_owned();
        self.workspace.set_status_text(&self.status_message);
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
        self.shell_panels.set_filter(query);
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
        let action = self.shell_panels.apply()?;
        if let Some(kind) = self.shell_panels.active_panel() {
            let summary = self.dispatch_shell_panel_apply(kind);
            self.status_message = summary;
            self.workspace.set_status_text(&self.status_message);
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
        self.shell.close_shell_panel();
        self.status_message = "Ready".into();
        self.workspace.set_status_text(&self.status_message);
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

    fn dispatch_shell_panel_apply(&mut self, kind: ShellPanelKind) -> String {
        let spec = self.shell.property_panel().spec().cloned();
        let spec_ref = spec.as_ref();
        match kind {
            ShellPanelKind::HomeNewDocument => self.apply_home_new_document(spec_ref),
            ShellPanelKind::DocumentSettings => self.apply_document_settings(spec_ref),
            ShellPanelKind::ApplicationOptions | ShellPanelKind::ThemeColorScheme => {
                self.apply_theme_options(kind, spec_ref)
            }
            ShellPanelKind::RibbonCustomization => self.apply_ribbon_customization(spec_ref),
            ShellPanelKind::WindowLayoutDocking => self.apply_window_layout(spec_ref),
            ShellPanelKind::CommandSearch => self.apply_command_search(spec_ref),
            _ => format!("Applied {}", kind.title()),
        }
    }

    fn apply_home_new_document(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        let kind_str = spec_choice(spec, "document_kind").unwrap_or("Part");
        let kind = match kind_str {
            "Assembly" => DocumentKind::Assembly,
            "Drawing" => DocumentKind::Drawing,
            _ => DocumentKind::Part,
        };
        let name = spec_text(spec, "document_name").unwrap_or("Part1");
        let _ = self
            .workspace
            .create_document(kind, name, &self.version, &mut self.guids);
        format!("Created {kind_str} {name}")
    }

    fn apply_document_settings(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        let opts = &mut self.workspace.preferences_mut().options;
        if let Some(unit) = spec_choice(spec, "length_unit") {
            opts.default_length_unit = unit.to_owned();
        }
        if let Some(angle) = spec_choice(spec, "angle_unit") {
            opts.default_angle_unit = angle.to_owned();
        }
        if let Some(auto) = spec_toggle(spec, "auto_recompute") {
            opts.auto_recompute_downstream = auto;
        }
        format!(
            "Applied Document Settings ({}/{})",
            opts.default_length_unit, opts.default_angle_unit
        )
    }

    fn apply_theme_options(
        &mut self,
        kind: ShellPanelKind,
        spec: Option<&PropertyPanelSpec>,
    ) -> String {
        if let Some(theme) = spec_choice(spec, "theme") {
            let _ = self
                .workspace
                .preferences_mut()
                .themes
                .set_active(&theme.to_ascii_lowercase());
        }
        format!("Applied {}", kind.title())
    }

    fn apply_ribbon_customization(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        if let Some(tips) = spec_toggle(spec, "show_key_tips") {
            self.shell.set_show_key_tips(tips);
        }
        "Applied Customize Ribbon".into()
    }

    fn apply_window_layout(&mut self, spec: Option<&PropertyPanelSpec>) -> String {
        if let Some(raw) = spec_choice(spec, "ui_scale")
            && let Ok(factor) = raw.parse::<f64>()
            && let Ok(scale) = UiScale::new(factor)
        {
            self.workspace.preferences_mut().ui_scale = scale;
        }
        if let Some(show) = spec_toggle(spec, "show_browser") {
            self.shell.model_browser_declarative_mut().set_open(show);
        }
        "Applied Window Layout & Docking".into()
    }

    fn apply_command_search(&self, spec: Option<&PropertyPanelSpec>) -> String {
        let query = spec_text(spec, "query")
            .filter(|q| !q.is_empty())
            .unwrap_or_else(|| self.shell_panels.filter_query());
        let args = oblikovati_api::wire::SearchCommandsArgs {
            query: query.to_owned(),
        };
        let hits = self
            .workspace
            .catalog()
            .search(&args)
            .commands
            .map_or(0, |c| c.len());
        format!("Command Search ({query:?}): {hits} matches")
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

fn find_control<'a>(spec: Option<&'a PropertyPanelSpec>, id: &str) -> Option<&'a PanelControlSpec> {
    spec?.sections.iter().flat_map(|s| &s.controls).find(|c| {
        matches!(
            c,
            PanelControlSpec::EnumChoice { id: cid, .. }
                | PanelControlSpec::Toggle { id: cid, .. }
                | PanelControlSpec::TextInput { id: cid, .. }
                if cid == id
        )
    })
}

fn spec_choice<'a>(spec: Option<&'a PropertyPanelSpec>, id: &str) -> Option<&'a str> {
    match find_control(spec, id)? {
        PanelControlSpec::EnumChoice { selected, .. } => Some(selected.as_str()),
        _ => None,
    }
}

fn spec_toggle(spec: Option<&PropertyPanelSpec>, id: &str) -> Option<bool> {
    match find_control(spec, id)? {
        PanelControlSpec::Toggle { checked, .. } => Some(*checked),
        _ => None,
    }
}

fn spec_text<'a>(spec: Option<&'a PropertyPanelSpec>, id: &str) -> Option<&'a str> {
    match find_control(spec, id)? {
        PanelControlSpec::TextInput { value, .. } => Some(value.as_str()),
        _ => None,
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
