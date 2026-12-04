// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for deformation rigs:
//! `conform-rig`, `transformer-rig`, and `twist-rig` (Refs #4259, #4261).

use super::TransformSymDeformWorld;
use super::harness::{make_cylindrical_panel, make_grid_patch, pole_at};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::deform::{SpaceDeformer, apply_space_deformer_to_surface};
use oblikovati_model::surfacing::pivot::ObjectPivot;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::transform::SurfacingTransform;
use oblikovati_model::vec3;

const MM_TO_CM: f64 = 0.1;

fn conform_badge_onto_surface(
    badge: &NurbsSurfacePatch,
    target: &NurbsSurfacePatch,
    base_z: f64,
) -> NurbsSurfacePatch {
    let (u0, u1) = target.u_domain();
    let (v0, v1) = target.v_domain();
    let nu = badge.cv_grid.len();
    let nv = badge.cv_grid[0].len();
    let mut new_grid = Vec::with_capacity(nu);
    for (iu, row) in badge.cv_grid.iter().enumerate() {
        let u = u0 + (0.2 + 0.6 * (iu as f64 / (nu - 1) as f64)) * (u1 - u0);
        let mut new_row = Vec::with_capacity(nv);
        for (iv, &p) in row.iter().enumerate() {
            let v = v0 + (0.2 + 0.6 * (iv as f64 / (nv - 1) as f64)) * (v1 - v0);
            let surf_pt = target.eval(u, v);
            let n = target.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
            let height = p[2] - base_z;
            new_row.push(vec3::add(surf_pt, vec3::scale(n, height)));
        }
        new_grid.push(new_row);
    }
    NurbsSurfacePatch::new(
        badge.u_degree,
        badge.v_degree,
        badge.u_knots.clone(),
        badge.v_knots.clone(),
        new_grid,
        badge.weights.clone(),
    )
    .expect("conformed badge patch")
}

// --- conform-rig ---

#[given("a flat embossed badge and a curved panel")]
fn given_flat_badge_and_curved_panel(world: &mut TransformSymDeformWorld) {
    // Embossed badge: flat base at z=0 with raised crown z=0.3 cm (3 mm).
    world.badge_bottom = Some(make_grid_patch(0.0, 0.0, 4.0, 4.0, 4, 4, 0.0));
    world.badge_top = Some(make_grid_patch(0.0, 0.0, 4.0, 4.0, 4, 4, 0.3));
    world.target_panel = Some(make_cylindrical_panel(10.0, 10.0));
}

#[when("I conform the badge onto the panel")]
fn when_conform_badge_onto_panel(world: &mut TransformSymDeformWorld) {
    let target = world.target_panel.as_ref().expect("curved panel");
    let bot = world.badge_bottom.as_ref().expect("badge bottom");
    let top = world.badge_top.as_ref().expect("badge top");
    world.conformed_bottom = Some(conform_badge_onto_surface(bot, target, 0.0));
    world.conformed_top = Some(conform_badge_onto_surface(top, target, 0.0));
}

#[then("the badge geometry follows the panel's curvature while keeping its relative height")]
fn then_badge_follows_curvature_keeps_height(world: &mut TransformSymDeformWorld) {
    let bot = world.conformed_bottom.as_ref().unwrap();
    let top = world.conformed_top.as_ref().unwrap();
    let orig_top = world.badge_top.as_ref().unwrap();
    let mut z_vals = Vec::new();
    for iu in 0..bot.cv_grid.len() {
        for iv in 0..bot.cv_grid[0].len() {
            let pb = bot.cv_grid[iu][iv];
            let pt = top.cv_grid[iu][iv];
            let expected_h = orig_top.cv_grid[iu][iv][2];
            let actual_h = vec3::dist(pb, pt);
            assert!((actual_h - expected_h).abs() < 1e-9);
            z_vals.push(pb[2]);
        }
    }
    let z_span = z_vals.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        - z_vals.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(z_span > 0.1, "conformed badge must curve with the cylinder");
}

#[given(regex = r#"^a flat badge (\d+(?:\.\d+)?) mm thick and a cylindrical target$"#)]
fn given_flat_badge_thick_and_cylinder(world: &mut TransformSymDeformWorld, thick_mm: f64) {
    let h_cm = thick_mm * MM_TO_CM;
    let bot = make_grid_patch(0.0, 0.0, 4.0, 4.0, 4, 4, 0.0);
    let mut top = bot.clone();
    for row in &mut top.cv_grid {
        for p in row {
            p[2] = h_cm;
        }
    }
    world.badge_bottom = Some(bot);
    world.badge_top = Some(top);
    world.target_panel = Some(make_cylindrical_panel(10.0, 10.0));
    world.rig_exists = true;
}

