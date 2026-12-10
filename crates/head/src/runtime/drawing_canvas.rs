// SPDX-License-Identifier: GPL-2.0-only
//! Drawing panel lifecycle, sheet-canvas pick routing, and AccessKit panel semantics on
//! [`DesktopRuntime`] (#4301).

use super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DrawingCanvasAction, DrawingPanelKind, DrawingViewHitBox};
use oblikovati_workspace::DocumentFiles;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const DRAWING_PANEL_NODE: accesskit::NodeId = accesskit::NodeId(500);
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
const DRAWING_PROMPT_NODE: accesskit::NodeId = accesskit::NodeId(501);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative Drawing panel in the canonical `GuiFrameEngine` and arm canvas picks.
    pub fn open_drawing_panel(&mut self, kind: DrawingPanelKind, mode: ToolLaunchMode) {
        self.shell.open_property_panel(kind.panel_spec(mode));
        self.drawing_canvas.activate(kind);
        self.status_message = kind.canvas_prompt().to_owned();
    }

    /// Replace the active sheet's view hitboxes for drawing canvas selection and double-click edit.
    pub fn set_drawing_view_hitboxes(&mut self, hitboxes: Vec<DrawingViewHitBox>) {
        self.drawing_canvas.set_view_hitboxes(hitboxes);
    }

    /// Route one sheet-space click or double-click through [`DrawingCanvasInteraction`].
    pub fn handle_drawing_canvas_click(
        &mut self,
        sheet_mm: [f64; 2],
        double_click: bool,
    ) -> Option<DrawingCanvasAction> {
        let action = self.drawing_canvas.handle_click(sheet_mm, double_click)?;
        if let DrawingCanvasAction::EditView { ref view_name } = action {
            self.shell
                .open_property_panel(DrawingPanelKind::BaseView.panel_spec(ToolLaunchMode::Edit {
                    target_id: oblikovati_foundation::FeatureId::new(1).expect("non-zero id"),
                }));
            self.drawing_canvas.activate(DrawingPanelKind::BaseView);
            self.status_message = format!("Editing drawing view {view_name}");
        }
        Some(action)
    }

    /// Dismiss the active declarative Drawing panel and clear transient canvas picks.
    pub fn cancel_drawing_panel(&mut self) -> DrawingCanvasAction {
        self.shell.close_property_panel();
        let action = self.drawing_canvas.cancel();
        self.status_message = "Ready".into();
        action
    }

    /// Return the currently armed declarative Drawing panel kind, if any.
    pub fn active_drawing_panel(&self) -> Option<DrawingPanelKind> {
        self.drawing_canvas.active_panel()
    }

    /// Return the live drawing canvas prompt text, if a drawing panel is active.
    pub fn active_drawing_prompt(&self) -> Option<&'static str> {
        self.drawing_canvas.active_prompt()
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(super) fn append_drawing_accessibility_nodes(
        &self,
        tree: &mut accesskit::TreeUpdate,
        extent: [u32; 2],
    ) {
        let Some(kind) = self.drawing_canvas.active_panel() else {
            return;
        };
        let mut dialog = accesskit::Node::new(accesskit::Role::Dialog);
        dialog.set_label(kind.title());
        dialog.set_bounds(accesskit::Rect::new(
            0.0,
            32.0,
            320.0_f64.min(f64::from(extent[0].max(1))),
            f64::from(extent[1].max(64)),
        ));
        dialog.push_child(DRAWING_PROMPT_NODE);

        let mut prompt = accesskit::Node::new(accesskit::Role::Label);
        prompt.set_value(kind.canvas_prompt());
        prompt.set_bounds(accesskit::Rect::new(8.0, 40.0, 312.0, 64.0));

        if let Some((_, root)) = tree.nodes.first_mut() {
            root.push_child(DRAWING_PANEL_NODE);
        }
        tree.nodes.push((DRAWING_PANEL_NODE, dialog));
        tree.nodes.push((DRAWING_PROMPT_NODE, prompt));
    }
}
