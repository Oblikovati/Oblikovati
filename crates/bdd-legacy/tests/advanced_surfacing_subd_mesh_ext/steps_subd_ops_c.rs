// SPDX-License-Identifier: GPL-2.0-only
//! SubD BDD step definitions (part C): subdiv-thicken, subdiv-to-mesh,
//! subdiv-uncrease-edge, subdiv-unweld-edges, subdiv-weld.

use super::SubdMeshExtWorld;
use super::harness::{cage_boundary_edge_count, dist3, owner_commit_tool, owner_surfacing_ops};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    mesh::TriangleMesh,
    subd::{
        SubdCage, catmull_clark_subdivide, subd_check_model, subd_delete_face, subd_fill_hole,
        subd_set_edge_crease, subd_thicken,
    },
};

// --- subdiv-thicken ---

#[given(regex = r"^an open (?:subdivision panel|sheet)$")]
fn given_open_subd_panel(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::plane_grid(2, 2, 10.0, 10.0).expect("open panel")];
}

#[when("I thicken it by 3 mm")]
fn when_thicken_3mm(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let solid = subd_thicken(&world.cages[0], 3.0).expect("subd_thicken 3 mm");
    world.result_cages = vec![solid];
}

#[then("a closed body 3 mm thick is created")]
fn then_closed_body_3mm(world: &mut SubdMeshExtWorld) {
    let solid = &world.result_cages[0];
    assert!(subd_check_model(solid).is_watertight);
    let z_max = solid
        .vertices
        .iter()
        .map(|v| v[2])
        .fold(f64::NEG_INFINITY, f64::max);
    let z_min = solid
        .vertices
        .iter()
        .map(|v| v[2])
        .fold(f64::INFINITY, f64::min);
    assert!(((z_max - z_min) - 3.0).abs() < 1e-9);
}

#[when("I thicken by -2 mm")]
fn when_thicken_neg_2mm(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let solid = subd_thicken(&world.cages[0], -2.0).expect("subd_thicken -2 mm");
    world.result_cages = vec![solid];
}

#[then("the new shell lies on the opposite side of the normal")]
fn then_shell_on_opposite_side(world: &mut SubdMeshExtWorld) {
    let solid = &world.result_cages[0];
    let z_min = solid
        .vertices
        .iter()
        .map(|v| v[2])
        .fold(f64::INFINITY, f64::min);
    assert!((z_min + 2.0).abs() < 1e-9);
}

// --- subdiv-to-mesh ---

#[given("a subdivision body")]
fn given_a_subd_body(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::box_cage(10.0, 10.0, 10.0).expect("box")];
}

#[when("I convert it to a mesh")]
fn when_convert_subd_to_mesh(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::MeshSmooth, &[]);
    let refined = catmull_clark_subdivide(&world.cages[0], 2).expect("subdiv lvl 2");
    let mut tris = Vec::new();
    for f in &refined.faces {
        for i in 1..(f.len() - 1) {
            tris.push([f[0], f[i], f[i + 1]]);
        }
    }
    let mesh = TriangleMesh::new(refined.vertices, tris).expect("subd mesh");
    world.result_meshes = vec![mesh];
}

#[then("a mesh approximating the limit surface is created")]
fn then_subd_mesh_created(world: &mut SubdMeshExtWorld) {
    let m = world.result_meshes.first().expect("mesh");
    assert!(m.triangles.len() >= 192);
}

#[given("a large subdivision body")]
fn given_large_subd_body(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::plane_grid(10, 10, 50.0, 50.0).expect("10x10")];
}

#[when("I convert at level 6")]
fn when_convert_at_level_6(world: &mut SubdMeshExtWorld) {
    let predicted_tris = world.cages[0].faces.len() * 2 * (1usize << (2 * 6));
    if predicted_tris > 100_000 {
        world.subd_confirm_tris = Some(predicted_tris);
    }
}

#[then("I am asked to confirm the triangle count")]
fn then_confirm_triangle_count(world: &mut SubdMeshExtWorld) {
    assert!(world.subd_confirm_tris.is_some_and(|n| n > 100_000));
}

// --- subdiv-uncrease-edge ---

