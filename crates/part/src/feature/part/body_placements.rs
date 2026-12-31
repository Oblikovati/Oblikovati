// SPDX-License-Identifier: GPL-2.0-only
//! The placement of each live body, which follows the body from feature to feature (#4405).
use super::body_lineage::{BodyLineageIndex, BodySlot};
use crate::feature::{body_placement::BodyPlacement, move_body::ResolvedBodyMotion};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// A body that did not move has no entry.
#[derive(Clone, Default)]
pub(super) struct BodyPlacements(Arc<BTreeMap<BodySlot, BodyPlacement>>);

impl BodyPlacements {
    pub(super) fn of(&self, slot: BodySlot) -> BodyPlacement {
        self.0.get(&slot).copied().unwrap_or_default()
    }

    pub(super) fn add(&mut self, slot: BodySlot, motions: &[ResolvedBodyMotion]) {
        let placed = motions.iter().fold(self.of(slot), BodyPlacement::moved);
        Arc::make_mut(&mut self.0).insert(slot, placed);
    }

    pub(super) fn forget(&mut self, slot: BodySlot) {
        if self.0.contains_key(&slot) {
            Arc::make_mut(&mut self.0).remove(&slot);
        }
    }

    /// Give the placement of each source to its targets. A target of several sources keeps the
    /// one of the first source.
    pub(super) fn follow(&mut self, moves: &[(BodySlot, BTreeSet<BodySlot>)]) {
        if self.0.is_empty() {
            return;
        }
        let mut taken = BTreeSet::new();
        for (source, targets) in moves {
            let placed = self.0.get(source).copied();
            if !targets.contains(source) {
                self.forget(*source);
            }
            for target in targets.iter().filter(|target| taken.insert(**target)) {
                self.set(*target, placed);
            }
        }
    }

    /// The same for one target of each source.
    pub(super) fn follow_each(&mut self, moves: &[(BodySlot, BodySlot)]) {
        let moves = moves.iter();
        let moves = moves.map(|(source, target)| (*source, BTreeSet::from([*target])));
        self.follow(&moves.collect::<Vec<_>>());
    }

    fn set(&mut self, slot: BodySlot, placed: Option<BodyPlacement>) {
        match placed {
            Some(placed) => {
                Arc::make_mut(&mut self.0).insert(slot, placed);
            }
            None => self.forget(slot),
        }
    }

    /// Do what one feature changed between `before` and `after`.
    pub(super) fn carry_forward_delta(&mut self, before: &Self, after: &Self) {
        for slot in before.0.keys().filter(|slot| !after.0.contains_key(slot)) {
            self.forget(*slot);
        }
        for (slot, placed) in after.0.iter() {
            if before.0.get(slot) != Some(placed) {
                self.set(*slot, Some(*placed));
            }
        }
    }
}

impl BodyLineageIndex {
    pub(super) fn placement(&self, slot: BodySlot) -> BodyPlacement {
        self.placements.of(slot)
    }

    pub(super) fn add_motions(&mut self, slot: BodySlot, motions: &[ResolvedBodyMotion]) {
        self.placements.add(slot, motions);
    }

    /// The present position of the body becomes its zero position.
    pub(super) fn zero_placement(&mut self, slot: BodySlot) {
        self.placements.forget(slot);
    }
}

#[cfg(test)]
#[path = "body_placements_tests.rs"]
mod tests;
