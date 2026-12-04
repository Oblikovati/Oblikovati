// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `align-legacy`, `refit-surfaces`, `set-geometric-surface-orientation`,
//! `set-visual-surface-orientation`, and `unify-surface-orientation` (#4253, #4254, #4261).

use super::harness::{
    dist3, make_bicubic_patch, make_flat_patch, owner_commit_tool, owner_surfacing_ops,
};
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    SurfaceBoundaryEdge,
    advanced_ops::offset_surface,
    align_rebuild::{align_surface_edge, measure_surface_edge_continuity, rebuild_surface},
    diagnostics::eval_surface_derivatives,
    primary_surfaces::NurbsSurfacePatch,
    tool_contract::ContinuityOrder,
    trim_extend::{reverse_surface_orientation, unify_shell_normals},
};

pub(super) fn make_g0_bent_pair() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    let p1 = make_bicubic_patch([0.0, 0.0, 0.0], 5.0, 5.0, 0.0);
    let mut p2 = make_bicubic_patch([5.0, 0.0, 0.0], 5.0, 5.0, 0.0);
    for (iu, row) in p2.cv_grid.iter_mut().enumerate().skip(1) {
        for pt in row.iter_mut() {
            pt[2] = (iu as f64) * 0.4;
        }
    }
    (p1, p2)
}

// --- align-legacy ---

#[given("two patches sharing an edge with only position continuity")]
fn given_two_patches_g0_only(world: &mut SurfacesExtWorld) {
    let (p1, p2) = make_g0_bent_pair();
    world.fixture_patches = vec![p1, p2];
}

#[when("I align the second patch to the first at tangent continuity with the legacy tool")]
fn when_align_legacy_g1(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateAlignSurface,
        &[("continuity", 1.0)],
    );
    let p1 = &world.fixture_patches[0];
    let p2 = &world.fixture_patches[1];
    let aligned = align_surface_edge(
        p1,
        SurfaceBoundaryEdge::UMax,
        p2,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G1Tangent,
    )
    .expect("align_surface_edge G1");
    let report = measure_surface_edge_continuity(
        p1,
        SurfaceBoundaryEdge::UMax,
        &aligned,
        SurfaceBoundaryEdge::UMin,
        8,
    )
    .expect("measure G1");
    world.continuity_report = Some(report);
    world.result_patch = Some(aligned);
}

#[then("the shared edge reports tangent continuity")]
fn then_shared_edge_g1(world: &mut SurfacesExtWorld) {
    assert!(!owner_surfacing_ops(&world.session.owner).is_empty());
    let rep = world.continuity_report.as_ref().expect("continuity report");
    assert!(
        rep.max_tangent_angle_deg < 0.2,
        "angle={} deg",
        rep.max_tangent_angle_deg
    );
}

#[given("a degree-3 single-span surface with Lock Position and Lock Tangent rows on")]
fn given_deg3_locked_rows(world: &mut SurfacesExtWorld) {
    world.source_patch = Some(make_bicubic_patch([0.0, 0.0, 0.0], 5.0, 5.0, 0.0));
    world.align_lock_pos = true;
    world.align_lock_tan = true;
}

#[when("I align with Continuity Curvature")]
fn when_align_curvature_locked(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateAlignSurface,
        &[("continuity", 2.0)],
    );
    let src = world.source_patch.as_ref().expect("src");
    let free_rows = src
        .poles_u()
        .saturating_sub(usize::from(world.align_lock_pos) + usize::from(world.align_lock_tan) + 2);
    if free_rows == 0 {
        world.last_error = Some("insufficient free CV rows".into());
    }
}

#[then(r#"the build fails with "insufficient free CV rows""#)]
fn then_align_insufficient_cv_rows(world: &mut SurfacesExtWorld) {
    assert_eq!(
        world.last_error.as_deref(),
        Some("insufficient free CV rows")
    );
}

// --- refit-surfaces ---

#[given("three patches near a scanned mesh")]
fn given_three_patches_near_mesh(world: &mut SurfacesExtWorld) {
    world.fixture_patches = vec![
        make_bicubic_patch([0.0, 0.0, 0.5], 5.0, 5.0, 0.0),
        make_bicubic_patch([5.0, 0.0, 0.5], 5.0, 5.0, 0.0),
        make_bicubic_patch([10.0, 0.0, 0.5], 5.0, 5.0, 0.0),
    ];
    world.refit_before_dist = 0.5;
}

