// SPDX-License-Identifier: GPL-2.0-only
//! From the solved placements to the nearest ones that also satisfy the relations.
//!
//! The solver follows a curved path, thus a component can drift along a motion that no relation
//! fixes. At the nearest solution the total motion has no part in the free motions. This is the
//! condition of the least distance, and each step here removes that part.

use super::{
    freedom::Freedom,
    pose::{Pose, direction_in_component, placed_direction, placed_point, point_in_component},
    relation::Relation,
    state::Placements,
    system::{Handle, System},
    vector::{Vec3, cross, dot, minus, plus, scaled, unit},
};
use crate::tolerances::POSITION_LENGTH_TOL;

/// The steps converge fast; a strongly curved case stops earlier at a valid placement.
const STEPS: usize = 4;

/// Go from `reached` toward `start` without a change of the relations. The result always satisfies
/// them: a step that does not come nearer is not used.
pub(crate) fn nearest(
    relations: &[&Relation],
    start: &Placements,
    reached: Placements,
    free: &[u64],
) -> Placements {
    // A gear reads the motion itself, thus a second motion would be a second turn of the gear.
    if relations.iter().any(|relation| relation.is_coupled()) {
        return reached;
    }
    let mut best = reached;
    for _ in 0..STEPS {
        match step(relations, start, &best, free) {
            Some(nearer) => best = nearer,
            None => break,
        }
    }
    best
}

fn step(
    relations: &[&Relation],
    start: &Placements,
    from: &Placements,
    free: &[u64],
) -> Option<Placements> {
    let system = System::new(relations, from, free);
    let motion = total_motion(&system, start, from);
    if size(&motion) <= POSITION_LENGTH_TOL {
        return None;
    }
    let spare = Freedom::of(&system).ok()?.share(&motion);
    if size(&spare) <= POSITION_LENGTH_TOL {
        return None;
    }
    let moved = apply_reverse_motion(&system, from, &spare);
    let next = System::converge(relations, &moved, free)?;
    let after = total_motion(&System::new(relations, &next, free), start, &next);
    (size(&after) < size(&motion)).then_some(next)
}

fn apply_reverse_motion(system: &System<'_>, from: &Placements, spare: &[f64]) -> Placements {
    let back: Vec<f64> = spare.iter().map(|value| -value).collect();
    let mut moved = from.clone();
    for (body, handle) in &system.handles {
        moved.set(*body, handle.motion(&back).applied_to(from.pose(*body)));
    }
    moved
}

fn size(motion: &[f64]) -> f64 {
    motion.iter().fold(0.0_f64, |sum, value| sum.hypot(*value))
}

/// The motion from `start` to `now` in the variables of the system.
fn total_motion(system: &System<'_>, start: &Placements, now: &Placements) -> Vec<f64> {
    let mut motion = vec![0.0; system.variable_count()];
    for (body, handle) in &system.handles {
        let own = component_motion(handle, start.pose(*body), now.pose(*body));
        motion[handle.first()..handle.first() + own.len()].copy_from_slice(&own);
    }
    motion
}

/// The shift of the material point at the pivot, and the turn as a vector along its axis.
fn component_motion(handle: &Handle, start: &Pose, now: &Pose) -> [f64; 6] {
    let before = placed_point(start, point_in_component(now, handle.pivot));
    let shift = minus(handle.pivot, before);
    let turn = scaled(turn_between(start, now), handle.reach);
    [shift[0], shift[1], shift[2], turn[0], turn[1], turn[2]]
}

fn turn_between(start: &Pose, now: &Pose) -> Vec3 {
    let world: [Vec3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let turned = world.map(|axis| placed_direction(now, direction_in_component(start, axis)));
    let double_sine = (0..3).fold([0.0; 3], |sum, i| plus(sum, cross(world[i], turned[i])));
    let double_cosine = (0..3).map(|i| dot(world[i], turned[i])).sum::<f64>() - 1.0;
    // At a half turn the sine is zero, and the direction of the way back is not defined.
    let Some(axis) = unit(double_sine) else {
        return [0.0; 3];
    };
    scaled(axis, dot(double_sine, axis).atan2(double_cosine))
}
