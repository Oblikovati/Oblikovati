// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the rail surface: contacts, order, and the distance from rails and curves (#4405).
use super::*;
use crate::vec3;

fn arch(x: f64, width: f64, height: f64) -> NurbsCurve3D {
    let poles = vec![[x, 0.0, 0.0], [x, width / 2.0, height], [x, width, 0.0]];
    NurbsCurve3D::from_bezier(poles).unwrap()
}

fn line(from: [f64; 3], to: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::line(from, to)
}

/// The largest distance between `curve` and the surface at a constant V.
fn gap_to_section(patch: &NurbsSurfacePatch, v: f64, curve: &NurbsCurve3D) -> f64 {
    let at = |step: i32| f64::from(step) / 20.0;
    let gaps = (0..=20).map(|step| vec3::dist(patch.eval(at(step), v), curve.eval(at(step))));
    gaps.fold(0.0, f64::max)
}

fn gap_to_rail(patch: &NurbsSurfacePatch, u: f64, rail: &NurbsCurve3D) -> f64 {
    let gap = |step: i32| {
        let point = patch.eval(u, f64::from(step) / 40.0);
        let near = (0..=2000).map(|at| vec3::dist(rail.eval(f64::from(at) / 2000.0), point));
        near.fold(f64::INFINITY, f64::min)
    };
    (0..=40).map(gap).fold(0.0, f64::max)
}

#[test]
fn a_curve_in_the_middle_of_the_rail_stays_in_its_place() {
    let rail = line([0.0; 3], [10.0, 0.0, 0.0]);
    let curve = arch(4.0, 3.0, 2.0);
    let patch = rail_surface(&curve, &rail, None).unwrap();
    assert!(gap_to_section(&patch, 0.4, &curve) < 1e-9);
    let [first, last] = [patch.eval(0.0, 0.0), patch.eval(0.0, 1.0)];
    assert!(
        first[0].abs() < 1e-9 && (last[0] - 10.0).abs() < 1e-9,
        "{first:?} {last:?}"
    );
}

#[test]
fn the_surface_goes_through_three_curves_and_follows_two_curved_rails() {
    let first = NurbsCurve3D::from_bezier(vec![[0.0; 3], [5.0, -1.0, 1.0], [10.0, 0.0, 0.0]]);
    let second =
        NurbsCurve3D::from_bezier(vec![[0.0, 4.0, 0.0], [5.0, 6.0, 1.0], [10.0, 4.0, 0.0]]);
    let (first, second) = (first.unwrap(), second.unwrap());
    let across = |t: f64, height: f64| {
        let (from, to) = (first.eval(t), second.eval(t));
        let mut top = vec3::lerp(from, to, 0.5);
        top[2] += height;
        NurbsCurve3D::from_bezier(vec![from, top, to]).unwrap()
    };
    let curves = [across(0.1, 1.0), across(0.45, 3.0), across(0.9, 2.0)];
    let patch = rail_surface_multi(&curves, &first, Some(&second), &RailOptions::default());
    let patch = patch.unwrap();
    for (curve, v) in curves.iter().zip([0.0, 0.4375, 1.0]) {
        assert!(gap_to_section(&patch, v, curve) < 2e-3, "{v}");
    }
    assert!(gap_to_rail(&patch, 0.0, &first) < 2e-3);
    assert!(gap_to_rail(&patch, 1.0, &second) < 2e-3);
}

#[test]
fn a_second_rail_and_a_curve_with_another_direction_give_the_same_surface() {
    let first = line([0.0; 3], [10.0, 0.0, 0.0]);
    let second = line([10.0, 6.0, 0.0], [0.0, 3.0, 0.0]);
    let start = arch(0.0, 3.0, 2.0);
    let end = crate::surfacing::curve_tools::reverse_curve(&arch(10.0, 6.0, 2.0));
    let options = RailOptions::default();
    let patch = rail_surface_multi(&[start.clone(), end], &first, Some(&second), &options);
    let patch = patch.unwrap();
    assert!(gap_to_section(&patch, 0.0, &start) < 1e-9);
    assert!(gap_to_section(&patch, 1.0, &arch(10.0, 6.0, 2.0)) < 1e-9);
}

#[test]
fn curves_from_the_end_to_the_start_are_in_order_and_mixed_curves_are_not() {
    let rail = line([0.0; 3], [10.0, 0.0, 0.0]);
    let curves = [
        arch(9.0, 3.0, 1.0),
        arch(5.0, 3.0, 1.0),
        arch(1.0, 3.0, 1.0),
    ];
    let options = RailOptions::default();
    let patch = rail_surface_multi(&curves, &rail, None, &options).unwrap();
    assert!(gap_to_section(&patch, 0.0, &curves[0]) < 1e-9);
    let [far, middle, near] = curves;
    let mixed = rail_surface_multi(&[near, far, middle], &rail, None, &options);
    let cause = mixed.unwrap_err().to_string();
    assert!(cause.contains("curve 3 must come after curve 2"), "{cause}");
}

#[test]
fn a_curve_that_does_not_touch_each_rail_is_refused() {
    let first = line([0.0; 3], [10.0, 0.0, 0.0]);
    let second = line([0.0, 3.5, 0.0], [10.0, 3.5, 0.0]);
    let cause = rail_surface(&arch(0.0, 3.0, 1.0), &first, Some(&second)).unwrap_err();
    let cause = cause.to_string();
    assert!(
        cause.contains("second rail must intersect: the gap is 0.5000 cm"),
        "{cause}"
    );
}

#[test]
fn the_degree_across_the_rails_can_rise_without_a_change_of_shape() {
    let rail = line([0.0; 3], [10.0, 0.0, 0.0]);
    let curve = arch(0.0, 3.0, 2.0);
    let options = RailOptions {
        fewest_degree: 5,
        fewest_spans: 4,
        ..Default::default()
    };
    let patch = rail_surface_multi(std::slice::from_ref(&curve), &rail, None, &options).unwrap();
    assert_eq!((patch.u_degree, patch.poles_v()), (5, 7));
    assert!(gap_to_section(&patch, 0.0, &curve) < 1e-9);
}
