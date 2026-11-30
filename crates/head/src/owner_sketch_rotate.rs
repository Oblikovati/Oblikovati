// SPDX-License-Identifier: GPL-2.0-only
//! State and GUI command routing for 2D Sketch Rotate.
use super::super::*;
use crate::{HeadSketchEdit, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiSketchRotateAction, GuiSketchRotateDimPolicy, GuiSketchRotateGeomPolicy,
    GuiSketchRotateStage, GuiSketchRotateStatus,
};
use oblikovati_model::sketch::{SketchConstraintId, SketchEntityId};
use oblikovati_viewport::ViewportSketchPreview;
#[path = "owner_sketch_rotate_constraints.rs"]
mod constraints;
#[path = "owner_sketch_rotate_input.rs"]
mod input;

#[derive(Clone, Copy, Debug)]
pub(super) enum RotateStage {
    Geometry,
    Center,
    PendingPreciseCenter([f64; 2]),
    ConfirmConstraintRemoval([f64; 2]),
    Angle([f64; 2]),
    ConstrainedRejection,
}

pub(crate) struct SketchRotateState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub(super) stage: RotateStage,
    pub(super) entities: Vec<SketchEntityId>,
    pub(super) blocking_constraints: Vec<SketchConstraintId>,
    pub(super) has_shared_points: bool,
    pub(super) remove_constraints: bool,
    pub(super) pointer: Option<[f64; 2]>,
    pub(super) angle_text: String,
    pub(super) angle_selected_all: bool,
    pub(super) angle_revision: u64,
    pub(super) angle_radians: Option<f64>,
    pub(super) angle_invalid: bool,
    pub(super) picking_dimension: bool,
    pub preview: Option<ViewportSketchPreview>,
}

impl SketchRotateState {
    pub(crate) fn accepts_geometry(&self) -> bool {
        matches!(self.stage, RotateStage::Geometry)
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
    pub(in crate::owner) fn sketch_rotate_command(
        &mut self,
        action: GuiSketchRotateAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchRotateAction::Start => self.start_sketch_rotate(),
            GuiSketchRotateAction::Select => self.choose_rotate_select(),
            GuiSketchRotateAction::ChooseCenter => self.choose_rotate_center(),
            GuiSketchRotateAction::SetOptimizeSingle(v) => self.set_rotate_optimize_single(v),
            GuiSketchRotateAction::SetCopy(v) => self.set_rotate_copy(v),
            GuiSketchRotateAction::SetAngle(text) => self.set_rotate_angle(text),
            GuiSketchRotateAction::SetAngleSelectedAll(v) => self.set_rotate_selected_all(v),
            GuiSketchRotateAction::SetDimPolicy(p) => self.set_rotate_dim_policy(p),
            GuiSketchRotateAction::SetGeomPolicy(p) => self.set_rotate_geom_policy(p),
            GuiSketchRotateAction::SelectFeatureDimension => self.start_rotate_dimension_pick(),
            GuiSketchRotateAction::OpenParameters => self.open_rotate_parameters(),
            GuiSketchRotateAction::SelectRecentAngle(text) => self.select_rotate_recent_angle(text),
            GuiSketchRotateAction::ConfirmPreciseCenter => self.confirm_rotate_precise_center(),
            GuiSketchRotateAction::RespondConstraintRemoval(remove) => {
                self.respond_rotate_constraint_removal(remove)
            }
            GuiSketchRotateAction::Apply => self.apply_sketch_rotate(),
            GuiSketchRotateAction::CancelRejection => self.cancel_rotate_rejection(),
            GuiSketchRotateAction::Done => {
                if !matches!(self.sketch_tool, Some(SketchToolState::Rotate(_))) {
                    return Ok(false);
                }
                self.retire_sketch_tool()?;
                self.placement_notice("Ready".into());
                Ok(true)
            }
        }
    }

