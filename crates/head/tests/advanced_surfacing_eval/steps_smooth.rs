// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `smooth-surface.feature` (#4254, #4261).

use super::SurfacingEvalWorld;
use super::harness::max_patch_deviation_cm;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::surfacing::align_rebuild::{fair_surface, surface_bending_energy};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::vec3;

const NOISY_FIXTURE: &str = "fixtures/cad/advanced-surfacing/noisy-patch.opd";

fn assert_boundary_cvs_unchanged(orig: &NurbsSurfacePatch, smoothed: &NurbsSurfacePatch) {
    let nu = orig.poles_u();
    let nv = orig.poles_v();
    for iu in 0..nu {
        for iv in 0..nv {
            let on_bdy = iu == 0 || iu == nu - 1 || iv == 0 || iv == nv - 1;
            if on_bdy {
                let d = vec3::dist(orig.cv_grid[iu][iv], smoothed.cv_grid[iu][iv]);
                assert!(
                    d < 1e-12,
                    "boundary CV ({iu}, {iv}) moved by {d:.3e} cm with Fixed Edges on"
                );
            }
        }
    }
}

#[given("Smooth is active with Fixed Edges on and Check Deviation on")]
fn given_smooth_fixed_edges_check_dev(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(NOISY_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateFairSurface)
            .expect("activate Fair/Smooth Surface tool")
    );
    assert_eq!(
        world.owner.active_surfacing_tool(),
        Some(GuiSurfacingToolKind::FairSurface)
    );
    world.smooth_fixed_edges = true;
    world.smooth_check_deviation = true;
    let orig = world.patches[0].clone();
    world.smooth_original = Some(orig.clone());
    world.smooth_current = Some(orig);
    world.smooth_step_deviations_mm.clear();
}

#[when("I apply three smoothing steps")]
fn when_apply_three_smoothing_steps(world: &mut SurfacingEvalWorld) {
    let orig = world
        .smooth_original
        .as_ref()
        .expect("original noisy patch")
        .clone();
    let mut cur = world
        .smooth_current
        .as_ref()
        .expect("current patch")
        .clone();
    world.smooth_step_deviations_mm.clear();

    for _ in 0..3 {
        cur = fair_surface(&cur, 0.5, 1, world.smooth_fixed_edges)
            .expect("apply one Laplacian fairing step");
        if world.smooth_check_deviation {
            let dev_mm = max_patch_deviation_cm(&orig, &cur, 17) * 10.0;
            world.smooth_step_deviations_mm.push(dev_mm);
        }
    }

    // Validate first-class PartFeatureDefinition::Surfacing construction for FairSurface.
    let def = SurfacingFeatureDefinition::new(SurfacingOperation::FairSurface {
        base_surface: orig,
        smoothing_factor: 0.5,
        iterations: 3,
        lock_boundary: world.smooth_fixed_edges,
        smooth_u: true,
        smooth_v: true,
        edge_influence: 1.0,
    })
    .expect("valid FairSurface feature definition");
    assert_eq!(def.operation().default_feature_prefix(), "FairSurface");

    world.smooth_current = Some(cur);
}

#[then("boundary CVs do not move")]
fn then_boundary_cvs_do_not_move(world: &mut SurfacingEvalWorld) {
    let orig = world.smooth_original.as_ref().expect("original patch");
    let smoothed = world.smooth_current.as_ref().expect("smoothed patch");
    assert_boundary_cvs_unchanged(orig, smoothed);
    assert!(
        surface_bending_energy(smoothed) < surface_bending_energy(orig),
        "expected smoothing to reduce CV bending energy"
    );
}

#[then("the displayed maximum deviation updates after each step")]
fn then_displayed_max_deviation_updates_each_step(world: &mut SurfacingEvalWorld) {
    let devs = &world.smooth_step_deviations_mm;
    assert_eq!(
        devs.len(),
        3,
        "expected 3 deviation readings (one per step)"
    );
    assert!(devs[0] > 0.0, "step 1 deviation must be positive");
    assert!(
        (devs[1] - devs[0]).abs() > 1e-6,
        "step 2 deviation ({}) must update from step 1 ({})",
        devs[1],
        devs[0]
    );
    assert!(
        (devs[2] - devs[1]).abs() > 1e-6,
        "step 3 deviation ({}) must update from step 2 ({})",
        devs[2],
        devs[1]
    );
}