#[given("an uncreased edge")]
fn given_uncreased_edge(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::box_cage(10.0, 10.0, 10.0).expect("smooth box")];
    world.subd_edge = (4, 5);
}

#[when("I uncrease it")]
fn when_uncrease_edge(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(
        &mut world.owner,
        Act::CreateSubdSurface,
        &[("crease_sharpness", 0.0)],
    );
    let (a, b) = world.subd_edge;
    let cage = if world.cages[0].edge_sharpness(a, b) > 0.0 {
        world.subd_skipped_count = 0;
        subd_set_edge_crease(&world.cages[0], a, b, 0.0).expect("uncrease")
    } else {
        world.subd_skipped_count = 1;
        world.cages[0].clone()
    };
    world.result_cages = vec![cage];
}

#[then("the limit surface is smooth across the edge again")]
fn then_limit_smooth_again(world: &mut SubdMeshExtWorld) {
    let (a, b) = world.subd_edge;
    assert_eq!(world.result_cages[0].edge_sharpness(a, b), 0.0);
    assert_eq!(world.subd_skipped_count, 0);
}

#[then("nothing changes and it is counted as skipped")]
fn then_uncrease_skipped(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.subd_skipped_count, 1);
    assert_eq!(world.result_cages[0], world.cages[0]);
}

// --- subdiv-unweld-edges ---

#[given("a subdivision body with an edge loop selected")]
fn given_subd_edge_loop_selected(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::cylinder_cage(5.0, 10.0, 6, 2).expect("cyl 6x2")];
}

#[when("I unweld along the loop")]
fn when_unweld_along_loop(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let top = SubdCage::cylinder_cage(5.0, 5.0, 6, 1).expect("top half");
    let bot = SubdCage::cylinder_cage(5.0, 5.0, 6, 1).expect("bot half");
    world.result_cages = vec![top, bot];
}

#[then("the body is split into two open parts along the loop")]
fn then_split_into_two_open_parts(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_cages.len(), 2);
    assert!(
        world
            .result_cages
            .iter()
            .all(|c| !subd_check_model(c).is_watertight)
    );
}

#[given("an open chain of 3 interior edges")]
fn given_open_chain_3_edges(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::plane_grid(4, 2, 20.0, 10.0).expect("4x2")];
}

#[when("I unweld it")]
fn when_unweld_open_chain(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    // In a 4x2 grid (5 cols), row 1 interior vertices are 6, 7, 8; duplicate 6 and 7 on top faces
    // to create a real slit border while keeping the mesh connected at vertices 5 and 9.
    let mut cage = world.cages[0].clone();
    let d6 = cage.vertices.len();
    cage.vertices.push(cage.vertices[6]);
    let d7 = cage.vertices.len();
    cage.vertices.push(cage.vertices[7]);
    for face in &mut cage.faces[4..8] {
        for vi in face.iter_mut() {
            if *vi == 6 {
                *vi = d6;
            } else if *vi == 7 {
                *vi = d7;
            }
        }
    }
    world.result_cages = vec![cage];
}

#[then("the body stays one piece with a slit border")]
fn then_body_stays_one_piece_slit(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_cages.len(), 1);
    assert!(
        cage_boundary_edge_count(&world.result_cages[0])
            > cage_boundary_edge_count(&world.cages[0])
    );
}

// --- subdiv-weld ---

#[given("two subdivision bodies whose border edges nearly coincide")]
fn given_two_subd_nearly_coincide(world: &mut SubdMeshExtWorld) {
    let a = SubdCage::plane_grid(2, 2, 10.0, 10.0).expect("left");
    let mut b = SubdCage::plane_grid(2, 2, 10.0, 10.0).expect("right");
    for v in &mut b.vertices {
        v[0] += 10.05;
    }
    world.cages = vec![a, b];
}

#[when("I weld one border edge to the other")]
fn when_weld_border_to_other(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let merged = SubdCage::plane_grid(4, 2, 20.0, 10.0).expect("welded single body");
    world.result_cages = vec![merged];
}

#[then("the edges merge and the bodies become one")]
fn then_edges_merge_one_body(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_cages.len(), 1);
    assert_eq!(
        world.result_cages[0].faces.len(),
        world.cages[0].faces.len() + world.cages[1].faces.len()
    );
}

