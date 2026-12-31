// SPDX-License-Identifier: GPL-2.0-only
//! The checks of Sketch Doctor on the graph that the curve ends make.

use super::{
    SketchFinding, SketchProblem,
    contacts::{Contacts, contacts, distance},
    curves::{CurveEnd, ProfileCurve, profile_curves},
};
use crate::{
    sketch::{OwnedSketchGeometry, PlanarConstraint, Sketch2D, SketchEntityId},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_foundation::DomainError;
use std::collections::{BTreeMap, BTreeSet};

// tol:geometric — two ends nearer than this (cm) look joined to the user, who sees no gap.
const LOOKS_JOINED: f64 = 1.0e-4;

pub(super) fn examine_all(sketch: &Sketch2D) -> Result<Vec<SketchFinding>, DomainError> {
    let (curves, invalid) = profile_curves(sketch);
    let contacts = contacts(&curves)?;
    let joints = Joints::of(sketch, &curves);
    let mut findings = open_loops(&curves, &joints, &contacts);
    findings.extend(crossed_loops(&curves, &joints, &contacts));
    let overlaps = contacts.overlaps.iter().map(|pair| SketchFinding {
        problem: SketchProblem::OverlappingCurves,
        entities: pair.map(|curve| curves[curve].id).to_vec(),
    });
    findings.extend(overlaps);
    findings.extend(missing_coincident(&curves, &joints));
    findings.extend(redundant_points(sketch));
    let invalid = invalid.into_iter().map(|curve| SketchFinding {
        problem: SketchProblem::InvalidCurve,
        entities: vec![curve],
    });
    findings.extend(invalid);
    Ok(findings)
}

/// Items in groups; two items are in one group when a chain of joins connects them.
struct Groups(Vec<usize>);

impl Groups {
    fn new(count: usize) -> Self {
        Self((0..count).collect())
    }

    fn of(&self, mut item: usize) -> usize {
        while self.0[item] != item {
            item = self.0[item];
        }
        item
    }

    /// The group keeps its lowest number, thus the result does not depend on the order of joins.
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.of(a), self.of(b));
        self.0[a.max(b)] = a.min(b);
    }
}

/// How the ends of the curves are joined.
pub(super) struct Joints {
    /// Each end as (curve, end of that curve).
    ends: Vec<(usize, usize)>,
    places: Vec<[f64; 2]>,
    /// Ends that have one point, or points with a coincident constraint.
    constrained: Groups,
    /// Also the ends that are at one position.
    joined: Groups,
}

impl Joints {
    pub(super) fn of(sketch: &Sketch2D, curves: &[ProfileCurve]) -> Self {
        let mut ends = Vec::new();
        for (curve, item) in curves.iter().enumerate() {
            ends.extend((0..item.ends.len()).map(|end| (curve, end)));
        }
        let end = |&(curve, end): &(usize, usize)| curves[curve].ends[end];
        let places: Vec<[f64; 2]> = ends.iter().map(|item| end(item).at).collect();
        let points: Vec<CurveEnd> = ends.iter().map(end).collect();
        let constrained = constrained_ends(sketch, &points);
        let mut joined = Groups(constrained.0.clone());
        for [a, b] in near_pairs(&places, GEOMETRIC_COINCIDENCE_TOL) {
            joined.join(a, b);
        }
        Self {
            ends,
            places,
            constrained,
            joined,
        }
    }

    /// The curves at each place where ends are joined.
    pub(super) fn meetings(&self) -> BTreeMap<usize, Vec<usize>> {
        let mut meetings: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (end, (curve, _)) in self.ends.iter().enumerate() {
            let place = self.joined.of(end);
            meetings.entry(place).or_default().push(*curve);
        }
        meetings
    }

    /// The loops and the open chains; each curve has the number of its chain.
    fn chains(&self, curves: usize) -> Groups {
        let mut chains = Groups::new(curves);
        for (end, (curve, _)) in self.ends.iter().enumerate() {
            chains.join(*curve, self.ends[self.joined.of(end)].0);
        }
        chains
    }
}

fn constrained_ends(sketch: &Sketch2D, ends: &[CurveEnd]) -> Groups {
    let mut numbers: BTreeMap<SketchEntityId, usize> = BTreeMap::new();
    let mut groups = Groups::new(ends.len());
    for (number, end) in ends.iter().enumerate() {
        if let Some(point) = end.point {
            let first = *numbers.entry(point).or_insert(number);
            groups.join(first, number);
        }
    }
    for constraint in sketch.constraints() {
        if let PlanarConstraint::Coincident { points } = constraint.relation {
            let [a, b] = points.map(|point| group_id(&mut groups, &mut numbers, point));
            groups.join(a, b);
        }
    }
    groups
}

fn group_id(
    groups: &mut Groups,
    numbers: &mut BTreeMap<SketchEntityId, usize>,
    point: SketchEntityId,
) -> usize {
    let next = groups.0.len();
    let number = *numbers.entry(point).or_insert(next);
    if number == next {
        groups.0.push(next);
    }
    number
}

