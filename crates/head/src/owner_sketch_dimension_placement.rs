// SPDX-License-Identifier: GPL-2.0-only
//! Pending over-constraint resolution for placement-time sketch dimensions.
use super::super::*;
use crate::sketch_tool::SketchToolState;
use oblikovati_gui::GuiDimensionAction;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn set_dimension_type(&mut self, kind: &str) -> Result<bool, String> {
        let parsed = crate::sketch_dimension::parse_curve_kind(kind)?;
        let Some(SketchToolState::Dimension(tool)) = self.sketch_tool.as_mut() else {
            return Err("dimension type: expected an active dimension command".into());
        };
        tool.curve_kind_override = Some(parsed);
        Ok(true)
    }
    pub(super) fn dismiss_driven_style_error(&mut self) -> bool {
        self.sketch_memory.driven_style_error.take().is_some()
    }
    pub(super) fn set_sketch_selection_priority(
        &mut self,
        priority: oblikovati_gui::GuiSketchSelectionPriority,
    ) -> bool {
        let changed = self.sketch_memory.selection_priority != priority;
        self.sketch_memory.selection_priority = priority;
        changed
    }
    pub(in crate::owner) fn open_selection_priority_menu(&mut self) {
        self.sketch_memory.selection_priority_menu = self
            .sketch_memory
            .selection_priority_menu
            .wrapping_add(1)
            .max(1);
    }
    pub(in crate::owner) fn annotation_priority_hit(
        &self,
        edit: crate::HeadSketchEdit,
        geometry: &oblikovati_model::sketch::Sketch2D,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<Option<oblikovati_model::sketch::SketchConstraintId>, String> {
        if self.sketch_memory.selection_priority
            != oblikovati_gui::GuiSketchSelectionPriority::Annotation
        {
            return Ok(None);
        }
        Ok(super::owner_precise_input::sketch_context::dimension_hits(
            geometry, edit.plane, pixel, window,
        )?
        .into_iter()
        .next()
        .map(|(_, id)| id))
    }
    pub(super) fn toggle_selected_dimension_driven(&mut self) -> Result<bool, String> {
        use oblikovati_session::selection::SketchPickTarget;
        let edit = self
            .active_sketch_edit()
            .ok_or_else(|| "driven dimension: expected an active sketch".to_string())?;
        let (dimension, currently_driven, over_constrained, measured_expr) = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let dimension = session
                .selected_sketch_picks(edit.sketch)
                .into_iter()
                .find_map(|pick| match pick.target() {
                    SketchPickTarget::Dimension(id) => Some(id),
                    _ => None,
                })
                .ok_or_else(|| "driven dimension: expected a selected dimension".to_string())?;
            let snapshot = session.snapshot();
            let geometry = snapshot
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            let driven = geometry
                .dimension_is_reference(dimension)
                .map_err(|cause| cause.to_string())?;
            let (over_constrained, measured_expr) = if driven {
                let over = snapshot
                    .driving_dimension_would_overconstrain(edit.sketch, dimension)
                    .unwrap_or(false);
                let expr = geometry
                    .measure_dimension(dimension)
                    .ok()
                    .and_then(|q| snapshot.parameters.units().format_display(q).ok());
                (over, expr)
            } else {
                (false, None)
            };
            (dimension, driven, over_constrained, measured_expr)
        };
        self.sketch_memory.context = None;
        if over_constrained {
            self.sketch_memory.driven_style_error =
                Some("Changing this dimension to Normal would over-constrain the sketch.".into());
            return Ok(true);
        }
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .edit_sketch_dimension(
                edit.sketch,
                dimension,
                &oblikovati_model::history::SketchDimensionEdit {
                    target_expression: measured_expr,
                    resolve_once: false,
                    reference: Some(!currently_driven),
                    drive_limits: None,
                },
            )
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
    pub(super) fn dimension_hover_cue(
        &mut self,
        tool: &mut crate::sketch_dimension::SketchDimensionState,
        position: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<(), String> {
        let Some(hit) = self.resolve_sketch_hit(
            tool.edit,
            position,
            window,
            super::sketch_picking::SketchPickFilter::Dimension,
        )?
        else {
            return Ok(());
        };
        let (is_point, midpoint) = self
            .files
            .workspace()
            .session(tool.edit.document)
            .ok()
            .and_then(|s| {
                let sk = s.snapshot().sketches.get(tool.edit.sketch).ok()?;
                let g = sk.geometry();
                let pt = g.point(hit.entity).is_ok();
                let mid = (!pt && s.selected_sketch_picks(tool.edit.sketch).is_empty())
                    .then(|| {
                        crate::sketch_dimension::line_midpoint_hit(
                            g,
                            tool.edit.plane,
                            position,
                            window,
                        )
                        .ok()
                        .flatten()
                    })
                    .flatten();
                Some((pt, mid))
            })
            .unwrap_or((false, None));
        if is_point {
            self.record_dimension_pick_cue(tool.edit, position, hit.position, "Point");
        } else if let Some(mid) = midpoint {
            tool.hovered_midpoint = Some(mid);
            self.record_dimension_pick_cue(tool.edit, position, mid, "Middle Point");
        }
        Ok(())
    }
    pub(super) fn resolve_placement_dimension(
        &mut self,
        action: &GuiDimensionAction,
    ) -> Result<bool, String> {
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
    pub(in crate::owner) fn commit_dimension_value_edit(
        &mut self,
        document: u64,
        value: &oblikovati_gui::GuiDimensionValue,
        auto_scale: bool,
        record_unchanged: bool,
    ) -> Result<(), String> {
        let sketch = oblikovati_model::document_sketch::DocumentSketchId(value.sketch);
        let dim = oblikovati_model::sketch::SketchConstraintId(value.constraint);
        let req = oblikovati_model::history::SketchDimensionEdit {
            target_expression: Some(value.expression.clone()),
            resolve_once: false,
            reference: None,
            drive_limits: None,
        };
        let mut cmds = self.files.commands(document).map_err(|c| c.to_string())?;
        if record_unchanged {
            cmds.edit_sketch_dimension_confirm(sketch, dim, &req, auto_scale)
        } else {
            cmds.edit_sketch_dimension_auto_scale(sketch, dim, &req, auto_scale)
        }
        .map_err(|cause| cause.to_string())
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
