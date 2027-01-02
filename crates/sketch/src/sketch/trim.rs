// SPDX-License-Identifier: GPL-2.0-only
//! Atomic 2D sketch curve trim mutations validated through the sketch recipe.
use super::{
    Sketch2D, SketchEntityEditError, SketchEntityId, SketchError, SketchLineEnd, entity_geometry,
    require_position,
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
        match edit {
            SketchTrimEdit::ShortenLine {
                line,
                end,
                position,
            } => self.apply_shorten_line(line, end, position, reserve),
            SketchTrimEdit::SplitRemoveLine { line, gap } => {
                self.apply_split_remove_line(source, line, gap, reserve)
            }
            other => self.dispatch_curved_trim(source, other, reserve),
        }
    }

    fn dispatch_curved_trim(
        &mut self,
        source: &Self,
        edit: SketchTrimEdit,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        use SketchTrimEdit as E;
        match edit {
            E::CircleToArc {
                circle,
                start,
                end,
                counter_clockwise: ccw,
            } => self.apply_circle_to_arc(source, circle, [start, end], ccw, reserve),
            other => self.dispatch_arc_trim(source, other, reserve),
        }
    }

    fn dispatch_arc_trim(
        &mut self,
        source: &Self,
        edit: SketchTrimEdit,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        use SketchTrimEdit as E;
        match edit {
            E::ShortenArc {
                arc,
                replace_start,
                position,
            } => self.apply_shorten_arc(arc, replace_start, position, reserve),
            E::SplitRemoveArc { arc, gap } => {
                self.apply_split_remove_arc(source, arc, gap, reserve)
            }
            _ => unreachable!("non-arc trims handled before dispatch_arc_trim"),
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
        let original = *self.line(line).map_err(SketchEntityEditError::Sketch)?;
        let [cut_a, cut_b, second] = self.reserve_two_points_and_curve(gap, reserve)?;
        self.finish_split_line(source, original, [cut_a, cut_b], second)
            .map_err(SketchEntityEditError::Sketch)?;
        Ok(SketchTrimReport {
            created_curves: vec![second],
            retired_curves: Vec::new(),
        })
    }

    fn finish_split_line(
        &mut self,
        source: &Self,
        original: super::SketchLine2D,
        [cut_a, cut_b]: [SketchEntityId; 2],
        second: SketchEntityId,
    ) -> Result<(), SketchError> {
        self.add_line(second, [cut_b, original.endpoints[1]])?;
        self.copy_entity_roles(source, original.id, second)?;
        self.rewire_line_endpoint(original.id, SketchLineEnd::Last, cut_a)
    }

    fn apply_circle_to_arc(
        &mut self,
        source: &Self,
        circle_id: SketchEntityId,
        endpoints: [[f64; 2]; 2],
        ccw: bool,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        let circle = *self
            .circle(circle_id)
            .map_err(SketchEntityEditError::Sketch)?;
        let [start, end, arc_id] = self.reserve_two_points_and_curve(endpoints, reserve)?;
        self.finish_circle_to_arc(source, circle, arc_id, [start, end], ccw)?;
        let created_curves = vec![arc_id];
        Ok(SketchTrimReport {
            created_curves,
            retired_curves: vec![circle_id],
        })
    }

    fn finish_circle_to_arc(
        &mut self,
        source: &Self,
        circle: super::SketchCircle2D,
        arc_id: SketchEntityId,
        ends: [SketchEntityId; 2],
        ccw: bool,
    ) -> Result<(), SketchEntityEditError> {
        self.add_arc(arc_id, circle.center, ends, ccw)
            .map_err(SketchEntityEditError::Sketch)?;
        self.copy_entity_roles(source, circle.id, arc_id)
            .map_err(SketchEntityEditError::Sketch)?;
        self.retire_entity_and_relations(circle.id)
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
        let [cut_a, cut_b, second] = self.reserve_two_points_and_curve(gap, reserve)?;
        self.finish_split_arc(source, original, [cut_a, cut_b], second)
            .map_err(SketchEntityEditError::Sketch)?;
        Ok(SketchTrimReport {
            created_curves: vec![second],
            retired_curves: Vec::new(),
        })
    }

    fn finish_split_arc(
        &mut self,
        source: &Self,
        original: super::SketchArc2D,
        [cut_a, cut_b]: [SketchEntityId; 2],
        second: SketchEntityId,
    ) -> Result<(), SketchError> {
        let ccw = original.counter_clockwise;
        self.add_arc(second, original.center, [cut_b, original.end], ccw)?;
        self.copy_entity_roles(source, original.id, second)?;
        self.rewire_arc_endpoint(original.id, false, cut_a)
    }

    pub(super) fn rewire_arc_endpoint(
        &mut self,
        arc_id: SketchEntityId,
        replace_start: bool,
        point: SketchEntityId,
    ) -> Result<(), SketchError> {
        self.point(point)?;
        let Some(target) = self.arcs.iter_mut().find(|c| c.id == arc_id) else {
            return Err(SketchError::Definition(format!(
                "trim arc {arc_id:?}: expected an owned arc"
            )));
        };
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