/// All pairs of positions that are not farther apart than `reach`, without a full comparison.
fn near_pairs(places: &[[f64; 2]], reach: f64) -> Vec<[usize; 2]> {
    let mut order: Vec<usize> = (0..places.len()).collect();
    order.sort_by(|a, b| places[*a][0].total_cmp(&places[*b][0]).then(a.cmp(b)));
    let mut pairs = Vec::new();
    for (place, &a) in order.iter().enumerate() {
        let near = order[place + 1..].iter();
        for &b in near.take_while(|b| places[**b][0] - places[a][0] <= reach) {
            if distance(places[a], places[b]) <= reach {
                pairs.push([a.min(b), a.max(b)]);
            }
        }
    }
    pairs.sort_unstable();
    pairs
}

/// A chain is open when one of its ends meets no other curve.
fn open_loops(curves: &[ProfileCurve], joints: &Joints, contacts: &Contacts) -> Vec<SketchFinding> {
    let mut members: BTreeMap<usize, usize> = BTreeMap::new();
    for end in 0..joints.ends.len() {
        *members.entry(joints.joined.of(end)).or_default() += 1;
    }
    let chains = joints.chains(curves.len());
    let free = joints.ends.iter().enumerate().filter(|(end, place)| {
        members[&joints.joined.of(*end)] == 1 && !contacts.ends_on_curves.contains(place)
    });
    let open: BTreeSet<usize> = free.map(|(_, (curve, _))| chains.of(*curve)).collect();
    let finding = |chain| SketchFinding {
        problem: SketchProblem::OpenLoop,
        entities: chain_members(curves, &chains, chain),
    };
    open.into_iter().map(finding).collect()
}

fn chain_members(curves: &[ProfileCurve], chains: &Groups, chain: usize) -> Vec<SketchEntityId> {
    let curves = curves.iter().enumerate();
    let members = curves.filter(|(curve, _)| chains.of(*curve) == chain);
    members.map(|(_, curve)| curve.id).collect()
}

/// The chains that cross themselves, each with all its curves: the user must see the loop, and not
/// only the crossing. Separate loops can cross and still give valid profiles.
fn crossed_loops(
    curves: &[ProfileCurve],
    joints: &Joints,
    contacts: &Contacts,
) -> Vec<SketchFinding> {
    let chains = joints.chains(curves.len());
    let crossings = contacts.crossings.iter().map(|[a, b]| [*a, *b]);
    let own = contacts.self_crossings.iter().map(|curve| [*curve; 2]);
    let numbers = crossings
        .chain(own)
        .map(|pair| pair.map(|it| chains.of(it)));
    let crossed: BTreeSet<usize> = numbers.filter(|[a, b]| a == b).map(|[a, _]| a).collect();
    let finding = |chain| SketchFinding {
        problem: SketchProblem::SelfIntersectingLoop,
        entities: chain_members(curves, &chains, chain),
    };
    crossed.into_iter().map(finding).collect()
}

/// Ends of two curves that look joined, but that a drag would pull apart.
fn missing_coincident(curves: &[ProfileCurve], joints: &Joints) -> Vec<SketchFinding> {
    let (mut findings, mut reported) = (Vec::new(), BTreeSet::new());
    for pair in near_pairs(&joints.places, LOOKS_JOINED) {
        let groups = pair.map(|end| joints.constrained.of(end));
        let owners = pair.map(|end| joints.ends[end].0);
        let skip = groups[0] == groups[1]
            || owners[0] == owners[1]
            || !ends_have_points(curves, joints, pair);
        if !skip && reported.insert([groups[0].min(groups[1]), groups[0].max(groups[1])]) {
            let entities = owners.map(|curve| curves[curve].id).to_vec();
            findings.push(SketchFinding {
                problem: SketchProblem::MissingCoincident,
                entities,
            });
        }
    }
    findings
}

fn ends_have_points(curves: &[ProfileCurve], joints: &Joints, pair: [usize; 2]) -> bool {
    pair.iter().all(|&end| {
        let (curve, idx) = joints.ends[end];
        curves[curve].ends[idx].point.is_some()
    })
}

/// Sketch points that no curve uses and that are at one position.
fn redundant_points(sketch: &Sketch2D) -> Vec<SketchFinding> {
    let free = free_sketch_points(&sketch.read_index());
    let places: Vec<[f64; 2]> = free.iter().map(|point| point.position).collect();
    near_pairs(&places, GEOMETRIC_COINCIDENCE_TOL)
        .into_iter()
        .map(|pair| SketchFinding {
            problem: SketchProblem::RedundantPoints,
            entities: pair.map(|point| free[point].id).to_vec(),
        })
        .collect()
}

fn free_sketch_points(
    index: &crate::sketch::SketchReadIndex<'_>,
) -> Vec<crate::sketch::SketchPoint2D> {
    let shapes = || {
        index
            .entity_ids()
            .iter()
            .filter_map(|id| index.entity(*id).ok())
    };
    let used: BTreeSet<SketchEntityId> = shapes()
        .filter(|s| !matches!(s, OwnedSketchGeometry::Point(_)))
        .flat_map(OwnedSketchGeometry::points)
        .collect();
    shapes()
        .filter_map(|s| match s {
            OwnedSketchGeometry::Point(p) if !used.contains(&p.id) => Some(p),
            _ => None,
        })
        .collect()
}
