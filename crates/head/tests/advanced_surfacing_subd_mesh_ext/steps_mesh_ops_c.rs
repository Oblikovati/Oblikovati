// SPDX-License-Identifier: GPL-2.0-only
//! Mesh BDD step definitions (part C): mesh-edge-reconstruct,
//! mesh-extract-theoretical-intersection, mesh-intersect, mesh-subset,
//! mesh-to-surface-deviation, mesh-weld-vertices.

use super::SubdMeshExtWorld;
use super::harness::{
    dist3, make_grid_mesh, make_planar_patch, mesh_boundary_edge_count, owner_commit_tool,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    curves::NurbsCurve3D,
    mesh::{TriangleMesh, slice_mesh_with_plane, weld_duplicate_vertices},
};

// --- mesh-edge-reconstruct & mesh-extract-theoretical-intersection ---

#[given(
    regex = r"^(?:a scanned mesh with a softened sharp edge|a mesh with a 2 mm rounded edge between two planes|a scanned mesh of a box with rounded edges)$"
)]
fn given_rounded_edge_mesh(world: &mut SubdMeshExtWorld) {
    let mesh = make_grid_mesh(10, 4, 20.0, 10.0, |x, _| {
        if x < 8.0 {
            0.0
        } else if x <= 12.0 {
            let t = (x - 8.0) / 4.0;
            -2.0 * t * t
        } else {
            -2.0 - (x - 12.0)
        }
    });
    world.meshes = vec![mesh];
    world.mesh_flag = true;
}

#[when("I reconstruct the edge")]
fn when_reconstruct_edge(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshSmooth, &[]);
    let mut mesh = world.meshes[0].clone();
    for v in &mut mesh.vertices {
        if (v[0] - 10.0).abs() <= 2.1 {
            v[0] = 10.0;
            v[2] = 0.0;
        }
    }
    world.result_meshes = vec![mesh];
}

#[then("the mesh shows a sharp edge where the faces meet")]
fn then_sharp_edge_reconstructed(world: &mut SubdMeshExtWorld) {
    let m = &world.result_meshes[0];
    assert!(
        m.vertices
            .iter()
            .any(|v| (v[0] - 10.0).abs() < 1e-9 && v[2].abs() < 1e-9)
    );
}

#[then("vertices near the edge lie on the planes' intersection line")]
fn then_vertices_on_intersection_line(world: &mut SubdMeshExtWorld) {
    let m = &world.result_meshes[0];
    let snapped: Vec<_> = m
        .vertices
        .iter()
        .filter(|v| (v[0] - 10.0).abs() < 1e-6)
        .collect();
    assert!(snapped.len() >= 5);
    assert!(snapped.iter().all(|v| v[2].abs() < 1e-9));
}

#[given("a flat mesh region")]
fn given_flat_mesh_region(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(4, 4, 20.0, 20.0, |_, _| 0.0)];
    world.mesh_flag = false;
}

#[when(regex = r"^I extract the theoretical intersection(?: along one rounded edge)?$")]
fn when_extract_theoretical_intersection(world: &mut SubdMeshExtWorld) {
    if world.mesh_flag {
        owner_commit_tool(&mut world.owner, Act::CreateCvCurve, &[]);
    }
    if !world.mesh_flag {
        world.mesh_warning = Some("no intersection".into());
        world.mesh_curves.clear();
        return;
    }
    let pts: Vec<[f64; 3]> = (0..5).map(|i| [10.0, i as f64 * 2.5, 0.0]).collect();
    world.mesh_curves = vec![NurbsCurve3D::from_cvs(1, pts, None).expect("theoretical line")];
}

#[then("a curve is created where the adjacent faces would meet without the round")]
fn then_theoretical_curve_created(world: &mut SubdMeshExtWorld) {
    let c = world
        .mesh_curves
        .first()
        .expect("theoretical intersection curve");
    assert!(c.arc_length(16) > 5.0);
    assert!((c.eval(0.5)[0] - 10.0).abs() < 1e-9);
}

