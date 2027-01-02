// SPDX-License-Identifier: GPL-2.0-only
//! Post-solve snapping of authored coincident sketch points within solver tolerance.
use super::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId};
use std::collections::{BTreeMap, BTreeSet};

/// Relative coordinate gap at or below which coincident points are treated as solver noise.
const COINCIDENT_SNAP_RELATIVE_TOLERANCE: f64 = 1e-9;

impl Sketch2D {
    /// The coincidences that say nothing new: a point with itself, or two points that the
    /// coincidences before it join already. They are true, thus they need no equation (#4436).
    pub(super) fn met_coincidences(&self) -> BTreeSet<SketchConstraintId> {
        let mut parents = BTreeMap::new();
        let mut met = BTreeSet::new();
        for constraint in &self.constraints {
            let PlanarConstraint::Coincident { points: [a, b] } = constraint.relation else {
                continue;
            };
            let (first, second) = (find_root(&parents, a), find_root(&parents, b));
            if first == second {
                met.insert(constraint.id);
            }
            parents.insert(first.max(second), first.min(second));
        }
        met
    }

    /// Snap authored coincident points that differ only by solver noise to their
    /// lowest-identity group root so downstream profile certification sees bit-identical
    /// coordinates without welding unrelated points or masking genuine gaps.
    pub(super) fn snap_coincident_points(&mut self) {
        if self.points.len() < 2 || self.constraints.is_empty() {
            return;
        }
        let Some(parents) = self.coincident_parent_map() else {
            return;
        };
        let roots = collect_root_positions(&self.points, &parents);
        for point in &mut self.points {
            let root = find_root(&parents, point.id);
            if root != point.id
                && let Some(&root_pos) = roots.get(&root)
                && within_snap_tolerance(point.position, root_pos)
            {
                point.position = root_pos;
            }
        }
    }

    /// The inner side of a slot with a width of twice the radius has the radius zero. The solver
    /// leaves noise there, and each reader needs an exact answer (#4430).
    pub(super) fn snap_collapsed_slot_sides(&mut self) {
        for side in self.slot_inner_sides() {
            let ids = [side.arc.center, side.arc.start, side.arc.end];
            let places = ids.map(|id| self.point(id).map(|point| point.position));
            let [Ok(center), Ok(start), Ok(end)] = places else {
                continue;
            };
            if [start, end].iter().all(|at| is_same_place(*at, center)) {
                self.move_points(&ids[1..], center);
            }
        }
    }

    fn move_points(&mut self, ids: &[SketchEntityId], place: [f64; 2]) {
        for point in self.points.iter_mut().filter(|it| ids.contains(&it.id)) {
            point.position = place;
        }
    }

    fn coincident_parent_map(&self) -> Option<BTreeMap<SketchEntityId, SketchEntityId>> {
        let mut parents: BTreeMap<_, _> = self.points.iter().map(|p| (p.id, p.id)).collect();
        let mut joined = false;
        for c in &self.constraints {
            if let PlanarConstraint::Coincident { points: [a, b] } = c.relation
                && parents.contains_key(&a)
                && parents.contains_key(&b)
            {
                let (first, second) = (find_root(&parents, a), find_root(&parents, b));
                if first != second {
                    parents.insert(first.max(second), first.min(second));
                    joined = true;
                }
            }
        }
        joined.then_some(parents)
    }
}

fn collect_root_positions(
    points: &[super::SketchPoint2D],
    parents: &BTreeMap<SketchEntityId, SketchEntityId>,
) -> BTreeMap<SketchEntityId, [f64; 2]> {
    points
        .iter()
        .filter(|p| find_root(parents, p.id) == p.id)
        .map(|p| (p.id, p.position))
        .collect()
}

/// The kernel makes no edge between places that are nearer than its confusion. The convergence of the
/// solver is finer than that, but it is coarser than the gap of a linear coincidence.
pub(super) fn is_same_place(first: [f64; 2], second: [f64; 2]) -> bool {
    let gap = (first[0] - second[0]).hypot(first[1] - second[1]);
    gap <= crate::tolerances::CONFUSION_TOL
}

fn within_snap_tolerance(pos: [f64; 2], root_pos: [f64; 2]) -> bool {
    let gap = (pos[0] - root_pos[0]).hypot(pos[1] - root_pos[1]);
    let scale = root_pos[0]
        .abs()
        .max(root_pos[1].abs())
        .max(pos[0].abs())
        .max(pos[1].abs())
        .max(1.0);
    gap.is_finite() && gap <= COINCIDENT_SNAP_RELATIVE_TOLERANCE * scale
}

fn find_root(
    parents: &BTreeMap<SketchEntityId, SketchEntityId>,
    mut id: SketchEntityId,
) -> SketchEntityId {
    while let Some(&parent) = parents.get(&id) {
        if parent == id {
            break;
        }
        id = parent;
    }
    id
}

#[cfg(test)]
#[path = "coincident_snap_tests.rs"]
mod tests;
