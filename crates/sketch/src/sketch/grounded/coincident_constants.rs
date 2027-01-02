// SPDX-License-Identifier: GPL-2.0-only
//! Freeze coordinates implied by coincident relations and consistent fixed sources.
use super::{Sketch2D, SketchError, SketchPoint2D};
use crate::sketch::{PlanarConstraint, SketchEntityId, frozen::CoordinateTargets};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn propagate(
    sketch: &Sketch2D,
    anchors: &[SketchPoint2D],
    targets: &CoordinateTargets,
    grounded: &BTreeSet<usize>,
) -> Result<Vec<(usize, f64)>, SketchError> {
    let (points, parents) = build_coincident_groups(sketch)?;
    let groups = merge_group_targets(&points, &parents, anchors, targets)?;
    Ok(collect_propagated_constants(
        points.len(),
        &parents,
        &groups,
        targets,
        grounded,
    ))
}

type CoincidentGroups = (BTreeMap<SketchEntityId, usize>, Vec<usize>);

fn build_coincident_groups(sketch: &Sketch2D) -> Result<CoincidentGroups, SketchError> {
    let points: BTreeMap<_, _> = sketch
        .points()
        .iter()
        .enumerate()
        .map(|(index, point)| (point.id, index))
        .collect();
    let mut parents: Vec<usize> = (0..points.len()).collect();
    for constraint in sketch.constraints() {
        if let PlanarConstraint::Coincident { points: [a, b] } = constraint.relation {
            join(&points, &mut parents, a, b)?;
        }
    }
    Ok((points, parents))
}

fn merge_group_targets(
    points: &BTreeMap<SketchEntityId, usize>,
    parents: &[usize],
    anchors: &[SketchPoint2D],
    targets: &CoordinateTargets,
) -> Result<BTreeMap<(usize, usize), Option<f64>>, SketchError> {
    let mut groups: BTreeMap<(usize, usize), Option<f64>> = BTreeMap::new();
    for (&column, &value) in targets {
        merge_target(&mut groups, (root(parents, column / 2), column % 2), value);
    }
    for anchor in anchors {
        let point = point_index(points, anchor.id)?;
        for (axis, coord) in anchor.position.into_iter().enumerate() {
            merge_target(&mut groups, (root(parents, point), axis), Some(coord));
        }
    }
    Ok(groups)
}

fn collect_propagated_constants(
    point_count: usize,
    parents: &[usize],
    groups: &BTreeMap<(usize, usize), Option<f64>>,
    targets: &CoordinateTargets,
    grounded: &BTreeSet<usize>,
) -> Vec<(usize, f64)> {
    (0..point_count * 2)
        .filter(|col| !grounded.contains(col))
        .filter_map(|col| {
            let val = groups
                .get(&(root(parents, col / 2), col % 2))
                .copied()
                .flatten()
                .or_else(|| targets.get(&col).copied().flatten())?;
            Some((col, val))
        })
        .collect()
}
fn join(
    points: &BTreeMap<SketchEntityId, usize>,
    parents: &mut [usize],
    first: SketchEntityId,
    second: SketchEntityId,
) -> Result<(), SketchError> {
    let first = root(parents, point_index(points, first)?);
    let second = root(parents, point_index(points, second)?);
    parents[first.max(second)] = first.min(second);
    Ok(())
}
fn point_index(
    points: &BTreeMap<SketchEntityId, usize>,
    id: SketchEntityId,
) -> Result<usize, SketchError> {
    points.get(&id).copied().ok_or_else(|| {
        SketchError::Definition(format!(
            "coincident point {id:?}: expected an owned sketch point"
        ))
    })
}
fn root(parents: &[usize], mut point: usize) -> usize {
    while parents[point] != point {
        point = parents[point];
    }
    point
}
fn merge_target(
    groups: &mut BTreeMap<(usize, usize), Option<f64>>,
    key: (usize, usize),
    value: Option<f64>,
) {
    groups
        .entry(key)
        .and_modify(|previous| {
            if previous.map(f64::to_bits) != value.map(f64::to_bits) {
                *previous = None;
            }
        })
        .or_insert(value);
}
#[cfg(test)]
#[path = "coincident_constants_tests.rs"]
mod tests;
