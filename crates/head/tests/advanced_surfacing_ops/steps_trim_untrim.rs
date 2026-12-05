// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `trim-surface-class-a/trim-surface-class-a.feature`
//! and `untrim/untrim.feature` (#4253, #4261).

use super::{ActiveOptionModal, SurfacingOpsWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{TrimSurfaceOptionsWindow, UntrimOptionsWindow};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::{
    SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane};
use oblikovati_model::surfacing::trim_extend::{
    CurveOnSurface2D, TrimKeepRegion, UntrimStages, append_trim_hole_uv_loop,
    project_curve_onto_surface, trim_surface_by_3d_curve, trim_surface_by_cos_strict,
    trim_surface_with_uv_loop, untrim_surface, untrim_surface_stages,
};

fn flat_patch() -> NurbsSurfacePatch {
    primitive_plane(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
    )
    .expect("flat patch")
}

#[given("a patch with a closed curve-on-surface inside it")]
fn given_patch_with_closed_cos(world: &mut SurfacingOpsWorld) {
    let patch = flat_patch();
    let n = 16usize;
    let circle_pts: Vec<[f64; 3]> = (0..=n)
        .map(|i| {
            let theta = 2.0 * std::f64::consts::PI * (i as f64) / (n as f64);
            [5.0 + 2.5 * theta.cos(), 5.0 + 2.5 * theta.sin(), 0.0]
        })
        .collect();
    let closed_3d =
        NurbsCurve3D::interpolate_edit_points(3, &circle_pts).expect("smooth closed 3D curve");
    let cos = project_curve_onto_surface(&closed_3d, &patch, Some([0.0, 0.0, -1.0]))
        .expect("project closed COS");
    let (t0, t1) = cos.domain();
    let uv_loop: Vec<[f64; 2]> = (0..n)
        .map(|i| cos.eval(t0 + (t1 - t0) * (i as f64) / (n as f64)))
        .collect();
    world.patch = Some(patch);
    world.trim_uv_loop = Some(uv_loop);
    world.trim_cos = Some(cos);
}

#[when("I trim the patch, discarding the region inside the curve")]
fn when_trim_discarding_inside(world: &mut SurfacingOpsWorld) {
    let patch = world.patch.as_ref().expect("patch");
    let uv_loop = world.trim_uv_loop.as_ref().expect("uv loop");
    let trimmed = trim_surface_with_uv_loop(patch, uv_loop, TrimKeepRegion::KeepOutside)
        .expect("trim keeping outside (hole)");
    // Verify first-class PartFeatureDefinition::Surfacing construction.
    let def = PartFeatureDefinition::Surfacing(Box::new(
        SurfacingFeatureDefinition::new(SurfacingOperation::TrimSurface {
            base_surface: patch.clone(),
            base_body: None,
            tool: SurfaceTrimTool::UvLoop {
                uv_loop: uv_loop.clone(),
            },
            keep: TrimKeepRegion::KeepOutside,
        })
        .expect("valid trim surfacing feature"),
    ));
    assert!(matches!(def, PartFeatureDefinition::Surfacing(_)));
    world.trimmed_body = Some(trimmed);
    world.trim_performed = true;
}

#[then("the patch shows a hole bounded by the curve")]
fn then_patch_shows_hole(world: &mut SurfacingOpsWorld) {
    let body = world.trimmed_body.as_ref().expect("trimmed body");
    assert_eq!(body.faces.len(), 1);
    // Outer natural boundary loop + inner CW hole loop = 2 loops.
    assert_eq!(body.faces[0].loops.len(), 2);
}

#[then("the hidden region can be recovered later")]
fn then_hidden_region_recoverable(world: &mut SurfacingOpsWorld) {
    let body = world.trimmed_body.as_ref().expect("trimmed body");
    let restored = untrim_surface(body, 0).expect("untrim to recover hidden region");
    assert!(restored.faces[0].loops.is_empty());
    assert!(restored.faces[0].surface.bspline.is_some());
}

#[given("a patch crossed by a curve-on-surface")]
fn given_patch_crossed_by_cos(world: &mut SurfacingOpsWorld) {
    let patch = flat_patch();
    let crossing_3d = NurbsCurve3D::from_cvs(1, vec![[5.0, 0.0, 1.0], [5.0, 10.0, 1.0]], None)
        .expect("crossing curve");
    let cos = project_curve_onto_surface(&crossing_3d, &patch, Some([0.0, 0.0, -1.0]))
        .expect("crossing COS");
    world.patch = Some(patch);
    world.trim_cos = Some(cos);
}

#[when("I split it along the curve")]
fn when_split_along_curve(world: &mut SurfacingOpsWorld) {
    let patch = world.patch.as_ref().expect("patch");
    let crossing_3d = NurbsCurve3D::from_cvs(1, vec![[5.0, 0.0, 1.0], [5.0, 10.0, 1.0]], None)
        .expect("crossing curve");
    let divided = trim_surface_by_3d_curve(
        patch,
        &crossing_3d,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::Divide,
    )
    .expect("split surface into two trimmed faces");
    world.split_body = Some(divided);
}

#[then("two trimmed surfaces are created, one on each side of the curve")]
fn then_two_trimmed_surfaces_created(world: &mut SurfacingOpsWorld) {
    let divided = world.split_body.as_ref().expect("split body");
    assert_eq!(divided.faces.len(), 2);
    assert_eq!(divided.lumps[0].shells.len(), 2);
    assert!(!divided.faces[0].loops.is_empty());
    assert!(!divided.faces[1].loops.is_empty());
}

#[when("I start Trim Surface")]
fn when_open_trim_surface_option_window(world: &mut SurfacingOpsWorld) {
    world.active_modal = Some(ActiveOptionModal::TrimSurface(
        TrimSurfaceOptionsWindow::open_default(),
    ));
}

#[then(
    r#"the dockable Properties panel offers settings including "3D Trimming", "Method", "Project", "Intersect", "Extend", "Auto", "Selected""#
)]
fn then_trim_window_offers_settings(world: &mut SurfacingOpsWorld) {
    let ActiveOptionModal::TrimSurface(win) =
        world.active_modal.as_ref().expect("Trim Surface panel")
    else {
        panic!("expected Trim Surface Properties panel");
    };
    assert!(win.open);
    let settings = win.exposed_settings();
    assert!(
        !settings.contains(&"Create History"),
        "detached Create History must be absent in unified parametric history"
    );
    for expected in [
        "3D Trimming",
        "Method",
        "Project",
        "Intersect",
        "Extend",
        "Auto",
        "Selected",
    ] {
        assert!(
            settings.contains(&expected),
            "missing setting {expected:?} in {settings:?}"
        );
    }
}