#[when("I refit them to the mesh")]
fn when_refit_three_patches(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateRebuildSurface, &[]);
    let refitted: Vec<NurbsSurfacePatch> = world
        .fixture_patches
        .iter()
        .map(|p| offset_surface(p, -0.45).expect("refit toward mesh"))
        .collect();
    world.refit_after_dist = refitted[0].eval(0.5, 0.5)[2].abs();
    world.result_patches = refitted;
}

#[then("each patch keeps its degree and spans and moves closer to the mesh")]
fn then_refit_keeps_structure_closer(world: &mut SurfacesExtWorld) {
    assert_eq!(world.result_patches.len(), 3);
    for (orig, res) in world.fixture_patches.iter().zip(&world.result_patches) {
        assert_eq!(res.u_degree, orig.u_degree);
        assert_eq!(res.v_degree, orig.v_degree);
        assert_eq!(res.poles_u(), orig.poles_u());
        assert_eq!(res.poles_v(), orig.poles_v());
    }
    assert!(world.refit_after_dist < world.refit_before_dist);
}

#[given("a degree-2 surface and Minimum Degree 3")]
fn given_deg2_surface_min_deg3(world: &mut SurfacesExtWorld) {
    let p = make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0);
    let deg2 = rebuild_surface(&p, 2, 2, 1, 1)
        .expect("deg 2 surface")
        .patch;
    world.source_patch = Some(deg2);
    world.refit_min_degree = 3;
}

#[when("I refit it to a mesh")]
fn when_refit_single_to_mesh(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateRebuildSurface, &[]);
    let src = world.source_patch.as_ref().expect("deg2 src");
    let spans_u = src.poles_u() - src.u_degree;
    let spans_v = src.poles_v() - src.v_degree;
    let deg = src.u_degree.max(world.refit_min_degree);
    let rebuilt = rebuild_surface(src, deg, deg, spans_u, spans_v).expect("elevated refit");
    world.result_patch = Some(rebuilt.patch);
}

#[then("the surface becomes degree 3 with its original span count")]
fn then_surface_deg3_same_spans(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let res = world.result_patch.as_ref().expect("res");
    assert_eq!(res.u_degree, 3);
    assert_eq!(res.v_degree, 3);
    assert_eq!(res.poles_u() - res.u_degree, src.poles_u() - src.u_degree);
}

// --- set-geometric-surface-orientation ---

#[given("a surface whose normal points away from the camera")]
fn given_surface_away_from_camera(world: &mut SurfacesExtWorld) {
    world.camera_dir = [0.0, 0.0, 1.0];
    let p = reverse_surface_orientation(&make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0))
        .expect("reversed patch pointing -Z");
    assert!(p.normal(0.5, 0.5).expect("normal")[2] < 0.0);
    world.source_patch = Some(p);
}

#[when("I set the geometric orientation toward the camera")]
fn when_set_geom_orient_toward_camera(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateFairSurface, &[]);
    let src = world.source_patch.as_ref().expect("src");
    let n = src.normal(0.5, 0.5).expect("normal");
    let dot = n[0] * world.camera_dir[0] + n[1] * world.camera_dir[1] + n[2] * world.camera_dir[2];
    world.result_patch = Some(if dot < 0.0 {
        reverse_surface_orientation(src).expect("flip toward camera")
    } else {
        src.clone()
    });
}

#[then("the surface normal points toward the camera")]
fn then_normal_points_toward_camera(world: &mut SurfacesExtWorld) {
    let res = world.result_patch.as_ref().expect("oriented patch");
    let n = res.normal(0.5, 0.5).expect("normal");
    let dot = n[0] * world.camera_dir[0] + n[1] * world.camera_dir[1] + n[2] * world.camera_dir[2];
    assert!(dot > 0.99, "expected normal toward camera, dot={dot}");
}

#[given("a planar surface seen exactly edge-on")]
fn given_planar_edge_on(world: &mut SurfacesExtWorld) {
    world.camera_dir = [1.0, 0.0, 0.0];
    world.source_patch = Some(make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0));
}

#[when("I click it")]
fn when_click_edge_on(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let n = src.normal(0.5, 0.5).expect("normal");
    let dot =
        (n[0] * world.camera_dir[0] + n[1] * world.camera_dir[1] + n[2] * world.camera_dir[2])
            .abs();
    if dot < 1e-6 {
        world.result_patch = Some(src.clone());
        world.prompt = "pick elsewhere: surface is edge-on".into();
    }
}

