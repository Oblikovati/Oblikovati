// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch declarative panel lifecycle, viewport pick & HUD field routing,
//! constraint/DOF glyph toggles, and AccessKit semantics on [`DesktopRuntime`] (#4306).

use super::DesktopRuntime;
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind, SketchViewportAction};
use oblikovati_workspace::DocumentFiles;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const SKETCH_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(510);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const SKETCH_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(511);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative 2D Sketch panel in `GuiFrameEngine` and arm viewport picks + HUD fields.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::SketchPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_sketch_panel(SketchPanelKind::Line, ToolLaunchMode::Create);
    /// ```
    pub fn open_sketch_panel(&mut self, kind: SketchPanelKind, mode: ToolLaunchMode) {
        let spec = self.resolve_sketch_panel_spec(kind, mode);
        self.shell.open_property_panel(spec);
        self.sketch_panels.activate(kind);
        self.status_message = kind.viewport_prompt().to_owned();
    }

    fn resolve_sketch_panel_spec(
        &mut self,
        kind: SketchPanelKind,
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

    /// Return the currently active declarative 2D Sketch panel kind, if one is open.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_sketch_panel(), None);
    /// ```
    pub fn active_sketch_panel(&self) -> Option<SketchPanelKind> {
        self.sketch_panels.active_panel()
    }

    /// Borrow the stateful 2D sketch viewport & HUD panel interaction state.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.sketch_panel_interaction().constraint_glyphs_visible());
    /// ```
    pub fn sketch_panel_interaction(&self) -> &SketchPanelInteraction {
        &self.sketch_panels
    }

    /// Record a 2D sketch viewport click in sketch-plane centimeters for the active sketch panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.record_sketch_viewport_pick([1.0, 2.0]), None);
    /// ```
    pub fn record_sketch_viewport_pick(
        &mut self,
        point_cm: [f64; 2],
    ) -> Option<SketchViewportAction> {
        let action = self.sketch_panels.record_pick(point_cm)?;
        self.status_message = format!("Picked ({:.2}, {:.2}) cm", point_cm[0], point_cm[1]);
        Some(action)
    }

    /// Commit a HUD placement field value on the active 2D sketch panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.commit_sketch_hud_field("length", "20 mm"), None);
    /// ```
    pub fn commit_sketch_hud_field(
        &mut self,
        field_id: &str,
        value: &str,
    ) -> Option<SketchViewportAction> {
        let action = self.sketch_panels.commit_hud_field(field_id, value)?;
        self.status_message = format!("Set {field_id} = {value}");
        Some(action)
    }

    /// Toggle 2D sketch constraint glyph visibility in the viewport.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.set_sketch_constraint_glyphs_visible(false);
    /// ```
    pub fn set_sketch_constraint_glyphs_visible(&mut self, visible: bool) -> SketchViewportAction {
        let action = self.sketch_panels.set_constraint_glyphs_visible(visible);
        self.status_message = if visible {
            "Constraint glyphs shown".into()
        } else {
            "Constraint glyphs hidden".into()
        };
        action
    }

    /// Toggle 2D sketch degree-of-freedom glyph visibility in the viewport.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.set_sketch_dof_glyphs_visible(true);
    /// ```
    pub fn set_sketch_dof_glyphs_visible(&mut self, visible: bool) -> SketchViewportAction {
        let action = self.sketch_panels.set_dof_glyphs_visible(visible);
        self.status_message = if visible {
            "Degrees of freedom shown".into()
        } else {
            "Degrees of freedom hidden".into()
        };
        action
    }

    /// Cancel the active 2D sketch panel, close the property panel, and reset the status bar.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _ = rt.cancel_sketch_panel();
    /// ```
    pub fn cancel_sketch_panel(&mut self) -> SketchViewportAction {
        let action = self.sketch_panels.cancel();
        let _ = self.workspace.escape_command_line();
        self.shell.close_property_panel();
        self.status_message = "Ready".into();
        action
    }

    /// Start a 2D sketch on an origin plane (`XY`/`XZ`/`YZ`) or custom work plane (`Work Plane1` / `plane/<id>`) (#4301).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _idx = rt.start_sketch_on_plane("XY");
    /// ```
    pub fn start_sketch_on_plane(&mut self, plane: &str) -> Result<i64, String> {
        let req = encode_create_sketch_request(plane)?;
        let mut no_cap = || Err("start_sketch_on_plane: viewport capture unavailable".to_owned());
        let method = oblikovati_api::wire::METHOD_SKETCH_CREATE;
        let reply = self
            .dispatch_wire(method, &req, &mut no_cap)
            .map_err(|e| e.0)?;
        let created: oblikovati_api::wire::CreateSketchResult = serde_json::from_slice(&reply)
            .map_err(|err| format!("start_sketch_on_plane {plane:?}: decode error: {err}"))?;
        let _ = self.sync_display_from_workspace()?;
        self.status_message = format!("Started sketch on {plane}");
        Ok(created.sketch_index)
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(super) fn append_sketch_accessibility_nodes(
        &self,
        tree: &mut accesskit::TreeUpdate,
        _extent: [u32; 2],
    ) {
        let Some(kind) = self.sketch_panels.active_panel() else {
            return;
        };
        let mut dialog = accesskit::Node::new(accesskit::Role::Dialog);
        dialog.set_label(kind.title());
        dialog.push_child(SKETCH_PROMPT_NODE);
        let mut prompt = accesskit::Node::new(accesskit::Role::Status);
        prompt.set_label(kind.viewport_prompt());
        if let Some((_, root)) = tree.nodes.first_mut() {
            root.push_child(SKETCH_PANEL_NODE);
        }
        tree.nodes.push((SKETCH_PANEL_NODE, dialog));
        tree.nodes.push((SKETCH_PROMPT_NODE, prompt));
    }
}

fn encode_create_sketch_request(plane: &str) -> Result<Vec<u8>, String> {
    let args = oblikovati_api::wire::CreateSketchArgs {
        plane: plane.to_owned(),
        ..Default::default()
    };
    serde_json::to_vec(&args)
        .map_err(|err| format!("start_sketch_on_plane {plane:?}: encode error: {err}"))
}
