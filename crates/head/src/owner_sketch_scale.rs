// SPDX-License-Identifier: GPL-2.0-only
//! State and GUI command routing for 2D Sketch Scale and Application Options Prompts.
use super::super::*;
use crate::{HeadSketchEdit, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiPromptId, GuiPromptMode, GuiPromptRow, GuiScalePromptFrequency, GuiSketchScaleAction,
    GuiSketchScaleDimPolicy, GuiSketchScaleGeomPolicy, GuiSketchScaleStage, GuiSketchScaleStatus,
};
use oblikovati_model::sketch::{SketchConstraintId, SketchEntityId};
use oblikovati_viewport::ViewportSketchPreview;
#[path = "owner_sketch_scale_constraints.rs"]
mod constraints;
#[path = "owner_sketch_scale_input.rs"]
mod input;

#[derive(Clone, Copy, Debug)]
pub(super) enum ScaleStage {
    Geometry,
    BasePoint,
    ConfirmDimRelax([f64; 2]),
    ConfirmGeomRemove([f64; 2]),
    Factor([f64; 2]),
    ConstrainedRejection,
}

pub(crate) struct SketchScaleState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub(super) stage: ScaleStage,
    pub(super) entities: Vec<SketchEntityId>,
    pub(super) has_driving_dimensions: bool,
    pub(super) blocking_constraints: Vec<SketchConstraintId>,
    pub(super) has_shared_points: bool,
    pub(super) relax_dimensions: bool,
    pub(super) relax_non_equation_only: bool,
    pub(super) remove_constraints: bool,
    pub(super) pointer: Option<[f64; 2]>,
    pub(super) factor_text: String,
    pub(super) factor_selected_all: bool,
    pub(super) factor_revision: u64,
    pub(super) factor_value: Option<f64>,
    pub(super) factor_invalid: bool,
    pub(super) factor_tooltip: Option<String>,
    pub(super) picking_dimension: bool,
    pub(super) measuring_factor: bool,
    pub(super) menu_dismissed_ref: bool,
    pub(super) prompt_frequency: GuiScalePromptFrequency,
    pub preview: Option<ViewportSketchPreview>,
}

impl SketchScaleState {
    pub(crate) fn accepts_geometry(&self) -> bool {
        matches!(self.stage, ScaleStage::Geometry)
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
    pub(in crate::owner) fn sketch_scale_command(
        &mut self,
        action: GuiSketchScaleAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchScaleAction::Start => self.start_sketch_scale(),
            GuiSketchScaleAction::Select => self.choose_scale_select(),
            GuiSketchScaleAction::ChooseBasePoint => self.choose_scale_base_point(),
            GuiSketchScaleAction::SetOptimizeSingle(v) => self.set_scale_optimize_single(v),
            GuiSketchScaleAction::SetFactor(text) => self.set_scale_factor(text),
            GuiSketchScaleAction::SetFactorSelectedAll(v) => self.set_scale_selected_all(v),
            GuiSketchScaleAction::SetDimPolicy(p) => self.set_scale_dim_policy(p),
            GuiSketchScaleAction::SetGeomPolicy(p) => self.set_scale_geom_policy(p),
            GuiSketchScaleAction::StartMeasure => self.start_scale_measure(),
            GuiSketchScaleAction::SelectFeatureDimension => self.start_scale_dimension_pick(),
            GuiSketchScaleAction::OpenParameters => self.open_scale_parameters(),
            GuiSketchScaleAction::DismissFactorMenu => self.dismiss_scale_factor_menu(),
            GuiSketchScaleAction::SelectRecentFactor(text) => self.select_scale_recent_factor(text),
            GuiSketchScaleAction::SetPromptFrequency(f) => self.set_scale_prompt_frequency(f),
            GuiSketchScaleAction::RespondDimRelax(relax) => self.respond_scale_dim_relax(relax),
            GuiSketchScaleAction::RespondGeomRemove(remove) => {
                self.respond_scale_geom_remove(remove)
            }
            GuiSketchScaleAction::Apply => self.apply_sketch_scale(),
            GuiSketchScaleAction::CancelRejection => self.cancel_scale_rejection(),
            GuiSketchScaleAction::Done => {
                if !matches!(self.sketch_tool, Some(SketchToolState::Scale(_))) {
                    return Ok(false);
                }
                self.retire_sketch_tool()?;
                self.placement_notice("Ready".into());
                Ok(true)
            }
        }
    }

