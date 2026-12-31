// SPDX-License-Identifier: GPL-2.0-only
//! The tools that measure, and the values that they leave in the view (#4405).
//!
//! The document keeps each locator. This file only takes the clicks, shows the options of the tool,
//! and draws what the part measures.

use super::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const VALUE: [f32; 4] = [0.95, 0.85, 0.35, 1.0];
const PROBLEM: [f32; 4] = [0.95, 0.25, 0.2, 1.0];
/// Half of the size of the mark of a measured place, in pixels.
const MARK: i32 = 4;
/// Where the list of the locators without a value starts, and the height of a line, in pixels.
const PROBLEM_AT: [i32; 2] = [360, 120];
const PROBLEM_LINE: i32 = 20;

/// The pixels, the color, and the text of a line in the view.
type Line = (Vec<[i32; 2]>, [f32; 4], String);

/// The labels, the lines, and the marks of one locator, in centimeters.
#[derive(Default)]
struct DrawnLocator {
    /// The name, the text, the place, and the measured place.
    labels: Vec<(String, String, [f64; 3], [f64; 3])>,
    lines: Vec<Vec<[f64; 3]>>,
    marks: Vec<[f64; 3]>,
    /// Why the locator has no value now.
    problem: Option<String>,
}

/// The running tool, with what the user selected.
struct LocatorTool {
    command: String,
    document: DocumentId,
    anchors: Vec<String>,
    options: Vec<(String, PanelValue)>,
    /// The locator that the tool made, as long as its panel is open.
    added: Option<u64>,
    view: [f64; 3],
}

impl LocatorTool {
    fn new(command: &str, document: DocumentId) -> Self {
        Self {
            command: command.to_owned(),
            document,
            anchors: Vec::new(),
            options: Vec::new(),
            added: None,
            view: [0.0, 0.0, -1.0],
        }
    }

    /// A click after a finished locator starts the next one.
    fn start_again(&mut self) {
        if self.added.take().is_some() {
            self.anchors.clear();
        }
    }
}

#[derive(Default)]
pub(super) struct Locators {
    tool: Option<LocatorTool>,
    key: Option<(DocumentId, u64)>,
    drawn: Vec<DrawnLocator>,
}

impl Locators {
    /// Another command starts, and the finished locators stay.
    pub(super) fn stop(&mut self) {
        self.tool = None;
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_locator_command(&mut self, command: &str) -> Result<bool, String> {
        let front = self.workspace.active_document();
        let part = front.and_then(|document| document.as_part());
        let panel = part.and_then(|part| part.document().locator_panel(command, &[]));
        let (Some(panel), Some(document)) = (panel, self.workspace.active_document_id()) else {
            return Ok(false);
        };
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.locators.tool = Some(LocatorTool::new(command, document));
        if let Some(panel) = panel {
            self.shell.open_property_panel(panel);
        }
        self.show_locator_prompt();
        Ok(true)
    }

    fn show_locator_prompt(&mut self) {
        if let Some(prompt) = self.next_locator_prompt() {
            self.status_message = prompt.into();
        }
    }

    /// `None` when the tool has all items.
    fn next_locator_prompt(&self) -> Option<&'static str> {
        let tool = self.running_locator_tool()?;
        let part = self.workspace.active_document()?.as_part()?.document();
        part.locator_prompt(&tool.command, tool.anchors.len())
    }

    /// A different document in front does not get the clicks of the tool.
    fn running_locator_tool(&self) -> Option<&LocatorTool> {
        let front = self.workspace.active_document_id();
        let tool = self.frame.locators.tool.as_ref();
        tool.filter(|tool| Some(tool.document) == front)
    }

    /// Give a click to the tool; false when no tool runs or a panel is at the cursor.
    pub(super) fn try_route_locator_click(&mut self, position: [i32; 2]) -> bool {
        if self.running_locator_tool().is_none() || self.view_is_covered(position) {
            return false;
        }
        if let Err(reason) = self.take_locator_click(position) {
            self.status_message = reason;
        }
        true
    }

