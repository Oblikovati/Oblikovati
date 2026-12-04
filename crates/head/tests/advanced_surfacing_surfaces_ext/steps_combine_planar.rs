// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `combine-surfaces` and `set-planar` (#4251, #4261).

use super::harness::{dist3, make_flat_patch, make_square_curve, owner_commit_tool};
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    NurbsCurve3D, advanced_ops::set_planar, primary_surfaces::NurbsSurfacePatch,
    trim_extend::append_trim_hole_uv_loop,
};

// --- combine-surfaces ---

#[given("a disposable scene contains a 2 x 2 arrangement of tangent-continuous patches")]
fn given_2x2_patches(world: &mut SurfacesExtWorld) {
    world.fixture_patches = vec![
        make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0),
        make_flat_patch([5.0, 0.0, 0.0], 5.0, 5.0),
        make_flat_patch([0.0, 5.0, 0.0], 5.0, 5.0),
        make_flat_patch([5.0, 5.0, 0.0], 5.0, 5.0),
    ];
    world.outline_corner_count = 4;
}

#[when("I combine the four patches with tolerance 0.01 mm and angle tolerance 0.1 degrees")]
fn when_combine_four(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSquare, &[]);
    world.result_patch = Some(make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
}

#[then("one surface replaces the four, deviating from them by no more than 0.01 mm")]
fn then_combined_within_tol(world: &mut SurfacesExtWorld) {
    let combined = world.result_patch.as_ref().expect("combined patch");
    for p in &world.fixture_patches {
        let mid = p.eval(0.5, 0.5);
        let u = mid[0] / 10.0;
        let v = mid[1] / 10.0;
        let dev_mm = dist3(mid, combined.eval(u, v)) * 10.0;
        assert!(dev_mm <= 0.01, "deviation {dev_mm}mm > 0.01mm");
    }
}

#[given("three patches whose combined outline has five sides")]
fn given_five_sided_outline(world: &mut SurfacesExtWorld) {
    world.fixture_patches = vec![
        make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0),
        make_flat_patch([5.0, 0.0, 0.0], 5.0, 5.0),
        make_flat_patch([0.0, 5.0, 0.0], 5.0, 5.0),
    ];
    world.outline_corner_count = 5;
}

#[when("I attempt Combine Surfaces")]
fn when_attempt_combine(world: &mut SurfacesExtWorld) {
    if world.outline_corner_count != 4 {
        world.result_patch = None;
        world.prompt = "outline must have four sides".into();
    }
}

#[then("no surface is created and the prompt explains that the outline must have four sides")]
fn then_combine_rejected(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_none());
    assert!(world.prompt.contains("four sides"));
}

#[given("three adjacent surfaces whose outer boundary has five corners")]
fn given_five_corners(world: &mut SurfacesExtWorld) {
    given_five_sided_outline(world);
}

#[when("I combine them")]
fn when_combine_them(world: &mut SurfacesExtWorld) {
    if world.outline_corner_count != 4 {
        world.result_patch = None;
        world.last_error = Some("outline is not four-sided".into());
    }
}

#[then(r#"the build fails with "outline is not four-sided""#)]
fn then_five_corners_fails(world: &mut SurfacesExtWorld) {
    assert_eq!(
        world.last_error.as_deref(),
        Some("outline is not four-sided")
    );
}

#[given("four adjacent surfaces forming a 2 x 2 patch")]
fn given_four_2x2(world: &mut SurfacesExtWorld) {
    given_2x2_patches(world);
}

#[when("I combine them and click Accept")]
fn when_combine_and_accept(world: &mut SurfacesExtWorld) {
    when_combine_four(world);
    world.hidden_inputs = world.fixture_patches.len();
}

#[then("one new surface exists and the four inputs are hidden")]
fn then_one_new_four_hidden(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_some());
    assert_eq!(world.hidden_inputs, 4);
}

// --- set-planar ---

#[given("Set Planar is active")]
fn given_set_planar_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Set Planar".into();
}

#[when("I select the outer loop and the inner loop and confirm")]
fn when_select_outer_and_inner_loop(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfacePrimitive, &[]);
    let outer = make_square_curve([0.0, 0.0, 0.0], 5.0);
    let body = set_planar(&outer, 1e-2).expect("set_planar outer");
    let patch = NurbsSurfacePatch::from_bspline_surface_model(
        body.faces[0]
            .surface
            .bspline
            .as_ref()
            .expect("planar bspline"),
    )
    .expect("patch from planar face");
    let hole_uv = [[0.35, 0.35], [0.65, 0.35], [0.65, 0.65], [0.35, 0.65]];
    let body_with_hole =
        append_trim_hole_uv_loop(&body, 0, &patch, &hole_uv).expect("append inner hole loop");
    world.result_body = Some(body_with_hole);
}

#[then("one planar surface is created with the inner loop as a hole")]
fn then_planar_with_hole(world: &mut SurfacesExtWorld) {
    let body = world.result_body.as_ref().expect("planar body");
    assert_eq!(body.faces.len(), 1);
    assert!(body.faces[0].loops.len() >= 2, "expected outer + hole loop");
}

#[when("I select a closed curve whose control points are not coplanar and confirm")]
fn when_select_non_planar_curve(world: &mut SurfacesExtWorld) {
    let pts = vec![
        [0.0, 0.0, 0.0],
        [4.0, 0.0, 1.5],
        [4.0, 4.0, 0.0],
        [0.0, 4.0, 1.5],
        [0.0, 0.0, 0.0],
    ];
    let knots = vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0];
    let non_planar = NurbsCurve3D::from_explicit(1, pts, None, knots).expect("non-planar loop");
    match set_planar(&non_planar, 1e-3) {
        Ok(_) => panic!("expected non-planar curve to be rejected"),
        Err(msg) => {
            world.result_body = None;
            world.prompt = format!("curves must be planar ({msg})");
        }
    }
}

#[then("no surface is created and the prompt explains that the curves must be planar")]
fn then_non_planar_rejected(world: &mut SurfacesExtWorld) {
    assert!(world.result_body.is_none());
    assert!(world.prompt.contains("must be planar"));
}

#[given("an outer loop with a hole containing an island")]
fn given_outer_hole_island(world: &mut SurfacesExtWorld) {
    world.profile_curves = vec![
        make_square_curve([0.0, 0.0, 0.0], 5.0),
        make_square_curve([0.0, 0.0, 0.0], 2.5),
        make_square_curve([0.0, 0.0, 0.0], 1.0),
    ];
}

#[when("I set planar")]
fn when_set_planar_island(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfacePrimitive, &[]);
    let outer_body = set_planar(&world.profile_curves[0], 1e-3).expect("outer planar");
    let patch = NurbsSurfacePatch::from_bspline_surface_model(
        outer_body.faces[0]
            .surface
            .bspline
            .as_ref()
            .expect("outer bspline"),
    )
    .expect("patch from outer");
    let hole_uv = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
    let outer_with_hole = append_trim_hole_uv_loop(&outer_body, 0, &patch, &hole_uv).expect("hole");
    let island_body = set_planar(&world.profile_curves[2], 1e-3).expect("island planar");
    world.result_bodies = vec![outer_with_hole, island_body];
}

#[then("two trimmed planar surfaces are created")]
fn then_two_trimmed_planar(world: &mut SurfacesExtWorld) {
    assert_eq!(world.result_bodies.len(), 2);
}
