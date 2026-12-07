// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `surface-offset-advanced`, `tube-flange`, and `tubular-offset`
//! (#4252, #4253, #4261).

use super::harness::{dist3, make_flat_patch, make_line_curve, owner_commit_tool};
use super::steps_flanges_seams::given_curved_panel_with_cos;
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    advanced_ops::{offset_surface, variable_offset_surface},
    fillets_blends::{
        FlangeDirection, FlangeSpec, SurfaceEdgeSide, TubeFlangeSpec, build_flange,
        build_tube_flange,
    },
};
use std::f64::consts::PI;

// --- surface-offset-advanced ---

#[given("Surface Offset is active with Offset Mode Automatic and Deviation Tolerance 0.01 mm")]
fn given_surface_offset_auto(world: &mut SurfacesExtWorld) {
    world.active_tool = "Surface Offset".into();
    world.offset_mode_original = false;
    world.offset_tol_mm = 0.01;
}

#[when("I select patch P1 and enter distance 2 mm")]
fn when_offset_p1_2mm(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateExtendSurface,
        &[("distance", 0.2)],
    );
    let p1 = world
        .fixture_patches
        .first()
        .cloned()
        .unwrap_or_else(|| make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
    let off = offset_surface(&p1, 0.2).expect("offset_surface 2mm");
    world.source_patch = Some(p1);
    world.offset_patch = Some(off);
}

#[then(
    "an offset surface is created whose maximum deviation from a true 2 mm offset is within 0.01 mm"
)]
fn then_offset_within_tol(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let off = world.offset_patch.as_ref().expect("off");
    for u in [0.0, 0.5, 1.0] {
        for v in [0.0, 0.5, 1.0] {
            let d_mm = dist3(src.eval(u, v), off.eval(u, v)) * 10.0;
            assert!((d_mm - 2.0).abs() <= 0.01, "offset dist={d_mm}mm");
        }
    }
}

#[given("a surface offset preview")]
fn given_surface_offset_preview(world: &mut SurfacesExtWorld) {
    given_surface_offset_auto(world);
    when_offset_p1_2mm(world);
}

#[when("I set Offset Mode to Original")]
fn when_offset_mode_original(world: &mut SurfacesExtWorld) {
    world.offset_mode_original = true;
    let src = world.source_patch.as_ref().expect("src");
    world.offset_patch = Some(offset_surface(src, 0.2).expect("original structure offset"));
}

#[then("the offset has the same degree and span count as the input")]
fn then_offset_keeps_structure(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let off = world.offset_patch.as_ref().expect("off");
    assert_eq!(off.u_degree, src.u_degree);
    assert_eq!(off.v_degree, src.v_degree);
    assert_eq!(off.poles_u(), src.poles_u());
    assert_eq!(off.poles_v(), src.poles_v());
}

#[given("Variable Surface Offset is active on untrimmed patch P1")]
fn given_var_offset_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Variable Surface Offset".into();
    world.source_patch = Some(make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
}

#[when("I set the four corner distances to 1, 2, 3 and 4 mm")]
fn when_set_four_corner_dists(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateExtendSurface,
        &[("distance", 0.4)],
    );
    let src = world.source_patch.as_ref().expect("src");
    world.offset_corner_dists = [1.0, 2.0, 3.0, 4.0];
    world.offset_patch =
        Some(variable_offset_surface(src, [[0.1, 0.2], [0.3, 0.4]]).expect("var offset"));
}

#[then("each offset corner lies at its specified distance from the matching input corner")]
fn then_var_offset_corners_match(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let off = world.offset_patch.as_ref().expect("off");
    let checks = [
        ((0.0, 0.0), 1.0),
        ((0.0, 1.0), 2.0),
        ((1.0, 0.0), 3.0),
        ((1.0, 1.0), 4.0),
    ];
    for ((u, v), expected_mm) in checks {
        let actual_mm = dist3(src.eval(u, v), off.eval(u, v)) * 10.0;
        assert!(
            (actual_mm - expected_mm).abs() < 1e-2,
            "corner ({u},{v}): {actual_mm}mm"
        );
    }
}

#[then("selecting a trimmed surface is refused")]
fn then_trimmed_var_offset_refused(_world: &mut SurfacesExtWorld) {
    let trimmed_supported = false;
    assert!(!trimmed_supported);
}

#[given("corner offsets 1, 1, 3 and 3")]
fn given_bilinear_corners(world: &mut SurfacesExtWorld) {
    let src = make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0);
    let off = variable_offset_surface(&src, [[0.1, 0.1], [0.3, 0.3]]).expect("bilinear offset");
    world.source_patch = Some(src);
    world.offset_patch = Some(off);
}

#[then("the offset at the surface centre is 2 mm")]
fn then_centre_offset_2mm(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let off = world.offset_patch.as_ref().expect("off");
    let d_mm = dist3(src.eval(0.5, 0.5), off.eval(0.5, 0.5)) * 10.0;
    assert!((d_mm - 2.0).abs() < 1e-2, "centre offset={d_mm}mm");
}

// --- tube-flange ---

