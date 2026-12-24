// SPDX-License-Identifier: GPL-2.0-only
//! Drawing commands that work with clicks on the sheet (#4399, #4395).
//!
//! A command of [`commands`] selects geometry step by step. A panel command, such as General Table,
//! shows its panel, and a click on the sheet gives the location that the panel needs.

mod base_view;
mod commands;
mod dimension;
mod pick;
mod sheet_menu;
#[cfg(test)]
mod tests;
mod view_panels;
#[cfg(test)]
mod view_panels_tests;

use crate::runtime::DesktopRuntime;
use commands::{GENERAL_DIMENSION, Picked, SheetCommand, command};
use oblikovati_api::wire::DimensionResult;
use oblikovati_command_core::{ToolLaunchMode, ToolPick};
use oblikovati_foundation::SheetInk;
use oblikovati_gui::{GuiSheetPick, GuiSheetTool};
use oblikovati_workspace::DocumentFiles;
use pick::{Need, Shape, SheetPick};
pub(in crate::runtime) use sheet_menu::SheetMenu;

const REACH_PX: f64 = 6.0;
/// The half width of the area for a double-click on the text of a dimension.
const TEXT_REACH_MM: f64 = 6.0;
/// Panels whose last field is a location on the sheet.
const PLACED_PANELS: &[&str] = &[
    "Drawing.AddNote",
    "Drawing.LeaderText",
    "Drawing.GeneralTable",
];

/// The running sheet command with the clicks that it has.
#[derive(Default)]
pub(in crate::runtime) struct SheetToolState {
    /// The drawing in front; a command does not go to another drawing.
    drawing: Option<u64>,
    command: Option<&'static SheetCommand>,
    picks: Vec<SheetPick>,
    /// The point of the sheet under the pointer.
    pointer: Option<[f64; 2]>,
    /// The user picked up the view of the open panel, and the next click puts it down.
    holds_view: bool,
}

impl SheetToolState {
    /// The curves of the sheet changed, thus the selected ones are not valid.
    pub(in crate::runtime) fn forget_picks(&mut self) {
        self.picks.clear();
    }

    pub(in crate::runtime) fn point_at(&mut self, at: [f64; 2]) {
        self.pointer = Some(at);
    }

    pub(in crate::runtime) fn belongs_to(&mut self, drawing: Option<u64>) {
        if self.drawing != drawing {
            *self = Self {
                drawing,
                ..Self::default()
            };
        }
    }

    /// Forget the command and its clicks; `true` when one ran.
    pub(in crate::runtime) fn end(&mut self) -> bool {
        self.picks.clear();
        self.holds_view = false;
        self.command.take().is_some()
    }

    fn step(&self) -> Option<(Need, &'static str)> {
        let steps = self.command?.steps;
        steps.get(self.picks.len()).or(steps.last()).copied()
    }

    /// If a command that takes many clicks has enough of them; `None` when no command runs.
    fn can_finish(&self) -> Option<bool> {
        let command = self.command?;
        Some(command.repeats && self.picks.len() >= command.steps.len())
    }

