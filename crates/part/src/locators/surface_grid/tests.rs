// SPDX-License-Identifier: GPL-2.0-only
use super::*;

impl GridPlace for Vec3 {
    fn at(&self) -> Vec3 {
        *self
    }
}

#[test]
fn the_sides_divide_and_the_triangles_stay_joined() {
    let corners = [[0.0; 3], [4.0, 0.0, 0.0], [4.0, 2.0, 0.0], [0.0, 2.0, 0.0]];
    let start = [[0, 1, 2], [0, 2, 3]].map(|it| it.map(|index: usize| corners[index]));
    let grid = SurfaceGrid::new(&start, |at| Ok(*at), |a, b| dist(*a, *b) > 1.0).unwrap();
    let mut uses = HashMap::new();
    for triangle in &grid.triangles {
        for first in 0..3 {
            *uses.entry(ordered(side(triangle, first))).or_insert(0) += 1;
        }
    }
    for ([a, b], count) in uses {
        let ends = [grid.places[a], grid.places[b]];
        assert!(dist(ends[0], ends[1]) <= 1.0);
        let is_border = [(0, 0.0), (0, 4.0), (1, 0.0), (1, 2.0)];
        let is_border = is_border
            .iter()
            .any(|(axis, at)| ends.iter().all(|end| end[*axis] == *at));
        assert_eq!(count, if is_border { 1 } else { 2 }, "{ends:?}");
    }
}

/// A map with many places is not coarse when each of its sides is short.
#[test]
fn only_a_map_that_stops_too_early_is_coarse() {
    let start = [[[0.0; 3], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0]]];
    let divided = |limit: f64| {
        let is_long = |a: &Vec3, b: &Vec3| dist(*a, *b) > limit;
        SurfaceGrid::new(&start, |at| Ok(*at), is_long).unwrap()
    };
    assert!(!divided(0.1).is_coarse);
    let stopped = divided(0.001);
    assert!(stopped.is_coarse && stopped.places.len() >= MOST_PLACES);
    assert!(stopped.places.len() < 5 * MOST_PLACES);
}
