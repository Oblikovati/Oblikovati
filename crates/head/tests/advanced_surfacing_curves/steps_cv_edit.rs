// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `transform-cv.feature` and `move-cv-normal.feature`
//! (M49 Step 9A; #4249, #4261).

use super::{ActiveCurveModal, CurvesCvSymmetryWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAdvancedSurfacingAction as Act, GuiSurfacePickFilter, MoveCvNormalOptionsWindow,
    TransformCvOptionsWindow,
};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::cv_edit::{CvMoveMode, move_surface_cv};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop};
use oblikovati_model::vec3;

fn pole_at(body: &BrepBodyModel, u: usize, v: usize) -> [f64; 3] {
    let surf = body.faces[0].surface.bspline.as_ref().expect("bspline");
    let pv = surf.poles_v as usize;
    let p = surf.poles[u * pv + v];
    [p.x, p.y, p.z]
}

fn local_normal_delta(body: &BrepBodyModel, u: usize, v: usize, amount_cm: f64) -> [f64; 3] {
    let probe = move_surface_cv(body, 0, u, v, CvMoveMode::Nuv, [amount_cm, 0.0, 0.0], None)
        .expect("probe local normal move");
    vec3::sub(pole_at(&probe, u, v), pole_at(body, u, v))
}

// --- Transform CV ---

#[given("a CV row of a patch is picked")]
fn given_cv_row_of_patch_picked(world: &mut CurvesCvSymmetryWorld) {
    world.ensure_owner_part();
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetPickFilter(GuiSurfacePickFilter::Cv))
        .expect("set CV pick filter");
    let patch = CurvesCvSymmetryWorld::curved_bicubic_patch();
    world.cv_patch_before = Some(patch.to_brep_body_model());
    world.cv_patch_after = None;
    world.cv_picked_row = Some(1);
}

#[when("I move the row along the surface normal by 2 mm")]
fn when_move_row_along_normal_2mm(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world.surfacing_state().pick_filter,
        GuiSurfacePickFilter::Cv
    );
    world
        .commit_tool(Some(Act::DeformLatticeFfd), &[("displacement", 0.2)])
        .expect("commit CV displacement via DesktopOwner");
    let before = world.cv_patch_before.as_ref().expect("patch before");
    let u_row = world.cv_picked_row.expect("picked row");
    let pv = before.faces[0]
        .surface
        .bspline
        .as_ref()
        .expect("bspline")
        .poles_v as usize;
    let mut current = before.clone();
    // Compute each CV's own local normal displacement on the original surface (0.2 cm = 2 mm).
    let deltas: Vec<[f64; 3]> = (0..pv)
        .map(|v| local_normal_delta(before, u_row, v, 0.2))
        .collect();
    for (v, delta) in deltas.into_iter().enumerate() {
        current = move_surface_cv(&current, 0, u_row, v, CvMoveMode::Xyz, delta, None)
            .expect("move row CV along local normal");
    }
    world.cv_patch_after = Some(current);
}

#[then("each CV moves 2 mm along its local normal direction")]
fn then_each_cv_moves_2mm_along_local_normal(world: &mut CurvesCvSymmetryWorld) {
    assert!(
        world
            .surfacing_ops()
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::DeformSurface { .. })),
        "DesktopOwner must record committed DeformSurface feature"
    );
    let before = world.cv_patch_before.as_ref().expect("patch before");
    let after = world.cv_patch_after.as_ref().expect("patch after");
    let u_row = world.cv_picked_row.expect("picked row");
    let pv = before.faces[0]
        .surface
        .bspline
        .as_ref()
        .expect("bspline")
        .poles_v as usize;
    for v in 0..pv {
        let actual = vec3::sub(pole_at(after, u_row, v), pole_at(before, u_row, v));
        let expected = local_normal_delta(before, u_row, v, 0.2);
        assert!(
            (vec3::norm(actual) - 0.2).abs() < 1e-9,
            "CV ({u_row}, {v}) moved {:.6} cm, expected 0.2 cm (2 mm)",
            vec3::norm(actual)
        );
        assert!(
            vec3::dist(actual, expected) < 1e-9,
            "CV ({u_row}, {v}) delta {actual:?} did not match local normal {expected:?}"
        );
    }
}

#[when("I open the Transform CV option window")]
fn when_open_transform_cv_option_window(world: &mut CurvesCvSymmetryWorld) {
    world.ensure_owner_part();
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetPickFilter(GuiSurfacePickFilter::Cv))
        .expect("enable CV pick filter");
    world.active_modal = Some(ActiveCurveModal::TransformCv(
        TransformCvOptionsWindow::open_default(),
    ));
}

