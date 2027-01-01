// SPDX-License-Identifier: GPL-2.0-only
//! Sharp edges, intersections, and welds of meshes (#4304, review of #4453).

use super::meshes::{Triangle, add_mesh, borders, distance_to, fold_near, grid, triangles_of};
use crate::{
    steps::{
        advanced_surfacing::{
            geometry_probe::Point3,
            shared::{add_named_feature, click_ui_widget},
            surfaces_ext::faces::edges_of,
            tool_picks::{accept, assert_nothing_made, begin, made, pick_at, pick_from_corner},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const RECONSTRUCT: &str = "Mesh Edge Reconstruct";
const THEORETICAL: &str = "Mesh Extract Theoretical Intersection";
const INTERSECT: &str = "Mesh Intersect";
const WELD: &str = "Mesh Weld Vertices";
const MESH: &str = "WorkMesh";
/// Largest distance in cm of a place from the shape that it is on.
const ON_CM: f64 = 1e-3;
/// Radius in cm of the round between the two planes, and the X where the planes meet.
const ROUND_CM: f64 = 0.2;
const RIDGE_X: f64 = 5.0;

/// Two planes at 45 degrees that meet in the line x = 5, z = 0, with a round of 2 mm.
fn rounded_roof(x: f64, _: f64) -> f64 {
    let off = (x - RIDGE_X).abs();
    let half = ROUND_CM * std::f64::consts::FRAC_1_SQRT_2;
    if off >= half {
        return -off;
    }
    let centre = -ROUND_CM * std::f64::consts::SQRT_2;
    centre + (ROUND_CM * ROUND_CM - off * off).sqrt()
}

#[given(
    regex = r"^(?:a scanned mesh with a softened sharp edge|a mesh with a 2 mm rounded edge between two planes|a scanned mesh of a box with rounded edges)$"
)]
fn given_rounded_edge_mesh(world: &mut BddWorld) {
    let columns = |low: f64, high: f64, cells: usize| {
        grid([low, 0.0], [high, 10.0], cells, rounded_roof, |_, _| true)
    };
    let half = ROUND_CM * std::f64::consts::FRAC_1_SQRT_2;
    let [start, end] = [RIDGE_X - half, RIDGE_X + half];
    let mesh = [
        columns(0.0, start, 8),
        columns(start, end, 8),
        columns(end, 10.0, 8),
    ];
    add_mesh(world, MESH, &mesh.concat());
}

/// A place on the line where the two planes meet.
const ON_RIDGE: Point3 = [RIDGE_X, 5.0, 0.0];

#[when("I reconstruct the edge")]
fn when_reconstruct_edge(world: &mut BddWorld) {
    begin(world, RECONSTRUCT);
    pick_at(
        world,
        "Edge Region",
        [RIDGE_X, 5.1, rounded_roof(RIDGE_X, 0.0)],
    );
    fill_field(world, "Radius", "2 mm");
    accept(world);
}

#[then("the mesh shows a sharp edge where the faces meet")]
fn then_sharp_edge_reconstructed(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    let fold = fold_near(&mesh, ON_RIDGE, ON_CM);
    assert!(
        (fold - 90.0).abs() < 1.0,
        "expected an edge of 90 degrees, got {fold}"
    );
}

#[then("vertices near the edge lie on the planes' intersection line")]
fn then_vertices_on_intersection_line(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    let near = mesh
        .iter()
        .flatten()
        .filter(|at| (at[0] - RIDGE_X).abs() < ROUND_CM / 2.0);
    let near: Vec<&Point3> = near.collect();
    let is_on = |at: &&Point3| (at[0] - RIDGE_X).abs() < ON_CM && at[2].abs() < ON_CM;
    assert!(
        !near.is_empty() && near.iter().all(is_on),
        "corners near the edge: {near:?}"
    );
}

#[given("a flat mesh region")]
fn given_flat_mesh_region(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(10));
}

fn flat(cells: usize) -> Vec<Triangle> {
    grid([0.0; 2], [10.0; 2], cells, |_, _| 0.0, |_, _| true)
}

#[when(regex = r"^I extract the theoretical intersection(?: along one rounded edge)?$")]
fn when_extract_theoretical_intersection(world: &mut BddWorld) {
    begin(world, THEORETICAL);
    pick_at(world, "Edge Region", [RIDGE_X, 5.1, 0.0]);
    click_ui_widget(world, "OK");
}