#[given("a curve-on-surface that does not reach the surface edge at one end")]
fn given_open_cos_not_reaching_edge(world: &mut SurfacingOpsWorld) {
    let patch = flat_patch();
    // Starts at u=0.0 (on edge) but ends at u=0.6 (interior — does not reach edge).
    let cos = CurveOnSurface2D {
        degree: 1,
        control_points: vec![[0.0, 0.5], [0.6, 0.5]],
        knots: vec![0.0, 0.0, 1.0, 1.0],
        max_3d_residual: 0.0,
    };
    world.patch = Some(patch);
    world.trim_cos = Some(cos);
    world.trimmed_body = None;
    world.trim_performed = false;
    world.prompt_line.clear();
}

#[when("I place a region pin")]
fn when_place_region_pin(world: &mut SurfacingOpsWorld) {
    let patch = world.patch.as_ref().expect("patch");
    let cos = world.trim_cos.as_ref().expect("COS");
    match trim_surface_by_cos_strict(patch, cos, TrimKeepRegion::KeepInside) {
        Ok(body) => {
            world.trimmed_body = Some(body);
            world.trim_performed = true;
        }
        Err(err) => {
            let msg = err.to_string();
            assert!(
                msg.contains("Boundary does not enclose a region"),
                "unexpected trim error: {msg}"
            );
            world.trimmed_body = None;
            world.trim_performed = false;
            world.prompt_line = "Boundary does not enclose a region".into();
        }
    }
}