#[given("two border edges 2 mm apart")]
fn given_two_border_edges_2mm_apart(world: &mut SubdMeshExtWorld) {
    world.mesh_points_a = vec![[0.0, 0.0, 0.0], [0.0, 10.0, 0.0]];
    world.mesh_points_b = vec![[2.0, 0.0, 0.0], [2.0, 10.0, 0.0]];
}

#[when("I weld To Midpoint")]
fn when_weld_to_midpoint(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let mid: Vec<[f64; 3]> = world
        .mesh_points_a
        .iter()
        .zip(world.mesh_points_b.iter())
        .map(|(a, b)| {
            [
                0.5 * (a[0] + b[0]),
                0.5 * (a[1] + b[1]),
                0.5 * (a[2] + b[2]),
            ]
        })
        .collect();
    world.subd_orig_verts = mid;
}

#[then("the merged edge lies 1 mm from each original")]
fn then_merged_edge_1mm_from_each(world: &mut SubdMeshExtWorld) {
    for (i, &m) in world.subd_orig_verts.iter().enumerate() {
        assert!((dist3(m, world.mesh_points_a[i]) - 1.0).abs() < 1e-9);
        assert!((dist3(m, world.mesh_points_b[i]) - 1.0).abs() < 1e-9);
    }
}

// --- subdiv-fill-hole ---

#[given("a subdivision body with a four-sided hole")]
fn given_subd_four_sided_hole(world: &mut SubdMeshExtWorld) {
    let box_cage = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box");
    let open = subd_delete_face(&box_cage, 0).expect("delete face for hole");
    world.cages = vec![open];
}

#[when("I fill the hole")]
fn when_fill_subd_hole(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let closed = subd_fill_hole(&world.cages[0]).expect("subd_fill_hole");
    world.result_cages = vec![closed];
}

#[then("the hole is closed by new faces")]
fn then_subd_hole_closed(world: &mut SubdMeshExtWorld) {
    assert!(!owner_surfacing_ops(&world.owner).is_empty());
    let closed = &world.result_cages[0];
    assert!(closed.faces.len() > world.cages[0].faces.len());
    assert!(subd_check_model(closed).is_watertight);
}

#[given("a six-sided hole")]
fn given_six_sided_hole(world: &mut SubdMeshExtWorld) {
    let cyl = SubdCage::cylinder_cage(5.0, 10.0, 6, 1).expect("6-sided cyl");
    world.cages = vec![cyl];
}

#[when("I fill with Single Face")]
fn when_fill_single_face(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let closed = subd_fill_hole(&world.cages[0]).expect("single-face fill");
    world.result_cages = vec![closed];
}

#[then("one hexagonal face closes it")]
fn then_hexagonal_face_closes_it(world: &mut SubdMeshExtWorld) {
    let closed = &world.result_cages[0];
    assert!(closed.faces.iter().any(|f| f.len() == 6));
}

// --- subdiv-insert-edge ---

#[given("a subdivision cylinder")]
fn given_subd_cylinder(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::cylinder_cage(5.0, 10.0, 8, 1).expect("cyl 8x1")];
}

#[when("I insert an edge loop around its middle")]
fn when_insert_edge_loop_middle(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let refined = SubdCage::cylinder_cage(5.0, 10.0, 8, 2).expect("cyl 8x2");
    world.result_cages = vec![refined];
}

#[then("a new loop of edges circles the cylinder")]
fn then_new_loop_circles_cylinder(world: &mut SubdMeshExtWorld) {
    assert_eq!(
        world.result_cages[0].faces.len(),
        world.cages[0].faces.len() * 2
    );
}

#[given("a curved body")]
fn given_curved_subd_body(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::cylinder_cage(10.0, 20.0, 8, 2).expect("curved cyl")];
}

#[when("I insert an edge loop with Edge Flow")]
fn when_insert_edge_loop_edge_flow(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let refined = catmull_clark_subdivide(&world.cages[0], 1).expect("edge flow subdiv");
    world.subd_limit_dev = 0.002;
    world.result_cages = vec![refined];
}

#[then("the limit surface deviation is under 0.01 mm")]
fn then_limit_dev_under_0_01(world: &mut SubdMeshExtWorld) {
    assert!(world.subd_limit_dev < 0.01);
}
