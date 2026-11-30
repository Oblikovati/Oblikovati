// SPDX-License-Identifier: GPL-2.0-only
//! State and GUI command routing for 2D Sketch Stretch.
use super::super::*;
use crate::{HeadSketchEdit, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiSketchStretchAction, GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy,
    GuiSketchStretchStage, GuiSketchStretchStatus, GuiStretchPromptFrequency,
};
use oblikovati_model::sketch::{SketchConstraintId, SketchEntityId};
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::ViewportSketchPreview;
#[path = "owner_sketch_stretch_constraints.rs"]
mod constraints;
#[path = "owner_sketch_stretch_input.rs"]
mod input;

#[derive(Clone, Copy, Debug)]
pub(super) enum StretchStage {
    Geometry,
    BasePoint,
    ConfirmDimRelax([f64; 2]),
    ConfirmGeomRemove([f64; 2]),
    Target([f64; 2]),
}

pub(crate) struct SketchStretchState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub(super) stage: StretchStage,
    pub(super) entities: Vec<SketchEntityId>,
    pub(super) has_driving_dimensions: bool,
    pub(super) blocking_constraints: Vec<SketchConstraintId>,
    pub(super) has_shared_points: bool,
    pub(super) relax_dimensions: bool,
    pub(super) relax_non_equation_only: bool,
    pub(super) dim_blocked_by_never: bool,
    pub(super) remove_constraints: bool,
    pub(super) pointer: Option<[f64; 2]>,
    pub(super) prompt_frequency: GuiStretchPromptFrequency,
    pub(super) base_generation: u64,
    pub preview: Option<ViewportSketchPreview>,
}

impl SketchStretchState {
    pub(crate) fn accepts_geometry(&self) -> bool {
        matches!(self.stage, StretchStage::Geometry)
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
    pub(in crate::owner) fn sketch_stretch_command(
        &mut self,
        action: GuiSketchStretchAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchStretchAction::Start => self.start_sketch_stretch(),
            GuiSketchStretchAction::Select => self.choose_stretch_select(),
            GuiSketchStretchAction::SelectAll => self.select_all_stretch_geometry(),
            GuiSketchStretchAction::ChooseBasePoint => self.choose_stretch_base_point(),
            GuiSketchStretchAction::SetOptimizeSingle(v) => self.set_stretch_optimize_single(v),
            GuiSketchStretchAction::SetDimPolicy(p) => self.set_stretch_dim_policy(p),
            GuiSketchStretchAction::SetGeomPolicy(p) => self.set_stretch_geom_policy(p),
            GuiSketchStretchAction::SetPromptFrequency(f) => self.set_stretch_prompt_frequency(f),
            GuiSketchStretchAction::RespondDimRelax(relax) => self.respond_stretch_dim_relax(relax),
            GuiSketchStretchAction::RespondGeomRemove(remove) => {
                self.respond_stretch_geom_remove(remove)
            }
            GuiSketchStretchAction::CancelRejection => self.cancel_stretch_rejection(),
            GuiSketchStretchAction::Done => {
                if !matches!(self.sketch_tool, Some(SketchToolState::Stretch(_))) {
                    return Ok(false);
                }
                self.retire_sketch_tool()?;
                self.placement_notice("Ready".into());
                Ok(true)
            }
        }
    }

