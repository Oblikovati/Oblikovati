// SPDX-License-Identifier: GPL-2.0-only
//! Reads the cross-section of a fillet between two flat sets that are square to each other (#4405).

use crate::{
    steps::advanced_surfacing::{
        audit::collections::body_box,
        geometry_probe::{
            Point3, SAME_POINT_CM, distance, dot, edge_samples, eval_edge, feature_body,
        },
    },
    world::BddWorld,
};
use oblikovati_api::wire::EDGE_EVAL_CURVATURE;

/// Largest curvature, in 1/cm, of a section end that joins a flat set with equal curvature.
const FLAT_CURVATURE: f64 = 1e-3;

/// Largest distance, in cm, between a contact line and its place for a circular arc (0.01 mm).
const CONTACT_CM: f64 = 1e-3;

/// Two flat fillet sets. Each is the plane where the coordinate `.0` has the value `.1` in cm.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FilletSets {
    pub(crate) first: (usize, f64),
    pub(crate) second: (usize, f64),
}

/// Set A (z = 0) and set B (y = 0) that the steps make.
pub(crate) const MADE_SETS: FilletSets = FilletSets {
    first: (2, 0.0),
    second: (1, 0.0),
};

/// Set A (z = 0) and set B (x = 80 mm) of `two-sets-intersecting.opd`.
pub(super) const FIXTURE_SETS: FilletSets = FilletSets {
    first: (2, 0.0),
    second: (0, 8.0),
};

/// Distance in cm from `point` to a set.
fn gap_to((axis, at): (usize, f64), point: Point3) -> f64 {
    (point[axis] - at).abs()
}

impl FilletSets {
    /// The axis normal to the set that holds `point`, and the distance to the other set.
    fn contact(self, point: Point3) -> Option<(usize, f64)> {
        let gaps = [gap_to(self.first, point), gap_to(self.second, point)];
        match gaps.map(|gap| gap <= SAME_POINT_CM) {
            [true, false] => Some((self.first.0, gaps[1])),
            [false, true] => Some((self.second.0, gaps[0])),
            _ => None,
        }
    }

    /// True when a section goes from a place on one set to a place on the other set.
    fn joined_by(self, [start, end]: [Point3; 2]) -> bool {
        match (self.contact(start), self.contact(end)) {
            (Some((a, _)), Some((b, _))) => a != b,
            _ => false,
        }
    }
}

/// Indexes of the edges of the fillet `name` that are cross-sections between the two sets.
///
/// # Example
/// `let sections = section_edges(world, "SurfaceFillet1", MADE_SETS);`
pub(super) fn section_edges(world: &BddWorld, name: &str, sets: FilletSets) -> Vec<usize> {
    let count = feature_body(world, name).edge_keys.map_or(0, |k| k.len());
    let is_section = |index: &usize| {
        let ends = edge_samples(world, name, *index, 2);
        sets.joined_by([ends[0], ends[1]])
    };
    let sections: Vec<_> = (0..count).filter(is_section).collect();
    assert_eq!(sections.len(), 2, "{name}: expected a section at each end");
    sections
}

/// Curvatures in 1/cm of section `index` at `count` equal steps. The section must leave each
/// flat set in the plane of that set.
fn tangent_section_curvatures(
    world: &BddWorld,
    name: &str,
    sets: FilletSets,
    index: usize,
    count: usize,
) -> Vec<f64> {
    let [start, end] = eval_edge(world, name, index, EDGE_EVAL_CURVATURE, vec![]).param_range;
    let step = (end - start) / (count - 1) as f64;
    let params = (0..count).map(|i| start + step * i as f64).collect();
    let bend = eval_edge(world, name, index, EDGE_EVAL_CURVATURE, params);
    let places = edge_samples(world, name, index, count);
    let tangents = bend.tangents.unwrap_or_default();
    let tangents = tangents.as_chunks::<3>().0;
    for at in [0, count - 1] {
        let (normal, _) = sets.contact(places[at]).expect("a section end on a set");
        let tangent = tangents[at];
        let slant = tangent[normal].abs() / dot(tangent, tangent).sqrt();
        assert!(slant <= 1e-3, "{name} at {places:?}: tangent {tangent:?}");
    }
    let curvatures = bend.curvatures.unwrap_or_default();
    assert_eq!(curvatures.len(), count, "{name}, section {index}");
    curvatures
}

/// Both ends of each section leave the flat sets in their plane and without curvature.
///
/// # Example
/// `assert_curvature_continuous(world, "SurfaceFillet1", MADE_SETS);`
pub(super) fn assert_curvature_continuous(world: &BddWorld, name: &str, sets: FilletSets) {
    for index in section_edges(world, name, sets) {
        let curvatures = tangent_section_curvatures(world, name, sets, index, 2);
        assert!(
            curvatures.iter().all(|k| k.abs() <= FLAT_CURVATURE),
            "{name}, section {index}: expected no curvature at the flat sets, got {curvatures:?}"
        );
    }
}

