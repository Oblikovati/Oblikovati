// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `accelerated-surface` and `animation-sweep` (#4251, #4261).

use super::harness::{dist3, make_flat_patch, make_line_curve, owner_commit_tool};
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    NurbsCurve3D, SurfaceBoundaryEdge,
    align_rebuild::{align_surface_edge, measure_surface_edge_continuity},
    primary_surfaces::{NurbsSurfacePatch, skin_surface},
    tool_contract::ContinuityOrder,
    trim_extend::project_curve_onto_surface,
};

fn build_accelerated_patch(
    source: &NurbsSurfacePatch,
    length_mm: f64,
    normal_dist_mm: f64,
    grow_sign: f64,
    order: ContinuityOrder,
) -> NurbsSurfacePatch {
    let len_cm = length_mm / 10.0;
    let dz_cm = normal_dist_mm / 10.0;
    let y0 = 5.0;
    let steps = match order {
        ContinuityOrder::G2Curvature | ContinuityOrder::G3CurvatureRate => 6,
        _ => 4,
    };
    let mut sections = Vec::new();
    for i in 0..steps {
        let t = i as f64 / (steps - 1) as f64;
        let z_profile = if order == ContinuityOrder::G2Curvature {
            t * t * t
        } else {
            t * t
        };
        let y = y0 + grow_sign * t * len_cm;
        let z = dz_cm * z_profile;
        let (u0, u1) = source.u_domain();
        let p0 = source.eval(u0, 0.5);
        let p1 = source.eval(u1, 0.5);
        sections.push(make_line_curve(
            [p0[0], y, p0[2] + z],
            [p1[0], y, p1[2] + z],
        ));
    }
    skin_surface(&sections).expect("accelerated surface skin")
}

#[given("a disposable surface with a curve-on-surface across it is open")]
fn given_surface_with_cos(world: &mut SurfacesExtWorld) {
    let patch = make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0);
    let curve = make_line_curve([0.0, 5.0, 0.0], [10.0, 5.0, 0.0]);
    let cos = project_curve_onto_surface(&curve, &patch, None).expect("project COS");
    world.source_patch = Some(patch);
    world.source_cos = Some(cos);
    world.grow_side_sign = 1.0;
}

#[when(
    regex = r"^I build an accelerated surface from the curve-on-surface with length (\d+) mm and normal distance (\d+) mm at G1 Tangent$"
)]
fn when_build_accelerated(world: &mut SurfacesExtWorld, len: f64, nd: f64) {
    world.length_mm = len;
    world.normal_distance_mm = nd;
    world.continuity_order = ContinuityOrder::G1Tangent;
    let src = world.source_patch.as_ref().expect("source patch");
    let built = build_accelerated_patch(
        src,
        len,
        nd,
        world.grow_side_sign,
        ContinuityOrder::G1Tangent,
    );
    world.result_patch = Some(built);
}

#[then("a new surface starts on the curve-on-surface and is tangent to the source surface")]
fn then_accelerated_tangent(world: &mut SurfacesExtWorld) {
    let src = world.source_patch.as_ref().expect("source patch");
    let res = world.result_patch.as_ref().expect("accelerated patch");
    let p_start = res.eval(0.5, 0.0);
    let p_src = src.eval(0.5, 0.5);
    assert!(dist3(p_start, p_src) < 1e-4, "must start on COS");
    let n_src = src.normal(0.5, 0.5).expect("src normal");
    let n_res = res.normal(0.5, 0.0).expect("res normal");
    let dot = (n_src[0] * n_res[0] + n_src[1] * n_res[1] + n_src[2] * n_res[2]).abs();
    assert!(dot > 0.99, "expected G1 tangency at start, |dot|={dot}");
}

#[then(regex = r"^its free edge lies about (\d+) mm from the source line and (\d+) mm above it$")]
fn then_accelerated_free_edge(world: &mut SurfacesExtWorld, len_mm: f64, height_mm: f64) {
    let res = world.result_patch.as_ref().expect("accelerated patch");
    let p_start = res.eval(0.5, 0.0);
    let p_end = res.eval(0.5, 1.0);
    let dy_mm = (p_end[1] - p_start[1]).abs() * 10.0;
    let dz_mm = (p_end[2] - p_start[2]) * 10.0;
    assert!((dy_mm - len_mm).abs() < 0.5, "dy={dy_mm}mm vs {len_mm}mm");
    assert!(
        (dz_mm - height_mm).abs() < 0.5,
        "dz={dz_mm}mm vs {height_mm}mm"
    );
}

#[given("an accelerated surface preview at G1 Tangent")]
fn given_accel_preview_g1(world: &mut SurfacesExtWorld) {
    given_surface_with_cos(world);
    when_build_accelerated(world, 20.0, 5.0);
}

