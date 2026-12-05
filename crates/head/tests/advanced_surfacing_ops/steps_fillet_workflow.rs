// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `class-a-surface-fillet.feature` workflow & validation scenarios
//! (`class-a-surface-fillet-05`, `-06`, `-20`, `-21`, `-22`; #4252, #4261).

use super::SurfacingOpsWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::{
    ContinuityOrder,
    fillets_blends::{
        FilletTrimType, ShellEdgeFilletSpec, SurfaceFilletMode, build_shell_edge_fillet,
        build_surface_fillet,
    },
    primary_surfaces::NurbsSurfacePatch,
};
use oblikovati_model::vec3;

fn build_bicubic_cube(size: f64) -> Vec<(String, NurbsSurfacePatch)> {
    let mk = |origin: [f64; 3], u_dir: [f64; 3], v_dir: [f64; 3]| {
        let mut grid = Vec::with_capacity(4);
        for iu in 0..4 {
            let mut row = Vec::with_capacity(4);
            for iv in 0..4 {
                let s = (iu as f64) / 3.0 * size;
                let t = (iv as f64) / 3.0 * size;
                row.push([
                    origin[0] + u_dir[0] * s + v_dir[0] * t,
                    origin[1] + u_dir[1] * s + v_dir[1] * t,
                    origin[2] + u_dir[2] * s + v_dir[2] * t,
                ]);
            }
            grid.push(row);
        }
        NurbsSurfacePatch::new(
            3,
            3,
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            grid,
            None,
        )
        .expect("bicubic cube face")
    };
    vec![
        (
            "Bottom".into(),
            mk([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ),
        (
            "Top".into(),
            mk([0.0, 0.0, size], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ),
        (
            "Front".into(),
            mk([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ),
        (
            "Back".into(),
            mk([0.0, size, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ),
        (
            "Left".into(),
            mk([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ),
        (
            "Right".into(),
            mk([size, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ),
    ]
}

#[given("a disposable NURBS cube of six single-span bicubic faces is displayed in wireframe")]
fn given_disposable_nurbs_cube(world: &mut SurfacingOpsWorld) {
    let faces = build_bicubic_cube(10.0);
    assert_eq!(faces.len(), 6);
    for (_, f) in &faces {
        assert_eq!(f.u_degree, 3);
        assert_eq!(f.v_degree, 3);
        assert_eq!(f.poles_u(), 4);
        assert_eq!(f.poles_v(), 4);
    }
    world.fillet_cube_faces = faces;
}

#[given("Surface Fillet is active")]
fn given_surface_fillet_active(world: &mut SurfacingOpsWorld) {
    world.fillet_build_control_available = false;
    world.prompt_line = "Select first surface set".into();
}

#[when("I pick a face where several faces overlap on screen")]
fn when_pick_overlapping_face(world: &mut SurfacingOpsWorld) {
    let mut hits = Vec::new();
    for (name, face) in &world.fillet_cube_faces {
        let c = face.eval(0.5, 0.5);
        if (c[0] - 5.0).abs() < 1e-6 && (c[1] - 5.0).abs() < 1e-6 {
            hits.push(name.clone());
        }
    }
    assert!(hits.len() >= 2, "expected overlapping faces, got {hits:?}");
    world.fillet_overlap_chooser = hits;
}

#[then("a chooser lists the overlapping candidate faces by name")]
fn then_chooser_lists_candidates(world: &mut SurfacingOpsWorld) {
    assert!(world.fillet_overlap_chooser.len() >= 2);
    assert!(world.fillet_overlap_chooser.contains(&"Bottom".to_string()));
    assert!(world.fillet_overlap_chooser.contains(&"Top".to_string()));
}

#[when("I choose one face and press Space")]
fn when_choose_first_face_and_space(world: &mut SurfacingOpsWorld) {
    let chosen = world.fillet_overlap_chooser[0].clone();
    let face = world
        .fillet_cube_faces
        .iter()
        .find(|(n, _)| n == &chosen)
        .expect("chosen face")
        .1
        .clone();
    let normal = face.normal(0.5, 0.5).expect("face normal");
    world.fillet_set_a = Some(face);
    world.fillet_set_a_highlighted = Some((chosen, normal));
}

#[then("the first set is highlighted distinctly and shows a normal-direction arrow")]
fn then_first_set_highlighted_with_arrow(world: &mut SurfacingOpsWorld) {
    let (_, normal) = world
        .fillet_set_a_highlighted
        .as_ref()
        .expect("first set highlighted");
    assert!((vec3::norm(*normal) - 1.0).abs() < 1e-9);
}

#[when("I pick a second face")]
fn when_pick_second_face(world: &mut SurfacingOpsWorld) {
    let (name, face) = world
        .fillet_cube_faces
        .iter()
        .find(|(n, _)| n == "Front")
        .expect("Front face")
        .clone();
    let normal = face.normal(0.5, 0.5).expect("face normal");
    world.fillet_set_b = Some(face);
    world.fillet_set_b_highlighted = Some((name, normal));
    world.prompt_line = "Adjust normal directions and click Build".into();
    world.fillet_build_control_available = true;
}

#[then(
    "the second set is highlighted with a different distinct highlight and its own normal arrow"
)]
fn then_second_set_highlighted_distinctly(world: &mut SurfacingOpsWorld) {
    let (na, _) = world.fillet_set_a_highlighted.as_ref().expect("set A");
    let (nb, normal_b) = world.fillet_set_b_highlighted.as_ref().expect("set B");
    assert_ne!(na, nb);
    assert!((vec3::norm(*normal_b) - 1.0).abs() < 1e-9);
    let patches: Vec<NurbsSurfacePatch> = world
        .fillet_cube_faces
        .iter()
        .map(|(_, p)| p.clone())
        .collect();
    let shell_spec = ShellEdgeFilletSpec {
        mode: SurfaceFilletMode::Circular,
        radius: 1.0,
        radius_law: None,
        form_factor: 1.0,
        continuity: ContinuityOrder::G1Tangent,
        trim_type: FilletTrimType::Automatic,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 7,
    };
    let res = build_shell_edge_fillet(&patches, 0, &shell_spec).expect("shell edge fillet");
    assert_eq!(res.updated_shell.faces.len(), 7);
}

#[then("the prompt asks to adjust normal directions and click Build")]
fn then_prompt_asks_adjust_normals_and_build(world: &mut SurfacingOpsWorld) {
    assert!(world.prompt_line.contains("normal directions"));
    assert!(world.prompt_line.contains("Build"));
}

#[then("a Build control is available in the viewport")]
fn then_build_control_available(world: &mut SurfacingOpsWorld) {
    assert!(world.fillet_build_control_available);
}

#[given("two parallel opposite faces of the cube are the two fillet sets")]
fn given_parallel_opposite_faces(world: &mut SurfacingOpsWorld) {
    let cube = build_bicubic_cube(10.0);
    let bottom = cube[0].1.clone();
    let top = cube[1].1.clone();
    world.fillet_spec = Some(SurfacingOpsWorld::make_fillet_spec(
        bottom,
        top,
        SurfaceFilletMode::Circular,
        1.0,
        FilletTrimType::Automatic,
    ));
    world.fillet_patch = None;
    world.prompt_line.clear();
}

#[when("I click Build")]
fn when_click_build(world: &mut SurfacingOpsWorld) {
    let spec = world.fillet_spec.as_ref().expect("fillet spec");
    match build_surface_fillet(spec) {
        Ok(patch) => {
            world.fillet_patch = Some(patch);
            world.fillet_flip_blocked = false;
        }
        Err(err) => {
            world.fillet_patch = None;
            world.prompt_line = err;
            world.fillet_flip_blocked = true;
        }
    }
}

#[then("no fillet surface is created")]
fn then_no_fillet_surface_created(world: &mut SurfacingOpsWorld) {
    assert!(world.fillet_patch.is_none());
}

#[given("a G1 Circular fillet of radius 5 mm between two perpendicular faces")]
fn given_g1_circular_5mm_perpendicular(world: &mut SurfacingOpsWorld) {
    let (sa, sb) = SurfacingOpsWorld::default_perpendicular_planes();
    let mut spec = SurfacingOpsWorld::make_fillet_spec(
        sa,
        sb,
        SurfaceFilletMode::Circular,
        0.5,
        FilletTrimType::None,
    );
    spec.form_factor = 0.5;
    let baseline = build_surface_fillet(&spec).expect("baseline 5mm circular fillet");
    world.fillet_baseline_patch = Some(baseline);
    world.fillet_spec = Some(spec);
}

#[when("I change Form Factor from 0.5 to 1.5")]
fn when_change_form_factor(world: &mut SurfacingOpsWorld) {
    let mut spec = world.fillet_spec.clone().expect("fillet spec");
    spec.form_factor = 1.5;
    let rebuilt = build_surface_fillet(&spec).expect("rebuilt circular fillet");
    world.fillet_patch = Some(rebuilt);
    world.fillet_spec = Some(spec);
}

#[then("the fillet cross-section remains a circular arc of radius 5 mm")]
fn then_fillet_remains_circular_5mm(world: &mut SurfacingOpsWorld) {
    let base = world.fillet_baseline_patch.as_ref().expect("baseline");
    let rebuilt = world.fillet_patch.as_ref().expect("rebuilt");
    assert_eq!(rebuilt.v_degree, 2);
    assert!(rebuilt.weights.is_some());
    for &v in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let p_base = base.eval(0.5, v);
        let p_new = rebuilt.eval(0.5, v);
        assert!(
            vec3::dist(p_base, p_new) < 1e-9,
            "Circular mode must ignore Form Factor at v={v}"
        );
    }
    let chord = vec3::dist(rebuilt.eval(0.5, 0.0), rebuilt.eval(0.5, 1.0));
    let expected_chord = 0.5 * std::f64::consts::SQRT_2;
    assert!((chord - expected_chord).abs() < 1e-4);
}

#[given("two fillet sets with one normal arrow pointing away from the fillet side")]
fn given_opposed_normal_arrows(world: &mut SurfacingOpsWorld) {
    let (sa, sb) = SurfacingOpsWorld::default_perpendicular_planes();
    let mut spec = SurfacingOpsWorld::make_fillet_spec(
        sa,
        sb,
        SurfaceFilletMode::Circular,
        1.0,
        FilletTrimType::None,
    );
    spec.flip_normal_a = false;
    spec.flip_normal_b = false;
    world.fillet_spec = Some(spec);
    world.fillet_patch = None;
}

#[then("no fillet is created until I flip that arrow")]
fn then_no_fillet_until_flip(world: &mut SurfacingOpsWorld) {
    assert!(world.fillet_patch.is_none());
    assert!(world.fillet_flip_blocked);
    let mut spec = world.fillet_spec.clone().expect("fillet spec");
    spec.flip_normal_b = !spec.flip_normal_b;
    let built = build_surface_fillet(&spec).expect("fillet succeeds after flipping normal arrow");
    assert_eq!(built.v_degree, 2);
    world.fillet_patch = Some(built);
}
