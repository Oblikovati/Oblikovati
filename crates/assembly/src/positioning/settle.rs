// SPDX-License-Identifier: GPL-2.0-only
//! Move the components until the relationships hold, and record which of them cannot hold.

use super::{
    contradiction::Contradictions,
    extras::JointExtras,
    joint::{JointModel, JointVariable, joint_variables},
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

/// What one solve tells about the relations.
struct Findings {
    healths: Healths,
    /// The contradictions of the last solve, and those that are still there.
    before: Contradictions,
    now: Contradictions,
}

impl Findings {
    /// Solve a set that no solve had before, or remember that it contradicts itself.
    fn solve_new(
        &mut self,
        part: &Problem<'_>,
        placements: &Placements,
        is_tried: bool,
    ) -> Option<Placements> {
        let question = part.question(placements);
        let seeds = self.before.seeds(&question);
        let solved = (!is_tried).then(|| part.satisfy(placements, &[], seeds));
        let solved = solved.flatten();
        if solved.is_none() {
            self.now.remember(question);
        }
        solved
    }
}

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
    /// The joint motions with new limits. Each of them comes back between its limits.
    pub(crate) limited: Vec<(u64, JointVariable)>,
    /// The joints with a new orientation.
    pub(crate) oriented: Vec<u64>,
    /// A new joint of the window. Its origins come together, because the window shows zero for each
    /// of its motions (#4378).
    pub(crate) placed: Option<u64>,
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
    let model = limited_model(doc, components, change);
    let mut placements = turned_placements(doc, change)?;
    let mut findings = Findings {
        healths: model.sick.iter().map(|(id, _)| (*id, SICK)).collect(),
        before: std::mem::take(&mut doc.contradictions),
        now: Contradictions::default(),
    };
    for cluster in model.clusters(&placements) {
        placements = settle_cluster(&model, &cluster, placements, change, &mut findings)?;
    }
    placements.write(doc)?;
    record(doc, &model, &placements, &findings.healths);
    doc.contradictions = findings.now;
    Ok(())
}

/// The model in which the joints with new limits obey them.
fn limited_model(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    change: &Change,
) -> Model {
    let mut model = Model::read(doc, components);
    for (joint, variable) in &change.limited {
        if let Some(joint) = model.joints.get_mut(joint) {
            joint.enforce_limits(*variable);
        }
    }
    model
}

/// The placements with the angles from which the joints travel.
fn turned_placements(doc: &AssemblyDocument, change: &Change) -> Result<Placements, DomainError> {
    let mut placements = Placements::read(doc)?;
    for travel in &change.travels {
        if travel.pin.variable == JointVariable::Angular {
            placements.set_angle(travel.pin.joint, travel.from);
        }
    }
    Ok(placements)
}

fn settle_cluster(
    model: &Model,
    cluster: &Cluster,
    start: Placements,
    change: &Change,
    findings: &mut Findings,
) -> Result<Placements, DomainError> {
    let free = cluster.solved_bodies(change.moved);
    let whole = Problem {
        model,
        relations: &cluster.relations,
        free: &free,
    };
    let (reached, kept) = reach_most(whole, whole.oriented(start, &change.oriented), findings);
    let problem = Problem {
        relations: &kept,
        ..whole
    };
    finish_cluster(&problem, cluster, reached, change)
}

fn finish_cluster(
    problem: &Problem<'_>,
    cluster: &Cluster,
    reached: Placements,
    change: &Change,
) -> Result<Placements, DomainError> {
    let pins = own_pins(problem.model, cluster, change);
    let moved = travel_to(problem, reached, &pins)?;
    Ok(at_rest(problem, change.placed, moved, pins))
}

/// Satisfy all relations together, or as many of them as do not contradict each other.
fn reach_most(
    whole: Problem<'_>,
    start: Placements,
    findings: &mut Findings,
) -> (Placements, Vec<usize>) {
    // The step by step search of a known contradiction asks for all relations at its end.
    let is_known = findings.before.is_known(&whole.question(&start));
    let together = (!is_known).then(|| whole.satisfy(&start, &[], SEEDS));
    match together.flatten() {
        Some(reached) => (reached, whole.relations.to_vec()),
        None => keep_consistent(whole, start, is_known, findings),
    }
}

