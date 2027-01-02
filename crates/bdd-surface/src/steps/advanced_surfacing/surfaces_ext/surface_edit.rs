// SPDX-License-Identifier: GPL-2.0-only
//! Trim Convert, Planarize Hull, and Reverse Surface UV. The application does not have the first two
//! commands (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::notes::{recall, remember},
            edit_panel::set_open_choice,
            geometry_probe::{Point3, distance, feature_body, minus, surface_at},
            ops::trim_stages::{
                IN_CIRCLE, OUT_OF_CIRCLE, SECOND_TRIM, given_patch_trimmed_with_hole,
                given_surface_trimmed_twice,
            },
            shared::{add_named_feature, click_ui_widget},
            surfaces_ext::faces::{assert_extent, edges_of},
            tool_picks::{accept, begin, made, pick_at},
            visible_region::assert_drawn_at,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::BSplineSurfaceDef,
    wire::{BodyFaceGeometryArgs, BodyInfo},
};
use serde_json::json;

const TRIM_CONVERT: &str = "Trim Convert";
const PLANARIZE_HULL: &str = "Planarize Hull";
const REVERSE_UV: &str = "Reverse Surface UV";
const WAVY: &str = "PlanarizePatch1";
const UV_PATCH: &str = "UvPatch1";
const UV_POINTS: &str = "uv-points";
/// Parameters that a swap or a reversal takes to other places of the surface.
const PLACES: [[f64; 2]; 3] = [[0.25, 0.75], [0.1, 0.3], [0.9, 0.4]];

/// The two trims leave the part from x = 2 cm to x = 8 cm, which has four sides.
#[given("a patch with a four-sided trimmed region")]
fn given_patch_four_sided_trim(world: &mut BddWorld) {
    given_surface_trimmed_twice(world);
}

#[when("I trim-convert the region")]
fn when_trim_convert_region(world: &mut BddWorld) {
    begin(world, TRIM_CONVERT);
    pick_at(world, "Surface", [5.0, 5.0, 0.0]);
    accept(world);
}

/// A natural surface has its corners at the ends of its parameters. A trimmed one keeps the
/// corners of the full patch there.
#[then("a natural untrimmed surface replaces it, matching the trimmed shape within tolerance")]
fn then_trim_convert_matches(world: &mut BddWorld) {
    let natural = made(world);
    assert_extent(world, &natural, 0, [2.0, 8.0]);
    assert_extent(world, &natural, 1, [0.0, 10.0]);
    let [start, end] = [[0.0; 2], [1.0; 2]].map(|uv| surface_at(world, &natural, uv).0);
    let reach = distance(start, end);
    assert!(
        (reach - 136.0_f64.sqrt()).abs() < 1e-3,
        "corners at {start:?} and {end:?} cm"
    );
    assert_ne!(natural, SECOND_TRIM, "expected a new surface");
}

#[given("a trimmed region with an interior hole")]
fn given_trimmed_region_with_hole(world: &mut BddWorld) {
    given_patch_trimmed_with_hole(world);
}

#[when("I trim convert it")]
fn when_trim_convert_hole(world: &mut BddWorld) {
    begin(world, TRIM_CONVERT);
    pick_at(world, "Surface", [1.0, 5.0, 0.0]);
    click_ui_widget(world, "OK");
}

/// A patch with four rows of four CVs. The second row goes up and down by 2 mm.
#[given("a patch whose second CV row is slightly wavy")]
#[given("a 4 x 4 CV surface and Type All U")]
fn given_wavy_second_cv_row(world: &mut BddWorld) {
    let wave = |x: f64, y: f64| if y == 3.0 { 0.2 * (x * 2.0).sin() } else { 0.0 };
    let steps = [0.0, 3.0, 6.0, 9.0];
    let curves = steps.map(|y| steps.map(|x| [x, y, wave(x, y)]));
    add_named_feature(world, "networkSurface", json!({ "uCurves": curves }), WAVY);
}

