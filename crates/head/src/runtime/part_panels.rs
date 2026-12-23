// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Part feature/datum panel lifecycle, commit handling,
//! and AccessKit semantics on [`DesktopRuntime`] (#4305).

use super::DesktopRuntime;
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_gui::{GuiAccessibleWidget, PartPanelKind};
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
        self.dismiss_all_domain_panels(true);
        let spec = self.resolve_part_panel_spec(kind, mode);
        self.shell.open_part_property_panel(kind, spec);
        self.part_panel.activate(kind);
        self.status_message = kind.viewport_prompt().to_owned();
        if mode == ToolLaunchMode::Create && self.workspace.repl().active_tool().is_some() {
            self.use_selection_in_panel();
        }
    }

    fn resolve_part_panel_spec(
        &mut self,
        kind: PartPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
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

    /// Commit the active declarative Part panel (`OK` when `!keep_open`, `Apply` when `keep_open`).
    ///
    /// A panel without an active `FeatureSlice` tool (the 12 slice-less kinds such as Thread)
    /// is refused and stays open, because nothing could build its feature.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::PartPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
    /// assert!(rt.commit_part_panel(false).unwrap_err().contains("no FeatureSlice"));
    /// assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Thread));
    /// ```
    pub fn commit_part_panel(&mut self, keep_open: bool) -> Result<String, String> {
        if self.workspace.repl().active_tool().is_some() {
            let msg = self
                .workspace
                .commit_active_tool(keep_open)
                .map_err(|e| e.to_string())?;
            self.clear_active_sketch_for_part_feature();
            return Ok(msg);
        }
        let Some(kind) = self.part_panel.active_panel() else {
            return Err(
                "commit part panel: no active PartPanelKind; expected an open Part panel".into(),
            );
        };
        Err(sliceless_commit_refusal(kind))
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

pub(super) fn point_hits_any_widget(widgets: &[GuiAccessibleWidget], pos: [i32; 2]) -> bool {
    widgets.iter().any(|w| bounds_contain(w.bounds, pos))
}

pub(super) fn bounds_contain([x0, y0, x1, y1]: [f32; 4], pos: [i32; 2]) -> bool {
    let (px, py) = (pos[0] as f32, pos[1] as f32);
    px >= x0 && px <= x1 && py >= y0 && py <= y1
}

/// The 12 slice-less Part panels have no `FeatureSlice` yet (#4305 review); a commit would
/// change nothing, so it is refused instead of reported as a success.
pub(super) fn sliceless_commit_refusal(kind: PartPanelKind) -> String {
    format!(
        "{} cannot be committed: PartPanelKind::{kind:?} has no FeatureSlice yet, so the Part was not changed",
        kind.title()
    )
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