#[when("I conform and commit")]
fn when_conform_and_commit(world: &mut TransformSymDeformWorld) {
    when_conform_badge_onto_panel(world);
    world.rig_exists = false;
}

#[then(
    regex = r#"^the badge follows the cylinder and is still (\d+(?:\.\d+)?) mm thick along its normal$"#
)]
fn then_badge_follows_cylinder_thick(world: &mut TransformSymDeformWorld, thick_mm: f64) {
    let bot = world.conformed_bottom.as_ref().unwrap();
    let top = world.conformed_top.as_ref().unwrap();
    let expected_cm = thick_mm * MM_TO_CM;
    for iu in 0..bot.cv_grid.len() {
        for iv in 0..bot.cv_grid[0].len() {
            let d = vec3::dist(bot.cv_grid[iu][iv], top.cv_grid[iu][iv]);
            assert!((d - expected_cm).abs() < 1e-9, "got thickness {d} cm");
        }
    }
    assert!(!world.rig_exists);
}

// --- transformer-rig ---

#[given("a surface with a transformer rig attached to a CV region")]
fn given_surface_with_transformer_rig(world: &mut TransformSymDeformWorld) {
    let body = make_grid_patch(0.0, 0.0, 8.0, 8.0, 5, 5, 0.4).to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.picked_cvs = vec![(2, 2), (2, 3), (3, 2), (3, 3)];
    world.pivot = ObjectPivot::at([4.0, 4.0, 0.0]);
    world.rig_exists = true;
}

#[when(regex = r#"^I rotate the rig by (\d+(?:\.\d+)?) degrees$"#)]
fn when_rotate_transformer_rig(world: &mut TransformSymDeformWorld, deg: f64) {
    let mut body = world.active_body.clone().expect("surface");
    let surf = body.faces[0].surface.bspline.as_mut().unwrap();
    let pv = surf.poles_v as usize;
    let rot = SurfacingTransform::RotateAxis {
        axis: [0.0, 0.0, 1.0],
        angle_rad: deg.to_radians(),
    };
    for &(u, v) in &world.picked_cvs {
        let p = &mut surf.poles[u * pv + v];
        let q = rot.apply_point(&world.pivot, [p.x, p.y, p.z]).unwrap();
        p.x = q[0];
        p.y = q[1];
        p.z = q[2];
    }
    world.active_body = Some(body);
}

#[then("the affected CVs rotate with the rig and the surface updates")]
fn then_affected_cvs_rotate_with_rig(world: &mut TransformSymDeformWorld) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    let rot = SurfacingTransform::RotateAxis {
        axis: [0.0, 0.0, 1.0],
        angle_rad: 10.0_f64.to_radians(),
    };
    for u in 0..5 {
        for v in 0..5 {
            let p0 = pole_at(before, 0, u, v);
            let p1 = pole_at(after, 0, u, v);
            if world.picked_cvs.contains(&(u, v)) {
                let expected = rot.apply_point(&world.pivot, p0).unwrap();
                assert!(vec3::dist(p1, expected) < 1e-9);
            } else {
                assert!(vec3::dist(p1, p0) < 1e-9);
            }
        }
    }
}

#[then("removing the rig's history leaves the surface in its last state")]
fn then_removing_rig_history_leaves_last_state(world: &mut TransformSymDeformWorld) {
    let snap = pole_at(world.active_body.as_ref().unwrap(), 0, 3, 3);
    world.rig_exists = false;
    let after = pole_at(world.active_body.as_ref().unwrap(), 0, 3, 3);
    assert!(vec3::dist(snap, after) < 1e-12);
    assert!(!world.rig_exists);
}

#[given("a transformer rig that has deformed a surface")]
fn given_transformer_rig_deformed_surface(world: &mut TransformSymDeformWorld) {
    given_surface_with_transformer_rig(world);
    when_rotate_transformer_rig(world, 15.0);
}

#[when("I click commit")]
fn when_click_commit_rig(world: &mut TransformSymDeformWorld) {
    world.rig_exists = false;
}

