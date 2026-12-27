// SPDX-License-Identifier: GPL-2.0-only
//! Atomic 2D sketch curve trim mutations validated through the sketch recipe.
use super::{
    Sketch2D, SketchArc2D, SketchEntityEditError, SketchEntityId, SketchError, SketchLineEnd,
    entity_geometry, require_position,
};
use crate::identity::RecipeIdError;
use std::collections::BTreeSet;

/// A planned curve trim operation expressed in sketch coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SketchTrimEdit {
    ShortenLine {
        line: SketchEntityId,
        end: SketchLineEnd,
        position: [f64; 2],
    },
    SplitRemoveLine {
        line: SketchEntityId,
        gap: [[f64; 2]; 2],
    },
    CircleToArc {
        circle: SketchEntityId,
        start: [f64; 2],
        end: [f64; 2],
        counter_clockwise: bool,
    },
    ShortenArc {
        arc: SketchEntityId,
        replace_start: bool,
        position: [f64; 2],
    },
    SplitRemoveArc {
        arc: SketchEntityId,
        gap: [[f64; 2]; 2],
    },
}

/// Surviving and retired curve identities produced by a sketch trim edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchTrimReport {
    pub created_curves: Vec<SketchEntityId>,
    pub retired_curves: Vec<SketchEntityId>,
}

impl Sketch2D {
    /// Apply a planned trim edit atomically and prune orphaned defining points.
    /// Example: `sketch.apply_trim_edit(&edit, &mut reserve)?;`.
    pub fn apply_trim_edit(
        &mut self,
        edit: &SketchTrimEdit,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        let mut candidate = self.clone();
        let report = candidate.dispatch_trim_edit(self, *edit, reserve)?;
        candidate.finalize_edit_candidate(self)?;
        Ok(report)
    }

    fn dispatch_trim_edit(
        &mut self,
        source: &Self,
        edit: SketchTrimEdit,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        use SketchTrimEdit as E;
        match edit {
            E::ShortenLine {
                line,
                end,
                position,
            } => self.apply_shorten_line(line, end, position, reserve),
            E::SplitRemoveLine { line, gap } => {
                self.apply_split_remove_line(source, line, gap, reserve)
            }
            E::CircleToArc {
                circle,
                start,
                end,
                counter_clockwise,
            } => self.apply_circle_to_arc(source, circle, [start, end], counter_clockwise, reserve),
            E::ShortenArc {
                arc,
                replace_start,
                position,
            } => self.apply_shorten_arc(arc, replace_start, position, reserve),
            E::SplitRemoveArc { arc, gap } => {
                self.apply_split_remove_arc(source, arc, gap, reserve)
            }
        }
    }