    fn start_sketch_rotate(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_move_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_memory.triad_pick = None;
        self.sketch_memory.rotate_copy = false;
        self.sketch_tool = Some(SketchToolState::Rotate(Box::new(SketchRotateState {
            edit,
            generation,
            stage: RotateStage::Geometry,
            entities: Vec::new(),
            blocking_constraints: Vec::new(),
            has_shared_points: false,
            remove_constraints: false,
            pointer: None,
            angle_text: String::new(),
            angle_selected_all: false,
            angle_revision: 0,
            angle_radians: None,
            angle_invalid: false,
            picking_dimension: false,
            preview: None,
        })));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Rotate);
        self.placement_notice("Rotate: Select geometry".into());
        Ok(true)
    }

    pub(in crate::owner) fn gui_sketch_rotate_status(&self) -> Option<GuiSketchRotateStatus> {
        let Some(SketchToolState::Rotate(tool)) = &self.sketch_tool else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let stage = match tool.stage {
            RotateStage::Geometry => GuiSketchRotateStage::Geometry,
            RotateStage::Center | RotateStage::PendingPreciseCenter(_) => {
                GuiSketchRotateStage::Center
            }
            RotateStage::ConfirmConstraintRemoval(_) => {
                GuiSketchRotateStage::ConfirmConstraintRemoval
            }
            RotateStage::Angle(_) => GuiSketchRotateStage::Angle,
            RotateStage::ConstrainedRejection => GuiSketchRotateStage::ConstrainedRejection,
        };
        let apply_enabled = matches!(tool.stage, RotateStage::Angle(_))
            && tool.angle_radians.is_some()
            && !tool.angle_invalid;
        Some(GuiSketchRotateStatus {
            stage,
            selection_count: tool.entities.len(),
            optimize_single: self.sketch_memory.rotate_optimize_single,
            copy: self.sketch_memory.rotate_copy,
            angle: tool.angle_text.clone(),
            angle_invalid: tool.angle_invalid,
            angle_selected_all: tool.angle_selected_all,
            angle_revision: tool.angle_revision,
            apply_enabled,
            dim_policy: self.sketch_memory.rotate_dim_policy,
            geom_policy: self.sketch_memory.rotate_geom_policy,
            recent_angles: self.sketch_memory.rotate_recent_angles.clone(),
            has_pending_precise_center: matches!(tool.stage, RotateStage::PendingPreciseCenter(_)),
            picking_dimension: tool.picking_dimension,
        })
    }

    fn choose_rotate_select(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Rotate(tool)) = self.sketch_tool.as_mut() else {
            return Err("rotate select: expected an active Rotate tool".into());
        };
        tool.stage = RotateStage::Geometry;
        tool.angle_text.clear();
        tool.angle_radians = None;
        tool.angle_invalid = false;
        tool.angle_selected_all = false;
        tool.picking_dimension = false;
        tool.preview = None;
        self.placement_notice("Rotate: Select geometry".into());
        Ok(true)
    }

    fn choose_rotate_center(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Rotate(tool)) = self.sketch_tool.as_mut() else {
            return Err("rotate center: expected an active Rotate tool".into());
        };
        if tool.entities.is_empty() {
            return Err("rotate center: expected selected geometry".into());
        }
        tool.stage = RotateStage::Center;
        tool.angle_text.clear();
        tool.angle_radians = None;
        tool.angle_invalid = false;
        tool.angle_selected_all = false;
        tool.picking_dimension = false;
        tool.preview = None;
        self.placement_notice("Rotate: Select center point".into());
        Ok(true)
    }

    fn set_rotate_optimize_single(&mut self, value: bool) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Rotate(_))) {
            return Err(format!(
                "rotate optimization {value}: expected an active Rotate tool"
            ));
        }
        self.sketch_memory.rotate_optimize_single = value;
        Ok(true)
    }

    fn set_rotate_copy(&mut self, value: bool) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Rotate(_))) {
            return Err(format!(
                "rotate copy {value}: expected an active Rotate tool"
            ));
        }
        self.sketch_memory.rotate_copy = value;
        self.refresh_rotate_angle_state()?;
        Ok(true)
    }

    fn set_rotate_dim_policy(&mut self, policy: GuiSketchRotateDimPolicy) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Rotate(_))) {
            return Err("rotate dim policy: expected an active Rotate tool".into());
        }
        self.sketch_memory.rotate_dim_policy = policy;
        Ok(true)
    }

    fn set_rotate_geom_policy(
        &mut self,
        policy: GuiSketchRotateGeomPolicy,
    ) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Rotate(_))) {
            return Err("rotate geom policy: expected an active Rotate tool".into());
        }
        self.sketch_memory.rotate_geom_policy = policy;
        Ok(true)
    }

    fn set_rotate_selected_all(&mut self, value: bool) -> Result<bool, String> {
        let Some(SketchToolState::Rotate(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        tool.angle_selected_all = value;
        Ok(true)
    }

    fn start_rotate_dimension_pick(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Rotate(tool)) = self.sketch_tool.as_mut() else {
            return Err("rotate dimension pick: expected an active Rotate tool".into());
        };
        tool.picking_dimension = true;
        self.placement_notice("Select a dimension reference".into());
        Ok(true)
    }

    fn open_rotate_parameters(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Rotate(_))) {
            return Err("rotate parameters: expected an active Rotate tool".into());
        }
        self.placement_notice("Select a dimension reference".into());
        Ok(true)
    }

    fn set_rotate_angle(&mut self, text: String) -> Result<bool, String> {
        let Some(SketchToolState::Rotate(tool)) = self.sketch_tool.as_mut() else {
            return Err("rotate angle: expected an active Rotate tool".into());
        };
        if !matches!(tool.stage, RotateStage::Angle(_)) {
            return Ok(false);
        }
        if text == "-" && tool.angle_text == "0.00 deg" {
            tool.angle_selected_all = true;
            tool.angle_revision = tool.angle_revision.wrapping_add(1);
            return Ok(true);
        }
        tool.angle_text = text;
        tool.angle_selected_all = false;
        self.refresh_rotate_angle_state()?;
        Ok(true)
    }

    fn select_rotate_recent_angle(&mut self, text: String) -> Result<bool, String> {
        let Some(SketchToolState::Rotate(tool)) = self.sketch_tool.as_mut() else {
            return Err("rotate recent angle: expected an active Rotate tool".into());
        };
        if !matches!(tool.stage, RotateStage::Angle(_)) {
            return Ok(false);
        }
        tool.angle_text = text;
        tool.angle_selected_all = false;
        tool.angle_revision = tool.angle_revision.wrapping_add(1);
        self.refresh_rotate_angle_state()?;
        Ok(true)
    }

    fn confirm_rotate_precise_center(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Rotate(mut tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        if let RotateStage::PendingPreciseCenter(center) = tool.stage {
            self.enter_rotate_angle_stage(&mut tool, center);
        }
        self.sketch_tool = Some(SketchToolState::Rotate(tool));
        Ok(true)
    }

    pub(super) fn cancel_rotate_rejection(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Rotate(mut tool)) = self.sketch_tool.take() else {
            return Err("rotate rejection: expected an active Rotate tool".into());
        };
        if !matches!(tool.stage, RotateStage::ConstrainedRejection) {
            let stage = tool.stage;
            self.sketch_tool = Some(SketchToolState::Rotate(tool));
            return Err(format!(
                "rotate rejection {stage:?}: expected ConstrainedRejection"
            ));
        }
        let edit = tool.edit;
        self.clear_geometric_picks(edit)?;
        self.reset_rotate_to_geometry(&mut tool);
        self.sketch_tool = Some(SketchToolState::Rotate(tool));
        Ok(true)
    }

    pub(super) fn reset_rotate_to_geometry(&mut self, tool: &mut SketchRotateState) {
        tool.stage = RotateStage::Geometry;
        tool.entities.clear();
        tool.blocking_constraints.clear();
        tool.has_shared_points = false;
        tool.remove_constraints = false;
        tool.pointer = None;
        tool.angle_text.clear();
        tool.angle_selected_all = false;
        tool.angle_radians = None;
        tool.angle_invalid = false;
        tool.picking_dimension = false;
        tool.preview = None;
        self.placement_notice("Rotate: Select geometry".into());
    }
}
