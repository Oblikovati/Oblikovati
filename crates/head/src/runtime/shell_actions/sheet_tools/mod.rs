// SPDX-License-Identifier: GPL-2.0-only
//! Drawing commands that work with clicks on the sheet (#4399, #4395).
//!
//! A command of [`commands`] selects geometry step by step. A panel command, such as General Table,
//! shows its panel, and a click on the sheet gives the location that the panel needs.

mod auxiliary;
mod base_view;
mod baseline;
#[cfg(test)]
mod baseline_tests;
mod commands;
mod dimension;
mod dimension_menu;
#[cfg(test)]
mod dimension_menu_tests;
mod dimension_set;
#[cfg(test)]
mod dimension_set_tests;
mod dimension_type;
mod items;
mod leader_marks;
mod ordinate;
mod pick;
mod section;
mod sheet_menu;
mod sketch_use;
mod style_editor;
#[cfg(test)]
mod style_editor_tests;
#[cfg(test)]
mod tests;
pub(in crate::runtime) mod text_editor;
mod view_panels;
#[cfg(test)]
mod view_panels_tests;
mod view_sketch;
#[cfg(test)]
mod view_sketch_tests;

use crate::runtime::DesktopRuntime;
use commands::{GENERAL_DIMENSION, Picked, SheetCommand, command};
use oblikovati_api::wire::DimensionResult;
use oblikovati_command_core::{ToolLaunchMode, ToolPick};
use oblikovati_foundation::SheetInk;
use oblikovati_gui::{GuiSheetDrag, GuiSheetPick, GuiSheetTool};
use oblikovati_workspace::DocumentFiles;
use pick::{Need, Shape, SheetPick};
pub(in crate::runtime) use sheet_menu::SheetMenu;

const REACH_PX: f64 = 6.0;
/// The half width of the area for a double-click on the text of a dimension.
const TEXT_REACH_MM: f64 = 6.0;
/// Half the side of the grip of a point.
const GRIP_MM: f64 = 0.8;
/// Panels whose last field is a location on the sheet.
const PLACED_PANELS: &[&str] = &[
    text_editor::NOTE,
    text_editor::LEADER,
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
    /// The name of the note with the grips; empty when no note is selected.
    selected_text: String,
    /// The view and the name of the change that the user selected in the browser.
    selected_item: Option<(String, String)>,
    sketch: view_sketch::ViewSketch,
    baseline: Option<baseline::BaselineRun>,
    selected_dimension: Option<String>,
    /// The next click is the new place of this dimension.
    moved_dimension: Option<String>,
    dimension_options: dimension_type::DimensionOptions,
    style_editing: Option<style_editor::StyleEditing>,
    /// The user picked up the view of the open panel, and the next click puts it down.
    holds_view: bool,
    /// How many times the user asked for the full sheet.
    pub(in crate::runtime) fits: u32,
    /// How many times the user asked for the earlier view of the sheet.
    pub(in crate::runtime) returns: u32,
    /// Pan or Zoom has the left button until it ends.
    pub(in crate::runtime) drag: Option<GuiSheetDrag>,
}

impl SheetToolState {
    /// The curves of the sheet changed, thus the selected ones are not valid.
    pub(in crate::runtime) fn forget_picks(&mut self) {
        self.picks.clear();
        self.dimension_options.forget_type();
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
        self.forget_picks();
        self.holds_view = false;
        self.drag = None;
        self.selected_text.clear();
        self.selected_dimension = None;
        let had_baseline = self.baseline.take().is_some();
        let had_move = self.moved_dimension.take().is_some();
        self.command.take().is_some() || had_baseline || had_move
    }

