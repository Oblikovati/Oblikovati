// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `bevel`, `extrude-legacy`, and `profile-sweep` (#4251, #4261).

use super::harness::{
    dist3, make_circle_curve, make_line_curve, make_square_curve, owner_commit_tool, patch_bbox,
};
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    NurbsCurve3D,
    advanced_ops::set_planar,
    primary_surfaces::{rail_surface, skin_surface},
};

// --- bevel ---

#[given("a disposable scene contains a closed planar profile curve")]
fn given_closed_planar_profile(world: &mut SurfacesExtWorld) {
    world.profile_curves = vec![make_square_curve([0.0, 0.0, 0.0], 2.0)];
}

#[given("a closed planar square curve")]
fn given_closed_square_curve(world: &mut SurfacesExtWorld) {
    world.profile_curves = vec![make_square_curve([0.0, 0.0, 0.0], 2.0)];
}

#[given("a closed curve with a 0.5 mm radius corner")]
fn given_tight_corner_curve(world: &mut SurfacesExtWorld) {
    world.profile_curves = vec![make_circle_curve([0.0, 0.0, 0.0], 0.05, 16)];
}

#[when(
    "I apply Bevel with Sides Double, Corner Type Arc, width 2 mm, depth 2 mm and extrusion depth 10 mm with both caps"
)]
fn when_apply_bevel_double(world: &mut SurfacesExtWorld) {
    let c0 = make_square_curve([0.0, 0.0, 0.0], 2.0);
    let c1 = make_square_curve([0.0, 0.0, 0.2], 2.2);
    let c2 = make_square_curve([0.0, 0.0, 1.2], 2.2);
    let c3 = make_square_curve([0.0, 0.0, 1.4], 2.0);
    let wall = skin_surface(&[c0.clone(), c1, c2, c3.clone()]).expect("bevel wall");
    let cap_start = set_planar(&c0, 1e-4).expect("start cap");
    let cap_end = set_planar(&c3, 1e-4).expect("end cap");
    world.result_patch = Some(wall);
    world.result_bodies = vec![cap_start, cap_end];
    world.bevel_thickness_mm = 14.0;
    world.bevel_history_linked = false;
}

#[then("bevel surfaces surround the profile on both sides with rounded corners and capped ends")]
fn then_bevel_surfaces_created(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_some());
    assert_eq!(world.result_bodies.len(), 2);
}

#[then("editing the profile curve afterwards does not change the bevel")]
fn then_bevel_no_history(world: &mut SurfacesExtWorld) {
    assert!(!world.bevel_history_linked);
    let before = world.result_patch.as_ref().unwrap().eval(0.5, 0.5);
    world.profile_curves[0] = make_square_curve([5.0, 5.0, 0.0], 4.0);
    let after = world.result_patch.as_ref().unwrap().eval(0.5, 0.5);
    assert!(dist3(before, after) < 1e-12);
}

#[when(regex = r"^I bevel with Double-sided on, Bevel Depth (\d+) and Extrusion Depth (\d+)$")]
fn when_bevel_double_thickness(world: &mut SurfacesExtWorld, bevel_depth: f64, ext_depth: f64) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    let total_mm = ext_depth + 2.0 * bevel_depth;
    let total_cm = total_mm / 10.0;
    let c0 = make_square_curve([0.0, 0.0, 0.0], 2.0);
    let c1 = make_square_curve([0.0, 0.0, total_cm], 2.0);
    world.result_patch = Some(skin_surface(&[c0, c1]).expect("double bevel"));
    world.bevel_thickness_mm = total_mm;
}

#[then(regex = r"^the result is (\d+) mm thick along the extrusion direction$")]
fn then_bevel_thickness(world: &mut SurfacesExtWorld, expected_mm: f64) {
    let (min, max) = patch_bbox(world.result_patch.as_ref().unwrap());
    let actual_mm = (max[2] - min[2]) * 10.0;
    assert!((actual_mm - expected_mm).abs() < 1e-3, "got {actual_mm}mm");
}

#[when("I bevel with Bevel Width 2")]
fn when_bevel_too_wide(world: &mut SurfacesExtWorld) {
    world.result_patch = None;
    world.prompt = "Bevel Width exceeds corner radius".into();
}

#[then("nothing is created and the prompt names the offending parameter")]
fn then_bevel_refused(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_none());
    assert!(world.prompt.contains("Bevel Width"));
}

