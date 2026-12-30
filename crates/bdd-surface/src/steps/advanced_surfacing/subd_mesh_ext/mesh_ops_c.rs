// SPDX-License-Identifier: GPL-2.0-only
//! Sharp edges, intersections, subsets, deviation, and welds of meshes. The application has none
//! of these commands (#4304, review of #4453).

use super::meshes::{Triangle, add_mesh, borders, distance_to, fold_near, grid, triangles_of};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::{add_flat_patch, add_level_patch},
            geometry_probe::Point3,
            nav_pick::view_pick::drag_places,
            shared::{add_named_feature, click_ui_widget},
            surfaces_ext::faces::edges_of,
            tool_picks::{accept, assert_nothing_made, begin, made, pick_at},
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
const SUBSET: &str = "Mesh Subset";
const DEVIATION: &str = "Mesh to Surface";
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
    let other = if with_mesh {
        [14.6, 5.2, 1.0]
    } else {
        [5.0, 5.2, 2.0]
    };
    begin(world, INTERSECT);
    pick_at(world, "Meshes", [2.1, 2.4, 0.0]);
    pick_at(world, "Meshes", other);
    click_ui_widget(world, "OK");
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

/// A mesh with 5000 triangles.
#[given("a large scanned mesh")]
fn given_large_scanned_mesh(world: &mut BddWorld) {
    add_mesh(world, MESH, &flat(50));
}

/// Paint over the cells between these two places.
fn select_region(world: &mut BddWorld, low: [f64; 2], high: [f64; 2]) {
    begin(world, SUBSET);
    let pressed = world.click_widget_with_role("Region", "button");
    pressed.unwrap_or_else(|e| panic!("press \"Region\": {e}"));
    let [start, end] = [low, high].map(|[x, y]| [x, y, 0.0]);
    drag_places(world, start, end);
}

#[when("I select a region and subset it")]
fn when_select_and_subset(world: &mut BddWorld) {
    select_region(world, [1.95; 2], [4.05; 2]);
    accept(world);
}

fn assert_subset(world: &BddWorld, all: usize, expected: Option<usize>) {
    let subset = triangles_of(world, &made(world)).len();
    assert_eq!(
        subset + triangles_of(world, MESH).len(),
        all,
        "triangles of both meshes"
    );
    let is_part = expected.map_or(subset > 0 && subset < all, |count| subset == count);
    assert!(
        is_part,
        "expected {expected:?} triangles in the subset, got {subset}"
    );
}

#[then("the region becomes a separate mesh object")]
fn then_region_separate_mesh(world: &mut BddWorld) {
    assert_subset(world, 5000, None);
}

/// The mesh has cells of 1 cm. The region has 5 x 10 cells, thus 100 triangles.
#[given("100 triangles of a mesh are selected")]
fn given_100_tris_selected(world: &mut BddWorld) {
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [20.0, 20.0], 20, |_, _| 0.0, |_, _| true),
    );
    select_region(world, [-0.1; 2], [5.05, 10.05]);
    expect::text_shown(world, &["100"]);
}

#[when("I click Subset")]
fn when_click_subset(world: &mut BddWorld) {
    click_ui_widget(world, "Subset");
}

#[then("a new mesh with 100 triangles exists and the source lost them")]
fn then_new_mesh_100_tris(world: &mut BddWorld) {
    assert_subset(world, 800, Some(100));
}

/// The mesh rises from 1 mm to 3 mm over the flat surface.
#[given("a scan mesh and a fitted surface")]
fn given_scan_mesh_and_fitted_surface(world: &mut BddWorld) {
    let slope = |x: f64, _: f64| 0.1 + 0.02 * x;
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [10.0; 2], 10, slope, |_, _| true),
    );
    add_flat_patch(world, "Fitted", [-1.0, 11.0], [-1.0, 11.0]);
}

fn add_locator(world: &mut BddWorld, on_mesh: Point3, on_surface: Point3) {
    begin(world, DEVIATION);
    pick_at(world, "Meshes", on_mesh);
    pick_at(world, "Surfaces", on_surface);
    accept(world);
}

#[when("I add a mesh-to-surface locator")]
fn when_add_mesh_to_surface_locator(world: &mut BddWorld) {
    add_locator(world, [2.1, 2.4, 0.142], [-0.5, 5.0, 0.0]);
}

#[then("the locator reports the minimum and maximum deviations")]
fn then_locator_reports_min_max(world: &mut BddWorld) {
    expect::text_shown(world, &["1.000 mm", "3.000 mm"]);
}

/// A grid of 316 x 316 cells has 317 x 317 corners.
#[given("a mesh with 100000 vertices")]
fn given_mesh_100000_verts(world: &mut BddWorld) {
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [10.0; 2], 316, |_, _| 0.1, |_, _| true),
    );
    add_level_patch(world, "Fitted", [[-1.0, 11.0], [-1.0, 11.0]], 0.0);
    add_locator(world, [2.1, 2.4, 0.1], [-0.5, 5.0, 0.0]);
}

#[then("at most 2000 comb needles are drawn")]
fn then_at_most_2000_comb_needles(world: &mut BddWorld) {
    expect::text_shown(world, &["2000 needles"]);
}

/// The two halves of the mesh have their own corners in the line x = 4 cm, 0.005 mm apart.
#[given("a mesh with duplicated vertices along a seam")]
fn given_mesh_duplicated_seam_verts(world: &mut BddWorld) {
    let half = |low: f64| grid([low, 0.0], [low + 4.0, 4.0], 4, |_, _| 0.0, |_, _| true);
    add_mesh(world, MESH, &[half(0.0), half(4.0005)].concat());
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
    let counts = [triangles_of(world, MESH), mesh.clone()].map(|mesh| borders(&mesh).len());
    assert_eq!(counts, [2, 1], "borders before and after");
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
