// SPDX-License-Identifier: GPL-2.0-only
use super::{super::locator_geometry::edge_place, *};
use crate::{
    feature::non_parametric_base::{BsplineCurveModel, BsplinePoint3},
    kernel::transient_brep::build_nurbs_edge,
};

fn curve(degree: i32, poles: &[Vec3], knots: &[f64]) -> Shape {
    let poles = poles.iter().map(|&[x, y, z]| BsplinePoint3 { x, y, z });
    let model = BsplineCurveModel {
        degree,
        poles: poles.collect(),
        weights: None,
        knots: knots.to_vec(),
        periodic: false,
    };
    Shape::from(build_nurbs_edge(&model).unwrap())
}

fn line(from: Vec3, to: Vec3) -> Shape {
    curve(1, &[from, to], &[0.0, 0.0, 1.0, 1.0])
}

fn near(shape: &Shape) -> DeviationTarget {
    DeviationTarget::shape(shape).unwrap()
}

const ALL: [f64; 2] = [0.0, 1.0];

/// A line of 100 mm with a peak of 1.2 mm that is 0.03 mm wide.
fn peaked_line() -> Shape {
    let (at, wide) = (3.337, 0.001);
    let knots = [-1.0, -0.2, 0.9, 1.6].map(|step| (at + step * wide) / 10.0);
    // The place of each pole on the line is the mean of its inner knots.
    let mut poles = vec![[0.0; 3]];
    let inner = [&[0.0][..], &knots, &[1.0]].concat();
    poles.extend(
        inner
            .windows(2)
            .map(|ends| [5.0 * (ends[0] + ends[1]), 0.0, 0.0]),
    );
    poles.push([10.0, 0.0, 0.0]);
    poles[3][1] = 0.12;
    curve(2, &poles, &[&[0.0; 3][..], &knots, &[1.0; 3]].concat())
}

#[test]
fn a_narrow_peak_between_the_samples_is_found() {
    let target = line([0.0; 3], [10.0, 0.0, 0.0]);
    let peaked = peaked_line();
    let height = |part: f64| edge_place(&peaked, part).unwrap()[1];
    let even = (0..=1000).map(|index| height(f64::from(index) / 1000.0));
    assert!(
        even.fold(0.0, f64::max) < 1e-9,
        "1000 even samples miss the peak"
    );
    let around = (0..=20_000).map(|index| height(0.3335 + 4e-4 * f64::from(index) / 20_000.0));
    let highest = around.fold(0.0, f64::max);
    let found = deviation_range(&peaked, ALL, &near(&target)).unwrap();
    let error = highest - found.most.distance;
    assert!(
        highest > 0.08 && error.abs() <= found.tolerance + 1e-9,
        "{error}"
    );
    assert!(found.tolerance <= ENOUGH_CM, "{}", found.tolerance);
}

#[test]
fn two_lines_have_their_limits_at_the_ends() {
    let from = line([0.0; 3], [10.0, 0.0, 0.0]);
    let to = line([0.0; 3], [10.0, 0.2, 0.0]);
    let found = deviation_range(&from, ALL, &near(&to)).unwrap();
    let far = 0.2 * 10.0 / 10.0_f64.hypot(0.2);
    assert!(found.least.distance < 1e-9 && (found.most.distance - far).abs() < 1e-9);
    assert!((found.mean - far / 2.0).abs() < 1e-4, "{}", found.mean);
    assert!(found.tolerance <= ENOUGH_CM);
    let part = deviation_range(&from, [0.25, 0.75], &near(&to)).unwrap();
    assert!((part.least.distance - far * 0.25).abs() < 1e-6);
    assert!((part.most.distance - far * 0.75).abs() < 1e-6);
}

#[test]
fn a_plane_gives_a_negative_distance_on_its_other_side() {
    let across = line([0.0, 0.0, -1.0], [4.0, 0.0, 3.0]);
    let plane = DeviationTarget::Plane([[0.0; 3], [0.0, 0.0, 1.0]]);
    let found = deviation_range(&across, ALL, &plane).unwrap();
    assert_eq!((found.least.distance, found.most.distance), (-1.0, 3.0));
    assert!((found.mean - 1.0).abs() < 1e-9 && found.tolerance <= 1e-12);
}

#[test]
fn an_equal_distance_to_a_line_does_not_need_all_samples() {
    let [from, to] = [0.0, 1.0].map(|y| line([0.0, y, 0.0], [10.0, y, 0.0]));
    let found = deviation_range(&from, ALL, &near(&to)).unwrap();
    assert!((found.least.distance - 1.0).abs() < 1e-9 && (found.most.distance - 1.0).abs() < 1e-9);
    assert!(found.tolerance <= ENOUGH_CM, "{}", found.tolerance);
}

/// No piece of an offset of a bent curve can close before the last sample.
#[test]
fn a_search_that_stops_at_the_sample_limit_tells_its_error() {
    let bend = |size: f64| {
        let poles = [[size, 0.0, 0.0], [size, size, 0.0], [0.0, size, 0.0]];
        curve(2, &poles, &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0])
    };
    let started = std::time::Instant::now();
    let found = deviation_range(&bend(5.0), ALL, &near(&bend(6.0))).unwrap();
    println!("sample limit: {:?}", started.elapsed());
    assert!(
        found.tolerance > ENOUGH_CM && found.tolerance < 0.02,
        "{}",
        found.tolerance
    );
}

/// From above, the two lines are 3 cm apart, and in space they are 5 cm apart.
#[test]
fn a_view_from_above_does_not_count_the_height() {
    let from = line([0.0; 3], [10.0, 0.0, 0.0]);
    let to = line([0.0, 3.0, 4.0], [10.0, 3.0, 4.0]);
    let seen = DeviationTarget::seen_edge(&to, [0.0, 0.0, -1.0]).unwrap();
    let [flat, space] = [seen, near(&to)].map(|to| deviation_range(&from, ALL, &to).unwrap());
    assert!((flat.most.distance - 3.0).abs() < 1e-9 && (space.most.distance - 5.0).abs() < 1e-9);
    assert!((flat.most.foot[2] - 4.0).abs() < 1e-9, "{:?}", flat.most);
}
