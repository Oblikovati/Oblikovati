// SPDX-License-Identifier: GPL-2.0-only
//! The question of Move after the base point, its selection, and its settings (#4430).

use super::DesktopRuntime;
use oblikovati_api::{
    types::{
        SKETCH_MOVE_DIMENSION_ALWAYS, SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
        SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SKETCH_MOVE_GEOMETRIC_ALWAYS,
        SKETCH_MOVE_GEOMETRIC_NEVER, SKETCH_MOVE_GEOMETRIC_PROMPT, SketchMoveDimensionPolicy,
        SketchMoveGeometricPolicy,
    },
    wire::PlanSketchMoveResult,
};
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane};
use oblikovati_foundation::{ApplicationPrompt, Dimension};
use oblikovati_gui::{
    GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage, GuiSketchMoveStatus,
};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

/// The two directions of the sketch, in centimeters. The end point is not known when Move asks,
/// thus a relation that stops one of them can stop the move.
const TRIAL_MOVES: [[f64; 2]; 2] = [[0.1, 0.0], [0.0, 0.1]];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the question that the selected geometry needs. False when Move can continue.
    pub(super) fn ask_before_move(&mut self) -> bool {
        match self.move_question() {
            Some(GuiSketchMoveStage::ConfirmConstraintRemoval) => {
                self.request_sketch_move_constraint_removal();
                !self.frame.sketch_move_approved_geom
            }
            Some(stage) => {
                if let Some(status) = self.frame.sketch_move.as_mut() {
                    status.stage = stage;
                }
                self.status_message = self.resting_status();
                true
            }
            None => false,
        }
    }

    /// A dimension keeps its relation and only gets a new value, thus its question comes first.
    fn move_question(&mut self) -> Option<GuiSketchMoveStage> {
        // A copy leaves the picked geometry and its relations as they are.
        if self.moves_a_copy() {
            return None;
        }
        let plans: Vec<_> = TRIAL_MOVES
            .into_iter()
            .filter_map(|by| self.trial_move(by))
            .collect();
        if plans.iter().any(relaxes_dimension) {
            return Some(GuiSketchMoveStage::ConfirmDimRelax);
        }
        let asks = plans.iter().any(removes_relation);
        asks.then_some(GuiSketchMoveStage::ConfirmConstraintRemoval)
    }

    /// The relations that Move removes in one of its two directions.
    pub(super) fn relations_that_move_removes(&mut self) -> Vec<u64> {
        let plans = TRIAL_MOVES.map(|by| self.trial_move(by));
        let changes = plans
            .into_iter()
            .flatten()
            .filter_map(|plan| plan.geometric);
        let removed = changes.flatten().map(|change| change.index);
        let id = |index| self.open_sketch_relation(usize::try_from(index).ok()?);
        removed.filter_map(id).collect()
    }

    /// The identity of the relation at `index` in the open sketch. The index does not count dimensions.
    fn open_sketch_relation(&self, index: usize) -> Option<u64> {
        let part = self.workspace.active_document()?.as_part()?.document();
        let placed = part.sketches().get(self.active_sketch()?).ok()?;
        let row = placed.geometry().geometric_constraints().nth(index)?;
        Some(row.id.0)
    }

    /// The base point of Move, while it waits for the end point.
    pub(super) fn base_of_waiting_move(&self) -> Option<[f64; 2]> {
        let status = self.frame.sketch_move?;
        let base = self.frame.sketch_move_base;
        base.filter(|_| status.stage == GuiSketchMoveStage::Target)
    }

    /// The strokes with the moved geometry at the pointer, while Move waits for the end point.
    pub(super) fn with_moved_geometry(
        &self,
        strokes: Arc<dyn SketchOverlaySampler>,
        plane: SketchRenderPlane,
        pointer: Option<([f64; 2], f64)>,
    ) -> Arc<dyn SketchOverlaySampler> {
        let (Some(base), Some((at, radius))) = (self.base_of_waiting_move(), pointer) else {
            return strokes;
        };
        let end = self.snapped_to_point(at, radius);
        let by = [end[0] - base[0], end[1] - base[1]];
        let moved = (self.frame.sketch_move_picked.as_slice(), by);
        self.workspace.preview_sketch_move(strokes, plane, moved)
    }

    fn trial_move(&mut self, by: [f64; 2]) -> Option<PlanSketchMoveResult> {
        let sketch = self.active_sketch_index()?;
        let entities = self.frame.sketch_move_picked.clone();
        self.plan_sketch_move(sketch, entities, by).ok()
    }

    /// The user sees the items of Move in the color of the selection.
    pub(super) fn show_move_selection(&mut self) {
        self.workspace.clear_selection();
        for entity in &self.frame.sketch_move_picked {
            self.workspace.select_sketch_entity(*entity, true);
        }
        self.frame.scene_dirty = true;
    }

    /// End the Move session. The next one starts with the same settings.
    pub(super) fn finish_sketch_move_session(&mut self) {
        let Some(status) = self.frame.sketch_move.take() else {
            return;
        };
        self.frame.sketch_move_settings = Some(first_stage(status));
        self.clear_move_picks();
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::RemoveSketchConstraintsOnMove);
        self.status_message = self.resting_status();
    }

    pub(super) fn clear_move_picks(&mut self) {
        self.frame.sketch_move_picked.clear();
        self.frame.sketch_move_base = None;
        self.frame.sketch_move_approved_geom = false;
        self.frame.sketch_move_declined_geom = false;
        self.frame.sketch_move_released.clear();
        self.show_move_selection();
    }

    /// A typed place of Precise Input, in the length unit of the document.
    pub(super) fn give_typed_place_to_move(&mut self, place: [f64; 2]) -> Result<(), String> {
        let stage = self.frame.sketch_move.map(|status| status.stage);
        if !matches!(
            stage,
            Some(GuiSketchMoveStage::Base | GuiSketchMoveStage::Target)
        ) {
            return Err(format!(
                "Precise Input {place:?}: expected Move to wait for a point; select the geometry first"
            ));
        }
        let units = self.sketch_units()?;
        let place = place.map(|at| units.from_preferred(at, Dimension::Length).value);
        self.note_sketch_move_pick(place, 0.0);
        Ok(())
    }

    /// The sketch point or the corner of an image that the user clicked, or the place of the click.
    pub(super) fn snapped_to_point(&self, place: [f64; 2], radius: f64) -> [f64; 2] {
        let corner = || self.workspace.sketch_image_corner_near(place, radius);
        let near = self.workspace.sketch_point_near(place, radius);
        near.or_else(corner).unwrap_or(place)
    }

    pub(super) fn move_status_or_first(&self) -> GuiSketchMoveStatus {
        let kept = self.frame.sketch_move.or(self.frame.sketch_move_settings);
        kept.unwrap_or_else(first_sketch_move_status)
    }

    pub(super) fn move_wire_policies(
        &self,
    ) -> (SketchMoveDimensionPolicy, SketchMoveGeometricPolicy) {
        let status = self.move_status_or_first();
        let dimension = match status.dim_policy {
            GuiSketchMoveDimPolicy::Never => SKETCH_MOVE_DIMENSION_NEVER,
            GuiSketchMoveDimPolicy::Prompt => SKETCH_MOVE_DIMENSION_PROMPT,
            GuiSketchMoveDimPolicy::IfNoEquation => SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
            GuiSketchMoveDimPolicy::Always => SKETCH_MOVE_DIMENSION_ALWAYS,
        };
        let geometric = match status.geom_policy {
            GuiSketchMoveGeomPolicy::Never => SKETCH_MOVE_GEOMETRIC_NEVER,
            GuiSketchMoveGeomPolicy::Prompt => SKETCH_MOVE_GEOMETRIC_PROMPT,
            GuiSketchMoveGeomPolicy::Always => SKETCH_MOVE_GEOMETRIC_ALWAYS,
        };
        (dimension, geometric)
    }
}

fn relaxes_dimension(plan: &PlanSketchMoveResult) -> bool {
    let mut changes = plan.dimensions.iter().flatten();
    changes.any(|change| change.approval_required)
}

fn removes_relation(plan: &PlanSketchMoveResult) -> bool {
    let mut changes = plan.geometric.iter().flatten();
    changes.any(|change| change.approval_required)
}

fn first_stage(status: GuiSketchMoveStatus) -> GuiSketchMoveStatus {
    GuiSketchMoveStatus {
        stage: GuiSketchMoveStage::Geometry,
        selection_count: 0,
        ..status
    }
}

fn first_sketch_move_status() -> GuiSketchMoveStatus {
    GuiSketchMoveStatus {
        stage: GuiSketchMoveStage::Geometry,
        selection_count: 0,
        optimize_single: true,
        copy: false,
        dim_policy: GuiSketchMoveDimPolicy::Prompt,
        geom_policy: GuiSketchMoveGeomPolicy::Prompt,
    }
}
