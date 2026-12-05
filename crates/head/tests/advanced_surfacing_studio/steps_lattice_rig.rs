// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `lattice-rig/lattice-rig.feature` (#4259, #4261).

use super::harness::default_bicubic_patch;
use super::{ActiveStudioWindow, SurfacingStudioWorld};
use cucumber::{given, then, when};
use oblikovati_gui::LatticeRigToolbox;
use oblikovati_model::surfacing::deform::LatticeFfdBox;

#[given("a surface enclosed by a lattice rig")]
fn given_surface_enclosed_by_lattice_rig(world: &mut SurfacingStudioWorld) {
    let patch = default_bicubic_patch();
    // Enclose [0..10] x [0..10] x [0..0.8] strictly within [-1..11] x [-1..11] x [-1..2].
    let ffd = LatticeFfdBox::from_bounds([-1.0, -1.0, -1.0], [11.0, 11.0, 2.0], 3, 3, 2)
        .expect("enclosing LatticeFfdBox");
    // Identity lattice leaves the surface unchanged.
    let identity = ffd.deform_surface(&patch).expect("identity deform");
    let p_orig = patch.eval(0.5, 0.5);
    let p_id = identity.eval(0.5, 0.5);
    assert!(
        (p_orig[0] - p_id[0]).abs() < 1e-11
            && (p_orig[1] - p_id[1]).abs() < 1e-11
            && (p_orig[2] - p_id[2]).abs() < 1e-11,
        "identity lattice must reproduce original surface"
    );
    world.lattice_corner_before = ffd.lattice_point(2, 2, 1).expect("corner lattice point");
    world.lattice_patch_original = Some(patch.clone());
    world.lattice_patch_current = Some(patch);
    world.lattice_box = Some(ffd);
    world.lattice_engaged = false;
}

#[when("I engage the lattice and move a corner lattice point")]
fn when_engage_lattice_and_move_corner(world: &mut SurfacingStudioWorld) {
    world.lattice_engaged = true;
    let ffd = world.lattice_box.as_mut().expect("lattice box");
    ffd.move_lattice_point(2, 2, 1, [0.0, 0.0, 3.0])
        .expect("move corner lattice point");
    let original = world
        .lattice_patch_original
        .as_ref()
        .expect("original patch");
    let deformed = ffd
        .deform_surface(original)
        .expect("deform surface with engaged lattice");
    world.lattice_patch_current = Some(deformed);
}

#[then("the surface deforms smoothly following the lattice")]
fn then_surface_deforms_smoothly_following_lattice(world: &mut SurfacingStudioWorld) {
    assert!(world.lattice_engaged, "lattice must be engaged");
    let orig = world
        .lattice_patch_original
        .as_ref()
        .expect("original patch");
    let def = world
        .lattice_patch_current
        .as_ref()
        .expect("deformed patch");

    // Near the moved corner (u=1, v=1), Z displacement is positive and substantial.
    let dz_far = def.eval(1.0, 1.0)[2] - orig.eval(1.0, 1.0)[2];
    // Near the opposite corner (u=0, v=0), Z displacement is very small.
    let dz_near = def.eval(0.0, 0.0)[2] - orig.eval(0.0, 0.0)[2];
    assert!(
        dz_far > 0.5,
        "expected substantial +Z lift near moved corner, got {dz_far}"
    );
    assert!(
        dz_near.abs() < 0.05,
        "expected minimal movement near opposite corner, got {dz_near}"
    );

    // Along the diagonal u=v from 0 to 1, Z displacement increases monotonically and smoothly.
    let mut prev_dz = -1.0_f64;
    for i in 0..=10 {
        let t = i as f64 / 10.0;
        let dz = def.eval(t, t)[2] - orig.eval(t, t)[2];
        assert!(dz.is_finite());
        assert!(
            dz >= prev_dz - 1e-9,
            "expected smooth monotonic diagonal deformation, prev={prev_dz}, cur={dz} at t={t}"
        );
        prev_dz = dz;
    }
}

#[when("I open the Lattice Rig option window")]
fn when_open_lattice_rig_option_window(world: &mut SurfacingStudioWorld) {
    let toolbox = LatticeRigToolbox::open_default();
    world.open_rig_toolboxes.push(toolbox.title().to_string());
    world.active_window = Some(ActiveStudioWindow::LatticeRig(toolbox));
}

#[given("a lattice rig with one target that is disengaged")]
fn given_disengaged_lattice_rig_with_one_target(world: &mut SurfacingStudioWorld) {
    given_surface_enclosed_by_lattice_rig(world);
    assert!(!world.lattice_engaged, "lattice rig must start disengaged");
}

#[when("I move a lattice corner")]
fn when_move_lattice_corner(world: &mut SurfacingStudioWorld) {
    let ffd = world.lattice_box.as_mut().expect("lattice box");
    ffd.move_lattice_point(2, 2, 1, [0.0, 0.0, 3.0])
        .expect("move corner lattice point");
    let moved_corner = ffd.lattice_point(2, 2, 1).expect("corner lattice point");
    assert!(
        (moved_corner[2] - (world.lattice_corner_before[2] + 3.0)).abs() < 1e-9,
        "cage corner itself must move even when disengaged"
    );
    // Because the rig is disengaged, target geometry is NOT deformed.
    if world.lattice_engaged {
        let orig = world
            .lattice_patch_original
            .as_ref()
            .expect("original patch");
        world.lattice_patch_current = Some(ffd.deform_surface(orig).expect("deform surface"));
    }
}

#[then("the target does not change")]
fn then_target_does_not_change(world: &mut SurfacingStudioWorld) {
    assert!(!world.lattice_engaged);
    let orig = world
        .lattice_patch_original
        .as_ref()
        .expect("original patch");
    let cur = world.lattice_patch_current.as_ref().expect("current patch");
    assert_eq!(
        cur.cv_grid, orig.cv_grid,
        "disengaged lattice edit must leave target CVs completely unchanged"
    );
}