    fn take_locator_click(&mut self, position: [i32; 2]) -> Result<(), String> {
        let ((ray, spans), aperture) = self.pick_sight(position)?;
        // The line of the click is not parallel to the view in a perspective.
        let view = Vec3::sub(self.current_camera.target, self.current_camera.eye);
        let Some(tool) = &mut self.frame.locators.tool else {
            return Ok(());
        };
        tool.start_again();
        let sight = ([ray.origin, ray.direction], spans.as_slice(), aperture);
        let item = (tool.command.as_str(), tool.anchors.len());
        let found = self.workspace.pick_locator_anchor(item, sight);
        tool.view = view;
        tool.anchors
            .extend(found.map_err(|cause| cause.to_string())?);
        if self.next_locator_prompt().is_some() {
            self.show_locator_prompt();
            return Ok(());
        }
        self.add_measured_locator()
    }

    fn add_measured_locator(&mut self) -> Result<(), String> {
        let Some(tool) = &mut self.frame.locators.tool else {
            return Ok(());
        };
        let (command, view) = (&tool.command, tool.view);
        let added = self
            .workspace
            .add_locator(command, &tool.anchors, &tool.options, view);
        if added.is_err() {
            tool.anchors.clear();
        }
        tool.added = Some(added.map_err(|cause| cause.to_string())?);
        self.refresh_locators();
        let labels = self.frame.locators.drawn.last().map(|drawn| &drawn.labels);
        if let Some((_, text, ..)) = labels.and_then(|labels| labels.first()) {
            self.status_message.clone_from(text);
        }
        Ok(())
    }

    /// Measure again after each change of the document.
    pub(super) fn refresh_locators(&mut self) {
        let document = self.workspace.active_document();
        let part = document.filter(|document| document.as_part().is_some());
        let key = part.map(|document| (document.id(), document.generation()));
        if self.frame.locators.key == key {
            return;
        }
        self.frame.locators.key = key;
        self.frame.locators.drawn.clear();
        let has_locators = part
            .and_then(|document| document.as_part())
            .is_some_and(|part| !part.document().locator_names().is_empty());
        if !has_locators {
            return;
        }
        match self.measured_locators() {
            Ok(drawn) => self.frame.locators.drawn = drawn,
            Err(cause) => self.status_message = format!("Locators: {cause}"),
        }
    }

    fn measured_locators(&mut self) -> Result<Vec<DrawnLocator>, String> {
        let document = self.workspace.active_document_id();
        let evaluated = self
            .workspace
            .evaluate_part(document.ok_or("expected an open part")?);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let front = self.workspace.active_document();
        let part = front.and_then(|document| document.as_part());
        let part = part.ok_or("expected an open part")?.document();
        let shown = evaluated.shown_locators(part).into_iter();
        let drawn = shown.map(|it| DrawnLocator {
            problem: it.problem.map(|reason| format!("{}: {reason}", it.name)),
            labels: it.labels,
            lines: it.lines,
            marks: it.marks,
        });
        Ok(drawn.collect())
    }

    pub(super) fn apply_locators(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        if self.frame.locators.key.map(|(document, _)| document) != front {
            return;
        }
        let mut problems = 0;
        for locator in &self.frame.locators.drawn {
            self.draw_locator(locator, commands);
            if let Some(problem) = &locator.problem {
                // The place is not known without the geometry, thus the text is in a list.
                let at = [PROBLEM_AT[0], PROBLEM_AT[1] + PROBLEM_LINE * problems];
                commands
                    .gizmo_lines
                    .push((vec![at], PROBLEM, problem.clone()));
                problems += 1;
            }
        }
    }

    fn draw_locator(&self, locator: &DrawnLocator, commands: &mut GuiCommandState) {
        let lines = &mut commands.gizmo_lines;
        for path in &locator.lines {
            let pixels: Option<Vec<_>> = path.iter().map(|at| self.badge_pixel(*at)).collect();
            lines.extend(pixels.map(|pixels| (pixels, VALUE, String::new())));
        }
        for at in locator.marks.iter().filter_map(|at| self.badge_pixel(*at)) {
            for [dx, dy] in [[MARK, MARK], [MARK, -MARK]] {
                let ends = [[at[0] - dx, at[1] - dy], [at[0] + dx, at[1] + dy]];
                lines.push((ends.to_vec(), VALUE, String::new()));
            }
        }
        self.draw_locator_labels(locator, lines);
    }

