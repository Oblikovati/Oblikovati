// SPDX-License-Identifier: GPL-2.0-only
//! Hole fill, reduction, and smoothing of meshes. The application has them in the Edit Mesh panel
//! (#4304, review of #4453).

use super::meshes::{Triangle, add_mesh, borders, distance_to, grid, triangles_of};
use crate::{
    steps::advanced_surfacing::{
        audit::notes::{recall, remember},
        edit_panel::set_open_choice,
        geometry_probe::{Point3, distance},
        shared::click_ui_widget,
        tool_picks::{accept, begin, made, pick_at},
        tool_windows::fill_field,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const FILL: &str = "Surface.MeshHoleFill";
const REDUCE: &str = "Surface.MeshReduce";
const SMOOTH: &str = "Surface.MeshSmooth";
const SURFACE: &str = "Mesh or Surface";
const MESH: &str = "WorkMesh";
/// Distance in cm between two meshes that a step compares.
const AWAY_CM: f64 = 20.0;
/// Largest distance in cm of the reduced mesh from the shape that it had.
const LIMIT_CM: f64 = 0.01;

/// A flat square of 10 x 10 cm. Its hole is a square with a side of 1 cm.
#[given("a mesh with a small hole")]
fn given_mesh_with_small_hole(world: &mut BddWorld) {
    let is_hole = |x: f64, y: f64| (x - 5.0).abs() < 0.5 && (y - 5.0).abs() < 0.5;
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [10.0; 2], 20, |_, _| 0.0, |x, y| !is_hole(x, y)),
    );
}

/// Start the hole fill, and pick the mesh of the scenario.
///
/// # Example
/// `fill_hole(world);`
pub(crate) fn fill_hole(world: &mut BddWorld) {
    begin(world, FILL);
    pick_at(world, SURFACE, [2.1, 2.4, 0.0]);
    accept(world);
}

/// The outer border stays, and the area of the square is full.
#[then("the hole is closed by new triangles")]
fn then_hole_closed_by_new_triangles(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    assert_eq!(borders(&mesh).len(), 1, "borders of the filled mesh");
    assert!(
        distance_to(&mesh, [5.1, 5.2, 0.0]) < 1e-6,
        "expected a triangle in the hole"
    );
}

/// The cells have a side of 1 mm. The holes have 25 x 25 and 50 x 50 cells.
#[given("holes with 100 and 200 border edges and Maximum Hole Size 150")]
fn given_holes_100_and_200_with_max_150(world: &mut BddWorld) {
    let is_in =
        |low: f64, high: f64, x: f64, y: f64| [x, y].iter().all(|at| (low..high).contains(at));
    let is_hole = |x: f64, y: f64| is_in(1.0, 3.5, x, y) || is_in(4.0, 9.0, x, y);
    let mesh = grid([0.0; 2], [10.0; 2], 100, |_, _| 0.0, |x, y| !is_hole(x, y));
    let mut edges: Vec<usize> = borders(&mesh).iter().map(Vec::len).collect();
    edges.sort_unstable();
    assert_eq!(edges, [100, 200, 400], "edges of each border");
    add_mesh(world, MESH, &mesh);
    begin(world, FILL);
    fill_field(world, "Maximum Hole Size", "150");
}

#[when("I click Fill All")]
fn when_click_fill_all(world: &mut BddWorld) {
    pick_at(world, SURFACE, [2.0, 9.5, 0.0]);
    click_ui_widget(world, "Fill All");
}

#[then("only the 100-edge hole is filled")]
fn then_only_100_edge_hole_filled(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    let mut edges: Vec<usize> = borders(&mesh).iter().map(Vec::len).collect();
    edges.sort_unstable();
    assert_eq!(edges, [200, 400], "edges of the borders that stay");
}

/// Low waves, thus a mesh with fewer triangles can keep the shape.
fn waves(x: f64, y: f64) -> f64 {
    0.3 * (x * 0.6).sin() * (y * 0.6).cos()
}

/// A grid of 707 x 707 cells has 999698 triangles.
#[given("a mesh with 1,000,000 triangles")]
fn given_mesh_with_1m_triangles(world: &mut BddWorld) {
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [10.0; 2], 707, waves, |_, _| true),
    );
}

/// Reduce to a percentage. The largest deviation of the panel stays a limit.
fn reduce_to(world: &mut BddWorld, on_mesh: Point3, percent: &str) {
    begin(world, REDUCE);
    set_open_choice(world, "Mode", "Fraction");
    fill_field(world, "Reduction %", percent);
    pick_at(world, SURFACE, on_mesh);
    accept(world);
}

#[when("I reduce it to 10 percent")]
fn when_reduce_to_10_percent(world: &mut BddWorld) {
    reduce_to(world, [5.03, 5.04, waves(5.03, 5.04)], "10");
}

/// Each corner of the reduced mesh, and the middle of each triangle, is near the waves.
#[then("the mesh has about 100,000 triangles and its shape is preserved within tolerance")]
fn then_mesh_about_100k_and_shape_preserved(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    assert!(
        (90_000..=110_000).contains(&mesh.len()),
        "got {} triangles",
        mesh.len()
    );
    let middles = mesh.iter().map(middle);
    let places = mesh.iter().flatten().copied().chain(middles);
    let gaps = places.map(|[x, y, z]| (z - waves(x, y)).abs());
    let worst = gaps.fold(0.0, f64::max);
    assert!(
        worst < LIMIT_CM,
        "the reduced mesh is {worst} cm from the shape"
    );
}

