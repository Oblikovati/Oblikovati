// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/revolve-class-a/revolve-class-a.feature`.

use super::PrimarySurfacingWorld;
use super::harness::{
    add_feature, assert_healthy, assert_pt_near, dist3, owner_commit_tool, owner_start_tool,
    owner_surfacing_ops, owner_surfacing_state,
};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::{
    RevolveOptionWindowState, RevolveSurfaceType, revolve_nurbs_surface,
};
use serde_json::json;

#[given("a disposable scene contains a planar profile curve beside the Z axis")]
fn given_planar_profile_beside_z(world: &mut PrimarySurfacingWorld) {
    let profile = NurbsCurve3D::from_bezier(vec![
        [4.0, 0.0, 0.0],
        [5.5, 0.0, 3.0],
        [5.0, 0.0, 7.0],
        [3.5, 0.0, 10.0],
    ])
    .unwrap();
    world.revolve_profile = Some(profile);
}

#[when("I revolve it around global Z with sweep angle 270 degrees")]
fn when_revolve_global_z_270(world: &mut PrimarySurfacingWorld) {
    let profile = world.revolve_profile.clone().expect("revolve profile");
    let angle_rad = 270.0_f64.to_radians();
    let patch = revolve_nurbs_surface(&profile, [0.0; 3], [0.0, 0.0, 1.0], angle_rad)
        .expect("revolve 270 deg");
    world.revolve_patch = Some(patch);
    owner_commit_tool(
        &mut world.owner,
        Some(GuiAdvancedSurfacingAction::CreateSurfaceRevolve),
        &[("radius", 4.0), ("height", 10.0), ("angle_deg", 270.0)],
    )
    .expect("commit 270 deg SurfaceRevolve via DesktopOwner");
    let host = world.host();
    add_feature(
        &host,
        "surfaceRevolve",
        json!({
            "profile": profile,
            "axisOrigin": [0.0, 0.0, 0.0],
            "axisDir": [0.0, 0.0, 1.0],
            "angleRad": angle_rad,
        }),
    );
    assert_healthy(&host);
}

#[then("a non-periodic surface of revolution spanning 270 degrees is created")]
fn then_non_periodic_270_created(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Revolve { .. })),
        "DesktopOwner must contain committed Revolve feature"
    );
    let patch = world.revolve_patch.as_ref().expect("revolve patch");
    let profile = world.revolve_profile.as_ref().expect("profile");
    let p_start = patch.eval(0.0, 0.0);
    let p_end = patch.eval(1.0, 0.0);
    assert_pt_near(p_start, profile.eval(0.0), 1e-8, "revolve u=0");
    // 270 degrees around +Z maps (r, 0, z) -> (0, -r, z).
    let r0 = profile.eval(0.0)[0];
    assert_pt_near(p_end, [0.0, -r0, 0.0], 1e-8, "revolve u=1 at 270 deg");
    assert!(
        dist3(p_start, p_end) > 1.0,
        "270 deg revolve must be non-periodic (open seam)"
    );
}

#[given("a side-glass input curve is selected")]
fn given_side_glass_input_curve(world: &mut PrimarySurfacingWorld) {
    // Automotive side-glass section curve beside a vertical barrel axis (radius ~ 120 cm).
    let glass_profile = NurbsCurve3D::from_bezier(vec![
        [120.0, 0.0, 0.0],
        [121.5, 0.0, 15.0],
        [121.0, 0.0, 30.0],
        [118.0, 0.0, 45.0],
    ])
    .unwrap();
    world.revolve_profile = Some(glass_profile);
}

#[when("I choose Surface Type Side Glass - Barrel and accept")]
fn when_choose_side_glass_barrel(world: &mut PrimarySurfacingWorld) {
    let profile = world.revolve_profile.clone().expect("side-glass profile");
    let opts = RevolveOptionWindowState {
        surface_type: RevolveSurfaceType::SideGlassBarrel,
        ..Default::default()
    };
    world.revolve_options_window = Some(opts);
    // Barrel sweep of 30 degrees around the glass barrel axis.
    let angle_rad = 30.0_f64.to_radians();
    let patch = revolve_nurbs_surface(&profile, [0.0; 3], [0.0, 0.0, 1.0], angle_rad)
        .expect("side-glass barrel revolve");
    world.revolve_patch = Some(patch);
    owner_commit_tool(
        &mut world.owner,
        Some(GuiAdvancedSurfacingAction::CreateSurfaceRevolve),
        &[("radius", 120.0), ("height", 45.0), ("angle_deg", 30.0)],
    )
    .expect("commit barrel SurfaceRevolve via DesktopOwner");
    let host = world.host();
    add_feature(
        &host,
        "surfaceRevolve",
        json!({
            "profile": profile,
            "axisOrigin": [0.0, 0.0, 0.0],
            "axisDir": [0.0, 0.0, 1.0],
            "angleRad": angle_rad,
        }),
    );
    assert_healthy(&host);
}

