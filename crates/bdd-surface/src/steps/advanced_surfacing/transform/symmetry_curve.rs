// SPDX-License-Identifier: GPL-2.0-only
//! Symmetry Plane Align on one end of a free curve (#4405).

use super::symmetry_fillet::{PLANE_ALIGN, set_symmetry_plane};
use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::{self, set_open_choice},
            geometry_probe::{Point3, SAME_POINT_CM, distance, edge_poles, minus},
            shared::{create_cv_curve, list_model_features},
            tool_picks::{accept, begin, made, pick_edge_near},
        },
        expect,
    },
    world::BddWorld,
};

const CURVE: &str = "NearCurve";
/// The first part of the name that the application gives to the feature.
const FEATURE: &str = "SymmetryPlaneAlign";
/// The last point is 1 mm from the plane y = 0, and the curve is not square to the plane there.
const POINTS: [Point3; 4] = [
    [0.0, 6.0, 1.0],
    [1.0, 4.0, 0.5],
    [1.5, 2.0, 0.4],
    [2.5, 0.1, 0.0],
];

/// Make a free curve whose end is near the symmetry plane of the part.
///
/// # Example
/// `create_curve_near_plane(world);`
pub(crate) fn create_curve_near_plane(world: &mut BddWorld) {
    create_cv_curve(world, CURVE, &POINTS);
    set_symmetry_plane(world);
}

/// Align the end that is near the plane, which is the end of the parameter.
///
/// # Example
/// `align_near_end(world);`
pub(crate) fn align_near_end(world: &mut BddWorld) {
    begin(world, PLANE_ALIGN);
    pick_edge_near(world, "Curve", POINTS[2]);
    set_open_choice(world, "Curve End", "End");
    accept(world);
    let aligned = made(world);
    assert_end_is_aligned(world, &aligned);
}

/// The end has its place on the plane and is square to it, and the other end did not move.
fn assert_end_is_aligned(world: &BddWorld, aligned: &str) {
    let poles = edge_poles(world, aligned, 0);
    let [start, .., next, end] = poles[..] else {
        panic!("expected the CVs of a curve, got {poles:?}")
    };
    assert!(
        distance(start, POINTS[0]) < SAME_POINT_CM,
        "start {start:?}"
    );
    let expected = [POINTS[3][0], 0.0, POINTS[3][2]];
    assert!(distance(end, expected) < SAME_POINT_CM, "end {end:?}");
    let step = minus(next, end);
    let slope = step[0].hypot(step[2]) / step[1].abs();
    assert!(
        slope < 1e-6,
        "the curve leaves the plane with the slope {slope}"
    );
}

/// The Model Browser has the alignment after the curve, and it still makes the aligned curve.
///
/// # Example
/// `assert_alignment_in_history(world);`
pub(crate) fn assert_alignment_in_history(world: &BddWorld) {
    let names: Vec<String> = features(world);
    let [curve, alignment] = &names[..] else {
        panic!("expected a curve and its alignment, got {names:?}")
    };
    assert_eq!(curve, CURVE);
    assert!(alignment.starts_with(FEATURE), "{names:?}");
    assert_end_is_aligned(world, alignment);
}

fn features(world: &BddWorld) -> Vec<String> {
    let features = list_model_features(world).into_iter();
    features.map(|feature| feature.name).collect()
}

/// The Edit Feature panel of the alignment has the curve and the end that the user selected.
///
/// # Example
/// `assert_same_end(world);`
pub(crate) fn assert_same_end(world: &mut BddWorld) {
    let alignment = features(world).pop().expect("an alignment to edit");
    edit_panel::open(world, &alignment);
    expect::field_value(world, "Curve End", "End");
    edit_panel::close_with(world, "Cancel");
}