/// Move the joints to their pins one after the other. A joint at its pin stays there.
fn travel_to(
    problem: &Problem<'_>,
    mut reached: Placements,
    pins: &[Pin],
) -> Result<Placements, DomainError> {
    for (index, pin) in pins.iter().enumerate() {
        let is_kept = problem.has(pin.id());
        let next = is_kept.then(|| problem.travel(&reached, &pins[..index], *pin));
        reached = next.flatten().ok_or_else(|| out_of_reach(pin))?;
    }
    Ok(reached)
}

/// Move the new joint to zero in each motion that has no position yet, or to its limit when zero is
/// past it. A motion that another relationship holds keeps its place.
fn at_rest(
    problem: &Problem<'_>,
    placed: Option<u64>,
    mut reached: Placements,
    mut held: Vec<Pin>,
) -> Placements {
    let Some(joint) = placed_joint(problem, placed) else {
        return reached;
    };
    for &variable in joint_variables(&joint.row.type_) {
        let pin = rest_pin(joint, variable);
        if !held.iter().any(|own| own.is_same_motion(&pin))
            && let Some(next) = problem.travel(&reached, &held, pin)
        {
            reached = next;
            held.push(pin);
        }
    }
    reached
}

fn placed_joint<'a>(
    problem: &'a Problem<'_>,
    placed: Option<u64>,
) -> Option<&'a super::joint::JointModel> {
    placed
        .filter(|id| problem.has(RelationId::Joint(*id)))
        .and_then(|id| problem.model.joints.get(&id))
}

fn rest_pin(joint: &JointModel, variable: JointVariable) -> Pin {
    Pin {
        joint: joint.row.id,
        variable,
        value: joint.violated_bound(variable, 0.0).unwrap_or(0.0),
    }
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
    let expected = "expected a position that the other relationships permit";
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
    is_known: bool,
    findings: &mut Findings,
) -> (Placements, Vec<usize>) {
    let (mut kept, mut placements) = (Vec::new(), start.clone());
    for &index in whole.relations {
        let tried = !is_known && kept.len() + 1 == whole.relations.len() && placements == start;
        try_keep_relation(whole, (index, tried), &mut kept, &mut placements, findings);
    }
    (placements, kept)
}

fn try_keep_relation(
    whole: Problem<'_>,
    (index, tried): (usize, bool),
    kept: &mut Vec<usize>,
    placements: &mut Placements,
    findings: &mut Findings,
) {
    kept.push(index);
    let part = Problem {
        relations: kept,
        ..whole
    };
    if let Some(reached) = findings.solve_new(&part, placements, tried) {
        *placements = reached;
    } else {
        kept.pop();
        let id = whole.model.relations[index].id;
        findings.healths.insert(id, INCONSISTENT);
    }
}

/// Store the results; without a change the document keeps its generation.
fn record(doc: &mut AssemblyDocument, model: &Model, placements: &Placements, healths: &Healths) {
    let old = doc.wire_state();
    let mut constraints = old.constraints.clone();
    constraints
        .iter_mut()
        .for_each(|r| r.health = health(healths, RelationId::Constraint(r.id)));
    let (mut joints, mut extras) = (old.joints.clone(), old.joint_extras.clone());
    for row in &mut joints {
        row.health = health(healths, RelationId::Joint(row.id));
        if row.health == HEALTHY {
            record_joint(row, &mut extras, model, placements);
        }
    }
    if old.constraints != constraints || old.joints != joints || old.joint_extras != extras {
        doc.mutate_wire_state(|s| {
            (s.constraints, s.joints, s.joint_extras) = (constraints, joints, extras)
        });
    }
}

fn health(healths: &Healths, id: RelationId) -> String {
    String::from(*healths.get(&id).unwrap_or(&HEALTHY))
}

/// Store the position of a joint. A joint that is locked now keeps the placement of its sides.
fn record_joint(
    row: &mut JointInfo,
    extras: &mut BTreeMap<u64, JointExtras>,
    model: &Model,
    placements: &Placements,
) {
    let Some(joint) = model.joints.get(&row.id) else {
        return;
    };
    measure(row, model, placements);
    if row.locked {
        let poses = [placements.pose(joint.a.body), placements.pose(joint.b.body)];
        let own = extras.entry(row.id).or_default();
        own.locked = own.locked.or_else(|| Some(joint.capture(poses)));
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
