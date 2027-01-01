// SPDX-License-Identifier: GPL-2.0-only

//! Selection of sketch entities in the viewport, and the actions that use it (#4308).

use super::requests::WireRequest;
use crate::runtime::{
    DesktopRuntime, sketch_frame_tool::EDIT_FRAME, sketch_pick_cue::NearEntities,
    sketch_relax_drag::is_drag,
};
use oblikovati_api::{
    types::SketchFormatModes,
    wire::{METHOD_SKETCH_GET_FORMAT_MODES, METHOD_SKETCH_SET_FORMAT_MODES, SketchFormatModesView},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};
use oblikovati_gui::{
    GuiCommandState, GuiShellAction, declarative::view_models::sketch::GuiSketchCurveFormat,
};
use oblikovati_workspace::DocumentFiles;

const SKETCH_TEXT: &str = "Sketch.Text";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A click in an open sketch without an active tool selects. `extend` keeps the selection.
    pub(in crate::runtime) fn select_in_sketch(
        &mut self,
        position: [i32; 2],
        extend: bool,
    ) -> bool {
        if self.active_sketch().is_none() {
            return false;
        }
        if self.measure_click(position) {
            return true;
        }
        self.clear_model_items();
        match self.sketch_position(position) {
            Ok(place) => self.apply_sketch_click(position, place, extend),
            Err(reason) => self.status_message = reason,
        }
        true
    }

    fn apply_sketch_click(
        &mut self,
        position: [i32; 2],
        (point, radius): ([f64; 2], f64),
        extend: bool,
    ) {
        let near = self.workspace.sketch_entities_near(point, radius);
        let leader = self.leader_before(&near, position);
        match (leader, self.first_by_priority(&near)) {
            (Some(line), _) => drop(self.workspace.select_sketch_constraint(line, extend)),
            (None, Some(entity)) => {
                self.workspace.select_sketch_entity(entity, extend);
                self.frame.sketch_input.entity_press = Some(position);
            }
            (None, None) => self.select_beside_entities(position, (point, radius), extend),
        }
        self.note_sketch_pick(position, &near);
        self.report_sketch_selection();
    }

    /// A leader ends on its curve, and the list of the click has the dimension before the curve.
    fn leader_before(&self, near: &NearEntities, position: [i32; 2]) -> Option<u64> {
        let (_, kind) = near.first()?;
        (kind.0 != "point")
            .then(|| self.leader_at(position))
            .flatten()
    }

    /// The place has no entity. The curves are below the dimension lines, thus a line is only for
    /// a free place.
    fn select_beside_entities(
        &mut self,
        position: [i32; 2],
        (point, radius): ([f64; 2], f64),
        extend: bool,
    ) {
        match self.dimensions_with_line_at(position).first() {
            Some(line) => drop(self.workspace.select_sketch_constraint(*line, extend)),
            None if self.workspace.select_sketch_block_at(point, radius, extend) => {}
            None => self.select_spline_part_at(point, radius, extend),
        }
    }

    /// The left button goes up at `position`. When the pointer moved from the entity of the press,
    /// the user did not click it, thus it does not stay selected (#4430).
    pub(in crate::runtime) fn release_sketch_entity(&mut self, position: [i32; 2]) {
        let is_dropped = self.drop_held_geometry(position);
        let Some(press) = self.frame.sketch_input.entity_press.take() else {
            return;
        };
        if !is_drag(press, position) {
            return;
        }
        self.close_sketch_pick_list();
        if is_dropped {
            return;
        }
        self.workspace.clear_selection();
        self.report_sketch_selection();
    }

    /// The place has no entity: a control polygon or a handle can be there.
    fn select_spline_part_at(&mut self, point: [f64; 2], radius: f64, extend: bool) {
        match self.workspace.spline_parts_near(point, radius).first() {
            Some(part) => drop(self.workspace.select_spline_part(*part, extend)),
            None => {
                if !extend {
                    self.workspace.clear_selection();
                    self.close_curve_format();
                }
                self.begin_sketch_window(extend);
            }
        }
    }

    pub(in crate::runtime) fn report_sketch_selection(&mut self) {
        let entities = self.workspace.selected_sketch_entities().len()
            + self.workspace.selected_spline_parts().len();
        let constraints = self.workspace.selected_sketch_constraints().len();
        self.status_message = match entities + constraints {
            0 => "Ready".into(),
            _ => format!("{} selected", counted(entities, constraints)),
        };
    }

    pub(in crate::runtime) fn has_sketch_selection(&self) -> bool {
        self.has_deletable_items() || !self.workspace.selected_spline_parts().is_empty()
    }

    /// A segment of a polygon and a handle go away only with their spline.
    pub(in crate::runtime) fn has_deletable_items(&self) -> bool {
        !self.workspace.selected_sketch_entities().is_empty()
            || !self.workspace.selected_sketch_constraints().is_empty()
    }

    /// Escape without a tool clears the selection of the open sketch; false when there is none.
    pub(in crate::runtime) fn clear_sketch_selection(&mut self) -> bool {
        let idle = self.workspace.repl().active_tool().is_none();
        idle && (self.close_sketch_pick_list()
            || self.dismiss_listed_cue()
            || self.has_sketch_selection() && self.workspace.clear_selection())
    }

    /// The actions on selected sketch geometry; `None` for each other action.
    pub(in crate::runtime) fn sketch_selection_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        match action {
            GuiShellAction::DeleteSketchSelection => Some(self.delete_sketch_selection()),
            GuiShellAction::ToggleSketchFormat(format) => Some(self.toggle_sketch_format(*format)),
            GuiShellAction::ToggleCenterPointFormat => Some(self.toggle_center_point_format()),
            GuiShellAction::SketchPickCue(choice) => Some(self.use_sketch_pick_cue(*choice)),
            GuiShellAction::RemoveSpatialRelations(ids) => Some(self.remove_relations(ids)),
            GuiShellAction::RemoveSketchRelations(ids) => Some(self.remove_sketch_relations(ids)),
            GuiShellAction::Measure(choice) => Some(self.use_measure_panel(*choice)),
            GuiShellAction::SubdivCheck(event) => Some(self.use_subdiv_check(event)),
            _ => self.precise_input_action(action),
        }
    }

    fn precise_input_action(&mut self, action: &GuiShellAction) -> Option<Result<(), String>> {
        match action {
            GuiShellAction::EnterPrecisePoint(point) => {
                return Some(self.enter_typed_place(*point));
            }
            GuiShellAction::PreviewPrecisePoint(point) => self.frame.sketch_preview.typed = *point,
            GuiShellAction::PreciseTriad(step) => self.step_triad(*step),
            _ => return None,
        }
        Some(Ok(()))
    }

    fn delete_sketch_selection(&mut self) -> Result<(), String> {
        let deleted = self.workspace.delete_sketch_selection();
        let [entities, constraints] = deleted.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = format!("Deleted {}", counted(entities, constraints));
        Ok(())
    }

    /// Make the selected curves construction geometry.
    pub(in crate::runtime) fn make_construction(&mut self) -> Result<(), String> {
        self.toggle_sketch_format(GuiSketchCurveFormat::Construction)
    }

    /// Change the format of the selected curves, or the format of the next shapes.
    fn toggle_sketch_format(&mut self, format: GuiSketchCurveFormat) -> Result<(), String> {
        let selected = !self.workspace.selected_sketch_entities().is_empty();
        if !selected && !self.workspace.selected_spline_parts().is_empty() {
            return Err(format!(
                "{}: expected a sketch curve; a control polygon and a handle are always construction geometry",
                format.label()
            ));
        }
        match format {
            GuiSketchCurveFormat::Construction if !selected => self.toggle_construction_mode(),
            GuiSketchCurveFormat::Construction => {
                self.start_command("Sketch.Construction")?;
                self.finish_sketch_tool(false);
                Ok(())
            }
            // Without a selection, this tool draws a new centerline.
            GuiSketchCurveFormat::Centerline => self.start_command("Sketch.Centerline"),
        }
    }

    /// Change the selected points, or the points that the point tool makes next.
    fn toggle_center_point_format(&mut self) -> Result<(), String> {
        if self.workspace.selected_sketch_entities().is_empty() {
            return self.toggle_format_mode("Center point", |modes| &mut modes.center_point);
        }
        let changed = self.workspace.toggle_selected_center_points();
        let center = changed.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        let kind = if center { "center" } else { "plain" };
        self.status_message = format!("The selected points are {kind} points");
        Ok(())
    }

    fn toggle_construction_mode(&mut self) -> Result<(), String> {
        self.toggle_format_mode("Construction", |modes| &mut modes.construction)
    }

    pub(super) fn toggle_format_mode(
        &mut self,
        name: &str,
        mode: fn(&mut SketchFormatModes) -> &mut bool,
    ) -> Result<(), String> {
        let read = WireRequest::without_arguments(METHOD_SKETCH_GET_FORMAT_MODES);
        let mut view: SketchFormatModesView =
            serde_json::from_slice(&self.request_reply(&read)?)
                .map_err(|cause| format!("sketch format: expected its API result: {cause}"))?;
        let mode = mode(&mut view.modes);
        *mode = !*mode;
        let state = if *mode { "on" } else { "off" };
        self.request_reply(&WireRequest::new(METHOD_SKETCH_SET_FORMAT_MODES, &view)?)?;
        self.status_message = format!("{name} format is {state}");
        Ok(())
    }

    /// A new sketch command uses the selection and the format of new geometry.
    pub(in crate::runtime) fn prepare_sketch_tool(&mut self, command: &str) {
        if self.active_sketch_tool().is_none() {
            return;
        }
        if command == EDIT_FRAME {
            self.name_sketch_of_frame();
            return self.begin_sketch_frame();
        }
        if command == SKETCH_TEXT {
            self.reload_sketch_text_fields();
        }
        self.frame.point_tool_start_generation = (command == "Sketch.Point")
            .then(|| self.document_state())
            .flatten();
        self.give_format_to_tool(command);
        self.restore_tool_settings(command);
        if let Some(step) = self.workspace.pick_selection_with_sketch_tool() {
            self.follow_sketch_step(command, &step, None);
        }
    }

    /// The Center Point format changes what Point asks for, and the tool gets it after its start.
    fn give_format_to_tool(&mut self, command: &str) {
        self.workspace.apply_sketch_format_to_tool();
        let tool = self.workspace.repl().active_tool();
        if let Some(tool) = tool.filter(|_| command == "Sketch.Point") {
            self.status_message = tool.prompt().to_owned();
        }
    }

    fn restore_tool_settings(&mut self, command: &str) {
        self.follow_dimension_input_mode();
        self.restore_transform_settings(command);
        self.restore_polygon_settings(command);
        self.restore_chamfer_settings(command);
        self.restore_equation_settings(command);
    }

    fn reload_sketch_text_fields(&mut self) {
        let Some((start_angle, font, stretch)) = self.workspace.sketch_text_saved_fields() else {
            return;
        };
        self.workspace
            .edit_active_tool_field("start_angle", PanelValue::Expression(start_angle));
        if !font.is_empty() {
            self.workspace
                .edit_active_tool_field("font", PanelValue::Choice(font));
        }
        self.workspace
            .edit_active_tool_field("stretch", PanelValue::Expression(stretch));
        self.show_sketch_tool_panel();
    }

    /// The sketch that is selected in the browser is the one that gets the new frame.
    fn name_sketch_of_frame(&mut self) {
        let Some(sketch) = self.selected_browser_sketch() else {
            return;
        };
        let sketch = PanelValue::Text(sketch.to_string());
        self.workspace.edit_active_tool_field("sketch", sketch);
        self.show_sketch_tool_panel();
    }

    /// The sketch state that enables the sketch buttons of the window.
    pub(in crate::runtime) fn apply_sketch_state(&self, commands: &mut GuiCommandState) {
        let Some(sketch) = self.active_sketch() else {
            return;
        };
        let idle = self.workspace.repl().active_tool().is_none();
        commands.sketch_at_ready = idle;
        self.apply_selection_window(commands);
        commands.dimension_tool_active = self.dimension_tool_is_active();
        commands.dimension_value_request = self.frame.dimension_value_request;
        commands.active_sketch_constraint = self
            .active_sketch_tool()
            .and_then(|tool| crate::runtime::prompt_modals::constraint_at_cursor(&tool));
        commands.sketch_format_available = idle;
        self.apply_sketch_selection_and_formats(commands, sketch, idle);
    }

    fn apply_sketch_selection_and_formats(
        &self,
        commands: &mut GuiCommandState,
        sketch: DocumentSketchId,
        idle: bool,
    ) {
        let selected = self.workspace.selected_sketch_entities().into_iter();
        commands.sketch_selection.entities = selected
            .map(|entity| (sketch, SketchLocalEntityId(entity)))
            .collect();
        commands.sketch_delete_available = idle && self.selection_can_be_deleted();
        commands.sketch_inference_scope = Some(self.workspace.sketch_inference_scope(sketch.0));
        commands.sketch_formats = self.workspace.sketch_format_modes();
        commands.sketch_triad = self.sketch_triad();
        commands.dimensions_needed = dimensions_needed(commands, sketch);
        commands.center_point_format = commands.sketch_formats.center_point;
    }
}

/// The free sizes and positions of a sketch, from its row in the browser of this frame.
fn dimensions_needed(commands: &GuiCommandState, sketch: DocumentSketchId) -> Option<usize> {
    let rows = &commands.browser.as_ref()?.sketches;
    let row = rows.iter().find(|row| row.id == sketch)?;
    usize::try_from(row.inspection.as_ref().ok()?.dof).ok()
}

/// Text such as "2 sketch entities and 1 sketch constraint".
fn counted(entities: usize, constraints: usize) -> String {
    let part = |count: usize, one: &str, many: &str| match count {
        0 => None,
        1 => Some(format!("1 {one}")),
        _ => Some(format!("{count} {many}")),
    };
    let parts = [
        part(entities, "sketch entity", "sketch entities"),
        part(constraints, "sketch constraint", "sketch constraints"),
    ];
    parts
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" and ")
}
