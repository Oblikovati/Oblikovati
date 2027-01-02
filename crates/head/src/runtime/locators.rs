// SPDX-License-Identifier: GPL-2.0-only
//! The tools that measure, and the values that they leave in the view (#4405).
//!
//! The document keeps each locator. This file only takes the clicks and shows the options of the
//! tool.

#[path = "locator_cleanup.rs"]
mod cleanup;
#[path = "locator_deviations.rs"]
mod deviations;
#[path = "locator_drawing.rs"]
mod drawing;
pub(super) use drawing::PICKED;
#[path = "locator_edit.rs"]
mod edit;
#[path = "locator_move.rs"]
mod label_move;
#[path = "locator_marker.rs"]
mod marker;
#[path = "locator_model_check.rs"]
mod model_check;
#[path = "locator_paint.rs"]
mod paint;
#[path = "locator_picks.rs"]
mod picks;
#[path = "locator_precision.rs"]
mod precision;
#[path = "locator_rows.rs"]
mod rows;
#[path = "locator_ruler.rs"]
mod ruler;
#[path = "locator_sight.rs"]
mod sight;
#[path = "locator_table.rs"]
mod table;

use super::{DesktopRuntime, double_press::LastPress};
use drawing::DrawnLocator;
use label_move::LabelDrag;
use marker::MarkerDrag;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_workspace::DocumentFiles;
pub(super) use picks::LOCATOR;

/// The buttons that change the selected items and not an option.
const UNPICK: &str = "unpick";
const NEXT: &str = "next";
const UNPICK_ALL: &str = "unpickAll";

/// The running tool, with what the user selected.
struct LocatorTool {
    command: String,
    document: DocumentId,
    anchors: Vec<String>,
    options: Vec<(String, PanelValue)>,
    view: [f64; 3],
    /// It has all items, and the view shows the locator before the document has it.
    is_finished: bool,
    /// The locator of the document whose options the tool changes; it takes no items.
    edited: Option<u64>,
    /// The first item of the locator that the user made or opened last. Shift adds to that locator.
    active: Option<String>,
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
            edited: None,
            active: None,
        }
    }
}

#[derive(Default)]
pub(super) struct Locators {
    tool: Option<LocatorTool>,
    /// The document of the running Move Locator, and the label that follows the mouse.
    mover: Option<(DocumentId, Option<LabelDrag>)>,
    marker: Option<MarkerDrag>,
    /// The mouse holds the view point of the running Horizon.
    holds_view_point: bool,
    /// The running Dynamic Measurement, whose rulers the document does not get.
    ruler: Option<ruler::RulerTool>,
    /// The running Patch Precision, which waits for surfaces or for numbers.
    precision: Option<precision::PrecisionTool>,
    /// The last press on a label, while no tool runs.
    last_press: LastPress,
    /// The open panel of Delete Locators or of Pick Locator.
    cleanup: Option<cleanup::TypesPanel>,
    /// The options of the last check, and the document that has them.
    last_check: Option<(DocumentId, cleanup::ChangedFields)>,
    /// The open panel of Check Model.
    model_check: Option<model_check::ModelCheck>,
    /// The fields of the last panel of Pick Locator: they tell what a click takes.
    pickable: cleanup::ChangedFields,
    key: Option<(DocumentId, u64)>,
    drawn: Vec<DrawnLocator>,
    /// What the preview of a tool shows beside its result.
    preview: Option<DrawnLocator>,
    /// It changes with each new measurement, thus the view builds the colors again.
    revision: u64,
}

/// The button of a comb that moves it to its other side. A second press moves it back.
const INVERT: &str = "Invert Comb";

