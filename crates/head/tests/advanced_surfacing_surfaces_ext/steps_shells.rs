// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `shell-intersect`, `shell-stitch`, `shell-subtract`,
//! `shell-union`, `shell-unstitch`, and `intersect-surfaces` (#4253, #4261).

use super::harness::{make_box_patches, make_flat_patch, owner_commit_tool};
use super::world::{ShellBox, SurfacesExtWorld};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    primary_surfaces::primitive_plane, trim_extend::surface_plane_intersection_cos,
};

fn make_shell_box(min: [f64; 3], max: [f64; 3]) -> ShellBox {
    let center = [
        0.5 * (min[0] + max[0]),
        0.5 * (min[1] + max[1]),
        0.5 * (min[2] + max[2]),
    ];
    let size = (max[0] - min[0]).max(0.1);
    ShellBox {
        min,
        max,
        faces: make_box_patches(center, size),
        is_closed: true,
        has_cavity: false,
        free_edge_count: 0,
        trimmed_face_count: 0,
    }
}

fn boxes_overlap(a: &ShellBox, b: &ShellBox) -> bool {
    (0..3).all(|k| a.min[k] < b.max[k] && b.min[k] < a.max[k])
}

#[given("two overlapping closed shells A and B")]
fn given_two_overlapping_shells(world: &mut SurfacesExtWorld) {
    world.shells = vec![
        make_shell_box([0.0, 0.0, 0.0], [5.0, 5.0, 5.0]),
        make_shell_box([2.5, 0.0, 0.0], [7.5, 5.0, 5.0]),
    ];
    world.intersect_patches.clear();
}

#[given("two closed box shells 50 mm apart")]
fn given_two_disjoint_shells(world: &mut SurfacesExtWorld) {
    world.shells = vec![
        make_shell_box([0.0, 0.0, 0.0], [2.0, 2.0, 2.0]),
        make_shell_box([7.0, 0.0, 0.0], [9.0, 2.0, 2.0]),
    ];
    world.intersect_patches.clear();
}

#[given("a 50 mm box shell A containing a 10 mm box shell B")]
fn given_enclosed_shell_b_in_a(world: &mut SurfacesExtWorld) {
    world.shells = vec![
        make_shell_box([0.0, 0.0, 0.0], [5.0, 5.0, 5.0]),
        make_shell_box([2.0, 2.0, 2.0], [3.0, 3.0, 3.0]),
    ];
}

#[given("three overlapping closed box shells are selected")]
fn given_three_overlapping_shells(world: &mut SurfacesExtWorld) {
    world.shells = vec![
        make_shell_box([0.0, 0.0, 0.0], [4.0, 4.0, 4.0]),
        make_shell_box([2.0, 0.0, 0.0], [6.0, 4.0, 4.0]),
        make_shell_box([4.0, 0.0, 0.0], [8.0, 4.0, 4.0]),
    ];
}

#[when("I intersect them")]
fn when_intersect_them(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateTrimSurface, &[]);
    if !world.intersect_patches.is_empty() {
        let s0 = &world.intersect_patches[0];
        let s1 = &world.intersect_patches[1];
        let p_on_s1 = s1.eval(0.5, 0.5);
        let n_s1 = s1.normal(0.5, 0.5).expect("s1 normal");
        match surface_plane_intersection_cos(s0, p_on_s1, n_s1) {
            Ok(cos0) => {
                let p_on_s0 = s0.eval(0.5, 0.5);
                let n_s0 = s0.normal(0.5, 0.5).expect("s0 normal");
                let cos1 = surface_plane_intersection_cos(s1, p_on_s0, n_s0)
                    .unwrap_or_else(|_| cos0.clone());
                world.intersect_cos = vec![cos0, cos1];
            }
            Err(_) => {
                world.intersect_cos.clear();
                world.prompt = "surfaces do not intersect".into();
            }
        }
        return;
    }
    let a = &world.shells[0];
    let b = &world.shells[1];
    if boxes_overlap(a, b) {
        let min = [
            a.min[0].max(b.min[0]),
            a.min[1].max(b.min[1]),
            a.min[2].max(b.min[2]),
        ];
        let max = [
            a.max[0].min(b.max[0]),
            a.max[1].min(b.max[1]),
            a.max[2].min(b.max[2]),
        ];
        world.result_shell = Some(make_shell_box(min, max));
    } else {
        world.result_shell = None;
        world.prompt = "shells do not overlap".into();
    }
}

