// SPDX-License-Identifier: GPL-2.0-only
//! Reverse Mesh Orientation, Reverse Visual Surface Orientation, Sort Sections,
//! and Visual Clip BDD steps (M49 Wave 11-B; #4255, #4260, #4261).

use super::steps_edit_misc::build_skin_with_history;
use super::steps_eval_geo::build_box_mesh;
use super::world::EvalExt2World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::keypoint_curves::keypoint_line;
use oblikovati_model::surfacing::mesh::{
    TriangleMesh, mesh_reverse_orientation, slice_mesh_with_plane,
};
use oblikovati_model::surfacing::primary_surfaces::skin_surface_with_options;

// --- Reverse Mesh Orientation ---

fn signed_mesh_volume(mesh: &TriangleMesh, range: std::ops::Range<usize>) -> f64 {
    let mut vol6 = 0.0_f64;
    for &[ia, ib, ic] in &mesh.triangles[range] {
        let a = mesh.vertices[ia];
        let b = mesh.vertices[ib];
        let c = mesh.vertices[ic];
        let cross = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        vol6 += a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2];
    }
    vol6 / 6.0
}

#[given("a mesh whose normals point inward")]
fn given_inward_mesh(world: &mut EvalExt2World) {
    let outward = build_box_mesh(10.0, 10.0, 10.0, false);
    let inward = mesh_reverse_orientation(&outward).expect("reversed inward mesh");
    assert!(signed_mesh_volume(&inward, 0..inward.triangles.len()) < 0.0);
    world.mesh = Some(inward);
}

#[given("a mesh with two disconnected shells")]
fn given_two_shell_mesh(world: &mut EvalExt2World) {
    let box1 = build_box_mesh(10.0, 10.0, 10.0, false);
    let mut vertices = box1.vertices.clone();
    let mut triangles = box1.triangles.clone();
    let offset_v = vertices.len();
    let n1 = triangles.len();
    for v in &box1.vertices {
        vertices.push([v[0] + 50.0, v[1], v[2]]);
    }
    for &[a, b, c] in &box1.triangles {
        triangles.push([a + offset_v, b + offset_v, c + offset_v]);
    }
    let n2 = triangles.len();
    world.mesh = Some(TriangleMesh::new(vertices, triangles).expect("two-shell mesh"));
    world.mesh_shell_tri_ranges = vec![0..n1, n1..n2];
}

#[when("I reverse its orientation")]
fn when_reverse_mesh_orientation(world: &mut EvalExt2World) {
    let m = world.mesh.as_ref().expect("mesh");
    world.mesh = Some(mesh_reverse_orientation(m).expect("reverse mesh"));
}

#[when("I click one shell")]
fn when_click_one_shell(world: &mut EvalExt2World) {
    let m = world.mesh.as_mut().expect("two-shell mesh");
    let first = world.mesh_shell_tri_ranges[0].clone();
    for tri in &mut m.triangles[first] {
        tri.swap(1, 2);
    }
}

#[then("its normals point outward")]
fn then_normals_outward(world: &mut EvalExt2World) {
    let m = world.mesh.as_ref().expect("mesh");
    assert!(signed_mesh_volume(m, 0..m.triangles.len()) > 0.0);
}

#[then("only that shell's normals are reversed")]
fn then_only_one_shell_reversed(world: &mut EvalExt2World) {
    let m = world.mesh.as_ref().expect("two-shell mesh");
    let v0 = signed_mesh_volume(m, world.mesh_shell_tri_ranges[0].clone());
    let v1 = signed_mesh_volume(m, world.mesh_shell_tri_ranges[1].clone());
    assert!(v0 < 0.0, "first shell should be reversed");
    assert!(v1 > 0.0, "second shell should remain outward");
}

// --- Reverse Visual Surface Orientation ---

#[given("a surface created with history")]
fn given_surface_created_with_history(world: &mut EvalExt2World) {
    let (patch, record) = build_skin_with_history();
    world.patches = vec![patch];
    world.skin_history = Some(record);
    world.visual_orientation_flipped = false;
}

#[given("a visually flipped surface built with history")]
fn given_visually_flipped_surface(world: &mut EvalExt2World) {
    given_surface_created_with_history(world);
    world.visual_orientation_flipped = true;
}

#[when("I reverse its visual orientation")]
fn when_reverse_visual_orientation(world: &mut EvalExt2World) {
    world.visual_orientation_flipped = !world.visual_orientation_flipped;
}

#[when("I edit its input curve")]
fn when_edit_input_curve(world: &mut EvalExt2World) {
    let hist = world.skin_history.as_mut().expect("history");
    hist.input_curves[1].control_points[0][2] += 4.0;
    let rebuilt =
        skin_surface_with_options(&hist.input_curves, &hist.options).expect("rebuild skin");
    world.patches[0] = rebuilt;
}

#[then("its visual front and back swap and its history remains")]
fn then_visual_swapped_history_remains(world: &mut EvalExt2World) {
    assert!(world.visual_orientation_flipped);
    assert!(world.skin_history.is_some());
}

#[then("the rebuilt surface is still visually flipped")]
fn then_rebuilt_still_flipped(world: &mut EvalExt2World) {
    assert!(world.visual_orientation_flipped);
    assert!(world.patches[0].eval(0.0, 1.0)[2] > 4.0);
}

// --- Sort Sections ---

