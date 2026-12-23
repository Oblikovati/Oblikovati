// SPDX-License-Identifier: GPL-2.0-only
//! Move the components until the relationships hold, and record which of them cannot hold.

use super::{
    joint::{JointVariable, joint_variables},
    model::{Cluster, Model, Pin},
    problem::Problem,
    relation::RelationId,
    seed::SEEDS,
    state::Placements,
};
use crate::{
    document::AssemblyDocument,
    document_ops::doc_err,
    eval::ComponentSnapshotRegistry,
    tolerances::{POSITION_ANGLE_TOL, POSITION_LENGTH_TOL},
};
use oblikovati_api::wire::JointInfo;
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

pub(crate) const HEALTHY: &str = "healthy";
/// The relationship contradicts an earlier one, or no placement satisfies it.
pub(crate) const INCONSISTENT: &str = "inconsistent";
/// The component does not have the geometry of the relationship.
pub(crate) const SICK: &str = "sick";

type Healths = BTreeMap<RelationId, &'static str>;

/// A position that the user gave to a joint, and the angle before that.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Travel {
    pub(crate) pin: Pin,
    pub(crate) from: f64,
}

/// What the user changed since the last solve.
#[derive(Clone, Debug, Default)]
pub(crate) struct Change {
    pub(crate) travels: Vec<Travel>,
    /// The component that the user moved. It stays there when nothing else fixes its group.
    pub(crate) moved: Option<u64>,
}

/// Solve the assembly and store the placements, the health, and the joint positions. The
/// relationships that cannot hold keep their record, are marked, and do not move a component.
/// A joint position that is out of reach is refused.
pub(crate) fn settle(
    doc: &mut AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    change: &Change,
) -> Result<(), DomainError> {
    let model = Model::read(doc, components);
    let mut placements = Placements::read(doc)?;
    for travel in &change.travels {
        if travel.pin.variable == JointVariable::Angular {
            placements.set_angle(travel.pin.joint, travel.from);
        }
    }
    let mut healths: Healths = model.sick.iter().map(|(id, _)| (*id, SICK)).collect();
    for cluster in model.clusters(&placements) {
        placements = settle_cluster(&model, &cluster, placements, change, &mut healths)?;
    }
    placements.write(doc)?;
    record(doc, &model, &placements, &healths);
    Ok(())
}

fn settle_cluster(
    model: &Model,
    cluster: &Cluster,
    start: Placements,
    change: &Change,
    healths: &mut Healths,
) -> Result<Placements, DomainError> {
    let free = cluster.solved_bodies(change.moved);
    let whole = Problem {
        model,
        relations: &cluster.relations,
        free: &free,
    };
    let (mut reached, kept) = match whole.satisfy(&start, &[], SEEDS) {
        Some(reached) => (reached, cluster.relations.clone()),
        None => keep_consistent(whole, start, healths),
    };
    let problem = Problem {
        relations: &kept,
        ..whole
    };
    let mut held = Vec::new();
    for pin in own_pins(model, cluster, change) {
        let is_kept = kept
            .iter()
            .any(|index| model.relations[*index].id == pin.id());
        let next = is_kept.then(|| problem.travel(&reached, &held, pin));
        reached = next.flatten().ok_or_else(|| out_of_reach(&pin))?;
        held.push(pin);
    }
    Ok(reached)
}

fn own_pins(model: &Model, cluster: &Cluster, change: &Change) -> Vec<Pin> {
    let is_own = |pin: &Pin| {
        let mut relations = cluster.relations.iter();
        relations.any(|index| model.relations[*index].id == pin.id())
    };
    let pins = change.travels.iter().map(|travel| travel.pin);
    pins.filter(is_own).collect()
}

pub(crate) fn out_of_reach(pin: &Pin) -> DomainError {
    let unit = match pin.variable {
        JointVariable::Linear => "cm",
        JointVariable::Angular => "rad",
    };
    let expected = "expected a position that the limits and the other relationships permit";
    let (value, joint) = (pin.value, pin.joint);
    doc_err(
        "joint position",
        format!("{value} {unit} of joint {joint}: {expected}"),
    )
}

/// Add the relations in the order of their creation, and leave out each one that contradicts the
/// ones before it. Thus the newest relationship is the unhealthy one, as in the history of a part.
fn keep_consistent(
    whole: Problem<'_>,
    start: Placements,
    healths: &mut Healths,
) -> (Placements, Vec<usize>) {
    let mut kept: Vec<usize> = Vec::new();
    let mut placements = start.clone();
    for index in whole.relations {
        kept.push(*index);
        let part = Problem {
            relations: &kept,
            ..whole
        };
        // The caller already knows that all relations together fail from this start.
        let is_whole = kept.len() == whole.relations.len() && placements == start;
        let solved = (!is_whole).then(|| part.satisfy(&placements, &[], SEEDS));
        match solved.flatten() {
            Some(reached) => placements = reached,
            None => {
                kept.truncate(kept.len() - 1);
                let _ = healths.insert(whole.model.relations[*index].id, INCONSISTENT);
            }
        }
    }
    (placements, kept)
}

/// Store the results; without a change the document keeps its generation.
fn record(doc: &mut AssemblyDocument, model: &Model, placements: &Placements, healths: &Healths) {
    let old = doc.wire_state();
    let health = |id| String::from(*healths.get(&id).unwrap_or(&HEALTHY));
    let mut constraints = old.constraints.clone();
    for row in &mut constraints {
        row.health = health(RelationId::Constraint(row.id));
    }
    let mut joints = old.joints.clone();
    let mut extras = old.joint_extras.clone();
    for row in &mut joints {
        row.health = health(RelationId::Joint(row.id));
        let Some(joint) = model.joints.get(&row.id).filter(|_| row.health == HEALTHY) else {
            continue;
        };
        measure(row, model, placements);
        if row.locked {
            let poses = [placements.pose(joint.a.body), placements.pose(joint.b.body)];
            let own = extras.entry(row.id).or_default();
            own.locked = own.locked.or_else(|| Some(joint.capture(poses)));
        }
    }
    let is_same =
        old.constraints == constraints && old.joints == joints && old.joint_extras == extras;
    if !is_same {
        doc.mutate_wire_state(|state| {
            state.constraints = constraints;
            state.joints = joints;
            state.joint_extras = extras;
        });
    }
}

/// Read the position of the joint from the placements. The rounding of the solver is not a motion.
fn measure(row: &mut JointInfo, model: &Model, placements: &Placements) {
    let Some(joint) = model.joints.get(&row.id) else {
        return;
    };
    for variable in joint_variables(&row.type_) {
        let now = model.position(joint, *variable, placements);
        let (stored, limit) = match variable {
            JointVariable::Linear => (&mut row.linear_position, POSITION_LENGTH_TOL),
            JointVariable::Angular => (&mut row.angular_position, POSITION_ANGLE_TOL),
        };
        if (now - *stored).abs() > 2.0 * limit {
            *stored = now;
        }
    }
}