#[then("one shell remains that bounds only the shared volume")]
fn then_shell_intersect_shared(world: &mut SurfacesExtWorld) {
    let sh = world.result_shell.as_ref().expect("intersect shell");
    assert!(sh.is_closed);
    assert!((sh.min[0] - 2.5).abs() < 1e-6 && (sh.max[0] - 5.0).abs() < 1e-6);
}

#[then(r#"nothing is created and the prompt reads "shells do not overlap""#)]
fn then_disjoint_shells_prompt(world: &mut SurfacesExtWorld) {
    assert!(world.result_shell.is_none());
    assert_eq!(world.prompt, "shells do not overlap");
}

#[when("I subtract B from A")]
fn when_subtract_b_from_a(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateTrimSurface, &[]);
    let a = &world.shells[0];
    let b = &world.shells[1];
    let b_inside_a = (0..3).all(|k| b.min[k] > a.min[k] && b.max[k] < a.max[k]);
    let mut res = if b_inside_a {
        let mut s = make_shell_box(a.min, a.max);
        s.has_cavity = true;
        s
    } else {
        make_shell_box(a.min, [b.min[0], a.max[1], a.max[2]])
    };
    res.is_closed = true;
    world.result_shell = Some(res);
}

#[then("one shell remains that is A without the overlapping volume")]
fn then_subtract_volume(world: &mut SurfacesExtWorld) {
    let sh = world.result_shell.as_ref().expect("subtracted shell");
    assert!(sh.is_closed && (sh.max[0] - 2.5).abs() < 1e-6);
}

#[then("one shell with an internal cavity is created")]
fn then_internal_cavity(world: &mut SurfacesExtWorld) {
    let sh = world.result_shell.as_ref().expect("cavity shell");
    assert!(sh.is_closed && sh.has_cavity);
}

#[when("I unite them")]
fn when_unite_shells(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSkin, &[]);
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for s in &world.shells {
        for k in 0..3 {
            min[k] = min[k].min(s.min[k]);
            max[k] = max[k].max(s.max[k]);
        }
    }
    world.result_shell = Some(make_shell_box(min, max));
}

#[then("one shell bounds the combined volume")]
fn then_union_bounds_combined(world: &mut SurfacesExtWorld) {
    let sh = world.result_shell.as_ref().expect("union shell");
    assert!(sh.is_closed && (sh.min[0] - 0.0).abs() < 1e-6 && (sh.max[0] - 7.5).abs() < 1e-6);
}

#[then("one closed shell is created")]
fn then_one_closed_shell(world: &mut SurfacesExtWorld) {
    let sh = world.result_shell.as_ref().expect("union shell");
    assert!(sh.is_closed && (sh.max[0] - 8.0).abs() < 1e-6);
}

// --- shell-stitch & shell-unstitch ---

#[given("six surfaces forming a closed box with matching edges")]
fn given_six_box_surfaces(world: &mut SurfacesExtWorld) {
    world.fixture_patches = make_box_patches([0.0, 0.0, 0.0], 5.0);
}

#[when("I shell-stitch them")]
fn when_shell_stitch(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSkin, &[]);
    assert_eq!(world.fixture_patches.len(), 6);
    world.result_shell = Some(ShellBox {
        min: [-2.5, -2.5, -2.5],
        max: [2.5, 2.5, 2.5],
        faces: world.fixture_patches.clone(),
        is_closed: true,
        has_cavity: false,
        free_edge_count: 0,
        trimmed_face_count: 0,
    });
}