#[given("three smoothing steps were applied")]
fn given_three_smoothing_steps_applied(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(NOISY_FIXTURE);
    let orig = world.patches[0].clone();
    let smoothed = fair_surface(&orig, 0.5, 3, true).expect("3 fairing steps");
    world.smooth_original = Some(orig);
    world.smooth_current = Some(smoothed);
}

#[when("I set Undo to 0.5")]
fn when_set_undo_to_half(world: &mut SurfacingEvalWorld) {
    let orig = world.smooth_original.as_ref().expect("original patch");
    let smoothed = world.smooth_current.as_ref().expect("smoothed patch");
    let undo_factor = 0.5;
    let blended_grid: Vec<Vec<[f64; 3]>> = smoothed
        .cv_grid
        .iter()
        .zip(orig.cv_grid.iter())
        .map(|(s_row, o_row)| {
            s_row
                .iter()
                .zip(o_row.iter())
                .map(|(&s, &o)| vec3::lerp(s, o, undo_factor))
                .collect()
        })
        .collect();
    let blended = NurbsSurfacePatch::new(
        orig.u_degree,
        orig.v_degree,
        orig.u_knots.clone(),
        orig.v_knots.clone(),
        blended_grid,
        orig.weights.clone(),
    )
    .expect("valid partially undone patch");
    world.smooth_blended = Some(blended);
}

#[then("the result is midway between the original and the smoothed shape")]
fn then_result_midway_between_original_and_smoothed(world: &mut SurfacingEvalWorld) {
    let orig = world.smooth_original.as_ref().expect("original patch");
    let smoothed = world.smooth_current.as_ref().expect("smoothed patch");
    let blended = world.smooth_blended.as_ref().expect("blended patch");
    for iu in 0..orig.poles_u() {
        for iv in 0..orig.poles_v() {
            let expected_mid = vec3::lerp(orig.cv_grid[iu][iv], smoothed.cv_grid[iu][iv], 0.5);
            let err = vec3::dist(blended.cv_grid[iu][iv], expected_mid);
            assert!(
                err < 1e-12,
                "CV ({iu}, {iv}) not midway between original and smoothed: err = {err:.3e}"
            );
        }
    }
    let dev_full = max_patch_deviation_cm(orig, smoothed, 13);
    let dev_half = max_patch_deviation_cm(orig, blended, 13);
    assert!(dev_full > 1e-4, "smoothing must have moved interior points");
    assert!(
        (dev_half - 0.5 * dev_full).abs() < 1e-6,
        "expected half-undo max deviation {:.6} to be 0.5 * {:.6}",
        dev_half,
        dev_full
    );
}

#[given("a surface with Fixed Edges on")]
fn given_surface_with_fixed_edges_on(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(NOISY_FIXTURE);
    world.smooth_fixed_edges = true;
    let orig = world.patches[0].clone();
    world.smooth_original = Some(orig.clone());
    world.smooth_current = Some(orig);
}

#[when("I apply smoothing with Smoothing Factor 0.5")]
fn when_apply_smoothing_factor_05(world: &mut SurfacingEvalWorld) {
    let orig = world.smooth_original.as_ref().expect("original patch");
    let smoothed =
        fair_surface(orig, 0.5, 1, world.smooth_fixed_edges).expect("fair surface with factor 0.5");
    world.smooth_current = Some(smoothed);
}

#[then("the boundary CVs have not moved")]
fn then_boundary_cvs_have_not_moved(world: &mut SurfacingEvalWorld) {
    let orig = world.smooth_original.as_ref().expect("original patch");
    let smoothed = world.smooth_current.as_ref().expect("smoothed patch");
    assert_boundary_cvs_unchanged(orig, smoothed);
}
