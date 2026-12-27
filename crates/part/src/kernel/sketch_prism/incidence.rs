// SPDX-License-Identifier: GPL-2.0-only
//! Authored point coincidence, without coordinate-based welding or geometry changes.
use super::*;
use crate::sketch::{Sketch2D, SketchEntityId, SketchPoint2D};
use std::collections::BTreeMap;

pub(super) struct CoincidentPoints {
    roots: BTreeMap<SketchEntityId, SketchEntityId>,
    groups: BTreeMap<SketchEntityId, Vec<SketchPoint2D>>,
}
impl CoincidentPoints {
    pub(super) fn new(sketch: &Sketch2D) -> Self {
        let roots = build_coincidence_roots(sketch);
        let mut groups: BTreeMap<SketchEntityId, Vec<SketchPoint2D>> = BTreeMap::new();
        for point in sketch.points() {
            groups.entry(roots[&point.id]).or_default().push(*point);
        }
        for points in groups.values_mut() {
            points.sort_by_key(|p| p.id);
        }
        Self { roots, groups }
    }
    pub(super) fn vertex(&self, id: SketchEntityId) -> Result<SketchPoint2D, EvaluationFailure> {
        let root = self.roots[&id];
        let points = &self.groups[&root];
        let source = points
            .iter()
            .find(|point| point.id == root)
            .expect("root is an authored point");
        for point in points {
            if point.position.map(f64::to_bits) != source.position.map(f64::to_bits) {
                return Err(Phase::Input.refused(Kind::InvalidGeometry, Entity::SketchEntity(point.id.0), format!(
                    "coincident points {:?} at {:?} and {:?} at {:?}: expected identical solved coordinates to preserve both curves",
                    root, source.position, point.id, point.position
                )));
            }
        }
        Ok(*source)
    }
    pub(super) fn sources(&self, id: SketchEntityId) -> Vec<u64> {
        self.groups[&id].iter().map(|point| point.id.0).collect()
    }
}
fn root(
    parents: &BTreeMap<SketchEntityId, SketchEntityId>,
    mut id: SketchEntityId,
) -> SketchEntityId {
    while parents[&id] != id {
        id = parents[&id];
    }
    id
}

fn build_coincidence_roots(sketch: &Sketch2D) -> BTreeMap<SketchEntityId, SketchEntityId> {
    let mut parents: BTreeMap<_, _> = sketch.points().iter().map(|p| (p.id, p.id)).collect();
    for [a, b] in sketch.coincident_point_pairs() {
        let (first, second) = (root(&parents, a), root(&parents, b));
        parents.insert(first.max(second), first.min(second));
    }
    parents.keys().map(|&id| (id, root(&parents, id))).collect()
}

#[cfg(test)]
#[path = "incidence_tests.rs"]
mod tests;
