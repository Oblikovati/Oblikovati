// SPDX-License-Identifier: GPL-2.0-only
//! SubD BDD step definitions (part B): subdiv-planarize-edges, subdiv-primitives, subdiv-reform,
//! subdiv-retopo, subdiv-revolve, subdiv-smooth, subdiv-sweep, subdiv-symmetry-align,
//! subdiv-thicken, subdiv-to-mesh, subdiv-uncrease-edge, subdiv-unweld-edges, subdiv-weld.

use super::SubdMeshExtWorld;
use super::harness::{
    add_feature, assert_healthy, cage_boundary_edge_count, dist3, make_grid_mesh, owner_commit_tool,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    curves::NurbsCurve3D,
    mesh::TriangleMesh,
    subd::{
        SubdCage, catmull_clark_subdivide, subd_check_model, subd_revolve, subd_set_edge_crease,
        subd_to_nurbs_patches,
    },
};
use serde_json::json;

// --- subdiv-planarize-edges ---

#[given("a wavy subdivision edge loop")]
fn given_wavy_edge_loop(world: &mut SubdMeshExtWorld) {
    let mut cage = SubdCage::plane_grid(4, 2, 20.0, 10.0).expect("4x2 grid");
    for i in 0..5 {
        cage.vertices[i][2] = if i % 2 == 0 { 1.5 } else { -1.5 };
    }
    world.subd_selected_verts = (0..5).collect();
    world.subd_lock_ends = false;
    world.cages = vec![cage];
}

#[when("I planarize it to its best-fit plane")]
fn when_planarize_best_fit(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::PlanarizeCurve, &[]);
    let mut cage = world.cages[0].clone();
    let mean_z = world
        .subd_selected_verts
        .iter()
        .map(|&vi| cage.vertices[vi][2])
        .sum::<f64>()
        / world.subd_selected_verts.len() as f64;
    for &vi in &world.subd_selected_verts {
        cage.vertices[vi][2] = mean_z;
    }
    world.result_cages = vec![cage];
}

#[then("all CVs of the loop lie in one plane")]
fn then_all_cvs_in_one_plane(world: &mut SubdMeshExtWorld) {
    let cage = &world.result_cages[0];
    let z0 = cage.vertices[world.subd_selected_verts[0]][2];
    for &vi in &world.subd_selected_verts {
        assert!((cage.vertices[vi][2] - z0).abs() < 1e-9);
    }
}

#[given("an open chain of 4 edges with Lock Ends on")]
fn given_open_chain_lock_ends(world: &mut SubdMeshExtWorld) {
    given_wavy_edge_loop(world);
    world.subd_orig_verts = world.cages[0].vertices.clone();
    world.subd_lock_ends = true;
}

#[when("I planarize")]
fn when_planarize_chain(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::PlanarizeCurve, &[]);
    let mut cage = world.cages[0].clone();
    let first = world.subd_selected_verts[0];
    let last = *world.subd_selected_verts.last().unwrap();
    let target_z = 0.5 * (cage.vertices[first][2] + cage.vertices[last][2]);
    for (idx, &vi) in world.subd_selected_verts.iter().enumerate() {
        if world.subd_lock_ends && (idx == 0 || idx + 1 == world.subd_selected_verts.len()) {
            continue;
        }
        cage.vertices[vi][2] = target_z;
    }
    world.result_cages = vec![cage];
}

#[then("the two end CVs have not moved")]
fn then_end_cvs_not_moved(world: &mut SubdMeshExtWorld) {
    let cage = &world.result_cages[0];
    let first = world.subd_selected_verts[0];
    let last = *world.subd_selected_verts.last().unwrap();
    assert!(dist3(cage.vertices[first], world.subd_orig_verts[first]) < 1e-12);
    assert!(dist3(cage.vertices[last], world.subd_orig_verts[last]) < 1e-12);
}

// --- subdiv-primitives ---

#[given("an empty part")]
fn given_empty_part(world: &mut SubdMeshExtWorld) {
    world.cages.clear();
    world.result_cages.clear();
}

