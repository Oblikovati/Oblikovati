// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Part feature/datum panel lifecycle, commit handling,
//! and AccessKit semantics on [`DesktopRuntime`] (#4305).

mod curve_options;
mod geometry_tip;
mod place_tool;

pub(super) use curve_options::PointChooser;

use super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{GuiAccessibleWidget, PartPanelKind};
use oblikovati_workspace::DocumentFiles;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const PART_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(510);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const PART_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(511);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// What a tool does after a click that gave an item to `field`.
    pub(super) fn after_panel_click(&mut self, field: &str, pixel: [i32; 2]) {
        self.offer_point_chooser(field, pixel);
        self.finish_placement(field);
    }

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
        self.dismiss_all_domain_panels(true);
        let started = self
            .workspace
            .start_command_in_repl(kind.slice_command_id(), mode);
        match started {
            Ok(spec) => self.shell.open_part_property_panel(kind, spec),
            Err(cause) => {
                self.status_message = format!("{} cannot start: {cause}", kind.title());
                return;
            }
        }
        self.part_panel.activate(kind);
        self.start_with_presets();
        self.status_message = kind.viewport_prompt().to_owned();
        self.frame.own_profile = None;
        if mode == ToolLaunchMode::Create {
            self.fill_new_panel();
        }
    }

    /// Commit the active declarative Part panel (`OK` when `!keep_open`, `Apply` when `keep_open`).
    ///
    /// A refused commit keeps the panel open with its input.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::PartPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
    /// assert!(rt.commit_part_panel(false).is_err());
    /// assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Thread));
    /// ```
    pub fn commit_part_panel(&mut self, keep_open: bool) -> Result<String, String> {
        if self.workspace.repl().active_tool().is_none() {
            return Err("commit part panel: no active tool; expected an open Part panel".into());
        }
        self.follow_current_view();
        let committed = self.workspace.commit_active_tool(keep_open);
        let msg = committed.map_err(|e| e.to_string())?;
        self.clear_active_sketch_for_part_feature();
        Ok(msg)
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
        if let Some(page) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
            // Only a page of the panel closed; the panel shows the page before it.
            self.shell.update_property_panel(page);
            return None;
        }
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

pub(super) fn point_hits_any_widget(widgets: &[GuiAccessibleWidget], pos: [i32; 2]) -> bool {
    widgets.iter().any(|w| bounds_contain(w.bounds, pos))
}

pub(super) fn bounds_contain([x0, y0, x1, y1]: [f32; 4], pos: [i32; 2]) -> bool {
    let (px, py) = (pos[0] as f32, pos[1] as f32);
    px >= x0 && px <= x1 && py >= y0 && py <= y1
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