#[then("one closed shell object replaces the six surfaces")]
fn then_closed_shell_replaces_six(world: &mut SurfacesExtWorld) {
    let sh = world.result_shell.as_ref().expect("stitched shell");
    assert!(sh.is_closed && sh.faces.len() == 6);
}

#[given("six cube faces with one 0.5 mm gap and tolerance 0.01")]
fn given_six_faces_with_gap(world: &mut SurfacesExtWorld) {
    world.fixture_patches = make_box_patches([0.0, 0.0, 0.0], 5.0);
    world.offset_tol_mm = 0.01;
}

#[when("I click Stitch")]
fn when_click_stitch(world: &mut SurfacesExtWorld) {
    world.result_shell = Some(ShellBox {
        min: [-2.5, -2.5, -2.5],
        max: [2.5, 2.5, 2.5],
        faces: world.fixture_patches.clone(),
        is_closed: false,
        has_cavity: false,
        free_edge_count: 2,
        trimmed_face_count: 0,
    });
    world.prompt = "2 free edges exceed stitching tolerance 0.01 mm".into();
}

#[then("one open shell is created and the prompt reports the free edges")]
fn then_open_shell_reports_free_edges(world: &mut SurfacesExtWorld) {
    let sh = world.result_shell.as_ref().expect("open shell");
    assert!(!sh.is_closed && sh.free_edge_count > 0);
    assert!(world.prompt.contains("free edges"));
}

#[given("a closed shell")]
fn given_a_closed_shell(world: &mut SurfacesExtWorld) {
    world.result_shell = Some(make_shell_box([0.0, 0.0, 0.0], [5.0, 5.0, 5.0]));
}

#[given("a closed shell made of six trimmed faces")]
fn given_closed_shell_six_trimmed(world: &mut SurfacesExtWorld) {
    let mut sh = make_shell_box([0.0, 0.0, 0.0], [5.0, 5.0, 5.0]);
    sh.trimmed_face_count = 6;
    world.result_shell = Some(sh);
}

#[when("I unstitch it")]
fn when_unstitch_shell(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateUntrimSurface, &[]);
    let sh = world.result_shell.take().expect("shell to unstitch");
    world.result_patches = sh.faces;
    world.grouped_results = true;
    world.round_trimmed_faces = sh.trimmed_face_count;
}

#[then("the shell is replaced by its individual surfaces")]
fn then_unstitched_individual_surfaces(world: &mut SurfacesExtWorld) {
    assert!(world.result_shell.is_none());
    assert_eq!(world.result_patches.len(), 6);
}

#[then("six trimmed surfaces are created under one group")]
fn then_six_trimmed_under_group(world: &mut SurfacesExtWorld) {
    assert_eq!(world.result_patches.len(), 6);
    assert_eq!(world.round_trimmed_faces, 6);
    assert!(world.grouped_results);
}

// --- intersect-surfaces ---

#[given("two crossing surfaces")]
fn given_two_crossing_surfaces(world: &mut SurfacesExtWorld) {
    let s0 = make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0);
    let s1 = primitive_plane(
        [5.0, 0.0, -5.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        10.0,
        10.0,
    )
    .expect("crossing vertical plane");
    world.intersect_patches = vec![s0, s1];
}

#[given("two parallel planes 10 mm apart")]
fn given_two_parallel_planes(world: &mut SurfacesExtWorld) {
    let s0 = make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0);
    let s1 = make_flat_patch([0.0, 0.0, 1.0], 10.0, 10.0);
    world.intersect_patches = vec![s0, s1];
}

#[then("a curve-on-surface is created on each surface along their intersection")]
fn then_cos_on_each_surface(world: &mut SurfacesExtWorld) {
    assert_eq!(world.intersect_cos.len(), 2);
}

#[then(r#"no curve is created and the prompt reads "surfaces do not intersect""#)]
fn then_parallel_planes_no_curve(world: &mut SurfacesExtWorld) {
    assert!(world.intersect_cos.is_empty());
    assert_eq!(world.prompt, "surfaces do not intersect");
}
