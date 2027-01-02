// SPDX-License-Identifier: GPL-2.0-only
//! The placements of the assembly while one joint moves through a list of positions.

use super::{
    collision::Obstacles,
    joint::JointVariable,
    model::{Cluster, Model, Pin},
    problem::Problem,
    relation::{Relation, RelationId},
    settle::out_of_reach,
    state::Placements,
    system::System,
};
use crate::{document::AssemblyDocument, document_ops::doc_err, eval::ComponentSnapshotRegistry};
use oblikovati_api::{
    types::Matrix,
    wire::{DriveCollision, DriveFrame, DrivePlacement, DriveResult},
};
use oblikovati_foundation::DomainError;

/// The motion that the user asks for.
pub(crate) struct Drive<'a> {
    pub(crate) joint: u64,
    pub(crate) variable: JointVariable,
    pub(crate) values: &'a [f64],
    /// Stop at the first position in which two components have a common volume.
    pub(crate) stops_at_collision: bool,
}

impl Drive<'_> {
    fn moved_to(
        &self,
        problem: &Problem<'_>,
        now: &Placements,
        value: f64,
    ) -> Result<Placements, DomainError> {
        let pin = Pin {
            joint: self.joint,
            variable: self.variable,
            value,
        };
        let next = problem.travel(now, &[], pin);
        next.ok_or_else(|| out_of_reach(&pin))
    }
}

/// Solve the assembly at each position of the drive. The document does not change.
pub(crate) fn preview(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    drive: &Drive<'_>,
) -> Result<DriveResult, DomainError> {
    let mut model = Model::read(doc, components);
    model.release(drive.joint);
    let start = Placements::read(doc)?;
    let cluster = driven_cluster(&model, &start, drive.joint)?;
    let free = cluster.solved_bodies(None);
    let relations = holding(&model, &cluster, &start, &free);
    let problem = Problem {
        model: &model,
        relations: &relations,
        free: &free,
    };
    let barriers = build_barriers(doc, components, &start, &free, drive.stops_at_collision)?;
    play(problem, start, drive, &barriers)
}

fn build_barriers(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    start: &Placements,
    free: &[u64],
    stops_at_collision: bool,
) -> Result<Barriers, DomainError> {
    let collision = if stops_at_collision {
        Some(Obstacles::new(doc, components, start, free)?)
    } else {
        None
    };
    Ok(Barriers {
        collision,
        contact: Obstacles::of_contact_sets(doc, components, start, free)?,
    })
}

/// What stops a drive.
struct Barriers {
    /// The drive shows the first position with a common volume, and stops there.
    collision: Option<Obstacles>,
    /// The drive stops before the members of a contact set go into each other.
    contact: Option<Obstacles>,
}

/// The first two components with a common volume.
fn hit(
    obstacles: Option<&Obstacles>,
    now: &Placements,
) -> Result<Option<DriveCollision>, DomainError> {
    let pair = obstacles.map_or(Ok(None), |all| all.colliding(now))?;
    Ok(pair.map(|[occurrence_a, occurrence_b]| DriveCollision {
        occurrence_a,
        occurrence_b,
    }))
}

/// True when the components that moved from `before` to `after` have a common volume with another
/// component.
pub(crate) fn collides_after(
    before: &AssemblyDocument,
    after: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
) -> Result<bool, DomainError> {
    let (start, now, moved) = moved_between(before, after)?;
    let obstacles = Obstacles::new(after, components, &start, &moved)?;
    Ok(obstacles.colliding(&now)?.is_some())
}

/// True when a contact set does not permit the motion from `before` to `after`.
pub(crate) fn contact_stops(
    before: &AssemblyDocument,
    after: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
) -> Result<bool, DomainError> {
    let (start, now, moved) = moved_between(before, after)?;
    let contact = Obstacles::of_contact_sets(after, components, &start, &moved)?;
    Ok(hit(contact.as_ref(), &now)?.is_some())
}