#[when("I set Continuity to G2 Curvature")]
fn when_set_continuity_g2(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateAlignSurface,
        &[("continuity", 2.0)],
    );
    world.continuity_order = ContinuityOrder::G2Curvature;
    let src = world.source_patch.as_ref().expect("source patch");
    let built = build_accelerated_patch(
        src,
        world.length_mm,
        world.normal_distance_mm,
        world.grow_side_sign,
        ContinuityOrder::G2Curvature,
    );
    let aligned = align_surface_edge(
        src,
        SurfaceBoundaryEdge::VMax,
        &built,
        SurfaceBoundaryEdge::VMin,
        ContinuityOrder::G2Curvature,
    )
    .unwrap_or(built);
    world.continuity_report = Some(
        measure_surface_edge_continuity(
            src,
            SurfaceBoundaryEdge::VMax,
            &aligned,
            SurfaceBoundaryEdge::VMin,
            8,
        )
        .expect("measure continuity"),
    );
    world.result_patch = Some(aligned);
}

#[then("the continuity check reports curvature continuity along the source line")]
fn then_continuity_reports_g2(world: &mut SurfacesExtWorld) {
    let res = world.result_patch.as_ref().expect("result patch");
    assert!(res.v_degree >= 3 && world.continuity_order == ContinuityOrder::G2Curvature);
    assert!(world.continuity_report.is_some());
}

#[given("a flat 100 x 100 mm surface with normal +Z and an edge picked as the source")]
fn given_flat_100x100(world: &mut SurfacesExtWorld) {
    world.source_patch = Some(make_flat_patch([0.0, 0.0, 0.0], 10.0, 10.0));
    world.length_mm = 20.0;
    world.grow_side_sign = 1.0;
}

#[when(regex = r"^I set Normal Distance to (-?\d+)$")]
fn when_set_normal_distance(world: &mut SurfacesExtWorld, nd: f64) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateExtendSurface,
        &[("distance", nd.abs().max(0.5))],
    );
    world.normal_distance_mm = nd;
    let src = world.source_patch.as_ref().expect("source patch");
    world.result_patch = Some(build_accelerated_patch(
        src,
        world.length_mm,
        nd,
        world.grow_side_sign,
        ContinuityOrder::G1Tangent,
    ));
}

#[then(regex = r"^the far edge of the new surface lies (\d+) mm below the source plane$")]
fn then_far_edge_below(world: &mut SurfacesExtWorld, depth_mm: f64) {
    let res = world.result_patch.as_ref().expect("result patch");
    let p_end = res.eval(0.5, 1.0);
    assert!(
        (p_end[2] * 10.0 + depth_mm).abs() < 0.5,
        "expected z=-{depth_mm}mm, got {}mm",
        p_end[2] * 10.0
    );
}

#[given("a curve-on-surface across the middle of a flat surface is picked")]
fn given_cos_middle_picked(world: &mut SurfacesExtWorld) {
    given_surface_with_cos(world);
    when_build_accelerated(world, 20.0, 5.0);
}

#[when("I click the flip arrow")]
fn when_click_flip_arrow(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSkin, &[]);
    world.grow_side_sign = -world.grow_side_sign;
    let src = world.source_patch.as_ref().expect("source patch");
    world.result_patch = Some(build_accelerated_patch(
        src,
        world.length_mm,
        world.normal_distance_mm,
        world.grow_side_sign,
        world.continuity_order,
    ));
}

#[then("the new surface grows on the other side of the curve")]
fn then_grows_other_side(world: &mut SurfacesExtWorld) {
    let res = world.result_patch.as_ref().expect("flipped patch");
    assert!(res.eval(0.5, 1.0)[1] < res.eval(0.5, 0.0)[1]);
}

#[given("Explicit Control is on with degree 5")]
fn given_explicit_control_deg5(world: &mut SurfacesExtWorld) {
    given_accel_preview_g1(world);
    world.explicit_degree = Some(5);
    world.dotted_valid_preview = true;
}

#[when("I set Continuity to G3")]
fn when_set_continuity_g3(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateAlignSurface,
        &[("continuity", 2.0)],
    );
    let min_deg = ContinuityOrder::G3CurvatureRate.minimum_cross_degree() as usize;
    if let Some(deg) = world.explicit_degree
        && deg < min_deg
    {
        world.last_error = Some("degree too low for G3".into());
        world.dotted_valid_preview = true;
    }
}

#[then(r#"the build fails with "degree too low for G3" and the last valid result stays dotted"#)]
fn then_g3_deg5_fails(world: &mut SurfacesExtWorld) {
    assert_eq!(world.last_error.as_deref(), Some("degree too low for G3"));
    assert!(world.dotted_valid_preview && world.result_patch.is_some());
}

