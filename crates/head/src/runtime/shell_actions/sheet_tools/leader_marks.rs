// SPDX-License-Identifier: GPL-2.0-only
//! The points and the preview of a leader that the user places or edits (#4434).

use super::{GRIP_MM, text_editor, view_panels};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{DeleteAnnotationArgs, METHOD_DRAWING_ANNOTATIONS_DELETE};
use oblikovati_command_core::{InteractiveTool, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_gui::{GuiSheetMark, GuiSheetMarkShape};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};

/// The arrow of the preview of a leader, and half its width as a part of its length.
const ARROW_MM: f64 = 3.0;
const ARROW_SLOPE: f64 = 0.25;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the window for the arrowhead of a leader text.
    pub(in crate::runtime::shell_actions) fn edit_leader_arrow(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        self.dismiss_all_domain_panels(true);
        let opened = self.workspace.edit_leader_arrowhead_in_repl(name);
        self.show_text_window(opened)
    }

    /// Open the window for the notation of the values in a note or in a leader text.
    pub(in crate::runtime::shell_actions) fn edit_unit_attributes(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        self.dismiss_all_domain_panels(true);
        let opened = self.workspace.edit_unit_attributes_in_repl(name);
        self.show_text_window(opened)
    }

    fn show_text_window(
        &mut self,
        opened: Result<PropertyPanelSpec, WorkspaceError>,
    ) -> Result<(), String> {
        let panel = opened.map_err(|cause| cause.to_string())?;
        self.status_message.clone_from(&panel.title);
        self.shell.open_property_panel(panel);
        Ok(())
    }

    pub(in crate::runtime::shell_actions) fn delete_sheet_text(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        let args = DeleteAnnotationArgs { name: name.into() };
        self.frame.sheet_tool.selected_text.clear();
        self.run_wire_change(METHOD_DRAWING_ANNOTATIONS_DELETE, &args)
    }

    /// The points of the leader text that the user edits.
    pub(super) fn leader_grips(&self, tool: &dyn InteractiveTool) -> Vec<GuiSheetMark> {
        if tool.launch_mode() == ToolLaunchMode::Create {
            return Vec::new();
        }
        let points = view_panels::points_of(&tool.commit_values(), "points");
        let grips = points.iter().map(|[x, y]| GuiSheetMark {
            name: "Leader Grip".into(),
            bounds_mm: [[x - GRIP_MM, y - GRIP_MM], [x + GRIP_MM, y + GRIP_MM]],
            shape: GuiSheetMarkShape::Boundary,
        });
        grips.collect()
    }

    /// The points of a leader that has no text yet; the drawing cannot show such a leader.
    pub(super) fn leader_ghost(&self) -> Vec<Vec<[f64; 2]>> {
        let tool = self.workspace.repl().active_tool();
        let tool = tool.filter(|tool| tool.command_id() == text_editor::LEADER);
        let Some(tool) = tool.filter(|tool| !tool.panel_spec().is_valid()) else {
            return Vec::new();
        };
        let points = view_panels::points_of(&tool.commit_values(), "points");
        let Some([tip, next]) = points.first_chunk() else {
            return Vec::new();
        };
        vec![arrow(*tip, *next), points]
    }
}

/// The two short lines at the tip of a leader.
fn arrow(tip: [f64; 2], from: [f64; 2]) -> Vec<[f64; 2]> {
    let along = [0, 1].map(|k| from[k] - tip[k]);
    let length = along[0].hypot(along[1]);
    if length <= f64::MIN_POSITIVE {
        return vec![tip];
    }
    let along = along.map(|part| part / length * ARROW_MM);
    let side = |by: f64| {
        [
            tip[0] + along[0] - by * along[1],
            tip[1] + along[1] + by * along[0],
        ]
    };
    vec![side(ARROW_SLOPE), tip, side(-ARROW_SLOPE)]
}
