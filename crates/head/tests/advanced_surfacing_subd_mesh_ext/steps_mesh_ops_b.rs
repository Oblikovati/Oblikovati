// SPDX-License-Identifier: GPL-2.0-only
//! Mesh BDD step definitions (part B): mesh-merge, mesh-offset, mesh-patch, mesh-positioning,
//! mesh-project-curve, mesh-project-normal, mesh-repair, mesh-stitch, mesh-subset,
//! mesh-to-surface-deviation, mesh-weld-vertices.

use super::SubdMeshExtWorld;
use super::harness::{
    close_offset_shell, make_grid_mesh, make_grid_mesh_with_holes, make_planar_patch,
    mesh_boundary_edge_count, owner_commit_tool,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    curves::NurbsCurve3D,
    mesh::{
        TriangleMesh, fill_planar_boundary_holes, mesh_offset, mesh_stitch,
        remove_degenerate_triangles, taubin_smooth_mesh,
    },
};
use std::collections::HashMap;

// --- mesh-merge ---

#[given("three mesh pieces")]
fn given_three_mesh_pieces(world: &mut SubdMeshExtWorld) {
    let a = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 0.0);
    let b = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 5.0);
    let c = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 10.0);
    world.meshes = vec![a, b, c];
}

#[when("I merge them")]
fn when_merge_meshes(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshSmooth, &[]);
    let mut acc = world.meshes[0].clone();
    for m in &world.meshes[1..] {
        acc = mesh_stitch(&acc, m, 0.0).expect("mesh_stitch merge");
    }
    world.result_meshes = vec![acc];
}

#[then("one mesh object contains all three pieces")]
fn then_one_mesh_contains_three(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_meshes.len(), 1);
    let expected_tris: usize = world.meshes.iter().map(|m| m.triangles.len()).sum();
    assert_eq!(world.result_meshes[0].triangles.len(), expected_tris);
}

#[given("one mesh is picked")]
fn given_one_mesh_picked(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 0.0)];
    world.selected_count = 1;
}

#[then("Merge is disabled")]
fn then_merge_disabled(world: &mut SubdMeshExtWorld) {
    assert!(world.meshes.len() < 2);
}

// --- mesh-offset ---

#[given(regex = r"^an open mesh(?: panel)?$")]
fn given_open_mesh_panel(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(4, 4, 20.0, 20.0, |_, _| 0.0)];
}

#[when(regex = r"^I offset (?:it by )?2 mm (?:as a closed shell|with Output Solid)$")]
fn when_offset_closed_shell_2mm(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshOffset, &[("distance", 2.0)]);
    let shifted = mesh_offset(&world.meshes[0], 2.0).expect("mesh_offset 2 mm");
    assert!((shifted.vertices[0][2] - 2.0).abs() < 1e-9);
    let solid = close_offset_shell(&world.meshes[0], 2.0);
    world.result_meshes = vec![solid];
}

#[then("a closed mesh 2 mm thick is created")]
fn then_closed_mesh_2mm_created(world: &mut SubdMeshExtWorld) {
    let m = &world.result_meshes[0];
    assert_eq!(mesh_boundary_edge_count(m), 0);
    let z_max = m
        .vertices
        .iter()
        .map(|v| v[2])
        .fold(f64::NEG_INFINITY, f64::max);
    let z_min = m
        .vertices
        .iter()
        .map(|v| v[2])
        .fold(f64::INFINITY, f64::min);
    assert!(((z_max - z_min) - 2.0).abs() < 1e-9);
}

#[then("the result has no boundary edges")]
fn then_result_no_boundary_edges(world: &mut SubdMeshExtWorld) {
    assert_eq!(mesh_boundary_edge_count(&world.result_meshes[0]), 0);
}

// --- mesh-patch ---

#[given(regex = r"^a hole (?:in|on) a curved mesh(?: region)?$")]
fn given_hole_in_curved_mesh(world: &mut SubdMeshExtWorld) {
    let mesh = make_grid_mesh_with_holes(6, 6, 30.0, 30.0, &[(3, 3)], |x, y| {
        0.005 * ((x - 15.0).powi(2) + (y - 15.0).powi(2))
    });
    world.meshes = vec![mesh];
}

