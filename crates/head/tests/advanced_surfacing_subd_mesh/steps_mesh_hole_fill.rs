// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/mesh-hole-fill/mesh-hole-fill.feature`.

use super::harness::{owner_commit_tool, owner_start_tool, owner_surfacing_ops};
use super::{LocatedMeshTool, SubdMeshWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::mesh::{
    MeshHoleFillOptionWindowState, TriangleMesh, fill_planar_boundary_holes,
    fill_planar_boundary_holes_with_max_size, mesh_extract_boundaries,
};

#[given("a mesh with a small hole")]
fn given_mesh_with_small_hole(world: &mut SubdMeshWorld) {
    // Closed unit cube missing its +Z top face -> single 4-edge planar hole.
    let mesh = TriangleMesh::new(
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 10.0, 0.0],
            [0.0, 10.0, 0.0],
            [0.0, 0.0, 10.0],
            [10.0, 0.0, 10.0],
            [10.0, 10.0, 10.0],
            [0.0, 10.0, 10.0],
        ],
        vec![
            // bottom (z=0)
            [0, 2, 1],
            [0, 3, 2],
            // front (y=0)
            [0, 1, 5],
            [0, 5, 4],
            // right (x=10)
            [1, 2, 6],
            [1, 6, 5],
            // back (y=10)
            [2, 3, 7],
            [2, 7, 6],
            // left (x=0)
            [3, 0, 4],
            [3, 4, 7],
        ],
    )
    .expect("open-top box mesh");

    let boundaries = mesh_extract_boundaries(&mesh).expect("extract boundaries");
    assert_eq!(boundaries.len(), 1);
    assert_eq!(boundaries[0].len(), 4);
    world.hole_mesh = Some(mesh);
    world.hole_fill_report = None;
}

#[when("I fill the hole")]
fn when_fill_the_hole(world: &mut SubdMeshWorld) {
    owner_commit_tool(
        &mut world.owner,
        Some(Act::MeshHoleFill),
        &[("width", 10.0)],
    )
    .expect("commit MeshHoleFill via DesktopOwner");
    let mesh = world.hole_mesh.as_ref().expect("holed mesh");
    let report = fill_planar_boundary_holes(mesh).expect("fill_planar_boundary_holes");
    world.hole_fill_report = Some(report);
}

#[then("the hole is closed by new triangles")]
fn then_hole_closed_by_new_triangles(world: &mut SubdMeshWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::MeshSurface { .. })),
        "DesktopOwner must contain committed MeshHoleFill feature"
    );
    let orig = world.hole_mesh.as_ref().expect("original holed mesh");
    let report = world.hole_fill_report.as_ref().expect("hole fill report");

    assert_eq!(report.holes_filled, 1);
    assert!(report.triangles_added >= 2);
    assert_eq!(
        report.mesh.triangles.len(),
        orig.triangles.len() + report.triangles_added
    );
    let remaining = mesh_extract_boundaries(&report.mesh).expect("check boundaries after fill");
    assert!(
        remaining.is_empty(),
        "expected closed watertight mesh, found {} remaining boundary loop(s)",
        remaining.len()
    );
}

#[when("I locate Mesh Hole Fill in the tool palette")]
fn when_locate_mesh_hole_fill(world: &mut SubdMeshWorld) {
    owner_start_tool(
        &mut world.owner,
        Act::MeshHoleFill,
        GuiSurfacingToolKind::MeshHoleFill,
    );
    world.hole_fill_options = Some(MeshHoleFillOptionWindowState::default());
    world.located_mesh_tool = Some(LocatedMeshTool::HoleFill);
}

#[given("holes with 100 and 200 border edges and Maximum Hole Size 150")]
fn given_holes_100_and_200_with_max_150(world: &mut SubdMeshWorld) {
    // 100 x 60 planar quad grid (outer perimeter = 320 edges > 150) with two rectangular cutouts:
    //   - Hole A: 25 x 25 quads -> 2 * (25 + 25) = 100 border edges
    //   - Hole B: 50 x 50 quads -> 2 * (50 + 50) = 200 border edges
    let (nx, ny) = (100usize, 60usize);
    let cols = nx + 1;
    let mut vertices = Vec::with_capacity(cols * (ny + 1));
    for iy in 0..=ny {
        for ix in 0..=nx {
            vertices.push([ix as f64, iy as f64, 0.0]);
        }
    }
    let mut triangles = Vec::with_capacity(2 * nx * ny);
    for iy in 0..ny {
        for ix in 0..nx {
            let in_hole_100 = (5..30).contains(&ix) && (15..40).contains(&iy);
            let in_hole_200 = (40..90).contains(&ix) && (5..55).contains(&iy);
            if in_hole_100 || in_hole_200 {
                continue;
            }
            let v00 = iy * cols + ix;
            let v10 = v00 + 1;
            let v01 = v00 + cols;
            let v11 = v01 + 1;
            triangles.push([v00, v10, v11]);
            triangles.push([v00, v11, v01]);
        }
    }
    let mesh = TriangleMesh::new(vertices, triangles).expect("two-hole mesh");
    let mut loop_lens: Vec<usize> = mesh_extract_boundaries(&mesh)
        .expect("boundaries before fill")
        .into_iter()
        .map(|l| l.len())
        .collect();
    loop_lens.sort_unstable();
    assert_eq!(loop_lens, vec![100, 200, 320]);

    world.hole_mesh = Some(mesh);
    world.hole_fill_options = Some(MeshHoleFillOptionWindowState {
        maximum_hole_size: 150,
        ..Default::default()
    });
    world.hole_fill_report = None;
}

#[when("I click Fill All")]
fn when_click_fill_all(world: &mut SubdMeshWorld) {
    owner_commit_tool(
        &mut world.owner,
        Some(Act::MeshHoleFill),
        &[("width", 10.0)],
    )
    .expect("commit MeshHoleFill Fill All via DesktopOwner");
    let mesh = world.hole_mesh.as_ref().expect("holed mesh");
    let max_size = world
        .hole_fill_options
        .as_ref()
        .map(|o| o.maximum_hole_size)
        .unwrap_or(150);
    let report = fill_planar_boundary_holes_with_max_size(mesh, max_size)
        .expect("fill_planar_boundary_holes_with_max_size");
    world.hole_fill_report = Some(report);
}

#[then("only the 100-edge hole is filled")]
fn then_only_100_edge_hole_filled(world: &mut SubdMeshWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::MeshSurface { .. })),
        "DesktopOwner must contain committed MeshHoleFill feature"
    );
    let report = world.hole_fill_report.as_ref().expect("hole fill report");
    assert_eq!(report.holes_filled, 1, "expected exactly 1 hole filled");
    assert_eq!(
        report.triangles_added, 98,
        "100-edge planar hole should triangulate into 98 triangles"
    );

    let mut remaining_lens: Vec<usize> = mesh_extract_boundaries(&report.mesh)
        .expect("boundaries after fill")
        .into_iter()
        .map(|l| l.len())
        .collect();
    remaining_lens.sort_unstable();
    assert_eq!(
        remaining_lens,
        vec![200, 320],
        "200-edge hole and 320-edge outer boundary must remain open"
    );
}
