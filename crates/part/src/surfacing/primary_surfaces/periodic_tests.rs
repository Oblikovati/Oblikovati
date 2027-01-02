// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::{
    NurbsCurve3D,
    primary_surfaces::{RevolveTurn, turned_surface},
};
use std::f64::consts::TAU;

fn full_turn(degree: usize) -> NurbsSurfacePatch {
    let turn = RevolveTurn {
        start_rad: 0.3,
        segments: 4,
        degree,
        pitch: 0.0,
        barrel: false,
        periodic: true,
    };
    let profile = NurbsCurve3D::line([2.0, 0.0, 0.0], [3.0, 0.0, 4.0]);
    turned_surface(&profile, ([0.0; 3], [0.0, 0.0, 1.0]), TAU, &turn).unwrap()
}

fn periodic(patch: &NurbsSurfacePatch) -> BsplineSurfaceModel {
    let body = patch.to_periodic_body_model();
    body.faces[0].surface.bspline.clone().unwrap()
}

#[test]
fn a_period_has_one_knot_for_each_row_of_poles() {
    for degree in [2, 3, 5] {
        let surface = periodic(&full_turn(degree));
        assert!(surface.periodic_u && !surface.periodic_v);
        assert_eq!(surface.poles_u as usize, 4 * degree);
        assert_eq!(surface.knots_u.len(), 5 * degree);
        assert_eq!(surface.outer_knots(), [0, 1]);
        let weights = surface.weights.unwrap();
        assert_eq!([surface.poles.len(), weights.len()], [8 * degree; 2]);
    }
}

#[test]
fn a_periodic_surface_opens_to_the_same_patch() {
    let patch = full_turn(3);
    let opened = periodic(&patch).opened_u().unwrap();
    assert_eq!((opened.periodic_u, opened.outer_knots()), (false, [3, 1]));
    let again = NurbsSurfacePatch::from_bspline_surface_model(&periodic(&patch)).unwrap();
    assert_eq!(again.u_knots, patch.u_knots);
    let rows = patch
        .cv_grid
        .iter()
        .flatten()
        .zip(again.cv_grid.iter().flatten());
    for (before, after) in rows {
        assert!(crate::vec3::dist(*before, *after) < 1e-12);
    }
}

#[test]
fn a_smooth_period_is_refused_with_its_knots() {
    let mut surface = periodic(&full_turn(3));
    surface.knots_u = vec![0.0, 0.5, 1.0];
    let error = surface.opened_u().unwrap_err().to_string();
    assert!(error.contains("1 first knots: expected 3"), "{error}");
    surface.knots_u.clear();
    assert!(surface.opened_u().is_err());
}
