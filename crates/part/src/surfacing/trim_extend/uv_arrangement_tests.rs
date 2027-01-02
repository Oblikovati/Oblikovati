// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const SQUARE: [Place; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

fn open(places: &[Place]) -> UvCut {
    UvCut {
        places: places.to_vec(),
        is_closed: false,
    }
}

fn closed(places: &[Place]) -> UvCut {
    UvCut {
        places: places.to_vec(),
        is_closed: true,
    }
}

/// A counter-clockwise square around the middle of the surface.
fn ring(half: f64) -> Vec<Place> {
    let (low, high) = (0.5 - half, 0.5 + half);
    vec![[low, low], [high, low], [high, high], [low, high]]
}

fn area(outlines: &[UvRegion]) -> f64 {
    let polygons = outlines
        .iter()
        .flat_map(|outline| std::iter::once(&outline.outer).chain(&outline.holes));
    polygons.map(|polygon| signed_area_2d(polygon)).sum()
}

fn assert_area(arrangement: &UvArrangement, group: &RegionSet, expected: f64) {
    let read = area(&arrangement.outlines(group));
    assert!((read - expected).abs() < 1e-9, "{read} != {expected}");
}

fn at(arrangement: &UvArrangement, places: &[Place]) -> RegionSet {
    let found = places.iter().map(|place| arrangement.region_at(*place));
    found.map(|region| region.expect("a region")).collect()
}

#[test]
fn two_lines_that_cross_make_four_regions_that_join_without_a_seam() {
    let cuts = [
        open(&[[0.25, 0.0], [0.25, 1.0]]),
        open(&[[0.0, 0.5], [1.0, 0.5]]),
    ];
    let made = UvArrangement::new(&[SQUARE.to_vec()], &cuts);
    assert_eq!(made.regions().len(), 4);
    assert_eq!(made.dividing_cuts(), BTreeSet::from([0, 1]));
    let corner = at(&made, &[[0.1, 0.1]]);
    assert_area(&made, &corner, 0.125);
    let rest = made.regions() - &corner;
    assert_area(&made, &rest, 0.875);
    assert_eq!(made.outlines(&rest).len(), 1);
}

#[test]
fn the_smallest_region_wins_when_one_line_is_inside_another() {
    let cuts = [closed(&ring(0.4)), closed(&ring(0.1))];
    let made = UvArrangement::new(&[SQUARE.to_vec()], &cuts);
    assert_eq!(made.regions().len(), 3);
    assert_area(&made, &at(&made, &[[0.5, 0.5]]), 0.04);
    assert_area(&made, &at(&made, &[[0.2, 0.2]]), 0.6);
    let outside = at(&made, &[[0.05, 0.5], [0.5, 0.5]]);
    assert_area(&made, &outside, 0.4);
}

#[test]
fn a_line_through_a_hole_divides_the_surface_around_it() {
    let hole: Vec<Place> = ring(0.2).into_iter().rev().collect();
    let cut = open(&[[0.5, 0.0], [0.5, 1.0]]);
    let made = UvArrangement::new(&[SQUARE.to_vec(), hole], &[cut]);
    assert_eq!(made.regions().len(), 2);
    assert_eq!(made.region_at([0.45, 0.5]), None);
    assert_area(&made, &at(&made, &[[0.1, 0.1]]), 0.42);
    assert_area(&made, made.regions(), 0.84);
    assert_eq!(made.outlines(made.regions())[0].holes.len(), 1);
}

#[test]
fn a_line_that_stops_inside_the_surface_divides_nothing() {
    let made = UvArrangement::new(&[SQUARE.to_vec()], &[open(&[[0.5, 0.0], [0.5, 0.7]])]);
    assert_eq!(made.regions().len(), 1);
    assert!(made.dividing_cuts().is_empty());
}

#[test]
fn two_lines_can_close_one_region_together() {
    let cuts = [
        open(&[[0.5, 0.0], [0.5, 0.7]]),
        open(&[[0.0, 0.6], [0.6, 0.6]]),
    ];
    let made = UvArrangement::new(&[SQUARE.to_vec()], &cuts);
    assert_eq!(made.dividing_cuts(), BTreeSet::from([0, 1]));
    assert_area(&made, &at(&made, &[[0.1, 0.1]]), 0.3);
}
