// SPDX-License-Identifier: GPL-2.0-only
//! Find placements that satisfy a set of relations, joint limits, and held joint positions.

use super::{
    freedom::Freedom,
    joint::{JointModel, JointVariable, joint_freedom, joint_variables},
    model::{Model, Pin},
    relation::{Relation, RelationId},
    seed::{SEEDS, seed},
    state::Placements,
    system::System,
};

/// The largest part of a turn that one solve makes. A larger turn could reach a second solution of
/// the mechanism, and a coupled component would lose a complete turn.
const LARGEST_TURN: f64 = 0.5;
/// How many times a step that fails is divided before the position is out of reach.
const STEP_DIVISIONS: i32 = 6;

/// Relations of one group with the components that can move for them.
#[derive(Clone, Copy)]
pub(crate) struct Problem<'a> {
    pub(crate) model: &'a Model,
    /// Indexes in [`Model::relations`].
    pub(crate) relations: &'a [usize],
    pub(crate) free: &'a [u64],
}

impl Problem<'_> {
    pub(crate) fn has(&self, id: RelationId) -> bool {
        let mut own = self.relations.iter();
        own.any(|index| self.model.relations[*index].id == id)
    }

    /// Find placements that satisfy the relations, the pins, and the joint limits, from the first
    /// `seeds` start placements. A joint that passes a limit is held there, and the solve starts
    /// again. A pin is a position that the user asked for, thus its motion has no limit.
    pub(crate) fn satisfy(
        &self,
        start: &Placements,
        pins: &[Pin],
        seeds: usize,
    ) -> Option<Placements> {
        let mut held = pins.to_vec();
        loop {
            let mut reached = self.solve_pinned(&held, start, seeds)?;
            self.model.track(&mut reached, &held);
            let Some(bound) = self.passed_limit(&reached, pins) else {
                return self.keeps_protected(&reached).then_some(reached);
            };
            if held.iter().any(|pin| pin.is_same_motion(&bound)) {
                return None;
            }
            held.push(bound);
        }
    }

    fn solve_pinned(&self, held: &[Pin], start: &Placements, seeds: usize) -> Option<Placements> {
        let relations = self.model.pinned(self.relations, held);
        let refs: Vec<&Relation> = relations.iter().collect();
        self.solve(&refs, start, seeds)
    }

    fn solve(
        &self,
        relations: &[&Relation],
        start: &Placements,
        seeds: usize,
    ) -> Option<Placements> {
        if self.free.is_empty() {
            let system = System::new(relations, start, self.free);
            return system.holds().then(|| start.clone());
        }
        if let Some(reached) = one_by_one(relations, start, self.free, seeds) {
            return Some(reached);
        }
        let mut seeds = (0..seeds).map(|index| seed(index, relations, start, self.free));
        seeds.find_map(|seed| System::solve(relations, start, &seed, self.free))
    }

    fn joints(&self) -> impl Iterator<Item = &JointModel> {
        let ids = self.relations.iter();
        ids.filter_map(|index| match self.model.relations[*index].id {
            RelationId::Joint(id) => self.model.joints.get(&id),
            RelationId::Constraint(_) => None,
        })
    }

    /// Turn the components of `joints`, which have a new orientation. The solver makes the least
    /// motion, thus a joint that permits the turn would keep the old orientation (#4378).
    pub(crate) fn oriented(&self, start: Placements, joints: &[u64]) -> Placements {
        let mut relations = self.model.pinned(self.relations, &[]);
        if !self.append_joint_orientations(&mut relations, joints) {
            return start;
        }
        let refs: Vec<&Relation> = relations.iter().collect();
        // Another relationship can hold the component; the normal solve then tells the result.
        let Some(mut reached) = self.solve(&refs, &start, SEEDS) else {
            return start;
        };
        self.model.track(&mut reached, &[]);
        reached
    }

    fn append_joint_orientations(&self, relations: &mut [Relation], joints: &[u64]) -> bool {
        let mut added = false;
        for relation in relations {
            if let RelationId::Joint(id) = relation.id
                && joints.contains(&id)
                && let Some(joint) = self.model.joints.get(&id)
            {
                relation.rows.extend(joint.orientation());
                added = true;
            }
        }
        added
    }

    fn passed_limit(&self, reached: &Placements, pins: &[Pin]) -> Option<Pin> {
        let mut joints = self.joints();
        joints.find_map(|joint| self.model.passed_limit(joint, reached, pins))
    }

    /// A protected joint must keep each motion of its type, whatever the other relations do. A pin
    /// is a position and not a relation, thus it does not count here. A lock takes all motions, thus
    /// a joint cannot have a lock and a protection.
    fn keeps_protected(&self, reached: &Placements) -> bool {
        let protected = self.joints();
        let mut protected = protected.filter(|joint| joint.row.protected).peekable();
        if protected.peek().is_none() {
            return true;
        }
        let own = self.relations.iter();
        let relations: Vec<&Relation> = own.map(|index| &self.model.relations[*index]).collect();
        let Ok(freedom) = Freedom::of(&System::new(&relations, reached, self.free)) else {
            return false;
        };
        protected.all(|joint| {
            let at = joint.a.primitive.placed(reached.pose(joint.a.body)).at;
            let left = freedom.between(joint.a.body, joint.b.body, at);
            i64::try_from(left).is_ok_and(|left| left >= joint_freedom(&joint.row.type_))
        })
    }

    /// Move one joint to the position of `pin` in small steps, while `held` stay in place. The
    /// other components follow, also through gears. `None`: another relation, or the limit of
    /// another joint, stops the joint before the position.
    pub(crate) fn travel(&self, start: &Placements, held: &[Pin], pin: Pin) -> Option<Placements> {
        let joint = self.model.joints.get(&pin.joint)?;
        let (mut now, mut reached) = (
            self.model.position(joint, pin.variable, start),
            start.clone(),
        );
        let mut step = initial_travel_step(pin, now);
        let smallest = step * 0.5_f64.powi(STEP_DIVISIONS);
        loop {
            let value = next_travel_value(now, pin.value, step);
            let mut pins = held.to_vec();
            pins.push(Pin { value, ..pin });
            match self.satisfy(&reached, &pins, 1) {
                Some(next) if value == pin.value => return Some(next),
                Some(next) => (reached, now) = (next, value),
                None if step <= smallest => return None,
                None => step *= 0.5,
            }
        }
    }
}