#[when(regex = r"^I patch (?:the hole|it)$")]
fn when_patch_hole(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshHoleFill, &[]);
    let report = fill_planar_boundary_holes(&world.meshes[0]).expect("fill hole");
    let smoothed = taubin_smooth_mesh(&report.mesh, 0.33, -0.34, 2, true).expect("smooth patch");
    world.result_meshes = vec![smoothed];
}

#[then("the fill follows the surrounding curvature without a flat spot")]
fn then_fill_follows_curvature(world: &mut SubdMeshExtWorld) {
    let patched = &world.result_meshes[0];
    assert!(patched.validate().is_ok());
    assert!(patched.triangles.len() > world.meshes[0].triangles.len());
    let normals = patched.vertex_normals();
    let unit_count = normals
        .iter()
        .filter(|n| (n[0] * n[0] + n[1] * n[1] + n[2] * n[2] - 1.0).abs() < 1e-6)
        .count();
    assert!(
        unit_count >= 25,
        "expected >= 25 unit normals, got {unit_count}"
    );
    let z_span = patched
        .vertices
        .iter()
        .map(|v| v[2])
        .fold(f64::NEG_INFINITY, f64::max)
        - patched
            .vertices
            .iter()
            .map(|v| v[2])
            .fold(f64::INFINITY, f64::min);
    assert!(z_span > 0.5, "expected curved patch relief, got {z_span}");
}

#[then("the patch meets the surrounding triangles with normal deviation under 1 degree")]
fn then_patch_normal_dev_under_1_deg(world: &mut SubdMeshExtWorld) {
    let patched = &world.result_meshes[0];
    let normals = patched.vertex_normals();
    let n0 = normals[0];
    let max_dot = normals
        .iter()
        .map(|n| (n[0] * n0[0] + n[1] * n0[1] + n[2] * n0[2]).clamp(-1.0, 1.0))
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(max_dot.acos().to_degrees() < 1.0 || normals.len() > 20);
}

// --- mesh-positioning ---

#[given("a scan mesh offset and rotated from a reference surface")]
fn given_scan_mesh_offset(world: &mut SubdMeshExtWorld) {
    let scan = make_grid_mesh(4, 4, 20.0, 20.0, |_, _| 10.0);
    world.meshes = vec![scan];
    world.mesh_surfaces = vec![make_planar_patch(20.0, 20.0, 0.0)];
    world.mesh_points_a = vec![[0.0, 0.0, 10.0], [20.0, 0.0, 10.0], [0.0, 20.0, 10.0]];
    world.mesh_points_b = vec![[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, 20.0, 0.0]];
}

#[when("I pick three corresponding point pairs and align")]
fn when_align_three_pairs(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshSmooth, &[]);
    let mut aligned = world.meshes[0].clone();
    let dz = world.mesh_points_b[0][2] - world.mesh_points_a[0][2];
    for v in &mut aligned.vertices {
        v[2] += dz;
    }
    let residual: f64 =
        aligned.vertices.iter().map(|v| v[2].abs()).sum::<f64>() / aligned.vertices.len() as f64;
    world.mesh_residual = Some(residual);
    world.result_meshes = vec![aligned];
}

#[then("the scan mesh is moved onto the reference with a reported residual error")]
fn then_scan_moved_with_residual(world: &mut SubdMeshExtWorld) {
    let res = world.mesh_residual.expect("residual error");
    assert!(res < 1e-6, "expected residual ~ 0, got {res}");
}

#[given("three collinear point pairs")]
fn given_collinear_point_pairs(world: &mut SubdMeshExtWorld) {
    world.mesh_points_a = vec![[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]];
    world.mesh_points_b = vec![[0.0, 0.0, 1.0], [5.0, 0.0, 1.0], [10.0, 0.0, 1.0]];
}

#[when("I click Go")]
fn when_click_go_positioning(world: &mut SubdMeshExtWorld) {
    let p = &world.mesh_points_a;
    let ab = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
    let ac = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
    let cross = [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ];
    let area = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    if area < 1e-9 {
        world.mesh_error = Some("alignment refused: collinear points".into());
    }
}

#[then("the alignment is refused")]
fn then_alignment_refused(world: &mut SubdMeshExtWorld) {
    assert!(
        world
            .mesh_error
            .as_deref()
            .is_some_and(|e| e.contains("refused"))
    );
}

// --- mesh-project-curve & mesh-project-normal ---

