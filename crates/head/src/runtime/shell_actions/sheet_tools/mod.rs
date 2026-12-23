// SPDX-License-Identifier: GPL-2.0-only
//! Drawing commands that work with clicks on the sheet (#4399, #4395).
//!
//! A command of [`commands`] selects geometry step by step. A panel command, such as General Table,
//! shows its panel, and a click on the sheet gives the location that the panel needs.

mod commands;
mod dimension;
mod pick;
#[cfg(test)]
mod tests;

use crate::runtime::DesktopRuntime;
use commands::{GENERAL_DIMENSION, Picked, SheetCommand, command};
use oblikovati_api::wire::DimensionResult;
use oblikovati_command_core::ToolPick;
use oblikovati_foundation::SheetInk;
use oblikovati_workspace::DocumentFiles;
use pick::{Need, Shape, SheetPick};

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
    command: Option<&'static SheetCommand>,
    picks: Vec<SheetPick>,
}

impl SheetToolState {
    /// The curves of the sheet changed, thus the selected ones are not valid.
    pub(in crate::runtime) fn forget_picks(&mut self) {
        self.picks.clear();
    }

    fn step(&self) -> Option<(Need, &'static str)> {
        let steps = self.command?.steps;
        steps.get(self.picks.len()).or(steps.last()).copied()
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
        let ended = std::mem::take(&mut self.frame.sheet_tool);
        if ended.command.is_some() {
            self.status_message = "Ready".into();
        }
        ended.command.is_some()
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
    pub(in crate::runtime) fn give_sheet_click(&mut self, at: [f64; 2], is_double: bool) -> bool {
        let panel = self
            .workspace
            .repl()
            .active_tool()
            .map(|tool| tool.command_id().to_owned());
        match panel.as_deref() {
            Some(GENERAL_DIMENSION) => {
                self.status_message = "Edit Dimension: press OK or Cancel first".into();
                return true;
            }
            Some(id) if PLACED_PANELS.contains(&id) => {
                self.place_panel_item(at);
                return true;
            }
            _ => {}
        }
        if let Some((need, prompt)) = self.frame.sheet_tool.step() {
            self.give_sheet_pick(at, need, prompt);
            return true;
        }
        is_double && self.edit_dimension_at(at)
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
            PLACED_PANELS.contains(&tool.command_id()) && !tool.panel_spec().is_valid()
        });
        let Some(prompt) = waiting.map(|tool| tool.prompt().to_owned()) else {
            return false;
        };
        self.status_message = prompt;
        true
    }

    fn give_sheet_pick(&mut self, at: [f64; 2], need: Need, prompt: &str) {
        let Some(found) = self.sheet_pick(at, need) else {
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

    fn sheet_pick(&self, at: [f64; 2], need: Need) -> Option<SheetPick> {
        let reach = self.sheet_placement()?.length_mm(REACH_PX);
        pick::find(self.frame.sheet.as_ref()?, need, at, reach)
    }

    fn finish_sheet_command(&mut self, command: &'static SheetCommand) {
        let done = self.run_sheet_command(command);
        self.frame.sheet_tool.forget_picks();
        if done.is_ok() && !command.stays {
            self.frame.sheet_tool = SheetToolState::default();
        }
        match done {
            Err(reason) => self.status_message = reason,
            Ok(()) if self.frame.sheet_tool.command.is_some() => self.show_sheet_prompt(),
            Ok(()) => self.status_message = format!("{}: done", command.id),
        }
    }

    fn run_sheet_command(&mut self, command: &SheetCommand) -> Result<(), String> {
        let scene = self.frame.sheet.clone();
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
        let scene = self.frame.sheet.clone();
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

    /// The selected geometry, and the dimension as it would be at the pointer.
    pub(in crate::runtime) fn sheet_preview(&self) -> Vec<(SheetInk, Vec<[f64; 2]>)> {
        let picks = &self.frame.sheet_tool.picks;
        let mut lines: Vec<Vec<[f64; 2]>> = picks.iter().filter_map(selected_line).collect();
        lines.extend(self.dimension_ghost());
        lines
            .into_iter()
            .map(|line| (SheetInk::Dimension, line))
            .collect()
    }

    fn dimension_ghost(&self) -> Option<Vec<[f64; 2]>> {
        let tool = &self.frame.sheet_tool;
        tool.command
            .filter(|command| command.id == GENERAL_DIMENSION)?;
        let location = self.sheet_placement()?.sheet_mm(self.sketch_cursor()?);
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
