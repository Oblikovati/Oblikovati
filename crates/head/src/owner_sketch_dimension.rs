// SPDX-License-Identifier: GPL-2.0-only
use super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::*;
use crate::{
    HeadSketchEdit, HeadWindow, sketch_dimension::SketchDimensionState,
    sketch_tool::SketchToolState,
};
use oblikovati_gui::GuiDimensionAction;
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};
#[path = "owner_dimension_properties.rs"]
mod dimension_properties;
#[path = "owner_sketch_dimension_placement.rs"]
mod placement_choice;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn apply_dimension_intent(
        &mut self,
        action: &GuiDimensionAction,
    ) -> Result<bool, String> {
        if self
            .placement_state()
            .is_some_and(|tool| tool.pending_dimension.is_some())
        {
            return self.resolve_placement_dimension(action);
        }
        match action {
            GuiDimensionAction::Start => self.start_dimension_tool(),
            GuiDimensionAction::AutoDimension(sub) => self.auto_dimension_command(*sub),
            GuiDimensionAction::SetOrientation(orientation) => {
                self.set_dimension_orientation(orientation)
            }
            GuiDimensionAction::SetType(kind) => self.set_dimension_type(kind),
            GuiDimensionAction::ToggleSelectedDriven => self.toggle_selected_dimension_driven(),
            GuiDimensionAction::DismissStyleError => Ok(self.dismiss_driven_style_error()),
            GuiDimensionAction::SetSelectionPriority(priority) => {
                Ok(self.set_sketch_selection_priority(*priority))
            }
            GuiDimensionAction::OpenProperties => self.open_dimension_properties(),
            GuiDimensionAction::CloseProperties => self.close_dimension_properties(),
            GuiDimensionAction::ApplyProperties(edit) => self.apply_dimension_properties(edit),
            GuiDimensionAction::ApplyDocumentSettings(settings) => {
                self.apply_document_dimension_settings(settings)
            }
            GuiDimensionAction::SetDisplayType(mode) => self.set_dimension_display_type(*mode),
            GuiDimensionAction::Apply {
                id,
                expression,
                driven,
            } => self.accept_dimension_draft(*id, expression, *driven),
            GuiDimensionAction::Cancel { id } => self.cancel_dimension_draft(*id),
        }
    }
    fn start_dimension_tool(&mut self) -> Result<bool, String> {
        self.synchronize_sketch_edit();
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        let serial = self.dimension_serial.checked_add(1).ok_or_else(|| {
            format!(
                "dimension draft sequence {}: expected an available u64 identity",
                self.dimension_serial
            )
        })?;
        self.clear_geometric_picks(edit)?;
        self.dimension_serial = serial;
        self.sketch_tool = Some(SketchToolState::Dimension(Box::new(SketchDimensionState {
            edit,
            generation,
            serial,
            placed: None,
            cursor: None,
            orientation_override: None,
            curve_kind_override: None,
            hovered_midpoint: None,
            picked_midpoint: None,
            proposal: None,
            committed: None,
            refusal: None,
            choice_required: false,
            duplicate_warning: false,
            escape_once_after_accept: false,
        })));
        self.sketch_pick_cue = None;
        self.dimension_prompt(false);
        Ok(true)
    }
    fn set_dimension_orientation(&mut self, orientation: &str) -> Result<bool, String> {
        let measure = crate::sketch_dimension::parse_orientation(orientation)?;
        let Some(SketchToolState::Dimension(tool)) = self.sketch_tool.as_mut() else {
            return Err("dimension orientation: expected an active dimension command".into());
        };
        tool.orientation_override = Some(measure);
        Ok(true)
    }
    fn accept_dimension_draft(
        &mut self,
        id: u64,
        expression: &str,
        driven: bool,
    ) -> Result<bool, String> {
        let tool = self.checked_dimension_draft(id)?;
        let edit = tool.edit;
        let committed = tool.committed.clone();
        let mut request = tool
            .proposal
            .clone()
            .ok_or_else(|| "dimension proposal None: expected a placed request".to_string())?;
        let edited_placed = committed.is_some();
        if let Some(owned) = committed {
            self.edit_placed_dimension(edit, &owned, expression, driven)?;
        } else {
            if !expression.trim().is_empty() {
                request.expression = expression.into();
            }
            request.driven = driven;
            self.validate_dimension_source(edit, &request)?;
            oblikovati_api::client::Client::new(self.document_host())
                .dimension()
                .add(&request)
                .map_err(|cause| cause.to_string())?;
        }
        self.reset_dimension_draft(id)?;
        if edited_placed && let Some(SketchToolState::Dimension(tool)) = self.sketch_tool.as_mut() {
            tool.escape_once_after_accept = true;
        }
        Ok(true)
    }
    fn edit_placed_dimension(
        &mut self,
        edit: HeadSketchEdit,
        owned: &oblikovati_gui::GuiDimensionEdit,
        expression: &str,
        driven: bool,
    ) -> Result<(), String> {
        let target = (!driven && !expression.trim().is_empty() && expression != owned.expression)
            .then(|| expression.to_owned());
        let reference = (driven != owned.driven).then_some(driven);
        if target.is_none() && reference.is_none() {
            return Ok(());
        }
        let auto_scale = self.sketch_options.auto_scale_on_initial_dimension;
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .edit_sketch_dimension_auto_scale(
                edit.sketch,
                oblikovati_model::sketch::SketchConstraintId(owned.constraint),
                &oblikovati_model::history::SketchDimensionEdit {
                    target_expression: target,
                    resolve_once: false,
                    reference,
                    drive_limits: None,
                },
                auto_scale,
            )
            .map_err(|cause| cause.to_string())?;
        Ok(())
    }
    fn cancel_dimension_draft(&mut self, id: u64) -> Result<bool, String> {
        let tool = self.checked_dimension_draft(id)?;
        let duplicate = tool.duplicate_warning;
        let had_committed = tool.committed.is_some();
        let linear = tool.proposal.as_ref().is_some_and(|proposal| {
            proposal.kind == oblikovati_api::types::DIM_CONSTRAINT_DISTANCE.0.as_ref()
                || proposal.kind == oblikovati_api::types::DIM_CONSTRAINT_OFFSET.0.as_ref()
                || proposal.kind == oblikovati_api::types::DIM_CONSTRAINT_RADIUS.0.as_ref()
        });
        if duplicate {
            let edit = tool.edit;
            let _ = self.clear_geometric_picks(edit);
            if let Some(SketchToolState::Dimension(tool)) = self.sketch_tool.as_mut() {
                tool.placed = None;
                tool.proposal = None;
                tool.refusal = None;
                tool.duplicate_warning = false;
                tool.curve_kind_override = None;
            }
            self.dimension_prompt(false);
            return Ok(true);
        }
        self.reset_dimension_draft(id)?;
        if had_committed
            && !linear
            && let Some(SketchToolState::Dimension(tool)) = self.sketch_tool.as_mut()
        {
            tool.escape_once_after_accept = true;
        }
        Ok(true)
    }
    pub(super) fn reset_dimension_draft(&mut self, id: u64) -> Result<(), String> {
        let edit = self
            .dimension_state()
            .filter(|tool| tool.serial == id && tool.placed.is_some())
            .map(|tool| tool.edit)
            .ok_or_else(|| {
                format!("dimension draft {id}: expected the current placed owner draft")
            })?;
        let (serial, generation) = self.next_dimension_draft(edit)?;
        let Some(SketchToolState::Dimension(tool)) = self.sketch_tool.as_mut() else {
            return Err(format!(
                "dimension draft {id}: expected an active dimension command"
            ));
        };
        tool.reset_draft(serial, generation);
        self.dimension_prompt(false);
        Ok(())
    }
    fn next_dimension_draft(&mut self, edit: HeadSketchEdit) -> Result<(u64, u64), String> {
        self.require_edit_document(edit.document)?;
        self.clear_geometric_picks(edit)?;
        let generation = self.capture_sketch_tool_context()?.1;
        let serial = self.dimension_serial.checked_add(1).ok_or_else(|| {
            format!(
                "dimension draft sequence {}: expected an available u64 identity",
                self.dimension_serial
            )
        })?;
        self.dimension_serial = serial;
        Ok((serial, generation))
    }
    fn edit_dimension_on_creation(&self, document: u64) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        Ok(session
            .snapshot()
            .effective_sketch_settings()
            .edit_dimensions_when_created)
    }
    /// The General Dimension command is running, so a click on a label opens that dimension.
    pub(super) fn dimension_tool_active(&self) -> bool {
        matches!(self.sketch_tool, Some(SketchToolState::Dimension(_)))
    }
    pub(super) fn process_dimension_event(
        &mut self,
        mut tool: Box<SketchDimensionState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true
            }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
                command: Some(ViewportKey::Cancel),
                pressed: true,
                ..
            })
        ) {
            if tool.escape_once_after_accept {
                tool.escape_once_after_accept = false;
                self.dimension_prompt(false);
                self.sketch_tool = Some(SketchToolState::Dimension(tool));
                return true;
            }
            let partial = tool.picked_midpoint.take().is_some()
                || (!self.dimension_ready(&tool).unwrap_or(false)
                    && self
                        .files
                        .workspace()
                        .session(tool.edit.document)
                        .is_ok_and(|s| !s.selected_sketch_picks(tool.edit.sketch).is_empty()));
            if partial {
                let _ = self.clear_geometric_picks(tool.edit);
                self.sketch_pick_cue = None;
                tool.orientation_override = None;
                tool.curve_kind_override = None;
                self.dimension_prompt(false);
                self.sketch_tool = Some(SketchToolState::Dimension(tool));
                return true;
            }
            self.sketch_pick_cue = None;
            self.command_notice = Some(match self.clear_geometric_picks(tool.edit) {
                Ok(()) => DesktopCommandNotice::Ready,
                Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
            });
            return true;
        }
        let changed = match self.dimension_event(&mut tool, event, window) {
            Ok(changed) => changed,
            Err(cause) => {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                true
            }
        };
        self.sketch_tool = Some(SketchToolState::Dimension(tool));
        changed
    }
    fn dimension_event(
        &mut self,
        tool: &mut SketchDimensionState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if tool.placed.is_some() || window.navigation_active() {
            return Ok(false);
        }
        if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event {
            let previous = tool.cursor.take();
            tool.hovered_midpoint = None;
            if self.dimension_ready(tool)? {
                tool.cursor = window.sketch_point(position, tool.edit.plane)?;
            } else {
                self.dimension_hover_cue(tool, position, window)?;
            }
            return Ok(previous != tool.cursor);
        }
        let Some((pixel, _)) = ordinary_click(event) else {
            return Ok(false);
        };
        if self.pick_dimension_operand(tool, pixel, window)? {
            return Ok(true);
        }
        if !self.dimension_ready(tool)? {
            return Ok(false);
        }
        let Some(position) = window.sketch_point(pixel, tool.edit.plane)? else {
            return Ok(false);
        };
        tool.placed = Some(position);
        tool.cursor = Some(position);
        self.place_measured_dimension(tool)?;
        Ok(true)
    }
    fn place_measured_dimension(&mut self, tool: &mut SketchDimensionState) -> Result<(), String> {
        let request = match self.dimension_request(tool) {
            Ok(request) => request,
            Err(cause) => {
                tool.placed = None;
                return Err(cause);
            }
        };
        tool.proposal = Some(request.clone());
        let is_duplicate = self
            .files
            .workspace()
            .session(tool.edit.document)
            .ok()
            .and_then(|s| {
                s.snapshot().sketches.get(tool.edit.sketch).ok().map(|sk| {
                    crate::sketch_dimension::duplicate_linear_dimension(sk.geometry(), &request)
                })
            })
            .unwrap_or(false);
        if is_duplicate {
            tool.refusal = Some(oblikovati_gui::DUPLICATE_DIMENSION_REFUSAL.into());
            tool.duplicate_warning = true;
            return Ok(());
        }
        if self.dimension_choice_required(tool, &request)? {
            tool.refusal = Some("This dimension would over-constrain the sketch.".into());
            tool.choice_required = true;
            return Ok(());
        }
        let result = self
            .validate_dimension_source(tool.edit, &request)
            .and_then(|()| {
                oblikovati_api::client::Client::new(self.document_host())
                    .dimension()
                    .add(&request)
                    .map_err(|cause| cause.to_string())
            });
        match result {
            Ok(result) => {
                if !self.edit_dimension_on_creation(tool.edit.document)? {
                    let (serial, generation) = self.next_dimension_draft(tool.edit)?;
                    tool.reset_draft(serial, generation);
                    self.dimension_prompt(false);
                    return Ok(());
                }
                tool.generation = self.capture_sketch_tool_context()?.1;
                let committed = self.created_dimension_edit(tool.edit, result.index);
                self.clear_geometric_picks(tool.edit)?;
                match committed {
                    Ok(edit) => tool.committed = Some(edit),
                    Err(cause) => {
                        tool.placed = None;
                        tool.proposal = None;
                        return Err(cause);
                    }
                }
                tool.refusal = None;
            }
            Err(cause) if cause.contains("redundant equations") => {
                tool.refusal = Some("This dimension would over-constrain the sketch.".into());
                tool.choice_required = true;
                return Ok(());
            }
            Err(cause) => tool.refusal = Some(cause),
        }
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: "Dimension: enter an expression or keep the measured value.".into(),
        });
        Ok(())
    }
    fn created_dimension_edit(
        &self,
        edit: HeadSketchEdit,
        index: i64,
    ) -> Result<oblikovati_gui::GuiDimensionEdit, String> {
        let index = usize::try_from(index)
            .map_err(|_| format!("dimension index {index}: expected a nonnegative index"))?;
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let snapshot = session.snapshot();
        let sketch = snapshot
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?;
        let (constraint, parameter) = sketch
            .geometry()
            .dimensional_constraints()
            .nth(index)
            .ok_or_else(|| format!("dimension index {index}: expected an owned dimension"))?;
        super::dimension_annotations::dimension_annotation(
            snapshot,
            sketch,
            constraint.id,
            parameter,
            self.decimal_comma,
        )?
        .and_then(|label| label.edit)
        .ok_or_else(|| format!("dimension index {index}: expected an editable placed annotation"))
    }
    fn pick_dimension_operand(
        &mut self,
        tool: &mut SketchDimensionState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(hit) =
            self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Dimension)?
        else {
            return Ok(false);
        };
        let (wants, mode, is_point, midpoint) = {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|cause| cause.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(tool.edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            let picks = session.selected_sketch_picks(tool.edit.sketch);
            let is_point = geometry.point(hit.entity).is_ok();
            let midpoint = if !is_point && picks.is_empty() && tool.hovered_midpoint.is_some() {
                crate::sketch_dimension::line_midpoint_hit(
                    geometry,
                    tool.edit.plane,
                    pixel,
                    window,
                )?
            } else {
                None
            };
            let wants = tool.wants(geometry, &picks, hit.entity)?;
            let mode = if picks.is_empty() {
                SelectionClickMode::Replace
            } else {
                SelectionClickMode::Toggle
            };
            (wants, mode, is_point, midpoint)
        };
        if let Some(mid) = midpoint {
            tool.picked_midpoint = Some(mid);
            self.record_dimension_pick_cue(tool.edit, pixel, mid, "Middle Point");
            return Ok(true);
        }
        if !wants {
            return Ok(false);
        }
        self.store_sketch_click(tool.edit, Some(hit.entity), mode)?;
        if is_point && !self.dimension_ready(tool)? {
            self.record_dimension_pick_cue(tool.edit, pixel, hit.position, "Point");
        } else {
            self.sketch_pick_cue = None;
        }
        self.dimension_prompt(self.dimension_ready(tool)?);
        Ok(true)
    }
}
