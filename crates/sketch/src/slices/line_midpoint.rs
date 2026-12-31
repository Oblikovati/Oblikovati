// SPDX-License-Identifier: GPL-2.0-only
//! The midpoint of a line as a point of a relation, such as Horizontal (#4430).

use super::SketchConstraintSlice;
use crate::sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use std::collections::BTreeMap;

/// The lines of the selection that stand for their midpoint, with a comma between them.
pub(super) const MIDPOINTS: &str = "midpoints";

type PanelValues = BTreeMap<String, PanelValue>;

impl SketchConstraintSlice {
    /// The role of a pick near the midpoint of a line that can turn. The first pick of a relation
    /// takes the line, because the line alone can be horizontal.
    pub const MIDPOINT_ROLE: &'static str = "midpoint";
    /// The role of a pick near the midpoint of a fixed line. Its direction cannot change, thus only
    /// its midpoint is of use.
    pub const FIXED_MIDPOINT_ROLE: &'static str = "fixed midpoint";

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
        let Some(PanelValue::Text(lines)) = changed.remove(MIDPOINTS) else {
            return Ok(changed);
        };
        let Some(PanelValue::Selection(picks)) = changed.get_mut("entities") else {
            return Ok(changed);
        };
        for line in lines.split(',') {
            for pick in picks.iter_mut().filter(|pick| *pick == line) {
                *pick = midpoint_of(sketch, line, ids)?.0.to_string();
            }
        }
        Ok(changed)
    }
}

fn midpoint_of(
    sketch: &mut Sketch2D,
    line: &str,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, DomainError> {
    let line = line.parse().map_err(|_| DomainError::Validation {
        subject: format!("sketch midpoint of {line:?}"),
        expected: "the number of a sketch line".into(),
    })?;
    let line = SketchEntityId(line);
    match known_midpoint(sketch, line) {
        Some(known) => Ok(known),
        None => add_midpoint(sketch, line, ids),
    }
}

fn add_midpoint(
    sketch: &mut Sketch2D,
    line: SketchEntityId,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, DomainError> {
    let point = SketchEntityId(ids.allocate()?);
    let relation = SketchConstraintId(ids.allocate()?);
    let at = middle(sketch, line)?;
    let added = sketch.add_point(point, at);
    added.map_err(|cause| cause.into_domain_error())?;
    let related = sketch.add_constraint(relation, PlanarConstraint::Midpoint { point, line });
    related.map_err(|cause| cause.into_domain_error())?;
    Ok(point)
}

fn known_midpoint(sketch: &Sketch2D, wanted: SketchEntityId) -> Option<SketchEntityId> {
    sketch
        .constraints()
        .iter()
        .find_map(|it| match it.relation {
            PlanarConstraint::Midpoint { point, line } if line == wanted => Some(point),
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