    fn draw_locator_labels(&self, locator: &DrawnLocator, lines: &mut Vec<Line>) {
        for (_, text, at, measured) in &locator.labels {
            let [Some(at), Some(measured)] = [*at, *measured].map(|at| self.badge_pixel(at)) else {
                continue;
            };
            // A leader goes from a moved label to the place of its value.
            let path = if at == measured {
                vec![at]
            } else {
                vec![at, measured]
            };
            lines.push((path, VALUE, text.clone()));
        }
    }

    pub(super) fn locator_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let tool = self.frame.locators.tool.as_ref();
        tool.is_some_and(|tool| spec.is_some_and(|spec| spec.command_id == tool.command))
    }

    /// The label follows an option at once. `false` when another panel is open.
    pub(super) fn edit_locator_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        if !self.locator_panel_is_open() {
            return false;
        }
        if let Err(reason) = self.set_locator_option(field, value) {
            self.status_message = reason;
        }
        true
    }

    fn set_locator_option(&mut self, field: &str, value: &PanelValue) -> Result<(), String> {
        let Some(tool) = &mut self.frame.locators.tool else {
            return Ok(());
        };
        tool.options.retain(|(id, _)| id != field);
        tool.options.push((field.to_owned(), value.clone()));
        let part = self.workspace.active_document();
        let part = part.and_then(|document| document.as_part());
        let panel =
            part.and_then(|part| part.document().locator_panel(&tool.command, &tool.options));
        if let Some(panel) = panel.flatten() {
            self.shell.update_property_panel(panel);
        }
        self.store_locator_options()
    }

    /// The finished locator of the open panel gets the options of the panel.
    fn store_locator_options(&mut self) -> Result<(), String> {
        let Some(tool) = &self.frame.locators.tool else {
            return Ok(());
        };
        let (Some(id), document) = (tool.added, tool.document) else {
            return Ok(());
        };
        let edited = self.workspace.edit_part(document, "Edit Locator", |part| {
            part.set_locator_options(id, &tool.options, tool.view)
        });
        edited.map_err(|cause| cause.to_string())?;
        self.refresh_locators();
        Ok(())
    }

    /// OK keeps the locator and closes the tool; Apply starts a new one with the same options.
    /// `false` when another panel is open.
    pub(super) fn commit_locator_panel(&mut self, keep_open: bool) -> bool {
        if !self.locator_panel_is_open() {
            return false;
        }
        if let Some(tool) = self.frame.locators.tool.as_mut().filter(|_| keep_open) {
            tool.added = None;
            tool.anchors.clear();
            self.show_locator_prompt();
        } else {
            self.frame.locators.tool = None;
            self.shell.close_property_panel();
        }
        true
    }

    /// Cancel removes the locator that the open panel made.
    pub(super) fn cancel_locator_panel(&mut self) {
        if !self.locator_panel_is_open() {
            return;
        }
        let Some(LocatorTool {
            added: Some(id),
            document,
            ..
        }) = self.frame.locators.tool.take()
        else {
            return;
        };
        let deleted = self
            .workspace
            .edit_part(document, "Cancel Locator", |part| part.delete_locator(id));
        if let Err(cause) = deleted {
            self.status_message = cause.to_string();
        }
        self.refresh_locators();
    }

    /// Escape ends a tool that has no panel, and it keeps the finished locators.
    pub(super) fn end_locator_tool(&mut self) -> bool {
        let runs = self.running_locator_tool().is_some() && !self.locator_panel_is_open();
        if runs {
            self.frame.locators.tool = None;
            self.status_message = "Ready".into();
        }
        runs
    }
}

#[cfg(test)]
#[path = "locators_tests.rs"]
mod tests;
