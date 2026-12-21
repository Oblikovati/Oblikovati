// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch declarative panel lifecycle, viewport pick & HUD field routing,
//! constraint/DOF glyph toggles, workspace commit, and AccessKit controls on [`DesktopRuntime`] (#4306).

use super::{DesktopRuntime, sketch_panel_commit};
use oblikovati_api::{
    client::Caller,
    wire::{
        AllConstraintGlyphsVisibilityArgs, METHOD_SKETCH_LIST,
        METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
    },
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind, SketchViewportAction};
use oblikovati_workspace::{DocumentFiles, WorkspaceHost};

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const SKETCH_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(560);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const SKETCH_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(561);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const SKETCH_CONTROL_BASE_ID: u64 = 570;
const PANEL_DOCK_WIDTH_PX: i32 = 320;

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
        self.dismiss_all_domain_panels(true);
        let spec = self.resolve_sketch_panel_spec(kind, mode);
        self.shell.open_property_panel(spec);
        self.shell.sketch_panels_mut().activate(kind);
        self.sketch_panels.activate(kind);
        if kind == SketchPanelKind::Move {
            self.begin_sketch_move_geometry_selection();
        } else if kind == SketchPanelKind::DimensionProperties {
            self.reset_constraint_once_prompts();
        }
        self.status_message = kind.viewport_prompt().to_owned();
        self.frame.scene_dirty = true;
    }

    fn resolve_sketch_panel_spec(
        &mut self,
        kind: SketchPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
        if let Ok(spec) = self
            .workspace
            .start_command_in_repl(kind.command_id(), mode)
            && !spec.sections.is_empty()
        {
            return spec;
        }
        kind.default_panel_spec(mode)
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

    pub(super) fn try_route_sketch_viewport_click(&mut self, position: [i32; 2]) -> bool {
        if self.frame.popup_open
            || self.frame.want_text_input
            || self.sketch_panels.active_panel().is_none()
        {
            return false;
        }
        if self.shell.property_panel().is_open() && position[0] < PANEL_DOCK_WIDTH_PX {
            return false;
        }
        let point_cm = [f64::from(position[0]) * 0.01, f64::from(position[1]) * 0.01];
        self.record_sketch_viewport_pick(point_cm).is_some()
    }

    /// Record a 2D sketch viewport click in sketch-plane centimeters for the active sketch panel
    /// and mirror it into the shell HUD state and workspace preview.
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
        let _ = self.shell.sketch_panels_mut().record_pick(point_cm);
        if self.sketch_panels.active_panel() == Some(SketchPanelKind::Move) {
            self.note_sketch_move_pick(point_cm);
        }
        self.status_message = format!("Picked ({:.2}, {:.2}) cm", point_cm[0], point_cm[1]);
        self.frame.scene_dirty = true;
        Some(action)
    }

    /// Commit a HUD placement field value on the active 2D sketch panel, synchronizing both
    /// the declarative `GuiFrameEngine` panel state and active workspace command input.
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
        let _ = self
            .shell
            .sketch_panels_mut()
            .commit_hud_field(field_id, value);
        self.status_message = format!("Set {field_id} = {value}");
        self.frame.scene_dirty = true;
        Some(action)
    }

    /// Commit the active 2D sketch panel picks and control values into the active workspace sketch.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.commit_sketch_panel(), Ok(false));
    /// ```
    pub fn commit_sketch_panel(&mut self) -> Result<bool, String> {
        self.commit_sketch_panel_with_mode(false)
    }

    pub(super) fn commit_sketch_panel_with_mode(
        &mut self,
        keep_open: bool,
    ) -> Result<bool, String> {
        let Some(kind) = self.sketch_panels.active_panel() else {
            return Ok(false);
        };
        let picks = self.sketch_panels.picks_cm().to_vec();
        let committed = sketch_panel_commit::execute_sketch_panel_commit(self, kind, &picks)?;
        self.finalize_sketch_panel_commit(kind, keep_open);
        Ok(committed)
    }

    fn finalize_sketch_panel_commit(&mut self, kind: SketchPanelKind, keep_open: bool) {
        let _ = self.sketch_panels.commit(keep_open);
        if kind == SketchPanelKind::Move && !keep_open {
            self.frame.sketch_move = None;
        }
        if keep_open {
            self.shell.sketch_panels_mut().activate(kind);
            self.status_message = kind.viewport_prompt().to_owned();
        } else {
            self.shell.close_sketch_panel();
            self.status_message = "Ready".into();
        }
        self.frame.scene_dirty = true;
    }

    /// Toggle 2D sketch constraint glyph visibility in both the active workspace sketch and renderer.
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
        let _ = self
            .shell
            .sketch_panels_mut()
            .set_constraint_glyphs_visible(visible);
        self.sync_workspace_constraint_glyphs(visible);
        self.frame.scene_dirty = true;
        self.status_message = if visible {
            "Constraint glyphs shown".into()
        } else {
            "Constraint glyphs hidden".into()
        };
        action
    }

    /// Toggle 2D sketch degree-of-freedom glyph visibility in the viewport and mark scene dirty.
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
        let _ = self
            .shell
            .sketch_panels_mut()
            .set_dof_glyphs_visible(visible);
        self.frame.scene_dirty = true;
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
        self.shell.close_sketch_panel();
        self.status_message = "Ready".into();
        self.frame.scene_dirty = true;
        action
    }

    pub(super) fn active_sketch_index(&mut self) -> Option<i64> {
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        let raw = host.call(METHOD_SKETCH_LIST, b"{}").ok()?;
        let listed: oblikovati_api::wire::ListSketchesResult = serde_json::from_slice(&raw).ok()?;
        listed.sketches?.last().map(|s| s.index)
    }

    fn sync_workspace_constraint_glyphs(&mut self, visible: bool) {
        let Some(sketch_index) = self.active_sketch_index() else {
            return;
        };
        let Ok(req) = serde_json::to_vec(&AllConstraintGlyphsVisibilityArgs {
            sketch_index,
            visible,
        }) else {
            return;
        };
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        let _ = host.call(METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY, &req);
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
        let mut child_nodes = build_sketch_control_nodes(kind, self.sketch_panels.hud_fields());
        let (dialog, prompt) = build_sketch_dialog_nodes(kind, &child_nodes);
        if let Some((_, root)) = tree.nodes.first_mut() {
            root.push_child(SKETCH_PANEL_NODE);
        }
        tree.nodes.push((SKETCH_PANEL_NODE, dialog));
        tree.nodes.push((SKETCH_PROMPT_NODE, prompt));
        tree.nodes.append(&mut child_nodes);
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_sketch_dialog_nodes(
    kind: SketchPanelKind,
    child_nodes: &[(accesskit::NodeId, accesskit::Node)],
) -> (accesskit::Node, accesskit::Node) {
    let mut dialog = accesskit::Node::new(accesskit::Role::Dialog);
    dialog.set_label(kind.title());
    dialog.push_child(SKETCH_PROMPT_NODE);
    for (id, _) in child_nodes {
        dialog.push_child(*id);
    }
    let mut prompt = accesskit::Node::new(accesskit::Role::Status);
    prompt.set_label(kind.viewport_prompt());
    (dialog, prompt)
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn build_sketch_control_nodes(
    kind: SketchPanelKind,
    hud_fields: &[oblikovati_gui::SketchHudField],
) -> Vec<(accesskit::NodeId, accesskit::Node)> {
    let mut nodes = Vec::new();
    let mut next_id = SKETCH_CONTROL_BASE_ID;
    append_spec_control_nodes(kind, &mut nodes, &mut next_id);
    append_hud_field_nodes(hud_fields, &mut nodes, &mut next_id);
    push_action_button(&mut nodes, next_id, "OK");
    push_action_button(&mut nodes, next_id + 1, "Cancel");
    nodes
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn append_spec_control_nodes(
    kind: SketchPanelKind,
    nodes: &mut Vec<(accesskit::NodeId, accesskit::Node)>,
    next_id: &mut u64,
) {
    let spec = kind.default_panel_spec(ToolLaunchMode::Create);
    for section in &spec.sections {
        for control in &section.controls {
            nodes.push(accesskit_node_for_control(*next_id, control));
            *next_id += 1;
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn append_hud_field_nodes(
    hud_fields: &[oblikovati_gui::SketchHudField],
    nodes: &mut Vec<(accesskit::NodeId, accesskit::Node)>,
    next_id: &mut u64,
) {
    for field in hud_fields {
        let mut node = accesskit::Node::new(accesskit::Role::TextInput);
        node.set_label(field.label.clone());
        node.set_value(field.value.clone());
        nodes.push((accesskit::NodeId(*next_id), node));
        *next_id += 1;
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn accesskit_node_for_control(
    id: u64,
    control: &PanelControlSpec,
) -> (accesskit::NodeId, accesskit::Node) {
    let (role, label) = match control {
        PanelControlSpec::Toggle { label, .. } => (accesskit::Role::CheckBox, label.as_str()),
        PanelControlSpec::EnumChoice { label, .. } => (accesskit::Role::ComboBox, label.as_str()),
        PanelControlSpec::Selector { label, .. } => (accesskit::Role::Button, label.as_str()),
        PanelControlSpec::QuantityInput { label, .. }
        | PanelControlSpec::TextInput { label, .. } => (accesskit::Role::TextInput, label.as_str()),
        PanelControlSpec::CustomView { label, .. } => {
            (accesskit::Role::GenericContainer, label.as_str())
        }
    };
    let mut node = accesskit::Node::new(role);
    node.set_label(label);
    (accesskit::NodeId(id), node)
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn push_action_button(nodes: &mut Vec<(accesskit::NodeId, accesskit::Node)>, id: u64, label: &str) {
    let mut btn = accesskit::Node::new(accesskit::Role::Button);
    btn.set_label(label);
    nodes.push((accesskit::NodeId(id), btn));
}
