// SPDX-License-Identifier: GPL-2.0-only

//! Mouse and keyboard input of the active 2D sketch tool (#4308).
//!
//! A click gives the position on the sketch plane under the cursor. Keys go into the size field of
//! the tool, thus the user can type a size between two clicks.

use super::{
    DesktopRuntime, part_panels::point_hits_any_widget, sketch_polygon::POLYGON_MODE,
    sketch_typed_sizes::SizeTyping,
};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_viewport::{VIEWPORT_PROJECTION_MIN_NORMAL_COSINE, ViewportPlaneFrame};
use oblikovati_workspace::DocumentFiles;

/// A click at most this far from an entity selects it.
const PICK_RADIUS_PIXELS: i32 = 8;
const TOOL_PREFIX: &str = "Sketch.";
pub(super) const LINE: &str = "Sketch.Line";
/// The switch of the fillet tool for a radius that no other fillet follows.
const OWN_RADIUS: &str = "equal";
/// These commands change nothing; their result is a text that the user must see.
const REPORT_COMMANDS: [&str; 2] = ["Sketch.Doctor", "Sketch.RegionProperties"];

/// The sketch, and the document state in which its plane was resolved.
type PlaneKey = (DocumentId, DocumentSketchId, u64);

/// Selected closed 2D region in the active `Sketch.RegionProperties` panel (#4430).
#[derive(Clone, Debug)]
pub(super) struct RegionLoopSelection {
    pub(super) label: String,
    pub(super) pending_report: String,
    pub(super) calculated_report: Option<String>,
}