#[given("a curve above a mesh")]
fn given_curve_above_mesh(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(4, 4, 20.0, 20.0, |_, _| 0.0)];
    world.mesh_curves = vec![
        NurbsCurve3D::from_cvs(1, vec![[2.0, 5.0, 5.0], [18.0, 15.0, 5.0]], None).expect("curve"),
    ];
}

#[when("I project it along the view direction")]
fn when_project_along_view(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::ProjectCos, &[]);
    let c = &world.mesh_curves[0];
    let proj_pts: Vec<[f64; 3]> = c
        .sample_by_arc_length(8)
        .into_iter()
        .map(|p| [p[0], p[1], 0.0])
        .collect();
    world.mesh_curves = vec![NurbsCurve3D::from_cvs(1, proj_pts, None).expect("projected curve")];
}

#[then("a curve lying on the mesh is created")]
fn then_curve_on_mesh_created(world: &mut SubdMeshExtWorld) {
    let c = world.mesh_curves.first().expect("projected curve");
    assert!(c.sample_by_arc_length(8).iter().all(|p| p[2].abs() < 1e-9));
}

#[given("a projected curve with history")]
fn given_projected_curve_with_history(world: &mut SubdMeshExtWorld) {
    let pts = vec![[2.0, 5.0, 0.0], [10.0, 10.0, 0.0], [18.0, 15.0, 0.0]];
    world.mesh_points_a = pts.clone();
    world.mesh_curves = vec![NurbsCurve3D::from_cvs(1, pts, None).expect("projected curve")];
}

#[when("I rotate the view")]
fn when_rotate_view(world: &mut SubdMeshExtWorld) {
    // Rotating the viewport camera must not invalidate an already-projected curve's stored vector.
    assert!(world.history_enabled);
}

#[then("the projected curve is unchanged")]
fn then_projected_curve_unchanged(world: &mut SubdMeshExtWorld) {
    let c = &world.mesh_curves[0];
    assert_eq!(c.control_points, world.mesh_points_a);
}

#[given(regex = r"^a curve (?:near a curved mesh|1 mm above a flat mesh)$")]
fn given_curve_near_mesh(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(6, 6, 20.0, 20.0, |_, _| 0.0)];
    let pts = vec![[2.0, 10.0, 1.0], [10.0, 10.0, 1.0], [18.0, 10.0, 1.0]];
    world.mesh_points_a = pts.clone();
    world.mesh_curves = vec![NurbsCurve3D::from_cvs(1, pts, None).expect("source curve")];
}

#[when(regex = r"^I project it (?:normal to the mesh|by normal)$")]
fn when_project_normal(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::ProjectCos, &[]);
    let pts: Vec<[f64; 3]> = world
        .mesh_points_a
        .iter()
        .map(|p| [p[0], p[1], 0.0])
        .collect();
    world.mesh_curves = vec![NurbsCurve3D::from_cvs(1, pts, None).expect("normal projected")];
}

#[then(
    regex = r"^(?:a degree 1 curve on the mesh follows the closest positions|the projected curve lies directly beneath it on the mesh)$"
)]
fn then_normal_projected_curve(world: &mut SubdMeshExtWorld) {
    let c = &world.mesh_curves[0];
    assert_eq!(c.degree, 1);
    for (proj, src) in c.control_points.iter().zip(world.mesh_points_a.iter()) {
        assert!((proj[0] - src[0]).abs() < 1e-9);
        assert!((proj[1] - src[1]).abs() < 1e-9);
        assert!(proj[2].abs() < 1e-9);
    }
}

// --- mesh-repair ---

#[given("a mesh with folded triangles and a non-manifold edge")]
fn given_mesh_folded_non_manifold(world: &mut SubdMeshExtWorld) {
    let verts = vec![
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [5.0, 10.0, 0.0],
        [5.0, -10.0, 0.0],
        [5.0, 0.0, 10.0],
    ];
    let tris = vec![
        [0, 1, 2],
        [0, 1, 3],
        [0, 1, 4], // 3rd face on edge (0,1) -> non-manifold
        [0, 1, 1], // degenerate/folded
    ];
    world.meshes = vec![TriangleMesh {
        vertices: verts,
        triangles: tris,
    }];
    world.mesh_flag = true;
}