/// The button was pressed after the last Reset.
fn is_pressed(options: &[(String, PanelValue)], button: &str) -> bool {
    let last = options
        .iter()
        .rev()
        .find(|(id, _)| id == button || id == "reset");
    last.is_some_and(|(id, _)| id == button)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A command that does not use the panel of a new locator.
    fn try_command_without_panel(&mut self, command: &str) -> Result<bool, String> {
        Ok(self.try_command_of_all_locators(command)?
            || self.try_model_check(command)?
            || self.try_ruler_command(command)?
            || self.try_precision_command(command)?)
    }

    /// A command that works on the locators of the document and makes no new one.
    fn try_command_of_all_locators(&mut self, command: &str) -> Result<bool, String> {
        Ok(self.try_move_locator_command(command)? || self.try_locator_types_command(command)?)
    }

    pub(super) fn try_locator_command(&mut self, command: &str) -> Result<bool, String> {
        if self.try_command_without_panel(command)? {
            return Ok(true);
        }
        let front = self.workspace.active_document();
        let part = front.and_then(|document| document.as_part());
        let panel = part.and_then(|part| part.document().locator_panel(command, &[], 0));
        let (Some(panel), Some(document)) = (panel, self.workspace.active_document_id()) else {
            return Ok(false);
        };
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.locators.tool = Some(LocatorTool::new(command, document));
        if let Some(panel) = panel {
            self.shell.open_property_panel(panel);
        }
        // A tool for all objects needs no click.
        self.finish_locator_items()?;
        Ok(true)
    }

    /// Whether the running tool needs no item, and whether it takes more items than it needs.
    fn locator_item_rules(&self) -> [bool; 2] {
        let part = self.workspace.active_document();
        let part = part.and_then(|document| document.as_part());
        let tool = self.running_locator_tool();
        part.zip(tool).map_or([false; 2], |(part, tool)| {
            let (part, command) = (part.document(), tool.command.as_str());
            [
                part.locator_takes_no_item(command, &tool.options),
                part.locator_takes_more_items(command, &tool.options),
            ]
        })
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
        if tool.edited.is_some() {
            return None;
        }
        part.locator_prompt(&tool.command, tool.anchors.len(), &tool.options)
    }

    pub(super) fn locator_tool_runs(&self) -> bool {
        self.running_locator_tool().is_some() || self.precision_runs()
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
        if self.press_ruler(position) || self.press_precision(position) {
            return true;
        }
        if self.running_locator_tool().is_none() {
            return self.press_locator_label(position) || self.try_open_pressed_locator(position);
        }
        if self.press_locator_marker(position) || self.press_view_point(position) {
            return true;
        }
        if let Err(reason) = self.use_locator_click(position) {
            self.status_message = reason;
        }
        true
    }

    /// A click after a finished locator keeps it and starts the next one, or it adds an item.
    fn use_locator_click(&mut self, position: [i32; 2]) -> Result<(), String> {
        let [takes_none, takes_more] = self.locator_item_rules();
        if takes_none || self.edited_locator().is_some() {
            return Ok(());
        }
        if !takes_more {
            self.keep_finished_locator()?;
        }
        if self.opens_other_locator(position)? {
            return Ok(());
        }
        self.take_locator_click(position)
    }

    fn take_locator_click(&mut self, position: [i32; 2]) -> Result<(), String> {
        let ((ray, spans), aperture) = self.pick_sight(position)?;
        // The line of the click is not parallel to the view in a perspective.
        let view = Vec3::sub(self.current_camera.target, self.current_camera.eye);
        let Some(tool) = &mut self.frame.locators.tool else {
            return Ok(());
        };
        let sight = ([ray.origin, ray.direction], spans.as_slice(), aperture);
        let item = (
            tool.command.as_str(),
            tool.anchors.len(),
            tool.options.as_slice(),
        );
        let found = self.workspace.pick_locator_anchor(item, sight);
        tool.view = view;
        tool.take_item(found.map_err(|cause| cause.to_string())?);
        self.show_locator_options();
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
        if let Some(id) = self.edited_locator() {
            return self.keep_changed_locator(id);
        }
        let problem = self.new_locator_problem();
        let tool = self.frame.locators.tool.as_mut();
        let Some(tool) = tool.filter(|tool| tool.is_finished) else {
            return Ok(());
        };
        tool.is_finished = false;
        let anchors = std::mem::take(&mut tool.anchors);
        tool.active = anchors.first().filter(|_| problem.is_none()).cloned();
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
        self.frame.locators.cleanup = None;
        self.frame.locators.model_check = None;
        self.frame.locators.ruler = None;
        self.frame.locators.precision = None;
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
        if self.edit_cleanup_panel(field, value) || self.edit_model_check(field, value) {
            return true;
        }
        if !self.locator_panel_is_open() {
            return false;
        }
        match field {
            UNPICK => self.unpick_locator_item(1),
            UNPICK_ALL => self.unpick_locator_item(usize::MAX),
            NEXT => return self.commit_locator_panel(true),
            _ => {
                if let Err(reason) = self.set_locator_option(field, value) {
                    self.status_message = reason;
                }
            }
        }
        true
    }

    fn set_locator_option(&mut self, field: &str, value: &PanelValue) -> Result<(), String> {
        self.keep_locator_option(field, value);
        self.follow_horizon_type(field, value);
        self.follow_locator_choice();
        self.show_locator_options();
        if self.waits_for_update(field) {
            return Ok(());
        }
        self.frame.locators.key = None;
        self.refresh_locators();
        Ok(())
    }

    fn keep_locator_option(&mut self, field: &str, value: &PanelValue) {
        let Some(tool) = &mut self.frame.locators.tool else {
            return;
        };
        let is_second_press = field == INVERT && is_pressed(&tool.options, field);
        tool.options.retain(|(id, _)| id != field);
        if !is_second_press {
            tool.options.push((field.to_owned(), value.clone()));
        }
    }

    /// An option can change the number of the items that the tool needs.
    fn follow_locator_choice(&mut self) {
        if self.edited_locator().is_some() {
            return;
        }
        let [takes_none, _] = self.locator_item_rules();
        let is_finished = self.next_locator_prompt().is_none();
        if let Some(tool) = &mut self.frame.locators.tool {
            tool.is_finished = is_finished;
            if takes_none {
                tool.anchors.clear();
            }
        }
        self.show_locator_prompt();
    }

    /// The open panel follows the options and the number of the selected items.
    fn show_locator_options(&mut self) {
        let part = self.workspace.active_document();
        let part = part.and_then(|document| document.as_part());
        let tool = self.frame.locators.tool.as_ref();
        let panel = part.zip(tool).and_then(|(part, tool)| {
            let (part, picked) = (part.document(), tool.anchors.len());
            match tool.edited {
                Some(id) => part.changed_locator_panel(id, &tool.options),
                None => part
                    .locator_panel(&tool.command, &tool.options, picked)
                    .flatten(),
            }
        });
        if let Some(panel) = panel.filter(|_| self.locator_panel_is_open()) {
            self.shell.update_property_panel(panel);
        }
    }

    /// Forget the last items, thus the user can select different ones.
    fn unpick_locator_item(&mut self, count: usize) {
        if self.edited_locator().is_some() {
            return;
        }
        if let Some(tool) = &mut self.frame.locators.tool {
            let kept = tool.anchors.len().saturating_sub(count);
            tool.anchors.truncate(kept);
            tool.is_finished = false;
        }
        self.show_locator_options();
        self.frame.locators.key = None;
        self.refresh_locators();
        self.show_locator_prompt();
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
                self.show_locator_options();
                return true;
            }
            self.show_locator_options();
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
        self.frame.locators.cleanup = None;
        self.frame.locators.model_check = None;
        if self.locator_panel_is_open() {
            self.frame.locators.tool = None;
            self.frame.locators.key = None;
            self.refresh_locators();
        }
    }

    /// Escape ends a tool that has no panel, and it keeps the finished locators.
    pub(super) fn end_locator_tool(&mut self) -> bool {
        if self.end_label_move() || self.end_ruler() || self.end_precision() {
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