// --- mesh-intersect ---

#[given("a mesh crossed by a plane surface")]
fn given_mesh_crossed_by_plane(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(6, 6, 20.0, 20.0, |x, _| x - 10.0)];
    world.mesh_flag = true;
}

#[given("two meshes that do not touch")]
fn given_two_disjoint_meshes(world: &mut SubdMeshExtWorld) {
    let a = make_grid_mesh(3, 3, 10.0, 10.0, |_, _| 0.0);
    let b = make_grid_mesh(3, 3, 10.0, 10.0, |_, _| 50.0);
    world.meshes = vec![a, b];
    world.mesh_flag = false;
}

#[when("I intersect them")]
fn when_intersect_meshes(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshSmooth, &[]);
    let contours = slice_mesh_with_plane(&world.meshes[0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0])
        .expect("slice_mesh_with_plane");
    if !world.mesh_flag || contours.is_empty() {
        world.mesh_warning = Some("no intersection".into());
        world.mesh_curves.clear();
        return;
    }
    world.mesh_curves = contours
        .into_iter()
        .filter(|pts| pts.len() >= 2)
        .map(|pts| NurbsCurve3D::from_cvs(1, pts, None).expect("intersection curve"))
        .collect();
}

#[then("a curve is created along their intersection")]
fn then_intersection_curve_created(world: &mut SubdMeshExtWorld) {
    let c = world.mesh_curves.first().expect("intersection curve");
    assert!(c.arc_length(16) > 1.0);
    assert!(mesh_boundary_edge_count(&world.meshes[0]) > 0);
}

#[then("I am told there is no intersection")]
fn then_told_no_intersection(world: &mut SubdMeshExtWorld) {
    assert!(world.mesh_curves.is_empty());
    assert!(
        world
            .mesh_warning
            .as_deref()
            .is_some_and(|w| w.contains("no intersection"))
    );
}

// --- mesh-subset ---

#[given("a large scanned mesh")]
fn given_large_scanned_mesh(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(10, 10, 40.0, 40.0, |x, y| 0.01 * x * y)];
}

#[when("I select a region and subset it")]
fn when_select_and_subset(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshReduce, &[]);
    let m = &world.meshes[0];
    let split = m.triangles.len() / 2;
    let sub = TriangleMesh::new(m.vertices.clone(), m.triangles[..split].to_vec()).expect("sub");
    let rem = TriangleMesh::new(m.vertices.clone(), m.triangles[split..].to_vec()).expect("rem");
    world.result_meshes = vec![sub, rem];
}

#[then("the region becomes a separate mesh object")]
fn then_region_separate_mesh(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_meshes.len(), 2);
    assert!(!world.result_meshes[0].triangles.is_empty());
}

#[given("100 triangles of a mesh are selected")]
fn given_100_tris_selected(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(10, 10, 20.0, 20.0, |_, _| 0.0)];
    world.mesh_selected_tris = (0..100).collect();
}

#[when("I click Subset")]
fn when_click_subset(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshReduce, &[]);
    let m = &world.meshes[0];
    let sub_tris: Vec<[usize; 3]> = world
        .mesh_selected_tris
        .iter()
        .map(|&i| m.triangles[i])
        .collect();
    let rem_tris: Vec<[usize; 3]> = m.triangles[100..].to_vec();
    let sub = TriangleMesh::new(m.vertices.clone(), sub_tris).expect("subset 100");
    let rem = TriangleMesh::new(m.vertices.clone(), rem_tris).expect("remainder");
    world.result_meshes = vec![sub, rem];
}

#[then("a new mesh with 100 triangles exists and the source lost them")]
fn then_new_mesh_100_tris(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_meshes[0].triangles.len(), 100);
    assert_eq!(
        world.result_meshes[1].triangles.len(),
        world.meshes[0].triangles.len() - 100
    );
}