    pub(in crate::owner) fn set_prompt_mode_command(
        &mut self,
        id: GuiPromptId,
        mode: GuiPromptMode,
    ) -> Result<bool, String> {
        match id {
            GuiPromptId::ScaleDimRelax => {
                self.sketch_memory.scale_dim_prompt_mode = mode;
                if mode == GuiPromptMode::AlwaysPrompt {
                    self.sketch_memory.scale_dim_prompt_response = None;
                }
            }
            GuiPromptId::ScaleGeomRemove => {
                self.sketch_memory.scale_geom_prompt_mode = mode;
                if mode == GuiPromptMode::AlwaysPrompt {
                    self.sketch_memory.scale_geom_prompt_response = None;
                }
            }
            GuiPromptId::StretchDimRelax => {
                self.sketch_memory.stretch_dim_prompt_mode = mode;
                if mode == GuiPromptMode::AlwaysPrompt {
                    self.sketch_memory.stretch_dim_prompt_response = None;
                }
            }
            GuiPromptId::StretchGeomRemove => {
                self.sketch_memory.stretch_geom_prompt_mode = mode;
                if mode == GuiPromptMode::AlwaysPrompt {
                    self.sketch_memory.stretch_geom_prompt_response = None;
                }
            }
        }
        Ok(true)
    }

    pub(in crate::owner) fn gui_prompt_rows(&self) -> Vec<GuiPromptRow> {
        vec![
            GuiPromptRow {
                id: GuiPromptId::ScaleDimRelax,
                message: "Relax existing dimensions if necessary",
                response: self.sketch_memory.scale_dim_prompt_response,
                prompt_mode: self.sketch_memory.scale_dim_prompt_mode,
                once_per_operation_allowed: false,
                permanent_suppression_allowed: false,
            },
            GuiPromptRow {
                id: GuiPromptId::ScaleGeomRemove,
                message: "Remove constraints to other geometry",
                response: self.sketch_memory.scale_geom_prompt_response,
                prompt_mode: self.sketch_memory.scale_geom_prompt_mode,
                once_per_operation_allowed: false,
                permanent_suppression_allowed: false,
            },
            GuiPromptRow {
                id: GuiPromptId::StretchDimRelax,
                message: "Stretch: Relax existing dimensions if necessary",
                response: self.sketch_memory.stretch_dim_prompt_response,
                prompt_mode: self.sketch_memory.stretch_dim_prompt_mode,
                once_per_operation_allowed: false,
                permanent_suppression_allowed: false,
            },
            GuiPromptRow {
                id: GuiPromptId::StretchGeomRemove,
                message: "Stretch: Remove constraints to other geometry",
                response: self.sketch_memory.stretch_geom_prompt_response,
                prompt_mode: self.sketch_memory.stretch_geom_prompt_mode,
                once_per_operation_allowed: false,
                permanent_suppression_allowed: false,
            },
        ]
    }

