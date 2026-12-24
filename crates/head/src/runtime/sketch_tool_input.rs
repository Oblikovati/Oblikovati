// SPDX-License-Identifier: GPL-2.0-only

//! Mouse and keyboard input of the active 2D sketch tool (#4308).
//!
//! A click gives the position on the sketch plane under the cursor. Keys go into the size field of
//! the tool, thus the user can type a size between two clicks.

use super::{DesktopRuntime, part_panels::point_hits_any_widget};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::{
    KeyInputEvent, PanelControlSpec, PanelValue, PhysicalKey, PropertyPanelSpec, ToolLaunchMode,
};
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_viewport::{VIEWPORT_PROJECTION_MIN_NORMAL_COSINE, ViewportPlaneFrame};
use oblikovati_workspace::DocumentFiles;

/// A click at most this far from an entity selects it.
const PICK_RADIUS_PIXELS: i32 = 8;
const TOOL_PREFIX: &str = "Sketch.";
/// These commands change nothing; their result is a text that the user must see.
const REPORT_COMMANDS: [&str; 2] = ["Sketch.Doctor", "Sketch.RegionProperties"];
/// The field for a text, a name, or an equation; the other fields are sizes and counts.
const TEXT_FIELD: &str = "text";

/// The sketch, and the document state in which its plane was resolved.
type PlaneKey = (DocumentId, DocumentSketchId, u64);

#[derive(Default)]
pub(super) struct SketchToolInput {
    /// The plane of the edited sketch. A mouse move must not evaluate the part again.
    plane: Option<(PlaneKey, ViewportPlaneFrame)>,
    cursor: Option<[i32; 2]>,
    /// The size field that takes the keys, counted in panel order.
    field: usize,
    typed: String,
}

impl SketchToolInput {
    fn restart_typing(&mut self) {
        self.field = 0;
        self.typed.clear();
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The command of the active 2D sketch tool.
    pub(super) fn active_sketch_tool(&self) -> Option<String> {
        let tool = self.workspace.repl().active_tool()?;
        let command = tool.command_id();
        command.starts_with(TOOL_PREFIX).then(|| command.to_owned())
    }

    pub(super) fn note_cursor(&mut self, position: [i32; 2]) {
        self.frame.sketch_input.cursor = Some(position);
    }

    pub(super) fn sketch_cursor(&self) -> Option<[i32; 2]> {
        self.frame.sketch_input.cursor
    }

    /// The cursor, when no panel or menu is under it.
    pub(super) fn cursor_over_model(&self) -> Option<[i32; 2]> {
        let cursor = self.frame.sketch_input.cursor?;
        (!self.pixel_is_over_ui(cursor)).then_some(cursor)
    }

    pub(super) fn pixel_is_over_ui(&self, position: [i32; 2]) -> bool {
        self.frame.popup_open || self.widget_covers(position)
    }

    /// A relation mark is drawn on the model, thus it does not take a click from a tool.
    fn widget_covers(&self, position: [i32; 2]) -> bool {
        let is_mark = |bounds| {
            let mut marks = self.frame.marks.shown.iter();
            marks.any(|mark| !mark.dimension && mark.bounds == bounds)
        };
        let mut widgets = self.frame.accessible_widgets.iter();
        widgets.any(|widget| {
            point_hits_any_widget(std::slice::from_ref(widget), position) && !is_mark(widget.bounds)
        })
    }

    pub(super) fn try_route_sketch_click(&mut self, position: [i32; 2], extend: bool) -> bool {
        let waits = self.frame.sketch_move.is_some() || self.active_sketch_tool().is_some();
        if let Some(taken) = self.press_sketch_mark(position, extend) {
            self.note_cursor(position);
            return taken;
        }
        if self.pixel_is_over_ui(position) {
            return false;
        }
        self.note_cursor(position);
        if !waits {
            return self.select_in_sketch(position, extend);
        }
        self.give_sketch_click(position);
        true
    }

    fn give_sketch_click(&mut self, position: [i32; 2]) {
        match self.sketch_position(position) {
            Ok((point, radius)) => {
                let near = self.workspace.sketch_entities_near(point, radius);
                self.give_sketch_point(point, radius);
                self.note_sketch_pick(position, &near);
            }
            Err(reason) => self.status_message = reason,
        }
    }

    /// The position on the plane of the edited sketch and the pick radius there, in centimeters.
    pub(super) fn sketch_position(&mut self, pixel: [i32; 2]) -> Result<([f64; 2], f64), String> {
        let plane = self.edited_sketch_plane()?;
        let point = self.sketch_plane_point(plane, pixel)?;
        let beside = self.sketch_plane_point(plane, [pixel[0] + PICK_RADIUS_PIXELS, pixel[1]])?;
        Ok((point, (beside[0] - point[0]).hypot(beside[1] - point[1])))
    }

    pub(super) fn sketch_plane_point(
        &self,
        plane: ViewportPlaneFrame,
        pixel: [i32; 2],
    ) -> Result<[f64; 2], String> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let ray = self.current_camera.pixel_ray(pixel, extent)?;
        let cosine = VIEWPORT_PROJECTION_MIN_NORMAL_COSINE;
        let point = plane.project_ray(ray.origin, ray.direction, cosine)?;
        point.ok_or_else(|| {
            "sketch pick: expected a view that is not parallel to the sketch plane".into()
        })
    }

