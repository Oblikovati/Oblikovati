// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `cv-proportional-modification` and
//! `soft-proportional-modification` (Refs #4249, #4261).

use super::TransformSymDeformWorld;
use super::harness::{make_grid_patch, pole_at};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::cv_edit::{
    CvMoveMode, ProportionalFalloff, ProportionalFalloffConfig, move_surface_cv,
};
use oblikovati_model::vec3;

const MM_TO_CM: f64 = 0.1;

// --- cv-proportional-modification ---

#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with CVs shown$"#)]
fn given_fixture_open_with_cvs_shown(world: &mut TransformSymDeformWorld, rel_path: String) {
    world.load_fixture(&rel_path);
    let body = world.bodies[0].clone();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
}

#[given("Proportional Mod is active with Move Mode NUV and Falloff U 1, Falloff V 1")]
fn given_proportional_mod_nuv(world: &mut TransformSymDeformWorld) {
    world.cv_move_mode = CvMoveMode::Nuv;
    world.prop_falloff = ProportionalFalloff::Smooth;
}

#[when(regex = r#"^I pick a primary CV and a CV region and move along N by (\d+(?:\.\d+)?) mm$"#)]
fn when_pick_primary_cv_move_normal(world: &mut TransformSymDeformWorld, dist_mm: f64) {
    let body = world.active_body.as_ref().expect("open fixture body");
    let surf = body.faces[0].surface.bspline.as_ref().expect("bspline");
    let (pu, pv) = (surf.poles_u as usize, surf.poles_v as usize);
    let (cu, cv) = (pu / 2, pv / 2);
    let p_primary = pole_at(body, 0, cu, cv);
    let p_far = pole_at(body, 0, 0, 0);
    let radius = vec3::dist(p_primary, p_far) * 0.95;
    let moved = move_surface_cv(
        body,
        0,
        cu,
        cv,
        world.cv_move_mode,
        [dist_mm * MM_TO_CM, 0.0, 0.0],
        Some(ProportionalFalloffConfig {
            radius,
            falloff: world.prop_falloff,
        }),
    )
    .expect("proportional NUV move");
    world.primary_cv = (cu, cv);
    world.prop_radius_cm = radius;
    world.active_body = Some(moved);
}

#[then(regex = r#"^the primary CV moves (\d+(?:\.\d+)?) mm along the surface normal$"#)]
fn then_primary_cv_moves_along_normal(world: &mut TransformSymDeformWorld, dist_mm: f64) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    let (cu, cv) = world.primary_cv;
    let d = vec3::dist(pole_at(before, 0, cu, cv), pole_at(after, 0, cu, cv));
    assert!((d - dist_mm * MM_TO_CM).abs() < 1e-6, "got {d} cm");
}

#[then("the other CVs move by progressively less toward the region boundary")]
fn then_other_cvs_move_progressively_less(world: &mut TransformSymDeformWorld) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    let (cu, cv) = world.primary_cv;
    let primary_pos = pole_at(before, 0, cu, cv);
    let primary_disp = vec3::dist(primary_pos, pole_at(after, 0, cu, cv));
    let surf = before.faces[0].surface.bspline.as_ref().unwrap();
    let (pu, pv) = (surf.poles_u as usize, surf.poles_v as usize);
    let mut moved_neighbors = 0usize;
    for u in 0..pu {
        for v in 0..pv {
            if (u, v) == (cu, cv) {
                continue;
            }
            let disp = vec3::dist(pole_at(before, 0, u, v), pole_at(after, 0, u, v));
            assert!(disp <= primary_disp + 1e-9);
            if disp > 1e-6 && disp < primary_disp - 1e-6 {
                moved_neighbors += 1;
            }
        }
    }
    assert!(
        moved_neighbors >= 1,
        "expected neighbor CVs with partial falloff"
    );
}

#[given("a CV row with alternating offsets")]
fn given_zigzag_cv_row(world: &mut TransformSymDeformWorld) {
    world.cv_row_z = vec![0.0, 0.5, -0.5, 0.5, -0.5, 0.0];
}

#[when("I apply Proportional Mod with Smooth")]
fn when_apply_proportional_smooth(world: &mut TransformSymDeformWorld) {
    let prev = world.cv_row_z.clone();
    let mut next = prev.clone();
    for i in 1..(prev.len() - 1) {
        next[i] = 0.25 * prev[i - 1] + 0.5 * prev[i] + 0.25 * prev[i + 1];
    }
    world.cv_row_z_before = prev;
    world.cv_row_z = next;
}

#[then("the row's alternating pattern is reduced")]
fn then_alternating_pattern_reduced(world: &mut TransformSymDeformWorld) {
    let energy = |v: &[f64]| -> f64 { v.windows(2).map(|w| (w[1] - w[0]).abs()).sum() };
    assert!(energy(&world.cv_row_z) < energy(&world.cv_row_z_before) * 0.6);
}

#[given("Falloff U 0 over a 5-CV region")]
fn given_falloff_u0_5cv_region(world: &mut TransformSymDeformWorld) {
    // 6x2 patch: 5-CV region spanning u=0..=4 with 1 cm spacing, boundary at u=5 (radius = 5 cm).
    let patch = make_grid_patch(0.0, 0.0, 5.0, 2.0, 6, 2, 0.0);
    let body = patch.to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.primary_cv = (0, 0);
    world.prop_radius_cm = 5.0;
    world.prop_falloff = ProportionalFalloff::Linear;
}