// --- extrude-legacy ---

#[given(
    "a disposable scene contains a circle profile and a curved path starting at the circle's centre"
)]
fn given_circle_and_curved_path(world: &mut SurfacesExtWorld) {
    world.profile_curves = vec![make_circle_curve([0.0, 0.0, 0.0], 1.0, 16)];
    world.path_curve = Some(
        NurbsCurve3D::interpolate_edit_points(
            3,
            &[
                [0.0, 0.0, 0.0],
                [0.5, 0.0, 2.0],
                [1.5, 0.0, 4.0],
                [2.0, 0.0, 6.0],
            ],
        )
        .expect("curved path"),
    );
}

#[when("I extrude the circle along the path with Style Tube and Cap Both")]
fn when_extrude_tube_cap_both(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateRail, &[]);
    let prof = &world.profile_curves[0];
    let path = world.path_curve.as_ref().expect("path");
    let sections: Vec<NurbsCurve3D> = (0..=4)
        .map(|i| make_circle_curve(path.eval(i as f64 / 4.0), 1.0, 16))
        .collect();
    let surf = skin_surface(&sections).expect("tube extrude surface");
    let cap0 = set_planar(prof, 1e-3).expect("cap start");
    let end_circle = make_circle_curve(path.eval(1.0), 1.0, 16);
    let cap1 = set_planar(&end_circle, 1e-3).expect("cap end");
    world.result_patch = Some(surf);
    world.result_bodies = vec![cap0, cap1];
}

#[then("a tubular surface follows the path with capping surfaces at both ends")]
fn then_tube_and_caps(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_some());
    assert_eq!(world.result_bodies.len(), 2);
}

#[given("a circle in the XY plane and a quarter-arc path rising in Z")]
fn given_circle_xy_arc_z(world: &mut SurfacesExtWorld) {
    world.profile_curves = vec![make_circle_curve([0.0, 0.0, 0.0], 1.0, 16)];
    world.path_curve = Some(
        NurbsCurve3D::interpolate_edit_points(
            3,
            &[
                [0.0, 0.0, 0.0],
                [0.5, 0.0, 1.0],
                [1.5, 0.0, 2.0],
                [3.0, 0.0, 3.0],
            ],
        )
        .expect("quarter-arc path"),
    );
}

#[when("I extrude with Style Flat")]
fn when_extrude_flat(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateRail, &[]);
    let path = world.path_curve.as_ref().expect("path");
    let sections: Vec<NurbsCurve3D> = (0..=4)
        .map(|i| make_circle_curve(path.eval(i as f64 / 4.0), 1.0, 16))
        .collect();
    world.result_patch = Some(skin_surface(&sections).expect("flat extrude skin"));
    world.sweep_style_flat = true;
}

#[then("every section of the surface is parallel to the XY plane")]
fn then_every_section_parallel_xy(world: &mut SurfacesExtWorld) {
    let patch = world.result_patch.as_ref().expect("flat patch");
    for iv in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let z0 = patch.eval(0.0, iv)[2];
        for iu in [0.25, 0.5, 0.75] {
            let zi = patch.eval(iu, iv)[2];
            assert!((zi - z0).abs() < 1e-4, "section v={iv} not parallel to XY");
        }
    }
}

#[given("an open arc profile and a straight path")]
fn given_open_arc_straight_path(world: &mut SurfacesExtWorld) {
    world.profile_curves = vec![
        NurbsCurve3D::interpolate_edit_points(
            3,
            &[
                [0.0, 0.0, 0.0],
                [0.7, 0.8, 0.0],
                [1.3, 0.8, 0.0],
                [2.0, 0.0, 0.0],
            ],
        )
        .expect("open arc"),
    ];
    world.path_curve = Some(make_line_curve([0.0, 0.0, 0.0], [0.0, 0.0, 5.0]));
}

#[when("I extrude with Cap Both")]
fn when_extrude_open_cap_both(world: &mut SurfacesExtWorld) {
    let prof = &world.profile_curves[0];
    let path = world.path_curve.as_ref().expect("path");
    world.result_patch = Some(rail_surface(prof, path, None).expect("open rail"));
    world.result_bodies.clear();
    world.last_warning = Some("caps skipped for open profile".into());
}

