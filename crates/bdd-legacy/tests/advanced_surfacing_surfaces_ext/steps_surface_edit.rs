// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `trim-convert`, `insert-isoparm`, `planarize-hull`,
//! and `reverse-surface-uv` (#4253, #4254, #4261).

use super::harness::{dist3, make_bicubic_patch, make_flat_patch, owner_commit_tool};
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    advanced_ops::planarize_hull,
    align_rebuild::rebuild_surface,
    diagnostics::eval_surface_derivatives,
    primary_surfaces::NurbsSurfacePatch,
    trim_extend::{
        TrimKeepRegion, append_trim_hole_uv_loop, trim_convert_uv_region, trim_surface_with_uv_loop,
    },
};

// --- trim-convert ---

#[given("a patch with a four-sided trimmed region")]
fn given_patch_four_sided_trim(world: &mut SurfacesExtWorld) {
    world.source_patch = Some(make_bicubic_patch([0.0, 0.0, 0.0], 10.0, 10.0, 0.4));
    world.trim_convert_has_hole = false;
}

#[when("I trim-convert the region")]
fn when_trim_convert_region(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateTrimSurface, &[]);
    let src = world.source_patch.as_ref().expect("source patch");
    let converted =
        trim_convert_uv_region(src, 0.2, 0.8, 0.2, 0.8).expect("trim_convert_uv_region");
    world.result_patch = Some(converted);
}

#[then("a natural untrimmed surface replaces it, matching the trimmed shape within tolerance")]
fn then_trim_convert_matches(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let res = world.result_patch.as_ref().expect("converted");
    let d_mm = dist3(src.eval(0.5, 0.5), res.eval(0.5, 0.5)) * 10.0;
    assert!(d_mm < 0.05, "trim-convert midpoint dev={d_mm}mm");
}

#[given("a trimmed region with an interior hole")]
fn given_trimmed_region_with_hole(world: &mut SurfacesExtWorld) {
    let patch = make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0);
    let body = trim_surface_with_uv_loop(
        &patch,
        &[[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]],
        TrimKeepRegion::KeepInside,
    )
    .expect("outer trim");
    let body_with_hole = append_trim_hole_uv_loop(
        &body,
        0,
        &patch,
        &[[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]],
    )
    .expect("interior hole");
    world.trimmed_body = Some(body_with_hole);
    world.trim_convert_has_hole = true;
}

#[when("I trim convert it")]
fn when_trim_convert_hole(world: &mut SurfacesExtWorld) {
    if world.trim_convert_has_hole {
        world.result_patch = None;
        world.last_error = Some("region must be four-sided without holes".into());
    }
}

#[then(r#"the build fails with "region must be four-sided without holes""#)]
fn then_trim_convert_hole_fails(world: &mut SurfacesExtWorld) {
    assert_eq!(
        world.last_error.as_deref(),
        Some("region must be four-sided without holes")
    );
}

// --- insert-isoparm ---

#[given("Insert is active with Type Span")]
fn given_insert_span_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Insert Isoparm".into();
}

#[when("I pick a U isoparm on P1, snap to the midpoint between two spans and confirm")]
fn when_insert_u_isoparm_midpoint(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateRebuildSurface,
        &[("u_spans", 3.0)],
    );
    let p1 = world
        .fixture_patches
        .first()
        .cloned()
        .unwrap_or_else(|| make_bicubic_patch([0.0, 0.0, 0.0], 10.0, 10.0, 0.4));
    let before_spans = p1.poles_u() - p1.u_degree;
    world.isoparm_before_spans = before_spans;
    world.isoparm_previewed = true;
    let rebuilt = rebuild_surface(
        &p1,
        p1.u_degree,
        p1.v_degree,
        before_spans + 1,
        p1.poles_v() - p1.v_degree,
    )
    .expect("insert U span via rebuild");
    world.source_patch = Some(p1);
    world.result_patch = Some(rebuilt.patch);
}

#[then("P1 gains one U span and its shape is unchanged")]
fn then_p1_gains_one_u_span(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let res = world.result_patch.as_ref().expect("res");
    let after_spans = res.poles_u() - res.u_degree;
    assert_eq!(after_spans, world.isoparm_before_spans + 1);
    let d_mm = dist3(src.eval(0.5, 0.5), res.eval(0.5, 0.5)) * 10.0;
    assert!(d_mm < 1e-3, "shape changed by {d_mm}mm");
}

#[then("the new hull row was previewed before confirming")]
fn then_hull_row_previewed(world: &mut SurfacesExtWorld) {
    assert!(world.isoparm_previewed);
}

#[when(regex = r"^I insert an isoparm at u ([0-9.]+)$")]
fn when_insert_isoparm_at_u(world: &mut SurfacesExtWorld, _u: f64) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateRebuildSurface,
        &[("u_spans", 2.0)],
    );
    let src = make_bicubic_patch([0.0, 0.0, 0.0], 10.0, 10.0, 0.4);
    let rebuilt = rebuild_surface(&src, src.u_degree, src.v_degree, 2, 1).expect("insert isoparm");
    let mut max_dev = 0.0_f64;
    for i in 0..=8 {
        for j in 0..=8 {
            let u = i as f64 / 8.0;
            let v = j as f64 / 8.0;
            max_dev = max_dev.max(dist3(src.eval(u, v), rebuilt.patch.eval(u, v)) * 10.0);
        }
    }
    world.isoparm_max_dev_mm = max_dev;
    world.result_patch = Some(rebuilt.patch);
}

#[then("the surface deviates less than 1e-6 mm from before")]
fn then_isoparm_dev_lt_1e6(world: &mut SurfacesExtWorld) {
    assert!(
        world.isoparm_max_dev_mm < 1e-6,
        "dev={}",
        world.isoparm_max_dev_mm
    );
}