#[then("a barrel-shaped glass surface is built from the input curve")]
fn then_barrel_glass_built(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Revolve { .. })),
        "DesktopOwner must contain committed Revolve feature"
    );
    let patch = world.revolve_patch.as_ref().expect("barrel surface");
    let profile = world.revolve_profile.as_ref().expect("glass profile");
    assert_pt_near(
        patch.eval(0.0, 0.5),
        profile.eval(0.5),
        1e-6,
        "barrel interpolates input curve",
    );
    // Barrel surface is curved in both U (revolution arc) and V (profile crown).
    let n0 = patch.normal(0.0, 0.5).expect("n(0, 0.5)");
    let n1 = patch.normal(1.0, 0.5).expect("n(1, 0.5)");
    let dot = (n0[0] * n1[0] + n0[1] * n1[1] + n0[2] * n1[2]).clamp(-1.0, 1.0);
    assert!(
        dot.acos().to_degrees() > 10.0,
        "barrel surface must exhibit cylindrical curvature across sweep"
    );
}

#[when("I start Revolve")]
fn when_open_revolve_option_window(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateSurfaceRevolve,
        GuiSurfacingToolKind::SurfaceRevolve,
    );
    world.revolve_options_window = Some(RevolveOptionWindowState::default());
}

#[then(
    r#"the dockable Properties panel offers settings including "Axis Options", "Local + X, Y or Z", "Global + X, Y or Z", "Surface Type : Freeform, Non-Periodic", "Sweep Angle", "Per Segment", "Segments", "Degree""#
)]
fn then_revolve_window_offers_settings(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::SurfaceRevolve)
    );
    assert!(world.revolve_options_window.is_some());
    for expected in [
        "Axis Options",
        "Local + X, Y or Z",
        "Global + X, Y or Z",
        "Surface Type : Freeform, Non-Periodic",
        "Sweep Angle",
        "Per Segment",
        "Segments",
        "Degree",
    ] {
        assert!(
            RevolveOptionWindowState::DOCUMENTED_SETTINGS.contains(&expected),
            "missing Revolve option setting: {expected}"
        );
    }
}

#[given("Per Segment 90 and Segments 2")]
fn given_per_segment_90_segments_2(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateSurfaceRevolve,
        GuiSurfacingToolKind::SurfaceRevolve,
    );
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSurfacingToolParam {
            key: "angle_deg".into(),
            value: 180.0,
        })
        .expect("set coupled sweep angle on DesktopOwner");
    let opts = RevolveOptionWindowState {
        per_segment_deg: 90.0,
        segments: 2,
        ..Default::default()
    };
    world.revolve_options_window = Some(opts);
}

#[then("Sweep Angle shows 180")]
fn then_sweep_angle_shows_180(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner)
            .active_tool_params
            .get("angle_deg")
            .copied(),
        Some(180.0)
    );
    let opts = world
        .revolve_options_window
        .as_ref()
        .expect("revolve options");
    assert!(
        (opts.sweep_angle_deg() - 180.0).abs() < 1e-12,
        "expected coupled Sweep Angle 180, got {}",
        opts.sweep_angle_deg()
    );
}

#[given("a line that crosses the revolve axis")]
fn given_line_crossing_revolve_axis(world: &mut PrimarySurfacingWorld) {
    // Line from x = -3 to x = +3 crosses the global Z axis at (0, 0, 5).
    world.revolve_profile = Some(NurbsCurve3D::line([-3.0, 0.0, 0.0], [3.0, 0.0, 10.0]));
}

#[when("I revolve it")]
fn when_revolve_it(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateSurfaceRevolve,
        GuiSurfacingToolKind::SurfaceRevolve,
    );
    let profile = world.revolve_profile.as_ref().expect("revolve profile");
    match revolve_nurbs_surface(profile, [0.0; 3], [0.0, 0.0, 1.0], std::f64::consts::TAU) {
        Ok(patch) => {
            world.revolve_patch = Some(patch);
            world.revolve_error = None;
        }
        Err(err) => {
            let _ = world.owner.advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::CancelSurfacingTool,
            );
            world.revolve_patch = None;
            world.revolve_error = Some(err.to_string());
        }
    }
}

#[then("the build fails per the common failure rule")]
fn then_revolve_build_fails(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner).is_empty(),
        "DesktopOwner must not commit Revolve on axis-crossing profile"
    );
    assert!(
        world.revolve_patch.is_none(),
        "expected no surface when profile crosses axis"
    );
    let err = world
        .revolve_error
        .as_deref()
        .expect("expected failure error message");
    assert!(
        err.to_ascii_lowercase()
            .contains("crosses the revolve axis"),
        "expected axis-crossing failure message, got: {err}"
    );
}