/// The CVs of the surface of the feature `name`, one list for each row along X.
fn cv_rows(world: &BddWorld, name: &str) -> Vec<Vec<Point3>> {
    let (poles, width) = body_cvs(world, &feature_body(world, name));
    rows_along_x(&poles, width)
}

/// The first face of `body` as a B-spline surface.
///
/// # Example
/// `let degree = body_spline(world, &live_bodies(world)[0]).degree_u;`
pub(crate) fn body_spline(world: &BddWorld, body: &BodyInfo) -> BSplineSurfaceDef {
    let face = body.face_keys.as_ref().and_then(|keys| keys.first());
    let face = face.unwrap_or_else(|| panic!("expected a face on {body:?}"));
    face_spline(world, &body.key, face)
}

/// The face `face` of the body `body` as a B-spline surface.
///
/// # Example
/// `let degree = face_spline(world, &body.key, &face_key).degree_u;`
pub(crate) fn face_spline(world: &BddWorld, body: &str, face: &str) -> BSplineSurfaceDef {
    let args = BodyFaceGeometryArgs {
        body_key: body.into(),
        face_key: face.into(),
        as_nurbs: true,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let read = client.body().face_geometry(&args);
    let read = read.unwrap_or_else(|e| panic!("body.faceGeometry({args:?}): {e}"));
    let surface = serde_json::to_value(&read.surface).expect("serialize the surface");
    serde_json::from_value(surface["bspline"].clone())
        .unwrap_or_else(|e| panic!("{args:?}: expected a B-spline surface, got {surface}: {e}"))
}

/// The CVs in cm of the first face of `body`, and the number of CVs in one of its rows.
///
/// # Example
/// `let (cvs, width) = body_cvs(world, &live_bodies(world)[0]);`
pub(crate) fn body_cvs(world: &BddWorld, body: &BodyInfo) -> (Vec<Point3>, usize) {
    let spline = body_spline(world, body);
    let width = usize::try_from(spline.poles_v).expect("a CV count");
    (cvs_of(spline), width)
}

/// The CVs of a surface in cm.
///
/// # Example
/// `let cvs = cvs_of(body_spline(world, &body));`
pub(crate) fn cvs_of(spline: BSplineSurfaceDef) -> Vec<Point3> {
    let poles = spline.poles.unwrap_or_default();
    poles.iter().map(|p| [p.x, p.y, p.z]).collect()
}

/// Split `poles` in rows of `width`, and exchange rows and columns when a row goes along Y.
fn rows_along_x(poles: &[Point3], width: usize) -> Vec<Vec<Point3>> {
    let rows: Vec<Vec<Point3>> = poles.chunks(width).map(<[Point3]>::to_vec).collect();
    let step = minus(rows[0][width - 1], rows[0][0]);
    if step[0].abs() > step[1].abs() {
        return rows;
    }
    let column = |index: usize| rows.iter().map(|row| row[index]).collect();
    (0..width).map(column).collect()
}

fn planarize(world: &mut BddWorld, choice: &str) {
    begin(world, PLANARIZE_HULL);
    let boundary = [0, 3]
        .map(|row| cv_rows(world, WAVY)[row].concat())
        .concat();
    remember(world, "boundary-cvs", &boundary);
    click_ui_widget(world, choice);
    pick_at(world, "Hull", [4.5, 3.0, 0.0]);
}

#[when("I planarize that row")]
fn when_planarize_row(world: &mut BddWorld) {
    planarize(world, "Single");
    accept(world);
}

#[then("all CVs of the row lie in one plane")]
fn then_row_cvs_coplanar(world: &mut BddWorld) {
    let row = cv_rows(world, &made(world)).swap_remove(1);
    let height = height_over_plane(&row);
    assert!(
        height < 1e-4,
        "expected the row in one plane, got {height} cm from {row:?}"
    );
}

/// Distance of the fourth point from the plane through the first three, or 0 when they are on a
/// line.
fn height_over_plane(row: &[Point3]) -> f64 {
    let [a, b, c] = [1, 2, 3].map(|index| minus(row[index], row[0]));
    let normal = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let length = distance(normal, [0.0; 3]);
    let volume: f64 = (0..3).map(|axis| normal[axis] * c[axis]).sum();
    if length < 1e-9 {
        0.0
    } else {
        (volume / length).abs()
    }
}

#[when("I planarize with Include Edges off")]
fn when_planarize_include_edges_off(world: &mut BddWorld) {
    planarize(world, "All U");
    expect::widget_checked(world, &["Include Edges"], false);
    accept(world);
}

#[then("the boundary CVs keep their positions")]
fn then_boundary_cvs_stay(world: &mut BddWorld) {
    let before = recall(world, "boundary-cvs");
    let rows = cv_rows(world, &made(world));
    let after = [0, 3].map(|row| rows[row].concat()).concat();
    let worst = before
        .iter()
        .zip(&after)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    assert!(
        before.len() == after.len() && worst < 1e-4,
        "CVs {before:?} became {after:?}"
    );
}

#[given("a patch with known U and V directions")]
fn given_patch_known_uv(world: &mut BddWorld) {
    let row = |y: f64, z: f64| [[0.0, y, 0.0], [5.0, y, z], [10.0, y, 0.0]];
    let args = json!({ "uCurves": [row(0.0, 0.0), row(3.0, 0.5), row(6.0, 0.0)] });
    add_named_feature(world, "networkSurface", args, UV_PATCH);
    // The change replaces the surface, thus its shape must be read before.
    let before = PLACES.map(|uv| surface_at(world, UV_PATCH, uv).0);
    remember(world, UV_POINTS, &before.concat());
}

#[when("I swap U and V")]
fn when_swap_uv(world: &mut BddWorld) {
    change_directions(world, [5.0, 3.0, 0.5], "Swap UV");
}

/// Change the U and V directions of the surface at the place `at` with the tool of the application.
///
/// # Example
/// `change_directions(world, [5.0, 5.0, 0.0], "Reverse U");`
pub(crate) fn change_directions(world: &mut BddWorld, at: Point3, operation: &str) {
    begin(world, REVERSE_UV);
    pick_at(world, "Surface", at);
    set_open_choice(world, "Operation", operation);
    accept(world);
}

#[then("the former U direction becomes V and the shape is unchanged")]
fn then_former_u_becomes_v(world: &mut BddWorld) {
    let swapped = made(world);
    let points = recall(world, UV_POINTS);
    let (points, _) = points.as_chunks::<3>();
    assert_eq!(points.len(), PLACES.len(), "points of the first shape");
    for ([u, v], before) in PLACES.into_iter().zip(points) {
        let after = surface_at(world, &swapped, [v, u]).0;
        assert!(
            distance(*before, after) < 1e-4,
            "({u}, {v}) is at {before:?}, then {after:?}"
        );
    }
}

#[when("I reverse its U direction")]
fn when_reverse_u_direction(world: &mut BddWorld) {
    change_directions(world, [1.0, 5.0, 0.0], "Reverse U");
}

#[then("the hole is still in the same place in 3D")]
fn then_hole_stays(world: &mut BddWorld) {
    let reversed = made(world);
    assert_drawn_at(world, &reversed, &OUT_OF_CIRCLE, &IN_CIRCLE);
    assert!(
        edges_of(world, &reversed).len() > 4,
        "expected the edge of the hole"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_along_y_are_exchanged() {
        let poles = [[0.0; 3], [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0]];
        let rows = rows_along_x(&poles, 2);
        assert_eq!(rows[1], [[0.0, 1.0, 0.0], [2.0, 1.0, 0.0]]);
        assert_eq!(rows_along_x(&rows.concat(), 2), rows);
    }

    #[test]
    fn a_wavy_row_has_a_height_over_its_plane() {
        let flat = [[0.0; 3], [1.0, 0.0, 1.0], [2.0, 0.0, -1.0], [3.0, 0.0, 5.0]];
        assert!(height_over_plane(&flat) < 1e-12);
        let raised = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.5]];
        assert!((height_over_plane(&raised) - 0.5).abs() < 1e-12);
    }
}
