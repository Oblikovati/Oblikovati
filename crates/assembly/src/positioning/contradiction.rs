// SPDX-License-Identifier: GPL-2.0-only
//! The sets of relations that the solver could not satisfy, kept between the solves (#4428).
//!
//! A set that contains such a set contradicts itself too. The search from each start placement is
//! the most expensive work of the solver, thus it is done one time for one set. A known set still
//! gets one try from the present placement: a user can move a component to where the set holds.

use super::{model::Model, problem::Problem, relation::RelationId, seed::SEEDS, state::Placements};
use std::collections::BTreeSet;

/// Each relation as the solver sees it, with the placement of its fixed components.
type Question = BTreeSet<String>;

/// What the last solve of a document found. It is not a part of the document file.
#[derive(Clone, Debug, Default)]
pub(crate) struct Contradictions(Vec<Question>);

impl Contradictions {
    pub(crate) fn is_known(&self, question: &Question) -> bool {
        self.0.iter().any(|known| known.is_subset(question))
    }

    pub(crate) fn remember(&mut self, question: Question) {
        if !self.0.contains(&question) {
            self.0.push(question);
        }
    }

    /// The number of start placements that are worth a try.
    pub(crate) fn seeds(&self, question: &Question) -> usize {
        if self.is_known(question) { 1 } else { SEEDS }
    }
}

impl Problem<'_> {
    pub(crate) fn question(&self, placements: &Placements) -> Question {
        let of = |index: &usize| {
            let relation = &self.model.relations[*index];
            let fixed = relation.bodies().filter(|body| !self.free.contains(body));
            let fixed: Vec<_> = fixed.map(|body| (body, placements.pose(body))).collect();
            format!(
                "{relation:?} {fixed:?} {}",
                limits_of(self.model, relation.id)
            )
        };
        self.relations.iter().map(of).collect()
    }
}

/// The definition of a joint without its measured position, which changes with each motion.
fn limits_of(model: &Model, id: RelationId) -> String {
    let RelationId::Joint(id) = id else {
        return String::new();
    };
    let row = model.joints.get(&id).map(|joint| {
        let mut row = joint.row.clone();
        (row.linear_position, row.angular_position) = (0.0, 0.0);
        row.health.clear();
        row
    });
    format!("{row:?}")
}

#[cfg(test)]
#[path = "contradiction_tests.rs"]
mod tests;
