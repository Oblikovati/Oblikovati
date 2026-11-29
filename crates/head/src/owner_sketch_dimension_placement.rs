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
