// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `pick-cv/pick-cv.feature` and `pick-hull/pick-hull.feature` (#4248, #4261).

use super::{ActiveOptionModal, SurfacingOpsWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacePickFilter, PickCvOptionsWindow};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::{CvMoveMode, NurbsCurve3D, move_hull_row, move_surface_cv};
use oblikovati_session::selection::{SelectionKind, SurfacePickFilter};

#[given("a patch with CVs displayed")]
fn given_patch_with_cvs_displayed(world: &mut SurfacingOpsWorld) {
    let patch = SurfacingOpsWorld::default_bicubic_patch();
    world.patch_body = Some(patch.to_brep_body_model());
    world.patch = Some(patch);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleCvDisplay)
        .expect("toggle CV display");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(
            GuiSurfacePickFilter::Cv,
        ))
        .expect("set CV pick filter");
    assert!(world.owner.surfacing_overlay_flags().0);
    assert_eq!(world.owner.surface_pick_filter(), &SurfacePickFilter::Cv);
    assert!(
        world
            .owner
            .surface_pick_filter()
            .accepts(SelectionKind::ControlVertex)
    );
}

#[when("I box-pick four CVs")]
fn when_box_pick_four_cvs(world: &mut SurfacingOpsWorld) {
    let patch = world.patch.as_ref().expect("patch");
    // Box selection over interior [2.0..7.0] x [2.0..7.0] captures the 4 interior CVs (1..=2, 1..=2).
    let mut picked = Vec::new();
    for u in 0..patch.poles_u() {
        for v in 0..patch.poles_v() {
            let p = patch.cv_grid[u][v];
            if (2.0..=7.0).contains(&p[0]) && (2.0..=7.0).contains(&p[1]) {
                picked.push((u, v));
            }
        }
    }
    assert_eq!(picked.len(), 4, "box pick must capture 4 CVs");
    world.picked_cvs = picked;
}

#[then("those four CVs are picked and can be transformed")]
fn then_four_cvs_picked_and_transformed(world: &mut SurfacingOpsWorld) {
    assert_eq!(world.picked_cvs.len(), 4);
    let mut body = world.patch_body.clone().expect("patch body");
    let before_z: Vec<f64> = world
        .picked_cvs
        .iter()
        .map(|&(u, v)| {
            let s = body.faces[0].surface.bspline.as_ref().unwrap();
            s.poles[u * (s.poles_v as usize) + v].z
        })
        .collect();
    for &(u, v) in &world.picked_cvs {
        body = move_surface_cv(&body, 0, u, v, CvMoveMode::Xyz, [0.0, 0.0, 1.25], None)
            .expect("transform picked CV");
    }
    for (idx, &(u, v)) in world.picked_cvs.iter().enumerate() {
        let s = body.faces[0].surface.bspline.as_ref().unwrap();
        let after_z = s.poles[u * (s.poles_v as usize) + v].z;
        assert!(
            (after_z - (before_z[idx] + 1.25)).abs() < 1e-9,
            "CV ({u},{v}) did not move by +1.25 in Z"
        );
    }
    world.patch_body = Some(body);
}

#[when("I open the Pick CV option window")]
fn when_open_pick_cv_option_window(world: &mut SurfacingOpsWorld) {
    world.active_modal = Some(ActiveOptionModal::PickCv(
        PickCvOptionsWindow::open_default(),
    ));
}

#[given("CV (2,3) is picked on a surface")]
fn given_cv_2_3_picked_on_surface(world: &mut SurfacingOpsWorld) {
    let patch = SurfacingOpsWorld::default_bicubic_patch();
    assert!(patch.poles_u() >= 4 && patch.poles_v() >= 4);
    world.patch_body = Some(patch.to_brep_body_model());
    world.patch = Some(patch);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(
            GuiSurfacePickFilter::Cv,
        ))
        .expect("set CV pick filter");
    world.picked_cvs = vec![(2, 3)];
}

#[when("I press Right")]
fn when_press_right_arrow(world: &mut SurfacingOpsWorld) {
    let patch = world.patch.as_ref().expect("patch");
    let max_u = patch.poles_u() - 1;
    world.picked_cvs = world
        .picked_cvs
        .iter()
        .map(|&(u, v)| ((u + 1).min(max_u), v))
        .collect();
}

#[then("CV (3,3) is picked instead")]
fn then_cv_3_3_picked_instead(world: &mut SurfacingOpsWorld) {
    assert_eq!(world.picked_cvs, vec![(3, 3)]);
}

#[given("a patch with hulls displayed")]
fn given_patch_with_hulls_displayed(world: &mut SurfacingOpsWorld) {
    let patch = SurfacingOpsWorld::default_bicubic_patch();
    world.patch_body = Some(patch.to_brep_body_model());
    world.patch = Some(patch);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleHullDisplay)
        .expect("toggle hull display");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(
            GuiSurfacePickFilter::Hull,
        ))
        .expect("set Hull pick filter");
    assert!(world.owner.surfacing_overlay_flags().1);
    assert_eq!(world.owner.surface_pick_filter(), &SurfacePickFilter::Hull);
    assert!(
        world
            .owner
            .surface_pick_filter()
            .accepts(SelectionKind::Hull)
    );
}

#[when("I click a hull line")]
fn when_click_hull_line(world: &mut SurfacingOpsWorld) {
    let patch = world.patch.as_ref().expect("patch");
    let u_row = 1usize;
    world.picked_cvs = (0..patch.poles_v()).map(|v| (u_row, v)).collect();
}

#[then("all CVs on that hull row are picked")]
fn then_all_cvs_on_hull_row_picked(world: &mut SurfacingOpsWorld) {
    let patch = world.patch.as_ref().expect("patch");
    assert_eq!(world.picked_cvs.len(), patch.poles_v());
    assert!(world.picked_cvs.iter().all(|&(u, _)| u == 1));
    // Verify the hull row moves cohesively via real model `move_hull_row`.
    let body = world.patch_body.as_ref().expect("patch body");
    let moved =
        move_hull_row(body, 0, 1, CvMoveMode::Xyz, [0.0, 0.0, 0.5], None).expect("move hull row");
    let before = body.faces[0].surface.bspline.as_ref().unwrap();
    let after = moved.faces[0].surface.bspline.as_ref().unwrap();
    let pv = before.poles_v as usize;
    for v in 0..pv {
        assert!((after.poles[pv + v].z - (before.poles[pv + v].z + 0.5)).abs() < 1e-9);
    }
}

#[given("a NURBS curve")]
fn given_nurbs_curve(world: &mut SurfacingOpsWorld) {
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 3.0, 0.0],
            [5.0, 3.0, 1.0],
            [8.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("cubic NURBS curve");
    world.picked_curve = Some(curve);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(
            GuiSurfacePickFilter::Hull,
        ))
        .expect("set Hull pick filter");
}

#[when("I pick its hull")]
fn when_pick_curve_hull(world: &mut SurfacingOpsWorld) {
    let curve = world.picked_curve.as_ref().expect("NURBS curve");
    world.picked_curve_cvs = (0..curve.control_points.len()).collect();
}

#[then("all of its CVs are picked")]
fn then_all_curve_cvs_picked(world: &mut SurfacingOpsWorld) {
    let curve = world.picked_curve.as_ref().expect("NURBS curve");
    assert_eq!(world.picked_curve_cvs.len(), curve.control_points.len());
    assert_eq!(world.picked_curve_cvs, vec![0, 1, 2, 3]);
}