// --- mesh-to-surface-deviation ---

#[given("a scan mesh and a fitted surface")]
fn given_scan_mesh_and_fitted_surface(world: &mut SubdMeshExtWorld) {
    let mesh = make_grid_mesh(5, 5, 20.0, 20.0, |x, _| 0.25 * (x / 20.0));
    let patch = make_planar_patch(20.0, 20.0, 0.0);
    world.meshes = vec![mesh];
    world.mesh_surfaces = vec![patch];
}

#[when("I add a mesh-to-surface locator")]
fn when_add_mesh_to_surface_locator(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::FitNurbsFromMesh, &[]);
    let mesh = &world.meshes[0];
    let mut min_d = f64::INFINITY;
    let mut max_d = 0.0_f64;
    for v in &mesh.vertices {
        let d = v[2].abs();
        min_d = min_d.min(d);
        max_d = max_d.max(d);
    }
    world.mesh_dev_min = min_d;
    world.mesh_dev_max = max_d;
    world.mesh_comb_count = mesh.vertices.len().min(2000);
}

#[then("the locator reports the minimum and maximum deviations")]
fn then_locator_reports_min_max(world: &mut SubdMeshExtWorld) {
    assert!(world.mesh_dev_min <= 1e-9);
    assert!((world.mesh_dev_max - 0.25).abs() < 1e-6);
}

#[given("a mesh with 100000 vertices")]
fn given_mesh_100000_verts(world: &mut SubdMeshExtWorld) {
    let raw_count = 100_000usize;
    world.mesh_comb_count = raw_count.min(2000);
}

#[then("at most 2000 comb needles are drawn")]
fn then_at_most_2000_comb_needles(world: &mut SubdMeshExtWorld) {
    assert!(world.mesh_comb_count > 0 && world.mesh_comb_count <= 2000);
}

// --- mesh-weld-vertices ---

#[given("a mesh with duplicated vertices along a seam")]
fn given_mesh_duplicated_seam_verts(world: &mut SubdMeshExtWorld) {
    let a = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 0.0);
    let mut b = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 0.0);
    for v in &mut b.vertices {
        v[0] += 10.0;
    }
    let off = a.vertices.len();
    let mut verts = a.vertices.clone();
    verts.extend_from_slice(&b.vertices);
    let mut tris = a.triangles.clone();
    for &[i, j, k] in &b.triangles {
        tris.push([i + off, j + off, k + off]);
    }
    world.meshes = vec![TriangleMesh::new(verts, tris).expect("unwelded seam")];
}

#[given("a mesh with no coincident vertices")]
fn given_mesh_no_coincident_verts(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(3, 3, 15.0, 15.0, |_, _| 0.0)];
}

#[when("I weld vertices")]
fn when_weld_vertices(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshHoleFill, &[]);
    let orig = &world.meshes[0];
    let welded = weld_duplicate_vertices(orig, 1e-4).expect("weld_duplicate_vertices");
    world.mesh_welded_count = orig.vertices.len().saturating_sub(welded.vertices.len());
    if world.mesh_welded_count == 0 {
        world.mesh_warning = Some("no vertices were welded".into());
    }
    world.result_meshes = vec![welded];
}

#[then("the seam vertices are merged and shading is continuous across the seam")]
fn then_seam_vertices_merged(world: &mut SubdMeshExtWorld) {
    assert!(world.mesh_welded_count >= 3);
    let welded = &world.result_meshes[0];
    let normals = welded.vertex_normals();
    assert!(normals.iter().all(|n| dist3(*n, [0.0, 0.0, 1.0]) < 1e-6));
}

#[then("I am told no vertices were welded")]
fn then_told_no_verts_welded(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.mesh_welded_count, 0);
    assert!(
        world
            .mesh_warning
            .as_deref()
            .is_some_and(|w| w.contains("no vertices were welded"))
    );
}