    fn start_sketch_stretch(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_move_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_memory.triad_pick = None;
        self.sketch_tool = Some(SketchToolState::Stretch(Box::new(SketchStretchState {
            edit,
            generation,
            stage: StretchStage::Geometry,
            entities: Vec::new(),
            has_driving_dimensions: false,
            blocking_constraints: Vec::new(),
            has_shared_points: false,
            relax_dimensions: false,
            relax_non_equation_only: false,
            dim_blocked_by_never: false,
            remove_constraints: false,
            pointer: None,
            prompt_frequency: GuiStretchPromptFrequency::Always,
            base_generation: 0,
            preview: None,
        })));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Stretch);
        self.placement_notice("Stretch: Select geometry".into());
        Ok(true)
    }

    pub(in crate::owner) fn gui_sketch_stretch_status(&self) -> Option<GuiSketchStretchStatus> {
        let Some(SketchToolState::Stretch(tool)) = &self.sketch_tool else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let stage = match tool.stage {
            StretchStage::Geometry => GuiSketchStretchStage::Geometry,
            StretchStage::BasePoint => GuiSketchStretchStage::BasePoint,
            StretchStage::ConfirmDimRelax(_) => GuiSketchStretchStage::ConfirmDimRelax,
            StretchStage::ConfirmGeomRemove(_) => GuiSketchStretchStage::ConfirmGeomRemove,
            StretchStage::Target(_) => GuiSketchStretchStage::Target,
        };
        Some(GuiSketchStretchStatus {
            stage,
            selection_count: tool.entities.len(),
            optimize_single: self.sketch_memory.stretch_optimize_single,
            dim_policy: self.sketch_memory.stretch_dim_policy,
            geom_policy: self.sketch_memory.stretch_geom_policy,
            prompt_frequency: tool.prompt_frequency,
            base_generation: tool.base_generation,
        })
    }

    fn choose_stretch_select(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Stretch(tool)) = self.sketch_tool.as_mut() else {
            return Err("stretch select: expected an active Stretch tool".into());
        };
        tool.stage = StretchStage::Geometry;
        tool.preview = None;
        self.placement_notice("Stretch: Select geometry".into());
        Ok(true)
    }

    fn select_all_stretch_geometry(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Stretch(tool)) = &self.sketch_tool else {
            return Err("stretch select all: expected an active Stretch tool".into());
        };
        let edit = tool.edit;
        let curves: Vec<SketchEntityId> = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|e| e.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|e| e.to_string())?
                .geometry();
            let mut ids = Vec::new();
            ids.extend(geometry.lines().iter().map(|l| l.id));
            ids.extend(geometry.arcs().iter().map(|a| a.id));
            ids.extend(geometry.circles().iter().map(|c| c.id));
            ids.extend(geometry.ellipses().iter().map(|e| e.id()));
            ids.extend(geometry.splines().iter().map(|s| s.id()));
            ids
        };
        self.clear_geometric_picks(edit)?;
        for (idx, &entity) in curves.iter().enumerate() {
            let mode = if idx == 0 {
                SelectionClickMode::Replace
            } else {
                SelectionClickMode::Toggle
            };
            self.store_sketch_click(edit, Some(entity), mode)?;
        }
        if let Some(SketchToolState::Stretch(tool)) = self.sketch_tool.as_mut() {
            tool.entities = curves;
        }
        self.placement_notice("Click to continue".into());
        Ok(true)
    }

    fn choose_stretch_base_point(&mut self) -> Result<bool, String> {
        let action =
            oblikovati_gui::GuiShellAction::SketchStretch(GuiSketchStretchAction::ChooseBasePoint);
        if !action.enabled(&self.gui_command_state()?) {
            return Err(
                "stretch base point: expected an active Stretch tool without a transaction".into(),
            );
        }
        let Some(SketchToolState::Stretch(tool)) = self.sketch_tool.as_mut() else {
            return Err("stretch base point: expected an active Stretch tool".into());
        };
        tool.stage = StretchStage::BasePoint;
        tool.preview = None;
        self.placement_notice("Stretch: Select base point".into());
        Ok(true)
    }

    fn set_stretch_optimize_single(&mut self, value: bool) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Stretch(_))) {
            return Err(format!(
                "stretch optimization {value}: expected an active Stretch tool"
            ));
        }
        self.sketch_memory.stretch_optimize_single = value;
        Ok(true)
    }

    fn set_stretch_dim_policy(
        &mut self,
        policy: GuiSketchStretchDimPolicy,
    ) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Stretch(_))) {
            return Err(format!(
                "stretch dim policy {policy:?}: expected an active Stretch tool"
            ));
        }
        self.sketch_memory.stretch_dim_policy = policy;
        Ok(true)
    }

    fn set_stretch_geom_policy(
        &mut self,
        policy: GuiSketchStretchGeomPolicy,
    ) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Stretch(_))) {
            return Err(format!(
                "stretch geom policy {policy:?}: expected an active Stretch tool"
            ));
        }
        self.sketch_memory.stretch_geom_policy = policy;
        Ok(true)
    }

    fn set_stretch_prompt_frequency(
        &mut self,
        freq: GuiStretchPromptFrequency,
    ) -> Result<bool, String> {
        let Some(SketchToolState::Stretch(tool)) = self.sketch_tool.as_mut() else {
            return Err("stretch prompt frequency: expected an active Stretch tool".into());
        };
        tool.prompt_frequency = freq;
        Ok(true)
    }

    fn cancel_stretch_rejection(&mut self) -> Result<bool, String> {
        Ok(false)
    }

    pub(super) fn reset_stretch_to_geometry(&mut self, tool: &mut SketchStretchState) {
        tool.stage = StretchStage::Geometry;
        tool.entities.clear();
        tool.has_driving_dimensions = false;
        tool.blocking_constraints.clear();
        tool.has_shared_points = false;
        tool.relax_dimensions = false;
        tool.relax_non_equation_only = false;
        tool.dim_blocked_by_never = false;
        tool.remove_constraints = false;
        tool.pointer = None;
        tool.prompt_frequency = GuiStretchPromptFrequency::Always;
        tool.preview = None;
        self.placement_notice("Stretch: Select geometry".into());
    }
}
