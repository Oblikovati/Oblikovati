// SPDX-License-Identifier: GPL-2.0-only
//! Interactive `Sketch.Move` state machine: hit-testing, `Base` stage, per-entity constraint
//! checks, and `sketch.planMove`/`sketch.commitMove` execution on [`DesktopRuntime`] (#4307).

use super::{DesktopRuntime, sketch_panel_commit::call_host_raw};
use oblikovati_api::{
    types::{
        SKETCH_MOVE_DIMENSION_ALWAYS, SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
        SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SKETCH_MOVE_GEOMETRIC_ALWAYS,
        SKETCH_MOVE_GEOMETRIC_NEVER, SKETCH_MOVE_GEOMETRIC_PROMPT, SketchMoveDimensionPolicy,
        SketchMoveGeometricPolicy,
    },
    wire::{
        CommitSketchMoveArgs, METHOD_SKETCH_COMMIT_MOVE, METHOD_SKETCH_PLAN_MOVE,
        PlanSketchMoveArgs, PlanSketchMoveResult,
    },
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{ApplicationPrompt, Dimension, Quantity, UnitsOfMeasure};
use oblikovati_gui::{
    GuiSketchMoveAction, GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage,
    GuiSketchMoveStatus, SketchPanelKind,
};
use oblikovati_workspace::DocumentFiles;

const MOVE_PICK_RADIUS_CM: f64 = 0.5;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Request the sketch Move constraint-removal confirmation modal unless suppressed.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_head::runtime::DesktopRuntime;
    /// use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.request_sketch_move_constraint_removal();
    /// ```
    pub fn request_sketch_move_constraint_removal(&mut self) {
        let suppressed =
            self.is_prompt_suppressed(ApplicationPrompt::RemoveSketchConstraintsOnMove);
        let stage = if suppressed {
            self.frame.sketch_move_approved_geom = true;
            GuiSketchMoveStage::Target
        } else {
            GuiSketchMoveStage::ConfirmConstraintRemoval
        };
        let mut status = self
            .frame
            .sketch_move
            .unwrap_or_else(initial_sketch_move_status);
        status.stage = stage;
        status.selection_count = status.selection_count.max(1);
        self.frame.sketch_move = Some(status);
    }

    pub(super) fn begin_sketch_move_geometry_selection(&mut self) {
        self.frame.sketch_move = Some(initial_sketch_move_status());
        self.frame.sketch_move_picked.clear();
        self.frame.sketch_move_base = None;
        self.frame.sketch_move_approved_geom = false;
        self.frame.scene_dirty = true;
        self.status_message = "Select sketch geometry to move".into();
    }

    pub(super) fn note_sketch_move_pick(&mut self, point_cm: [f64; 2]) {
        let Some(stage) = self.frame.sketch_move.map(|s| s.stage) else {
            return;
        };
        match stage {
            GuiSketchMoveStage::Geometry => self.pick_sketch_move_entity(point_cm),
            GuiSketchMoveStage::Base => self.pick_sketch_move_base(point_cm),
            GuiSketchMoveStage::Target => self.pick_sketch_move_target(point_cm),
            _ => {}
        }
    }

    fn pick_sketch_move_entity(&mut self, point_cm: [f64; 2]) {
        let Some(sk) = self.active_sketch_index() else {
            return;
        };
        let Some(hit_id) = self
            .workspace
            .hit_test_sketch_entity(sk, point_cm, MOVE_PICK_RADIUS_CM)
        else {
            return;
        };
        if !self.frame.sketch_move_picked.contains(&hit_id) {
            self.frame.sketch_move_picked.push(hit_id);
        }
        if let Some(status) = self.frame.sketch_move.as_mut() {
            status.selection_count = self.frame.sketch_move_picked.len();
        }
    }

    fn pick_sketch_move_base(&mut self, point_cm: [f64; 2]) {
        self.frame.sketch_move_base = Some(point_cm);
        if self.picked_entities_have_constraints() {
            self.request_sketch_move_constraint_removal();
        } else if let Some(status) = self.frame.sketch_move.as_mut() {
            status.stage = GuiSketchMoveStage::Target;
        }
    }

    fn pick_sketch_move_target(&mut self, point_cm: [f64; 2]) {
        let Some(sk) = self.active_sketch_index() else {
            return;
        };
        let base = self.frame.sketch_move_base.unwrap_or([0.0, 0.0]);
        let delta_cm = [point_cm[0] - base[0], point_cm[1] - base[1]];
        let units = self.active_part_units();
        let delta_pref = [
            units.to_preferred(Quantity::new(delta_cm[0], Dimension::Length)),
            units.to_preferred(Quantity::new(delta_cm[1], Dimension::Length)),
        ];
        let approve_geom = self.frame.sketch_move_approved_geom
            || self.is_prompt_suppressed(ApplicationPrompt::RemoveSketchConstraintsOnMove);
        if let Err(err) = self.execute_sketch_move_plan_and_commit(sk, delta_pref, approve_geom) {
            self.status_message = err;
        }
    }

    pub(super) fn picked_entities_have_constraints(&mut self) -> bool {
        let Some(sk) = self.active_sketch_index() else {
            return false;
        };
        if self.frame.sketch_move_picked.is_empty() {
            return false;
        }
        self.workspace
            .sketch_entities_have_constraints(sk, &self.frame.sketch_move_picked)
    }

    pub(super) fn apply_sketch_move_shell_action(&mut self, action: GuiSketchMoveAction) {
        match action {
            GuiSketchMoveAction::Start => {
                self.open_sketch_panel(SketchPanelKind::Move, ToolLaunchMode::Create);
            }
            GuiSketchMoveAction::ChooseBase => self.advance_sketch_move_to_base(),
            GuiSketchMoveAction::Done | GuiSketchMoveAction::CancelRejection => {
                self.finish_sketch_move_session();
            }
            GuiSketchMoveAction::RespondConstraintRemoval(confirm)
            | GuiSketchMoveAction::RespondDimRelax(confirm) => {
                self.advance_sketch_move_stage(confirm);
            }
            other => self.apply_sketch_move_option(other),
        }
    }

    fn advance_sketch_move_to_base(&mut self) {
        let Some(status) = self.frame.sketch_move.as_mut() else {
            return;
        };
        if status.selection_count == 0 {
            return;
        }
        if status.stage == GuiSketchMoveStage::Geometry {
            status.stage = GuiSketchMoveStage::Base;
        }
    }

    fn finish_sketch_move_session(&mut self) {
        self.frame.sketch_move = None;
        self.frame.sketch_move_picked.clear();
        self.frame.sketch_move_base = None;
        self.frame.sketch_move_approved_geom = false;
        self.frame
            .shown_once_prompts
            .remove(&ApplicationPrompt::RemoveSketchConstraintsOnMove);
        if self.sketch_panels.active_panel() == Some(SketchPanelKind::Move) {
            let _ = self.cancel_sketch_panel();
        }
    }

    fn apply_sketch_move_option(&mut self, action: GuiSketchMoveAction) {
        let Some(status) = self.frame.sketch_move.as_mut() else {
            return;
        };
        match action {
            GuiSketchMoveAction::SetOptimizeSingle(v) => status.optimize_single = v,
            GuiSketchMoveAction::SetCopy(v) => status.copy = v,
            GuiSketchMoveAction::SetDimPolicy(p) => status.dim_policy = p,
            GuiSketchMoveAction::SetGeomPolicy(p) => status.geom_policy = p,
            _ => {}
        }
    }

    fn advance_sketch_move_stage(&mut self, confirm: bool) {
        let Some(status) = self.frame.sketch_move.as_mut() else {
            return;
        };
        if confirm {
            status.stage = GuiSketchMoveStage::Target;
            self.frame.sketch_move_approved_geom = true;
            self.consume_once_prompt(ApplicationPrompt::RemoveSketchConstraintsOnMove);
        } else {
            status.stage = GuiSketchMoveStage::Geometry;
        }
    }

    pub(super) fn execute_sketch_move_plan_and_commit(
        &mut self,
        sk: i64,
        delta_pref: [f64; 2],
        approve_geom: bool,
    ) -> Result<(), String> {
        let entities = self.resolve_move_entities(sk)?;
        let (dim_policy, geom_policy) = self.move_wire_policies();
        let plan_args = PlanSketchMoveArgs {
            sketch_index: sk,
            entities: Some(entities),
            vector: Some(delta_pref.to_vec()),
            dimension_policy: dim_policy,
            geometric_policy: geom_policy,
        };
        let raw = call_host_raw(self, METHOD_SKETCH_PLAN_MOVE, &plan_args)?;
        let plan: PlanSketchMoveResult = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
        let commit_args = CommitSketchMoveArgs {
            token: plan.token,
            approve_dimensions: true,
            approve_geometric: approve_geom,
        };
        let _ = call_host_raw(self, METHOD_SKETCH_COMMIT_MOVE, &commit_args)?;
        self.frame.scene_dirty = true;
        Ok(())
    }

    fn resolve_move_entities(&mut self, sk: i64) -> Result<Vec<u64>, String> {
        if !self.frame.sketch_move_picked.is_empty() {
            return Ok(self.frame.sketch_move_picked.clone());
        }
        super::sketch_panel_commit_ops::ensure_curve_ids(self, sk)
    }

    fn move_wire_policies(&self) -> (SketchMoveDimensionPolicy, SketchMoveGeometricPolicy) {
        let status = self
            .frame
            .sketch_move
            .unwrap_or_else(initial_sketch_move_status);
        let dim = match status.dim_policy {
            GuiSketchMoveDimPolicy::Never => SKETCH_MOVE_DIMENSION_NEVER,
            GuiSketchMoveDimPolicy::Prompt => SKETCH_MOVE_DIMENSION_PROMPT,
            GuiSketchMoveDimPolicy::IfNoEquation => SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
            GuiSketchMoveDimPolicy::Always => SKETCH_MOVE_DIMENSION_ALWAYS,
        };
        let geom = match status.geom_policy {
            GuiSketchMoveGeomPolicy::Never => SKETCH_MOVE_GEOMETRIC_NEVER,
            GuiSketchMoveGeomPolicy::Prompt => SKETCH_MOVE_GEOMETRIC_PROMPT,
            GuiSketchMoveGeomPolicy::Always => SKETCH_MOVE_GEOMETRIC_ALWAYS,
        };
        (dim, geom)
    }

    fn active_part_units(&self) -> UnitsOfMeasure {
        self.workspace
            .active_document()
            .and_then(|doc| doc.parameters())
            .map(|params| params.units().clone())
            .unwrap_or_default()
    }
}

fn initial_sketch_move_status() -> GuiSketchMoveStatus {
    GuiSketchMoveStatus {
        stage: GuiSketchMoveStage::Geometry,
        selection_count: 0,
        optimize_single: true,
        copy: false,
        dim_policy: GuiSketchMoveDimPolicy::Prompt,
        geom_policy: GuiSketchMoveGeomPolicy::Prompt,
    }
}
