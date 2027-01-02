// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::{
    primary_surfaces::primitive_plane,
    trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop},
};

fn plate() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap()
}

/// The place of (x, y) on the plate, in its parameters.
fn uv([x, y]: [f64; 2]) -> [f64; 2] {
    plate().closest_point_uv([x, y, 0.0]).0
}

fn ahead(body: Option<&BrepBodyModel>, from: [f64; 2], to: [f64; 2]) -> f64 {
    let (from, to) = (uv(from), uv(to));
    distance_to_edge(&plate(), body, from, [to[0] - from[0], to[1] - from[1]])
}

#[test]
fn the_side_of_the_surface_ends_the_way() {
    let corner = plate().eval(0.0, 0.0);
    let (x, y) = (corner[0], corner[1]);
    let from = [x + 2.0, y + 3.0];
    assert!((ahead(None, from, [x + 3.0, y + 3.0]) - 8.0).abs() < 1e-9);
    assert!((ahead(None, from, [x + 1.0, y + 3.0]) - 2.0).abs() < 1e-9);
    assert_eq!(ahead(None, [x, y + 3.0], [x - 1.0, y + 3.0]), 0.0);
}

#[test]
fn a_hole_ends_the_way_and_its_edge_has_no_surface_behind_it() {
    let corner = plate().eval(0.0, 0.0);
    let (x, y) = (corner[0], corner[1]);
    let hole = [[4.0, 2.0], [6.0, 2.0], [6.0, 4.0], [4.0, 4.0]].map(|[a, b]| uv([x + a, y + b]));
    let keep = TrimKeepRegion::KeepOutside;
    let body = trim_surface_with_uv_loop(&plate(), &hole, keep).unwrap();
    let edge = [x + 4.0, y + 3.0];
    assert!((ahead(Some(&body), edge, [x, y + 3.0]) - 4.0).abs() < 1e-6);
    assert_eq!(ahead(Some(&body), edge, [x + 5.0, y + 3.0]), 0.0);
}