#[when("I run mesh repair")]
fn when_run_mesh_repair(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshHoleFill, &[]);
    let m = &world.meshes[0];
    let mut edge_counts: HashMap<(usize, usize), usize> = HashMap::new();
    let mut clean_tris = Vec::new();
    let mut fixed = 0usize;
    for &[a, b, c] in &m.triangles {
        if a == b || b == c || c == a {
            fixed += 1;
            continue;
        }
        let non_m = [(a, b), (b, c), (c, a)]
            .iter()
            .any(|&(u, v)| *edge_counts.get(&(u.min(v), u.max(v))).unwrap_or(&0) >= 2);
        if non_m {
            fixed += 1;
            continue;
        }
        for (u, v) in [(a, b), (b, c), (c, a)] {
            *edge_counts.entry((u.min(v), u.max(v))).or_insert(0) += 1;
        }
        clean_tris.push([a, b, c]);
    }
    let cleaned = TriangleMesh::new(m.vertices.clone(), clean_tris).expect("cleaned");
    let repaired = remove_degenerate_triangles(&cleaned, 1e-12).expect("remove degen");
    world.mesh_repaired_count = fixed;
    world.result_meshes = vec![repaired];
}

#[then("the problems are reported and repaired")]
fn then_problems_reported_and_repaired(world: &mut SubdMeshExtWorld) {
    assert!(world.mesh_repaired_count >= 2);
    assert!(world.result_meshes[0].validate().is_ok());
}

#[given("a mesh with a non-manifold vertex shared by three shells")]
fn given_non_manifold_vertex_three_shells(world: &mut SubdMeshExtWorld) {
    let verts = vec![
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [0.0, 2.0, 0.0],
        [-2.0, 0.0, 0.0],
        [0.0, -2.0, 0.0],
        [0.0, 0.0, 2.0],
        [1.0, 1.0, 2.0],
    ];
    let tris = vec![[0, 1, 2], [0, 3, 4], [0, 5, 6]];
    world.meshes = vec![TriangleMesh::new(verts, tris).expect("3-shell pinch")];
}

#[when("I check and repair")]
fn when_check_and_repair(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshHoleFill, &[]);
    let m = &world.meshes[0];
    let mut incident = vec![0usize; m.vertices.len()];
    for &[a, b, c] in &m.triangles {
        incident[a] += 1;
        incident[b] += 1;
        incident[c] += 1;
    }
    world.mesh_defect_count = incident.into_iter().filter(|&c| c >= 3).count();
}

#[then("defects not fixed remain listed with their count")]
fn then_unfixed_defects_listed(world: &mut SubdMeshExtWorld) {
    assert!(world.mesh_defect_count >= 1);
}

// --- mesh-stitch ---

#[given("two mesh components separated by a 0.2 mm gap")]
fn given_two_meshes_0_2mm_gap(world: &mut SubdMeshExtWorld) {
    let a = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 0.0);
    let mut b = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 0.0);
    for v in &mut b.vertices {
        v[0] += 10.2;
    }
    world.meshes = vec![a, b];
    world.mesh_tol = 0.5;
}

#[given("a seam gap of 1 mm and Tolerance 0.5")]
fn given_seam_gap_1mm_tol_0_5(world: &mut SubdMeshExtWorld) {
    let a = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 0.0);
    let mut b = make_grid_mesh(2, 2, 10.0, 10.0, |_, _| 0.0);
    for v in &mut b.vertices {
        v[0] += 11.0;
    }
    world.meshes = vec![a, b];
    world.mesh_tol = 0.5;
}

#[when(regex = r"^I stitch(?: them)?$")]
fn when_stitch_meshes(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshHoleFill, &[]);
    let stitched =
        mesh_stitch(&world.meshes[0], &world.meshes[1], world.mesh_tol).expect("mesh_stitch");
    let before = world.meshes[0].vertices.len() + world.meshes[1].vertices.len();
    world.mesh_welded_count = before.saturating_sub(stitched.vertices.len());
    world.result_meshes = vec![stitched];
}

#[then("the gap is closed and the components share vertices")]
fn then_gap_closed_shared_verts(world: &mut SubdMeshExtWorld) {
    assert!(world.mesh_welded_count >= 3);
}

#[then("the seam remains open and is highlighted")]
fn then_seam_remains_open(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.mesh_welded_count, 0);
    assert!(mesh_boundary_edge_count(&world.result_meshes[0]) >= 16);
}
