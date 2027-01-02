// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::non_parametric_base::{BsplineCurveModel, BsplinePoint3},
    kernel::transient_brep::build_nurbs_edge,
    tolerances::DIRECTION_TOL,
};
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Ellipse3};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeEdge;

fn spline(degree: usize, poles: &[Vec3]) -> Shape {
    let inner = poles.len() - degree;
    let knot = |index: usize| index.saturating_sub(degree).min(inner) as f64 / inner as f64;
    let points = poles.iter().map(|&[x, y, z]| BsplinePoint3 { x, y, z });
    let model = BsplineCurveModel {
        degree: degree as i32,
        poles: points.collect(),
        weights: None,
        knots: (0..=poles.len() + degree).map(knot).collect(),
        periodic: false,
    };
    Shape::from(build_nurbs_edge(&model).unwrap())
}

/// A wave of 100 mm with 20 crests that are not equally high.
fn wave() -> Shape {
    let height = |index: usize| match index % 2 {
        0 => -0.4,
        _ => 0.4 + 0.004 * (index as f64 * 1.7).sin(),
    };
    let pole = |index: usize| [10.0 * index as f64 / 40.0, height(index), 0.0];
    spline(3, &(0..=40).map(pole).collect::<Vec<_>>())
}

fn least_of_samples(edge: &Shape, target: Vec3, count: usize) -> f64 {
    let (curve, start, end) = edge_curve_and_range(edge).unwrap();
    let at = |index: usize| start + (end - start) * index as f64 / count as f64;
    let distances = (0..=count).map(|index| dist(value(&curve, at(index)).unwrap(), target));
    distances.fold(f64::INFINITY, f64::min)
}

/// A search from the best of 64 samples stopped at a different crest (#4405).
#[test]
fn the_nearest_crest_of_a_wave_is_found_between_the_samples() {
    let wave = wave();
    let mut largest_miss = 0.0_f64;
    for step in 0..=20 {
        let target = [0.5 * f64::from(step), 1.1, 0.3];
        let foot = nearest_on_edge(&wave, target).unwrap();
        let found = dist(foot.place, target);
        let dense = least_of_samples(&wave, target, 100_000);
        assert!((found - dense).abs() < 1e-7, "{found} is not {dense}");
        let (curve, ..) = edge_curve_and_range(&wave).unwrap();
        assert_eq!(value(&curve, foot.parameter).unwrap(), foot.place);
        largest_miss = largest_miss.max(least_of_samples(&wave, target, 64) - found);
    }
    assert!(
        largest_miss > 1e-3,
        "64 samples are sufficient: {largest_miss}"
    );
}

fn frame() -> Axis2 {
    let up = Direction3::new(0.0, 0.0, 1.0).unwrap();
    Axis2::new(Point3::new(1.0, 2.0, 3.0), up).unwrap()
}

#[test]
fn a_circle_gives_its_own_parameter_and_not_that_of_a_spline() {
    let circle = Circle3::new(frame(), 2.0).unwrap();
    let edge = BRepBuilderAPIMakeEdge::from_circ_params(circle, 0.5, 5.5).unwrap();
    let edge = Shape::from(edge.edge().unwrap());
    let (curve, ..) = edge_curve_and_range(&edge).unwrap();
    for angle in [0.7, 2.0, 3.3, 5.0] {
        let on = value(&curve, angle).unwrap();
        let away = [2.0 * on[0] - 1.0, 2.0 * on[1] - 2.0, 4.0];
        let foot = nearest_on_edge(&edge, away).unwrap();
        assert!((foot.parameter - angle).abs() < DIRECTION_TOL, "{foot:?}");
        assert!(dist(foot.place, on) < DIRECTION_TOL, "{foot:?}");
    }
    let center = nearest_on_edge(&edge, [1.0, 2.0, 3.0]).unwrap();
    assert!((dist(center.place, [1.0, 2.0, 3.0]) - 2.0).abs() < DIRECTION_TOL);
}

#[test]
fn an_ellipse_gives_the_place_that_is_square_to_the_point() {
    let ellipse = Ellipse3::new(frame(), 3.0, 1.0).unwrap();
    let edge = BRepBuilderAPIMakeEdge::from_elips(ellipse).unwrap();
    let edge = Shape::from(edge.edge().unwrap());
    let target = [2.0, 6.0, 3.0];
    let foot = nearest_on_edge(&edge, target).unwrap();
    let dense = least_of_samples(&edge, target, 100_000);
    assert!((dist(foot.place, target) - dense).abs() < 1e-7, "{foot:?}");
}

#[test]
fn a_point_past_the_end_of_a_line_gives_the_exact_end() {
    let line = spline(1, &[[0.0; 3], [4.0, 0.0, 0.0]]);
    let past = nearest_on_edge(&line, [5.0, 1.0, 0.0]).unwrap();
    assert_eq!((past.parameter, past.place), (1.0, [4.0, 0.0, 0.0]));
    let on = nearest_on_edge(&line, [1.0, 1.0, 0.0]).unwrap();
    assert!((on.parameter - 0.25).abs() < 1e-12 && dist(on.place, [1.0, 0.0, 0.0]) < 1e-12);
}
