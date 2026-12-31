// SPDX-License-Identifier: GPL-2.0-only
//! Interactive `Sketch.Move` state machine: hit-testing, `Base` stage, per-entity constraint
//! checks, and `sketch.planMove`/`sketch.commitMove` execution on [`DesktopRuntime`] (#4307).

use super::DesktopRuntime;
use oblikovati_api::{
    client::Caller,
    wire::{
        CommitSketchMoveArgs, METHOD_SKETCH_COMMIT_MOVE, METHOD_SKETCH_PLAN_MOVE,
        METHOD_SKETCH_TRANSFORM, PlanSketchMoveArgs, PlanSketchMoveResult, TransformSketchArgs,
    },
};
use oblikovati_foundation::ApplicationPrompt;
use oblikovati_gui::{GuiSketchMoveAction, GuiSketchMoveStage};
use oblikovati_workspace::{DocumentFiles, WorkspaceHost};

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
            self.frame.sketch_move_released = self.relations_that_move_removes();
            GuiSketchMoveStage::Target
        } else {
            GuiSketchMoveStage::ConfirmConstraintRemoval
        };
        let mut status = self.move_status_or_first();
        status.stage = stage;
        status.selection_count = status.selection_count.max(1);
        self.frame.sketch_move = Some(status);
    }

    /// Start the Move session in the open sketch; it takes the next clicks.
    pub(super) fn begin_sketch_move(&mut self) {
        if self.frame.edited_sketch.is_none() {
            self.status_message =
                "Sketch.Move: expected an open sketch; edit a sketch first".into();
            return;
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.begin_sketch_move_geometry_selection();
    }

    fn call_move_method<T: serde::Serialize>(
        &mut self,
        method: &str,
        request: &T,
    ) -> Result<Vec<u8>, String> {
        let body = serde_json::to_vec(request).map_err(|cause| cause.to_string())?;
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        host.call(method, &body).map_err(|cause| cause.0)
    }

    fn begin_sketch_move_geometry_selection(&mut self) {
        self.frame.sketch_move = Some(self.move_status_or_first());
        self.clear_move_picks();
        self.status_message = "Select sketch geometry to move".into();
    }

    pub(super) fn note_sketch_move_pick(&mut self, point_cm: [f64; 2], radius_cm: f64) {
        let Some(stage) = self.frame.sketch_move.map(|s| s.stage) else {
            return;
        };
        match stage {
            GuiSketchMoveStage::Geometry => self.pick_sketch_move_entity(point_cm, radius_cm),
            GuiSketchMoveStage::Base => {
                self.pick_sketch_move_base(self.snapped_to_point(point_cm, radius_cm));
            }
            GuiSketchMoveStage::Target => {
                self.pick_sketch_move_target(self.snapped_to_point(point_cm, radius_cm));
            }
            _ => {}
        }
    }

    fn pick_sketch_move_entity(&mut self, point_cm: [f64; 2], radius_cm: f64) {
        // This list also has the control vertices and the fit points of splines.
        let near = self.workspace.sketch_entities_near(point_cm, radius_cm);
        let image = || self.workspace.sketch_image_near(point_cm, radius_cm);
        let Some(hit_id) = near.first().map(|(id, _)| *id).or_else(image) else {
            self.status_message = "No sketch geometry at this point".into();
            return;
        };
        if !self.frame.sketch_move_picked.contains(&hit_id) {
            self.frame.sketch_move_picked.push(hit_id);
        }
        self.show_move_selection();
        self.advance_after_move_pick();
    }

    /// With "Optimize for Single Selection", one pick is enough.
    fn advance_after_move_pick(&mut self) {
        let Some(status) = self.frame.sketch_move.as_mut() else {
            return;
        };
        status.selection_count = self.frame.sketch_move_picked.len();
        if status.optimize_single {
            self.advance_sketch_move_to_base();
        }
    }

    /// The item that the last click gave to Move. A base point has no item, thus the cue goes away
    /// when the user selects it.
    pub(super) fn last_move_pick(&self) -> Option<u64> {
        let waits_for_base = self.frame.sketch_move_base.is_none();
        let last = self.frame.sketch_move_picked.last().copied();
        last.filter(|_| waits_for_base)
    }

    /// Take the other item at the place of the last click in its place (#4430).
    pub(super) fn replace_last_move_pick(&mut self, entity: u64) {
        let picked = &mut self.frame.sketch_move_picked;
        picked.pop();
        if !picked.contains(&entity) {
            picked.push(entity);
        }
        if let Some(status) = self.frame.sketch_move.as_mut() {
            status.selection_count = picked.len();
        }
        self.show_move_selection();
    }

    fn pick_sketch_move_base(&mut self, point_cm: [f64; 2]) {
        // The user did not tell which item of the list to move, thus there is nothing to move yet.
        if self.pick_list_has_no_answer() {
            self.reset_sketch_move_to_geometry();
            return;
        }
        self.frame.sketch_move_base = Some(point_cm);
        // The typed end point is a displacement from the base point.
        self.put_triad_at_tool_step(point_cm);
        if self.ask_before_move() {
            return;
        }
        if let Some(status) = self.frame.sketch_move.as_mut() {
            status.stage = GuiSketchMoveStage::Target;
            self.status_message = "Select endpoint for Move".into();
        }
    }

    fn pick_sketch_move_target(&mut self, point_cm: [f64; 2]) {
        let Some(sk) = self.active_sketch_index() else {
            return;
        };
        let base = self.frame.sketch_move_base.unwrap_or([0.0, 0.0]);
        let delta_cm = [point_cm[0] - base[0], point_cm[1] - base[1]];
        if delta_cm[0].hypot(delta_cm[1]) <= 1e-6 {
            self.reject_sketch_move(
                GuiSketchMoveStage::ZeroDisplacement,
                "The selected geometry could not be moved. Check Constraint Settings for Sketch Edit Tools.".into(),
            );
            return;
        }
        let approve = self.move_may_remove_relations();
        match self.execute_sketch_move_plan_and_commit(sk, delta_cm, approve) {
            Ok(()) => self.reset_sketch_move_to_geometry(),
            Err(err) => self.reject_sketch_move(GuiSketchMoveStage::ConstrainedRejection, err),
        }
    }

    /// The user can answer No and also keep the question away: this answer is then still No.
    fn move_may_remove_relations(&self) -> bool {
        let suppressed =
            self.is_prompt_suppressed(ApplicationPrompt::RemoveSketchConstraintsOnMove);
        self.frame.sketch_move_approved_geom
            || (suppressed && !self.frame.sketch_move_declined_geom)
    }

    fn reject_sketch_move(&mut self, stage: GuiSketchMoveStage, message: String) {
        if let Some(status) = self.frame.sketch_move.as_mut() {
            status.stage = stage;
        }
        self.status_message = message;
    }

    pub(super) fn sketch_move_stage_prompt(&self) -> Option<&'static str> {
        let stage = self.frame.sketch_move?.stage;
        Some(match stage {
            GuiSketchMoveStage::Geometry => "Select sketch geometry to move",
            GuiSketchMoveStage::Base => "Select base point",
            GuiSketchMoveStage::Target => "Select endpoint for Move",
            GuiSketchMoveStage::ConfirmConstraintRemoval | GuiSketchMoveStage::ConfirmDimRelax => {
                "Confirm constraint removal for Move"
            }
            GuiSketchMoveStage::ZeroDisplacement | GuiSketchMoveStage::ConstrainedRejection => {
                "The selected geometry could not be moved. Check Constraint Settings for Sketch Edit Tools."
            }
        })
    }

    pub(super) fn apply_sketch_move_shell_action(&mut self, action: GuiSketchMoveAction) {
        match action {
            GuiSketchMoveAction::Start => self.begin_sketch_move(),
            GuiSketchMoveAction::ChooseBase => self.advance_sketch_move_to_base(),
            GuiSketchMoveAction::Done => self.finish_sketch_move_session(),
            GuiSketchMoveAction::CancelRejection => self.reset_sketch_move_to_geometry(),
            GuiSketchMoveAction::RespondConstraintRemoval(confirm) => {
                self.answer_constraint_removal(confirm);
            }
            GuiSketchMoveAction::RespondDimRelax(confirm) => {
                self.advance_sketch_move_stage(confirm);
            }
            other => self.apply_sketch_move_option(other),
        }
    }

    /// Only Yes permits Move to remove a relation. After No the user still gives the end point, and
    /// Move tells then that the relations hold the geometry (fix-05).
    fn answer_constraint_removal(&mut self, confirm: bool) {
        self.frame.sketch_move_approved_geom = confirm;
        self.frame.sketch_move_declined_geom = !confirm;
        self.frame.sketch_move_released = match confirm {
            true => self.relations_that_move_removes(),
            false => Vec::new(),
        };
        if confirm {
            self.consume_once_prompt(ApplicationPrompt::RemoveSketchConstraintsOnMove);
        }
        if let Some(status) = self.frame.sketch_move.as_mut() {
            status.stage = GuiSketchMoveStage::Target;
            self.status_message = "Select endpoint for Move".into();
        }
    }

    fn reset_sketch_move_to_geometry(&mut self) {
        self.clear_move_picks();
        if let Some(status) = self.frame.sketch_move.as_mut() {
            status.stage = GuiSketchMoveStage::Geometry;
            status.selection_count = 0;
        }
        self.status_message = "Select sketch geometry to move".into();
    }

    fn advance_sketch_move_to_base(&mut self) {
        let Some(status) = self.frame.sketch_move.as_mut() else {
            return;
        };
        if status.selection_count == 0 || status.stage != GuiSketchMoveStage::Geometry {
            return;
        }
        status.stage = GuiSketchMoveStage::Base;
        self.status_message = "Select base point".into();
        // The triad marks the geometry until the user gives the base point, as in Copy (move-14).
        let picked = &self.frame.sketch_move_picked;
        if let Some(middle) = self.workspace.middle_of_sketch_entities(picked) {
            self.put_triad_at_tool_step(middle);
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
            self.consume_once_prompt(ApplicationPrompt::RemoveSketchConstraintsOnMove);
            self.status_message = "Select endpoint for Move".into();
        } else {
            status.stage = GuiSketchMoveStage::Geometry;
            self.status_message = "Select sketch geometry to move".into();
        }
    }

    pub(super) fn execute_sketch_move_plan_and_commit(
        &mut self,
        sk: i64,
        delta_cm: [f64; 2],
        approve_geometric: bool,
    ) -> Result<(), String> {
        let entities = self.resolve_move_entities()?;
        if self.moves_a_copy() {
            return self.commit_sketch_move_copy(sk, entities, delta_cm);
        }
        let plan = self.plan_sketch_move(sk, entities, delta_cm)?;
        self.commit_planned_move(plan.token, approve_geometric)
    }

    fn commit_planned_move(
        &mut self,
        token: String,
        approve_geometric: bool,
    ) -> Result<(), String> {
        self.require_move_plan_changed(&token)?;
        let args = CommitSketchMoveArgs {
            token,
            approve_dimensions: true,
            approve_geometric,
        };
        self.call_move_method(METHOD_SKETCH_COMMIT_MOVE, &args)?;
        self.frame.scene_dirty = true;
        Ok(())
    }

    fn require_move_plan_changed(&self, token: &str) -> Result<(), String> {
        if self
            .workspace
            .preview_pending_sketch_move(token)
            .is_some_and(|preview| !preview.changed)
        {
            return Err(
                "The selected geometry could not be moved. Check Constraint Settings for Sketch Edit Tools."
                    .into(),
            );
        }
        Ok(())
    }

    pub(super) fn plan_sketch_move(
        &mut self,
        sketch_index: i64,
        entities: Vec<u64>,
        delta_cm: [f64; 2],
    ) -> Result<PlanSketchMoveResult, String> {
        let (dimension_policy, geometric_policy) = self.move_wire_policies();
        let plan_args = PlanSketchMoveArgs {
            sketch_index,
            entities: Some(entities),
            vector: Some(delta_cm.to_vec()),
            dimension_policy,
            geometric_policy,
        };
        let raw = self.call_move_method(METHOD_SKETCH_PLAN_MOVE, &plan_args)?;
        serde_json::from_slice(&raw).map_err(|e| e.to_string())
    }

    pub(super) fn moves_a_copy(&self) -> bool {
        self.frame.sketch_move.is_some_and(|status| status.copy)
    }

    fn commit_sketch_move_copy(
        &mut self,
        sketch_index: i64,
        entities: Vec<u64>,
        delta_cm: [f64; 2],
    ) -> Result<(), String> {
        let request = TransformSketchArgs {
            sketch_index,
            op: "copy".into(),
            entities: Some(entities),
            vector: Some(delta_cm.to_vec()),
            ..Default::default()
        };
        self.call_move_method(METHOD_SKETCH_TRANSFORM, &request)?;
        self.frame.scene_dirty = true;
        Ok(())
    }

    fn resolve_move_entities(&self) -> Result<Vec<u64>, String> {
        if !self.frame.sketch_move_picked.is_empty() {
            return Ok(self.frame.sketch_move_picked.clone());
        }
        Err("sketch move: expected selected sketch geometry, got none".into())
    }
}
