// SPDX-License-Identifier: GPL-2.0-only
//! Conflict detection, preselected spline-handle alignment, and ellipse axis preview for geometric constraints.
use super::super::*;
use crate::{HeadSketchEdit, sketch_geometric::SketchGeometricState};
use oblikovati_api::{types::*, wire::AddConstraintArgs};
use oblikovati_gui::{GuiConstraintDialogKind, GuiConstraintDialogState, GuiSketchConstraint};
use oblikovati_model::{
    application_prompts::ApplicationPrompt,
    document_sketch::DocumentSketchId,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
        SketchGeometricConstraintCreation, SketchPlane,
    },
};
use oblikovati_session::selection::SketchPickTarget;

pub(super) enum GeometricConflict {
    FixedOrReference,
    AlreadyExists,
    OverConstrained,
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
        let Some(crate::sketch_tool::SketchToolState::Geometric(tool)) = self.sketch_tool.as_ref()
        else {
            return None;
        };
        if !matches!(
            tool.choice,
            GuiSketchConstraint::Horizontal | GuiSketchConstraint::Vertical
        ) {
            return None;
        }
        let ellipse_id = tool.hovered_ellipse?;
        let session = self.files.workspace().session(tool.edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .ok()?
            .geometry();
        let ellipse = geometry.ellipse(ellipse_id).ok()?;
        let center = geometry.point(ellipse.center()).ok()?.position;
        let axis = ellipse.major_axis();
        let len = axis[0].hypot(axis[1]);
        if !len.is_finite() || len <= f64::EPSILON {
            return None;
        }
        let ux = axis[0] / len;
        let uy = axis[1] / len;
        let r = ellipse.radii()[0];
        let first = [center[0] - ux * r, center[1] - uy * r];
        let second = [center[0] + ux * r, center[1] + uy * r];
        Some((tool.edit.plane, [first, second]))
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

fn detect_geometric_conflict(
    geometry: &Sketch2D,
    requests: &[AddConstraintArgs],
) -> Option<GeometricConflict> {
    let [request] = requests else {
        return None;
    };
    let refs = request.entities.as_deref()?;
    let kind = GeometricConstraintKind(request.kind.clone().into());
    if kind == GEO_CONSTRAINT_HORIZONTAL || kind == GEO_CONSTRAINT_VERTICAL {
        let vertical = kind == GEO_CONSTRAINT_VERTICAL;
        if let [entity] = *refs {
            let id = SketchEntityId(entity);
            if let Ok(line) = geometry.line(id) {
                if has_line_alignment(geometry, id, vertical) {
                    return Some(GeometricConflict::AlreadyExists);
                }
                if line
                    .endpoints
                    .iter()
                    .all(|pt| point_is_fixed(geometry, *pt))
                {
                    return Some(GeometricConflict::FixedOrReference);
                }
                if has_line_alignment(geometry, id, !vertical) {
                    return Some(GeometricConflict::OverConstrained);
                }
            }
            if geometry.ellipse(id).is_ok() {
                let major_axis = request
                    .use_ellipse_major_axis
                    .as_deref()
                    .copied()
                    .unwrap_or(true);
                if has_ellipse_alignment(geometry, id, major_axis, vertical) {
                    return Some(GeometricConflict::AlreadyExists);
                }
                if has_ellipse_alignment(geometry, id, major_axis, !vertical) {
                    return Some(GeometricConflict::OverConstrained);
                }
            }
        } else if let [a, b] = *refs {
            let pair = [SketchEntityId(a), SketchEntityId(b)];
            if has_point_alignment(geometry, pair, vertical) {
                return Some(GeometricConflict::AlreadyExists);
            }
        }
    }
    if let [a, b] = *refs {
        let pair = [SketchEntityId(a), SketchEntityId(b)];
        let dup = if kind == GEO_CONSTRAINT_TANGENT {
            Some(has_tangent_relation(geometry, pair))
        } else if kind == GEO_CONSTRAINT_EQUAL_LENGTH || kind == GEO_CONSTRAINT_EQUAL_RADIUS {
            Some(has_equal_relation(geometry, pair))
        } else {
            None
        };
        if let Some(exists) = dup {
            if exists {
                return Some(GeometricConflict::AlreadyExists);
            }
            if curve_is_fixed(geometry, pair[0]) && curve_is_fixed(geometry, pair[1]) {
                return Some(GeometricConflict::FixedOrReference);
            }
        }
    }
    None
}

fn has_equal_relation(geometry: &Sketch2D, pair: [SketchEntityId; 2]) -> bool {
    let rev = [pair[1], pair[0]];
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::Lines {
            lines,
            relation: oblikovati_model::sketch::LineRelation::EqualLength,
        } => lines == pair || lines == rev,
        PlanarConstraint::EqualRadius { curves } => curves == pair || curves == rev,
        _ => false,
    })
}

fn has_tangent_relation(geometry: &Sketch2D, pair: [SketchEntityId; 2]) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::LineTangent { line, curve, .. } => {
            [line, curve] == pair || [curve, line] == pair
        }
        PlanarConstraint::CircularTangent { curves, .. } => {
            curves == pair || curves == [pair[1], pair[0]]
        }
        _ => false,
    })
}

fn curve_is_fixed(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    if let Ok(line) = geometry.line(id) {
        return line
            .endpoints
            .iter()
            .all(|pt| point_is_fixed(geometry, *pt));
    }
    if let Ok(circle) = geometry.circle(id) {
        let fixed_circle = geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::FixCircle { circle: c_id, .. } if c_id == id));
        if fixed_circle {
            return true;
        }
        let driving_size = geometry.constraints().iter().any(|c| {
            !geometry.dimension_is_reference(c.id).unwrap_or(false)
                && matches!(
                    c.relation,
                    PlanarConstraint::Radius { curve, .. }
                        | PlanarConstraint::Diameter { curve, .. }
                    if curve == id
                )
        });
        return point_is_fixed(geometry, circle.center) && driving_size;
    }
    if let Ok(arc) = geometry.arc(id) {
        return point_is_fixed(geometry, arc.center)
            && point_is_fixed(geometry, arc.start)
            && point_is_fixed(geometry, arc.end);
    }
    false
}

fn point_is_fixed(geometry: &Sketch2D, point: SketchEntityId) -> bool {
    geometry.constraints().iter().any(|c| match &c.relation {
        PlanarConstraint::Fix { point: id, .. } => *id == point,
        PlanarConstraint::Ground { points } => points.iter().any(|p| p.id == point),
        _ => false,
    })
}

fn has_line_alignment(geometry: &Sketch2D, line: SketchEntityId, vertical: bool) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::LineHorizontal { line: id } => !vertical && id == line,
        PlanarConstraint::LineVertical { line: id } => vertical && id == line,
        _ => false,
    })
}

fn has_point_alignment(geometry: &Sketch2D, pair: [SketchEntityId; 2], vertical: bool) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::Horizontal { points } => {
            !vertical && (points == pair || points == [pair[1], pair[0]])
        }
        PlanarConstraint::Vertical { points } => {
            vertical && (points == pair || points == [pair[1], pair[0]])
        }
        _ => false,
    })
}

fn has_ellipse_alignment(
    geometry: &Sketch2D,
    ellipse: SketchEntityId,
    major_axis: bool,
    vertical: bool,
) -> bool {
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::EllipseAxisAlignment {
                ellipse: id,
                major_axis: m,
                vertical: v,
            } if id == ellipse && m == major_axis && v == vertical
        )
    })
}
