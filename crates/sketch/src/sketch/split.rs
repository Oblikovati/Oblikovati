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
        candidate.finalize_edit_candidate(self)?;
        Ok(report)
    }

    pub(super) fn finalize_edit_candidate(
        &mut self,
        target: &mut Self,
    ) -> Result<(), SketchEntityEditError> {
        self.prune_orphan_defining_points()
            .map_err(SketchEntityEditError::Sketch)?;
        let validated = Self::from_recipe(&self.recipe()).map_err(SketchEntityEditError::Sketch)?;
        *target = validated;
        Ok(())
    }

    fn reserve_cut_junctions(
        &mut self,
        cuts: &[[f64; 2]],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<(Vec<SketchEntityId>, Vec<SketchEntityId>), SketchEntityEditError> {
        for &cut in cuts {
            require_position(cut).map_err(SketchEntityEditError::Sketch)?;
        }
        let ids = self.reserve_edit_identities(cuts.len() * 2, reserve)?;
        let (junctions, created) = ids.split_at(cuts.len());
        for (&junction, &cut) in junctions.iter().zip(cuts.iter()) {
            self.add_defining_point(junction, cut)
                .map_err(SketchEntityEditError::Sketch)?;
        }
        Ok((junctions.to_vec(), created.to_vec()))
    }

    fn apply_split_line_cuts(
        &mut self,
        source: &Self,
        line: SketchEntityId,
        cuts: &[[f64; 2]],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchSplitReport, SketchEntityEditError> {
        require_nonempty_cuts("line", line, cuts)?;
        let original = *self.line(line).map_err(SketchEntityEditError::Sketch)?;
        let (junctions, new_lines) = self.reserve_cut_junctions(cuts, reserve)?;
        self.rewire_line_endpoint(original.id, SketchLineEnd::Last, junctions[0])
            .map_err(SketchEntityEditError::Sketch)?;
        self.append_split_lines(source, original, &junctions, &new_lines)?;
        Ok(split_report(new_lines, Vec::new(), junctions))
    }

    fn append_split_lines(
        &mut self,
        source: &Self,
        original: super::SketchLine2D,
        junctions: &[SketchEntityId],
        new_lines: &[SketchEntityId],
    ) -> Result<(), SketchEntityEditError> {
        for index in 0..junctions.len() {
            let end_pt = junctions
                .get(index + 1)
                .copied()
                .unwrap_or(original.endpoints[1]);
            self.add_line(new_lines[index], [junctions[index], end_pt])
                .map_err(SketchEntityEditError::Sketch)?;
            self.copy_entity_roles(source, original.id, new_lines[index])
                .map_err(SketchEntityEditError::Sketch)?;
        }
        Ok(())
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
        let (junctions, arcs) = self.reserve_cut_junctions(&cuts, reserve)?;
        let ([cut0, cut1], [arc0, arc1]) = ([junctions[0], junctions[1]], [arcs[0], arcs[1]]);
        self.add_split_circle_arcs(source, circle_id, circle.center, [cut0, cut1], [arc0, arc1])?;
        self.retire_entity_and_relations(circle_id)?;
        Ok(SketchSplitReport {
            created_curves: arcs,
            retired_curves: vec![circle_id],
            junction_points: junctions,
        })
    }

    fn add_split_circle_arcs(
        &mut self,
        source: &Self,
        circle_id: SketchEntityId,
        center: SketchEntityId,
        [cut0, cut1]: [SketchEntityId; 2],
        [arc0, arc1]: [SketchEntityId; 2],
    ) -> Result<(), SketchEntityEditError> {
        let err = SketchEntityEditError::Sketch;
        self.add_arc(arc0, center, [cut0, cut1], true)
            .map_err(err)?;
        self.add_arc(arc1, center, [cut1, cut0], true)
            .map_err(err)?;
        self.copy_entity_roles(source, circle_id, arc0)
            .map_err(err)?;
        self.copy_entity_roles(source, circle_id, arc1).map_err(err)
    }

    pub(super) fn retire_entity_and_relations(
        &mut self,
        entity: SketchEntityId,
    ) -> Result<(), SketchEntityEditError> {
        let retired = BTreeSet::from([entity]);
        self.retain_surviving_geometry(&retired);
        self.remove_owned_relations(&retired)
            .map_err(SketchEntityEditError::Sketch)?;
        self.remove_dangling_relations()
            .map_err(SketchEntityEditError::Sketch)?;
        Ok(())
    }

    fn apply_split_arc_cuts(
        &mut self,
        source: &Self,
        arc_id: SketchEntityId,
        cuts: &[[f64; 2]],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchSplitReport, SketchEntityEditError> {
        require_nonempty_cuts("arc", arc_id, cuts)?;
        let original = *self.arc(arc_id).map_err(SketchEntityEditError::Sketch)?;
        let (junctions, new_arcs) = self.reserve_cut_junctions(cuts, reserve)?;
        self.rewire_arc_endpoint(original.id, false, junctions[0])
            .map_err(SketchEntityEditError::Sketch)?;
        self.append_split_arcs(source, original, &junctions, &new_arcs)?;
        Ok(split_report(new_arcs, Vec::new(), junctions))
    }

    fn append_split_arcs(
        &mut self,
        source: &Self,
        original: super::SketchArc2D,
        junctions: &[SketchEntityId],
        new_arcs: &[SketchEntityId],
    ) -> Result<(), SketchEntityEditError> {
        let err = SketchEntityEditError::Sketch;
        for (i, &created) in new_arcs.iter().enumerate() {
            let end_pt = junctions.get(i + 1).copied().unwrap_or(original.end);
            let ccw = original.counter_clockwise;
            self.add_arc(created, original.center, [junctions[i], end_pt], ccw)
                .map_err(err)?;
            self.copy_entity_roles(source, original.id, created)
                .map_err(err)?;
        }
        Ok(())
    }
}

fn require_nonempty_cuts(
    kind: &str,
    entity: SketchEntityId,
    cuts: &[[f64; 2]],
) -> Result<(), SketchEntityEditError> {
    if cuts.is_empty() {
        return Err(SketchEntityEditError::Sketch(SketchError::Definition(
            format!("split {kind} {entity:?}: expected at least one cut point"),
        )));
    }
    Ok(())
}

fn split_report(
    created_curves: Vec<SketchEntityId>,
    retired_curves: Vec<SketchEntityId>,
    junction_points: Vec<SketchEntityId>,
) -> SketchSplitReport {
    SketchSplitReport {
        created_curves,
        retired_curves,
        junction_points,
    }
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
