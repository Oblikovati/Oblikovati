// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn request(points: &[[f64; 3]], axis: [f64; 3]) -> AddSketch3DEntityArgs {
    AddSketch3DEntityArgs {
        points: Some(points.iter().map(|at| Some(at.to_vec())).collect()),
        axis: Some(axis.to_vec()),
        radius: "5 mm".into(),
        pitch: "10 mm".into(),
        revolutions: 2.0,
        ..Default::default()
    }
}

fn preview(points: &[[f64; 3]], axis: [f64; 3]) -> [Vec<[f64; 3]>; 2] {
    let sheet = ParameterSheet::new(Default::default());
    SpatialSketch::helix_preview(&sheet, &request(points, axis)).expect("helix")
}

#[test]
fn the_helix_goes_along_the_given_axis_and_starts_on_the_side_of_the_second_point() {
    let [curve, axis] = preview(&[[1.0, 0.0, 0.0], [3.0, 0.0, 4.0]], [1.0, 0.0, 0.0]);
    assert_eq!(axis, [[1.0, 0.0, 0.0], [3.0, 0.0, 0.0]]);
    assert_eq!(curve[0], [1.0, 0.0, 0.5]);
    let end = curve.last().expect("end");
    assert!((end[0] - 3.0).abs() < 1.0e-9 && (end[2] - 0.5).abs() < 1.0e-9); // tol:test
}

#[test]
fn a_second_point_on_the_axis_gives_the_usual_start() {
    let usual = preview(&[[0.0; 3]], [0.0, 0.0, 1.0]);
    assert_eq!(
        preview(&[[0.0; 3], [0.0, 0.0, 2.0]], [0.0, 0.0, 1.0]),
        usual
    );
}

#[test]
fn a_helix_without_a_radius_is_refused() {
    let mut bad = request(&[[0.0; 3]], [0.0, 0.0, 1.0]);
    bad.radius = "0 mm".into();
    let sheet = ParameterSheet::new(Default::default());
    assert!(SpatialSketch::helix_preview(&sheet, &bad).is_err());
}
