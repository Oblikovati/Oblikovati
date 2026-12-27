// SPDX-License-Identifier: GPL-2.0-only
//! What the relationships do at the present placements: health, repeated relations, and freedom.

use super::{
    freedom::{BodyFreedom, Freedom, repeated},
    model::{Cluster, Model},
    relation::Relation,
    state::Placements,
    system::System,
    vector::Vec3,
};
use crate::{document::AssemblyDocument, document_ops::doc_err, eval::ComponentSnapshotRegistry};
use oblikovati_api::{
    types::{Point, Vector},
    wire::{AssemblyHealthResult, OccurrenceDOFInfo},
};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

/// The findings of all groups of one assembly.
#[derive(Default)]
struct Findings {
    failed: usize,
    redundant: usize,
    /// The motions of the assembly as a whole; coupled components share a motion.
    motions: usize,
    bodies: BTreeMap<u64, BodyFreedom>,
}

/// Examine the assembly as it is, without a motion of a component.
pub(crate) fn assess(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
) -> Result<AssemblyHealthResult, DomainError> {
    let model = Model::read(doc, components);
    let placements = Placements::read(doc)?;
    let mut findings = Findings {
        failed: model.sick.len(),
        ..Findings::default()
    };
    for cluster in model.clusters(&placements) {
        let examined = findings.examine(&model, &cluster, &placements);
        examined.map_err(|cause| doc_err("freedom", cause))?;
    }
    let alone = placements.movable().iter();
    let alone = alone.filter(|body| !findings.bodies.contains_key(body));
    let loose: Vec<u64> = alone.copied().collect();
    findings.motions += 6 * loose.len();
    Ok(report(doc, &placements, &findings))
}

impl Findings {
    fn examine(
        &mut self,
        model: &Model,
        cluster: &Cluster,
        placements: &Placements,
    ) -> Result<(), String> {
        let relations = self.satisfied_relations(model, cluster, placements);
        let system = System::new(&relations, placements, &cluster.bodies);
        self.redundant += repeated(&system)?.into_iter().filter(|&r| r).count();
        let freedom = Freedom::of(&system)?;
        self.motions += freedom.count();
        self.bodies
            .extend(cluster.bodies.iter().map(|b| (*b, freedom.body(*b))));
        Ok(())
    }

    fn satisfied_relations<'a>(
        &mut self,
        model: &'a Model,
        cluster: &Cluster,
        placements: &Placements,
    ) -> Vec<&'a Relation> {
        let mut relations: Vec<&Relation> = cluster
            .relations
            .iter()
            .map(|&i| &model.relations[i])
            .collect();
        let failed = System::new(&relations, placements, &cluster.bodies).unsatisfied();
        self.failed += failed.len();
        let mut index = 0;
        relations.retain(|_| {
            index += 1;
            !failed.contains(&(index - 1))
        });
        relations
    }

    fn status(&self) -> &'static str {
        if self.failed > 0 {
            super::settle::INCONSISTENT
        } else if self.redundant > 0 {
            "over-constrained"
        } else if self.motions > 0 {
            "under-constrained"
        } else {
            "well-constrained"
        }
    }
}

fn report(
    doc: &AssemblyDocument,
    placements: &Placements,
    findings: &Findings,
) -> AssemblyHealthResult {
    let cs = &doc.wire_state().constraints;
    let active = cs.iter().filter(|r| !r.suppressed).count();
    let occurrences = active_occurrence_dofs(doc, placements, findings);
    AssemblyHealthResult {
        status: findings.status().into(),
        constraints: count(active),
        redundant: count(findings.redundant),
        degrees_of_freedom: count(findings.motions),
        occurrences: (!occurrences.is_empty()).then_some(occurrences),
        converged: findings.failed == 0,
    }
}

fn active_occurrence_dofs(
    doc: &AssemblyDocument,
    placements: &Placements,
    findings: &Findings,
) -> Vec<OccurrenceDOFInfo> {
    doc.occurrences()
        .iter()
        .filter(|row| !row.suppressed)
        .map(|row| occurrence_dof(row.session_id, placements, findings))
        .collect()
}

fn occurrence_dof(body: u64, placements: &Placements, findings: &Findings) -> OccurrenceDOFInfo {
    let pose = placements.pose(body);
    let origin = [pose[3], pose[7], pose[11]];
    let freedom = match findings.bodies.get(&body) {
        Some(found) => found.clone(),
        None if placements.is_movable(body) => unbound(origin),
        None => held(origin),
    };
    freedom_info(body, &freedom)
}

fn count(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

const WORLD: [Vec3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn unbound(center: Vec3) -> BodyFreedom {
    BodyFreedom {
        shifts: WORLD.to_vec(),
        turns: WORLD.to_vec(),
        center,
    }
}

fn held(center: Vec3) -> BodyFreedom {
    BodyFreedom {
        center,
        ..BodyFreedom::default()
    }
}

fn freedom_info(occurrence: u64, freedom: &BodyFreedom) -> OccurrenceDOFInfo {
    let axes = |list: &[Vec3]| {
        let vectors = list.iter().map(|[x, y, z]| Vector {
            x: *x,
            y: *y,
            z: *z,
        });
        (!list.is_empty()).then(|| vectors.collect())
    };
    let [x, y, z] = freedom.center;
    OccurrenceDOFInfo {
        occurrence,
        degrees_of_freedom: count(freedom.shifts.len() + freedom.turns.len()),
        translation_count: count(freedom.shifts.len()),
        rotation_count: count(freedom.turns.len()),
        center: Point { x, y, z },
        translation_axes: axes(&freedom.shifts),
        rotation_axes: axes(&freedom.turns),
    }
}
