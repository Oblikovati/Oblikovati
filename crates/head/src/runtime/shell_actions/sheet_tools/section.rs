// SPDX-License-Identifier: GPL-2.0-only
//! The cutting line of a section: the clicks that draw it, and the menus of a line and of the fence
//! of a detail that are on the sheet (#4434).
//!
//! A new section has no panel until its line is complete, thus the panel does not cover the parent.

use super::{
    pick::{self, Need},
    sheet_menu::SheetMenu,
    view_panels::{self, points_of},
};
use crate::runtime::{DesktopRuntime, shell_actions::unavailable};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode, ToolPick};
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiSheetPick, GuiShellAction, GuiViewportMenuRow as Row,
};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};
use std::collections::BTreeMap;

pub(super) const SECTION_VIEW: &str = "Drawing.SectionView";
const BENDS: &str = "bends";
/// The distance between the parent and the first position of the section.
const START_GAP_MM: f64 = 20.0;

type Point = [f64; 2];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The user draws the line of a new section. The section has a location when the line is done.
    pub(super) fn draws_section_line(&self) -> bool {
        let tool = self.workspace.repl().active_tool();
        tool.is_some_and(|tool| {
            tool.command_id() == SECTION_VIEW
                && tool.launch_mode() == ToolLaunchMode::Create
                && points_of(&tool.commit_values(), "location").is_empty()
        })
    }

    /// A click after the first two points bends the line; `false` when it has less points.
    pub(super) fn bend_section_line(&mut self, click: &GuiSheetPick) -> bool {
        if !self.draws_section_line() {
            return false;
        }
        let tool = self.workspace.repl().active_tool();
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        if ends_of(&values).is_none() {
            return false;
        }
        let reach = super::REACH_PX * click.mm_per_pixel;
        let scene = self.active_sheet();
        let near = scene.and_then(|scene| pick::find(&scene, Need::Point, click.sheet_mm, reach));
        let at = near.map_or(click.sheet_mm, |pick| pick.at);
        let mut bends = bends_of(&values);
        bends.push(at);
        let text: Vec<_> = bends.iter().map(|[x, y]| format!("{x},{y}")).collect();
        if let Err(reason) = self.give_text_field(BENDS, PanelValue::Text(text.join(";"))) {
            self.status_message = reason;
        }
        true
    }

    /// Continue ends the line and opens the panel with a preview beside the parent; `false` when
    /// no line is drawn.
    pub(super) fn finish_section_line(&mut self) -> bool {
        if !self.draws_section_line() {
            return false;
        }
        let Some(place) = self.first_section_place() else {
            self.status_message = "Section line: expected two points, got less".into();
            return true;
        };
        self.give_pick_to_panel(ToolPick::Point2D(place));
        let tool = self.workspace.repl().active_tool();
        if let Some(spec) = tool.map(|tool| tool.panel_spec()) {
            self.open_tool_panel(spec);
        }
        true
    }

    fn first_section_place(&self) -> Option<Point> {
        let tool = self.workspace.repl().active_tool()?;
        let values = tool.commit_values();
        let ends = ends_of(&values)?;
        let scene = self.active_sheet()?;
        let bounds = view_panels::parent_bounds(&values, &scene)?;
        beside(ends, bounds)
    }

    /// The menu of the cutting line or of the fence under the pointer.
    pub(super) fn callout_menu(&self, click: &GuiSheetPick) -> Option<SheetMenu> {
        self.section_line_menu(click)
            .or_else(|| self.detail_fence_menu(click))
    }

    fn detail_fence_menu(&self, click: &GuiSheetPick) -> Option<SheetMenu> {
        let reach = super::REACH_PX * click.mm_per_pixel;
        let view = self.workspace.detail_fence_near(click.sheet_mm, reach)?;
        let edit = Sheet::EditDetail {
            drawing: click.drawing,
            view: view.to_owned(),
        };
        let edit = GuiShellAction::DrawingSheet(edit);
        Some((Vec::new(), vec![Row::new("Edit Detail Properties", edit)]))
    }

    fn section_line_menu(&self, click: &GuiSheetPick) -> Option<SheetMenu> {
        let reach = super::REACH_PX * click.mm_per_pixel;
        let found = self.workspace.section_line_near(click.sheet_mm, reach);
        let (view, is_entire) = found?;
        Some((Vec::new(), line_rows(click.drawing, view, is_entire)))
    }

    pub(in crate::runtime::shell_actions) fn run_section_action(
        &mut self,
        action: &Sheet,
    ) -> Result<(), String> {
        let (Sheet::ReverseSection { drawing, .. }
        | Sheet::ShowSectionLine { drawing, .. }
        | Sheet::EditSection { drawing, .. }
        | Sheet::EditSectionLine { drawing, .. }
        | Sheet::EditDetail { drawing, .. }
        | Sheet::EditSectionArrow { drawing, .. }) = action
        else {
            return Err(unavailable(action));
        };
        self.require_active(*drawing)?;
        self.change_section(action)
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(|_| ())
    }

    fn change_section(&mut self, action: &Sheet) -> Result<(), WorkspaceError> {
        self.dismiss_all_domain_panels(true);
        let panel = match action {
            Sheet::ReverseSection { view, .. } => {
                self.workspace.reverse_section(view)?;
                self.status_message = format!("Reversed section {view}");
                return Ok(());
            }
            Sheet::ShowSectionLine { view, entire, .. } => {
                self.workspace.show_section_line(view, *entire)?;
                self.status_message = format!("Changed the line of section {view}");
                return Ok(());
            }
            Sheet::EditSectionLine { view, .. } => return self.open_section_line(view),
            Sheet::EditSection { view, .. } => self.workspace.edit_section_in_repl(view)?,
            Sheet::EditDetail { view, .. } => self.workspace.edit_detail_in_repl(view)?,
            Sheet::EditSectionArrow { view, is_first, .. } => {
                self.workspace.edit_arrowhead_in_repl(view, *is_first)?
            }
            _ => return Ok(()),
        };
        self.status_message.clone_from(&panel.title);
        self.shell.open_property_panel(panel);
        Ok(())
    }
}