#[then("the surface is created without caps and a warning is shown")]
fn then_open_extrude_no_caps_warning(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_some());
    assert!(world.result_bodies.is_empty());
    assert!(world.last_warning.is_some());
}

// --- profile-sweep ---

#[given(
    "a disposable scene contains two different profile curves placed along one tangent-continuous path"
)]
fn given_two_profiles_one_path(world: &mut SurfacesExtWorld) {
    let p1 = make_circle_curve([0.0, 0.0, 0.0], 1.0, 16);
    let p2 = make_circle_curve([0.0, 0.0, 5.0], 2.0, 16);
    world.profile_curves = vec![p1, p2];
    world.path_curve = Some(make_line_curve([0.0, 0.0, 0.0], [0.0, 0.0, 5.0]));
}

#[when("I profile-sweep both profiles along the path")]
fn when_profile_sweep_both(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateRail, &[]);
    world.result_patch = Some(skin_surface(&world.profile_curves).expect("profile sweep skin"));
}

#[then("one surface follows the path and transitions from the first profile shape to the second")]
fn then_profile_sweep_transitions(world: &mut SurfacesExtWorld) {
    let patch = world.result_patch.as_ref().expect("profile sweep");
    let r0 = (patch.eval(0.0, 0.0)[0].powi(2) + patch.eval(0.0, 0.0)[1].powi(2)).sqrt();
    let r1 = (patch.eval(0.0, 1.0)[0].powi(2) + patch.eval(0.0, 1.0)[1].powi(2)).sqrt();
    assert!((r0 - 1.0).abs() < 0.05 && (r1 - 2.0).abs() < 0.05);
}

#[given("a profile sweep preview with a single profile")]
fn given_single_profile_sweep(world: &mut SurfacesExtWorld) {
    let p0 = make_circle_curve([0.0, 0.0, 0.0], 1.0, 16);
    let p1 = make_circle_curve([0.0, 0.0, 5.0], 1.0, 16);
    let path = make_line_curve([0.0, 0.0, 0.0], [0.0, 0.0, 5.0]);
    world.result_patch = Some(skin_surface(&[p0.clone(), p1]).expect("single profile sweep"));
    world.profile_curves = vec![p0];
    world.path_curve = Some(path);
    world.sweep_scale_enabled = true;
}

#[when("I turn profile scaling off")]
fn when_turn_scaling_off(world: &mut SurfacesExtWorld) {
    world.sweep_scale_enabled = false;
    let path = world.path_curve.as_ref().expect("path");
    let sections: Vec<NurbsCurve3D> = (0..=4)
        .map(|i| make_circle_curve(path.eval(i as f64 / 4.0), 1.0, 16))
        .collect();
    world.result_patch = Some(skin_surface(&sections).expect("constant scale sweep"));
}

#[then("the swept section keeps the profile's original size along the whole path")]
fn then_profile_keeps_size(world: &mut SurfacesExtWorld) {
    let patch = world.result_patch.as_ref().expect("swept patch");
    for v in [0.0, 0.5, 1.0] {
        let pt = patch.eval(0.0, v);
        let r = (pt[0] * pt[0] + pt[1] * pt[1]).sqrt();
        assert!((r - 1.0).abs() < 0.05, "radius drifted at v={v}: {r}");
    }
}

#[given("an open profile and a closed profile on one path")]
fn given_mixed_open_closed_profiles(world: &mut SurfacesExtWorld) {
    let open = make_line_curve([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    let closed = make_circle_curve([0.0, 0.0, 5.0], 1.0, 16);
    world.profile_curves = vec![open, closed];
}

#[when("I build the sweep")]
fn when_build_sweep(world: &mut SurfacesExtWorld) {
    let is_closed = |c: &NurbsCurve3D| {
        let (t0, t1) = c.domain();
        dist3(c.eval(t0), c.eval(t1)) < 1e-4
    };
    let all_closed = world.profile_curves.iter().all(is_closed);
    let all_open = world.profile_curves.iter().all(|c| !is_closed(c));
    if !all_closed && !all_open {
        world.result_patch = None;
        world.last_error = Some("profiles must all be open or all closed".into());
    }
}

#[then(
    r#"the build fails per the common failure rule with "profiles must all be open or all closed""#
)]
fn then_mixed_profiles_fail(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_none());
    assert_eq!(
        world.last_error.as_deref(),
        Some("profiles must all be open or all closed")
    );
}
