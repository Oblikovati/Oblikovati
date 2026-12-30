// SPDX-License-Identifier: GPL-2.0-only
//! The size and the shape of the triangles of a refined patch (#4405).

use super::*;

/// A square with a side of 4 and `count` equal edges along each side.
fn square(count: usize) -> FlatPatch {
    let corners = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let place = |at: usize| {
        let [from, to] = [at / count, at / count + 1].map(|side| corners[side % 4]);
        let share = (at % count) as f64 / count as f64;
        [0, 1].map(|axis: usize| from[axis] + (to[axis] - from[axis]) * share)
    };
    let border: Vec<_> = (0..4 * count).map(place).collect();
    let region = oblikovati_foundation::PlanarRegion::new(border.clone(), Vec::new());
    FlatPatch::new(border, region.triangles().expect("a square"))
}

fn area(patch: &FlatPatch, triangle: [usize; 3]) -> f64 {
    let [a, b, c] = triangle.map(|at| patch.points[at]);
    ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.0
}

#[test]
fn a_refined_patch_covers_the_same_area_with_short_inner_edges() {
    let mut patch = square(4);
    patch.refine();
    let areas: Vec<f64> = patch.triangles.iter().map(|t| area(&patch, *t)).collect();
    assert!(areas.iter().all(|part| *part > 0.0), "{areas:?}");
    assert!((areas.iter().sum::<f64>() - 16.0).abs() < 1e-9);
    let longest = patch
        .inner_edges()
        .into_keys()
        .map(|edge| patch.length(edge));
    assert!(longest.fold(0.0, f64::max) <= LONGEST_EDGE);
}

#[test]
fn a_patch_with_long_border_edges_gets_no_points() {
    let mut patch = square(1);
    patch.refine();
    assert_eq!((patch.points.len(), patch.triangles.len()), (4, 2));
}

#[test]
fn a_border_with_long_and_short_edges_gets_a_limited_number_of_points() {
    let border = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 0.1], [5.0, 4.0], [0.0, 0.1]];
    let region = oblikovati_foundation::PlanarRegion::new(border.clone(), Vec::new());
    let mut patch = FlatPatch::new(border, region.triangles().expect("a region"));
    patch.refine();
    assert!(patch.points.len() < 100, "{} points", patch.points.len());
}

#[test]
fn an_edge_with_flat_angles_at_its_sides_is_turned() {
    let border = vec![[0.0, 0.0], [2.0, -0.2], [4.0, 0.0], [2.0, 0.2]];
    let mut patch = FlatPatch::new(border, vec![[0, 2, 3], [0, 1, 2]]);
    patch.make_delaunay();
    assert!(patch.inner_edges().contains_key(&(1, 3)));
}
