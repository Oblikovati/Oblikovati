// SPDX-License-Identifier: GPL-2.0-only
//! The tools that measure, and the values that they leave in the view (#4405).
//!
//! The document keeps each locator. This file only takes the clicks and shows the options of the
//! tool.

#[path = "locator_drawing.rs"]
mod drawing;
#[path = "locator_move.rs"]
mod label_move;
#[path = "locator_rows.rs"]
mod rows;

use super::DesktopRuntime;
use drawing::DrawnLocator;
use label_move::LabelDrag;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_workspace::DocumentFiles;

/// The running tool, with what the user selected.
struct LocatorTool {
    command: String,
    document: DocumentId,
    anchors: Vec<String>,
    options: Vec<(String, PanelValue)>,
    view: [f64; 3],
    /// It has all items, and the view shows the locator before the document has it.
    is_finished: bool,
}

impl LocatorTool {
    fn new(command: &str, document: DocumentId) -> Self {
        Self {
            command: command.to_owned(),
            document,
            anchors: Vec::new(),
            options: Vec::new(),
            view: [0.0, 0.0, -1.0],
            is_finished: false,
        }
    }
}

#[derive(Default)]
pub(super) struct Locators {
    tool: Option<LocatorTool>,
    /// The document of the running Move Locator, and the label that follows the mouse.
    mover: Option<(DocumentId, Option<LabelDrag>)>,
    key: Option<(DocumentId, u64)>,
    drawn: Vec<DrawnLocator>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_locator_command(&mut self, command: &str) -> Result<bool, String> {
        if self.try_move_locator_command(command)? {
            return Ok(true);
        }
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
        part.locator_prompt(&tool.command, tool.anchors.len(), &tool.options)
    }

    pub(super) fn locator_tool_runs(&self) -> bool {
        self.running_locator_tool().is_some()
    }

    /// A different document in front does not get the clicks of the tool.
    fn running_locator_tool(&self) -> Option<&LocatorTool> {
        let front = self.workspace.active_document_id();
        let tool = self.frame.locators.tool.as_ref();
        tool.filter(|tool| Some(tool.document) == front)
    }

    /// Give a click to the tool; false when no tool runs or a panel is at the cursor.
    pub(super) fn try_route_locator_click(&mut self, position: [i32; 2]) -> bool {
        if self.locator_view_is_covered(position) {
            return false;
        }
        if self.running_locator_tool().is_none() {
            return self.press_locator_label(position);
        }
        // A click after a finished locator keeps it and starts the next one.
        let kept = self.keep_finished_locator();
        if let Err(reason) = kept.and_then(|()| self.take_locator_click(position)) {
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
        let sight = ([ray.origin, ray.direction], spans.as_slice(), aperture);
        let item = (tool.command.as_str(), tool.anchors.len());
        let found = self.workspace.pick_locator_anchor(item, sight);
        tool.view = view;
        tool.anchors
            .extend(found.map_err(|cause| cause.to_string())?);
        self.finish_locator_items()
    }

    /// A tool without options keeps its locator at once. A panel shows it first, thus Cancel after
    /// the last click leaves no step in the history.
    fn finish_locator_items(&mut self) -> Result<(), String> {
        if self.next_locator_prompt().is_some() {
            self.show_locator_prompt();
            return Ok(());
        }
        self.frame.locators.key = None;
        if let Some(tool) = &mut self.frame.locators.tool {
            tool.is_finished = true;
        }
        if !self.locator_panel_is_open() {
            self.keep_finished_locator()?;
        }
        self.refresh_locators();
        let last = self.frame.locators.drawn.last();
        if let Some((_, text, ..)) = last.and_then(|shown| shown.labels.first()) {
            self.status_message.clone_from(text);
        }
        Ok(())
    }

    /// Put the locator that has all its items into the document, as one step. The tool stays. A
    /// locator without a value tells the reason, and the document does not get it.
    fn keep_finished_locator(&mut self) -> Result<(), String> {
        let problem = self.new_locator_problem();
        let tool = self.frame.locators.tool.as_mut();
        let Some(tool) = tool.filter(|tool| tool.is_finished) else {
            return Ok(());
        };
        tool.is_finished = false;
        let anchors = std::mem::take(&mut tool.anchors);
        self.frame.locators.key = None;
        match problem {
            Some(problem) => Err(problem),
            None => self.add_locator_step(&anchors),
        }
    }

    /// A check without persistence stays only while its tool is open.
    fn add_locator_step(&mut self, anchors: &[String]) -> Result<(), String> {
        let front = self.workspace.active_document().and_then(|it| it.as_part());
        let (Some(front), Some(tool)) = (front, &self.frame.locators.tool) else {
            return Ok(());
        };
        if !front.document().keeps_locator(&tool.command, &tool.options) {
            return Ok(());
        }
        let add = self
            .workspace
            .edit_part(tool.document, "Add Locator", |part| {
                part.add_locator(&tool.command, anchors, &tool.options, tool.view)
            });
        add.map(|_| ()).map_err(|cause| cause.to_string())
    }

    /// Why the finished locator, which the view shows last, has no value.
    fn new_locator_problem(&mut self) -> Option<String> {
        self.running_locator_tool()
            .filter(|tool| tool.is_finished)?;
        self.refresh_locators();
        let new = self.frame.locators.drawn.last()?;
        new.row.problem.clone()
    }

    /// Another command starts, and the finished locator stays.
    pub(super) fn end_locator_tools(&mut self) {
        self.frame.locators.mover = None;
        if let Err(reason) = self.keep_finished_locator() {
            self.status_message = reason;
        }
        self.frame.locators.tool = None;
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
        self.frame.locators.key = None;
        self.refresh_locators();
        Ok(())
    }

    /// OK keeps the locator and closes the tool; Apply starts a new one with the same options.
    /// `false` when another panel is open.
    pub(super) fn commit_locator_panel(&mut self, keep_open: bool) -> bool {
        if !self.locator_panel_is_open() {
            return false;
        }
        if keep_open {
            if let Err(reason) = self.keep_finished_locator() {
                self.status_message = reason;
                return true;
            }
            self.show_locator_prompt();
        } else {
            self.end_locator_tools();
            self.shell.close_property_panel();
        }
        self.refresh_locators();
        true
    }

    /// Cancel forgets the locator that the open panel shows.
    pub(super) fn cancel_locator_panel(&mut self) {
        if self.locator_panel_is_open() {
            self.frame.locators.tool = None;
            self.frame.locators.key = None;
            self.refresh_locators();
        }
    }

    /// Escape ends a tool that has no panel, and it keeps the finished locators.
    pub(super) fn end_locator_tool(&mut self) -> bool {
        if self.end_label_move() {
            return true;
        }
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
