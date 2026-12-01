// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    HeadWindow,
    placement_input::{PlacementAction, SketchPlacementState},
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityId, SketchPlacementRecipe},
};
use oblikovati_viewport::ViewportEvent;
#[path = "owner_tangent_arc.rs"]
mod tangent_arc;
#[path = "owner_tangent_circle.rs"]
mod tangent_circle;
enum PlacementWindow<'a> {
    Shared(&'a dyn HeadWindow),
    Live(&'a mut dyn HeadWindow),
}
impl PlacementWindow<'_> {
    fn shared(&self) -> &dyn HeadWindow {
        match self {
            Self::Shared(window) => *window,
            Self::Live(window) => &**window,
        }
    }
}
impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn point_vertex_under_pointer(
        &self,
        tool: &SketchPlacementState,
        window: &dyn HeadWindow,
        pixel: [i32; 2],
    ) -> Result<Option<([f64; 2], SketchEntityId)>, String> {
        let settings = self
            .files
            .workspace()
            .session(tool.document)
            .map_err(|cause| cause.to_string())?
            .snapshot()
            .effective_sketch_settings();
        if !settings.infer_constraints || !settings.auto_apply_constraints {
            return Ok(None);
        }
        self.vertex_under_pointer(tool, window, pixel)
    }
    /// Activate slot placement on an explicitly selected sketch; example: `owner.start_slot_placement(document,sketch,0.5)?`.
    pub fn start_slot_placement(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        width: f64,
    ) -> Result<(), String> {
        self.start_sketch_placement(
            document,
            sketch,
            crate::SketchPlacementTool::StraightSlot { width },
        )
    }
    /// Start one recipe tool on the selected sketch; example: `owner.start_sketch_placement(document,sketch,SketchPlacementTool::Rectangle)?`.
    pub fn start_sketch_placement(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        kind: crate::SketchPlacementTool,
    ) -> Result<(), String> {
        self.require_placement_target(document, sketch, kind)?;
        self.require_format_tool(kind)?;
        let plane = self.resolve_edit(document, sketch)?.plane;
        self.retire_sketch_tool()?;
        self.require_edit_document(document)?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let mut tool = SketchPlacementState::new(document, sketch, generation, plane, kind)?;
        tool.formats = self.sketch_formats.clone();
        tool.center_point = self.sketch_memory.center_point;
        self.sketch_memory.triad = None;
        self.sketch_memory.triad_pick = None;
        self.select_placement_sketch(document, sketch)?;
        tool.committing_value_dimensions = self.sketch_options.create_dimensions_on_value_input;
        self.placement_notice(tool.prompt());
        self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Placement(Box::new(
            tool,
        )));
        Ok(())
    }
    /// Inspect the exact current cursor recipe without allocating model IDs; example: `owner.placement_preview()`.
    pub fn placement_preview(&self) -> Option<&SketchPlacementRecipe> {
        self.placement_state()
            .filter(|tool| self.placement_context_valid(tool))
            .and_then(|tool| tool.preview.as_ref())
    }
    /// Test whether the selected placement tool is waiting for points; example: `owner.placement_active()`.
    pub fn placement_active(&self) -> bool {
        self.placement_state()
            .is_some_and(|tool| self.placement_context_valid(tool))
    }
    pub(super) fn process_placement_inputs(
        &mut self,
        inputs: &[ViewportEvent],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        self.process_placement_inputs_using(inputs, PlacementWindow::Shared(window))
    }
    pub(super) fn process_live_placement_inputs(
        &mut self,
        inputs: &[ViewportEvent],
        window: &mut dyn HeadWindow,
    ) -> Result<bool, String> {
        self.process_placement_inputs_using(inputs, PlacementWindow::Live(window))
    }
    fn process_placement_inputs_using(
        &mut self,
        inputs: &[ViewportEvent],
        mut window: PlacementWindow<'_>,
    ) -> Result<bool, String> {
        let mut changed = self.synchronize_sketch_edit();
        let mut retired = self.check_sketch_tool_context();
        changed |= retired;
        for input in inputs {
            changed |= match &mut window {
                PlacementWindow::Shared(_) => self.process_document_inputs(&[*input])?,
                PlacementWindow::Live(window) => {
                    self.process_document_inputs_with_window(&[*input], &mut **window)?
                }
            };
            let retired_now = self.check_sketch_tool_context();
            changed |= retired_now;
            if retired || retired_now {
                retired = false;
                continue;
            }
            changed |= self.process_sketch_tool_event(*input, window.shared());
        }
        Ok(changed)
    }
    pub(super) fn placement_context_valid(&self, tool: &SketchPlacementState) -> bool {
        self.sketch_context_valid(tool.document, tool.sketch, tool.generation)
    }
    pub(super) fn process_placement_event(
        &mut self,
        mut tool: Box<SketchPlacementState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        match self.triad_pick_event(&mut tool, event, window) {
            Ok(false) => {}
            outcome => {
                if let Err(cause) = outcome {
                    self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
                }
                self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Placement(tool));
                return true;
            }
        }
        if tool.pending_dimension.is_some() {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Placement(tool));
            return false;
        }
        if super::sketch_tools_gui::spline_placement::is_spline_tool(tool.tool) {
            let completed = self.process_spline_placement_event(&mut tool, event, window);
            if !completed {
                self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Placement(tool));
            }
            return true;
        }
        let action = tool.event(event);
        if matches!(action, PlacementAction::Cancel) {
            // Whatever was placed is already its own step; the sketch is at rest again.
            self.command_notice = Some(DesktopCommandNotice::Ready);
            if tool.tool == crate::SketchPlacementTool::Point
                && let Some(pixel) = tool.cursor_pixel
            {
                let _ = self.refresh_ready_hover(pixel, window);
            }
            return true;
        }
        let changed = !matches!(action, PlacementAction::Idle);
        let completed = self.apply_placement_action(&mut tool, window, action);
        if !completed {
            self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Placement(tool));
        }
        changed
    }
    fn apply_placement_action(
        &mut self,
        tool: &mut SketchPlacementState,
        window: &dyn HeadWindow,
        action: PlacementAction,
    ) -> bool {
        match action {
            PlacementAction::FinishLine => {
                // Ready again: accepted segments stay, a pending preview goes with the command.
                self.command_notice = Some(DesktopCommandNotice::Ready);
                true
            }
            PlacementAction::RestartLine => {
                self.restart_line_chain(tool);
                false
            }
            action if tool.tool == crate::SketchPlacementTool::Line => {
                self.apply_line_action(tool, window, action);
                false
            }
            PlacementAction::FieldsChanged => {
                self.refresh_placement_fields(tool);
                false
            }
            PlacementAction::CommitFields => self.commit_placement_fields(tool),
            PlacementAction::Cursor { pixel, place } => {
                self.placement_cursor(tool, window, pixel, place)
            }
            _ => false,
        }
    }
    fn apply_line_action(
        &mut self,
        tool: &mut SketchPlacementState,
        window: &dyn HeadWindow,
        action: PlacementAction,
    ) {
        let result = match action {
            PlacementAction::Cursor { pixel, place } => {
                self.line_pointer(tool, window, pixel, place)
            }
            PlacementAction::FieldsChanged => self.refresh_line_fields(tool),
            PlacementAction::CommitFields => self.commit_line_fields(tool),
            _ => Ok(()),
        };
        if let Err(cause) = result {
            tool.abandon_press();
            self.rearm_line_after_failure(tool);
            self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
        }
    }
    fn commit_placement_fields(&mut self, tool: &mut SketchPlacementState) -> bool {
        self.commit_typed_shape(tool).unwrap_or_else(|cause| {
            self.record_placement_failure(tool, cause);
            false
        })
    }
    /// A value that does not evaluate holds its place; a shrugged-off zero drops the shape.
    fn commit_typed_shape(&mut self, tool: &mut SketchPlacementState) -> Result<bool, String> {
        self.evaluate_placement_fields(tool)?;
        if tool.fields_invalid() {
            return Ok(false);
        }
        if !tool.enter_finishes_shape() {
            if tool.accept_typed_stage()? {
                self.evaluate_placement_fields(tool)?;
                if tool.at_finishing_stage() {
                    self.refresh_placement_fields(tool);
                }
                self.placement_notice(tool.prompt());
            }
            return Ok(false);
        }
        if tool.typed_size_is_zero() {
            let generation = self
                .files
                .workspace()
                .session(tool.document)
                .map_err(|cause| cause.to_string())?
                .generation();
            tool.restart(generation);
            self.placement_notice(tool.prompt());
            return Ok(false);
        }
        let recipe = if !tool.placement_field_range().is_empty() {
            tool.typed_seed_recipe(&self.sketch_construction)?
        } else {
            tool.preview.clone()
        };
        let completed = self.commit_placement_cursor(tool, recipe)?;
        self.placement_notice(tool.prompt());
        Ok(completed)
    }
    /// Evaluate each typed field against the document's parameters; example: after a key.
    fn evaluate_placement_fields(&self, tool: &mut SketchPlacementState) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(tool.document)
            .map_err(|cause| cause.to_string())?;
        let parameters = &session.snapshot().parameters;
        let least_radius = tool.least_typed_radius();
        let kind = tool.tool;
        tool.evaluate_line_values(&|index, source| {
            let value = parameters
                .evaluate_scalar_expression(source, kind.typed_field_dimension(index))
                .ok()?
                .value;
            (kind.typed_value_is_usable(index, value) && value >= least_radius).then_some(value)
        });
        Ok(())
    }
    pub(super) fn refresh_placement_fields(&mut self, tool: &mut SketchPlacementState) {
        tool.resolved_preview = None;
        if let Err(cause) = self.evaluate_placement_fields(tool) {
            self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
            return;
        }
        tool.refresh_stage_preview(&self.sketch_construction);
        match self.resolved_placement_preview(tool) {
            Ok(preview) => {
                tool.resolved_preview = preview;
                self.placement_notice(tool.field_prompt());
            }
            Err(_) if tool.tool.allows_invalid_width_preview() => {
                self.placement_notice(tool.field_prompt());
            }
            Err(cause) => {
                self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
            }
        }
    }
    fn placement_cursor(
        &mut self,
        tool: &mut SketchPlacementState,
        window: &dyn HeadWindow,
        pixel: [i32; 2],
        place: bool,
    ) -> bool {
        if tool.tool == crate::SketchPlacementTool::TangentArc {
            return self.tangent_arc_cursor(tool, window, pixel, place);
        }
        if tool.tool == crate::SketchPlacementTool::TangentCircle {
            return self.tangent_circle_cursor(tool, window, pixel, place);
        }
        tool.cursor_pixel = Some(pixel);
        if place && tool.tool == crate::SketchPlacementTool::Point {
            if let Err(cause) = self.place_point_at_pointer(tool, window, pixel) {
                tool.abandon_press();
                self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
            }
            return false;
        }
        let snap_vertex = tool.midpoint_awaits_center()
            || (matches!(
                tool.tool,
                crate::SketchPlacementTool::Circle
                    | crate::SketchPlacementTool::MidpointLine
                    | crate::SketchPlacementTool::Ellipse
            ) && self.sketch_options.snap_to_points);
        let acquired = if tool.tool == crate::SketchPlacementTool::Point {
            self.point_vertex_under_pointer(tool, window, pixel)
        } else if place && snap_vertex {
            self.vertex_under_pointer(tool, window, pixel)
        } else {
            Ok(None)
        };
        let outcome = acquired
            .and_then(|vertex| {
                tool.cursor_vertex = vertex;
                if snap_vertex && vertex.is_some() {
                    Ok(vertex.map(|(position, _)| position))
                } else {
                    self.placement_cursor_point(tool, window, pixel)
                }
            })
            .and_then(|point| tool.cursor(point, place, &self.sketch_construction))
            .and_then(|recipe| {
                tool.resolved_preview = match self.resolved_placement_preview(tool) {
                    Ok(preview) => preview,
                    Err(_) if !place && tool.tool == crate::SketchPlacementTool::SlotOverall => {
                        None
                    }
                    Err(cause) => return Err(cause),
                };
                self.commit_placement_cursor(tool, recipe)
            });
        match outcome {
            Ok(true) => {
                self.placement_notice(format!("{} placed.", tool.tool.name()));
                true
            }
            Ok(false) => {
                self.placement_notice(tool.field_prompt());
                false
            }
            Err(cause) => {
                tool.abandon_press();
                self.record_placement_failure(tool, cause);
                false
            }
        }
    }
    fn commit_placement_cursor(
        &mut self,
        tool: &mut SketchPlacementState,
        recipe: Option<SketchPlacementRecipe>,
    ) -> Result<bool, String> {
        let Some(recipe) = recipe else {
            return Ok(false);
        };
        if tool.tool == crate::SketchPlacementTool::Point {
            self.commit_point(tool, recipe.points[0], None)?;
            return Ok(false);
        }
        let locks = tool.locks_for(&recipe)?;
        self.commit_pending_recipe(tool, recipe, locks)
    }
    pub(super) fn commit_pending_recipe(
        &mut self,
        tool: &mut SketchPlacementState,
        recipe: SketchPlacementRecipe,
        locks: Vec<Option<oblikovati_model::history::SketchPlacementFieldLock>>,
    ) -> Result<bool, String> {
        use super::placement::PlacementFailure;
        if self.is_editing_block(tool.document, tool.sketch) {
            self.commit_recipe_to_editing_block(tool.document, tool.sketch, &recipe)?;
        } else {
            match self.try_commit_sketch_placement(tool.document, tool.sketch, &recipe, &locks) {
                Ok(_) => {}
                Err(PlacementFailure::Choice(index)) => {
                    let placement =
                        crate::placement_input::PendingDimensionPlacement::Recipe { recipe, locks };
                    self.set_pending_dimension(tool, index, placement)?;
                    return Ok(false);
                }
                Err(PlacementFailure::Other(error)) => return Err(error),
            }
        }
        let session = self
            .files
            .workspace()
            .session(tool.document)
            .map_err(|e| e.to_string())?;
        tool.restart(session.generation());
        Ok(false)
    }
    pub(super) fn set_pending_dimension(
        &mut self,
        tool: &mut SketchPlacementState,
        index: usize,
        placement: crate::placement_input::PendingDimensionPlacement,
    ) -> Result<(), String> {
        self.dimension_serial = self.dimension_serial.checked_add(1).ok_or_else(|| {
            "dimension choice sequence exhausted: expected an available id".to_string()
        })?;
        tool.abandon_press();
        tool.pending_dimension = Some(crate::placement_input::PendingDimensionChoice {
            id: self.dimension_serial,
            index,
            placement,
        });
        Ok(())
    }
    /// Feed an exact point to any placement command, as a click there would.
    pub(super) fn place_exact_point(
        &mut self,
        tool: &mut SketchPlacementState,
        position: [f64; 2],
    ) -> Result<(), String> {
        tool.cursor_vertex = None;
        let recipe = tool.cursor(Some(position), true, &self.sketch_construction)?;
        self.commit_placement_cursor(tool, recipe)?;
        self.placement_notice(tool.prompt());
        Ok(())
    }
    pub(super) fn placement_notice(&mut self, message: String) {
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt { message });
    }
    fn require_placement_target(
        &self,
        document: u64,
        sketch: DocumentSketchId,
        kind: crate::SketchPlacementTool,
    ) -> Result<(), String> {
        kind.validate()?;
        if let Some(edit) = self.active_sketch_edit()
            && (edit.document, edit.sketch) != (document, sketch)
        {
            return Err(format!(
                "placement document {document}, sketch {sketch:?}: expected active sketch {:?}",
                edit
            ));
        }
        if self
            .placement_state()
            .is_some_and(|tool| self.placement_context_valid(tool))
        {
            return Ok(());
        }
        self.require_edit_document(document)
    }
}
