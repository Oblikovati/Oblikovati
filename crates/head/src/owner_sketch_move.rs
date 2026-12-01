// SPDX-License-Identifier: GPL-2.0-only
//! Canvas selection, solved preview, and typed commit for the sketch Move command.
use super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiPrecisePoint, GuiSketchMoveAction, GuiSketchMoveStage, GuiSketchMoveStatus,
};
use oblikovati_model::sketch::{SketchConstraintId, SketchEntityId};
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{ViewportEvent, ViewportSketchPreview};
#[path = "owner_sketch_move_constraints.rs"]
mod constraints;
#[path = "owner_sketch_move_input.rs"]
mod input;
use input::{is_cancel, move_pointer};

#[derive(Clone, Copy, Debug)]
pub(super) enum MoveStage {
    Geometry,
    Base,
    ConfirmDimRelax([f64; 2]),
    ConfirmConstraintRemoval([f64; 2]),
    Target([f64; 2]),
    ZeroDisplacement,
    ConstrainedRejection,
}
pub(crate) struct SketchMoveState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub(super) stage: MoveStage,
    pub(super) entities: Vec<SketchEntityId>,
    pub(super) has_driving_dimensions: bool,
    pub(super) relax_dimensions: bool,
    pub(super) relax_non_equation_only: bool,
    pub(super) blocking_constraints: Vec<SketchConstraintId>,
    pub(super) remove_constraints: bool,
    pub(super) pointer: Option<[f64; 2]>,
    pub preview: Option<ViewportSketchPreview>,
}
impl SketchMoveState {
    pub(crate) fn accepts_geometry(&self) -> bool {
        matches!(self.stage, MoveStage::Geometry)
    }
    pub(crate) fn suppressed_constraints(&self) -> &[SketchConstraintId] {
        if self.remove_constraints {
            &self.blocking_constraints
        } else {
            &[]
        }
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
    pub(super) fn sketch_move_command(
        &mut self,
        action: GuiSketchMoveAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchMoveAction::Start => self.start_sketch_move(),
            GuiSketchMoveAction::SetOptimizeSingle(value) => self.set_move_optimize_single(value),
            GuiSketchMoveAction::SetCopy(value) => self.set_move_copy(value),
            GuiSketchMoveAction::SetDimPolicy(policy) => self.set_move_dim_policy(policy),
            GuiSketchMoveAction::SetGeomPolicy(policy) => self.set_move_geom_policy(policy),
            GuiSketchMoveAction::ChooseBase => self.choose_move_base(),
            GuiSketchMoveAction::RespondDimRelax(relax) => self.respond_move_dim_relax(relax),
            GuiSketchMoveAction::RespondConstraintRemoval(remove) => {
                self.respond_move_constraint_removal(remove)
            }
            GuiSketchMoveAction::CancelRejection => self.cancel_move_rejection(),
            GuiSketchMoveAction::Done => {
                if !matches!(self.sketch_tool, Some(SketchToolState::Move(_))) {
                    return Ok(false);
                }
                self.retire_sketch_tool()?;
                self.placement_notice("Ready".into());
                Ok(true)
            }
        }
    }
    fn start_sketch_move(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_move_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_memory.triad_pick = None;
        self.sketch_tool = Some(SketchToolState::Move(Box::new(SketchMoveState {
            edit,
            generation,
            stage: MoveStage::Geometry,
            entities: Vec::new(),
            has_driving_dimensions: false,
            relax_dimensions: false,
            relax_non_equation_only: false,
            blocking_constraints: Vec::new(),
            remove_constraints: false,
            pointer: None,
            preview: None,
        })));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Move);
        self.placement_notice("Move: Select geometry".into());
        Ok(true)
    }
    pub(super) fn require_move_transaction_clear(&self, document: u64) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        if !session.in_transaction() {
            return Ok(());
        }
        Err(format!(
            "sketch move in document {document}: expected no open transaction"
        ))
    }
    pub(super) fn gui_sketch_move_stage(&self) -> Option<GuiSketchMoveStatus> {
        let Some(SketchToolState::Move(tool)) = &self.sketch_tool else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let stage = match tool.stage {
            MoveStage::Geometry => GuiSketchMoveStage::Geometry,
            MoveStage::Base => GuiSketchMoveStage::Base,
            MoveStage::ConfirmDimRelax(_) => GuiSketchMoveStage::ConfirmDimRelax,
            MoveStage::ConfirmConstraintRemoval(_) => GuiSketchMoveStage::ConfirmConstraintRemoval,
            MoveStage::Target(_) => GuiSketchMoveStage::Target,
            MoveStage::ZeroDisplacement => GuiSketchMoveStage::ZeroDisplacement,
            MoveStage::ConstrainedRejection => GuiSketchMoveStage::ConstrainedRejection,
        };
        Some(GuiSketchMoveStatus {
            stage,
            selection_count: tool.entities.len(),
            optimize_single: self.sketch_memory.move_optimize_single,
            copy: self.sketch_memory.move_copy,
            dim_policy: self.sketch_memory.move_dim_policy,
            geom_policy: self.sketch_memory.move_geom_policy,
        })
    }
    fn set_move_copy(&mut self, value: bool) -> Result<bool, String> {
        let Some(SketchToolState::Move(tool)) = &self.sketch_tool else {
            return Err(format!("move copy {value}: expected an active Move tool"));
        };
        if !matches!(tool.stage, MoveStage::Geometry) {
            return Err(format!(
                "move copy {value}: expected geometry selection stage"
            ));
        }
        self.sketch_memory.move_copy = value;
        Ok(true)
    }
    fn set_move_optimize_single(&mut self, value: bool) -> Result<bool, String> {
        let Some(SketchToolState::Move(tool)) = &self.sketch_tool else {
            return Err(format!(
                "move optimization {value}: expected an active Move tool"
            ));
        };
        if !matches!(tool.stage, MoveStage::Geometry) {
            return Err(format!(
                "move optimization {value}: expected geometry selection stage"
            ));
        }
        self.sketch_memory.move_optimize_single = value;
        Ok(true)
    }
    fn choose_move_base(&mut self) -> Result<bool, String> {
        let action = oblikovati_gui::GuiShellAction::SketchMove(GuiSketchMoveAction::ChooseBase);
        if !action.enabled(&self.gui_command_state()?) {
            return Err(
                "move base: expected selected geometry in an active sketch without a transaction"
                    .into(),
            );
        }
        let Some(SketchToolState::Move(tool)) = self.sketch_tool.as_mut() else {
            return Err("move base: expected an active Move tool".into());
        };
        tool.stage = MoveStage::Base;
        self.placement_notice("Move: Select base point".into());
        Ok(true)
    }
    pub(super) fn process_sketch_move(
        &mut self,
        mut tool: Box<SketchMoveState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if self.sketch_memory.triad_pick.is_some() {
            let result = self.move_triad_event(&tool, event, window);
            if let Err(cause) = result {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            self.sketch_tool = Some(SketchToolState::Move(tool));
            return true;
        }
        if is_cancel(event)
            && matches!(
                tool.stage,
                MoveStage::ZeroDisplacement | MoveStage::ConstrainedRejection
            )
        {
            self.sketch_tool = Some(SketchToolState::Move(tool));
            if let Err(cause) = self.cancel_move_rejection() {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            return true;
        }
        if is_cancel(event) {
            return self.cancel_sketch_move(tool.edit);
        }
        if matches!(
            tool.stage,
            MoveStage::ConfirmDimRelax(_) | MoveStage::ConfirmConstraintRemoval(_)
        ) {
            self.sketch_tool = Some(SketchToolState::Move(tool));
            return false;
        }
        let outcome = self.move_event(&mut tool, event, window);
        let changed = !matches!(outcome, Ok(false));
        if let Err(cause) = outcome {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
        }
        self.sketch_tool = Some(SketchToolState::Move(tool));
        changed
    }
    fn cancel_sketch_move(&mut self, edit: HeadSketchEdit) -> bool {
        self.command_notice = Some(match self.clear_geometric_picks(edit) {
            Ok(()) => DesktopCommandNotice::Ready,
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
        true
    }
    fn move_event(
        &mut self,
        tool: &mut SketchMoveState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if window.navigation_active() {
            return Ok(false);
        }
        let Some((position, click)) = move_pointer(event) else {
            return Ok(false);
        };
        match tool.stage {
            MoveStage::Geometry if click => self.move_select(tool, position, window),
            MoveStage::Base => self.move_base(tool, position, click, window),
            MoveStage::Target(base) => self.move_target(tool, base, position, click, window),
            MoveStage::ConfirmDimRelax(_)
            | MoveStage::ConfirmConstraintRemoval(_)
            | MoveStage::ZeroDisplacement
            | MoveStage::ConstrainedRejection => Ok(false),
            _ => Ok(false),
        }
    }
    fn move_select(
        &mut self,
        tool: &mut SketchMoveState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let entity = if let Some(hit) = self.resolve_sketch_hit(
            tool.edit,
            pixel,
            window,
            super::sketch_picking::SketchPickFilter::Any,
        )? {
            hit.entity
        } else {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|e| e.to_string())?;
            let Some((id, _, _)) =
                crate::owner::sketch_tools_gui::sketch_image::props::image_boundary_pick(
                    session.snapshot(),
                    tool.edit,
                    pixel,
                    window,
                )
            else {
                return Ok(false);
            };
            id
        };
        let single = self.sketch_memory.move_optimize_single;
        let mode = if single {
            SelectionClickMode::Replace
        } else {
            SelectionClickMode::Toggle
        };
        self.store_sketch_click(tool.edit, Some(entity), mode)?;
        if single {
            tool.entities.clear();
            tool.entities.push(entity);
            tool.stage = MoveStage::Base;
            self.placement_notice("Move: Select base point".into());
        } else if let Some(index) = tool.entities.iter().position(|id| *id == entity) {
            tool.entities.remove(index);
        } else {
            tool.entities.push(entity);
        }
        Ok(true)
    }
    fn move_base(
        &mut self,
        tool: &mut SketchMoveState,
        pixel: [i32; 2],
        click: bool,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let snapped = self
            .files
            .workspace()
            .session(tool.edit.document)
            .ok()
            .and_then(|session| {
                crate::owner::sketch_tools_gui::sketch_image::props::image_corner_snap(
                    session.snapshot(),
                    tool.edit,
                    pixel,
                    window,
                )
            });
        let Some(base) = snapped
            .or_else(|| self.snap_move_sketch_point(tool.edit, pixel, window))
            .or(window.sketch_point(pixel, tool.edit.plane)?)
        else {
            return Ok(false);
        };
        tool.pointer = Some(base);
        if !click {
            return Ok(true);
        }
        self.set_move_base(tool, base);
        Ok(true)
    }
    fn set_move_base(&mut self, tool: &mut SketchMoveState, base: [f64; 2]) {
        self.enter_move_base_target(tool, base);
    }
    fn move_target(
        &mut self,
        tool: &mut SketchMoveState,
        base: [f64; 2],
        pixel: [i32; 2],
        click: bool,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        tool.preview = None;
        let Some(point) = self
            .snap_move_sketch_point(tool.edit, pixel, window)
            .or(window.sketch_point(pixel, tool.edit.plane)?)
        else {
            return Ok(true);
        };
        tool.pointer = Some(point);
        self.move_to_point(tool, base, point, click)
    }
    fn move_to_point(
        &mut self,
        tool: &mut SketchMoveState,
        base: [f64; 2],
        point: [f64; 2],
        click: bool,
    ) -> Result<bool, String> {
        tool.preview = None;
        let vector = std::array::from_fn(|axis| point[axis] - base[axis]);
        if vector == [0., 0.] {
            if click {
                tool.stage = MoveStage::ZeroDisplacement;
                self.placement_notice("Move could not be completed".into());
            }
            return Ok(true);
        }
        if !self.sketch_memory.move_copy
            && !tool.remove_constraints
            && !tool.blocking_constraints.is_empty()
        {
            if click {
                tool.stage = MoveStage::ConstrainedRejection;
                self.placement_notice("Move could not be completed".into());
            }
            return Ok(true);
        }
        match self.preview_move_with_constraints(tool, vector) {
            Ok(preview) => tool.preview = Some(preview),
            Err(cause) => {
                if !self.sketch_memory.move_copy {
                    if click {
                        tool.stage = MoveStage::ConstrainedRejection;
                        self.placement_notice("Move could not be completed".into());
                    }
                    return Ok(true);
                }
                return Err(cause);
            }
        }
        if click {
            self.commit_sketch_move(tool, vector)?;
        }
        Ok(true)
    }
    pub(super) fn move_precise_target(&self) -> Option<(HeadSketchEdit, Option<[f64; 2]>)> {
        let Some(SketchToolState::Move(tool)) = &self.sketch_tool else {
            return None;
        };
        if matches!(
            tool.stage,
            MoveStage::Geometry
                | MoveStage::ConfirmDimRelax(_)
                | MoveStage::ConfirmConstraintRemoval(_)
                | MoveStage::ZeroDisplacement
                | MoveStage::ConstrainedRejection
        ) || !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
        {
            return None;
        }
        Some((tool.edit, tool.pointer))
    }
    pub(super) fn precise_move_point(
        &mut self,
        tool: &mut SketchMoveState,
        point: &GuiPrecisePoint,
    ) -> Result<(), String> {
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return Err(format!(
                "precise move {point:?}: expected an unchanged sketch"
            ));
        }
        let position = self.precise_position(tool.edit.document, point)?;
        match tool.stage {
            MoveStage::Base => self.set_move_base(tool, position),
            MoveStage::Target(base) => {
                self.move_to_point(tool, base, position, true)?;
            }
            MoveStage::Geometry
            | MoveStage::ConfirmDimRelax(_)
            | MoveStage::ConfirmConstraintRemoval(_)
            | MoveStage::ZeroDisplacement
            | MoveStage::ConstrainedRejection => {
                return Err(format!(
                    "precise move {point:?}: expected a base or end point"
                ));
            }
        }
        Ok(())
    }
    fn move_triad_event(
        &mut self,
        tool: &SketchMoveState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<(), String> {
        use super::owner_precise_input::TriadPick;
        if is_cancel(event) {
            self.sketch_memory.triad_pick = None;
        } else if let Some((pixel, true)) = move_pointer(event) {
            self.sketch_memory.triad_pick = match self.sketch_memory.triad_pick {
                Some(TriadPick::Source) => Some(TriadPick::Target),
                Some(TriadPick::Target) => {
                    self.sketch_memory.triad = window.sketch_point(pixel, tool.edit.plane)?;
                    None
                }
                None => None,
            };
        }
        let prompt = match (self.sketch_memory.triad_pick, tool.stage) {
            (Some(TriadPick::Source), _) => "Select the triad's origin",
            (Some(TriadPick::Target), _) => "Select the triad's new position",
            (None, MoveStage::Geometry) => "Move: Select geometry",
            (None, MoveStage::Base) => "Move: Select base point",
            (None, MoveStage::ConfirmDimRelax(_)) => "Move: Relax dimensions?",
            (None, MoveStage::ConfirmConstraintRemoval(_)) => "Move: Remove constraints?",
            (None, MoveStage::Target(_)) => "Move: Select end point",
            (None, MoveStage::ZeroDisplacement | MoveStage::ConstrainedRejection) => {
                "Move could not be completed"
            }
        };
        self.placement_notice(prompt.into());
        Ok(())
    }
}
