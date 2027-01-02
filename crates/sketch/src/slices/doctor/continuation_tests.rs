// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const CORNERS: [[f64; 2]; 4] = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];

/// A rectangle with the points 1 to 4 and the lines 11 to 14.
fn rectangle() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (number, at) in (1..).zip(CORNERS) {
        sketch
            .add_defining_point(SketchEntityId(number), at)
            .unwrap();
    }
    for number in 1..=4 {
        add_line(&mut sketch, 10 + number, [number, number % 4 + 1]);
    }
    sketch
}

fn add_line(sketch: &mut Sketch2D, id: u64, ends: [u64; 2]) {
    let line = sketch.add_line(SketchEntityId(id), ends.map(SketchEntityId));
    line.unwrap();
}

fn chain(sketch: &Sketch2D, seed: u64) -> Vec<u64> {
    let mut chain = sketch.connected_curves(SketchEntityId(seed));
    chain.sort();
    chain.into_iter().map(|id| id.0).collect()
}

#[test]
fn a_closed_boundary_is_one_chain_from_each_of_its_lines() {
    let sketch = rectangle();
    for seed in 11..=14 {
        assert_eq!(chain(&sketch, seed), [11, 12, 13, 14], "from {seed}");
    }
    assert_eq!(sketch.connected_curves(SketchEntityId(12))[0].0, 12);
}

#[test]
fn separate_ends_at_one_position_continue_a_chain() {
    let mut sketch = rectangle();
    for (id, at) in [
        (21, [9.0, 0.0]),
        (22, [9.0, 1.0]),
        (23, [9.0, 1.0]),
        (24, [8.0, 1.0]),
    ] {
        sketch.add_defining_point(SketchEntityId(id), at).unwrap();
    }
    add_line(&mut sketch, 31, [21, 22]);
    add_line(&mut sketch, 32, [23, 24]);
    assert_eq!(chain(&sketch, 31), [31, 32]);
}

#[test]
fn a_chain_stops_where_three_curves_meet() {
    let mut sketch = rectangle();
    add_line(&mut sketch, 15, [1, 3]);
    assert_eq!(chain(&sketch, 11), [11, 12]);
    assert_eq!(chain(&sketch, 15), [15]);
}

#[test]
fn a_curve_that_bounds_nothing_stays_alone() {
    let mut sketch = rectangle();
    let line = [SketchEntityId(11)];
    sketch.set_curve_construction(&line, true).unwrap();
    assert_eq!(chain(&sketch, 11), [11]);
    assert_eq!(chain(&sketch, 13), [12, 13, 14]);
    assert_eq!(chain(&sketch, 99), [99]);
}