    /// The document state for the plane of the edited sketch.
    fn plane_key(&self) -> Option<PlaneKey> {
        let document = self.workspace.active_document()?;
        let edited = self.frame.edited_sketch?;
        (edited.document == document.id())
            .then(|| (edited.document, edited.sketch, document.generation()))
    }

    /// The plane of the edited sketch, when this document state has it already.
    pub(super) fn known_sketch_plane(&self) -> Option<ViewportPlaneFrame> {
        let (known, plane) = self.frame.sketch_input.plane?;
        (Some(known) == self.plane_key()).then_some(plane)
    }

    pub(super) fn edited_sketch_plane(&mut self) -> Result<ViewportPlaneFrame, String> {
        if let Some(plane) = self.known_sketch_plane() {
            return Ok(plane);
        }
        let Some(key) = self.plane_key() else {
            return Err("sketch tool: expected an open sketch; edit a sketch first".into());
        };
        let axes = self.workspace.edited_sketch_axes();
        let [origin, x_axis, y_axis] = axes.map_err(|cause| cause.to_string())?;
        let plane = ViewportPlaneFrame::new(origin, x_axis, y_axis)?;
        self.frame.sketch_input.plane = Some((key, plane));
        Ok(plane)
    }

    /// Give a position on the sketch plane to the Move session or to the active tool.
    pub(super) fn give_sketch_point(&mut self, point: [f64; 2], radius: f64) {
        self.frame.scene_dirty = true;
        if self.frame.sketch_move.is_some() {
            self.note_sketch_move_pick(point, radius);
            return;
        }
        let Some(command) = self.active_sketch_tool() else {
            return;
        };
        let (sizes, picks) = (self.kept_sizes(), self.sketch_picks("").len());
        let newest = self.newest_dimension().map(|label| label.constraint);
        let step = self.workspace.pick_with_sketch_tool(point, radius);
        // The document refused the finished tool: its picks are used, and the next click must not
        // add to them.
        if !step.error.is_empty() && self.sketch_picks("").len() > picks {
            self.restart_sketch_tool(&command, Some(sizes.clone()));
        }
        self.follow_sketch_step(&command, &step, Some(sizes));
        if self.dimension_tool_is_active() {
            self.edit_placed_dimension(newest);
        }
    }

    /// The picks in `field` of the active tool, or all picks when `field` is empty.
    pub(super) fn sketch_picks(&self, field: &str) -> Vec<String> {
        let tool = self.workspace.repl().active_tool();
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        let picks = values.into_iter().filter_map(|(id, value)| match value {
            PanelValue::Selection(picks) if field.is_empty() || field == id => Some(picks),
            _ => None,
        });
        picks.flatten().collect()
    }

    /// The sizes that stay for the next use of the tool, such as a fillet radius.
    fn kept_sizes(&self) -> Vec<(String, PanelValue)> {
        let tool = self.workspace.repl().active_tool();
        let controls = tool.map(|tool| panel_controls(tool.panel_spec()));
        let size = |control: PanelControlSpec| match control {
            PanelControlSpec::QuantityInput { id, expression, .. } => {
                Some((id, PanelValue::Expression(expression)))
            }
            _ => None,
        };
        controls.into_iter().flatten().filter_map(size).collect()
    }

    /// Show the result of one tool step. `again` starts a completed tool again with these sizes,
    /// because a tool stays active until the user presses Escape.
    pub(super) fn follow_sketch_step(
        &mut self,
        command: &str,
        step: &CommandLineResult,
        again: Option<Vec<(String, PanelValue)>>,
    ) {
        self.frame.sketch_input.restart_typing();
        if !step.error.is_empty() {
            self.on_panel_commit_err(step.error.clone());
            return;
        }
        if !step.awaiting {
            if let Err(reason) = self.sync_display_from_workspace() {
                self.status_message = reason;
                return;
            }
            self.restart_sketch_tool(command, again);
        }
        self.show_sketch_tool_panel();
        let report = step.output.iter().flatten().next_back();
        if let Some(report) = report.filter(|_| REPORT_COMMANDS.contains(&command)) {
            self.status_message.clone_from(report);
        }
    }

    /// A position that the user types in the Precise Input window.
    pub(super) fn enter_precise_point(&mut self, point: &str) -> Result<(), String> {
        let Some(command) = self.active_sketch_tool() else {
            return Err("Precise Input: expected an active sketch tool; start one first".into());
        };
        self.frame.scene_dirty = true;
        let sizes = self.kept_sizes();
        let step = self.workspace.submit_command_line(point);
        self.follow_sketch_step(&command, &step, Some(sizes));
        Ok(())
    }

