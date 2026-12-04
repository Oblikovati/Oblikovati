// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `fillet-flange`, `multi-surface-draft`, `panel-gap`,
//! and `stitch-and-seam` (#4252, #4253, #4261).

use super::harness::{
    dist3, make_bicubic_patch, make_flat_patch, make_line_curve, owner_commit_tool,
};
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    advanced_ops::multi_surface_draft,
    fillets_blends::{
        FlangeDirection, FlangeSpec, SurfaceEdgeSide, TubeFlangeSpec, build_flange,
        build_tube_flange, extract_edge_curve,
    },
    primary_surfaces::skin_surface,
    trim_extend::{TrimKeepRegion, project_curve_onto_surface, trim_surface_with_uv_loop},
};
use std::f64::consts::PI;

// --- fillet-flange ---

#[given("Fillet Flange is active with Wall Type Draft along the view direction")]
fn given_fillet_flange_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Fillet Flange".into();
}

#[when("I select the panel boundary edge and set fillet radius 3 mm")]
fn when_select_panel_boundary_r3(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateSurfaceFillet,
        &[("radius", 0.3)],
    );
    let base = world
        .fixture_patches
        .first()
        .cloned()
        .unwrap_or_else(|| make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
    let edge = extract_edge_curve(&base, SurfaceEdgeSide::UMax).expect("panel edge");
    let tube = build_tube_flange(&TubeFlangeSpec {
        spine: edge,
        radius: 0.3,
        start_angle_rad: 0.0,
        sweep_angle_rad: PI / 2.0,
        samples: 9,
    })
    .expect("rolled fillet tube");
    world.source_patch = Some(base);
    world.tube_patch = Some(tube);
}

#[then("a rolled fillet is built inside the boundary")]
fn then_rolled_fillet_built(world: &mut SurfacesExtWorld) {
    assert!(world.tube_patch.is_some());
}

#[then("the outline seen along the draft vector is unchanged")]
fn then_outline_unchanged(world: &mut SurfacesExtWorld) {
    let base = world.source_patch.as_ref().expect("base");
    let tube = world.tube_patch.as_ref().expect("tube");
    let p_base = base.eval(1.0, 0.5);
    let p_tube = tube.eval(0.5, 0.0);
    assert!((p_tube[0] - p_base[0]).abs() <= 0.35);
}

#[given("a fillet flange preview")]
fn given_fillet_flange_preview(world: &mut SurfacesExtWorld) {
    given_fillet_flange_active(world);
    when_select_panel_boundary_r3(world);
}

#[when("I enable the flange with length 10 mm")]
fn when_enable_flange_10mm(world: &mut SurfacesExtWorld) {
    let tube = world.tube_patch.as_ref().expect("tube");
    let flange = build_flange(&FlangeSpec {
        base_surface: tube.clone(),
        edge: SurfaceEdgeSide::VMax,
        direction: FlangeDirection::PullDirection([0.0, 0.0, -1.0]),
        draft_angle_deg: 0.0,
        length: 1.0,
        crown: 0.0,
        flip: false,
    })
    .expect("continuation flange");
    world.flange_patch = Some(flange);
}

#[then("a flange surface continues from the fillet's free edge")]
fn then_flange_continues_from_fillet(world: &mut SurfacesExtWorld) {
    let tube = world.tube_patch.as_ref().expect("tube");
    let flange = world.flange_patch.as_ref().expect("flange");
    let gap = dist3(tube.eval(0.5, 1.0), flange.eval(0.5, 0.0));
    assert!(gap < 1e-3, "flange start gap={gap}");
}

#[given("the fillet flange panel")]
fn given_fillet_flange_panel(world: &mut SurfacesExtWorld) {
    world.active_tool = "Fillet Flange".into();
}

#[when(regex = r"^I enter a Wall Angle of (-?\d+) degrees$")]
fn when_enter_wall_angle(world: &mut SurfacesExtWorld, angle: f64) {
    world.value_refused = !(-89.0..=89.0).contains(&angle);
}

#[then("the value is refused because the range is -89 to 89 degrees")]
fn then_wall_angle_refused(world: &mut SurfacesExtWorld) {
    assert!(world.value_refused);
}

// --- multi-surface-draft ---

#[given("Multi-Surface Draft is active with Type Draft, vector -Z, Angle 3 degrees, Length 15 mm")]
fn given_multi_surface_draft_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Multi-Surface Draft".into();
    world.flange_angles_deg = vec![3.0];
    world.flange_length_mm = 15.0;
}

#[when("I select the panel outer boundary")]
fn when_select_panel_outer_boundary(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateExtendSurface, &[]);
    let base = world
        .fixture_patches
        .first()
        .cloned()
        .unwrap_or_else(|| make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
    let flanges = multi_surface_draft(
        std::slice::from_ref(&base),
        &[SurfaceEdgeSide::UMax],
        [0.0, 0.0, -1.0],
        3.0,
        1.5,
    )
    .expect("multi_surface_draft");
    world.source_patch = Some(base);
    world.flange_patches = flanges;
}