/// Place the components one at a time, from the fixed ones outward. Each component then makes the
/// least motion of its own, and a long chain costs one small solve for each link. A closed loop, or
/// a gear that must follow at the same time, has no such order: the result is then `None`.
fn one_by_one(
    relations: &[&Relation],
    start: &Placements,
    free: &[u64],
    seeds: usize,
) -> Option<Placements> {
    if free.len() < 2 || relations.iter().any(|r| r.is_coupled()) {
        return None;
    }
    let (mut waiting, mut reached) = (free.to_vec(), start.clone());
    while !waiting.is_empty() {
        let body = waiting.remove(next_in_chain(relations, &waiting)?);
        let ready = ready_relations(relations, body, &waiting);
        reached = place_one(&ready, &reached, body, seeds)?;
    }
    System::new(relations, &reached, free)
        .holds()
        .then_some(reached)
}

fn ready_relations<'a>(
    relations: &[&'a Relation],
    body: u64,
    waiting: &[u64],
) -> Vec<&'a Relation> {
    relations
        .iter()
        .filter(|r| r.touches(body) && !r.bodies().any(|o| waiting.contains(&o)))
        .copied()
        .collect()
}

fn initial_travel_step(pin: Pin, now: f64) -> f64 {
    match pin.variable {
        JointVariable::Angular => LARGEST_TURN,
        JointVariable::Linear => (pin.value - now).abs(),
    }
}

fn next_travel_value(now: f64, target: f64, step: f64) -> f64 {
    let left = target - now;
    if left.abs() <= step {
        target
    } else {
        now + step.copysign(left)
    }
}

/// The place in `waiting` of the first component with a relation to one that is placed.
fn next_in_chain(relations: &[&Relation], waiting: &[u64]) -> Option<usize> {
    waiting.iter().position(|body| {
        let mut own = relations.iter().filter(|relation| relation.touches(*body));
        own.any(|relation| relation.bodies().any(|other| !waiting.contains(&other)))
    })
}

fn place_one(
    ready: &[&Relation],
    reached: &Placements,
    body: u64,
    seeds: usize,
) -> Option<Placements> {
    let body = [body];
    let mut seeds = (0..seeds).map(|index| seed(index, ready, reached, &body));
    seeds.find_map(|seed| System::solve(ready, reached, &seed, &body))
}

impl Model {
    /// Where the joint is at `placements`. An angle continues from the last known one, thus more
    /// than one turn is counted.
    pub(crate) fn position(
        &self,
        joint: &JointModel,
        variable: JointVariable,
        placements: &Placements,
    ) -> f64 {
        let poses = [placements.pose(joint.a.body), placements.pose(joint.b.body)];
        joint.position(poses, variable, placements.angle(joint.row.id))
    }

    /// Keep the angle of each joint after a step.
    fn track(&self, placements: &mut Placements, held: &[Pin]) {
        for pin in held
            .iter()
            .filter(|pin| pin.variable == JointVariable::Angular)
        {
            placements.set_angle(pin.joint, pin.value);
        }
        for joint in self.joints.values() {
            if joint_variables(&joint.row.type_).contains(&JointVariable::Angular) {
                let angle = self.position(joint, JointVariable::Angular, placements);
                placements.set_angle(joint.row.id, angle);
            }
        }
    }

    fn passed_limit(&self, joint: &JointModel, reached: &Placements, pins: &[Pin]) -> Option<Pin> {
        let mut variables = joint_variables(&joint.row.type_).iter();
        variables.find_map(|variable| {
            let now = self.position(joint, *variable, reached);
            let bound = Pin {
                joint: joint.row.id,
                variable: *variable,
                value: joint.violated_bound(*variable, now)?,
            };
            let is_asked = pins.iter().any(|pin| pin.is_same_motion(&bound));
            (!is_asked).then_some(bound)
        })
    }
}
