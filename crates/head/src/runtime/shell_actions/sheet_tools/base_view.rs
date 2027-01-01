// SPDX-License-Identifier: GPL-2.0-only
//! Clicks for the panel of a base view (#4434). The view is on the sheet before the user clicks:
//! a click on it picks it up, the next click puts it down, and a click beside it adds a view that
//! is projected from it.

use super::text_editor;
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelValue, ToolLaunchMode, ToolPick};
use oblikovati_foundation::SheetScene;
use oblikovati_gui::{GuiSheetMark, GuiSheetMarkShape};
use oblikovati_workspace::DocumentFiles;

pub(super) const BASE_VIEW: &str = "Drawing.BaseView";
const PLACEMENT: &str = "placement";
/// The size of a direction mark, and its distance from the view.
const ARROW_MM: f64 = 6.0;
const ARROW_GAP_MM: f64 = 4.0;
const DIRECTIONS: [(&str, [f64; 2]); 4] = [
    ("Project Up", [0.0, 1.0]),
    ("Project Right", [1.0, 0.0]),
    ("Project Down", [0.0, -1.0]),
    ("Project Left", [-1.0, 0.0]),
];

type Bounds = [[f64; 2]; 2];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn give_base_view_click(&mut self, at: [f64; 2]) {
        let tool = self.workspace.repl().active_tool();
        let is_new = tool.is_some_and(|tool| tool.launch_mode() == ToolLaunchMode::Create);
        let bounds = self.preview_of_named_view().map(|(_, bounds)| bounds);
        let is_held = std::mem::take(&mut self.frame.sheet_tool.holds_view);
        match bounds {
            Some(bounds) if is_new && !is_held && contains(bounds, at) => {
                self.frame.sheet_tool.holds_view = true;
                self.status_message = "Drawing View: click the new location of the view".into();
            }
            Some(_) if is_new && !is_held => self.give_pick_to_panel(ToolPick::Point2D(at)),
            _ => self.put_base_view(at),
        }
    }

    fn put_base_view(&mut self, at: [f64; 2]) {
        let place = PanelValue::Selection(vec![ToolPick::Point2D(at).field_text()]);
        let step = self.workspace.edit_active_tool_field(PLACEMENT, place);
        self.show_panel_after(step);
    }

    /// The button of the location field picks the view up, as a click on the view does.
    pub(in crate::runtime) fn hold_view_for(&mut self, field: &str) {
        let tool = self.workspace.repl().active_tool();
        let is_base = tool.is_some_and(|tool| tool.command_id() == BASE_VIEW);
        self.frame.sheet_tool.holds_view = is_base && field == PLACEMENT;
    }

    /// The view that the open panel names, as the sheet shows it before OK.
    fn preview_of_named_view(&self) -> Option<(String, Bounds)> {
        let tool = self.workspace.repl().active_tool()?;
        let values = tool.commit_values();
        let Some(PanelValue::Text(name)) = values.get("name") else {
            return None;
        };
        let scene = self.preview_sheet()?;
        let mut views = scene.views.iter();
        views.find(|(view, _)| view == name.trim()).cloned()
    }

    /// The frames around the views that the open panel adds, and the directions of projection.
    pub(super) fn view_marks(&self) -> Vec<GuiSheetMark> {
        let Some(tool) = self.workspace.repl().active_tool() else {
            return self.selected_view_mark().into_iter().collect();
        };
        if text_editor::is_text_command(tool.command_id()) {
            return self.leader_grips(tool);
        }
        if tool.launch_mode() != ToolLaunchMode::Create {
            return self
                .preview_of_named_view()
                .iter()
                .map(preview_mark)
                .collect();
        }
        self.new_view_marks(tool.command_id())
    }

    fn new_view_marks(&self, command_id: &str) -> Vec<GuiSheetMark> {
        let Some((before, after)) = self.active_sheet().zip(self.preview_sheet()) else {
            return Vec::new();
        };
        let mut marks: Vec<_> = added_views(&before, &after).map(preview_mark).collect();
        if command_id == BASE_VIEW
            && let Some((_, bounds)) = self.preview_of_named_view()
        {
            marks.extend(DIRECTIONS.map(|direction| direction_mark(bounds, direction)));
        }
        marks
    }

    fn selected_view_mark(&self) -> Option<GuiSheetMark> {
        let name = self.selected_sheet_view()?;
        let scene = self.active_sheet()?;
        let bounds_mm = scene.views.iter().find(|(view, _)| *view == name)?.1;
        Some(GuiSheetMark {
            name: "Selected View".into(),
            bounds_mm,
            shape: GuiSheetMarkShape::Boundary,
        })
    }

    /// The view that the user selected, while the sheet in front has it.
    pub(in crate::runtime) fn selected_sheet_view(&self) -> Option<String> {
        let name = self.drawing_canvas.selected_view()?;
        let scene = self.active_sheet()?;
        let mut views = scene.views.iter();
        views
            .find(|(view, _)| view == name)
            .map(|(view, _)| view.clone())
    }
}

fn added_views<'a>(
    before: &'a SheetScene,
    after: &'a SheetScene,
) -> impl Iterator<Item = &'a (String, Bounds)> {
    let is_new = |name: &str| !before.views.iter().any(|(known, _)| known == name);
    after.views.iter().filter(move |(name, _)| is_new(name))
}

pub(super) fn preview_mark((_, bounds_mm): &(String, Bounds)) -> GuiSheetMark {
    GuiSheetMark {
        name: "View Preview".into(),
        bounds_mm: *bounds_mm,
        shape: GuiSheetMarkShape::Boundary,
    }
}

/// A triangle beside the middle of one side of the view.
fn direction_mark([min, max]: Bounds, (name, towards): (&str, [f64; 2])) -> GuiSheetMark {
    let center = [0, 1].map(|k| {
        let half = 0.5 * (max[k] - min[k]) + ARROW_GAP_MM + 0.5 * ARROW_MM;
        0.5 * (min[k] + max[k]) + towards[k] * half
    });
    let corner = |side: f64| center.map(|middle| middle + side * 0.5 * ARROW_MM);
    GuiSheetMark {
        name: name.into(),
        bounds_mm: [corner(-1.0), corner(1.0)],
        shape: GuiSheetMarkShape::Direction(towards),
    }
}

pub(super) fn contains([min, max]: Bounds, at: [f64; 2]) -> bool {
    [0, 1].iter().all(|k| (min[*k]..=max[*k]).contains(&at[*k]))
}

#[cfg(test)]
#[path = "base_view_tests.rs"]
mod tests;