/// The longest step of a motion that finds each contact, or none when no contact set can stop a
/// component.
pub(crate) fn contact_step(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
) -> Result<Option<f64>, DomainError> {
    let start = Placements::read(doc)?;
    let contact = Obstacles::of_contact_sets(doc, components, &start, &[])?;
    contact.map_or(Ok(None), |all| all.least_side())
}

fn moved_between(
    before: &AssemblyDocument,
    after: &AssemblyDocument,
) -> Result<(Placements, Placements, Vec<u64>), DomainError> {
    let (start, now) = (Placements::read(before)?, Placements::read(after)?);
    let moved = now
        .poses()
        .filter(|(body, pose)| start.pose(**body) != *pose);
    let moved = moved.map(|(body, _)| *body).collect();
    Ok((start, now, moved))
}

fn play(
    problem: Problem<'_>,
    mut now: Placements,
    drive: &Drive<'_>,
    barriers: &Barriers,
) -> Result<DriveResult, DomainError> {
    let mut frames = Vec::with_capacity(drive.values.len());
    for (step, &value) in drive.values.iter().enumerate() {
        now = drive.moved_to(&problem, &now, value)?;
        if let Some(pair) = step_barriers(barriers, &now, value, &mut frames)? {
            return Ok(stopped(frames, step, pair));
        }
    }
    Ok(DriveResult {
        frames: Some(frames),
        ..DriveResult::default()
    })
}

fn step_barriers(
    barriers: &Barriers,
    now: &Placements,
    value: f64,
    frames: &mut Vec<DriveFrame>,
) -> Result<Option<DriveCollision>, DomainError> {
    let blocked = hit(barriers.contact.as_ref(), now)?;
    let collided = hit(barriers.collision.as_ref(), now)?;
    if blocked.is_none() {
        frames.push(frame(now, value, collided.clone()));
    }
    Ok(blocked.or(collided))
}

fn stopped(frames: Vec<DriveFrame>, step: usize, pair: DriveCollision) -> DriveResult {
    DriveResult {
        frames: Some(frames),
        stopped_by_collision: true,
        stopped_at_step: i64::try_from(step).unwrap_or(i64::MAX),
        collision: Some(Box::new(pair)),
    }
}

fn frame(placements: &Placements, value: f64, collision: Option<DriveCollision>) -> DriveFrame {
    let rows = placements.poses().map(|(body, pose)| DrivePlacement {
        occurrence: *body,
        transform: Matrix { cells: *pose },
    });
    DriveFrame {
        value,
        placements: Some(rows.collect()),
        collided: collision.is_some(),
        collision: collision.map(Box::new),
    }
}

/// The group that moves with the joint. A joint without geometry or on a suppressed component
/// cannot move.
fn driven_cluster(
    model: &Model,
    placements: &Placements,
    joint: u64,
) -> Result<Cluster, DomainError> {
    let id = RelationId::Joint(joint);
    if let Some((_, cause)) = model.sick.iter().find(|(sick, _)| *sick == id) {
        return Err(doc_err("drive", format!("joint {joint}: {cause}")));
    }
    let holds = |cluster: &Cluster| {
        let mut relations = cluster.relations.iter();
        relations.any(|index| model.relations[*index].id == id)
    };
    let mut clusters = model.clusters(placements).into_iter();
    clusters.find(holds).ok_or_else(|| {
        let expected = "expected an active joint between two active components";
        doc_err("drive", format!("joint {joint}: {expected}"))
    })
}

/// The relations that hold before the drive; the unhealthy ones do not guide the motion.
fn holding(model: &Model, cluster: &Cluster, placements: &Placements, free: &[u64]) -> Vec<usize> {
    let relations = cluster.relations.iter();
    let relations: Vec<&Relation> = relations.map(|index| &model.relations[*index]).collect();
    let failed = System::new(&relations, placements, free).unsatisfied();
    let all = cluster.relations.iter().enumerate();
    all.filter(|(order, _)| !failed.contains(order))
        .map(|(_, index)| *index)
        .collect()
}
