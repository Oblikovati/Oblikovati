// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    features::{
        PartFeatureKind as Kind,
        spec::prelude::PanelValue,
        test_args_fixture::{chosen, fixture, selected, typed},
    },
    vec3::dist,
};

#[test]
fn the_sides_are_on_the_plane_of_the_axis() {
    let [width, height] = side_directions([2.0, 0.0, 0.0]).unwrap();
    assert!(dist(width, [0.0, 1.0, 0.0]) < 1e-12 && dist(height, [0.0, 0.0, 1.0]) < 1e-12);
    let [width, height] = side_directions([0.0, 0.0, 1.0]).unwrap();
    assert!(dist(width, [1.0, 0.0, 0.0]) < 1e-12 && dist(height, [0.0, 1.0, 0.0]) < 1e-12);
    assert!(side_directions([0.0; 3]).is_none());
}

/// Each corner of the lines that the panel makes.
fn corners(values: &[(&str, PanelValue)]) -> Vec<[f64; 3]> {
    let mut part = fixture();
    part.panel(Kind::KeypointCurve, values);
    let ids = part.doc.features().features().iter().map(|it| it.id());
    let ids: Vec<_> = ids.collect();
    ids.iter()
        .filter_map(|id| part.doc.curve_keypoints(*id).first().copied())
        .collect()
}

#[test]
fn two_corners_or_a_size_make_four_lines() {
    let expected = [
        [1.0, 1.0, 0.0],
        [-2.0, 1.0, 0.0],
        [-2.0, 3.0, 0.0],
        [1.0, 3.0, 0.0],
    ];
    let by_corners = [
        ("shape", chosen("Rectangle")),
        ("points", selected(["1,1,0", "-2,3,5"])),
    ];
    assert_eq!(corners(&by_corners), expected);
    let by_size = [
        ("shape", chosen("Rectangle")),
        ("points", selected(["1,1,0"])),
        ("width", typed("-30 mm")),
        ("height", typed("2 cm")),
    ];
    assert_eq!(corners(&by_size), expected);
}

#[test]
fn a_rectangle_without_a_height_is_refused() {
    let values = [
        ("shape", chosen("Rectangle")),
        ("points", selected(["1,1,0", "4,1,0"])),
    ];
    fixture().assert_panel_refused(Kind::KeypointCurve, &values, "must be non-zero");
}