    fn is_complete(&self) -> bool {
        let Some(command) = self.command.filter(|command| !command.repeats) else {
            return false;
        };
        let last = self.picks.len().checked_sub(1);
        let needed = last.map(|index| (command.steps[index].0, self.picks[index].shape));
        self.picks.len() == command.steps.len()
            || needed == Some((Need::GeometryOrPlace, Shape::Place))
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn start_sheet_command(&mut self, id: &str) -> Result<bool, String> {
        let Some(command) = command(id) else {
            return Ok(false);
        };
        if self.workspace.active_drawing_views().is_none() {
            return Err(format!("{id}: expected a drawing in front"));
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.sheet_tool.command = Some(command);
        self.show_sheet_prompt();
        Ok(true)
    }

    fn show_sheet_prompt(&mut self) {
        if let Some((_, prompt)) = self.frame.sheet_tool.step() {
            self.status_message = prompt.to_owned();
        }
    }

    /// End the sheet command; `false` when none runs or when its panel is open.
    pub(in crate::runtime) fn end_sheet_command(&mut self) -> bool {
        if self.workspace.repl().active_tool().is_some() {
            return false;
        }
        let ended = self.frame.sheet_tool.end();
        if ended {
            self.status_message = "Ready".into();
        }
        ended
    }

    /// Enter finishes a command that takes many points.
    pub(in crate::runtime) fn finish_sheet_points(&mut self) -> bool {
        let tool = &self.frame.sheet_tool;
        let Some(command) = tool.command.filter(|command| command.repeats) else {
            return false;
        };
        if tool.picks.len() < command.steps.len() {
            let (id, needed) = (command.id, command.steps.len());
            let got = tool.picks.len();
            self.status_message = format!("{id}: expected at least {needed} points, got {got}");
            return true;
        }
        self.finish_sheet_command(command);
        true
    }

    /// Give a click to the running command or to the open panel.
    pub(in crate::runtime) fn give_sheet_click(&mut self, click: &GuiSheetPick) -> bool {
        let at = click.sheet_mm;
        let panel = self
            .workspace
            .repl()
            .active_tool()
            .map(|tool| (tool.command_id().to_owned(), tool.launch_mode()));
        let (panel, mode) = panel.unzip();
        match panel.as_deref() {
            // The panel of a table that is on the sheet needs no location.
            Some("Drawing.GeneralTable") if mode != Some(ToolLaunchMode::Create) => {
                self.status_message = "Edit Table: press OK or Cancel first".into();
                return true;
            }
            Some(GENERAL_DIMENSION) => {
                self.status_message = "Edit Dimension: press OK or Cancel first".into();
                return true;
            }
            Some(id) if view_panels::is_view_panel(id) => {
                self.give_view_panel_click(click);
                return true;
            }
            Some(id) if PLACED_PANELS.contains(&id) => {
                self.place_panel_item(at);
                return true;
            }
            _ => {}
        }
        if let Some((need, prompt)) = self.frame.sheet_tool.step() {
            self.give_sheet_pick(click, need, prompt);
            return true;
        }
        click.double_click && (self.edit_dimension_at(at) || self.edit_table_at(at))
    }

    fn place_panel_item(&mut self, at: [f64; 2]) {
        let step = self
            .workspace
            .repl_mut()
            .apply_viewport_pick(ToolPick::Point2D(at));
        self.record_field_edit_feedback(step.error, step.prompt);
        let tool = self.workspace.repl().active_tool();
        if let Some(spec) = tool.map(|tool| tool.panel_spec()) {
            let is_ready = spec.is_valid();
            self.shell.update_property_panel(spec);
            if is_ready {
                self.commit_panel_tool(false);
            }
        }
    }

    /// OK in a panel that has no location yet asks for the location.
    pub(in crate::runtime) fn ask_for_sheet_location(&mut self) -> bool {
        let tool = self.workspace.repl().active_tool();
        let waiting = tool.filter(|tool| {
            let id = tool.command_id();
            let takes_clicks = PLACED_PANELS.contains(&id) || view_panels::is_view_panel(id);
            takes_clicks && view_panels::waits_for_click(&tool.panel_spec())
        });
        let Some(prompt) = waiting.map(view_panels::missing_click) else {
            return false;
        };
        self.status_message = prompt;
        true
    }

    fn give_sheet_pick(&mut self, click: &GuiSheetPick, need: Need, prompt: &str) {
        let reach = REACH_PX * click.mm_per_pixel;
        let scene = self.active_sheet();
        let found = scene.and_then(|scene| pick::find(&scene, need, click.sheet_mm, reach));
        let Some(found) = found else {
            self.status_message = format!("{prompt}: nothing to select at this point");
            return;
        };
        self.frame.sheet_tool.picks.push(found);
        match self.frame.sheet_tool.command {
            Some(command) if self.frame.sheet_tool.is_complete() => {
                self.finish_sheet_command(command);
            }
            _ => self.show_sheet_prompt(),
        }
    }

    fn finish_sheet_command(&mut self, command: &'static SheetCommand) {
        let done = self.run_sheet_command(command);
        self.frame.sheet_tool.forget_picks();
        if done.is_ok() && !command.stays {
            self.frame.sheet_tool.end();
        }
        match done {
            Err(reason) => self.status_message = reason,
            Ok(()) if self.frame.sheet_tool.command.is_some() => self.show_sheet_prompt(),
            Ok(()) => self.status_message = format!("{}: done", command.id),
        }
    }

    fn run_sheet_command(&mut self, command: &SheetCommand) -> Result<(), String> {
        let scene = self.active_sheet();
        let scene = scene.ok_or("expected a sheet in the window")?;
        let picks = &self.frame.sheet_tool.picks;
        let request = (command.request)(&Picked {
            scene: &scene,
            picks,
        })?;
        let reply = self.request_reply(&request)?;
        self.sync_display_from_workspace()?;
        if command.id == GENERAL_DIMENSION {
            let added: DimensionResult = serde_json::from_slice(&reply)
                .map_err(|cause| format!("{}: expected a dimension: {cause}", request.method))?;
            self.open_dimension_editor(&added.dimension.name)?;
        }
        Ok(())
    }

    fn open_dimension_editor(&mut self, name: &str) -> Result<(), String> {
        let spec = self.workspace.edit_dimension_in_repl(name);
        self.shell
            .open_property_panel(spec.map_err(|cause| cause.to_string())?);
        Ok(())
    }

    fn edit_dimension_at(&mut self, at: [f64; 2]) -> bool {
        let scene = self.active_sheet();
        let texts = scene.iter().flat_map(|scene| &scene.dimensions);
        let near = texts.map(|(name, text)| (pick::distance(*text, at), name));
        let nearest = near.min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, name)) = nearest.filter(|(gap, _)| *gap <= TEXT_REACH_MM) else {
            return false;
        };
        if let Err(reason) = self.open_dimension_editor(name) {
            self.status_message = reason;
        }
        true
    }