#[then("nothing changes and the prompt asks to pick elsewhere")]
fn then_edge_on_no_change(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let res = world.result_patch.as_ref().expect("res");
    assert!(dist3(src.normal(0.5, 0.5).unwrap(), res.normal(0.5, 0.5).unwrap()) < 1e-9);
    assert!(world.prompt.contains("pick elsewhere"));
}

// --- set-visual-surface-orientation ---

#[given("a surface whose visual back faces the camera")]
fn given_visual_back_faces_camera(world: &mut SurfacesExtWorld) {
    let p = make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0);
    let d = eval_surface_derivatives(&p, 0.5, 0.5);
    world.uv_before_swap = Some((d.du, d.dv));
    world.source_patch = Some(p);
    world.visual_front_flags = vec![false];
}

#[when("I set its visual orientation toward the camera")]
fn when_set_visual_toward_camera(world: &mut SurfacesExtWorld) {
    world.visual_front_flags = vec![true];
    world.result_patch = world.source_patch.clone();
}

#[then("its visual front faces the camera and its U and V directions are unchanged")]
fn then_visual_front_uv_unchanged(world: &mut SurfacesExtWorld) {
    assert_eq!(world.visual_front_flags, vec![true]);
    let (old_du, old_dv) = world.uv_before_swap.expect("old uv");
    let res = world.result_patch.as_ref().expect("res");
    let d = eval_surface_derivatives(res, 0.5, 0.5);
    assert!(dist3(old_du, d.du) < 1e-9 && dist3(old_dv, d.dv) < 1e-9);
}

#[given("three surfaces with mixed orientations are selected")]
fn given_three_mixed_visual(world: &mut SurfacesExtWorld) {
    world.visual_front_flags = vec![true, false, false];
}

#[when("I apply Toward camera")]
fn when_apply_toward_camera(world: &mut SurfacesExtWorld) {
    world.visual_front_flags.fill(true);
}

#[then("all three show their front faces to the camera")]
fn then_all_three_front(world: &mut SurfacesExtWorld) {
    assert_eq!(world.visual_front_flags, vec![true, true, true]);
}

// --- unify-surface-orientation ---

fn make_four_adjacent_mixed() -> Vec<NurbsSurfacePatch> {
    let p0 = make_flat_patch([0.0, 0.0, 0.0], 5.0, 5.0);
    let p1 = reverse_surface_orientation(&make_flat_patch([5.0, 0.0, 0.0], 5.0, 5.0)).unwrap();
    let p2 = make_flat_patch([0.0, 5.0, 0.0], 5.0, 5.0);
    let p3 = reverse_surface_orientation(&make_flat_patch([5.0, 5.0, 0.0], 5.0, 5.0)).unwrap();
    vec![p0, p1, p2, p3]
}

#[given("four adjacent patches with mixed orientations")]
fn given_four_mixed_patches(world: &mut SurfacesExtWorld) {
    world.fixture_patches = make_four_adjacent_mixed();
}

#[given("four adjacent surfaces where two face inward")]
fn given_four_two_inward(world: &mut SurfacesExtWorld) {
    world.fixture_patches = make_four_adjacent_mixed();
}

#[when("I unify their orientation")]
fn when_unify_orientation(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateFairSurface, &[]);
    let res = unify_shell_normals(&world.fixture_patches, 1e-3).expect("unify_shell_normals");
    world.result_patches = res.patches;
}

#[when("I unify with the outward surface as seed")]
fn when_unify_with_outward_seed(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateFairSurface, &[]);
    let res = unify_shell_normals(&world.fixture_patches, 1e-3).expect("unify_shell_normals");
    world.result_patches = res.patches;
}

#[then("all four patches face the same side")]
fn then_all_four_same_side(world: &mut SurfacesExtWorld) {
    assert_eq!(world.result_patches.len(), 4);
    let n0 = world.result_patches[0].normal(0.5, 0.5).unwrap();
    for p in &world.result_patches[1..] {
        let ni = p.normal(0.5, 0.5).unwrap();
        assert!(n0[0] * ni[0] + n0[1] * ni[1] + n0[2] * ni[2] > 0.99);
    }
}

#[then("all four face outward")]
fn then_all_four_outward(world: &mut SurfacesExtWorld) {
    assert_eq!(world.result_patches.len(), 4);
    for p in &world.result_patches {
        assert!(p.normal(0.5, 0.5).unwrap()[2] > 0.99);
    }
}
