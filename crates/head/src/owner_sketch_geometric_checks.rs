// SPDX-License-Identifier: GPL-2.0-only
//! Conflict detection, preselected spline-handle alignment, and ellipse axis preview for geometric constraints.
#[path = "owner_sketch_geometric_conflicts.rs"]
mod conflicts;

use self::conflicts::{GeometricConflict, detect_geometric_conflict};
use super::super::*;
use crate::{HeadSketchEdit, sketch_geometric::SketchGeometricState};
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_gui::{GuiConstraintDialogKind, GuiConstraintDialogState, GuiSketchConstraint};
use oblikovati_model::{
    application_prompts::ApplicationPrompt,
    document_sketch::DocumentSketchId,
    sketch::{
        PlanarConstraint, Sketch2D, SketchAxisOperand, SketchConstraintId, SketchEntityId,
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
        if let Some((relation, preferred)) = preferred_point_alignment(geometry, requests) {
            let report = self
                .files
                .commands(tool.edit.document)
                .map_err(|cause| cause.to_string())?
                .create_sketch_geometric_constraint_preferred_projected(
                    tool.edit.sketch,
                    &SketchGeometricConstraintCreation::Relation(relation),
                    preferred,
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

    fn handle_geometric_conflict(&mut self, conflict: GeometricConflict) -> bool {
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
                self.sketch_memory.constraint_dialog = Some(GuiConstraintDialogState {
                    kind: GuiConstraintDialogKind::OverConstrained,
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
                self.sketch_tool.as_ref()
        {
            let edit = tool.edit;
            let choice = tool.choice;
            self.clear_geometric_picks(edit)?;
            self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
                message: format!(
                    "{}: {}",
                    choice.label(),
                    crate::sketch_geometric::prompt_for(choice, false)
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
        if let Some(crate::sketch_tool::SketchToolState::Geometric(tool)) =
            self.sketch_tool.as_ref()
        {
            if !matches!(
                tool.choice,
                GuiSketchConstraint::Horizontal
                    | GuiSketchConstraint::Vertical
                    | GuiSketchConstraint::Perpendicular
            ) {
                return None;
            }
            let ellipse_id = tool.hovered_ellipse?;
            return self.ellipse_axis_segment(tool.edit, ellipse_id, true);
        }
        let context = self.sketch_memory.context.as_ref()?;
        let glyph = context.glyph?;
        let edit = self.active_sketch_edit()?;
        let session = self.files.workspace().session(edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .ok()?
            .geometry();
        let (ellipse_id, major_axis) = constraint_ellipse_axis(geometry, glyph)?;
        self.ellipse_axis_segment(edit, ellipse_id, major_axis)
    }

    fn ellipse_axis_segment(
        &self,
        edit: HeadSketchEdit,
        ellipse_id: SketchEntityId,
        major_axis: bool,
    ) -> Option<(SketchPlane, [[f64; 2]; 2])> {
        let session = self.files.workspace().session(edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .ok()?
            .geometry();
        let ellipse = geometry.ellipse(ellipse_id).ok()?;
        let center = geometry.point(ellipse.center()).ok()?.position;
        let axis = ellipse.major_axis();
        let len = axis[0].hypot(axis[1]);
        if !len.is_finite() || len <= f64::EPSILON {
            return None;
        }
        let (ux, uy, r) = if major_axis {
            (axis[0] / len, axis[1] / len, ellipse.radii()[0])
        } else {
            (-axis[1] / len, axis[0] / len, ellipse.radii()[1])
        };
        let first = [center[0] - ux * r, center[1] - uy * r];
        let second = [center[0] + ux * r, center[1] + uy * r];
        Some((edit.plane, [first, second]))
    }
}

fn constraint_ellipse_axis(
    geometry: &Sketch2D,
    constraint: SketchConstraintId,
) -> Option<(SketchEntityId, bool)> {
    let found = geometry.constraints().iter().find(|c| c.id == constraint)?;
    match &found.relation {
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

fn preferred_point_alignment(
    geometry: &Sketch2D,
    requests: &[AddConstraintArgs],
) -> Option<(PlanarConstraint, SketchEntityId)> {
    let [request] = requests else {
        return None;
    };
    let refs = request.entities.as_deref()?;
    let [first, second] = *refs else {
        return None;
    };
    let (a, b) = (SketchEntityId(first), SketchEntityId(second));
    if geometry.point(a).is_err() || geometry.point(b).is_err() {
        return None;
    }
    let kind = GeometricConstraintKind(request.kind.clone().into());
    let relation = if kind == GEO_CONSTRAINT_HORIZONTAL || kind == GEO_CONSTRAINT_HORIZONTAL_ALIGN {
        PlanarConstraint::Horizontal { points: [a, b] }
    } else if kind == GEO_CONSTRAINT_VERTICAL || kind == GEO_CONSTRAINT_VERTICAL_ALIGN {
        PlanarConstraint::Vertical { points: [a, b] }
    } else {
        return None;
    };
    Some((relation, b))
}
