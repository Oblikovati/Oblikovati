// SPDX-License-Identifier: GPL-2.0-only
//! Tangent Circle placement state: remembers picked support lines until three distinct lines commit.
use super::SketchPlacementState;
use oblikovati_model::sketch::SketchEntityId;

impl SketchPlacementState {
    pub(crate) fn tangent_circle_contains(&self, line: SketchEntityId) -> bool {
        self.tangent_circle_picks
            .iter()
            .any(|(picked, _)| *picked == line)
    }

    pub(crate) fn push_tangent_circle_pick(
        &mut self,
        line: SketchEntityId,
        position: [f64; 2],
    ) -> Option<([SketchEntityId; 3], [[f64; 2]; 3])> {
        if self.tangent_circle_contains(line) {
            return None;
        }
        self.tangent_circle_picks.push((line, position));
        if self.tangent_circle_picks.len() < 3 {
            return None;
        }
        let picks = &self.tangent_circle_picks;
        Some((
            [picks[0].0, picks[1].0, picks[2].0],
            [picks[0].1, picks[1].1, picks[2].1],
        ))
    }
}
