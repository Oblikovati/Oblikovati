// SPDX-License-Identifier: GPL-2.0-only
//! The curves that continue one curve from end to end, for a boundary that one click selects (#4432).

use super::{checks::Joints, curves::profile_curves};
use crate::sketch::{Sketch2D, SketchEntityId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

impl Sketch2D {
    /// The curve `seed`, then the curves that continue it from end to end, the nearest ones first.
    /// The chain stops at a free end, and at a place where more than two curves meet, because there
    /// the next curve is a decision of the user. A construction curve has no chain.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId as Id};
    /// let mut sketch = Sketch2D::default();
    /// for (id, x) in [(1, 0.0), (2, 1.0), (3, 2.0)] {
    ///     sketch.add_point(Id(id), [x, 0.0]).unwrap();
    /// }
    /// sketch.add_line(Id(4), [Id(1), Id(2)]).unwrap();
    /// sketch.add_line(Id(5), [Id(2), Id(3)]).unwrap();
    /// assert_eq!(sketch.connected_curves(Id(5)), [Id(5), Id(4)]);
    /// ```
    pub fn connected_curves(&self, seed: SketchEntityId) -> Vec<SketchEntityId> {
        let (curves, _) = profile_curves(self);
        let Some(first) = curves.iter().position(|curve| curve.id == seed) else {
            return vec![seed];
        };
        let neighbours = neighbours(&Joints::of(self, &curves));
        let chain = reached_from(first, &neighbours).into_iter();
        chain.map(|curve| curves[curve].id).collect()
    }
}

/// For each curve, the curves that are its only continuation at one of its ends.
fn neighbours(joints: &Joints) -> BTreeMap<usize, Vec<usize>> {
    let mut neighbours: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for meeting in joints.meetings().into_values() {
        if let [one, other] = meeting[..] {
            neighbours.entry(one).or_default().push(other);
            neighbours.entry(other).or_default().push(one);
        }
    }
    neighbours
}

fn reached_from(first: usize, neighbours: &BTreeMap<usize, Vec<usize>>) -> Vec<usize> {
    let (mut seen, mut waiting) = (BTreeSet::from([first]), VecDeque::from([first]));
    let mut chain = Vec::new();
    while let Some(curve) = waiting.pop_front() {
        chain.push(curve);
        let next = neighbours.get(&curve).into_iter().flatten();
        waiting.extend(next.copied().filter(|next| seen.insert(*next)));
    }
    chain
}

#[cfg(test)]
#[path = "continuation_tests.rs"]
mod tests;