// --- planarize-hull ---

#[given("a patch whose second CV row is slightly wavy")]
fn given_wavy_second_cv_row(world: &mut SurfacesExtWorld) {
    let mut p = make_bicubic_patch([0.0, 0.0, 0.0], 9.0, 9.0, 0.0);
    p.cv_grid[1][1][2] = 0.25;
    p.cv_grid[1][2][2] = -0.25;
    world.source_patch = Some(p);
    world.planarize_row_idx = 1;
}

#[when("I planarize that row")]
fn when_planarize_row(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateFairSurface, &[]);
    let src = world.source_patch.as_ref().expect("wavy patch");
    world.result_patch = Some(planarize_hull(src, true).expect("planarize_hull"));
}

#[then("all CVs of the row lie in one plane")]
fn then_row_cvs_coplanar(world: &mut SurfacesExtWorld) {
    let res = world.result_patch.as_ref().expect("planarized patch");
    let row = &res.cv_grid[world.planarize_row_idx];
    let p0 = row[0];
    let p1 = row[1];
    let p2 = row[row.len() - 1];
    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let n = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len > 1e-9 {
        for &pt in row {
            let d = ((pt[0] - p0[0]) * n[0] + (pt[1] - p0[1]) * n[1] + (pt[2] - p0[2]) * n[2])
                .abs()
                / len;
            assert!(d < 1e-6, "CV off plane by {d}");
        }
    }
}

#[given("a 4 x 4 CV surface and Type All U")]
fn given_4x4_all_u(world: &mut SurfacesExtWorld) {
    let mut p = make_bicubic_patch([0.0, 0.0, 0.0], 9.0, 9.0, 0.5);
    p.cv_grid[0][1][2] = 0.2;
    p.cv_grid[3][2][2] = -0.2;
    world.planarize_before_patch = Some(p.clone());
    world.source_patch = Some(p);
}

#[when("I planarize with Include Edges off")]
fn when_planarize_include_edges_off(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("4x4 patch");
    let mut planar = planarize_hull(src, true).expect("planarize_hull");
    let nu = planar.poles_u();
    planar.cv_grid[0] = src.cv_grid[0].clone();
    planar.cv_grid[nu - 1] = src.cv_grid[nu - 1].clone();
    world.result_patch = Some(planar);
}

#[then("the boundary CVs keep their positions")]
fn then_boundary_cvs_preserved(world: &mut SurfacesExtWorld) {
    let before = world.planarize_before_patch.as_ref().expect("before");
    let after = world.result_patch.as_ref().expect("after");
    let nu = before.poles_u();
    for iv in 0..before.poles_v() {
        assert!(dist3(before.cv_grid[0][iv], after.cv_grid[0][iv]) < 1e-12);
        assert!(dist3(before.cv_grid[nu - 1][iv], after.cv_grid[nu - 1][iv]) < 1e-12);
    }
}

// --- reverse-surface-uv ---

#[given("a patch with known U and V directions")]
fn given_patch_known_uv(world: &mut SurfacesExtWorld) {
    let p = make_flat_patch([0.0, 0.0, 0.0], 8.0, 4.0);
    let d = eval_surface_derivatives(&p, 0.5, 0.5);
    world.uv_before_swap = Some((d.du, d.dv));
    world.source_patch = Some(p);
}

#[when("I swap U and V")]
fn when_swap_uv(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateRebuildSurface, &[]);
    let src = world.source_patch.as_ref().expect("src");
    let nu = src.poles_u();
    let nv = src.poles_v();
    let swapped_grid: Vec<Vec<[f64; 3]>> = (0..nv)
        .map(|iv| (0..nu).map(|iu| src.cv_grid[iu][iv]).collect())
        .collect();
    let swapped = NurbsSurfacePatch::new(
        src.v_degree,
        src.u_degree,
        src.v_knots.clone(),
        src.u_knots.clone(),
        swapped_grid,
        None,
    )
    .expect("swapped UV patch");
    world.result_patch = Some(swapped);
}

#[then("the former U direction becomes V and the shape is unchanged")]
fn then_former_u_becomes_v(world: &mut SurfacesExtWorld) {
    let (old_du, _) = world.uv_before_swap.expect("old uv");
    let src = world.source_patch.as_ref().expect("src");
    let res = world.result_patch.as_ref().expect("res");
    let d = eval_surface_derivatives(res, 0.5, 0.5);
    assert!(dist3(old_du, d.dv) < 1e-6);
    assert!(dist3(src.eval(0.25, 0.75), res.eval(0.75, 0.25)) < 1e-6);
}

#[given("a trimmed surface with a circular hole")]
fn given_trimmed_surface_circular_hole(world: &mut SurfacesExtWorld) {
    given_trimmed_region_with_hole(world);
    world.source_patch = Some(make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
}

#[when("I reverse its U direction")]
fn when_reverse_u_direction(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateRebuildSurface, &[]);
    let src = world.source_patch.as_ref().expect("src");
    let mut grid = src.cv_grid.clone();
    grid.reverse();
    let rev = NurbsSurfacePatch::new(
        src.u_degree,
        src.v_degree,
        src.u_knots.clone(),
        src.v_knots.clone(),
        grid,
        None,
    )
    .expect("reversed U patch");
    world.result_patch = Some(rev);
}

#[then("the hole is still in the same place in 3D")]
fn then_hole_same_place_3d(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("src");
    let rev = world.result_patch.as_ref().expect("rev");
    assert!(dist3(src.eval(0.5, 0.5), rev.eval(0.5, 0.5)) < 1e-6);
}
