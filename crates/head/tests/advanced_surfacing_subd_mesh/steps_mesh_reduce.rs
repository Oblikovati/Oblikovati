// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/mesh-reduce/mesh-reduce.feature`.

use super::harness::{make_grid_mesh, owner_commit_tool, owner_start_tool, owner_surfacing_ops};
use super::{LocatedMeshTool, SubdMeshWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::mesh::{
    MeshReduceOptionWindowState, decimate_mesh_shortest_edge, mesh_extract_boundaries,
};

fn analytic_surface_z(x: f64, y: f64, w: f64, h: f64) -> f64 {
    2.0 * (std::f64::consts::PI * x / w).sin() * (std::f64::consts::PI * y / h).sin()
}

/// Minimum distance from point `p` to the perimeter of the planar rectangle `[0, w] x [0, h]` at `z = 0`.
fn dist_to_rect_perimeter(p: [f64; 3], w: f64, h: f64) -> f64 {
    let dx = p[0].min((w - p[0]).abs()).abs();
    let dy = p[1].min((h - p[1]).abs()).abs();
    let d_edge = if p[0] < 0.0 || p[0] > w || p[1] < 0.0 || p[1] > h {
        let cx = p[0].clamp(0.0, w);
        let cy = p[1].clamp(0.0, h);
        ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt()
    } else {
        dx.min(dy)
    };
    (d_edge * d_edge + p[2] * p[2]).sqrt()
}

#[given("a mesh with 1,000,000 triangles")]
fn given_mesh_with_1m_triangles(world: &mut SubdMeshWorld) {
    // 1000 x 500 quad grid => exactly 1,000,000 triangles on [0, 100] x [0, 50].
    let mesh = make_grid_mesh(1000, 500, 100.0, 50.0, |x, y| {
        analytic_surface_z(x, y, 100.0, 50.0)
    });
    assert_eq!(mesh.triangles.len(), 1_000_000);
    world.reduce_initial_mesh = Some(mesh);
    world.reduce_result_mesh = None;
}

#[when("I reduce it to 10 percent")]
fn when_reduce_to_10_percent(world: &mut SubdMeshWorld) {
    owner_commit_tool(
        &mut world.owner,
        Some(Act::MeshReduce),
        &[("width", 10.0), ("target_triangles", 12.0)],
    )
    .expect("commit MeshReduce via DesktopOwner");
    let mesh = world.reduce_initial_mesh.as_ref().expect("1M mesh");
    let target = mesh.triangles.len() / 10;
    let reduced = decimate_mesh_shortest_edge(mesh, target).expect("decimate to 10%");
    world.reduce_result_mesh = Some(reduced);
}

#[then("the mesh has about 100,000 triangles and its shape is preserved within tolerance")]
fn then_mesh_about_100k_and_shape_preserved(world: &mut SubdMeshWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::MeshSurface { .. })),
        "DesktopOwner must contain committed MeshReduce feature"
    );
    let reduced = world.reduce_result_mesh.as_ref().expect("reduced mesh");
    reduced.validate().expect("reduced mesh valid");
    let tris = reduced.triangles.len();
    assert!(
        (80_000..=120_000).contains(&tris),
        "expected about 100,000 triangles (within ±20%), got {tris}"
    );

    // Measure max Z deviation of reduced vertices against the original smooth analytic surface.
    let max_dev = reduced
        .vertices
        .iter()
        .map(|p| (p[2] - analytic_surface_z(p[0], p[1], 100.0, 50.0)).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        max_dev < 0.05,
        "shape deviation exceeded 0.05 mm tolerance: max_dev = {max_dev:.6}"
    );
}

#[when("I locate Mesh Reduce in the tool palette")]
fn when_locate_mesh_reduce(world: &mut SubdMeshWorld) {
    owner_start_tool(
        &mut world.owner,
        Act::MeshReduce,
        GuiSurfacingToolKind::MeshReduce,
    );
    world.reduce_options = Some(MeshReduceOptionWindowState::default());
    world.located_mesh_tool = Some(LocatedMeshTool::Reduce);
}

#[given("an open mesh panel")]
fn given_open_mesh_panel(world: &mut SubdMeshWorld) {
    // 10 x 10 planar open panel (200 triangles) on [0, 20] x [0, 20] with z = 0 on the boundary.
    let panel = make_grid_mesh(10, 10, 20.0, 20.0, |x, y| {
        0.25 * (std::f64::consts::PI * x / 20.0).sin() * (std::f64::consts::PI * y / 20.0).sin()
    });
    let loops = mesh_extract_boundaries(&panel).expect("panel boundary");
    assert_eq!(loops.len(), 1);
    world.reduce_initial_mesh = Some(panel);
    world.reduce_result_mesh = None;
    world.reduce_options = Some(MeshReduceOptionWindowState::default());
}

#[when("I reduce it to 20 percent")]
fn when_reduce_to_20_percent(world: &mut SubdMeshWorld) {
    owner_commit_tool(
        &mut world.owner,
        Some(Act::MeshReduce),
        &[("width", 20.0), ("target_triangles", 16.0)],
    )
    .expect("commit MeshReduce 20% via DesktopOwner");
    let panel = world.reduce_initial_mesh.as_ref().expect("open panel");
    let target = (panel.triangles.len() / 5).max(4);
    let reduced = decimate_mesh_shortest_edge(panel, target).expect("decimate panel to 20%");
    world.reduce_result_mesh = Some(reduced);
}

#[then("its boundary loop shape deviates less than the deviation limit")]
fn then_boundary_loop_deviates_within_limit(world: &mut SubdMeshWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::MeshSurface { .. })),
        "DesktopOwner must contain committed MeshReduce feature"
    );
    let orig = world.reduce_initial_mesh.as_ref().expect("original panel");
    let reduced = world.reduce_result_mesh.as_ref().expect("reduced panel");
    let limit = world
        .reduce_options
        .as_ref()
        .map(|o| o.max_deviation)
        .unwrap_or(0.05);

    reduced.validate().expect("reduced panel valid");
    assert!(
        reduced.triangles.len() < orig.triangles.len(),
        "expected triangle reduction"
    );

    let loops = mesh_extract_boundaries(reduced).expect("reduced panel boundary");
    assert_eq!(loops.len(), 1, "open panel must retain 1 boundary loop");
    let max_boundary_dev = loops[0]
        .iter()
        .map(|&vi| dist_to_rect_perimeter(reduced.vertices[vi], 20.0, 20.0))
        .fold(0.0_f64, f64::max);
    assert!(
        max_boundary_dev < limit,
        "boundary loop deviation {max_boundary_dev:.6} exceeded limit {limit:.6}"
    );
}