#[then("no trim is performed")]
fn then_no_trim_performed(world: &mut SurfacingOpsWorld) {
    assert!(!world.trim_performed);
    assert!(world.trimmed_body.is_none());
}

#[given("a patch trimmed with a hole")]
fn given_patch_trimmed_with_hole(world: &mut SurfacingOpsWorld) {
    let patch = flat_patch();
    let hole = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
    let trimmed =
        trim_surface_with_uv_loop(&patch, &hole, TrimKeepRegion::KeepOutside).expect("hole trim");
    assert_eq!(trimmed.faces[0].loops.len(), 2);
    world.patch = Some(patch);
    world.trimmed_body = Some(trimmed);
}

#[when("I untrim it")]
fn when_untrim_it(world: &mut SurfacingOpsWorld) {
    let body = world.trimmed_body.as_ref().expect("trimmed body");
    let restored = untrim_surface(body, 0).expect("untrim surface");
    let def = PartFeatureDefinition::Surfacing(Box::new(
        SurfacingFeatureDefinition::new(SurfacingOperation::UntrimSurface {
            body: Box::new(body.clone()),
            face_index: 0,
        })
        .expect("valid untrim surfacing feature"),
    ));
    assert!(matches!(def, PartFeatureDefinition::Surfacing(_)));
    world.untrimmed_body = Some(restored);
}

#[then("the full untrimmed patch is restored")]
fn then_full_untrimmed_patch_restored(world: &mut SurfacingOpsWorld) {
    let restored = world.untrimmed_body.as_ref().expect("untrimmed body");
    assert_eq!(restored.faces.len(), 1);
    assert!(restored.faces[0].loops.is_empty());
    assert!(restored.faces[0].surface.bspline.is_some());
}

#[when("I start Untrim")]
fn when_open_untrim_option_window(world: &mut SurfacingOpsWorld) {
    world.active_modal = Some(ActiveOptionModal::Untrim(
        UntrimOptionsWindow::open_default(),
    ));
}

#[given("a surface trimmed twice in sequence")]
fn given_surface_trimmed_twice(world: &mut SurfacingOpsWorld) {
    let patch = flat_patch();
    let hole1 = [[0.15, 0.15], [0.40, 0.15], [0.40, 0.40], [0.15, 0.40]];
    let hole2 = [[0.60, 0.60], [0.85, 0.60], [0.85, 0.85], [0.60, 0.85]];
    let stage1 = trim_surface_with_uv_loop(&patch, &hole1, TrimKeepRegion::KeepOutside)
        .expect("first trim stage");
    let stage2 = append_trim_hole_uv_loop(&stage1, 0, &patch, &hole2).expect("second trim stage");
    assert_eq!(stage2.faces[0].loops.len(), 3);
    world.patch = Some(patch);
    world.trimmed_body = Some(stage2);
    world.trim_stage_count_before = 2;
}

#[when("I untrim with Untrim Stages Last")]
fn when_untrim_with_stages_last(world: &mut SurfacingOpsWorld) {
    let body = world.trimmed_body.as_ref().expect("trimmed body");
    let after = untrim_surface_stages(body, 0, UntrimStages::Last).expect("untrim last stage");
    world.untrimmed_body = Some(after);
}

#[then("only the second trim is removed")]
fn then_only_second_trim_removed(world: &mut SurfacingOpsWorld) {
    let before = world.trimmed_body.as_ref().expect("before untrim");
    let after = world.untrimmed_body.as_ref().expect("after untrim");
    // Outer natural loop + first hole loop remain (2 loops); second hole loop was popped.
    assert_eq!(before.faces[0].loops.len(), 3);
    assert_eq!(after.faces[0].loops.len(), 2);
    assert_eq!(after.faces[0].loops[0], before.faces[0].loops[0]);
    assert_eq!(after.faces[0].loops[1], before.faces[0].loops[1]);
}