/// What the user does next with the line of a new section.
pub(super) fn prompt(tool: &dyn InteractiveTool) -> &'static str {
    let values = tool.commit_values();
    if view_panels::parent_name(&values).is_none() {
        return "Select a view or view sketch";
    }
    if ends_of(&values).is_none() {
        return "Select the section line endpoints";
    }
    if points_of(&values, "location").is_empty() {
        return "Select additional points or right-click and choose Continue";
    }
    "Select view location"
}

pub(super) fn ends_of(values: &BTreeMap<String, PanelValue>) -> Option<[Point; 2]> {
    let end = |field| points_of(values, field).first().copied();
    Some([end("start")?, end("end")?])
}

/// The points of the line after its first two.
pub(super) fn bends_of(values: &BTreeMap<String, PanelValue>) -> Vec<Point> {
    let Some(PanelValue::Text(text)) = values.get(BENDS) else {
        return Vec::new();
    };
    let points = text.split(';').filter_map(|point| {
        let (x, y) = point.split_once(',')?;
        Some([x.parse().ok()?, y.parse().ok()?])
    });
    points.collect()
}

/// The middle of the new view: square to the first leg, and to the right of the parent or above it.
fn beside([a, b]: [Point; 2], [low, high]: [Point; 2]) -> Option<Point> {
    let leg = [b[0] - a[0], b[1] - a[1]];
    let length = leg[0].hypot(leg[1]);
    if length <= f64::MIN_POSITIVE {
        return None;
    }
    let square = [leg[1] / length, -leg[0] / length];
    let is_left = square[0] < 0.0 || (square[0] == 0.0 && square[1] < 0.0);
    let size = [0, 1].map(|k| high[k] - low[k]);
    let gap = size[0].hypot(size[1]) + START_GAP_MM;
    let gap = if is_left { -gap } else { gap };
    Some([0, 1].map(|k| 0.5 * (low[k] + high[k]) + gap * square[k]))
}

fn line_rows(drawing: u64, view: &str, is_entire: bool) -> Vec<Row> {
    let row = |label: &str, action: Sheet| Row::new(label, GuiShellAction::DrawingSheet(action));
    let view = || view.to_owned();
    let arrow = |label: &str, is_first| {
        let view = view();
        row(
            label,
            Sheet::EditSectionArrow {
                drawing,
                view,
                is_first,
            },
        )
    };
    let line = Sheet::EditSectionLine {
        drawing,
        view: view(),
    };
    let properties = Sheet::EditSection {
        drawing,
        view: view(),
    };
    let entire = Sheet::ShowSectionLine {
        drawing,
        view: view(),
        entire: !is_entire,
    };
    let reverse = Sheet::ReverseSection {
        drawing,
        view: view(),
    };
    vec![
        row("Edit", line),
        row("Reverse Direction", reverse),
        row("Edit Section Properties", properties),
        Row {
            checked: is_entire,
            ..row("Show Entire Line", entire)
        },
        arrow("Edit 1st Arrowhead", true),
        arrow("Edit 2nd Arrowhead", false),
    ]
}

#[cfg(test)]
mod tests {
    use super::beside;

    #[test]
    fn a_new_section_starts_to_the_right_or_above() {
        // The diagonal of the parent is 50 mm.
        let bounds = [[0.0, 0.0], [30.0, 40.0]];
        let up = [[15.0, -5.0], [15.0, 45.0]];
        let level = [[-5.0, 20.0], [35.0, 20.0]];
        for line in [up, [up[1], up[0]]] {
            assert_eq!(beside(line, bounds), Some([85.0, 20.0]));
        }
        for line in [level, [level[1], level[0]]] {
            assert_eq!(beside(line, bounds), Some([15.0, 90.0]));
        }
        assert_eq!(beside([[1.0; 2]; 2], bounds), None);
    }
}