fn middle([a, b, c]: &Triangle) -> Point3 {
    std::array::from_fn(|axis| (a[axis] + b[axis] + c[axis]) / 3.0)
}

/// The open mesh has 8 x 8 cells, thus 128 triangles.
#[when("I reduce it to 20 percent")]
fn when_reduce_to_20_percent(world: &mut BddWorld) {
    reduce_to(world, [4.6, 5.4, 0.0], "20");
}

/// The border is a square with a side of 10 cm.
#[then("its boundary loop shape deviates less than the deviation limit")]
fn then_boundary_loop_deviates_within_limit(world: &mut BddWorld) {
    let mesh = triangles_of(world, &made(world));
    assert!(mesh.len() <= 26, "got {} triangles", mesh.len());
    let loops = borders(&mesh);
    assert_eq!(loops.len(), 1, "borders of the reduced mesh");
    let off_side = |[x, y, _]: &Point3| {
        let sides = [x.abs(), y.abs(), (x - 10.0).abs(), (y - 10.0).abs()];
        sides.into_iter().fold(f64::MAX, f64::min)
    };
    let worst = loops[0].iter().map(off_side).fold(0.0, f64::max);
    let has_corner = |x: f64, y: f64| loops[0].iter().any(|at| at[0] == x && at[1] == y);
    let corners = [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0), (10.0, 10.0)];
    let kept = corners.iter().all(|(x, y)| has_corner(*x, *y));
    assert!(
        worst < LIMIT_CM && kept,
        "border {worst} cm from the square: {:?}",
        loops[0]
    );
}

/// A flat mesh with noise of 0.4 mm that starts at `x` cm. The sign changes from each corner to the next one.
fn add_noisy_mesh(world: &mut BddWorld, name: &str, x: f64) {
    let noise = |x: f64, y: f64| {
        let is_even = ((x + y) * 2.0).round() as i64 % 2 == 0;
        if is_even { 0.04 } else { -0.04 }
    };
    let mesh = grid([x, 0.0], [x + 10.0, 10.0], 20, noise, |_, _| true);
    remember(world, "noise", &[noise_of(&mesh)]);
    add_mesh(world, name, &mesh);
}

/// Mean height in cm of the corners away from the border.
fn noise_of(mesh: &[Triangle]) -> f64 {
    let is_inner = |at: &&Point3| at[..2].iter().all(|part| (1.0..=9.0).contains(part));
    let heights: Vec<f64> = mesh
        .iter()
        .flatten()
        .filter(is_inner)
        .map(|at| at[2].abs())
        .collect();
    heights.iter().sum::<f64>() / heights.len() as f64
}

/// Fill the smooth panel for the mesh that starts at `x` cm.
fn smooth(world: &mut BddWorld, x: f64, passes: &str) {
    begin(world, SMOOTH);
    pick_at(world, SURFACE, [x + 5.1, 5.15, 0.0]);
    fill_field(world, "Number of Iterations", passes);
}

#[given("a noisy scanned mesh region")]
fn given_noisy_scanned_mesh_region(world: &mut BddWorld) {
    add_noisy_mesh(world, MESH, 0.0);
}

#[when("I smooth it with two iterations")]
fn when_smooth_two_iterations(world: &mut BddWorld) {
    smooth(world, 0.0, "2");
    accept(world);
}

#[then("the region's noise is visibly reduced")]
fn then_noise_visibly_reduced(world: &mut BddWorld) {
    let before = recall(world, "noise")[0];
    let after = noise_of(&triangles_of(world, &made(world)));
    assert!(
        after < before / 2.0,
        "noise of {before} cm before, and {after} cm after"
    );
}

#[given("Iterations 5")]
fn given_iterations_5(world: &mut BddWorld) {
    add_noisy_mesh(world, MESH, 0.0);
    smooth(world, 0.0, "5");
}

#[when("I click Smooth twice")]
fn when_click_smooth_twice(world: &mut BddWorld) {
    accept(world);
    let once = triangles_of(world, &made(world)).concat().concat();
    remember(world, "smooth-once", &once);
    smooth(world, 0.0, "5");
    accept(world);
}

/// The second click starts from the result of the first one. The same mesh with 10 iterations in
/// one click has the same corners.
#[then("10 iterations have been applied")]
fn then_10_iterations_applied(world: &mut BddWorld) {
    let twice = triangles_of(world, &made(world)).concat();
    assert_ne!(
        twice.concat(),
        recall(world, "smooth-once"),
        "the second click changed nothing"
    );
    add_noisy_mesh(world, "SameMesh", AWAY_CM);
    smooth(world, AWAY_CM, "10");
    accept(world);
    let at_once = triangles_of(world, &made(world));
    let gaps = twice.iter().zip(at_once.concat());
    let gaps = gaps.map(|(a, [x, y, z])| distance(*a, [x - AWAY_CM, y, z]));
    let worst = gaps.fold(0.0, f64::max);
    assert!(
        twice.len() == 3 * at_once.len() && worst < 1e-6,
        "2 x 5 and 10 iterations differ by {worst} cm"
    );
}
