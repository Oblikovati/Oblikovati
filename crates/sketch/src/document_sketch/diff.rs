// SPDX-License-Identifier: GPL-2.0-only
//! Per-sketch change detection for incremental part feature replay (#4210).
use super::{DocumentSketches, PlacedSketch, block_instances, frame_edit, orientation};
use std::collections::{BTreeMap, BTreeSet};

impl DocumentSketches {
    /// Identify sketch IDs whose evaluated recipe or verification changed between two snapshots.
    /// Returns `None` when shared block definitions changed (requiring conservative replay).
    /// Example: `old.sketches.changed_evaluated_sketches(&new.sketches)`.
    pub fn changed_evaluated_sketches(&self, other: &Self) -> Option<BTreeSet<u64>> {
        if !self.same_block_recipes(other) {
            return None;
        }
        let mut changed = BTreeSet::new();
        let old_planar: BTreeMap<u64, &PlacedSketch> =
            self.sketches.iter().map(|s| (s.id.0, s)).collect();
        let new_planar: BTreeMap<u64, &PlacedSketch> =
            other.sketches.iter().map(|s| (s.id.0, s)).collect();
        for (&id, old) in &old_planar {
            match new_planar.get(&id) {
                Some(new) if same_placed_evaluated_state(old, new) => {}
                _ => {
                    changed.insert(id);
                }
            }
        }
        for &id in new_planar.keys() {
            if !old_planar.contains_key(&id) {
                changed.insert(id);
            }
        }
        let old_spatial: BTreeMap<u64, _> = self
            .spatial_sketches
            .iter()
            .map(|s| (s.id().0, s))
            .collect();
        let new_spatial: BTreeMap<u64, _> = other
            .spatial_sketches
            .iter()
            .map(|s| (s.id().0, s))
            .collect();
        for (&id, old) in &old_spatial {
            match new_spatial.get(&id) {
                Some(new) if old.same_recipe(new) => {}
                _ => {
                    changed.insert(id);
                }
            }
        }
        for &id in new_spatial.keys() {
            if !old_spatial.contains_key(&id) {
                changed.insert(id);
            }
        }
        Some(changed)
    }
}

fn same_placed_evaluated_state(first: &PlacedSketch, second: &PlacedSketch) -> bool {
    first.id == second.id
        && first.name == second.name
        && first.visible == second.visible
        && first.constraints_shown == second.constraints_shown
        && first.degrees_of_freedom_shown == second.degrees_of_freedom_shown
        && first.hidden_constraint_glyphs == second.hidden_constraint_glyphs
        && first.line_style == second.line_style
        && first.placement.same_recipe(&second.placement)
        && orientation::same_orientation(first.orientation, second.orientation)
        && frame_edit::same(first.frame_edit.as_ref(), second.frame_edit.as_ref())
        && first.point_projections == second.point_projections
        && first.geometry_projections == second.geometry_projections
        && block_instances::same_instances(&first.block_instances, &second.block_instances)
        && first.images == second.images
        && first.drafting == second.drafting
        && first.geometry.same_recipe(&second.geometry)
        && first.evaluation == second.evaluation
}
