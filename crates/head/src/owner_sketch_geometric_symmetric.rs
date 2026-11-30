// SPDX-License-Identifier: GPL-2.0-only
//! Symmetric constraint conflict detection and early point-pair duplicate feedback.
use super::super::*;
use super::checks::GeometricConflict;
use crate::sketch_geometric::SketchGeometricState;
use oblikovati_api::{types::GEO_CONSTRAINT_SYMMETRY, wire::AddConstraintArgs};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn check_early_symmetric_duplicate(
        &mut self,
        tool: &SketchGeometricState,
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
        let picks = session.selected_sketch_picks(tool.edit.sketch);
        if has_early_symmetric_point_duplicate(geometry, &picks) {
            self.handle_geometric_conflict(GeometricConflict::AlreadyExists);
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::owner) fn gui_active_sketch_constraint_picks(&self) -> usize {
        let Some(crate::sketch_tool::SketchToolState::Geometric(tool)) = self.sketch_tool.as_ref()
        else {
            return 0;
        };
        self.files
            .workspace()
            .session(tool.edit.document)
            .map(|session| session.selected_sketch_picks(tool.edit.sketch).len())
            .unwrap_or(0)
    }
}

pub(super) fn detect_symmetric_conflict(
    geometry: &Sketch2D,
    request: &AddConstraintArgs,
) -> Option<GeometricConflict> {
    if request.kind != GEO_CONSTRAINT_SYMMETRY.0 {
        return None;
    }
    let [first, second, axis] = *request.entities.as_deref()? else {
        return None;
    };
    let pair = [SketchEntityId(first), SketchEntityId(second)];
    let axis = SketchEntityId(axis);
    if has_symmetric_relation(geometry, pair, Some(axis)) {
        return Some(GeometricConflict::AlreadyExists);
    }
    if entity_is_fixed(geometry, pair[0]) && entity_is_fixed(geometry, pair[1]) {
        return Some(GeometricConflict::FixedOrReference);
    }
    None
}

pub(super) fn has_early_symmetric_point_duplicate(
    geometry: &Sketch2D,
    picks: &[oblikovati_session::selection::SketchPick],
) -> bool {
    let [first, second] = picks else {
        return false;
    };
    let (
        oblikovati_session::selection::SketchPickTarget::Entity(a),
        oblikovati_session::selection::SketchPickTarget::Entity(b),
    ) = (first.target(), second.target())
    else {
        return false;
    };
    if geometry.point(a).is_err() || geometry.point(b).is_err() {
        return false;
    }
    has_symmetric_relation(geometry, [a, b], None)
}

pub(super) fn has_symmetric_relation(
    geometry: &Sketch2D,
    pair: [SketchEntityId; 2],
    axis: Option<SketchEntityId>,
) -> bool {
    geometry.constraints().iter().any(|c| match c.relation {
        PlanarConstraint::Symmetric {
            elements,
            axis: existing_axis,
        } => {
            let same_pair = elements == pair || elements == [pair[1], pair[0]];
            let same_axis = axis.is_none_or(|wanted| existing_axis == wanted);
            same_pair && same_axis
        }
        _ => false,
    })
}

fn entity_is_fixed(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    if geometry.point(id).is_ok() {
        return point_is_fixed(geometry, id);
    }
    if let Ok(line) = geometry.line(id) {
        return line
            .endpoints
            .iter()
            .all(|pt| point_is_fixed(geometry, *pt));
    }
    if let Ok(circle) = geometry.circle(id) {
        let fixed_circle = geometry.constraints().iter().any(|c| {
            matches!(c.relation, PlanarConstraint::FixCircle { circle: c_id, .. } if c_id == id)
        });
        return fixed_circle || point_is_fixed(geometry, circle.center);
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