    fn restart_sketch_tool(&mut self, command: &str, sizes: Option<Vec<(String, PanelValue)>>) {
        let Some(sizes) = sizes else { return };
        let mode = ToolLaunchMode::Create;
        if let Err(reason) = self.workspace.start_command_in_repl(command, mode) {
            self.status_message = reason.to_string();
            return;
        }
        for (field, value) in sizes {
            self.workspace.edit_active_tool_field(&field, value);
        }
    }

    pub(super) fn show_sketch_tool_panel(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let Some((spec, prompt)) = tool.map(|tool| (tool.panel_spec(), tool.prompt().to_owned()))
        else {
            self.shell.close_property_panel();
            self.status_message = "Ready".into();
            return;
        };
        self.status_message = prompt;
        self.shell.update_property_panel(spec);
    }

    /// OK, Apply, or Enter: finish the tool with the picks that it has.
    pub(super) fn finish_sketch_tool(&mut self, keep_open: bool) {
        let Some(command) = self.active_sketch_tool() else {
            return;
        };
        let sizes = keep_open.then(|| self.kept_sizes());
        let step = self.workspace.submit_command_line("");
        self.follow_sketch_step(&command, &step, sizes);
    }

    /// Put one key into the size field of the active tool; false when no sketch tool takes keys.
    pub(super) fn type_into_sketch_tool(&mut self, event: &KeyInputEvent) -> bool {
        if self.active_sketch_tool().is_none() {
            return false;
        }
        if !event.pressed {
            return true;
        }
        let input = &mut self.frame.sketch_input;
        match event.key {
            PhysicalKey::Tab => {
                input.field += 1;
                input.typed.clear();
            }
            PhysicalKey::Enter | PhysicalKey::KeypadEnter => self.enter_typed_size(),
            PhysicalKey::Backspace => {
                input.typed.pop();
                self.show_typed_size();
            }
            PhysicalKey::Comma => {
                let character = self.typed_comma();
                self.type_character(character);
            }
            _ => {
                if let Some(character) = typed_character(event) {
                    self.type_character(character);
                }
            }
        }
        true
    }

    fn type_character(&mut self, character: char) {
        self.frame.sketch_input.typed.push(character);
        self.show_typed_size();
    }

    /// Many keyboards and countries use a decimal comma, but the expressions of the application
    /// have a decimal point. A text keeps its comma.
    fn typed_comma(&self) -> char {
        let tool = self.workspace.repl().active_tool();
        let fields = size_fields(tool.map(|tool| tool.panel_spec()));
        let field = fields.get(self.frame.sketch_input.field % fields.len().max(1));
        let is_text = field.is_some_and(|(id, _)| id == TEXT_FIELD);
        if is_text { ',' } else { '.' }
    }

    fn show_typed_size(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let fields = size_fields(tool.map(|tool| tool.panel_spec()));
        let input = &self.frame.sketch_input;
        let Some((id, label)) = fields.get(input.field % fields.len().max(1)).cloned() else {
            return;
        };
        let value = PanelValue::Expression(input.typed.clone());
        let status = format!("{label}: {}", input.typed);
        let step = self.workspace.edit_active_tool_field(&id, value);
        self.show_sketch_tool_panel();
        self.status_message = if step.error.is_empty() {
            status
        } else {
            step.error
        };
    }

    /// Enter after a typed size also takes the position under the cursor, because a length needs a
    /// direction. Enter without a typed size finishes the tool.
    fn enter_typed_size(&mut self) {
        let typed = !self.frame.sketch_input.typed.is_empty();
        let cursor = self.frame.sketch_input.cursor;
        match cursor.filter(|_| typed && !self.sketch_picks("points").is_empty()) {
            Some(cursor) => self.give_sketch_click(cursor),
            None => self.finish_sketch_tool(typed),
        }
    }
}

fn panel_controls(spec: PropertyPanelSpec) -> impl Iterator<Item = PanelControlSpec> {
    spec.sections
        .into_iter()
        .flat_map(|section| section.controls)
}

/// The identity and the label of each field that takes typed text.
fn size_fields(spec: Option<PropertyPanelSpec>) -> Vec<(String, String)> {
    let field = |control: PanelControlSpec| match control {
        PanelControlSpec::QuantityInput { id, label, .. }
        | PanelControlSpec::TextInput { id, label, .. } => Some((id, label)),
        _ => None,
    };
    let controls = spec.into_iter().flat_map(panel_controls);
    controls.filter_map(field).collect()
}

/// The router gives letters and digits; an expression also needs the operators.
fn typed_character(event: &KeyInputEvent) -> Option<char> {
    event.text.or(match event.key {
        PhysicalKey::Period | PhysicalKey::KeypadDecimal => Some('.'),
        PhysicalKey::Minus | PhysicalKey::KeypadSubtract => Some('-'),
        PhysicalKey::KeypadAdd => Some('+'),
        PhysicalKey::Slash | PhysicalKey::KeypadDivide => Some('/'),
        PhysicalKey::KeypadMultiply => Some('*'),
        PhysicalKey::Space => Some(' '),
        _ => None,
    })
}