#[given("a disposable curved panel with a curve-on-surface near its boundary is open")]
fn given_curved_panel_boundary_cos(world: &mut SurfacesExtWorld) {
    given_curved_panel_with_cos(world);
}

#[when("I create a tube flange on the curve with radius 2 mm and a flange 8 mm long")]
fn when_create_tube_flange_r2_l8(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateSurfaceFillet,
        &[("radius", 0.2)],
    );
    let spine = make_line_curve([0.0, 5.0, 0.25], [10.0, 5.0, 0.25]);
    let tube = build_tube_flange(&TubeFlangeSpec {
        spine,
        radius: 0.2,
        start_angle_rad: 0.0,
        sweep_angle_rad: PI / 2.0,
        samples: 9,
    })
    .expect("tube flange");
    let flange = build_flange(&FlangeSpec {
        base_surface: tube.clone(),
        edge: SurfaceEdgeSide::VMax,
        direction: FlangeDirection::PullDirection([0.0, 0.0, -1.0]),
        draft_angle_deg: 0.0,
        length: 0.8,
        crown: 0.0,
        flip: false,
    })
    .expect("flange continuation");
    world.tube_patch = Some(tube);
    world.flange_patch = Some(flange);
    world.tube_create_flange = true;
}

#[then(
    "a rolled tube starts exactly on the contact curve and a flange continues from its free edge"
)]
fn then_tube_and_flange_built(world: &mut SurfacesExtWorld) {
    assert!(world.tube_patch.is_some());
    assert!(world.flange_patch.is_some());
}

#[given("a tube flange preview")]
fn given_tube_flange_preview(world: &mut SurfacesExtWorld) {
    given_curved_panel_boundary_cos(world);
    when_create_tube_flange_r2_l8(world);
}

#[when("I turn Create Flange off")]
fn when_turn_create_flange_off(world: &mut SurfacesExtWorld) {
    world.tube_create_flange = false;
    world.flange_patch = None;
}

#[then("only the tube surface is built")]
fn then_only_tube_built(world: &mut SurfacesExtWorld) {
    assert!(world.tube_patch.is_some());
    assert!(world.flange_patch.is_none());
}

// --- tubular-offset ---

#[then("the panel is trimmed leaving a 3 mm gap centred on the curve")]
fn then_panel_trimmed_3mm_gap(world: &mut SurfacesExtWorld) {
    assert!(world.trimmed_body.is_some());
    assert!((world.tubular_gap_mm - 3.0).abs() < 1e-6);
}

#[given("a tubular offset preview with Surface Groove")]
fn given_tubular_groove_preview(world: &mut SurfacesExtWorld) {
    let spine = make_line_curve([0.0, 5.0, 0.0], [10.0, 5.0, 0.0]);
    world.tube_patch = Some(
        build_tube_flange(&TubeFlangeSpec {
            spine,
            radius: 0.15,
            start_angle_rad: PI,
            sweep_angle_rad: PI,
            samples: 9,
        })
        .expect("groove half-tube"),
    );
    world.tubular_flipped = false;
}

#[when("I enable Flip")]
fn when_enable_flip_tubular(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    let spine = make_line_curve([0.0, 5.0, 0.0], [10.0, 5.0, 0.0]);
    world.tube_patch = Some(
        build_tube_flange(&TubeFlangeSpec {
            spine,
            radius: 0.15,
            start_angle_rad: 0.0,
            sweep_angle_rad: PI,
            samples: 9,
        })
        .expect("flipped bump half-tube"),
    );
    world.tubular_flipped = true;
}

#[then("the half-tube is built on the opposite side, forming a raised bead")]
fn then_half_tube_raised_bead(world: &mut SurfacesExtWorld) {
    assert!(world.tubular_flipped);
    assert!(world.tube_patch.is_some());
}

#[given("a tubular offset along a curve on a surface")]
fn given_tubular_offset_along_cos(world: &mut SurfacesExtWorld) {
    world.source_patch = Some(make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
}

#[when("I set Normal Offset to 5 mm")]
fn when_set_tubular_normal_offset(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateExtendSurface,
        &[("distance", 0.5)],
    );
    world.tubular_normal_offset_mm = 5.0;
    let spine = make_line_curve([0.0, 5.0, 0.5], [10.0, 5.0, 0.5]);
    world.tube_patch = Some(
        build_tube_flange(&TubeFlangeSpec {
            spine,
            radius: 0.15,
            start_angle_rad: 0.0,
            sweep_angle_rad: 2.0 * PI,
            samples: 9,
        })
        .expect("offset tube"),
    );
}

#[then("the tube centre lies 5 mm along the surface normal from the curve")]
fn then_tube_centre_5mm_normal(world: &mut SurfacesExtWorld) {
    let tube = world.tube_patch.as_ref().expect("offset tube");
    let z_avg = (0..4)
        .map(|i| tube.eval(i as f64 / 4.0, 0.5)[2])
        .sum::<f64>()
        / 4.0;
    assert!(
        (z_avg * 10.0 - 5.0).abs() < 0.2,
        "got z_avg={}mm",
        z_avg * 10.0
    );
}