    fn edit_table_at(&mut self, at: [f64; 2]) -> bool {
        match self.workspace.edit_table_in_repl(at) {
            Ok(Some(spec)) => self.shell.open_property_panel(spec),
            Ok(None) => return false,
            Err(reason) => self.status_message = reason.to_string(),
        }
        true
    }

    /// The selected geometry, and the dimension as it would be at the pointer.
    pub(in crate::runtime) fn shown_sheet_tool(&self) -> GuiSheetTool {
        let picks = &self.frame.sheet_tool.picks;
        let mut lines: Vec<Vec<[f64; 2]>> = picks.iter().filter_map(selected_line).collect();
        lines.extend(self.dimension_ghost());
        lines.extend(self.panel_marks());
        let lines = lines.into_iter().map(|line| (SheetInk::Dimension, line));
        GuiSheetTool {
            preview: lines.collect(),
            follows_pointer: self.runs_general_dimension(),
            marks: self.view_marks(),
        }
    }

    fn runs_general_dimension(&self) -> bool {
        let running = self.frame.sheet_tool.command;
        running.is_some_and(|command| command.id == GENERAL_DIMENSION)
    }

    fn dimension_ghost(&self) -> Option<Vec<[f64; 2]>> {
        let tool = &self.frame.sheet_tool;
        let location = tool.pointer.filter(|_| self.runs_general_dimension())?;
        let planned = dimension::plan(&tool.picks, location).ok()?;
        Some(dimension::ghost(planned, location))
    }
}

fn selected_line(pick: &SheetPick) -> Option<Vec<[f64; 2]>> {
    match pick.shape {
        Shape::Line(line) => Some(line.to_vec()),
        _ => None,
    }
}