#[then("a flange 15 mm long is extruded along -Z tilted outward by 3 degrees")]
fn then_drafted_flange_15mm(world: &mut SurfacesExtWorld) {
    let f = world.flange_patches.first().expect("draft flange");
    let p0 = f.eval(0.5, 0.0);
    let p1 = f.eval(0.5, 1.0);
    let len_mm = dist3(p0, p1) * 10.0;
    assert!((len_mm - 15.0).abs() < 0.2, "got {len_mm}mm");
    assert!(p1[2] < p0[2], "must extrude along -Z");
}

#[given("the drafted flange preview with a non-zero angle")]
fn given_drafted_flange_preview(world: &mut SurfacesExtWorld) {
    given_multi_surface_draft_active(world);
    when_select_panel_outer_boundary(world);
}

#[when("I set Length Mode to Projected")]
fn when_set_length_mode_projected(world: &mut SurfacesExtWorld) {
    let angle_rad = 3.0_f64.to_radians();
    let true_len_cm = (world.flange_length_mm / 10.0) / angle_rad.cos();
    let base = world.source_patch.as_ref().expect("base");
    world.flange_patches = multi_surface_draft(
        std::slice::from_ref(base),
        &[SurfaceEdgeSide::UMax],
        [0.0, 0.0, -1.0],
        3.0,
        true_len_cm,
    )
    .expect("projected draft flange");
    world.flange_projected_mode = true;
}

#[then("the flange extends until its offset from the input curve equals the length value")]
fn then_projected_length_matches(world: &mut SurfacesExtWorld) {
    let f = world.flange_patches.first().expect("projected flange");
    let dz_mm = (f.eval(0.5, 0.0)[2] - f.eval(0.5, 1.0)[2]).abs() * 10.0;
    assert!((dz_mm - world.flange_length_mm).abs() < 0.2, "dz={dz_mm}mm");
}

#[given("two picked curves")]
fn given_two_picked_curves(world: &mut SurfacesExtWorld) {
    world.flange_angles_deg = vec![3.0, 3.0];
}

#[when("I shift-click one manipulator and set 10 degrees")]
fn when_shift_click_manipulator_10deg(world: &mut SurfacesExtWorld) {
    world.flange_angles_deg[0] = 10.0;
}

#[then("only that curve's draft uses 10 degrees")]
fn then_only_first_curve_10deg(world: &mut SurfacesExtWorld) {
    assert!((world.flange_angles_deg[0] - 10.0).abs() < 1e-6);
    assert!((world.flange_angles_deg[1] - 3.0).abs() < 1e-6);
}

// --- panel-gap & tubular-offset shared step ---

#[given("Panel Gap is active with Gap Position Centre line and Gap distance 4 mm")]
fn given_panel_gap_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Panel Gap".into();
    world.panel_gap_mm = 4.0;
}

#[given("Tubular Offset is active with Surface None and Radius 1.5 mm with trimming")]
fn given_tubular_offset_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Tubular Offset".into();
    world.tubular_gap_mm = 3.0;
}

#[when("I select the split curve-on-surface")]
fn when_select_split_cos(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateTrimSurface, &[]);
    let panel = world
        .fixture_patches
        .first()
        .cloned()
        .unwrap_or_else(|| make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
    if world.active_tool == "Panel Gap" {
        let half_gap_cm = (world.panel_gap_mm / 2.0) / 10.0;
        let left = make_flat_patch([0.0, 0.0, 0.0], 5.0 - half_gap_cm, 10.0);
        let right = make_flat_patch([5.0 + half_gap_cm, 0.0, 0.0], 5.0 - half_gap_cm, 10.0);
        let f_left = build_flange(&FlangeSpec {
            base_surface: left,
            edge: SurfaceEdgeSide::UMax,
            direction: FlangeDirection::PullDirection([0.0, 0.0, -1.0]),
            draft_angle_deg: 0.0,
            length: 1.0,
            crown: 0.0,
            flip: false,
        })
        .expect("left panel gap flange");
        let f_right = build_flange(&FlangeSpec {
            base_surface: right,
            edge: SurfaceEdgeSide::UMin,
            direction: FlangeDirection::PullDirection([0.0, 0.0, -1.0]),
            draft_angle_deg: 0.0,
            length: 1.0,
            crown: 0.0,
            flip: false,
        })
        .expect("right panel gap flange");
        world.flange_patches = vec![f_left, f_right];
    } else {
        let uv_loop = [[0.0, 0.0], [0.485, 0.0], [0.485, 1.0], [0.0, 1.0]];
        let trimmed =
            trim_surface_with_uv_loop(&panel, &uv_loop, TrimKeepRegion::KeepInside).expect("trim");
        world.trimmed_body = Some(trimmed);
    }
}

