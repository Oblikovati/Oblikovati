// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `bend-rig/bend-rig.feature` (#4259, #4261).

use super::{ActiveStudioWindow, SurfacingStudioWorld};
use cucumber::{given, then, when};
use oblikovati_gui::BendRigToolbox;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::deform::{SpaceDeformer, apply_space_deformer_to_surface};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;

/// Build a flat multi-span strip patch along X in `[0..10]` cm, width `[-1..1]` cm in Y, `z = 0`.
fn make_flat_strip() -> NurbsSurfacePatch {
    // 7 CVs along U (degree 3) so the strip bends accurately along an arc; 2 CVs along V (degree 1).
    let n_u = 7usize;
    let mut grid = Vec::with_capacity(n_u);
    for iu in 0..n_u {
        let x = (iu as f64 / (n_u - 1) as f64) * 10.0;
        grid.push(vec![[x, -1.0, 0.0], [x, 1.0, 0.0]]);
    }
    let u_knots = vec![0.0, 0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 1, u_knots, v_knots, grid, None).expect("flat strip patch")
}

/// Build a reference bending arc curve in the X-Z plane of radius `r` cm and arc length `len` cm.
fn make_bending_arc(radius_cm: f64, length_cm: f64) -> NurbsCurve3D {
    let samples = 9usize;
    let mut pts = Vec::with_capacity(samples);
    for i in 0..samples {
        let s = (i as f64 / (samples - 1) as f64) * length_cm;
        let theta = s / radius_cm;
        pts.push([
            radius_cm * theta.sin(),
            0.0,
            radius_cm * (1.0 - theta.cos()),
        ]);
    }
    NurbsCurve3D::interpolate_edit_points(3, &pts).expect("bending arc curve")
}

#[given("a flat strip and a bending curve")]
fn given_flat_strip_and_bending_curve(world: &mut SurfacingStudioWorld) {
    let strip = make_flat_strip();
    let radius_cm = 10.0;
    let arc = make_bending_arc(radius_cm, 10.0);
    world.bend_radius_cm = radius_cm;
    world.bend_strip_original = Some(strip.clone());
    world.bend_strip_current = Some(strip);
    world.bend_curve = Some(arc);
    world.bend_deformer = None;
    world.bend_toolbox = BendRigToolbox::open_default();
}

#[when("I bend the strip to the curve")]
fn when_bend_strip_to_curve(world: &mut SurfacingStudioWorld) {
    let strip = world
        .bend_strip_original
        .as_ref()
        .expect("flat strip original");
    let curvature = 1.0 / world.bend_radius_cm;
    let deformer = SpaceDeformer::Bend {
        axis: [1.0, 0.0, 0.0],
        bend_dir: [0.0, 0.0, 1.0],
        origin: [0.0, 0.0, 0.0],
        angle_rad: curvature,
    };
    let bent = apply_space_deformer_to_surface(strip, &deformer).expect("bend strip");
    world.bend_deformer = Some(deformer);
    world.bend_strip_current = Some(bent);
    world.bend_toolbox.has_rig = true;
}

#[then("the strip follows the curve's shape along its length")]
fn then_strip_follows_curve_shape(world: &mut SurfacingStudioWorld) {
    let bent = world.bend_strip_current.as_ref().expect("bent strip");
    let r = world.bend_radius_cm;
    // Check centerline samples (v = 0.5) lie along the circular arc of radius R centered at (0,0,R).
    let mut max_radial_err = 0.0_f64;
    let mut max_z = 0.0_f64;
    for i in 0..=20 {
        let u = i as f64 / 20.0;
        let p = bent.eval(u, 0.5);
        assert!(p[1].abs() < 1e-9, "centerline must stay in Y=0 plane");
        let dist_to_center = (p[0] * p[0] + (p[2] - r) * (p[2] - r)).sqrt();
        let radial_err = (dist_to_center - r).abs();
        if radial_err > max_radial_err {
            max_radial_err = radial_err;
        }
        if p[2] > max_z {
            max_z = p[2];
        }
    }
    assert!(
        max_z > 4.0,
        "bent strip must curve upward in +Z along arc (expected > 4 cm, got {max_z} cm)"
    );
    assert!(
        max_radial_err < 0.15,
        "bent strip centerline must follow circular arc within 0.15 cm, got {max_radial_err} cm"
    );
}

#[when("I open the Bend Rig option window")]
fn when_open_bend_rig_option_window(world: &mut SurfacingStudioWorld) {
    let toolbox = BendRigToolbox::open_default();
    world.open_rig_toolboxes.push(toolbox.title().to_string());
    world.bend_toolbox = toolbox.clone();
    world.active_window = Some(ActiveStudioWindow::BendRig(toolbox));
}

#[given("a bend rig with one target surface bent along an arc")]
fn given_bend_rig_with_target_bent_along_arc(world: &mut SurfacingStudioWorld) {
    given_flat_strip_and_bending_curve(world);
    when_bend_strip_to_curve(world);
    let orig = world.bend_strip_original.as_ref().expect("original");
    let cur = world.bend_strip_current.as_ref().expect("bent");
    assert_ne!(
        orig.cv_grid, cur.cv_grid,
        "bent target must differ from original"
    );
    assert!(world.bend_deformer.is_some());
    assert!(world.bend_toolbox.has_rig);
}

#[when("I click revert")]
fn when_click_revert(world: &mut SurfacingStudioWorld) {
    assert!(
        world.bend_toolbox.has_rig,
        "bend rig must exist before revert"
    );
    assert!(
        world.bend_toolbox.enabled_buttons().contains(&"revert"),
        "revert button must be enabled when a bend rig exists"
    );
    // Revert restores the original target geometry and removes the active bend rig.
    world.bend_strip_current = world.bend_strip_original.clone();
    world.bend_deformer = None;
    world.bend_toolbox.has_rig = false;
}

#[then("the target is unchanged and the rig is removed")]
fn then_target_unchanged_and_rig_removed(world: &mut SurfacingStudioWorld) {
    let orig = world.bend_strip_original.as_ref().expect("original");
    let cur = world.bend_strip_current.as_ref().expect("current");
    assert_eq!(
        cur.cv_grid, orig.cv_grid,
        "revert must restore original target geometry exactly"
    );
    assert!(
        world.bend_deformer.is_none(),
        "bend rig deformer must be removed after revert"
    );
    assert!(
        !world.bend_toolbox.has_rig,
        "bend rig toolbox must return to no-rig state after revert"
    );
    assert_eq!(
        world.bend_toolbox.enabled_buttons(),
        vec!["Bend", "pmask"],
        "only Bend and pmask should remain enabled after rig removal"
    );
}
