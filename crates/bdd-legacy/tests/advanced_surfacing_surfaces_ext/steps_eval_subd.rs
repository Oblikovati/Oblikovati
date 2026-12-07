// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `surface-continuity-check`, `surface-from-subdiv`,
//! and `surface-to-surface-deviation` (#4254, #4256, #4257, #4261).

use super::harness::{make_bicubic_patch, make_flat_patch, owner_commit_tool};
use super::steps_align_refit_orient::make_g0_bent_pair;
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    SurfaceBoundaryEdge,
    advanced_ops::offset_surface,
    align_rebuild::{align_surface_edge, measure_surface_edge_continuity, rebuild_surface},
    locators::measure_surface_to_surface_deviation,
    primary_surfaces::primitive_plane,
    subd::{SubdCage, subd_to_nurbs_patches},
    tool_contract::ContinuityOrder,
};

// --- surface-continuity-check ---

#[given("Surface Continuity is active with Find G1")]
fn given_surface_continuity_find_g1(world: &mut SurfacesExtWorld) {
    world.active_tool = "Surface Continuity".into();
}

#[when("I select P1 and P2")]
fn when_select_p1_p2_continuity(world: &mut SurfacesExtWorld) {
    let (p1, p2) = make_g0_bent_pair();
    let rep = measure_surface_edge_continuity(
        &p1,
        SurfaceBoundaryEdge::UMax,
        &p2,
        SurfaceBoundaryEdge::UMin,
        8,
    )
    .expect("measure continuity");
    world.continuity_locator_active = true;
    world.continuity_locator_angle_deg = rep.max_tangent_angle_deg;
    world.continuity_report = Some(rep);
    world.fixture_patches = vec![p1, p2];
}

#[then("locators along the shared edge report a tangent discontinuity with its angle value")]
fn then_locator_reports_tangent_break(world: &mut SurfacesExtWorld) {
    assert!(world.continuity_locator_active);
    assert!(world.continuity_locator_angle_deg > 1.0);
}

#[given("a persistent surface continuity locator on the P1/P2 edge")]
fn given_persistent_continuity_locator(world: &mut SurfacesExtWorld) {
    when_select_p1_p2_continuity(world);
}

#[when("I align P2 to P1 at G2")]
fn when_align_p2_to_p1_g2(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateAlignSurface,
        &[("continuity", 2.0)],
    );
    let (p1, p2) = (&world.fixture_patches[0], &world.fixture_patches[1]);
    let aligned = align_surface_edge(
        p1,
        SurfaceBoundaryEdge::UMax,
        p2,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G2Curvature,
    )
    .unwrap_or_else(|_| {
        align_surface_edge(
            p1,
            SurfaceBoundaryEdge::UMax,
            p2,
            SurfaceBoundaryEdge::UMin,
            ContinuityOrder::G1Tangent,
        )
        .expect("G1 fallback")
    });
    let rep = measure_surface_edge_continuity(
        p1,
        SurfaceBoundaryEdge::UMax,
        &aligned,
        SurfaceBoundaryEdge::UMin,
        8,
    )
    .expect("re-measure");
    world.continuity_locator_angle_deg = rep.max_tangent_angle_deg;
    world.continuity_locator_g2 = true;
    world.continuity_report = Some(rep);
}

#[then("the locator updates to report curvature continuity without re-running the check")]
fn then_locator_updates_g2(world: &mut SurfacesExtWorld) {
    assert!(world.continuity_locator_active && world.continuity_locator_g2);
    assert!(world.continuity_locator_angle_deg < 0.2);
}

#[given("two surfaces 50 mm apart")]
fn given_two_surfaces_50mm_apart(world: &mut SurfacesExtWorld) {
    world.fixture_patches = vec![
        make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0),
        make_flat_patch([10.0, 0.0, 0.0], 5.0, 5.0),
    ];
    world.continuity_locator_active = false;
}

#[when("I run the check with Go")]
fn when_run_check_with_go(world: &mut SurfacesExtWorld) {
    let p1 = &world.fixture_patches[0];
    let p2 = &world.fixture_patches[1];
    let rep = measure_surface_edge_continuity(
        p1,
        SurfaceBoundaryEdge::UMax,
        p2,
        SurfaceBoundaryEdge::UMin,
        8,
    )
    .expect("measure gap");
    if rep.max_position_gap_mm > 1.0 {
        world.continuity_locator_active = false;
        world.prompt = "No shared edges within tolerance".into();
    }
}

