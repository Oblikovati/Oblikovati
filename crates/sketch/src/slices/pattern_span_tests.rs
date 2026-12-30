// SPDX-License-Identifier: GPL-2.0-only
use super::super::test_pattern_support::sketch;
use super::*;
use crate::sketch::SketchEntityId;
use std::f64::consts::PI;

fn half_turn(symmetric: bool) -> SketchDimensionLabel {
    let mut sketch = sketch();
    let pattern = SketchCircularPatternDefinition {
        seed: vec![SketchEntityId(7)],
        center: [0.0; 2],
        count: 3,
        sweep_radians: PI,
        suppressed: Default::default(),
        count_value: None,
        fitted: true,
        reverse: false,
        symmetric,
        boundary: None,
    };
    let mut last = 100;
    let mut reserve = || {
        last += 1;
        Ok(SketchEntityId(last))
    };
    let added = sketch.add_pattern(SketchEntityId(100), pattern, &mut reserve);
    added.unwrap();
    SketchToolSlice::pattern_labels(&sketch).remove(0)
}

fn is_at(place: [f64; 3], [x, y]: [f64; 2]) -> bool {
    (place[0] - x).hypot(place[1] - y) < 1.0e-9
}

#[test]
fn the_label_of_a_half_turn_is_between_the_seed_and_the_last_copy() {
    let label = half_turn(false);
    assert_eq!((label.text.as_str(), label.unit.as_str()), ("180", "deg"));
    assert!(is_at(label.at, [0.0, 2.4]), "{:?}", label.at);
    let [from, to] = label.line.expect("a line");
    assert!(is_at(from, [2.4, 0.0]) && is_at(to, [-2.4, 0.0]));
}

#[test]
fn the_label_of_a_symmetric_pattern_is_at_its_seed() {
    let label = half_turn(true);
    assert!(is_at(label.at, [2.4, 0.0]), "{:?}", label.at);
}

#[test]
fn an_angle_has_at_most_two_decimals() {
    assert_eq!(degrees_text(PI / 7.0), "25.71");
    assert_eq!(degrees_text(2.0 * PI), "360");
}

fn grid(fitted: bool) -> Vec<SketchDimensionLabel> {
    let mut sketch = sketch();
    let direction = |vector, spacing| SketchPatternDirection {
        vector,
        count: 3.0,
        spacing,
        reverse: false,
        symmetric: false,
        parameter: None,
    };
    let pattern = SketchRectangularPatternDefinition {
        seed: vec![SketchEntityId(7)],
        directions: vec![direction([1.0, 0.0], 1.0), direction([0.0, 1.0], 0.5)],
        fitted,
        suppressed: Default::default(),
        boundary: None,
    };
    let mut last = 100;
    let mut reserve = || {
        last += 1;
        Ok(SketchEntityId(last))
    };
    let added = sketch.add_pattern(SketchEntityId(100), pattern, &mut reserve);
    added.unwrap();
    SketchToolSlice::pattern_labels(&sketch)
}

#[test]
fn a_grid_shows_its_two_distances_on_the_side_without_copies() {
    for fitted in [false, true] {
        let labels = grid(fitted);
        let texts: Vec<_> = labels
            .iter()
            .map(|it| (&it.text[..], &it.unit[..]))
            .collect();
        assert_eq!(texts, [("10", "mm"), ("5", "mm")]);
        assert!(is_at(labels[0].at, [4.5, -0.4]), "{:?}", labels[0].at);
        assert!(is_at(labels[1].at, [3.8, 0.25]), "{:?}", labels[1].at);
    }
}