    fn reserve_two_points_and_curve(
        &mut self,
        pts: [[f64; 2]; 2],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<[SketchEntityId; 3], SketchEntityEditError> {
        let err = SketchEntityEditError::Sketch;
        require_position(pts[0]).map_err(err)?;
        require_position(pts[1]).map_err(err)?;
        let ids = self.reserve_edit_identities(3, reserve)?;
        self.add_defining_point(ids[0], pts[0]).map_err(err)?;
        self.add_defining_point(ids[1], pts[1]).map_err(err)?;
        Ok([ids[0], ids[1], ids[2]])
    }

    fn apply_shorten_line(
        &mut self,
        line: SketchEntityId,
        end: SketchLineEnd,
        position: [f64; 2],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        self.replace_line_endpoint(line, end, position, reserve)?;
        Ok(SketchTrimReport {
            created_curves: Vec::new(),
            retired_curves: Vec::new(),
        })
    }

    fn apply_split_remove_line(
        &mut self,
        source: &Self,
        line: SketchEntityId,
        gap: [[f64; 2]; 2],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        let err = SketchEntityEditError::Sketch;
        let original = *self.line(line).map_err(err)?;
        let [first_cut, second_cut, second_line] =
            self.reserve_two_points_and_curve(gap, reserve)?;
        self.add_line(second_line, [second_cut, original.endpoints[1]])
            .map_err(err)?;
        self.copy_entity_roles(source, original.id, second_line)
            .map_err(err)?;
        self.rewire_line_endpoint(original.id, SketchLineEnd::Last, first_cut)
            .map_err(err)?;
        Ok(SketchTrimReport {
            created_curves: vec![second_line],
            retired_curves: Vec::new(),
        })
    }

    fn apply_circle_to_arc(
        &mut self,
        source: &Self,
        circle_id: SketchEntityId,
        endpoints: [[f64; 2]; 2],
        counter_clockwise: bool,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        let err = SketchEntityEditError::Sketch;
        let circle = *self.circle(circle_id).map_err(err)?;
        let [start_id, end_id, arc_id] = self.reserve_two_points_and_curve(endpoints, reserve)?;
        self.add_arc(arc_id, circle.center, [start_id, end_id], counter_clockwise)
            .map_err(err)?;
        self.copy_entity_roles(source, circle_id, arc_id)
            .map_err(err)?;
        self.retire_entity_and_relations(circle_id)?;
        Ok(SketchTrimReport {
            created_curves: vec![arc_id],
            retired_curves: vec![circle_id],
        })
    }

    fn apply_shorten_arc(
        &mut self,
        arc_id: SketchEntityId,
        replace_start: bool,
        position: [f64; 2],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        self.arc(arc_id).map_err(SketchEntityEditError::Sketch)?;
        require_position(position).map_err(SketchEntityEditError::Sketch)?;
        let point_id = self.reserve_edit_identities(1, reserve)?[0];
        self.add_defining_point(point_id, position)
            .map_err(SketchEntityEditError::Sketch)?;
        self.rewire_arc_endpoint(arc_id, replace_start, point_id)
            .map_err(SketchEntityEditError::Sketch)?;
        Ok(SketchTrimReport {
            created_curves: Vec::new(),
            retired_curves: Vec::new(),
        })
    }

    fn apply_split_remove_arc(
        &mut self,
        source: &Self,
        arc_id: SketchEntityId,
        gap: [[f64; 2]; 2],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        let err = SketchEntityEditError::Sketch;
        let original = *self.arc(arc_id).map_err(err)?;
        let [first_cut, second_cut, second_arc] =
            self.reserve_two_points_and_curve(gap, reserve)?;
        let ccw = original.counter_clockwise;
        self.add_arc(second_arc, original.center, [second_cut, original.end], ccw)
            .map_err(err)?;
        self.copy_entity_roles(source, original.id, second_arc)
            .map_err(err)?;
        self.rewire_arc_endpoint(original.id, false, first_cut)
            .map_err(err)?;
        Ok(SketchTrimReport {
            created_curves: vec![second_arc],
            retired_curves: Vec::new(),
        })
    }

    pub(super) fn rewire_arc_endpoint(
        &mut self,
        arc_id: SketchEntityId,
        replace_start: bool,
        point: SketchEntityId,
    ) -> Result<(), SketchError> {
        self.point(point)?;
        let target: &mut SketchArc2D =
            self.arcs
                .iter_mut()
                .find(|c| c.id == arc_id)
                .ok_or_else(|| {
                    SketchError::Definition(format!("trim arc {arc_id:?}: expected an owned arc"))
                })?;
        if replace_start {
            target.start = point;
        } else {
            target.end = point;
        }
        Ok(())
    }

    pub(super) fn prune_orphan_defining_points(&mut self) -> Result<(), SketchError> {
        let referenced: BTreeSet<SketchEntityId> = entity_geometry::catalogue(self)
            .into_values()
            .flat_map(|shape| shape.ownership_dependencies())
            .collect();
        let orphans: BTreeSet<SketchEntityId> = self
            .defining_points
            .iter()
            .copied()
            .filter(|id| !referenced.contains(id))
            .collect();
        if orphans.is_empty() {
            return Ok(());
        }
        self.retain_surviving_geometry(&orphans);
        self.remove_owned_relations(&orphans)?;
        self.remove_dangling_relations()?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "trim_tests.rs"]
mod tests;
