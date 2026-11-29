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
            GuiDimensionAction::Apply {
                id,
                expression,
                driven,
            } => self.accept_dimension_draft(*id, expression, *driven),
            GuiDimensionAction::Cancel { id } => self.cancel_dimension_draft(*id),
        }
    }
    fn resolve_placement_dimension(&mut self, action: &GuiDimensionAction) -> Result<bool, String> {
        let (id, accept) = match action {
            GuiDimensionAction::Apply {
                id, driven: true, ..
            } => (*id, true),
            GuiDimensionAction::Cancel { id } => (*id, false),
            _ => {
                return Err(format!(
                    "dimension choice {action:?}: expected driven or cancel"
                ));
            }
        };
        let valid = self
            .placement_state()
            .is_some_and(|tool| self.placement_context_valid(tool));
        if !valid {
            return Err(format!(
                "dimension choice {id}: expected the current active sketch generation"
            ));
        }
        let Some(SketchToolState::Placement(mut tool)) = self.sketch_tool.take() else {
            return Err("dimension choice: expected an active placement".into());
        };
        let result = self.apply_placement_dimension_choice(&mut tool, id, accept);
        self.sketch_tool = Some(SketchToolState::Placement(tool));
        result
    }
    fn apply_placement_dimension_choice(
        &mut self,
        tool: &mut crate::placement_input::SketchPlacementState,
        id: u64,
        accept: bool,
    ) -> Result<bool, String> {
        if !tool
            .pending_dimension
            .as_ref()
            .is_some_and(|choice| choice.id == id)
        {
            return Err(format!(
                "dimension choice {id}: expected the current choice"
            ));
        }
        let Some(choice) = tool.pending_dimension.take() else {
            return Err(format!("dimension choice {id}: expected a pending choice"));
        };
        if accept {
            let original = choice.clone();
            if let Err(error) = self.accept_placement_dimension(tool, choice) {
                tool.pending_dimension = Some(original);
                return Err(error);
            }
        }
        Ok(true)
    }
    fn accept_placement_dimension(
        &mut self,
        tool: &mut crate::placement_input::SketchPlacementState,
        choice: crate::placement_input::PendingDimensionChoice,
    ) -> Result<(), String> {
        use crate::placement_input::PendingDimensionPlacement;
        match choice.placement {
            PendingDimensionPlacement::Recipe { recipe, mut locks } => {
                placement_reference_lock(&mut locks, choice.index)?;
                self.commit_pending_recipe(tool, recipe, locks)?;
            }
            PendingDimensionPlacement::Line { mut input, pixel } => {
                placement_reference_lock(&mut input.locks, choice.index)?;
                self.commit_line_input(tool, &input, pixel)?;
            }
        }
        Ok(())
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
            proposal: None,
            committed: None,
            refusal: None,
            choice_required: false,
            escape_once_after_accept: false,
        })));
        self.dimension_prompt(false);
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
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .edit_sketch_dimension(
                edit.sketch,
                oblikovati_model::sketch::SketchConstraintId(owned.constraint),
                &oblikovati_model::history::SketchDimensionEdit {
                    target_expression: target,
                    resolve_once: false,
                    reference,
                    drive_limits: None,
                },
            )
            .map_err(|cause| cause.to_string())?;
        Ok(())
    }
    fn cancel_dimension_draft(&mut self, id: u64) -> Result<bool, String> {
        self.checked_dimension_draft(id)?;
        self.reset_dimension_draft(id)?;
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
            if self.dimension_ready(tool)? {
                tool.cursor = window.sketch_point(position, tool.edit.plane)?;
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
        )?
        .and_then(|label| label.edit)
        .ok_or_else(|| format!("dimension index {index}: expected an editable placed annotation"))
    }
    fn pick_dimension_operand(
        &mut self,
        tool: &SketchDimensionState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(hit) =
            self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Dimension)?
        else {
            return Ok(false);
        };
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
        if !tool.wants(geometry, &picks, hit.entity)? {
            return Ok(false);
        }
        let mode = if picks.is_empty() {
            SelectionClickMode::Replace
        } else {
            SelectionClickMode::Toggle
        };
        self.store_sketch_click(tool.edit, Some(hit.entity), mode)?;
        self.dimension_prompt(self.dimension_ready(tool)?);
        Ok(true)
    }
    fn dimension_prompt(&mut self, ready: bool) {
        let message = if ready {
            "Dimension: click to place the label, or select a second line for an angle."
        } else {
            "Dimension: select points, a line, a circle, an arc, an ellipse, or two lines. Escape cancels."
        };
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: message.into(),
        });
    }
}

fn placement_reference_lock(
    locks: &mut [Option<oblikovati_model::history::SketchPlacementFieldLock>],
    index: usize,
) -> Result<(), String> {
    let lock = locks
        .get_mut(index)
        .and_then(Option::as_mut)
        .ok_or_else(|| format!("dimension choice field {index}: expected a lock"))?;
    lock.reference = true;
    Ok(())
}