#[then("a curve is created where the adjacent faces would meet without the round")]
fn then_theoretical_curve_created(world: &mut BddWorld) {
    let places = edges_of(world, &made(world)).concat();
    let is_on = |at: &Point3| (at[0] - RIDGE_X).abs() < 0.01 && at[2].abs() < 0.01;
    assert!(
        places.iter().all(is_on),
        "expected x = 5 and z = 0 cm, got {places:?}"
    );
}

/// The plane stands across the mesh at x = 5 cm.
#[given("a mesh crossed by a plane surface")]
fn given_mesh_crossed_by_plane(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(8));
    let row = |z: f64| [-1.0, 5.0, 11.0].map(|y| [5.0, y, z]);
    let args = json!({ "uCurves": [row(-2.0), row(0.0), row(2.0)] });
    add_named_feature(world, "networkSurface", args, "Crossing");
}

#[given("two meshes that do not touch")]
fn given_two_disjoint_meshes(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(8));
    let far = grid([12.0, 0.0], [20.0, 10.0], 4, |_, _| 1.0, |_, _| true);
    add_mesh(world, "FarMesh", &far);
}

/// Intersect the mesh with the other object of the scenario.
///
/// # Example
/// `intersect_mesh(world, false);`
pub(crate) fn intersect_mesh(world: &mut BddWorld, with_mesh: bool) {
    begin(world, INTERSECT);
    pick_at(world, "Meshes", [2.1, 2.4, 0.0]);
    if with_mesh {
        pick_at(world, "Meshes", [14.6, 5.2, 1.0]);
        // The tool refuses meshes that do not touch, and its panel stays open.
        return click_ui_widget(world, "OK");
    }
    // The view has no perspective, thus a camera that looks down shows the plane as a line.
    pick_from_corner(world, "Meshes", [5.0, 5.2, 1.0]);
    accept(world);
}

#[then("a curve is created along their intersection")]
fn then_intersection_curve_created(world: &mut BddWorld) {
    let places = edges_of(world, &made(world)).concat();
    let is_on = |at: &Point3| (at[0] - 5.0).abs() < ON_CM && at[2].abs() < ON_CM;
    let ys = places.iter().map(|at| at[1]);
    let length = ys.clone().fold(f64::MIN, f64::max) - ys.fold(f64::MAX, f64::min);
    let fits = places.iter().all(is_on) && (length - 10.0).abs() < 0.1;
    assert!(fits, "expected the line x = 5, z = 0 cm, got {places:?}");
}

#[then("I am told there is no intersection")]
fn then_told_no_intersection(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::text_shown(world, &["no intersection"]);
}

/// The two halves of the mesh have their own corners in the line x = 4 cm, 0.005 mm apart.
#[given("a mesh with duplicated vertices along a seam")]
fn given_mesh_duplicated_seam_verts(world: &mut BddWorld) {
    let half = |low: f64| grid([low, 0.0], [low + 4.0, 4.0], 4, |_, _| 0.0, |_, _| true);
    add_mesh(world, MESH, &[half(0.0), half(4.0005)].concat());
    // The weld takes the place of its source, thus the seam is measured here.
    let open = borders(&triangles_of(world, MESH)).len();
    assert_eq!(open, 2, "borders before the weld");
}

#[given("a mesh with no coincident vertices")]
fn given_mesh_no_coincident_verts(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(4));
}

#[when("I weld vertices")]
fn when_weld_vertices(world: &mut BddWorld) {
    begin(world, WELD);
    pick_at(world, "Meshes", [1.4, 1.6, 0.0]);
    fill_field(world, "Tolerance", "0.01 mm");
    click_ui_widget(world, "OK");
}

/// One border stays from the two, and the mesh has no gap at the seam.
#[then("the seam vertices are merged and shading is continuous across the seam")]
fn then_seam_vertices_merged(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    assert_eq!(borders(&mesh).len(), 1, "borders after the weld");
    assert!(
        distance_to(&mesh, [4.0002, 2.0, 0.0]) < ON_CM,
        "expected the seam closed"
    );
    assert!(
        fold_near(&mesh, [4.0, 2.0, 0.0], 0.1) < 1.0,
        "expected no angle at the seam"
    );
}

#[then("I am told no vertices were welded")]
fn then_told_no_verts_welded(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::text_shown(world, &["no vertices"]);
}