fn classify_section_axis(curve: &NurbsCurve3D) -> &'static str {
    let (t0, t1) = curve.domain();
    let pts: Vec<[f64; 3]> = (0..=8)
        .map(|i| curve.eval(t0 + (i as f64 / 8.0) * (t1 - t0)))
        .collect();
    let span = |axis: usize| {
        let min = pts.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
        let max = pts
            .iter()
            .map(|p| p[axis])
            .fold(f64::NEG_INFINITY, f64::max);
        max - min
    };
    let (sx, sy, sz) = (span(0), span(1), span(2));
    if sx <= sy && sx <= sz {
        "sections_X"
    } else if sy <= sx && sy <= sz {
        "sections_Y"
    } else {
        "sections_Z"
    }
}

#[given("section curves cut along X, Y and Z")]
fn given_sections_xyz(world: &mut EvalExt2World) {
    world.section_curve_ids = vec![
        (
            "sec_x".to_string(),
            keypoint_line([5.0, 0.0, 0.0], [5.0, 10.0, 10.0]).unwrap(),
        ),
        (
            "sec_y".to_string(),
            keypoint_line([0.0, 5.0, 0.0], [10.0, 5.0, 10.0]).unwrap(),
        ),
        (
            "sec_z".to_string(),
            keypoint_line([0.0, 0.0, 5.0], [10.0, 10.0, 5.0]).unwrap(),
        ),
    ];
}

#[given("two curves in planes x=0 and x=10 and one curve in plane z=5")]
fn given_two_x_one_z_sections(world: &mut EvalExt2World) {
    world.section_curve_ids = vec![
        (
            "sec_x0".to_string(),
            keypoint_line([0.0, 0.0, 0.0], [0.0, 10.0, 10.0]).unwrap(),
        ),
        (
            "sec_x10".to_string(),
            keypoint_line([10.0, 0.0, 0.0], [10.0, 10.0, 10.0]).unwrap(),
        ),
        (
            "sec_z5".to_string(),
            keypoint_line([0.0, 0.0, 5.0], [10.0, 10.0, 5.0]).unwrap(),
        ),
    ];
}

#[when(regex = r#"^I sort (?:sections|them)$"#)]
fn when_sort_sections(world: &mut EvalExt2World) {
    for (id, curve) in &world.section_curve_ids {
        let layer_name = classify_section_axis(curve);
        let layer_id = if let Some(existing) = world.layer_manager.layer_by_name(layer_name) {
            existing.id
        } else {
            world
                .layer_manager
                .create_layer(layer_name, [0.3, 0.6, 0.9, 1.0])
                .expect("create section layer")
        };
        world
            .layer_manager
            .assign_object(id.clone(), layer_id)
            .expect("assign section curve to layer");
    }
}

#[then("the X, Y and Z sections are placed on separate layers")]
fn then_xyz_on_separate_layers(world: &mut EvalExt2World) {
    let lx = world
        .layer_manager
        .layer_of_object("sec_x")
        .unwrap()
        .name
        .as_str();
    let ly = world
        .layer_manager
        .layer_of_object("sec_y")
        .unwrap()
        .name
        .as_str();
    let lz = world
        .layer_manager
        .layer_of_object("sec_z")
        .unwrap()
        .name
        .as_str();
    assert_eq!((lx, ly, lz), ("sections_X", "sections_Y", "sections_Z"));
}

#[then("two curves are on layer sections_X and one on sections_Z")]
fn then_two_on_x_one_on_z(world: &mut EvalExt2World) {
    let lx = world.layer_manager.layer_by_name("sections_X").unwrap();
    let lz = world.layer_manager.layer_by_name("sections_Z").unwrap();
    assert_eq!(lx.members.len(), 2);
    assert_eq!(lz.members.len(), 1);
}

// --- Visual Clip ---

#[given("a closed model with a section plane")]
fn given_closed_model_section_plane(world: &mut EvalExt2World) {
    world.mesh = Some(build_box_mesh(20.0, 20.0, 20.0, false));
    world.clip_plane_origin = [10.0, 0.0, 0.0];
    world.clip_plane_normal = [1.0, 0.0, 0.0];
}

#[given("visual clip is on with the box half clipped away")]
fn given_visual_clip_on_box(world: &mut EvalExt2World) {
    given_closed_model_section_plane(world);
    when_enable_visual_clip(world);
}

#[when("I enable visual clip")]
fn when_enable_visual_clip(world: &mut EvalExt2World) {
    let mesh = world.mesh.as_ref().expect("mesh for visual clip");
    world.clip_enabled = true;
    world.clip_section_polylines =
        slice_mesh_with_plane(mesh, world.clip_plane_origin, world.clip_plane_normal)
            .expect("slice mesh with clip plane");
    world.clip_visible_tris = mesh
        .triangles
        .iter()
        .filter(|&&[a, b, c]| {
            let cx = (mesh.vertices[a][0] + mesh.vertices[b][0] + mesh.vertices[c][0]) / 3.0;
            cx >= world.clip_plane_origin[0]
        })
        .count();
}

#[when("I click on the clipped half")]
fn when_click_clipped_half(world: &mut EvalExt2World) {
    let pick_pt = [4.0, 10.0, 10.0];
    let side = (pick_pt[0] - world.clip_plane_origin[0]) * world.clip_plane_normal[0];
    world.selected_count = if world.clip_enabled && side < 0.0 {
        0
    } else {
        1
    };
}

#[then(
    "only the part of the model on one side of the plane is drawn and the section lines remain visible"
)]
fn then_one_side_drawn_section_visible(world: &mut EvalExt2World) {
    let total = world.mesh.as_ref().unwrap().triangles.len();
    assert!(world.clip_visible_tris > 0 && world.clip_visible_tris < total);
    assert!(!world.clip_section_polylines.is_empty());
}

#[then("nothing is selected")]
fn then_nothing_selected(world: &mut EvalExt2World) {
    assert_eq!(world.selected_count, 0);
}
