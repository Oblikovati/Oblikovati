// SPDX-License-Identifier: GPL-2.0-only
//! The midpoint of a line or arc as a point of a relation, such as Horizontal (#4430).

use super::SketchConstraintSlice;
use crate::sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use std::collections::BTreeMap;

/// The curves of the selection that stand for their midpoint, with a comma between them. The
/// selection can have the same curve one more time, as the curve itself.
pub(super) const MIDPOINTS: &str = "midpoints";

type PanelValues = BTreeMap<String, PanelValue>;

impl SketchConstraintSlice {
    /// The role of a pick near the midpoint of a line that can turn. The first pick of a relation
    /// takes the line, because the line alone can be horizontal.
    pub const MIDPOINT_ROLE: &'static str = "midpoint";
    /// The role of a pick near the midpoint of a fixed line. Its direction cannot change, thus only
    /// its midpoint is of use.
    pub const FIXED_MIDPOINT_ROLE: &'static str = "fixed midpoint";
    /// The role of a pick near the midpoint of an arc. A dimension takes the point, because the
    /// user can pick the arc at each other place (dimension-arc-length-15).
    pub const ARC_MIDPOINT_ROLE: &'static str = "arc midpoint";

    /// Whether one of the picks stands for the midpoint of its curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchConstraintSlice;
    /// assert!(!SketchConstraintSlice::has_midpoints(&Default::default()));
    /// ```
    pub fn has_midpoints(values: &PanelValues) -> bool {
        values.contains_key(MIDPOINTS)
    }

    /// The values with a sketch point in place of each picked midpoint. A new point gets a Midpoint
    /// relation; a point that is at the midpoint already serves again.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchConstraintSlice};
    /// let mut ids = oblikovati_foundation::RecipeIdAllocator::default();
    /// let mut sketch = Sketch2D::default();
    /// let values = Default::default();
    /// let same = SketchConstraintSlice::with_midpoints(&values, &mut sketch, &mut ids).unwrap();
    /// assert!(same.is_empty());
    /// ```
    pub fn with_midpoints(
        values: &PanelValues,
        sketch: &mut Sketch2D,
        ids: &mut RecipeIdAllocator,
    ) -> Result<PanelValues, DomainError> {
        let mut changed = values.clone();
        let Some(PanelValue::Text(curves)) = changed.remove(MIDPOINTS) else {
            return Ok(changed);
        };
        let Some(PanelValue::Selection(picks)) = changed.get_mut("entities") else {
            return Ok(changed);
        };
        for line in curves.split(',') {
            if let Some(pick) = picks.iter_mut().find(|pick| *pick == line) {
                *pick = midpoint_of(sketch, line, ids)?.0.to_string();
            }
        }
        Ok(changed)
    }
}

/// The picks of the selection in their sequence, each with `true` when it stands for the midpoint.
pub(super) fn marked_midpoints(values: &PanelValues, ids: &[u64]) -> Vec<bool> {
    let marked = match values.get(MIDPOINTS) {
        Some(PanelValue::Text(curves)) => curves.as_str(),
        _ => "",
    };
    let mut marked: Vec<u64> = marked.split(',').filter_map(|id| id.parse().ok()).collect();
    let mut take = |id: &u64| {
        let place = marked.iter().position(|marked| marked == id);
        place.map(|place| marked.swap_remove(place)).is_some()
    };
    ids.iter().map(&mut take).collect()
}

fn midpoint_of(
    sketch: &mut Sketch2D,
    curve: &str,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, DomainError> {
    let curve = curve.parse().map_err(|_| DomainError::Validation {
        subject: format!("sketch midpoint of {curve:?}"),
        expected: "the number of a sketch line or arc".into(),
    })?;
    let curve = SketchEntityId(curve);
    match known_midpoint(sketch, curve) {
        Some(known) => Ok(known),
        None => add_midpoint(sketch, curve, ids),
    }
}

fn add_midpoint(
    sketch: &mut Sketch2D,
    curve: SketchEntityId,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, DomainError> {
    let point = SketchEntityId(ids.allocate()?);
    let relation = SketchConstraintId(ids.allocate()?);
    let (at, middle_of) = place_at_middle(sketch, curve, point)?;
    let added = sketch.add_point(point, at);
    added.map_err(|cause| cause.into_domain_error())?;
    let related = sketch.add_constraint(relation, middle_of);
    related.map_err(|cause| cause.into_domain_error())?;
    Ok(point)
}

/// The middle of a line or an arc, and the relation that keeps `point` there.
fn place_at_middle(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    point: SketchEntityId,
) -> Result<([f64; 2], PlanarConstraint), DomainError> {
    if sketch.arc(curve).is_ok() {
        let at = sketch.arc_midpoint(curve);
        let at = at.map_err(|cause| cause.into_domain_error())?;
        return Ok((at, PlanarConstraint::ArcMidpoint { point, arc: curve }));
    }
    let relation = PlanarConstraint::Midpoint { point, line: curve };
    Ok((middle(sketch, curve)?, relation))
}

fn known_midpoint(sketch: &Sketch2D, wanted: SketchEntityId) -> Option<SketchEntityId> {
    sketch
        .constraints()
        .iter()
        .find_map(|it| match it.relation {
            PlanarConstraint::Midpoint { point, line } if line == wanted => Some(point),
            PlanarConstraint::ArcMidpoint { point, arc } if arc == wanted => Some(point),
            _ => None,
        })
}

fn middle(sketch: &Sketch2D, line: SketchEntityId) -> Result<[f64; 2], DomainError> {
    let place = || {
        let [from, to] = sketch.line(line)?.endpoints;
        let ends = [sketch.point(from)?.position, sketch.point(to)?.position];
        Ok([0, 1].map(|axis| (ends[0][axis] + ends[1][axis]) * 0.5))
    };
    place().map_err(|cause: crate::sketch::SketchError| cause.into_domain_error())
}