/// Each section joins the flat sets that `sides` selects (set A, set B) without curvature.
///
/// # Example
/// `assert_curvature_of_sides(world, "SurfaceFillet1", MADE_SETS, [true, false]);`
pub(super) fn assert_curvature_of_sides(
    world: &BddWorld,
    name: &str,
    sets: FilletSets,
    sides: [bool; 2],
) {
    for index in section_edges(world, name, sets) {
        let curvatures = tangent_section_curvatures(world, name, sets, index, 2);
        let ends = edge_samples(world, name, index, 2);
        for (end, curvature) in ends.into_iter().zip(curvatures) {
            let (normal, _) = sets.contact(end).expect("a section end on a set");
            let is_selected = sides[usize::from(normal != sets.first.0)];
            assert!(
                !is_selected || curvature.abs() <= FLAT_CURVATURE,
                "{name}, section {index} at {end:?}: expected no curvature, got {curvature}"
            );
        }
    }
}

/// Each section is an arc of `radius` cm that touches each set at that distance from the other.
///
/// # Example
/// `assert_circular_sections(world, "SurfaceFillet1", MADE_SETS, 0.8);`
pub(crate) fn assert_circular_sections(
    world: &BddWorld,
    name: &str,
    sets: FilletSets,
    radius: f64,
) {
    for index in section_edges(world, name, sets) {
        let curvatures = tangent_section_curvatures(world, name, sets, index, 9);
        let round = |k: &f64| (k.abs() * radius - 1.0).abs() <= 1e-3;
        assert!(
            curvatures.iter().all(round),
            "{name}, section {index}: expected 1/{radius} per cm, got {curvatures:?}"
        );
        for end in edge_samples(world, name, index, 2) {
            let (_, reach) = sets.contact(end).expect("a section end on a set");
            let miss = (reach - radius).abs();
            assert!(miss <= CONTACT_CM, "{name}: contact at {end:?}");
        }
    }
}

/// The edges that the fillet `name` keeps on each set stay outside its contact lines, and each
/// set keeps edges other than its contact line.
///
/// # Example
/// `assert_trimmed_to_contacts(world, "SurfaceFillet1", MADE_SETS, 0.8);`
pub(super) fn assert_trimmed_to_contacts(
    world: &BddWorld,
    name: &str,
    sets: FilletSets,
    radius: f64,
) {
    let count = feature_body(world, name).edge_keys.map_or(0, |k| k.len());
    let edges: Vec<_> = (0..count)
        .map(|i| edge_samples(world, name, i, 5))
        .collect();
    for set in [sets.first, sets.second] {
        let other = if set == sets.first {
            sets.second
        } else {
            sets.first
        };
        let on_set = |edge: &&Vec<Point3>| edge.iter().all(|p| gap_to(set, *p) <= SAME_POINT_CM);
        let kept: Vec<_> = edges.iter().filter(on_set).collect();
        assert!(
            kept.len() >= 4,
            "{name}: expected a face on {set:?}, got {kept:?}"
        );
        let reach = kept.iter().copied().flatten().map(|p| gap_to(other, *p));
        let nearest = reach.fold(f64::MAX, f64::min);
        assert!(
            (nearest - radius).abs() <= CONTACT_CM,
            "{name}: the face on {set:?} starts {nearest} cm from the other set, expected {radius}"
        );
    }
}

/// The body of the fillet `name` has two edges on each contact line: the side of its own surface,
/// and the curve that the user can trim the set with.
///
/// # Example
/// `assert_contact_curves(world, "SurfaceFillet1", MADE_SETS, 0.8);`
pub(super) fn assert_contact_curves(world: &BddWorld, name: &str, sets: FilletSets, radius: f64) {
    let count = feature_body(world, name).edge_keys.map_or(0, |k| k.len());
    let edges: Vec<_> = (0..count)
        .map(|i| edge_samples(world, name, i, 5))
        .collect();
    for (set, other) in [(sets.first, sets.second), (sets.second, sets.first)] {
        let is_contact = |p: &Point3| {
            gap_to(set, *p) <= SAME_POINT_CM && (gap_to(other, *p) - radius).abs() <= CONTACT_CM
        };
        let found = edges.iter().filter(|edge| edge.iter().all(is_contact));
        let found = found.count();
        assert_eq!(found, 2, "{name}: edges on the contact line of {set:?}");
    }
}

/// Each set is still one complete square surface.
///
/// # Example
/// `assert_sets_untrimmed(world);`
pub(super) fn assert_sets_untrimmed(world: &BddWorld) {
    let squares = [("SetA", [10.0, 10.0, 0.0]), ("SetB", [10.0, 0.0, 10.0])];
    for (name, far) in squares {
        let body = feature_body(world, name);
        assert_eq!((body.faces, body.edges), (1, 4), "faces, edges of {name}");
        let [low, high] = body_box(world, name);
        assert!(
            distance(low, [0.0; 3]) <= CONTACT_CM && distance(high, far) <= CONTACT_CM,
            "{name}: expected the box to {far:?} cm, got {low:?}..{high:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_joins_the_two_sets_in_either_direction() {
        let (a, b) = ([5.0, 0.8, 0.0], [5.0, 0.0, 0.8]);
        assert!(MADE_SETS.joined_by([a, b]) && MADE_SETS.joined_by([b, a]));
        assert!(!MADE_SETS.joined_by([a, a]) && !MADE_SETS.joined_by([[0.0; 3], b]));
    }

    #[test]
    fn a_contact_gives_the_normal_and_the_reach() {
        assert_eq!(FIXTURE_SETS.contact([8.0, 3.0, 2.0]), Some((0, 2.0)));
        assert_eq!(FIXTURE_SETS.contact([7.0, 3.0, 0.0]), Some((2, 1.0)));
        assert_eq!(FIXTURE_SETS.contact([8.0, 3.0, 0.0]), None);
    }
}
