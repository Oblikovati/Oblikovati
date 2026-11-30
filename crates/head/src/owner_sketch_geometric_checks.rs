// SPDX-License-Identifier: GPL-2.0-only
//! Conflict detection, preselected spline-handle alignment, and ellipse axis preview for geometric constraints.
#[path = "owner_sketch_geometric_conflicts.rs"]
mod conflicts;
pub(super) use self::conflicts::GeometricConflict;
use self::conflicts::{detect_geometric_conflict, preferred_geometric_relation};
use super::super::*;
use crate::{HeadSketchEdit, sketch_geometric::SketchGeometricState};
use oblikovati_api::wire::AddConstraintArgs;
use oblikovati_gui::{GuiConstraintDialogKind, GuiConstraintDialogState, GuiSketchConstraint};
use oblikovati_model::{
    application_prompts::ApplicationPrompt,
    document_sketch::DocumentSketchId,
    sketch::{
        PlanarConstraint, SketchAxisOperand, SketchConstraintId, SketchEntityId,
        SketchGeometricConstraintCreation, SketchPlane,
    },
};
use oblikovati_session::selection::SketchPickTarget;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn try_preselected_spline_handle(
        &mut self,
        tool: &mut SketchGeometricState,
    ) -> Result<bool, String> {
        if !matches!(
            tool.choice,
            GuiSketchConstraint::Horizontal | GuiSketchConstraint::Vertical
        ) {
            return Ok(false);
        }
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let picks = session.selected_sketch_picks(tool.edit.sketch);
        let [pick] = picks.as_slice() else {
            return Ok(false);
        };
        let SketchPickTarget::Entity(handle_end) = pick.target() else {
            return Ok(false);
        };
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let Some(handle) = geometry
            .spline_handles()
            .iter()
            .find(|item| item.end() == handle_end)
            .copied()
        else {
            return Ok(false);
        };
        let spline = geometry
            .spline(handle.parent())
            .map_err(|cause| cause.to_string())?;
        let Some(&fit_point) = spline.points().get(handle.fit_index()) else {
            return Ok(false);
        };
        let relation = match tool.choice {
            GuiSketchConstraint::Horizontal => PlanarConstraint::Horizontal {
                points: [fit_point, handle.end()],
            },
            GuiSketchConstraint::Vertical => PlanarConstraint::Vertical {
                points: [fit_point, handle.end()],
            },
            _ => return Ok(false),
        };
        let report = self
            .files
            .commands(tool.edit.document)
            .map_err(|cause| cause.to_string())?
            .create_sketch_geometric_constraint_preferred_projected(
                tool.edit.sketch,
                &SketchGeometricConstraintCreation::Relation(relation),
                fit_point,
                |result| result.map_err(|cause| cause.to_string()),
            )
            .map_err(|cause| cause.to_string())?;
        self.record_recent_constraint(tool.edit.sketch, report.constraint.id);
        tool.generation = self.capture_sketch_tool_context()?.1;
        Ok(true)
    }

    pub(super) fn apply_geometric_with_feedback(
        &mut self,
        tool: &mut SketchGeometricState,
        requests: &[AddConstraintArgs],
    ) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        if let Some(conflict) = detect_geometric_conflict(geometry, requests) {
            return Ok(self.handle_geometric_conflict(conflict));
        }
        let before_ids: Vec<SketchConstraintId> =
            geometry.constraints().iter().map(|c| c.id).collect();
        if let Some((relation, preferred)) = preferred_geometric_relation(geometry, requests) {
            let report = self
                .files
                .commands(tool.edit.document)
                .map_err(|cause| cause.to_string())?
                .create_sketch_geometric_constraint_preferred_points_projected(
                    tool.edit.sketch,
                    &SketchGeometricConstraintCreation::Relation(relation),
                    &preferred,
                    |result| result.map_err(|cause| cause.to_string()),
                )
                .map_err(|cause| cause.to_string())?;
            self.record_recent_constraint(tool.edit.sketch, report.constraint.id);
            return Ok(true);
        }
        self.apply_geometric_requests(tool, requests)?;
        self.record_added_constraints(tool.edit, &before_ids)?;
        Ok(true)
    }

    pub(super) fn handle_geometric_conflict(&mut self, conflict: GeometricConflict) -> bool {
        match conflict {
            GeometricConflict::FixedOrReference => {
                self.sketch_memory.constraint_dialog = Some(GuiConstraintDialogState {
                    kind: GuiConstraintDialogKind::FixedOrReference,
                });
            }
            GeometricConflict::AlreadyExists => {
                let frequency = self
                    .prompt_frequencies
                    .frequency(ApplicationPrompt::DuplicateSketchConstraint);
                if !frequency.suppressed() {
                    self.sketch_memory.constraint_dialog = Some(GuiConstraintDialogState {
                        kind: GuiConstraintDialogKind::AlreadyExists,
                    });
                }
            }
            GeometricConflict::OverConstrained => {
                let frequency = self
                    .prompt_frequencies
                    .frequency(ApplicationPrompt::OverConstrainedSketch);
                if !frequency.suppressed() {
                    self.sketch_memory.constraint_dialog = Some(GuiConstraintDialogState {
                        kind: GuiConstraintDialogKind::OverConstrained,
                    });
                }
            }
            GeometricConflict::FailedToCreate => {
                self.sketch_memory.constraint_dialog = Some(GuiConstraintDialogState {
                    kind: GuiConstraintDialogKind::FailedToCreate,
                });
            }
        }
        false
    }

    pub(in crate::owner) fn start_automatic_sketch_on(
        &mut self,
        placement: oblikovati_model::document_sketch::SketchPlacement,
        context: &str,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| format!("{context}: expected an active part document"))?;
        self.create_automatic_sketch_for_edit(
            document,
            &oblikovati_model::history::DocumentSketchCreation {
                name: String::new(),
                placement,
                orientation: None,
                project_origin: true,
            },
        )?;
        Ok(true)
    }

    pub(in crate::owner) fn dismiss_constraint_dialog(&mut self) -> Result<bool, String> {
        let had = self.sketch_memory.constraint_dialog.take().is_some();
        if had
            && let Some(crate::sketch_tool::SketchToolState::Geometric(tool)) =
                self.sketch_tool.as_mut()
        {
            let edit = tool.edit;
            let choice = tool.choice;
            tool.midpoint_lines.clear();
            self.clear_geometric_picks(edit)?;
            self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
                message: format!(
                    "{}: {}",
                    choice.label(),
                    crate::sketch_geometric::prompt_for(choice, 0)
                ),
            });
        }
        Ok(had)
    }

    pub(super) fn record_recent_constraint(
        &mut self,
        sketch: DocumentSketchId,
        id: SketchConstraintId,
    ) {
        let entry = (sketch, id);
        if !self.sketch_memory.recent_constraints.contains(&entry) {
            self.sketch_memory.recent_constraints.push(entry);
        }
    }

    fn record_added_constraints(
        &mut self,
        edit: HeadSketchEdit,
        before_ids: &[SketchConstraintId],
    ) -> Result<(), String> {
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
        let added: Vec<SketchConstraintId> = geometry
            .constraints()
            .iter()
            .map(|c| c.id)
            .filter(|id| !before_ids.contains(id))
            .collect();
        for id in added {
            self.record_recent_constraint(edit.sketch, id);
        }
        Ok(())
    }

    pub(in crate::owner) fn gui_active_sketch_constraint(&self) -> Option<GuiSketchConstraint> {
        let Some(crate::sketch_tool::SketchToolState::Geometric(tool)) = self.sketch_tool.as_ref()
        else {
            return None;
        };
        if tool.shift_held {
            return match tool.choice {
                GuiSketchConstraint::Horizontal => Some(GuiSketchConstraint::Vertical),
                GuiSketchConstraint::Vertical => Some(GuiSketchConstraint::Horizontal),
                other => Some(other),
            };
        }
        Some(tool.choice)
    }

    pub(in crate::owner) fn sketch_ellipse_axis_preview(
        &self,
    ) -> Option<(SketchPlane, [[f64; 2]; 2])> {
        let (edit, ellipse_id, major_axis) = self.previewed_ellipse_axis()?;
        let session = self.files.workspace().session(edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .ok()?
            .geometry();
        let ellipse = geometry.ellipse(ellipse_id).ok()?;
        let center = geometry.point(ellipse.center()).ok()?.position;
        let [u, v] = ellipse.major_axis();
        let axis = if major_axis { [u, v] } else { [-v, u] };
        let len = axis[0].hypot(axis[1]);
        if !len.is_finite() || len <= f64::EPSILON {
            return None;
        }
        let (ux, uy) = (axis[0] / len, axis[1] / len);
        let r = ellipse.radii()[usize::from(!major_axis)];
        let first = [center[0] - ux * r, center[1] - uy * r];
        let second = [center[0] + ux * r, center[1] + uy * r];
        Some((edit.plane, [first, second]))
    }

    fn previewed_ellipse_axis(&self) -> Option<(HeadSketchEdit, SketchEntityId, bool)> {
        if let Some(crate::sketch_tool::SketchToolState::Geometric(tool)) =
            self.sketch_tool.as_ref()
            && matches!(
                tool.choice,
                GuiSketchConstraint::Horizontal
                    | GuiSketchConstraint::Vertical
                    | GuiSketchConstraint::Parallel
                    | GuiSketchConstraint::Perpendicular
                    | GuiSketchConstraint::Collinear
            )
            && let Some(ellipse_id) = tool.hovered_ellipse
        {
            return Some((tool.edit, ellipse_id, true));
        }
        let edit = self.active_sketch_edit()?;
        let glyph = self.sketch_memory.context.as_ref()?.glyph?;
        let session = self.files.workspace().session(edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .ok()?
            .geometry();
        let constraint = geometry.constraints().iter().find(|c| c.id == glyph)?;
        let (ellipse_id, major_axis) = ellipse_in_relation(&constraint.relation)?;
        Some((edit, ellipse_id, major_axis))
    }
}

fn ellipse_in_relation(relation: &PlanarConstraint) -> Option<(SketchEntityId, bool)> {
    match relation {
        PlanarConstraint::EllipseAxisAlignment {
            ellipse,
            major_axis,
            ..
        } => Some((*ellipse, *major_axis)),
        PlanarConstraint::AxisRelation { axes, .. } | PlanarConstraint::AxisCollinear { axes } => {
            axes.iter().find_map(|axis| match *axis {
                SketchAxisOperand::Ellipse {
                    ellipse,
                    major_axis,
                } => Some((ellipse, major_axis)),
                SketchAxisOperand::Line { .. } => None,
            })
        }
        _ => None,
    }
}