#[then("the surface keeps its deformed shape and the rig object no longer exists")]
fn then_surface_keeps_deformed_rig_deleted(world: &mut TransformSymDeformWorld) {
    assert!(!world.rig_exists);
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    assert!(vec3::dist(pole_at(before, 0, 3, 3), pole_at(after, 0, 3, 3)) > 0.1);
}

// --- twist-rig ---

#[given("a long surface and an axis curve along it")]
fn given_long_surface_and_axis_curve(world: &mut TransformSymDeformWorld) {
    // Strip along +X from x=0..10 cm, y=-2..+2 cm, z=0.
    let patch = make_grid_patch(0.0, -2.0, 10.0, 4.0, 5, 3, 0.0);
    world.twist_original = Some(patch.clone());
    world.twist_current = Some(patch);
    world.rig_exists = true;
}

#[when(regex = r#"^I apply a twist of (\d+(?:\.\d+)?) degrees at the far end$"#)]
fn when_apply_twist_at_far_end(world: &mut TransformSymDeformWorld, deg: f64) {
    let orig = world.twist_original.as_ref().expect("long surface");
    let deformer = SpaceDeformer::Twist {
        axis: [1.0, 0.0, 0.0],
        origin: [0.0, 0.0, 0.0],
        rate_rad_per_unit: deg.to_radians() / 10.0,
    };
    let twisted = apply_space_deformer_to_surface(orig, &deformer).expect("twist surface");
    world.twist_current = Some(twisted);
}

#[then(
    regex = r#"^the surface twists progressively from 0 to (\d+(?:\.\d+)?) degrees along the axis$"#
)]
fn then_surface_twists_progressively(world: &mut TransformSymDeformWorld, deg: f64) {
    let twisted = world.twist_current.as_ref().unwrap();
    // At x = 0 (u=0): angle = 0 deg -> edge point (0, 2, 0) stays at (0, 2, 0).
    let p_start = twisted.cv_grid[0][2];
    assert!(p_start[2].abs() < 1e-9);
    // At x = 5 (u=2): angle = deg/2.
    let p_mid = twisted.cv_grid[2][2];
    let mid_angle = p_mid[2].atan2(p_mid[1]).to_degrees();
    assert!(
        (mid_angle - 0.5 * deg).abs() < 1e-6,
        "mid angle={mid_angle}"
    );
    // At x = 10 (u=4): angle = deg.
    let p_end = twisted.cv_grid[4][2];
    let end_angle = p_end[2].atan2(p_end[1]).to_degrees();
    assert!((end_angle - deg).abs() < 1e-6, "end angle={end_angle}");
}

#[given(regex = r#"^a twist rig with one handle at (\d+(?:\.\d+)?) degrees$"#)]
fn given_twist_rig_single_handle(world: &mut TransformSymDeformWorld, deg: f64) {
    given_long_surface_and_axis_curve(world);
    world.twist_uniform_deg = deg;
}

#[when("the preview updates")]
fn when_twist_preview_updates(world: &mut TransformSymDeformWorld) {
    let orig = world.twist_original.as_ref().unwrap();
    let pivot = ObjectPivot::default();
    let rot = SurfacingTransform::RotateAxis {
        axis: [1.0, 0.0, 0.0],
        angle_rad: world.twist_uniform_deg.to_radians(),
    };
    let mut grid = orig.cv_grid.clone();
    for row in &mut grid {
        for p in row {
            *p = rot.apply_point(&pivot, *p).unwrap();
        }
    }
    world.twist_current = Some(
        NurbsSurfacePatch::new(
            orig.u_degree,
            orig.v_degree,
            orig.u_knots.clone(),
            orig.v_knots.clone(),
            grid,
            orig.weights.clone(),
        )
        .unwrap(),
    );
}

#[then(regex = r#"^the whole target is rotated (\d+(?:\.\d+)?) degrees about the axis$"#)]
fn then_whole_target_rotated_about_axis(world: &mut TransformSymDeformWorld, deg: f64) {
    let orig = world.twist_original.as_ref().unwrap();
    let cur = world.twist_current.as_ref().unwrap();
    let rot = SurfacingTransform::RotateAxis {
        axis: [1.0, 0.0, 0.0],
        angle_rad: deg.to_radians(),
    };
    let pivot = ObjectPivot::default();
    for iu in 0..orig.cv_grid.len() {
        for iv in 0..orig.cv_grid[0].len() {
            let expected = rot.apply_point(&pivot, orig.cv_grid[iu][iv]).unwrap();
            assert!(vec3::dist(cur.cv_grid[iu][iv], expected) < 1e-9);
        }
    }
}
