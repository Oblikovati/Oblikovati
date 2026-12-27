// SPDX-License-Identifier: GPL-2.0-only
//! Common volumes between the components that a drive moves and all other components (#4398).

use super::{
    pose::{Pose, direction_in_component, placed_direction, point_in_component},
    state::Placements,
};
use crate::{
    assembly::AssemblyOccurrenceRecipe,
    document::AssemblyDocument,
    document_ops::doc_err,
    eval::{ComponentSnapshot, ComponentSnapshotRegistry, compose_placements},
    tolerances::{POSITION_ANGLE_TOL, POSITION_LENGTH_TOL},
};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;
use std::sync::Arc;

struct Obstacle {
    body: u64,
    /// The parts with their placement in the component.
    parts: Vec<(Arc<EvaluatedPart>, Option<Pose>)>,
}

/// The visible solids of the assembly, with the placements before the drive.
pub(crate) struct Obstacles {
    all: Vec<Obstacle>,
    start: Placements,
    driven: Vec<u64>,
    /// Only the members of one contact set stop each other; None examines all pairs.
    sets: Option<Vec<Vec<u64>>>,
}

impl Obstacles {
    pub(crate) fn new(
        doc: &AssemblyDocument,
        components: &ComponentSnapshotRegistry,
        start: &Placements,
        driven: &[u64],
    ) -> Result<Self, DomainError> {
        let rows = doc.occurrences().iter();
        let visible = rows.filter(|row| !row.suppressed && !row.hidden);
        let all = visible.map(|row| obstacle(row, components));
        Ok(Self {
            all: all.collect::<Result<_, _>>()?,
            start: start.clone(),
            driven: driven.to_vec(),
            sets: None,
        })
    }

    /// The members of the contact sets, which cannot go into each other. None when the contact
    /// solver is off or no set has two members (#4391).
    pub(crate) fn of_contact_sets(
        doc: &AssemblyDocument,
        components: &ComponentSnapshotRegistry,
        start: &Placements,
        driven: &[u64],
    ) -> Result<Option<Self>, DomainError> {
        let state = &doc.wire_state().aux.reps;
        let sets = state.contact_sets.iter().map(|set| set.members.clone());
        let sets: Vec<Vec<u64>> = sets.filter(|members| members.len() > 1).collect();
        if !state.contact_enabled || sets.is_empty() {
            return Ok(None);
        }
        let mut own = Self::new(doc, components, start, driven)?;
        own.sets = Some(sets);
        Ok(Some(own))
    }

    /// The shortest side of the solids that can stop each other. A motion with steps of this length
    /// does not go through one of them.
    pub(crate) fn least_side(&self) -> Result<Option<f64>, DomainError> {
        let mut least: Option<f64> = None;
        let own = self.all.iter().filter(|own| self.is_in_a_set(own.body));
        for (part, _) in own.flat_map(|own| &own.parts) {
            if let Some(side) = part.least_solid_side()? {
                least = Some(least.map_or(side, |other| other.min(side)));
            }
        }
        Ok(least)
    }

    fn is_in_a_set(&self, body: u64) -> bool {
        let sets = self.sets.as_ref();
        sets.is_none_or(|sets| sets.iter().any(|members| members.contains(&body)))
    }

    /// The first driven component and other component that have a common volume. A pair that keeps
    /// its relative placement is not examined, because a press fit does not stop a motion. Contact
    /// without a common volume is not a collision.
    pub(crate) fn colliding(&self, now: &Placements) -> Result<Option<[u64; 2]>, DomainError> {
        for (index, a) in self.all.iter().enumerate() {
            for b in &self.all[index + 1..] {
                let pair = [a.body, b.body];
                let is_wanted = self.is_examined(pair) && self.is_moving(pair, now);
                if is_wanted && have_common_volume(a, b, now)? {
                    return Ok(Some(pair));
                }
            }
        }
        Ok(None)
    }

    fn is_examined(&self, pair: [u64; 2]) -> bool {
        self.sets.as_ref().is_none_or(|sets| {
            let mut sets = sets.iter();
            sets.any(|members| pair.iter().all(|body| members.contains(body)))
        })
    }

    fn is_moving(&self, [a, b]: [u64; 2], now: &Placements) -> bool {
        let is_driven = self.driven.contains(&a) || self.driven.contains(&b);
        is_driven
            && !is_same(
                &relative(self.start.pose(a), self.start.pose(b)),
                &relative(now.pose(a), now.pose(b)),
            )
    }
}

/// The position and the axes of `b` in the frame of `a`.
fn relative(a: &Pose, b: &Pose) -> [[f64; 3]; 4] {
    let axis = |i: usize| {
        let unit = std::array::from_fn(|j| f64::from(u8::from(i == j)));
        direction_in_component(a, placed_direction(b, unit))
    };
    [
        axis(0),
        axis(1),
        axis(2),
        point_in_component(a, [b[3], b[7], b[11]]),
    ]
}

fn is_same(first: &[[f64; 3]; 4], second: &[[f64; 3]; 4]) -> bool {
    let limits = [
        POSITION_ANGLE_TOL,
        POSITION_ANGLE_TOL,
        POSITION_ANGLE_TOL,
        POSITION_LENGTH_TOL,
    ];
    // Both placements come from the solver, thus each one can have its error.
    let near = |i: usize| (0..3).all(|j| (first[i][j] - second[i][j]).abs() <= 2.0 * limits[i]);
    (0..4).all(near)
}

fn obstacle(
    row: &AssemblyOccurrenceRecipe,
    components: &ComponentSnapshotRegistry,
) -> Result<Obstacle, DomainError> {
    let body = row.session_id;
    // A virtual component has no solid.
    let Some(reference) = row.component_reference() else {
        return Ok(Obstacle {
            body,
            parts: Vec::new(),
        });
    };
    let parts = obstacle_parts(row, reference, components)?;
    Ok(Obstacle { body, parts })
}

type ObstaclePart = (Arc<oblikovati_part::EvaluatedPart>, Option<[f64; 16]>);

fn obstacle_parts(
    row: &AssemblyOccurrenceRecipe,
    reference: &str,
    components: &ComponentSnapshotRegistry,
) -> Result<Vec<ObstaclePart>, DomainError> {
    match components.get(reference) {
        Some(ComponentSnapshot::Part(part)) => Ok(vec![(Arc::clone(part), None)]),
        Some(ComponentSnapshot::SubAssembly(inner)) => Ok(inner
            .occurrences()
            .iter()
            .filter(|leaf| !leaf.hidden)
            .map(|leaf| (Arc::clone(&leaf.part), Some(leaf.world_transform)))
            .collect()),
        None => {
            let expected = "expected a component with evaluated bodies for collisionDetection";
            let subject = format!("occurrence {:?} component {reference:?}", row.name);
            Err(doc_err("drive", format!("{subject}: {expected}")))
        }
    }
}

fn have_common_volume(a: &Obstacle, b: &Obstacle, now: &Placements) -> Result<bool, DomainError> {
    let world = |body: u64, local: &Option<Pose>| {
        let outer = now.pose(body);
        local.map_or(*outer, |inner| compose_placements(outer, &inner))
    };
    for (first, inner) in &a.parts {
        let pose = world(a.body, inner);
        for (second, inner) in &b.parts {
            let other = world(b.body, inner);
            if !first.solid_overlaps(&pose, second, &other)?.is_empty() {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