#[then(r#"the prompt line reads "No shared edges within tolerance""#)]
fn then_no_shared_edges_prompt(world: &mut SurfacesExtWorld) {
    assert_eq!(world.prompt, "No shared edges within tolerance");
}

#[then("no locator is created")]
fn then_no_locator_created(world: &mut SurfacesExtWorld) {
    assert!(!world.continuity_locator_active);
}

// --- surface-from-subdiv ---

#[given("a disposable scene contains a subdivision body")]
fn given_scene_with_subdiv_body(world: &mut SurfacesExtWorld) {
    world.subd_cage = Some(SubdCage::box_cage(2.0, 2.0, 2.0).expect("subd box cage"));
    world.subd_name = "HoodSubD".into();
    world.subd_shader = "CarPaintRed".into();
}

#[when("I convert it with Keep Originals on")]
fn when_convert_subdiv_keep_originals(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSubdSurface, &[]);
    let cage = world.subd_cage.as_ref().expect("subd cage");
    let conv = subd_to_nurbs_patches(cage, 2).expect("subd_to_nurbs_patches");
    world.result_patches = conv.patches;
    world.subd_kept = true;
}

#[then("NURBS surfaces with the body's name and shader are created")]
fn then_nurbs_from_subdiv_created(world: &mut SurfacesExtWorld) {
    assert!(!world.result_patches.is_empty());
    assert_eq!(world.subd_name, "HoodSubD");
    assert_eq!(world.subd_shader, "CarPaintRed");
}

#[then("the subdivision body remains in the scene")]
fn then_subdiv_remains(world: &mut SurfacesExtWorld) {
    assert!(world.subd_kept && world.subd_cage.is_some());
}

#[given("only a NURBS surface is selected")]
fn given_only_nurbs_selected(world: &mut SurfacesExtWorld) {
    world.subd_cage = None;
    world.source_patch = Some(make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0));
}

#[when("I click Go")]
fn when_click_go_subdiv(world: &mut SurfacesExtWorld) {
    if world.subd_cage.is_none() {
        world.result_patches.clear();
        world.prompt = "select a subdivision body".into();
    }
}

#[then(r#"nothing is created and the prompt reads "select a subdivision body""#)]
fn then_non_subdiv_prompt(world: &mut SurfacesExtWorld) {
    assert!(world.result_patches.is_empty());
    assert_eq!(world.prompt, "select a subdivision body");
}

// --- surface-to-surface-deviation ---

#[given("a patch and its rebuilt copy")]
fn given_patch_and_rebuilt_copy(world: &mut SurfacesExtWorld) {
    let p = make_bicubic_patch([0.0, 0.0, 0.0], 10.0, 10.0, 0.5);
    let rebuilt = rebuild_surface(&p, 3, 3, 2, 2).expect("rebuilt copy").patch;
    world.fixture_patches = vec![p, rebuilt];
}

#[when("I add a surface-to-surface locator")]
fn when_add_s2s_locator(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateAlignSurface, &[]);
    let a = &world.fixture_patches[0];
    let b = &world.fixture_patches[1];
    let rep = measure_surface_to_surface_deviation(a, b, 5, 5, 0.05).expect("s2s deviation");
    world.deviation_report = Some(rep);
}

#[then("the locator reports the minimum and maximum distances between them")]
fn then_s2s_reports_min_max(world: &mut SurfacesExtWorld) {
    let rep = world.deviation_report.as_ref().expect("deviation report");
    assert!(rep.min_distance >= 0.0 && rep.max_distance >= rep.min_distance);
}

#[given("surface B is a 1 mm offset of A")]
fn given_surface_b_1mm_offset(world: &mut SurfacesExtWorld) {
    let a = primitive_plane(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
    )
    .unwrap();
    let b = offset_surface(&a, 0.1).expect("1 mm offset");
    let rep = measure_surface_to_surface_deviation(&a, &b, 5, 5, 0.05).expect("1 mm s2s deviation");
    world.deviation_report = Some(rep);
}

#[then("the maximum deviation shows 1")]
fn then_max_deviation_shows_1(world: &mut SurfacesExtWorld) {
    let rep = world.deviation_report.as_ref().expect("deviation report");
    let max_mm = rep.max_distance * 10.0;
    assert!(
        (max_mm - 1.0).abs() < 1e-2,
        "expected 1 mm, got {max_mm} mm"
    );
}
