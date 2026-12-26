// SPDX-License-Identifier: GPL-2.0-only
//! The active relationships of a document with their geometry, and the groups that are solved
//! together.

use super::{
    constraint::constraint_relation,
    joint::{JointModel, JointVariable},
    relation::{Relation, RelationId},
    state::Placements,
};
use crate::{document::AssemblyDocument, eval::ComponentSnapshotRegistry};
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

/// A joint coordinate that the solver holds at a value.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pin {
    pub(crate) joint: u64,
    pub(crate) variable: JointVariable,
    pub(crate) value: f64,
}

impl Pin {
    pub(crate) const fn id(&self) -> RelationId {
        RelationId::Joint(self.joint)
    }

    pub(crate) fn is_same_motion(&self, other: &Self) -> bool {
        self.joint == other.joint && self.variable == other.variable
    }
}

/// The relationships in the order of their creation.
pub(crate) struct Model {
    pub(crate) relations: Vec<Relation>,
    pub(crate) joints: BTreeMap<u64, JointModel>,
    /// The rows without geometry, for example after a face of the component went away.
    pub(crate) sick: Vec<(RelationId, DomainError)>,
}

/// Components that relations connect. `relations` are indexes in [`Model::relations`].
#[derive(Clone, Debug, Default)]
pub(crate) struct Cluster {
    pub(crate) bodies: Vec<u64>,
    pub(crate) relations: Vec<usize>,
    /// True when a relation connects the group to the assembly or to a grounded component.
    pub(crate) is_fixed: bool,
}

impl Model {
    pub(crate) fn read(doc: &AssemblyDocument, components: &ComponentSnapshotRegistry) -> Self {
        let mut model = Self {
            relations: Vec::new(),
            joints: BTreeMap::new(),
            sick: Vec::new(),
        };
        let mut found = model.read_constraints(doc, components);
        found.extend(model.read_joints(doc, components));
        found.sort_by_key(|(sequence, relation)| (*sequence, relation.id));
        model.relations = found.into_iter().map(|(_, relation)| relation).collect();
        model
    }

    /// Let a locked joint move again. A lock stops the motion that comes from other components, but
    /// the user can still ask for a different position of the joint itself.
    pub(crate) fn release(&mut self, joint: u64) {
        let Some(own) = self.joints.get_mut(&joint) else {
            return;
        };
        own.release();
        let id = RelationId::Joint(joint);
        let mut relations = self.relations.iter_mut();
        if let Some(relation) = relations.find(|relation| relation.id == id) {
            *relation = own.relation();
        }
    }

    fn read_constraints(
        &mut self,
        doc: &AssemblyDocument,
        components: &ComponentSnapshotRegistry,
    ) -> Vec<(u64, Relation)> {
        let state = doc.wire_state();
        let mut found = Vec::new();
        for row in state.constraints.iter().filter(|row| !row.suppressed) {
            if !is_active(doc, [row.a.occurrence, row.b.occurrence]) {
                continue;
            }
            let extras = state.constraint_extras.get(&row.id).cloned();
            let extras = extras.unwrap_or_default();
            match constraint_relation(doc, components, row, &extras) {
                Ok(relation) => found.push((extras.sequence, relation)),
                Err(cause) => self.sick.push((RelationId::Constraint(row.id), cause)),
            }
        }
        found
    }

    fn read_joints(
        &mut self,
        doc: &AssemblyDocument,
        components: &ComponentSnapshotRegistry,
    ) -> Vec<(u64, Relation)> {
        let state = doc.wire_state();
        let mut found = Vec::new();
        for row in state.joints.iter().filter(|row| !row.suppressed) {
            if !is_active(doc, [row.a.occurrence, row.b.occurrence]) {
                continue;
            }
            let extras = state.joint_extras.get(&row.id).cloned().unwrap_or_default();
            match JointModel::resolve(doc, components, row, &extras) {
                Ok(joint) => {
                    found.push((extras.sequence, joint.relation()));
                    let _ = self.joints.insert(row.id, joint);
                }
                Err(cause) => self.sick.push((RelationId::Joint(row.id), cause)),
            }
        }
        found
    }

    /// Group the components that can move by the relations between them, in document order.
    pub(crate) fn clusters(&self, placements: &Placements) -> Vec<Cluster> {
        let mut clusters: Vec<Cluster> = Vec::new();
        for (index, relation) in self.relations.iter().enumerate() {
            let bodies: BTreeSet<u64> = relation.bodies().collect();
            let moving = bodies
                .iter()
                .copied()
                .filter(|at| placements.is_movable(*at));
            let moving: Vec<u64> = moving.collect();
            let fixed = [
                Some(&relation.a),
                Some(&relation.b),
                relation.third.as_ref(),
            ];
            let mut fixed = fixed.into_iter().flatten();
            let mut joined = Cluster {
                is_fixed: fixed.any(|side| !placements.is_movable(side.body)),
                bodies: moving,
                relations: vec![index],
            };
            let touches = |at: &Cluster| at.bodies.iter().any(|b| joined.bodies.contains(b));
            let (old, apart): (Vec<_>, Vec<_>) = clusters.into_iter().partition(touches);
            clusters = apart;
            old.into_iter().for_each(|at| joined.absorb(at));
            clusters.push(joined);
        }
        clusters
    }

    /// The relations at `indexes`, each with the equations of its pins.
    pub(crate) fn pinned(&self, indexes: &[usize], pins: &[Pin]) -> Vec<Relation> {
        let chosen = indexes.iter().map(|index| self.relations[*index].clone());
        chosen
            .map(|mut relation| {
                let RelationId::Joint(id) = relation.id else {
                    return relation;
                };
                let own = pins.iter().filter(|pin| pin.joint == id);
                let rows = own.filter_map(|pin| {
                    let joint = self.joints.get(&id)?;
                    Some(joint.pin(pin.variable, pin.value))
                });
                relation.rows.extend(rows);
                relation
            })
            .collect()
    }
}

impl Cluster {
    fn absorb(&mut self, other: Self) {
        self.bodies.extend(other.bodies);
        self.bodies.sort_unstable();
        self.bodies.dedup();
        self.relations.extend(other.relations);
        self.relations.sort_unstable();
        self.is_fixed |= other.is_fixed;
    }

    /// The components that the solver moves. The relations of a group without a fixed component do
    /// not say where the group is, thus one component stays in place: the one that the user moved,
    /// else the first.
    pub(crate) fn solved_bodies(&self, moved: Option<u64>) -> Vec<u64> {
        if self.is_fixed {
            return self.bodies.clone();
        }
        let moved = moved.filter(|body| self.bodies.contains(body));
        let held = moved.or_else(|| self.bodies.first().copied());
        let bodies = self.bodies.iter().copied();
        bodies.filter(|body| Some(*body) != held).collect()
    }
}

/// A relationship on a suppressed component waits until the component is back.
fn is_active(doc: &AssemblyDocument, bodies: [u64; 2]) -> bool {
    let is_out = |body| doc.find_occurrence(body).is_ok_and(|row| row.suppressed);
    !bodies.into_iter().any(is_out)
}
