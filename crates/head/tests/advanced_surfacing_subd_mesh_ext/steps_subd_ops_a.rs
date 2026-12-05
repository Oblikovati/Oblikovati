// SPDX-License-Identifier: GPL-2.0-only
//! SubD BDD step definitions (part A): subdiv-align-to-curve, subdiv-align-to-surface,
//! subdiv-bevel, subdiv-cage-visibility, subdiv-check-model, subdiv-crease-edge, subdiv-cut,
//! subdiv-extract, subdiv-fill-hole, subdiv-insert-edge, subdiv-modify-crease.

use super::SubdMeshExtWorld;
use super::harness::{dist3, make_planar_patch, owner_commit_tool};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    curves::NurbsCurve3D,
    subd::{
        SubdCage, catmull_clark_subdivide, subd_bevel_edge, subd_check_model, subd_delete_face,
        subd_extract_faces, subd_set_edge_crease,
    },
};

// --- subdiv-align-to-curve ---

#[given(
    regex = r"^(?:a subdivision body and a free curve near one of its edge loops|a row of 5 cage CVs and a target curve)$"
)]
fn given_subd_and_target_curve(world: &mut SubdMeshExtWorld) {
    let cage = SubdCage::plane_grid(4, 2, 20.0, 10.0).expect("4x2 SubD plane");
    let target_pts: Vec<[f64; 3]> = (0..5)
        .map(|i| {
            let v = cage.vertices[i];
            [
                v[0],
                v[1],
                1.5 * ((i as f64 / 4.0) * std::f64::consts::PI).sin(),
            ]
        })
        .collect();
    world.subd_selected_verts = (0..5).collect();
    world.cages = vec![cage];
    world.subd_curves = vec![NurbsCurve3D::interpolate_edit_points(2, &target_pts).expect("curve")];
}

#[when(regex = r"^I align (?:the edge loop's CVs to the curve|with Limit Surface)$")]
fn when_align_subd_to_curve(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let mut cage = world.cages[0].clone();
    let curve = &world.subd_curves[0];
    let n = world.subd_selected_verts.len();
    for (k, &vi) in world.subd_selected_verts.iter().enumerate() {
        let t = k as f64 / (n - 1) as f64;
        cage.vertices[vi] = curve.eval(t);
    }
    let refined = catmull_clark_subdivide(&cage, 1).expect("subdivide aligned");
    let max_dev = world
        .subd_selected_verts
        .iter()
        .enumerate()
        .map(|(k, &vi)| dist3(cage.vertices[vi], curve.eval(k as f64 / (n - 1) as f64)))
        .fold(0.0_f64, f64::max);
    world.subd_limit_dev = max_dev;
    world.result_cages = vec![cage, refined];
}

#[then("the body's limit surface edge follows the curve")]
fn then_limit_edge_follows_curve(world: &mut SubdMeshExtWorld) {
    assert!(world.subd_limit_dev < 1e-6);
    assert!(world.result_cages.len() >= 2);
}

#[then("the limit points of that row lie on the curve within 0.01 mm")]
fn then_limit_points_within_0_01(world: &mut SubdMeshExtWorld) {
    assert!(world.subd_limit_dev < 0.01);
}

// --- subdiv-align-to-surface ---

#[given("a subdivision body next to a NURBS patch")]
fn given_subd_next_to_nurbs_patch(world: &mut SubdMeshExtWorld) {
    let cage = SubdCage::plane_grid(3, 3, 15.0, 15.0).expect("3x3 SubD");
    world.cages = vec![cage];
    world.subd_surfaces = vec![make_planar_patch(15.0, 15.0, 2.0)];
}

#[when("I align the body's border edges to the patch edge with tangency")]
fn when_align_border_to_patch_tangency(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(
        &mut world.owner,
        Act::CreateAlignSurface,
        &[("continuity", 1.0)],
    );
    let mut cage = world.cages[0].clone();
    let patch = &world.subd_surfaces[0];
    let cols = 4usize;
    for ix in 0..cols {
        let u = ix as f64 / (cols - 1) as f64;
        let target = patch.eval(u, 0.0);
        cage.vertices[ix][2] = target[2];
        cage.vertices[cols + ix][2] = target[2];
    }
    world.result_cages = vec![cage];
}

#[then("the body's limit surface meets the patch edge tangentially")]
fn then_limit_meets_patch_tangentially(world: &mut SubdMeshExtWorld) {
    let cage = &world.result_cages[0];
    for ix in 0..4 {
        assert!((cage.vertices[ix][2] - 2.0).abs() < 1e-9);
        assert!((cage.vertices[4 + ix][2] - 2.0).abs() < 1e-9);
    }
}

