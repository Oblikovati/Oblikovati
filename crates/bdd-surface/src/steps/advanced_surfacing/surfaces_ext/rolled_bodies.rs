// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces that one rolled edge makes. Each of them is a body of its own, and all of them are
//! in the group of their feature (#4405).

use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        audit::collections::box_of,
        geometry_probe::{Point3, body_edges, distance, feature_id, nearest_on_face},
        tool_picks::made,
    },
    world::BddWorld,
};
use oblikovati_api::wire::BodyInfo;

/// Largest distance in cm between a measured place and its place in a step (0.01 mm).
const PLACE_CM: f64 = 1e-3;

/// The bodies of the feature that the tool made, without the panel that it trimmed: the rolled
/// surface, its flange, and then the surfaces of the second side and the closeout surface.
///
/// # Example
/// `let [tube, flange] = new_surfaces(world);`
pub(crate) fn new_surfaces<const COUNT: usize>(world: &BddWorld) -> [BodyInfo; COUNT] {
    let id = feature_id(world, &made(world));
    let mut bodies = live_bodies(world);
    bodies.retain(|body| body.feature_id == id);
    let names: Vec<_> = bodies.iter().map(|body| body.name.clone()).collect();
    bodies.retain(|body| !is_panel(world, body));
    let found = <[BodyInfo; COUNT]>::try_from(bodies);
    found.unwrap_or_else(|_| panic!("expected {COUNT} surfaces and a panel, got {names:?}"))
}

/// The input panels of the steps have a side of 10 cm in the two directions. No rolled surface is
/// so wide across its curve.
fn is_panel(world: &BddWorld, body: &BodyInfo) -> bool {
    let [low, high] = box_of(world, body.key.clone());
    (0..2).all(|axis| high[axis] - low[axis] > 5.0)
}

/// Each place of `places` is on the surface `body`.
///
/// # Example
/// `assert_on_body(world, &tube, &[[5.0, 8.0, 0.0]]);`
pub(crate) fn assert_on_body(world: &BddWorld, body: &BodyInfo, places: &[Point3]) {
    let faces = body.face_keys.as_deref().unwrap_or_default();
    for at in places {
        let gaps = faces.iter().map(|face| {
            let (near, _) = nearest_on_face(world, &body.key, face, *at);
            distance(near, *at)
        });
        let gap = gaps.fold(f64::INFINITY, f64::min);
        assert!(
            gap <= PLACE_CM,
            "{at:?} cm is {gap} cm from {:?}",
            body.name
        );
    }
}

/// Points of each edge of the surface `body`.
///
/// # Example
/// `let edges = edges_of_body(world, &flange);`
pub(crate) fn edges_of_body(world: &BddWorld, body: &BodyInfo) -> Vec<Vec<Point3>> {
    body_edges(world, body.clone(), 9)
}

/// The edge that the two surfaces have in common, as points. No gap is along it.
///
/// # Example
/// `let edge = common_edge(world, &tube, &flange);`
pub(crate) fn common_edge(world: &BddWorld, first: &BodyInfo, second: &BodyInfo) -> Vec<Point3> {
    let others = edges_of_body(world, second);
    let gap = |edge: &Vec<Point3>| {
        let gaps = others.iter().map(|other| edge_gap(edge, other));
        gaps.fold(f64::INFINITY, f64::min)
    };
    let edges = edges_of_body(world, first).into_iter();
    let nearest = edges.min_by(|a, b| gap(a).total_cmp(&gap(b)));
    let (nearest, names) = (
        nearest.expect("an edge of the surface"),
        [&first.name, &second.name],
    );
    let gap = gap(&nearest);
    assert!(gap <= PLACE_CM, "{names:?}: {gap} cm between the edges");
    nearest
}

/// The edge of `body` that the surface `other` does not have and that is opposite to the common one.
///
/// # Example
/// `let end = free_edge(world, &flange, &tube);`
pub(crate) fn free_edge(world: &BddWorld, body: &BodyInfo, other: &BodyInfo) -> Vec<Point3> {
    let common = common_edge(world, body, other);
    let ends = [common[0], common[common.len() - 1]];
    let touches = |edge: &Vec<Point3>| {
        let places = [edge[0], edge[edge.len() - 1]].into_iter();
        places
            .flat_map(|at| ends.map(|end| distance(at, end)))
            .any(|gap| gap <= PLACE_CM)
    };
    let mut edges = edges_of_body(world, body);
    edges.retain(|edge| !touches(edge));
    assert_eq!(
        edges.len(),
        1,
        "{:?}: edges opposite to the roll",
        body.name
    );
    edges.remove(0)
}

/// Largest distance between the points of two edges. The edges can have opposite directions.
fn edge_gap(one: &[Point3], other: &[Point3]) -> f64 {
    let largest = |gaps: &mut dyn Iterator<Item = f64>| gaps.fold(0.0, f64::max);
    let same = largest(&mut one.iter().zip(other).map(|(a, b)| distance(*a, *b)));
    let turned = largest(
        &mut one
            .iter()
            .zip(other.iter().rev())
            .map(|(a, b)| distance(*a, *b)),
    );
    same.min(turned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_direction_of_an_edge_has_no_effect_on_the_gap() {
        let edge = [[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        let mut moved = edge.map(|[x, y, _]| [x, y, 0.5]);
        moved.reverse();
        assert_eq!(edge_gap(&edge, &edge), 0.0);
        assert_eq!(edge_gap(&edge, &moved), 0.5);
    }
}