    fn start_sketch_scale(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_move_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_memory.triad_pick = None;
        self.sketch_tool = Some(SketchToolState::Scale(Box::new(SketchScaleState {
            edit,
            generation,
            stage: ScaleStage::Geometry,
            entities: Vec::new(),
            has_driving_dimensions: false,
            blocking_constraints: Vec::new(),
            has_shared_points: false,
            relax_dimensions: false,
            relax_non_equation_only: false,
            remove_constraints: false,
            pointer: None,
            factor_text: String::new(),
            factor_selected_all: false,
            factor_revision: 0,
            factor_value: None,
            factor_invalid: false,
            factor_tooltip: None,
            picking_dimension: false,
            measuring_factor: false,
            menu_dismissed_ref: false,
            prompt_frequency: GuiScalePromptFrequency::Always,
            preview: None,
        })));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Scale);
        self.placement_notice("Scale: Select geometry".into());
        Ok(true)
    }

    pub(in crate::owner) fn gui_sketch_scale_status(&self) -> Option<GuiSketchScaleStatus> {
        let Some(SketchToolState::Scale(tool)) = &self.sketch_tool else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let stage = match tool.stage {
            ScaleStage::Geometry => GuiSketchScaleStage::Geometry,
            ScaleStage::BasePoint => GuiSketchScaleStage::BasePoint,
            ScaleStage::ConfirmDimRelax(_) => GuiSketchScaleStage::ConfirmDimRelax,
            ScaleStage::ConfirmGeomRemove(_) => GuiSketchScaleStage::ConfirmGeomRemove,
            ScaleStage::Factor(_) => GuiSketchScaleStage::Factor,
            ScaleStage::ConstrainedRejection => GuiSketchScaleStage::ConstrainedRejection,
        };
        let has_image = self
            .files
            .workspace()
            .session(tool.edit.document)
            .ok()
            .and_then(|s| s.snapshot().sketches.get(tool.edit.sketch).ok())
            .is_some_and(|placed| tool.entities.iter().any(|id| placed.image(*id).is_some()));
        let apply_enabled = matches!(tool.stage, ScaleStage::Factor(_))
            && tool.factor_value.is_some_and(|v| !has_image || v > 0.0)
            && !tool.factor_invalid;
        Some(GuiSketchScaleStatus {
            stage,
            selection_count: tool.entities.len(),
            optimize_single: self.sketch_memory.scale_optimize_single,
            factor: tool.factor_text.clone(),
            factor_invalid: tool.factor_invalid,
            factor_selected_all: tool.factor_selected_all,
            factor_revision: tool.factor_revision,
            factor_tooltip: tool.factor_tooltip.clone(),
            apply_enabled,
            dim_policy: self.sketch_memory.scale_dim_policy,
            geom_policy: self.sketch_memory.scale_geom_policy,
            recent_factors: self.sketch_memory.scale_recent_factors.clone(),
            picking_dimension: tool.picking_dimension,
            measuring_factor: tool.measuring_factor,
            prompt_frequency: tool.prompt_frequency,
        })
    }

    fn choose_scale_select(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Err("scale select: expected an active Scale tool".into());
        };
        let keep_factor = tool.entities.is_empty() && !tool.factor_text.is_empty();
        tool.stage = ScaleStage::Geometry;
        if !keep_factor {
            tool.factor_text.clear();
            tool.factor_value = None;
            tool.factor_invalid = false;
            tool.factor_selected_all = false;
            tool.factor_tooltip = None;
        }
        tool.picking_dimension = false;
        tool.measuring_factor = false;
        tool.menu_dismissed_ref = false;
        tool.preview = None;
        self.placement_notice("Scale: Select geometry".into());
        Ok(true)
    }

    fn choose_scale_base_point(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Err("scale base point: expected an active Scale tool".into());
        };
        if tool.entities.is_empty() {
            return Err("scale base point: expected selected geometry".into());
        }
        let keep_factor = !tool.factor_text.is_empty() && tool.factor_value.is_some();
        tool.stage = ScaleStage::BasePoint;
        if !keep_factor {
            tool.factor_text.clear();
            tool.factor_value = None;
            tool.factor_invalid = false;
            tool.factor_selected_all = false;
            tool.factor_tooltip = None;
        }
        tool.picking_dimension = false;
        tool.measuring_factor = false;
        tool.menu_dismissed_ref = false;
        tool.preview = None;
        self.placement_notice("Scale: Select base point".into());
        Ok(true)
    }

    fn set_scale_optimize_single(&mut self, value: bool) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Scale(_))) {
            return Err(format!(
                "scale optimization {value}: expected an active Scale tool"
            ));
        }
        self.sketch_memory.scale_optimize_single = value;
        Ok(true)
    }

    fn set_scale_dim_policy(&mut self, policy: GuiSketchScaleDimPolicy) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Scale(_))) {
            return Err("scale dim policy: expected an active Scale tool".into());
        }
        self.sketch_memory.scale_dim_policy = policy;
        Ok(true)
    }

    fn set_scale_geom_policy(&mut self, policy: GuiSketchScaleGeomPolicy) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Scale(_))) {
            return Err("scale geom policy: expected an active Scale tool".into());
        }
        self.sketch_memory.scale_geom_policy = policy;
        Ok(true)
    }

    fn set_scale_selected_all(&mut self, value: bool) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        tool.factor_selected_all = value;
        Ok(true)
    }

    fn set_scale_prompt_frequency(
        &mut self,
        frequency: GuiScalePromptFrequency,
    ) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Err("scale prompt frequency: expected an active Scale tool".into());
        };
        if frequency == GuiScalePromptFrequency::OncePerOperation {
            return Ok(false);
        }
        tool.prompt_frequency = frequency;
        Ok(true)
    }

    fn start_scale_measure(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Err("scale measure: expected an active Scale tool".into());
        };
        tool.measuring_factor = true;
        tool.picking_dimension = false;
        self.placement_notice("Select item to measure".into());
        Ok(true)
    }

    fn start_scale_dimension_pick(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Err("scale dimension pick: expected an active Scale tool".into());
        };
        tool.picking_dimension = true;
        tool.measuring_factor = false;
        self.placement_notice("Select a feature, then select a dimension".into());
        Ok(true)
    }

    fn open_scale_parameters(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Scale(_))) {
            return Err("scale parameters: expected an active Scale tool".into());
        }
        self.placement_notice("Select a dimension reference".into());
        Ok(true)
    }

    fn dismiss_scale_factor_menu(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        tool.menu_dismissed_ref = true;
        self.placement_notice("Select a dimension reference".into());
        Ok(true)
    }

    fn set_scale_factor(&mut self, text: String) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Err("scale factor: expected an active Scale tool".into());
        };
        tool.factor_text = text;
        tool.factor_selected_all = false;
        tool.menu_dismissed_ref = false;
        self.refresh_scale_factor_state()?;
        Ok(true)
    }

    fn select_scale_recent_factor(&mut self, text: String) -> Result<bool, String> {
        let Some(SketchToolState::Scale(tool)) = self.sketch_tool.as_mut() else {
            return Err("scale recent factor: expected an active Scale tool".into());
        };
        tool.factor_text = text;
        tool.factor_selected_all = false;
        tool.factor_revision = tool.factor_revision.wrapping_add(1);
        tool.menu_dismissed_ref = false;
        self.refresh_scale_factor_state()?;
        Ok(true)
    }

    pub(super) fn cancel_scale_rejection(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Scale(mut tool)) = self.sketch_tool.take() else {
            return Err("scale rejection: expected an active Scale tool".into());
        };
        if !matches!(tool.stage, ScaleStage::ConstrainedRejection) {
            let stage = tool.stage;
            self.sketch_tool = Some(SketchToolState::Scale(tool));
            return Err(format!(
                "scale rejection {stage:?}: expected ConstrainedRejection"
            ));
        }
        let edit = tool.edit;
        self.clear_geometric_picks(edit)?;
        self.reset_scale_to_geometry(&mut tool);
        self.sketch_tool = Some(SketchToolState::Scale(tool));
        Ok(true)
    }

    pub(super) fn reset_scale_to_geometry(&mut self, tool: &mut SketchScaleState) {
        tool.stage = ScaleStage::Geometry;
        tool.entities.clear();
        tool.has_driving_dimensions = false;
        tool.blocking_constraints.clear();
        tool.has_shared_points = false;
        tool.relax_dimensions = false;
        tool.relax_non_equation_only = false;
        tool.remove_constraints = false;
        tool.pointer = None;
        tool.factor_text.clear();
        tool.factor_selected_all = false;
        tool.factor_value = None;
        tool.factor_invalid = false;
        tool.factor_tooltip = None;
        tool.picking_dimension = false;
        tool.measuring_factor = false;
        tool.menu_dismissed_ref = false;
        tool.prompt_frequency = GuiScalePromptFrequency::Always;
        tool.preview = None;
        self.placement_notice("Scale: Select geometry".into());
    }
}