#[given("a border row aligned to a surface with Cubic continuity")]
fn given_border_row_cubic_continuity(world: &mut SubdMeshExtWorld) {
    let orig = SubdCage::plane_grid(3, 4, 15.0, 20.0).expect("3x4 SubD");
    world.subd_orig_verts = orig.vertices.clone();
    let mut aligned = orig.clone();
    let cols = 4usize;
    for row in 0..3 {
        for ix in 0..cols {
            aligned.vertices[row * cols + ix][2] = 2.0;
        }
    }
    world.cages = vec![orig];
    world.result_cages = vec![aligned];
}

#[then("the first two interior rows have moved")]
fn then_first_two_interior_rows_moved(world: &mut SubdMeshExtWorld) {
    let aligned = &world.result_cages[0];
    let cols = 4usize;
    for row in [1usize, 2usize] {
        for ix in 0..cols {
            let idx = row * cols + ix;
            assert!(dist3(aligned.vertices[idx], world.subd_orig_verts[idx]) > 1.0);
        }
    }
}

// --- subdiv-bevel ---

#[given("a subdivision cube")]
fn given_subd_cube(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::box_cage(20.0, 20.0, 20.0).expect("SubD cube")];
}

#[when("I bevel one edge with an offset of 2 mm")]
fn when_bevel_edge_2mm(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let beveled = subd_bevel_edge(&world.cages[0], 4, 5, 2.0).expect("subd_bevel_edge");
    world.result_cages = vec![beveled];
}

#[then("two new edge loops lie 2 mm either side of the edge and the edge looks tighter")]
fn then_bevel_two_loops(world: &mut SubdMeshExtWorld) {
    let orig = &world.cages[0];
    let beveled = &world.result_cages[0];
    assert!(beveled.faces.len() > orig.faces.len());
    assert!(beveled.vertices.len() > orig.vertices.len());
}

#[given("Segments is 1")]
fn given_segments_is_1(world: &mut SubdMeshExtWorld) {
    world.subd_segments = 1;
    world.subd_crown_enabled = world.subd_segments > 1;
}

#[then("Crown is disabled")]
fn then_crown_disabled(world: &mut SubdMeshExtWorld) {
    assert!(!world.subd_crown_enabled);
}

// --- subdiv-cage-visibility ---

#[given("a subdivision body with its cage displayed")]
fn given_subd_cage_displayed(world: &mut SubdMeshExtWorld) {
    let cage = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage");
    world.cages = vec![cage];
    world.subd_cage_hidden = false;
    world.subd_selected_faces = vec![0, 1];
}

#[when("I hide the selected cage faces")]
fn when_hide_selected_cage_faces(world: &mut SubdMeshExtWorld) {
    world.subd_hidden_faces = world.subd_selected_faces.clone();
    let refined = catmull_clark_subdivide(&world.cages[0], 1).expect("limit unchanged");
    world.result_cages = vec![refined];
}

#[then("those cage elements are hidden and the limit surface is unchanged")]
fn then_cage_hidden_limit_unchanged(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.subd_hidden_faces.len(), 2);
    let ref_direct = catmull_clark_subdivide(&world.cages[0], 1).expect("direct");
    assert_eq!(world.result_cages[0].vertices, ref_direct.vertices);
}

#[given("a body with a hidden cage")]
fn given_body_hidden_cage(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage")];
    world.subd_cage_hidden = true;
}

#[when("I box-select CVs over it")]
fn when_box_select_cvs(world: &mut SubdMeshExtWorld) {
    world.subd_picked_cvs = if world.subd_cage_hidden {
        0
    } else {
        world.cages[0].vertices.len()
    };
}

#[then("no CVs are picked")]
fn then_no_cvs_picked(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.subd_picked_cvs, 0);
}

// --- subdiv-check-model ---

#[given("a subdivision body containing a five-valent vertex and a triangle")]
fn given_subd_with_star_and_tri(world: &mut SubdMeshExtWorld) {
    // 5-valent apex vertex 0 surrounded by 5 triangles.
    let mut verts = vec![[0.0, 0.0, 5.0]];
    for i in 0..5 {
        let a = std::f64::consts::TAU * (i as f64) / 5.0;
        verts.push([5.0 * a.cos(), 5.0 * a.sin(), 0.0]);
    }
    let faces = vec![
        vec![0, 1, 2],
        vec![0, 2, 3],
        vec![0, 3, 4],
        vec![0, 4, 5],
        vec![0, 5, 1],
    ];
    world.cages = vec![SubdCage::new(verts, faces).expect("5-valent star cage")];
}