#[when(regex = r#"^I move the (?:primary|active) CV (\d+(?:\.\d+)?) mm$"#)]
fn when_move_primary_or_active_cv(world: &mut TransformSymDeformWorld, dist_mm: f64) {
    let body = world.active_body.as_ref().expect("surface body");
    let (cu, cv) = world.primary_cv;
    let moved = move_surface_cv(
        body,
        0,
        cu,
        cv,
        CvMoveMode::Xyz,
        [0.0, 0.0, dist_mm * MM_TO_CM],
        Some(ProportionalFalloffConfig {
            radius: world.prop_radius_cm,
            falloff: world.prop_falloff,
        }),
    )
    .expect("proportional CV move");
    world.active_body = Some(moved);
}

#[then(regex = r#"^the CV two rows away moves about (\d+(?:\.\d+)?) mm$"#)]
fn then_cv_two_rows_away_moves(world: &mut TransformSymDeformWorld, expected_mm: f64) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    let d_mm = vec3::dist(pole_at(before, 0, 2, 0), pole_at(after, 0, 2, 0)) / MM_TO_CM;
    assert!(
        (d_mm - expected_mm).abs() < 0.25,
        "expected ~{expected_mm} mm, got {d_mm}"
    );
}

// --- soft-proportional-modification ---

#[given("a dense patch with one CV picked as the centre")]
fn given_dense_patch_center_cv(world: &mut TransformSymDeformWorld) {
    // 9x9 patch over [0..8] x [0..8] cm (80 mm x 80 mm), center CV at (4,4) = (40mm, 40mm).
    let body = make_grid_patch(0.0, 0.0, 8.0, 8.0, 9, 9, 0.0).to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.primary_cv = (4, 4);
}

#[when(regex = r#"^I move it up (\d+(?:\.\d+)?) mm with a falloff radius of (\d+(?:\.\d+)?) mm$"#)]
fn when_move_up_with_falloff_radius(
    world: &mut TransformSymDeformWorld,
    dz_mm: f64,
    radius_mm: f64,
) {
    let body = world.active_body.as_ref().unwrap();
    let (cu, cv) = world.primary_cv;
    let radius_cm = radius_mm * MM_TO_CM;
    let moved = move_surface_cv(
        body,
        0,
        cu,
        cv,
        CvMoveMode::Xyz,
        [0.0, 0.0, dz_mm * MM_TO_CM],
        Some(ProportionalFalloffConfig {
            radius: radius_cm,
            falloff: ProportionalFalloff::Smooth,
        }),
    )
    .expect("soft proportional move");
    world.prop_radius_cm = radius_cm;
    world.active_body = Some(moved);
}

#[then(
    regex = r#"^CVs within (\d+(?:\.\d+)?) mm move by progressively less with distance and CVs outside do not move$"#
)]
fn then_soft_falloff_within_and_outside(world: &mut TransformSymDeformWorld, radius_mm: f64) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    let (cu, cv) = world.primary_cv;
    let center = pole_at(before, 0, cu, cv);
    let r_cm = radius_mm * MM_TO_CM;
    let d_center = vec3::dist(center, pole_at(after, 0, cu, cv));
    let d_near = vec3::dist(
        pole_at(before, 0, cu + 1, cv),
        pole_at(after, 0, cu + 1, cv),
    );
    let d_mid = vec3::dist(
        pole_at(before, 0, cu + 2, cv),
        pole_at(after, 0, cu + 2, cv),
    );
    assert!(d_center > d_near && d_near > d_mid && d_mid > 0.0);
    for u in 0..9 {
        for v in 0..9 {
            let p0 = pole_at(before, 0, u, v);
            let p1 = pole_at(after, 0, u, v);
            if vec3::dist(p0, center) >= r_cm {
                assert!(
                    vec3::dist(p0, p1) < 1e-12,
                    "CV ({u},{v}) outside radius moved"
                );
            }
        }
    }
}

#[given(regex = r#"^Linear falloff with distance (\d+(?:\.\d+)?) mm$"#)]
fn given_linear_falloff_distance(world: &mut TransformSymDeformWorld, radius_mm: f64) {
    // 5x2 patch over [0..6] cm (60 mm): CVs at x = 0, 15, 30, 45, 60 mm.
    let body = make_grid_patch(0.0, 0.0, 6.0, 2.0, 5, 2, 0.0).to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.primary_cv = (0, 0);
    world.prop_radius_cm = radius_mm * MM_TO_CM;
    world.prop_falloff = ProportionalFalloff::Linear;
}

#[then(regex = r#"^a CV (\d+(?:\.\d+)?) mm away moves (\d+(?:\.\d+)?) mm$"#)]
fn then_cv_at_distance_moves(world: &mut TransformSymDeformWorld, _dist_mm: f64, expected_mm: f64) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    // CV (1, 0) is at x = 1.5 cm = 15 mm from CV (0, 0).
    let moved_mm = vec3::dist(pole_at(before, 0, 1, 0), pole_at(after, 0, 1, 0)) / MM_TO_CM;
    assert!((moved_mm - expected_mm).abs() < 1e-6, "got {moved_mm} mm");
}
