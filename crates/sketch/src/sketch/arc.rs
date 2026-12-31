// SPDX-License-Identifier: GPL-2.0-only
use super::{Sketch2D, SketchEntityId, SketchError, variables::SketchVariable};

/// Circular arc with shared defining points and a retained authored sweep direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchArc2D {
    pub id: SketchEntityId,
    pub center: SketchEntityId,
    pub start: SketchEntityId,
    pub end: SketchEntityId,
    pub counter_clockwise: bool,
}
impl Sketch2D {
    /// Inspect arcs in insertion order; example: `sketch.arcs()`.
    pub fn arcs(&self) -> &[SketchArc2D] {
        &self.arcs
    }
    /// Resolve an owned arc; example: `sketch.arc(SketchEntityId(9))?`.
    pub fn arc(&self, id: SketchEntityId) -> Result<&SketchArc2D, SketchError> {
        self.arcs.iter().find(|arc| arc.id == id).ok_or_else(|| {
            SketchError::Definition(format!("sketch arc {id:?}: expected an existing arc"))
        })
    }
    /// Add shared arc references and structural circularity; example: `sketch.add_arc(id, center, [start, end], true)?`.
    pub fn add_arc(
        &mut self,
        id: SketchEntityId,
        center: SketchEntityId,
        [start, end]: [SketchEntityId; 2],
        counter_clockwise: bool,
    ) -> Result<(), SketchError> {
        self.require_new_entity(id)?;
        self.require_points([center, start, end])?;
        self.arcs.push(SketchArc2D {
            id,
            center,
            start,
            end,
            counter_clockwise,
        });
        self.entity_order.push(id);
        Ok(())
    }

    fn require_points(&self, pts: [SketchEntityId; 3]) -> Result<(), SketchError> {
        pts.into_iter().try_for_each(|p| self.point(p).map(|_| ()))
    }
    /// Derive radius from center and start without an independent scalar; example: `sketch.arc_radius(id)?`.
    pub fn arc_radius(&self, id: SketchEntityId) -> Result<f64, SketchError> {
        let arc = self.arc(id)?;
        let [center, start] = [self.point(arc.center)?, self.point(arc.start)?];
        self.radius_of_ends(id, center.position, start.position)
    }
    /// Only the collapsed side of a slot is a valid arc of the radius zero (#4430).
    pub(super) fn radius_of_ends(
        &self,
        id: SketchEntityId,
        center: [f64; 2],
        start: [f64; 2],
    ) -> Result<f64, SketchError> {
        if center == start && self.is_collapsed_slot_side(id) {
            return Ok(0.0);
        }
        derived_radius(id, center, start)
    }
    pub(super) fn arc_columns(&self, arc: &SketchArc2D) -> Result<Vec<usize>, SketchError> {
        [arc.center, arc.start, arc.end]
            .into_iter()
            .flat_map(|point| {
                [
                    SketchVariable::Coordinate { point, axis: 0 },
                    SketchVariable::Coordinate { point, axis: 1 },
                ]
            })
            .map(|variable| self.variable_column(variable))
            .collect()
    }
}

pub(super) fn derived_radius(
    id: SketchEntityId,
    center: [f64; 2],
    start: [f64; 2],
) -> Result<f64, SketchError> {
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    if !radius.is_finite() || radius <= 0. {
        return Err(SketchError::Definition(format!(
            "sketch arc {id:?} radius {radius:?}: expected a positive finite derived length"
        )));
    }
    Ok(radius)
}
