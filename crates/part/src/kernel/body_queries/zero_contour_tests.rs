// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeFace;

/// The square from -3 to 3 on the plane XY.
fn square() -> FaceRegion {
    let up = Direction3::new(0.0, 0.0, 1.0).unwrap();
    let plane = Plane3::new(Point3::new(0.0, 0.0, 0.0), up).unwrap();
    let face = BRepBuilderAPIMakeFace::from_plane_bounds(plane, (-3.0, 3.0, -3.0, 3.0)).unwrap();
    let shape: Shape = face.face().unwrap().into();
    FaceRegion::new(&shape).unwrap()
}

fn traced(value: impl Fn(f64, f64) -> Option<f64>) -> Vec<Vec<Uv>> {
    zero_contours(&square(), 16, &|[u, v]| Ok(value(u, v))).unwrap()
}

#[test]
fn each_place_of_a_closed_curve_is_exact() {
    let paths = traced(|u, v| Some(u.hypot(v) - 2.0));
    let [circle] = &paths[..] else {
        panic!("expected one curve, got {}", paths.len());
    };
    assert_eq!(circle.first(), circle.last(), "the curve is closed");
    assert!(circle.len() > 16);
    let errors = circle.iter().map(|at| (at[0].hypot(at[1]) - 2.0).abs());
    assert!(errors.fold(0.0, f64::max) < 1e-9);
}

#[test]
fn a_side_of_the_range_is_a_curve() {
    let paths = traced(|u, _| Some(u - 3.0));
    assert_eq!(paths.len(), 1);
    assert!(paths[0].iter().all(|at| at[0] == 3.0));
}

#[test]
fn two_curves_stay_apart() {
    let paths = traced(|u, _| Some(u * u - 1.0));
    assert_eq!(paths.len(), 2);
    for path in paths {
        assert_eq!(path.len(), 17);
        assert!(path.iter().all(|at| (at[0].abs() - 1.0).abs() < 1e-9));
    }
}

#[test]
fn a_jump_of_the_value_and_a_place_without_a_value_are_no_curve() {
    assert!(traced(|u, _| Some(if u > 0.1 { 1.0 } else { -1.0 })).is_empty());
    assert!(traced(|_, _| None).is_empty());
    assert!(traced(|_, _| Some(1.0)).is_empty());
    assert!(traced(|u, v| Some(1e-15 * (37.0 * u * v).sin())).is_empty());
}

#[test]
fn a_curve_on_the_middle_of_the_surface_is_one_curve() {
    // The rounding errors of a symmetric surface change the sign along its middle.
    let paths = traced(|u, v| Some(v + 1e-16 * (1e3 * u).sin()));
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].len(), 17);
}
