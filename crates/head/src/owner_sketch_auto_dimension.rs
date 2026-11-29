// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D Sketch Auto Dimension dialog state and command execution.
use super::super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::{GuiAutoDimensionAction, GuiAutoDimensionStatus};
use oblikovati_model::{
    history::SketchDimensionCreation,
    sketch::{
        AutoDimensionOptions, SketchEntityId, plan_auto_dimension, removable_auto_dimensions,
    },
};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

/// Active modeless 2D Sketch Auto Dimension tool state.
pub(crate) struct SketchAutoDimensionState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub dimensions: bool,
    pub constraints: bool,
    pub curves_selecting: bool,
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
    pub(in crate::owner) fn gui_auto_dimension_status(&self) -> Option<GuiAutoDimensionStatus> {
        let Some(SketchToolState::AutoDimension(tool)) = self.sketch_tool.as_ref() else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let dimensions_required = self
            .gui_dimensions_needed(tool.edit.document)
            .unwrap_or_default();
        let selected_curves = self
            .selected_auto_dimension_curves(tool.edit)
            .map_or(0, |curves| curves.len());
        Some(GuiAutoDimensionStatus {
            dimensions: tool.dimensions,
            constraints: tool.constraints,
            dimensions_required,
            selected_curves,
            curves_selecting: tool.curves_selecting,
        })
    }

    pub(in crate::owner) fn auto_dimension_command(
        &mut self,
        action: GuiAutoDimensionAction,
    ) -> Result<bool, String> {
        match action {
            GuiAutoDimensionAction::Start => self.start_auto_dimension(),
            GuiAutoDimensionAction::SelectCurves => self.update_auto_dimension(|tool| {
                tool.curves_selecting = !tool.curves_selecting;
            }),
            GuiAutoDimensionAction::SetDimensions(value) => self.update_auto_dimension(|tool| {
                tool.dimensions = value;
            }),
            GuiAutoDimensionAction::SetConstraints(value) => self.update_auto_dimension(|tool| {
                tool.constraints = value;
            }),
            GuiAutoDimensionAction::Apply => self.apply_auto_dimension(),
            GuiAutoDimensionAction::Remove => self.remove_auto_dimensions(),
            GuiAutoDimensionAction::Done => self.finish_auto_dimension(),
        }
    }

    pub(in crate::owner) fn process_auto_dimension_event(
        &mut self,
        mut tool: Box<SketchAutoDimensionState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if is_cancel_key(event) {
            return self.close_auto_dimension(tool.edit);
        }
        let outcome = self.pick_auto_dimension_curve(&mut tool, event, window);
        self.sketch_tool = Some(SketchToolState::AutoDimension(tool));
        outcome.unwrap_or_else(|cause| {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            true
        })
    }

    fn start_auto_dimension(&mut self) -> Result<bool, String> {
        self.synchronize_sketch_edit();
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::AutoDimension(Box::new(
            SketchAutoDimensionState {
                edit,
                generation,
                dimensions: true,
                constraints: true,
                curves_selecting: true,
            },
        )));
        self.placement_notice("Auto Dimension: Select curves or click Apply".into());
        Ok(true)
    }

    fn update_auto_dimension(
        &mut self,
        update: impl FnOnce(&mut SketchAutoDimensionState),
    ) -> Result<bool, String> {
        let Some(SketchToolState::AutoDimension(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        update(tool);
        Ok(true)
    }

    fn apply_auto_dimension(&mut self) -> Result<bool, String> {
        let Some((edit, dimensions, constraints)) = self.active_auto_dimension_config() else {
            return Ok(false);
        };
        let curves = self.selected_auto_dimension_curves(edit)?;
        self.clear_geometric_picks(edit)?;
        let plan = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let snapshot = session.snapshot();
            let geometry = snapshot
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            plan_auto_dimension(
                geometry,
                &AutoDimensionOptions {
                    curves,
                    dimensions,
                    constraints,
                },
                snapshot.parameters.units(),
            )
            .map_err(|cause| cause.to_string())?
        };
        if plan.is_empty() {
            return Ok(true);
        }
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Auto Dimension", |snapshot, ids| {
                for constraint in &plan.constraints {
                    let _ = snapshot.create_sketch_geometric_constraint(
                        edit.sketch,
                        constraint,
                        Default::default(),
                        ids,
                    );
                }
                for entry in &plan.dimensions {
                    let input = SketchDimensionCreation {
                        operands: entry.operands.clone(),
                        expression: entry.expression.clone(),
                        reference: false,
                        text_point: Some(entry.text_point),
                    };
                    let _ = snapshot.create_sketch_dimension(
                        edit.sketch,
                        &input,
                        Default::default(),
                        ids,
                    );
                }
                Ok::<(), String>(())
            })
            .map_err(|cause| cause.to_string())?;
        self.sync_auto_dimension_generation(edit)?;
        Ok(true)
    }

    fn remove_auto_dimensions(&mut self) -> Result<bool, String> {
        let Some((edit, _, _)) = self.active_auto_dimension_config() else {
            return Ok(false);
        };
        let curves = self.selected_auto_dimension_curves(edit)?;
        let removable = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            removable_auto_dimensions(geometry, &curves)
        };
        self.clear_geometric_picks(edit)?;
        if removable.is_empty() {
            return Ok(true);
        }
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Remove Auto Dimensions", |snapshot, _ids| {
                for constraint in &removable {
                    let _ = snapshot.delete_sketch_dimension(
                        edit.sketch,
                        *constraint,
                        Default::default(),
                    );
                }
                Ok::<(), String>(())
            })
            .map_err(|cause| cause.to_string())?;
        self.sync_auto_dimension_generation(edit)?;
        Ok(true)
    }

    fn finish_auto_dimension(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::AutoDimension(tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        Ok(self.close_auto_dimension(tool.edit))
    }

    fn close_auto_dimension(&mut self, edit: HeadSketchEdit) -> bool {
        self.command_notice = Some(match self.clear_geometric_picks(edit) {
            Ok(()) => DesktopCommandNotice::Ready,
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
        true
    }

    fn pick_auto_dimension_curve(
        &mut self,
        tool: &mut SketchAutoDimensionState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if !tool.curves_selecting || window.navigation_active() {
            return Ok(false);
        }
        let Some((pixel, _)) = ordinary_click(event) else {
            return Ok(false);
        };
        let Some(hit) =
            self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Curves)?
        else {
            return Ok(false);
        };
        self.store_sketch_click(tool.edit, Some(hit.entity), SelectionClickMode::Toggle)?;
        Ok(true)
    }

    fn active_auto_dimension_config(&self) -> Option<(HeadSketchEdit, bool, bool)> {
        let Some(SketchToolState::AutoDimension(tool)) = self.sketch_tool.as_ref() else {
            return None;
        };
        Some((tool.edit, tool.dimensions, tool.constraints))
    }

    fn selected_auto_dimension_curves(
        &self,
        edit: HeadSketchEdit,
    ) -> Result<Vec<SketchEntityId>, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        Ok(session
            .selected_sketch_picks(edit.sketch)
            .into_iter()
            .filter_map(|pick| match pick.target() {
                SketchPickTarget::Entity(entity) => Some(entity),
                _ => None,
            })
            .collect())
    }

    fn sync_auto_dimension_generation(&mut self, edit: HeadSketchEdit) -> Result<(), String> {
        let generation = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?
            .generation();
        if let Some(SketchToolState::AutoDimension(tool)) = self.sketch_tool.as_mut() {
            tool.generation = generation;
        }
        Ok(())
    }
}

fn is_cancel_key(event: ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
            command: Some(ViewportKey::Cancel),
            pressed: true,
            ..
        })
    )
}