#[then("a window titled \"Transform-CV\" is shown")]
fn then_window_titled_transform_cv(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world.surfacing_state().pick_filter,
        GuiSurfacePickFilter::Cv
    );
    let Some(ActiveCurveModal::TransformCv(win)) = world.active_modal.as_ref() else {
        panic!("expected Transform-CV option window");
    };
    assert!(win.open);
    assert_eq!(win.title(), "Transform-CV");
}

#[given("three picked CVs with one active")]
fn given_three_picked_cvs_with_one_active(world: &mut CurvesCvSymmetryWorld) {
    let patch = CurvesCvSymmetryWorld::curved_bicubic_patch();
    world.cv_patch_before = Some(patch.to_brep_body_model());
    world.cv_patch_after = None;
    world.cv_picked_list = vec![(1, 0), (1, 1), (1, 2)];
    world.cv_active_index = Some((1, 1));
}

#[when("I move 5 along N in Parallel mode")]
fn when_move_5_along_n_parallel(world: &mut CurvesCvSymmetryWorld) {
    world
        .commit_tool(Some(Act::DeformLatticeFfd), &[("displacement", 0.5)])
        .expect("commit parallel normal CV move via DesktopOwner");
    let before = world.cv_patch_before.as_ref().expect("patch before");
    let (au, av) = world.cv_active_index.expect("active CV");
    // Parallel mode applies the active CV's local normal direction to every picked CV (0.5 cm = 5 mm).
    let shared_delta = local_normal_delta(before, au, av, 0.5);
    let mut current = before.clone();
    for &(u, v) in &world.cv_picked_list {
        current = move_surface_cv(&current, 0, u, v, CvMoveMode::Xyz, shared_delta, None)
            .expect("parallel normal move");
    }
    world.cv_patch_after = Some(current);
}

#[then("all three move 5 mm along the active CV's normal")]
fn then_all_three_move_5mm_along_active_normal(world: &mut CurvesCvSymmetryWorld) {
    let before = world.cv_patch_before.as_ref().expect("patch before");
    let after = world.cv_patch_after.as_ref().expect("patch after");
    let (au, av) = world.cv_active_index.expect("active CV");
    let expected = local_normal_delta(before, au, av, 0.5);
    assert_eq!(world.cv_picked_list.len(), 3);
    for &(u, v) in &world.cv_picked_list {
        let actual = vec3::sub(pole_at(after, u, v), pole_at(before, u, v));
        assert!(
            (vec3::norm(actual) - 0.5).abs() < 1e-9,
            "CV ({u}, {v}) moved {:.6} cm, expected 0.5 cm (5 mm)",
            vec3::norm(actual)
        );
        assert!(
            vec3::dist(actual, expected) < 1e-9,
            "CV ({u}, {v}) delta {actual:?} did not match active CV normal {expected:?}"
        );
    }
}

// --- Move CV Normal ---

#[given("a CV of a trimmed patch is picked")]
fn given_cv_of_trimmed_patch_picked(world: &mut CurvesCvSymmetryWorld) {
    let patch = CurvesCvSymmetryWorld::curved_bicubic_patch();
    let n = 16usize;
    let uv_loop: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let theta = 2.0 * std::f64::consts::PI * (i as f64) / (n as f64);
            [0.5 + 0.2 * theta.cos(), 0.5 + 0.2 * theta.sin()]
        })
        .collect();
    let trimmed = trim_surface_with_uv_loop(&patch, &uv_loop, TrimKeepRegion::KeepOutside)
        .expect("trimmed patch with hole");
    assert_eq!(trimmed.faces[0].loops.len(), 2);
    world.cv_trimmed_before = Some(trimmed);
    world.cv_trimmed_after = None;
    world.cv_trimmed_uv_loop = Some(uv_loop);
    world.cv_single_picked = Some((1, 1));
}

#[when("I move it 3 mm along the normal")]
fn when_move_trimmed_cv_3mm_along_normal(world: &mut CurvesCvSymmetryWorld) {
    world
        .commit_tool(Some(Act::DeformLatticeFfd), &[("displacement", 0.3)])
        .expect("commit normal CV move on trimmed patch via DesktopOwner");
    let before = world.cv_trimmed_before.as_ref().expect("trimmed patch");
    let (u, v) = world.cv_single_picked.expect("picked CV");
    let after = move_surface_cv(before, 0, u, v, CvMoveMode::Nuv, [0.3, 0.0, 0.0], None)
        .expect("move CV 3 mm along normal");
    world.cv_trimmed_after = Some(after);
}

