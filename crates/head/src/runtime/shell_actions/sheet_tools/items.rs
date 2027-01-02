// SPDX-License-Identifier: GPL-2.0-only
//! The changes of a view, for example its breaks: the menu of the browser, and the lines that show
//! the user where they are on the sheet (#4434).

use super::view_panels;
use crate::runtime::{DesktopRuntime, shell_actions::unavailable};
use oblikovati_command_core::{InteractiveTool, ToolLaunchMode};
use oblikovati_gui::{GuiDrawingSheetAction as Sheet, GuiSheetMark, GuiSheetMarkShape};
use oblikovati_workspace::DocumentFiles;

pub(super) const BREAK_VIEW: &str = "Drawing.BreakView";

/// The name of a line that the sheet shows.
pub(super) fn line_mark(name: &str, line: &[[f64; 2]]) -> GuiSheetMark {
    let corner = |pick: fn(f64, f64) -> f64| {
        [0, 1].map(|k| line.iter().map(|at| at[k]).reduce(pick).unwrap_or_default())
    };
    GuiSheetMark {
        name: name.into(),
        bounds_mm: [corner(f64::min), corner(f64::max)],
        shape: GuiSheetMarkShape::NameOnly,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime::shell_actions) fn run_item_action(
        &mut self,
        action: &Sheet,
    ) -> Result<(), String> {
        match action {
            Sheet::SelectItem { view, item, .. } => {
                self.frame.sheet_tool.selected_item = Some((view.clone(), item.clone()));
                Ok(())
            }
            Sheet::EditItem { view, item, .. } => self.open_item_editor(view, item),
            Sheet::DeleteItem { view, item, .. } => self.delete_sheet_item(view, item),
            Sheet::ShowCropLines { view, show, .. } => {
                self.workspace
                    .show_crop_lines(view, *show)
                    .map_err(|cause| cause.to_string())?;
                self.sync_display_from_workspace().map(|_| ())
            }
            other => Err(unavailable(other)),
        }
    }

    fn delete_sheet_item(&mut self, view: &str, item: &str) -> Result<(), String> {
        self.workspace
            .delete_sheet_item(view, item)
            .map_err(|cause| cause.to_string())?;
        self.frame.sheet_tool.selected_item = None;
        self.status_message = format!("Deleted {item} of view {view}");
        self.sync_display_from_workspace().map(|_| ())
    }

    /// A sketch of a view opens on the sheet; each other item has a panel.
    fn open_item_editor(&mut self, view: &str, item: &str) -> Result<(), String> {
        let is_sketch = self.is_view_sketch(view, item);
        self.dismiss_all_domain_panels(true);
        if is_sketch {
            self.shell.close_property_panel();
            self.open_view_sketch(view, item, false);
            return Ok(());
        }
        let opened = self.workspace.edit_sheet_item_in_repl(view, item);
        let panel = opened.map_err(|cause| cause.to_string())?;
        self.shell.open_property_panel(panel);
        self.status_message = format!("Editing {item} of view {view}");
        Ok(())
    }

    /// The lines of the change that is selected in the browser, while the sheet has it.
    pub(super) fn selected_item_lines(&self) -> Vec<Vec<[f64; 2]>> {
        let selected = self.frame.sheet_tool.selected_item.as_ref();
        let Some(((view, name), scene)) = selected.zip(self.active_sheet()) else {
            return Vec::new();
        };
        let mut items = scene.items.iter();
        let found = items.find(|item| item.view == *view && item.name == *name);
        found.map(|item| item.marks.clone()).unwrap_or_default()
    }

    /// A new break needs its first or its second end.
    pub(super) fn places_break(&self) -> bool {
        self.broken_view().is_some()
    }

    fn broken_view(&self) -> Option<String> {
        let tool = self.workspace.repl().active_tool()?;
        let is_new =
            tool.command_id() == BREAK_VIEW && tool.launch_mode() == ToolLaunchMode::Create;
        is_new.then(|| view_panels::changed_view(tool as &dyn InteractiveTool))?
    }

    /// The break lines at the first end and at the pointer.
    pub(super) fn break_guide(&self) -> Vec<Vec<[f64; 2]>> {
        let place = self.broken_view().zip(self.active_sheet());
        let corners = place.and_then(|(name, scene)| {
            let mut views = scene.views.iter();
            views
                .find(|(view, _)| *view == name)
                .map(|(_, corners)| *corners)
        });
        let guide = corners.zip(self.frame.sheet_tool.pointer);
        guide.map_or_else(Vec::new, |(corners, at)| {
            self.workspace.break_guide(corners, at)
        })
    }
}
