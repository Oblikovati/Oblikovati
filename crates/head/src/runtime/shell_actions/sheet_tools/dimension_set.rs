// SPDX-License-Identifier: GPL-2.0-only
//! The commands of the menu that change a placed dimension or its baseline set (#4434).

use super::{GRIP_MM, SheetToolState, baseline::BaselineRun, pick::SheetPick};
use crate::runtime::{DesktopRuntime, shell_actions::WireRequest};
use oblikovati_api::wire::{DeleteDimensionArgs, METHOD_DRAWING_DIMENSIONS_DELETE};
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiSheetDimensionChange as Change, GuiSheetMark,
    GuiSheetMarkShape, GuiSheetNotice, GuiShellAction, GuiViewportMenuRow as Row,
};
use oblikovati_workspace::DocumentFiles;

/// A click beside the other views gives only a new place.
pub(super) const MOVE_PROMPT: &str = "Select a view, draft view or drawing-sheet sketch";

const COMMANDS: [(&str, Change); 5] = [
    ("Edit Dimension Style", Change::Style),
    ("Edit 1st Arrowhead", Change::FirstArrowhead),
    ("Edit 2nd Arrowhead", Change::SecondArrowhead),
    ("Text", Change::Text),
    ("Move Dimension", Change::Move),
];
const SET_COMMANDS: [(&str, Change); 5] = [
    ("Make Origin", Change::MakeOrigin),
    ("Add Member", Change::AddMember),
    ("Detach Member", Change::DetachMember),
    ("Delete Member", Change::DeleteMember),
    ("Arrange", Change::Arrange),
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn is_in_baseline_set(&self, name: &str) -> bool {
        self.workspace.baseline_layout(name).is_some()
    }

    /// The rows of the menu that change where a dimension is, or its set.
    pub(super) fn dimension_change_rows(&self, drawing: u64, name: &str) -> Vec<Row> {
        let row = |(label, change): (&str, Change)| {
            let dimension = name.to_owned();
            let action = Sheet::ChangeDimension {
                drawing,
                dimension,
                change,
            };
            Row::new(label, GuiShellAction::DrawingSheet(action))
        };
        let mut rows = COMMANDS.map(row).to_vec();
        if self.is_in_baseline_set(name) {
            rows.extend(SET_COMMANDS.map(row));
        }
        rows
    }

    pub(in crate::runtime::shell_actions) fn change_sheet_dimension(
        &mut self,
        name: &str,
        change: Change,
    ) -> Result<(), String> {
        self.dismiss_all_domain_panels(true);
        self.frame.sheet_tool.end();
        match change {
            Change::MakeOrigin | Change::DetachMember | Change::Arrange => {
                self.apply_baseline_change(name, change)
            }
            Change::DeleteMember => self.delete_sheet_dimension(name),
            Change::Style => self.open_style_editor(name),
            Change::Text => self.edit_dimension_text(name),
            Change::FirstArrowhead => self.edit_dimension_arrowhead(name, true),
            Change::SecondArrowhead => self.edit_dimension_arrowhead(name, false),
            Change::AddMember | Change::Move => self.begin_dimension_clicks(name, change),
        }
    }

    fn begin_dimension_clicks(&mut self, name: &str, change: Change) -> Result<(), String> {
        self.start_dimension_clicks(name, change)?;
        self.show_sheet_prompt();
        Ok(())
    }

    fn apply_baseline_change(&mut self, name: &str, change: Change) -> Result<(), String> {
        let changed = match change {
            Change::MakeOrigin => self.workspace.make_baseline_origin(name),
            Change::DetachMember => self.workspace.detach_baseline_member(name),
            _ => self.workspace.arrange_baseline_set(name),
        };
        changed.map_err(|cause| cause.to_string())?;
        self.status_message = "Ready".into();
        self.sync_display_from_workspace().map(drop)
    }

    fn delete_sheet_dimension(&mut self, name: &str) -> Result<(), String> {
        let args = DeleteDimensionArgs { name: name.into() };
        self.run_request(&WireRequest::new(METHOD_DRAWING_DIMENSIONS_DELETE, &args)?)
    }

    fn edit_dimension_arrowhead(&mut self, name: &str, is_first: bool) -> Result<(), String> {
        let opened = self
            .workspace
            .edit_dimension_arrowhead_in_repl(name, is_first);
        let panel = opened.map_err(|cause| cause.to_string())?;
        self.status_message.clone_from(&panel.title);
        self.shell.open_property_panel(panel);
        Ok(())
    }

    /// The next click on the sheet belongs to this change.
    fn start_dimension_clicks(&mut self, name: &str, change: Change) -> Result<(), String> {
        if change == Change::Move {
            self.frame.sheet_tool.moved_dimension = Some(name.to_owned());
            return Ok(());
        }
        let baseline = self.workspace.baseline_layout(name);
        let baseline = baseline.map(|(layout, origin)| BaselineRun::adding(layout, origin));
        let mut ordinate = || {
            let (layout, origin) = self.workspace.ordinate_layout(name)?;
            Some(BaselineRun::adding(layout, origin).of_ordinates())
        };
        let missing = || format!("Add Member: expected a member of a set, got {name:?}");
        let run = baseline.or_else(&mut ordinate).ok_or_else(missing)?;
        self.frame.sheet_tool.baseline = Some(run);
        Ok(())
    }

    /// Put the moved dimension at a click; `false` when no dimension moves.
    pub(super) fn place_moved_dimension(&mut self, pick: &SheetPick) -> bool {
        let Some(name) = self.frame.sheet_tool.moved_dimension.take() else {
            return false;
        };
        let own = self.view_of_dimension(&name);
        if let Some(view) = self
            .view_name(pick)
            .filter(|view| Some(view) != own.as_ref())
        {
            self.move_dimension_to(&name, &view);
            return true;
        }
        let moved = self.workspace.move_dimension(&name, pick.at);
        let moved = moved.map_err(|cause| cause.to_string());
        self.status_message = match moved.and_then(|()| self.sync_display_from_workspace()) {
            Ok(_) => "Ready".into(),
            Err(reason) => reason,
        };
        true
    }

    fn view_name(&self, pick: &SheetPick) -> Option<String> {
        let scene = self.active_sheet()?;
        Some(scene.views[pick.view?].0.clone())
    }

    fn view_of_dimension(&self, name: &str) -> Option<String> {
        self.workspace.view_of_dimension(name).map(str::to_owned)
    }

    /// A view that does not show the measured edges keeps the dimension where it is.
    fn move_dimension_to(&mut self, name: &str, view: &str) {
        let moved = self.workspace.move_dimension_to_view(name, view);
        let moved = moved.map_err(|cause| cause.to_string());
        self.status_message = "Ready".into();
        if let Err(cause) = moved.and_then(|()| self.sync_display_from_workspace()) {
            self.frame.sheet_notice = Some(GuiSheetNotice {
                title: "Move Dimension to New View",
                text: format!(
                    "Valid attachment points could not be found. The dimension stays in its view.\n{cause}"
                ),
                answer: "Cancel",
            });
        }
    }

    /// The lines of the selected dimension and of the one under the pointer, with their sets.
    pub(super) fn highlighted_dimensions(&self) -> Vec<Vec<[f64; 2]>> {
        let tool = &self.frame.sheet_tool;
        let is_idle = tool.step().is_none() && self.workspace.repl().active_tool().is_none();
        let hovered = tool.pointer.filter(|_| is_idle);
        let hovered = hovered.and_then(|at| self.dimension_at(at));
        let selected = tool.selected_dimension.clone().filter(|_| is_idle);
        let mut lines: Vec<Vec<[f64; 2]>> = Vec::new();
        for name in selected.into_iter().chain(hovered) {
            let own = self.workspace.dimension_outlines(&name);
            let new: Vec<_> = own
                .into_iter()
                .filter(|line| !lines.contains(line))
                .collect();
            lines.extend(new);
        }
        lines
    }
}

impl SheetToolState {
    pub(super) fn select_dimension(&mut self, name: Option<String>) {
        self.selected_dimension = name;
    }
}

/// A grip at each end of a highlighted dimension and at the ends of its line.
pub(super) fn grips(lines: &[Vec<[f64; 2]>]) -> impl Iterator<Item = GuiSheetMark> {
    lines.iter().flatten().map(|[x, y]| GuiSheetMark {
        name: "Dimension Grip".into(),
        bounds_mm: [[x - GRIP_MM, y - GRIP_MM], [x + GRIP_MM, y + GRIP_MM]],
        shape: GuiSheetMarkShape::Boundary,
    })
}