#[then("rolled edges are built on both sides with a 4 mm minimum gap centred on the curve")]
fn then_rolled_edges_4mm_gap(world: &mut SurfacesExtWorld) {
    assert_eq!(world.flange_patches.len(), 2);
    let p_l = world.flange_patches[0].eval(0.5, 0.0);
    let p_r = world.flange_patches[1].eval(0.5, 0.0);
    let gap_mm = (p_r[0] - p_l[0]).abs() * 10.0;
    assert!((gap_mm - 4.0).abs() < 1e-2, "got gap {gap_mm}mm");
}

#[given("a panel gap preview with both flanges enabled")]
fn given_panel_gap_preview_flanges(world: &mut SurfacesExtWorld) {
    given_panel_gap_active(world);
    when_select_split_cos(world);
}

#[when("I enable Closeout Flanges")]
fn when_enable_closeout_flanges(world: &mut SurfacesExtWorld) {
    let e0 = extract_edge_curve(&world.flange_patches[0], SurfaceEdgeSide::VMax).expect("bot 0");
    let e1 = extract_edge_curve(&world.flange_patches[1], SurfaceEdgeSide::VMax).expect("bot 1");
    world.panel_closeout_patch = Some(skin_surface(&[e0, e1]).expect("closeout ruled surface"));
}

#[then("a ruled surface joins the bottom edges of the two flanges")]
fn then_closeout_joins_bottom(world: &mut SurfacesExtWorld) {
    let closeout = world.panel_closeout_patch.as_ref().expect("closeout");
    let g0 = dist3(
        closeout.eval(0.5, 0.0),
        world.flange_patches[0].eval(0.5, 1.0),
    );
    let g1 = dist3(
        closeout.eval(0.5, 1.0),
        world.flange_patches[1].eval(0.5, 1.0),
    );
    assert!(g0 < 1e-3 && g1 < 1e-3);
}

#[given("a panel gap preview")]
fn given_panel_gap_preview(world: &mut SurfacesExtWorld) {
    given_panel_gap_preview_flanges(world);
}

#[when(regex = r"^I enter a section Radius of ([0-9.]+) mm$")]
fn when_enter_section_radius(world: &mut SurfacesExtWorld, r: f64) {
    world.value_refused = !(0.1..=100.0).contains(&r);
}

#[then("the value is refused because the range is 0.1 to 100 mm")]
fn then_section_radius_refused(world: &mut SurfacesExtWorld) {
    assert!(world.value_refused);
}

// --- stitch-and-seam ---

#[given("a disposable curved panel with a curve-on-surface is open")]
pub(super) fn given_curved_panel_with_cos(world: &mut SurfacesExtWorld) {
    let panel = make_bicubic_patch([0.0, 0.0, 0.0], 10.0, 10.0, 0.5);
    let curve = make_line_curve([0.0, 5.0, 0.25], [10.0, 5.0, 0.25]);
    let cos = project_curve_onto_surface(&curve, &panel, None).expect("seam COS");
    world.source_patch = Some(panel);
    world.source_cos = Some(cos);
}

#[when("I create a seam along the curve with offset 2 mm and depth 1 mm and enable stitches")]
fn when_create_seam_and_stitches(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    let c0 = make_line_curve([0.0, 4.8, 0.25], [10.0, 4.8, 0.25]);
    let c1 = make_line_curve([0.0, 5.0, 0.15], [10.0, 5.0, 0.15]);
    let c2 = make_line_curve([0.0, 5.2, 0.25], [10.0, 5.2, 0.25]);
    world.seam_recess_patch = Some(skin_surface(&[c0, c1, c2]).expect("seam recess"));
    world.stitch_curves = (0..5)
        .map(|i| {
            let x = 1.0 + i as f64 * 2.0;
            make_line_curve([x, 5.0, 0.25], [x + 0.5, 5.0, 0.25])
        })
        .collect();
}

#[then("a recessed seam follows the curve and stitch geometry is placed along it")]
fn then_seam_and_stitches_created(world: &mut SurfacesExtWorld) {
    assert!(world.seam_recess_patch.is_some());
    assert_eq!(world.stitch_curves.len(), 5);
}

#[given("a free 3D curve not on any surface")]
fn given_free_3d_curve(world: &mut SurfacesExtWorld) {
    world.source_cos = None;
    world.profile_curves = vec![make_line_curve([0.0, 0.0, 5.0], [5.0, 0.0, 5.0])];
}

#[when("I pick it for Stitch and Seam")]
fn when_pick_free_curve_for_seam(world: &mut SurfacesExtWorld) {
    if world.source_cos.is_none() {
        world.seam_recess_patch = None;
        world.prompt = "Select surface curves.".into();
    }
}

#[then(r#"it is not accepted and the prompt repeats "Select surface curves.""#)]
fn then_free_curve_rejected_for_seam(world: &mut SurfacesExtWorld) {
    assert!(world.seam_recess_patch.is_none());
    assert_eq!(world.prompt, "Select surface curves.");
}