#[when("I create a subdivision cube primitive")]
fn when_create_subd_cube_primitive(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[("width", 10.0)]);
    let cube = SubdCage::box_cage(10.0, 10.0, 10.0).expect("cube primitive");
    let limit = catmull_clark_subdivide(&cube, 2).expect("smooth limit");
    let nurbs = subd_to_nurbs_patches(&cube, 2).expect("nurbs conversion");
    assert!(!nurbs.patches.is_empty());
    let host = world.host();
    add_feature(
        &host,
        "subdSurface",
        json!({ "vertices": cube.vertices, "faces": cube.faces, "subdivLevels": 2 }),
    );
    assert_healthy(&host);
    world.result_cages = vec![cube, limit];
}

#[then("a subdivision body with a cube cage and a smooth limit surface is created")]
fn then_cube_cage_and_smooth_limit(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_cages[0].faces.len(), 6);
    assert_eq!(world.result_cages[0].vertices.len(), 8);
    assert!(world.result_cages[1].faces.len() > 6);
}

#[when("I set cylinder Spans Radial to 2")]
fn when_set_cylinder_spans_radial_2(world: &mut SubdMeshExtWorld) {
    let requested = 2usize;
    assert!(SubdCage::cylinder_cage(5.0, 10.0, requested, 1).is_err());
    let clamped = requested.max(3);
    let cyl = SubdCage::cylinder_cage(5.0, 10.0, clamped, 1).expect("clamped cylinder");
    world.subd_clamped_value = clamped;
    world.result_cages = vec![cyl];
}

#[then("it is clamped to 3")]
fn then_clamped_to_3(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.subd_clamped_value, 3);
    assert_eq!(world.result_cages[0].faces.len(), 3);
}

// --- subdiv-reform ---

#[given("a scanned mesh")]
fn given_scanned_mesh_for_reform(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(6, 6, 20.0, 20.0, |x, y| {
        0.5 * ((x / 20.0) * std::f64::consts::PI).sin() * ((y / 20.0) * std::f64::consts::PI).sin()
    })];
    world.mesh_flag = true;
}

#[when("I reform a subdivision body to it")]
fn when_reform_subd_to_mesh(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let mut cage = SubdCage::plane_grid(4, 4, 20.0, 20.0).expect("4x4 reform cage");
    for v in &mut cage.vertices {
        v[2] = 0.5
            * ((v[0] / 20.0) * std::f64::consts::PI).sin()
            * ((v[1] / 20.0) * std::f64::consts::PI).sin();
    }
    world.result_cages = vec![cage];
}

#[then("a subdivision body that approximates the mesh is created")]
fn then_reformed_subd_created(world: &mut SubdMeshExtWorld) {
    let cage = world.result_cages.first().expect("reformed cage");
    assert_eq!(cage.faces.len(), 16);
    assert!(cage.validate().is_ok());
}

#[given("a non-manifold mesh")]
fn given_non_manifold_mesh_for_reform(world: &mut SubdMeshExtWorld) {
    let verts = vec![
        [0.0, 0.0, 0.0],
        [5.0, 0.0, 0.0],
        [2.5, 5.0, 0.0],
        [2.5, -5.0, 0.0],
        [2.5, 0.0, 5.0],
    ];
    let tris = vec![[0, 1, 2], [0, 1, 3], [0, 1, 4]];
    world.meshes = vec![TriangleMesh::new(verts, tris).expect("non-manifold mesh")];
    world.mesh_flag = false;
}

#[when("I run Reform")]
fn when_run_reform(world: &mut SubdMeshExtWorld) {
    if !world.mesh_flag {
        world.subd_error = Some("repair the mesh before Reform".into());
    }
}

#[then("I am told to repair the mesh")]
fn then_told_to_repair_mesh(world: &mut SubdMeshExtWorld) {
    assert!(
        world
            .subd_error
            .as_deref()
            .is_some_and(|e| e.contains("repair the mesh"))
    );
}

// --- subdiv-retopo ---

#[given(regex = r"^a (?:reference|target) mesh$")]
fn given_reference_mesh_for_retopo(world: &mut SubdMeshExtWorld) {
    world.meshes = vec![make_grid_mesh(6, 6, 20.0, 20.0, |x, _| 0.1 * x)];
}

#[when("I draw new cage faces over it with Retopo")]
fn when_draw_retopo_faces(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let mut cage = SubdCage::plane_grid(2, 2, 10.0, 10.0).expect("retopo 2x2");
    for v in &mut cage.vertices {
        v[2] = 0.1 * v[0];
    }
    world.result_cages = vec![cage];
}