#[derive(Default)]
pub(super) struct SketchToolInput {
    /// The plane of the edited sketch. A mouse move must not evaluate the part again.
    plane: Option<(PlaneKey, ViewportPlaneFrame)>,
    cursor: Option<[i32; 2]>,
    pub(super) typing: SizeTyping,
    /// A press on the last corner of a line chain that waits for its release.
    pub(super) corner_press: Option<[i32; 2]>,
    /// The press that selected an entity while no tool was active.
    pub(super) entity_press: Option<[i32; 2]>,
    /// The press on a free place that can become a selection window.
    pub(super) window_press: Option<super::sketch_window::WindowPress>,
    /// The entities of the last relation that the document refused. The notice of the refusal is
    /// about them, thus they keep the selection color while it is open (parallel-08).
    pub(super) refused: Vec<u64>,
    /// The sides and the mode of the last polygon.
    pub(super) polygon: Vec<(String, PanelValue)>,
    /// The failure that the window tells after the message about the range.
    pub(super) failed_polygon: Option<oblikovati_gui::GuiConstraintDialogKind>,
    /// Line-command AutoProject toggle (enabled by default).
    pub(super) autoproject_disabled: bool,
    /// Selected closed region loop for `Sketch.RegionProperties`.
    pub(super) region_loop: Option<RegionLoopSelection>,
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
        let region_pick = self.active_sketch_tool().as_deref() == Some("Sketch.RegionProperties");
        let is_mark = |bounds| {
            let mut marks = self.frame.marks.shown.iter();
            marks.any(|mark| (region_pick || !mark.dimension) && mark.bounds == bounds)
        };
        let mut widgets = self.frame.accessible_widgets.iter();
        widgets.any(|widget| {
            point_hits_any_widget(std::slice::from_ref(widget), position) && !is_mark(widget.bounds)
        })
    }

    pub(super) fn try_route_sketch_click(&mut self, position: [i32; 2], extend: bool) -> bool {
        if let Some(taken) = self.press_sketch_mark(position, extend) {
            self.note_cursor(position);
            return taken;
        }
        if self.pixel_is_over_ui(position) {
            return false;
        }
        self.note_cursor(position);
        if self.click_is_for_dimension_line(position) {
            return false;
        }
        self.dispatch_sketch_click(position, extend)
    }

    fn dispatch_sketch_click(&mut self, position: [i32; 2], extend: bool) -> bool {
        let waits = self.frame.sketch_move.is_some() || self.active_sketch_tool().is_some();
        if !waits {
            return self.select_in_sketch(position, extend);
        }
        if !self.give_triad_click(position) && !self.holds_last_corner(position) {
            self.give_sketch_click(position);
        }
        true
    }

    pub(super) fn give_sketch_click(&mut self, position: [i32; 2]) {
        self.frame.dimension_edit_stage = false;
        match self.sketch_position(position) {
            Ok((point, radius)) => {
                let near = self.workspace.sketch_entities_near(point, radius);
                let midpoint = self.workspace.sketch_midpoint_entity_near(point, radius);
                self.give_sketch_point(point, radius);
                self.note_sketch_pick_at(position, midpoint, &near);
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
        if self.try_complete_replace_projection_pick(point, radius) {
            return;
        }
        let Some(command) = self.active_sketch_tool() else {
            return;
        };
        if command == "Sketch.RegionProperties" {
            self.pick_region_loop_at(point, radius);
            return;
        }
        if !self.refuses_polygon(&command) && !self.stops_sketch_step(&command, (point, radius)) {
            self.pick_active_sketch_tool(&command, point, radius);
        }
    }

    fn pick_region_loop_at(&mut self, point: [f64; 2], radius: f64) {
        if let Some(report) = self.workspace.pick_sketch_region_report(point, radius) {
            self.frame.sketch_input.region_loop = Some(RegionLoopSelection {
                label: "Sketch Loop1".into(),
                pending_report: report,
                calculated_report: None,
            });
            self.show_sketch_tool_panel();
        }
    }

    pub(super) fn press_sketch_tool_button(&mut self, field_id: &str, value: &PanelValue) -> bool {
        if self.switch_transform_option(field_id, value) {
            return true;
        }
        if !matches!(value, PanelValue::Toggle(true)) {
            return false;
        }
        match (field_id, self.active_sketch_tool().as_deref()) {
            ("update", Some("Sketch.Text")) => {
                self.commit_panel_tool(true);
                true
            }
            ("calculate", Some("Sketch.RegionProperties")) => self.calculate_region_loop(),
            _ => false,
        }
    }

    fn calculate_region_loop(&mut self) -> bool {
        if let Some(loop_sel) = self.frame.sketch_input.region_loop.as_mut() {
            let report = loop_sel.pending_report.clone();
            loop_sel.calculated_report = Some(report.clone());
            self.show_sketch_tool_panel();
            self.status_message = report;
        }
        true
    }

    fn pick_active_sketch_tool(&mut self, command: &str, point: [f64; 2], radius: f64) {
        let (sizes, picks) = (self.kept_sizes(), self.sketch_picks("").len());
        let newest = self.newest_dimension().map(|label| label.constraint);
        let step = self.workspace.pick_with_sketch_tool(point, radius);
        // The document refused the finished tool: its picks are used, and the next click must not
        // add to them.
        self.frame.sketch_input.refused.clear();
        if !step.error.is_empty() && self.sketch_picks("").len() > picks {
            self.frame.sketch_input.refused = self.picked_entities();
            self.restart_sketch_tool(command, Some(sizes.clone()));
        }
        self.follow_sketch_step(command, &step, Some(sizes));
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

    /// The entities of all picks of the active tool; a free position has none.
    fn picked_entities(&self) -> Vec<u64> {
        let picks = self.sketch_picks("").into_iter();
        let entity = |pick: String| pick.split('@').next()?.parse().ok();
        picks.filter_map(entity).collect()
    }

    /// The sizes that stay for the next use of the tool, such as a fillet radius.
    pub(super) fn kept_sizes(&self) -> Vec<(String, PanelValue)> {
        if let Some(values) = self.kept_transform_values() {
            return values;
        }
        let tool = self.workspace.repl().active_tool();
        let controls = tool.map(|tool| panel_controls(tool.panel_spec()));
        let controls = controls.into_iter().flatten();
        controls.filter_map(kept_value).collect()
    }

    /// Show the result of one tool step. `again` starts a completed tool again with these sizes,
    /// because a tool stays active until the user presses Escape.
    pub(super) fn follow_sketch_step(
        &mut self,
        command: &str,
        step: &CommandLineResult,
        again: Option<Vec<(String, PanelValue)>>,
    ) {
        self.frame.sketch_input.typing = SizeTyping::default();
        if !step.error.is_empty() {
            return self.on_panel_commit_err(step.error.clone());
        }
        // The Line command stays active and puts each segment into the sketch.
        if (!step.awaiting || command == LINE)
            && let Err(reason) = self.sync_display_from_workspace()
        {
            self.status_message = reason;
            return;
        }
        self.finish_sketch_step(command, step, again);
    }

    fn finish_sketch_step(
        &mut self,
        command: &str,
        step: &CommandLineResult,
        again: Option<Vec<(String, PanelValue)>>,
    ) {
        if self.advance_primitive(command, !step.awaiting) {
            return;
        }
        if !step.awaiting {
            self.shell.property_panel_mut().keep_recent_values();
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

    pub(super) fn restart_sketch_tool(
        &mut self,
        command: &str,
        sizes: Option<Vec<(String, PanelValue)>>,
    ) {
        let Some(sizes) = sizes else { return };
        if let Err(reason) = self.start_tool_with(command, sizes) {
            self.status_message = reason;
        }
    }

    pub(super) fn show_sketch_tool_panel(&mut self) {
        self.follow_transform_tool();
        self.keep_polygon_settings();
        let prompt = self
            .workspace
            .repl()
            .active_tool()
            .map(|tool| tool.prompt().to_owned());
        if self.active_sketch_tool().as_deref() != Some("Sketch.RegionProperties") {
            self.frame.sketch_input.region_loop = None;
        }
        let Some((mut spec, prompt)) = self.active_tool_panel_spec().zip(prompt) else {
            self.shell.close_property_panel();
            self.status_message = self.sketch_move_stage_prompt().unwrap_or("Ready").into();
            return;
        };
        self.status_message = prompt;
        self.describe_sizes(&mut spec);
        self.shell.update_property_panel(spec);
    }

    /// Build the active REPL tool's property panel spec, refined with live sketch context.
    pub(super) fn active_tool_panel_spec(&self) -> Option<PropertyPanelSpec> {
        let mut spec = self.workspace.repl().active_tool()?.panel_spec();
        self.refine_mirror_panel(&mut spec);
        self.refine_region_properties_panel(&mut spec);
        self.refine_transform_panel(&mut spec);
        Some(spec)
    }

    fn refine_region_properties_panel(&self, spec: &mut PropertyPanelSpec) {
        if spec.command_id != "Sketch.RegionProperties" {
            return;
        }
        if let Some(section) = spec.sections.first_mut() {
            section.controls.extend(region_loop_controls(
                self.frame.sketch_input.region_loop.as_ref(),
            ));
        }
    }

    fn refine_mirror_panel(&self, spec: &mut PropertyPanelSpec) {
        if spec.command_id != "Sketch.Mirror" {
            return;
        }
        let ids: Vec<u64> = self
            .sketch_picks("entities")
            .iter()
            .filter_map(|raw| raw.split('@').next()?.parse::<u64>().ok())
            .collect();
        let allowed = self.mirror_selection_allows_self_symmetric(&ids);
        spec.set_enabled("self_symmetric", allowed);
    }

    fn mirror_selection_allows_self_symmetric(&self, ids: &[u64]) -> bool {
        if ids.len() < 2 {
            return false;
        }
        let Some(placed) = self.active_sketch().and_then(|sid| {
            let part = self.workspace.active_document()?.as_part()?;
            part.document().sketches().get(sid).ok()
        }) else {
            return false;
        };
        let geom = placed.geometry();
        let has_spline = ids.iter().any(|&id| {
            geom.splines()
                .iter()
                .any(|s| s.id().0 == id || s.points().iter().any(|p| p.0 == id))
        });
        has_spline
            || (!geom.splines().is_empty() && geom.lines().iter().any(|l| ids.contains(&l.id.0)))
    }

    /// OK, Apply, or Enter: finish the tool with the picks that it has.
    pub(super) fn finish_sketch_tool(&mut self, keep_open: bool) {
        let Some(command) = self.active_sketch_tool() else {
            return;
        };
        if self.answer_transform_page(true)
            || self.refuses_short_spline(&command)
            || self.refuses_pattern_value(&command)
        {
            return;
        }
        let sizes = keep_open.then(|| self.kept_sizes());
        let step = self.workspace.submit_command_line("");
        if self.shows_refused_rotation(&step.error) {
            return;
        }
        self.follow_sketch_step(&command, &step, sizes);
    }
}

pub(super) fn panel_controls(spec: PropertyPanelSpec) -> impl Iterator<Item = PanelControlSpec> {
    spec.sections
        .into_iter()
        .flat_map(|section| section.controls)
}

fn region_loop_controls(selected: Option<&RegionLoopSelection>) -> Vec<PanelControlSpec> {
    let calc = |enabled| PanelControlSpec::Button {
        id: "calculate".into(),
        label: "Calculate".into(),
        enabled,
    };
    let Some(loop_sel) = selected else {
        return vec![calc(false)];
    };
    let mut controls = vec![region_note("selected_loop", &loop_sel.label), calc(true)];
    if let Some(report) = &loop_sel.calculated_report {
        controls.push(region_note("region_report", report));
    }
    controls
}

fn region_note(id: &str, text: &str) -> PanelControlSpec {
    PanelControlSpec::Note {
        id: id.into(),
        text: text.into(),
    }
}

/// The value of a control that stays for the next use of its tool.
fn kept_value(control: PanelControlSpec) -> Option<(String, PanelValue)> {
    match control {
        PanelControlSpec::QuantityInput { id, expression, .. } => {
            Some((id, PanelValue::Expression(expression)))
        }
        // Fillets stay independent until the user changes the switch.
        PanelControlSpec::Toggle { id, checked, .. } if id == OWN_RADIUS => {
            Some((id, PanelValue::Toggle(checked)))
        }
        PanelControlSpec::EnumChoice { id, selected, .. } if id == POLYGON_MODE => {
            Some((id, PanelValue::Choice(selected)))
        }
        _ => None,
    }
}