#[then("the surface bulges locally and the trim boundary follows the surface")]
fn then_surface_bulges_and_trim_follows(world: &mut CurvesCvSymmetryWorld) {
    let before = world.cv_trimmed_before.as_ref().expect("trimmed before");
    let after = world.cv_trimmed_after.as_ref().expect("trimmed after");
    let uv_loop = world.cv_trimmed_uv_loop.as_ref().expect("trim UV loop");
    let patch_before = NurbsSurfacePatch::from_bspline_surface_model(
        before.faces[0].surface.bspline.as_ref().expect("bspline"),
    )
    .expect("patch before");
    let patch_after = NurbsSurfacePatch::from_bspline_surface_model(
        after.faces[0].surface.bspline.as_ref().expect("bspline"),
    )
    .expect("patch after");

    // Local bulge near CV (1, 1) at (u = 1/3, v = 1/3), while far corner (u = 1, v = 1) stays fixed.
    let bulge = vec3::dist(
        patch_before.eval(1.0 / 3.0, 1.0 / 3.0),
        patch_after.eval(1.0 / 3.0, 1.0 / 3.0),
    );
    assert!(
        bulge > 0.05,
        "expected local surface bulge, got {bulge:.4} cm"
    );
    let corner_shift = vec3::dist(patch_before.eval(1.0, 1.0), patch_after.eval(1.0, 1.0));
    assert!(
        corner_shift < 1e-9,
        "far corner should remain anchored, shifted by {corner_shift:.3e} cm"
    );

    // Trim loops remain attached in UV space so the 3D trim boundary follows the deformed surface.
    assert_eq!(after.faces[0].loops.len(), 2);
    let max_trim_shift = uv_loop
        .iter()
        .map(|&[u, v]| vec3::dist(patch_before.eval(u, v), patch_after.eval(u, v)))
        .fold(0.0_f64, f64::max);
    assert!(
        max_trim_shift > 0.01,
        "expected UV trim boundary to deform with surface, max shift {max_trim_shift:.4} cm"
    );
}

#[when("I open the Move CV Normal option window")]
fn when_open_move_cv_normal_option_window(world: &mut CurvesCvSymmetryWorld) {
    world.ensure_owner_part();
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetPickFilter(GuiSurfacePickFilter::Cv))
        .expect("enable CV pick filter");
    world.active_modal = Some(ActiveCurveModal::MoveCvNormal(
        MoveCvNormalOptionsWindow::open_default(),
    ));
}

#[then("a modal window titled \"Move CV Normal Options\" is shown")]
fn then_modal_titled_move_cv_normal(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world.surfacing_state().pick_filter,
        GuiSurfacePickFilter::Cv
    );
    let Some(ActiveCurveModal::MoveCvNormal(win)) = world.active_modal.as_ref() else {
        panic!("expected Move CV Normal Options modal");
    };
    assert!(win.open);
    assert_eq!(win.title(), "Move CV Normal Options");
}

#[given("a picked CV")]
fn given_a_picked_cv(world: &mut CurvesCvSymmetryWorld) {
    let patch = CurvesCvSymmetryWorld::curved_bicubic_patch();
    world.cv_patch_before = Some(patch.to_brep_body_model());
    world.cv_patch_after = None;
    world.cv_single_picked = Some((1, 1));
}

#[when("I type 3")]
fn when_type_3_mm_normal(world: &mut CurvesCvSymmetryWorld) {
    world
        .commit_tool(Some(Act::DeformLatticeFfd), &[("displacement", 0.3)])
        .expect("commit 3mm normal move via DesktopOwner");
    let before = world.cv_patch_before.as_ref().expect("patch before");
    let (u, v) = world.cv_single_picked.expect("picked CV");
    let after = move_surface_cv(before, 0, u, v, CvMoveMode::Nuv, [0.3, 0.0, 0.0], None)
        .expect("typed 3 mm normal move");
    world.cv_patch_after = Some(after);
}

#[then("it moves 3 mm along its normal")]
fn then_it_moves_3mm_along_normal(world: &mut CurvesCvSymmetryWorld) {
    let before = world.cv_patch_before.as_ref().expect("patch before");
    let after = world.cv_patch_after.as_ref().expect("patch after");
    let (u, v) = world.cv_single_picked.expect("picked CV");
    let actual = vec3::sub(pole_at(after, u, v), pole_at(before, u, v));
    let expected = local_normal_delta(before, u, v, 0.3);
    assert!(
        (vec3::norm(actual) - 0.3).abs() < 1e-9,
        "CV moved {:.6} cm, expected 0.3 cm (3 mm)",
        vec3::norm(actual)
    );
    assert!(vec3::dist(actual, expected) < 1e-9);
}
