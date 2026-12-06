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
        let report = match *edit {
            SketchTrimEdit::ShortenLine {
                line,
                end,
                position,
            } => candidate.apply_shorten_line(line, end, position, reserve)?,
            SketchTrimEdit::SplitRemoveLine { line, gap } => {
                candidate.apply_split_remove_line(self, line, gap, reserve)?
            }
            SketchTrimEdit::CircleToArc {
                circle,
                start,
                end,
                counter_clockwise,
            } => candidate.apply_circle_to_arc(
                self,
                circle,
                [start, end],
                counter_clockwise,
                reserve,
            )?,
            SketchTrimEdit::ShortenArc {
                arc,
                replace_start,
                position,
            } => candidate.apply_shorten_arc(arc, replace_start, position, reserve)?,
            SketchTrimEdit::SplitRemoveArc { arc, gap } => {
                candidate.apply_split_remove_arc(self, arc, gap, reserve)?
            }
        };
        candidate
            .prune_orphan_defining_points()
            .map_err(SketchEntityEditError::Sketch)?;
        let validated =
            Self::from_recipe(&candidate.recipe()).map_err(SketchEntityEditError::Sketch)?;
        *self = validated;
        Ok(report)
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
        let original = *self.line(line).map_err(SketchEntityEditError::Sketch)?;
        require_position(gap[0]).map_err(SketchEntityEditError::Sketch)?;
        require_position(gap[1]).map_err(SketchEntityEditError::Sketch)?;
        let ids = self.reserve_edit_identities(3, reserve)?;
        let [first_cut, second_cut, second_line] = [ids[0], ids[1], ids[2]];
        self.add_defining_point(first_cut, gap[0])
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_defining_point(second_cut, gap[1])
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_line(second_line, [second_cut, original.endpoints[1]])
            .map_err(SketchEntityEditError::Sketch)?;
        self.copy_entity_roles(source, original.id, second_line)
            .map_err(SketchEntityEditError::Sketch)?;
        self.rewire_line_endpoint(original.id, SketchLineEnd::Last, first_cut)
            .map_err(SketchEntityEditError::Sketch)?;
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
        let circle = *self
            .circle(circle_id)
            .map_err(SketchEntityEditError::Sketch)?;
        require_position(endpoints[0]).map_err(SketchEntityEditError::Sketch)?;
        require_position(endpoints[1]).map_err(SketchEntityEditError::Sketch)?;
        let ids = self.reserve_edit_identities(3, reserve)?;
        let [start_id, end_id, arc_id] = [ids[0], ids[1], ids[2]];
        self.add_defining_point(start_id, endpoints[0])
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_defining_point(end_id, endpoints[1])
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_arc(arc_id, circle.center, [start_id, end_id], counter_clockwise)
            .map_err(SketchEntityEditError::Sketch)?;
        self.copy_entity_roles(source, circle_id, arc_id)
            .map_err(SketchEntityEditError::Sketch)?;
        let retired = BTreeSet::from([circle_id]);
        self.retain_surviving_geometry(&retired);
        self.remove_owned_relations(&retired)
            .map_err(SketchEntityEditError::Sketch)?;
        self.remove_dangling_relations()
            .map_err(SketchEntityEditError::Sketch)?;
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
        let original = *self.arc(arc_id).map_err(SketchEntityEditError::Sketch)?;
        require_position(gap[0]).map_err(SketchEntityEditError::Sketch)?;
        require_position(gap[1]).map_err(SketchEntityEditError::Sketch)?;
        let ids = self.reserve_edit_identities(3, reserve)?;
        let [first_cut, second_cut, second_arc] = [ids[0], ids[1], ids[2]];
        self.add_defining_point(first_cut, gap[0])
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_defining_point(second_cut, gap[1])
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_arc(
            second_arc,
            original.center,
            [second_cut, original.end],
            original.counter_clockwise,
        )
        .map_err(SketchEntityEditError::Sketch)?;
        self.copy_entity_roles(source, original.id, second_arc)
            .map_err(SketchEntityEditError::Sketch)?;
        self.rewire_arc_endpoint(original.id, false, first_cut)
            .map_err(SketchEntityEditError::Sketch)?;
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
        let target: &mut SketchArc2D = self
            .arcs
            .iter_mut()
            .find(|candidate| candidate.id == arc_id)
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
