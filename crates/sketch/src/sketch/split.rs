// SPDX-License-Identifier: GPL-2.0-only
//! Atomic 2D sketch curve split mutations validated through the sketch recipe.
use super::{
    Sketch2D, SketchEntityEditError, SketchEntityId, SketchError, SketchLineEnd, require_position,
};
use crate::identity::RecipeIdError;
use std::collections::BTreeSet;

/// A planned curve split operation expressed in sketch coordinates.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum SketchSplitEdit {
    SplitLine {
        line: SketchEntityId,
        cuts: Vec<[f64; 2]>,
    },
    SplitCircle {
        circle: SketchEntityId,
        cuts: [[f64; 2]; 2],
    },
    SplitArc {
        arc: SketchEntityId,
        cuts: Vec<[f64; 2]>,
    },
}

/// Created, retired, and junction identities produced by a sketch split edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchSplitReport {
    pub created_curves: Vec<SketchEntityId>,
    pub retired_curves: Vec<SketchEntityId>,
    pub junction_points: Vec<SketchEntityId>,
}

impl Sketch2D {
    /// Apply a planned split edit atomically and prune orphaned defining points.
    /// Example: `sketch.apply_split_edit(&edit, &mut reserve)?;`.
    pub fn apply_split_edit(
        &mut self,
        edit: &SketchSplitEdit,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchSplitReport, SketchEntityEditError> {
        let mut candidate = self.clone();
        let report = match edit {
            SketchSplitEdit::SplitLine { line, cuts } => {
                candidate.apply_split_line_cuts(self, *line, cuts, reserve)?
            }
            SketchSplitEdit::SplitCircle { circle, cuts } => {
                candidate.apply_split_circle(self, *circle, *cuts, reserve)?
            }
            SketchSplitEdit::SplitArc { arc, cuts } => {
                candidate.apply_split_arc_cuts(self, *arc, cuts, reserve)?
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

    fn apply_split_line_cuts(
        &mut self,
        source: &Self,
        line: SketchEntityId,
        cuts: &[[f64; 2]],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchSplitReport, SketchEntityEditError> {
        if cuts.is_empty() {
            return Err(SketchEntityEditError::Sketch(SketchError::Definition(
                format!("split line {line:?}: expected at least one cut point"),
            )));
        }
        let original = *self.line(line).map_err(SketchEntityEditError::Sketch)?;
        for &cut in cuts {
            require_position(cut).map_err(SketchEntityEditError::Sketch)?;
        }
        let ids = self.reserve_edit_identities(cuts.len() * 2, reserve)?;
        let (junctions, new_lines) = ids.split_at(cuts.len());
        for (&junction, &cut) in junctions.iter().zip(cuts.iter()) {
            self.add_defining_point(junction, cut)
                .map_err(SketchEntityEditError::Sketch)?;
        }
        self.rewire_line_endpoint(original.id, SketchLineEnd::Last, junctions[0])
            .map_err(SketchEntityEditError::Sketch)?;
        for index in 0..cuts.len() {
            let start_pt = junctions[index];
            let end_pt = junctions
                .get(index + 1)
                .copied()
                .unwrap_or(original.endpoints[1]);
            let created = new_lines[index];
            self.add_line(created, [start_pt, end_pt])
                .map_err(SketchEntityEditError::Sketch)?;
            self.copy_entity_roles(source, original.id, created)
                .map_err(SketchEntityEditError::Sketch)?;
        }
        Ok(SketchSplitReport {
            created_curves: new_lines.to_vec(),
            retired_curves: Vec::new(),
            junction_points: junctions.to_vec(),
        })
    }

    fn apply_split_circle(
        &mut self,
        source: &Self,
        circle_id: SketchEntityId,
        cuts: [[f64; 2]; 2],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchSplitReport, SketchEntityEditError> {
        let circle = *self
            .circle(circle_id)
            .map_err(SketchEntityEditError::Sketch)?;
        require_position(cuts[0]).map_err(SketchEntityEditError::Sketch)?;
        require_position(cuts[1]).map_err(SketchEntityEditError::Sketch)?;
        let ids = self.reserve_edit_identities(4, reserve)?;
        let [cut0, cut1, arc0, arc1] = [ids[0], ids[1], ids[2], ids[3]];
        self.add_defining_point(cut0, cuts[0])
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_defining_point(cut1, cuts[1])
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_arc(arc0, circle.center, [cut0, cut1], true)
            .map_err(SketchEntityEditError::Sketch)?;
        self.add_arc(arc1, circle.center, [cut1, cut0], true)
            .map_err(SketchEntityEditError::Sketch)?;
        self.copy_entity_roles(source, circle_id, arc0)
            .map_err(SketchEntityEditError::Sketch)?;
        self.copy_entity_roles(source, circle_id, arc1)
            .map_err(SketchEntityEditError::Sketch)?;
        let retired = BTreeSet::from([circle_id]);
        self.retain_surviving_geometry(&retired);
        self.remove_owned_relations(&retired)
            .map_err(SketchEntityEditError::Sketch)?;
        self.remove_dangling_relations()
            .map_err(SketchEntityEditError::Sketch)?;
        Ok(SketchSplitReport {
            created_curves: vec![arc0, arc1],
            retired_curves: vec![circle_id],
            junction_points: vec![cut0, cut1],
        })
    }

    fn apply_split_arc_cuts(
        &mut self,
        source: &Self,
        arc_id: SketchEntityId,
        cuts: &[[f64; 2]],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchSplitReport, SketchEntityEditError> {
        if cuts.is_empty() {
            return Err(SketchEntityEditError::Sketch(SketchError::Definition(
                format!("split arc {arc_id:?}: expected at least one cut point"),
            )));
        }
        let original = *self.arc(arc_id).map_err(SketchEntityEditError::Sketch)?;
        for &cut in cuts {
            require_position(cut).map_err(SketchEntityEditError::Sketch)?;
        }
        let ids = self.reserve_edit_identities(cuts.len() * 2, reserve)?;
        let (junctions, new_arcs) = ids.split_at(cuts.len());
        for (&junction, &cut) in junctions.iter().zip(cuts.iter()) {
            self.add_defining_point(junction, cut)
                .map_err(SketchEntityEditError::Sketch)?;
        }
        self.rewire_arc_endpoint(original.id, false, junctions[0])
            .map_err(SketchEntityEditError::Sketch)?;
        for index in 0..cuts.len() {
            let start_pt = junctions[index];
            let end_pt = junctions.get(index + 1).copied().unwrap_or(original.end);
            let created = new_arcs[index];
            self.add_arc(
                created,
                original.center,
                [start_pt, end_pt],
                original.counter_clockwise,
            )
            .map_err(SketchEntityEditError::Sketch)?;
            self.copy_entity_roles(source, original.id, created)
                .map_err(SketchEntityEditError::Sketch)?;
        }
        Ok(SketchSplitReport {
            created_curves: new_arcs.to_vec(),
            retired_curves: Vec::new(),
            junction_points: junctions.to_vec(),
        })
    }
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