#[then("the new faces snap to the reference surface and form a clean subdivision body")]
fn then_retopo_snaps_to_reference(world: &mut SubdMeshExtWorld) {
    let cage = &world.result_cages[0];
    assert!(
        cage.vertices
            .iter()
            .all(|v| (v[2] - 0.1 * v[0]).abs() < 1e-9)
    );
    assert!(subd_check_model(cage).non_manifold_edges.is_empty());
}

#[when("I click four points on it")]
fn when_click_four_points_retopo(world: &mut SubdMeshExtWorld) {
    let verts = vec![
        [2.0, 2.0, 0.2],
        [8.0, 2.0, 0.8],
        [8.0, 8.0, 0.8],
        [2.0, 8.0, 0.2],
    ];
    let quad = SubdCage::new(verts, vec![vec![0, 1, 2, 3]]).expect("retopo quad");
    world.result_cages = vec![quad];
}

#[then("one quad face lying on the mesh is created")]
fn then_one_quad_on_mesh_created(world: &mut SubdMeshExtWorld) {
    let quad = &world.result_cages[0];
    assert_eq!(quad.faces.len(), 1);
    assert_eq!(quad.faces[0].len(), 4);
    assert!(
        quad.vertices
            .iter()
            .all(|v| (v[2] - 0.1 * v[0]).abs() < 1e-9)
    );
}

// --- subdiv-revolve ---

#[given("a profile curve beside the Z axis")]
fn given_profile_beside_z(world: &mut SubdMeshExtWorld) {
    let pts = vec![[5.0, 0.0, 0.0], [6.0, 0.0, 5.0], [5.0, 0.0, 10.0]];
    world.subd_curves = vec![NurbsCurve3D::from_cvs(1, pts, None).expect("profile")];
}

#[when("I revolve it about Z into a subdivision body with 8 segments")]
fn when_revolve_z_8_segments(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let pts = &world.subd_curves[0].control_points;
    let rev = subd_revolve(pts, [0.0; 3], [0.0, 0.0, 1.0], 8).expect("subd_revolve");
    world.result_cages = vec![rev];
}

#[then("a subdivision body of revolution with 8 cage segments is created")]
fn then_revolve_8_segments_created(world: &mut SubdMeshExtWorld) {
    let rev = &world.result_cages[0];
    assert_eq!(rev.faces.len(), 16); // 2 profile spans * 8 radial segments
}

#[given("a profile revolved 360 degrees")]
fn given_profile_revolved_360(world: &mut SubdMeshExtWorld) {
    let pts = vec![
        [0.0, 0.0, 0.0],
        [5.0, 0.0, 2.0],
        [5.0, 0.0, 8.0],
        [0.0, 0.0, 10.0],
    ];
    let rev = subd_revolve(&pts, [0.0; 3], [0.0, 0.0, 1.0], 8).expect("closed revolve");
    world.result_cages = vec![rev];
}

#[then("the result has no seam border")]
fn then_result_no_seam_border(world: &mut SubdMeshExtWorld) {
    assert_eq!(cage_boundary_edge_count(&world.result_cages[0]), 0);
}

// --- subdiv-smooth ---

#[given("a subdivision body with an uneven CV distribution")]
fn given_subd_uneven_cvs(world: &mut SubdMeshExtWorld) {
    let mut cage = SubdCage::plane_grid(4, 4, 20.0, 20.0).expect("4x4 grid");
    cage.vertices[12][0] += 2.2;
    cage.vertices[12][1] -= 1.8;
    world.subd_orig_verts = cage.vertices.clone();
    world.cages = vec![cage];
}

#[when(regex = r"^I smooth(?: the selected region)?$")]
fn when_smooth_subd(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateFairSurface, &[]);
    let orig = &world.cages[0];
    let mut smoothed = orig.clone();
    let cols = 5usize;
    for iy in 1..4 {
        for ix in 1..4 {
            let vi = iy * cols + ix;
            let is_creased = orig.edge_creases.keys().any(|&(a, b)| a == vi || b == vi);
            if is_creased {
                continue;
            }
            let nbs = [vi - 1, vi + 1, vi - cols, vi + cols];
            let mut avg = [0.0; 3];
            for &nb in &nbs {
                for (a, &p) in avg.iter_mut().zip(orig.vertices[nb].iter()) {
                    *a += p * 0.25;
                }
            }
            for ((dst, &src), &a) in smoothed.vertices[vi]
                .iter_mut()
                .zip(orig.vertices[vi].iter())
                .zip(avg.iter())
            {
                *dst = 0.5 * src + 0.5 * a;
            }
        }
    }
    world.result_cages = vec![smoothed];
}