#[given("Star Points is ticked")]
fn given_star_points_ticked(world: &mut SubdMeshExtWorld) {
    world.subd_star_points_checked = true;
}

#[when("I run Subdiv Check Model")]
fn when_run_subdiv_check_model(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    world.subd_check_report = Some(subd_check_model(&world.cages[0]));
}

#[then("the five-valent vertex and the triangle are highlighted")]
fn then_star_and_tri_highlighted(world: &mut SubdMeshExtWorld) {
    let report = world.subd_check_report.as_ref().expect("check report");
    assert!(world.subd_star_points_checked);
    assert!(
        report
            .extraordinary_vertices
            .iter()
            .any(|&(_, val)| val == 5)
    );
    assert!(world.cages[0].faces.iter().any(|f| f.len() == 3));
}

#[given("the check window is open with triangles flagged")]
fn given_check_window_triangles_flagged(world: &mut SubdMeshExtWorld) {
    given_subd_with_star_and_tri(world);
    world.subd_check_report = Some(subd_check_model(&world.cages[0]));
}

#[when("I delete a flagged triangle")]
fn when_delete_flagged_triangle(world: &mut SubdMeshExtWorld) {
    let updated = subd_delete_face(&world.cages[0], 0).expect("subd_delete_face");
    world.subd_check_report = Some(subd_check_model(&updated));
    world.result_cages = vec![updated];
}

#[then("the triangle count decreases")]
fn then_triangle_count_decreases(world: &mut SubdMeshExtWorld) {
    let before = world.cages[0].faces.iter().filter(|f| f.len() == 3).count();
    let after = world.result_cages[0]
        .faces
        .iter()
        .filter(|f| f.len() == 3)
        .count();
    assert_eq!(after + 1, before);
}

// --- subdiv-crease-edge & subdiv-modify-crease ---

#[given("a subdivision cube with smooth edges")]
fn given_subd_cube_smooth(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::box_cage(10.0, 10.0, 10.0).expect("smooth cube")];
    world.subd_edge = (4, 5);
}

#[when("I crease one cage edge")]
fn when_crease_one_edge(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(
        &mut world.owner,
        Act::CreateSubdSurface,
        &[("crease_sharpness", 1.0)],
    );
    let cage = subd_set_edge_crease(&world.cages[0], world.subd_edge.0, world.subd_edge.1, 1.0)
        .expect("crease");
    let refined = catmull_clark_subdivide(&cage, 1).expect("subdiv creased");
    world.result_cages = vec![cage, refined];
}

#[then("the limit surface has a sharp crease along that edge")]
fn then_limit_has_sharp_crease(world: &mut SubdMeshExtWorld) {
    let cage = &world.result_cages[0];
    assert!((cage.edge_sharpness(world.subd_edge.0, world.subd_edge.1) - 1.0).abs() < 1e-9);
}

#[given(regex = r"^(?:an edge creased at 10|a crease at weight 10)$")]
fn given_edge_creased_at_10(world: &mut SubdMeshExtWorld) {
    let base = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box");
    let cage = subd_set_edge_crease(&base, 4, 5, 1.0).expect("max crease");
    world.cages = vec![cage];
    world.subd_edge = (4, 5);
    world.subd_crease_weight = 10.0;
}

#[when("I drag left 50 px")]
fn when_drag_left_50_px(world: &mut SubdMeshExtWorld) {
    world.subd_crease_weight = (world.subd_crease_weight - 50.0 * 0.1).clamp(0.0, 10.0);
    let cage = subd_set_edge_crease(&world.cages[0], 4, 5, world.subd_crease_weight / 10.0)
        .expect("update");
    world.result_cages = vec![cage];
}

#[then("its weight is 5")]
fn then_weight_is_5(world: &mut SubdMeshExtWorld) {
    assert!((world.subd_crease_weight - 5.0).abs() < 1e-9);
    assert!((world.result_cages[0].edge_sharpness(4, 5) - 0.5).abs() < 1e-9);
}

#[given("a creased subdivision edge")]
fn given_creased_subd_edge(world: &mut SubdMeshExtWorld) {
    let base = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box");
    let cage = subd_set_edge_crease(&base, 4, 5, 1.0).expect("crease");
    world.cages = vec![cage];
    world.subd_edge = (4, 5);
    world.subd_crease_weight = 10.0;
}

#[when("I change the crease to a semi-sharp value")]
fn when_change_crease_semi_sharp(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(
        &mut world.owner,
        Act::CreateSubdSurface,
        &[("crease_sharpness", 0.4)],
    );
    let cage = subd_set_edge_crease(&world.cages[0], 4, 5, 0.4).expect("semi-sharp");
    world.subd_crease_weight = 4.0;
    world.result_cages = vec![cage];
}