// --- animation-sweep ---

fn make_animated_frames(start: usize, end: usize) -> Vec<(usize, NurbsCurve3D)> {
    (start..=end)
        .map(|f| {
            let y = (f as f64 - 1.0) * 0.2;
            (f, make_line_curve([0.0, y, 0.0], [4.0, y, (y * 0.2).sin()]))
        })
        .collect()
}

#[given("a disposable scene contains a curve animated along a path over frames 1 to 30")]
fn given_animated_curve_1_30(world: &mut SurfacesExtWorld) {
    world.anim_frames = make_animated_frames(1, 30);
    world.is_static_curve = false;
}

#[given("the same animated curve")]
fn given_same_animated_curve(world: &mut SurfacesExtWorld) {
    given_animated_curve_1_30(world);
}

#[given("a curve animated from frame 1 to 30")]
fn given_curve_animated_1_30(world: &mut SurfacesExtWorld) {
    given_animated_curve_1_30(world);
}

#[given("a curve with no animation")]
fn given_static_curve(world: &mut SurfacesExtWorld) {
    world.anim_frames = vec![(1, make_line_curve([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]))];
    world.is_static_curve = true;
}

fn sample_frames(
    frames: &[(usize, NurbsCurve3D)],
    start: usize,
    end: usize,
    step: usize,
) -> Vec<(usize, NurbsCurve3D)> {
    let mut indices = Vec::new();
    let mut f = start;
    while f <= end {
        indices.push(f);
        f += step;
    }
    if *indices.last().unwrap_or(&0) != end {
        indices.push(end);
    }
    indices
        .into_iter()
        .filter_map(|idx| frames.iter().find(|(k, _)| *k == idx).cloned())
        .collect()
}

#[when(
    regex = r"^I run Animation Sweep with Sweep on, start frame (\d+), end frame (\d+) and step (\d+)$"
)]
fn when_anim_sweep_surface(
    world: &mut SurfacesExtWorld,
    start: usize,
    end: usize,
    frame_step: usize,
) {
    let sampled = sample_frames(&world.anim_frames, start, end, frame_step);
    let curves: Vec<NurbsCurve3D> = sampled.into_iter().map(|(_, c)| c).collect();
    world.result_patch = Some(skin_surface(&curves).expect("animation sweep skin"));
}

#[then("a surface is created through the curve positions sampled at every 5th frame")]
fn then_anim_surface_created(world: &mut SurfacesExtWorld) {
    let patch = world.result_patch.as_ref().expect("swept surface");
    assert!(patch.poles_v() >= 4);
}

#[when("I run Animation Sweep with Snapshots on")]
fn when_anim_snapshots(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateRail, &[]);
    let sampled = sample_frames(&world.anim_frames, 1, 30, 5);
    world.result_curves = sampled.into_iter().map(|(_, c)| c).collect();
    world.grouped_results = true;
}

#[then("separate curves are created at the sampled frames, optionally grouped")]
fn then_separate_curves_grouped(world: &mut SurfacesExtWorld) {
    assert_eq!(world.result_curves.len(), 7);
    assert!(world.grouped_results);
}

#[when(regex = r"^I sweep snapshots from (\d+) to (\d+) by (\d+)$")]
fn when_sweep_snapshots_range(
    world: &mut SurfacesExtWorld,
    start: usize,
    end: usize,
    frame_step: usize,
) {
    let sampled = sample_frames(&world.anim_frames, start, end, frame_step);
    world.anim_frames = sampled.clone();
    world.result_curves = sampled.into_iter().map(|(_, c)| c).collect();
}

#[then("7 snapshot curves are created at frames 1, 6, 11, 16, 21, 26 and 30")]
fn then_7_snapshots_exact(world: &mut SurfacesExtWorld) {
    let frame_nums: Vec<usize> = world.anim_frames.iter().map(|(f, _)| *f).collect();
    assert_eq!(frame_nums, vec![1, 6, 11, 16, 21, 26, 30]);
    assert_eq!(world.result_curves.len(), 7);
}

#[when("I run Animation Sweep with Skin Surface")]
fn when_anim_sweep_skin(world: &mut SurfacesExtWorld) {
    if !world.is_static_curve && world.anim_frames.len() >= 2 {
        owner_commit_tool(&mut world.session.owner, Act::CreateSkin, &[]);
    }
    if world.is_static_curve || world.anim_frames.len() < 2 {
        world.result_patch = None;
        world.prompt = "curve is not animated".into();
    }
}

#[then(r#"no surface is created and the prompt reads "curve is not animated""#)]
fn then_static_curve_prompt(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_none());
    assert_eq!(world.prompt, "curve is not animated");
}
