// SPDX-License-Identifier: GPL-2.0-only
//! The forms of a bridge between its sides (#4405).
use super::*;

const PLACES: [Vector; 2] = [[1.0, 0.0, 0.0], [1.0, 0.0, 6.0]];
const RAIL: Rail = Rail {
    ends: [0, 1],
    places: PLACES,
};

fn curve(points: &[Vector]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(points.len() - 1, points.to_vec(), None).unwrap()
}

fn assert_near(at: Vector, expected: Vector) {
    assert!(
        vec3::dist(at, expected) < 1e-6,
        "{at:?}, expected {expected:?}"
    );
}

#[test]
fn a_straight_rail_and_a_blend_go_through_both_ends() {
    let level = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];
    for form in [RailForm::Straight, RailForm::Blend(vec![level])] {
        assert_near(form.point((0, &RAIL), 0.0), PLACES[0]);
        assert_near(form.point((0, &RAIL), 1.0), PLACES[1]);
    }
    assert_near(RailForm::Straight.point((0, &RAIL), 0.5), [1.0, 0.0, 3.0]);
    // Half of a circle has its top at the radius.
    let blend = RailForm::Blend(vec![level]);
    assert_near(blend.point((0, &RAIL), 0.5), [4.0, 0.0, 3.0]);
}

/// The path is beside the line between the two centers, and it goes in the other direction.
#[test]
fn a_rail_follows_its_path_from_the_nearest_end() {
    let path = curve(&[[0.0, 0.0, 6.0], [0.0, 4.0, 4.0], [0.0, 4.0, 2.0], [0.0; 3]]);
    let form = RailForm::Along(PathFrames::new(&path, 2, [[0.0; 3], [0.0, 0.0, 6.0]]).unwrap());
    assert_near(form.point((0, &RAIL), 0.0), PLACES[0]);
    assert_near(form.point((0, &RAIL), 1.0), PLACES[1]);
    // The path is in the plane X = 0, thus the distance to this plane stays.
    assert_near(form.point((0, &RAIL), 0.5), [1.0, 3.0, 3.0]);
}

#[test]
fn a_path_without_length_is_refused() {
    let path = curve(&[[1.0; 3], [1.0; 3]]);
    let made = PathFrames::new(&path, 2, [[0.0; 3]; 2]);
    assert!(made.err().unwrap().to_string().contains("no direction"));
}
