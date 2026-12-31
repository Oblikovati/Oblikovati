// SPDX-License-Identifier: GPL-2.0-only
//! The place of a copy of an object (#4405).
use super::*;
use crate::{
    surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane_with_options},
    vec3,
};

/// A flat patch at y = 3 cm with its normal along +Y.
fn patch() -> BrepBodyModel {
    let [x, z] = [AXES[0], AXES[2]];
    let plane = primitive_plane_with_options([1.0, 3.0, 0.0], z, x, 4.0, 2.0, None, None);
    plane.unwrap().to_brep_body_model()
}

fn surface(body: &BrepBodyModel) -> NurbsSurfacePatch {
    NurbsSurfacePatch::from_bspline_surface_model(body.faces[0].surface.bspline.as_ref().unwrap())
        .unwrap()
}

/// The middle of the patch and its normal.
fn middle(body: &BrepBodyModel) -> ([f64; 3], [f64; 3]) {
    let surface = surface(body);
    let at = |u: f64, v: f64| surface.eval(u, v);
    let (u, v) = (
        vec3::sub(at(0.75, 0.5), at(0.25, 0.5)),
        vec3::sub(at(0.5, 0.75), at(0.5, 0.25)),
    );
    let normal = vec3::normalize(vec3::cross(u, v), 1e-9).unwrap();
    (at(0.5, 0.5), normal)
}

fn assert_middle(body: &BrepBodyModel, expected: ([f64; 3], [f64; 3])) {
    let found = middle(body);
    let gap = vec3::dist(found.0, expected.0).max(vec3::dist(found.1, expected.1));
    assert!(gap < 1e-12, "{found:?} != {expected:?}"); // tol:display
}

#[test]
fn the_default_place_gives_the_same_body() {
    assert_eq!(ObjectPlacement::default().place(&patch()), Ok(patch()));
}

#[test]
fn each_copy_goes_one_step_farther() {
    let step = ObjectPlacement {
        translation: [1.0, 0.0, -2.0],
        rotation: [0.0, 0.0, 30.0],
        scale: [2.0, 1.0, 0.5],
        mirror: None,
    };
    let third = step.times(3);
    assert_eq!(third.translation, [3.0, 0.0, -6.0]);
    assert_eq!(third.rotation, [0.0, 0.0, 90.0]);
    assert_eq!(third.scale, [8.0, 1.0, 0.125]);
    assert_eq!(step.times(1), step);
}

#[test]
fn the_scale_comes_before_the_rotation_and_the_translation() {
    let (from, normal) = middle(&patch());
    assert_middle(&patch(), (from, [0.0, 1.0, 0.0]));
    assert_eq!(normal, [0.0, 1.0, 0.0]);
    let place = ObjectPlacement {
        translation: [0.0, 0.0, 5.0],
        rotation: [0.0, 0.0, 90.0],
        scale: [1.0, 2.0, 1.0],
        mirror: None,
    };
    let expected = [-2.0 * from[1], from[0], from[2] + 5.0];
    assert_middle(
        &place.place(&patch()).unwrap(),
        (expected, [-1.0, 0.0, 0.0]),
    );
}

#[test]
fn a_mirror_keeps_the_normals_outside_only_with_a_change_of_uv() {
    let (from, _) = middle(&patch());
    let image = [from[0], -from[1], from[2]];
    for (normals, y) in [
        (None, 1.0),
        (Some(UvChange::ReverseU), -1.0),
        (Some(UvChange::ReverseV), -1.0),
        (Some(UvChange::SwapUv), -1.0),
    ] {
        let plane = SymmetryPlane::new([0.0; 3], AXES[1]).unwrap();
        let place = ObjectPlacement {
            mirror: Some(ObjectMirror { plane, normals }),
            ..Default::default()
        };
        assert_middle(&place.place(&patch()).unwrap(), (image, [0.0, y, 0.0]));
    }
}

#[test]
fn a_scale_of_zero_is_refused() {
    let place = ObjectPlacement {
        scale: [1.0, 0.0, 1.0],
        ..Default::default()
    };
    let cause = place.place(&patch()).unwrap_err();
    assert!(cause.contains("[1.0, 0.0, 1.0]"), "{cause}");
}