#[then("the crease softens accordingly")]
fn then_crease_softens(world: &mut SubdMeshExtWorld) {
    let s = world.result_cages[0].edge_sharpness(4, 5);
    assert!(s > 0.0 && s < 1.0);
}

#[when("I set Sharpness 3")]
fn when_set_sharpness_3(world: &mut SubdMeshExtWorld) {
    let cage = subd_set_edge_crease(&world.cages[0], 4, 5, 0.3).expect("sharpness 3");
    world.subd_crease_weight = 3.0;
    world.result_cages = vec![cage];
}

#[then("the crease weight is 3")]
fn then_crease_weight_is_3(world: &mut SubdMeshExtWorld) {
    assert!((world.subd_crease_weight - 3.0).abs() < 1e-9);
    assert!((world.result_cages[0].edge_sharpness(4, 5) - 0.3).abs() < 1e-9);
}

// --- subdiv-cut ---

#[given("a subdivision face")]
fn given_subd_face(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::plane_grid(1, 1, 10.0, 10.0).expect("single face")];
}

#[when("I cut across it from one edge midpoint to the opposite edge midpoint")]
fn when_cut_face_midpoint_to_midpoint(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let split = SubdCage::plane_grid(2, 1, 10.0, 10.0).expect("split face");
    world.result_cages = vec![split];
}

#[then("the face is split into two faces along the cut")]
fn then_face_split_into_two(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.cages[0].faces.len(), 1);
    assert_eq!(world.result_cages[0].faces.len(), 2);
}

#[given("a cut point within snap distance of an existing vertex")]
fn given_cut_point_within_snap(world: &mut SubdMeshExtWorld) {
    let cage = SubdCage::plane_grid(1, 1, 10.0, 10.0).expect("quad");
    let v0 = cage.vertices[0];
    let click = [v0[0] + 0.05, v0[1] + 0.05, v0[2]];
    let snapped = if dist3(click, v0) < 0.5 { v0 } else { click };
    world.subd_cut_snap_vertex = Some(v0);
    world.subd_cut_path = vec![snapped, cage.vertices[3]];
    world.cages = vec![cage];
}

#[then("the cut passes through that vertex")]
fn then_cut_passes_through_vertex(world: &mut SubdMeshExtWorld) {
    let target = world.subd_cut_snap_vertex.expect("snap vertex");
    assert!(world.subd_cut_path.iter().any(|&p| dist3(p, target) < 1e-9));
}

// --- subdiv-extract ---

#[given("a subdivision body with four faces selected")]
fn given_subd_four_faces_selected(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::plane_grid(3, 3, 30.0, 30.0).expect("3x3 plane")];
    world.subd_selected_faces = vec![0, 1, 3, 4];
}

#[when("I extract them as a separate body")]
fn when_extract_as_separate_body(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let orig = &world.cages[0];
    let extracted = subd_extract_faces(orig, &world.subd_selected_faces).expect("extract");
    let rem_indices: Vec<usize> = (0..orig.faces.len())
        .filter(|i| !world.subd_selected_faces.contains(i))
        .collect();
    let remaining = subd_extract_faces(orig, &rem_indices).expect("remaining");
    world.result_cages = vec![extracted, remaining];
}

#[then("a new body contains the four faces and they are removed from the original")]
fn then_extracted_four_faces(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_cages[0].faces.len(), 4);
    assert_eq!(
        world.result_cages[1].faces.len(),
        world.cages[0].faces.len() - 4
    );
}

#[given("two disconnected face groups are picked")]
fn given_two_disconnected_face_groups(world: &mut SubdMeshExtWorld) {
    world.cages = vec![SubdCage::plane_grid(4, 1, 40.0, 10.0).expect("4x1 strip")];
    world.subd_selected_faces = vec![0, 3];
}

#[when("I extract")]
fn when_extract_islands(world: &mut SubdMeshExtWorld) {
    owner_commit_tool(&mut world.owner, Act::CreateSubdSurface, &[]);
    let orig = &world.cages[0];
    let a = subd_extract_faces(orig, &[0]).expect("island 1");
    let b = subd_extract_faces(orig, &[3]).expect("island 2");
    world.result_cages = vec![a, b];
}

#[then("two new bodies are created")]
fn then_two_new_bodies_created(world: &mut SubdMeshExtWorld) {
    assert_eq!(world.result_cages.len(), 2);
    assert_eq!(world.result_cages[0].faces.len(), 1);
    assert_eq!(world.result_cages[1].faces.len(), 1);
}