    fn step(&self) -> Option<(Need, &'static str)> {
        if let Some(run) = &self.baseline {
            return Some(run.step());
        }
        if self.moved_dimension.is_some() {
            return Some((Need::ViewOrPlace, dimension_set::MOVE_PROMPT));
        }
        let command = self.command?;
        let own = self.dimension_options.step(self.picks.len());
        if let Some(step) = own.filter(|_| command.id == GENERAL_DIMENSION) {
            return Some(step);
        }
        let steps = command.steps;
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
        if self.run_view_sketch_command(id)? {
            return Ok(true);
        }
        let baseline = baseline::BaselineRun::of_command(id);
        let command = command(id);
        if baseline.is_none() && command.is_none() {
            return Ok(false);
        }
        if self.workspace.active_drawing_views().is_none() {
            return Err(format!("{id}: expected a drawing in front"));
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        if id == commands::ALIGN_VIEW && self.open_alignment_menu()? {
            return Ok(true);
        }
        self.close_view_sketch();
        self.frame.sheet_tool.forget_picks();
        self.frame.sheet_tool.drag = None;
        (
            self.frame.sheet_tool.command,
            self.frame.sheet_tool.baseline,
        ) = (command, baseline);
        if id == commands::CROP_VIEW && self.crop_selected()? {
            return Ok(true);
        }
        self.show_sheet_prompt();
        Ok(true)
    }

    pub(in crate::runtime) fn show_sheet_prompt(&mut self) {
        if let Some((_, prompt)) = self.frame.sheet_tool.step() {
            self.status_message = prompt.to_owned();
        }
    }

    /// End the sheet command; `false` when none runs or when its panel is open.
    pub(in crate::runtime) fn end_sheet_command(&mut self) -> bool {
        if self.workspace.repl().active_tool().is_some() {
            return false;
        }
        if self.end_sketch_shape() {
            return true;
        }
        let ended = self.frame.sheet_tool.end();
        if ended {
            self.status_message = "Ready".into();
        }
        ended
    }

    /// Enter finishes a command that takes many points.
    pub(in crate::runtime) fn finish_sheet_points(&mut self) -> bool {
        if self.finish_section_line() || self.finish_baseline() {
            return true;
        }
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
        if self.give_view_sketch_click(click) || self.crop_with_clicked_sketch(click) {
            return true;
        }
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
        self.frame.sheet_tool.selected_text = self.text_under(click).unwrap_or_default();
        let dimension = self.dimension_at(at);
        self.frame.sheet_tool.select_dimension(dimension);
        click.double_click
            && (self.edit_dimension_at(at) || self.edit_text_at(click) || self.edit_table_at(at))
    }

    /// The name of the note or of the leader text under the pointer.
    fn text_under(&self, click: &GuiSheetPick) -> Option<String> {
        let scene = self.active_sheet()?;
        let text = click.text.and_then(|index| scene.texts.get(index));
        let text = text.filter(|text| !text.item.is_empty());
        if let Some(text) = text {
            return Some(text.item.clone());
        }
        let reach = REACH_PX * click.mm_per_pixel;
        let leader = self.workspace.leader_text_near(click.sheet_mm, reach);
        leader.map(str::to_owned)
    }

    fn edit_text_at(&mut self, click: &GuiSheetPick) -> bool {
        let Some(name) = self.text_under(click) else {
            return false;
        };
        if let Err(reason) = self.edit_sheet_text(&name) {
            self.status_message = reason;
        }
        true
    }

    fn place_panel_item(&mut self, at: [f64; 2]) {
        let step = self
            .workspace
            .repl_mut()
            .apply_viewport_pick(ToolPick::Point2D(at));
        self.record_field_edit_feedback(step.error, step.prompt);
        let tool = self.workspace.repl().active_tool();
        if let Some(id) = tool.map(|tool| tool.command_id())
            && text_editor::is_text_command(id)
        {
            // A leader takes more points until the user selects Continue.
            if id == text_editor::NOTE {
                self.open_text_editor();
            }
            return;
        }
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
        let found = scene.and_then(|scene| {
            let snaps = self.frame.sheet_tool.dimension_options.snaps;
            pick::find_with(&scene, need, (click.sheet_mm, reach), snaps)
        });
        let Some(found) = found else {
            self.status_message = format!("{prompt}: nothing to select at this point");
            return;
        };
        if self.place_moved_dimension(&found)
            || self.give_baseline_pick(found)
            || self.refuses_dimension_pick(&found)
        {
            return;
        }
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
        let direction = self.frame.sheet_tool.dimension_options.direction(picks);
        let request = (command.request)(&Picked {
            scene: &scene,
            picks,
            direction,
        })?;
        let reply = self.request_reply(&request)?;
        self.sync_display_from_workspace()?;
        if command.id != GENERAL_DIMENSION {
            return Ok(());
        }
        let added: DimensionResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{}: expected a dimension: {cause}", request.method))?;
        self.turn_new_arrowheads(&added.dimension.name)?;
        if self.frame.places_dimension_only {
            return Ok(());
        }
        self.open_dimension_editor(&added.dimension.name)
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
        let mut lines: Vec<Vec<[f64; 2]>> = Vec::new();
        lines.extend(self.dimension_ghost());
        lines.extend(self.panel_marks());
        lines.extend(self.leader_ghost());
        lines.extend(self.sketch_ghost());
        let auxiliary = self.auxiliary_preview();
        lines.extend(auxiliary.iter().map(|shown| shown.guide.clone()));
        let follows_pointer = self.runs_general_dimension()
            || self.places_baseline()
            || self
                .active_sheet()
                .is_some_and(|sheet| !sheet.dimensions.is_empty())
            || auxiliary.is_some()
            || self.places_break()
            || self.draws_sketch_shape();
        let mut marks = self.view_marks();
        marks.extend(self.ordinate_label_marks());
        marks.extend(dimension_set::grips(&self.highlighted_dimensions()));
        marks.extend(auxiliary.map(|shown| shown.mark));
        let mut preview: Vec<_> = lines
            .into_iter()
            .map(|line| (SheetInk::Dimension, line))
            .collect();
        for (ink, name, line) in self.named_lines() {
            marks.push(items::line_mark(name, &line));
            preview.push((ink, line));
        }
        GuiSheetTool {
            preview,
            follows_pointer,
            command: self.running_sheet_command(),
            marks,
            selected_text: self.frame.sheet_tool.selected_text.clone(),
            fits: self.frame.sheet_tool.fits,
            returns: self.frame.sheet_tool.returns,
            drag: self.frame.sheet_tool.drag,
            styles: self.offered_styles(),
        }
    }

    /// The lines that the sheet shows with a name.
    fn named_lines(&self) -> Vec<(SheetInk, &'static str, Vec<[f64; 2]>)> {
        let picks = self
            .frame
            .sheet_tool
            .picks
            .iter()
            .filter_map(pick::selected_line);
        let picks = picks.map(|line| (SheetInk::Selected, "Selected Geometry", line));
        let guide = self.break_guide().into_iter();
        let selected = self.selected_item_lines().into_iter();
        let sketch = self.open_sketch_lines().into_iter();
        let used = self.used_lines().into_iter();
        let baseline = self.baseline_ghosts().into_iter();
        let guide = guide.map(|line| (SheetInk::Dimension, "Break Guide", line));
        let selected = selected.map(|line| (SheetInk::Selected, "Selected Item", line));
        let sketch = sketch.map(|line| (SheetInk::Selected, "Sketch Curve", line));
        let used = used.map(|(name, line)| (SheetInk::Selected, name, line));
        let baseline = baseline.map(|line| (SheetInk::Dimension, "Dimension Preview", line));
        let highlighted = self.highlighted_dimensions().into_iter();
        let highlighted = highlighted.map(|line| (SheetInk::Selected, "Selected Dimension", line));
        let ordinates = self.ordinate_ghosts().into_iter();
        let ordinates = ordinates.map(|(name, line)| (SheetInk::Dimension, name, line));
        let named = guide.chain(selected).chain(sketch).chain(used);
        let named = named.chain(ordinates);
        let named = named.chain(highlighted);
        named.chain(baseline).chain(picks).collect()
    }

    fn dimension_ghost(&self) -> Option<Vec<[f64; 2]>> {
        let tool = &self.frame.sheet_tool;
        let location = tool.pointer.filter(|_| self.runs_general_dimension())?;
        let direction = tool.dimension_options.direction(&tool.picks);
        let planned = dimension::plan(&tool.picks, location, direction).ok()?;
        Some(dimension::ghost(planned, location))
    }
}