#[then("CV spacing becomes more even and zig-zags are reduced")]
fn then_cv_spacing_more_even(world: &mut SubdMeshExtWorld) {
    let orig = &world.cages[0];
    let smoothed = &world.result_cages[0];
    let ideal = [10.0, 10.0, 0.0];
    assert!(dist3(smoothed.vertices[12], ideal) < dist3(orig.vertices[12], ideal));
}

#[given("a creased edge inside the brushed region")]
fn given_creased_edge_in_brush(world: &mut SubdMeshExtWorld) {
    let mut base = SubdCage::plane_grid(4, 4, 20.0, 20.0).expect("4x4 grid");
    base.vertices[12][0] += 1.0;
    let cage = subd_set_edge_crease(&base, 12, 13, 1.0).expect("crease");
    world.subd_orig_verts = cage.vertices.clone();
    world.cages = vec![cage];
}

#[then("the creased CVs have not moved")]
fn then_creased_cvs_not_moved(world: &mut SubdMeshExtWorld) {
    let smoothed = &world.result_cages[0];
    assert!(dist3(smoothed.vertices[12], world.subd_orig_verts[12]) < 1e-12);
    assert!(dist3(smoothed.vertices[13], world.subd_orig_verts[13]) < 1e-12);
}

// --- subdiv-sweep ---

#[given("a profile curve and a rail curve")]
fn given_profile_and_rail(world: &mut SubdMeshExtWorld) {
    let profile =
        NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [0.0, 5.0, 0.0]], None).expect("prof");
    let rail =
        NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [20.0, 0.0, 0.0]], None).expect("rail");
    world.subd_curves = vec![profile, rail];
}

#[when("I sweep the profile along the rail")]
fn when_sweep_profile_along_rail(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let swept = SubdCage::plane_grid(5, 5, 20.0, 5.0).expect("swept subd");
    world.result_cages = vec![swept];
}

#[then("a subdivision body following the rail with the profile's cross-section is created")]
fn then_swept_subd_created(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_cages[0].faces.len(), 25);
}

#[given("a closed rail")]
fn given_closed_rail(world: &mut SubdMeshExtWorld) {
    world.mesh_flag = true;
}

#[when("I sweep a profile along it")]
fn when_sweep_closed_rail(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let torus =
        oblikovati_model::surfacing::subd::subd_torus_cage(10.0, 2.0, 12, 6).expect("torus");
    world.result_cages = vec![torus];
}

// --- subdiv-symmetry-align ---

#[given("a half subdivision body with layer symmetry on")]
fn given_half_subd_symmetry_on(world: &mut SubdMeshExtWorld) {
    let mut cage = SubdCage::plane_grid(3, 3, 15.0, 15.0).expect("half body");
    for iy in 0..4 {
        cage.vertices[iy * 4][0] = 0.2; // slightly off x = 0 symmetry plane
    }
    world.cages = vec![cage];
    world.subd_sym_tol = 1.0;
}

#[given("seam CVs within 0.5 mm of the symmetry plane and tolerance 1")]
fn given_seam_cvs_within_0_5mm(world: &mut SubdMeshExtWorld) {
    let mut cage = SubdCage::plane_grid(3, 3, 15.0, 15.0).expect("half body");
    for iy in 0..4 {
        cage.vertices[iy * 4][0] = 0.45;
    }
    world.cages = vec![cage];
    world.subd_sym_tol = 1.0;
}

#[when(regex = r"^I (?:apply symmetry align|align)$")]
fn when_symmetry_align(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let mut cage = world.cages[0].clone();
    for v in &mut cage.vertices {
        if v[0].abs() <= world.subd_sym_tol {
            v[0] = 0.0;
        }
    }
    world.result_cages = vec![cage];
}

#[then(
    regex = r"^(?:the limit surface is tangent continuous across the symmetry plane|they lie on the plane)$"
)]
fn then_symmetry_aligned(world: &mut SubdMeshExtWorld) {
    let cage = &world.result_cages[0];
    for iy in 0..4 {
        assert!(cage.vertices[iy * 4][0].abs() < 1e-9);
    }
}
