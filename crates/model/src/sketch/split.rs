// SPDX-License-Identifier: GPL-2.0-only
//! Atomic 2D sketch curve split mutations validated through the sketch recipe.
use super::{
    Sketch2D, SketchEntityEditError, SketchEntityId, SketchError, SketchLineEnd, require_position,
};
use crate::identity::RecipeIdError;
use std::collections::BTreeSet;

/// A planned curve split operation expressed in sketch coordinates.
#[derive(Clone, Debug, PartialEq)]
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
mod tests {
    use super::*;

    fn next_id(counter: &mut u64) -> impl FnMut() -> Result<SketchEntityId, RecipeIdError> + '_ {
        move || {
            *counter += 1;
            Ok(SketchEntityId(*counter))
        }
    }

    #[test]
    fn split_line_with_two_cuts_creates_three_collinear_segments() {
        let mut sketch = Sketch2D::default();
        let start = SketchEntityId(1);
        let end = SketchEntityId(2);
        let line = SketchEntityId(3);
        sketch.add_defining_point(start, [-2.0, 0.0]).unwrap();
        sketch.add_defining_point(end, [2.0, 0.0]).unwrap();
        sketch.add_line(line, [start, end]).unwrap();
        let mut ids = 10;
        let report = sketch
            .apply_split_edit(
                &SketchSplitEdit::SplitLine {
                    line,
                    cuts: vec![[-1.0, 0.0], [1.0, 0.0]],
                },
                &mut next_id(&mut ids),
            )
            .unwrap();
        assert_eq!(sketch.lines().len(), 3);
        assert_eq!(report.created_curves.len(), 2);
        assert_eq!(report.junction_points.len(), 2);
        assert_eq!(sketch.lines()[0].endpoints[1], report.junction_points[0]);
        assert_eq!(
            sketch.lines()[1].endpoints,
            [report.junction_points[0], report.junction_points[1]]
        );
        assert_eq!(
            sketch.lines()[2].endpoints,
            [report.junction_points[1], end]
        );
    }

    #[test]
    fn split_circle_replaces_circle_with_two_semicircles() {
        let mut sketch = Sketch2D::default();
        let center = SketchEntityId(1);
        let circle = SketchEntityId(2);
        sketch
            .add_defining_point(center, [1.4568, -0.4085])
            .unwrap();
        sketch.add_circle(circle, center, 0.25533).unwrap();
        let mut ids = 10;
        let report = sketch
            .apply_split_edit(
                &SketchSplitEdit::SplitCircle {
                    circle,
                    cuts: [[1.4568 + 0.25533, -0.4085], [1.4568 - 0.25533, -0.4085]],
                },
                &mut next_id(&mut ids),
            )
            .unwrap();
        assert!(sketch.circles().is_empty());
        assert_eq!(sketch.arcs().len(), 2);
        assert_eq!(report.retired_curves, [circle]);
        assert_eq!(report.created_curves.len(), 2);
        assert_eq!(sketch.arcs()[0].center, center);
        assert_eq!(sketch.arcs()[1].center, center);
    }

    #[test]
    fn split_arc_creates_sub_arcs_sharing_center() {
        let mut sketch = Sketch2D::default();
        let center = SketchEntityId(1);
        let start = SketchEntityId(2);
        let end = SketchEntityId(3);
        let arc = SketchEntityId(4);
        sketch.add_defining_point(center, [0.0, 0.0]).unwrap();
        sketch.add_defining_point(start, [1.0, 0.0]).unwrap();
        sketch.add_defining_point(end, [-1.0, 0.0]).unwrap();
        sketch.add_arc(arc, center, [start, end], true).unwrap();
        let mut ids = 10;
        let report = sketch
            .apply_split_edit(
                &SketchSplitEdit::SplitArc {
                    arc,
                    cuts: vec![[0.0, 1.0]],
                },
                &mut next_id(&mut ids),
            )
            .unwrap();
        assert_eq!(sketch.arcs().len(), 2);
        assert_eq!(report.created_curves.len(), 1);
        assert_eq!(sketch.arcs()[0].end, report.junction_points[0]);
        assert_eq!(sketch.arcs()[1].start, report.junction_points[0]);
        assert_eq!(sketch.arcs()[1].end, end);
    }
}
