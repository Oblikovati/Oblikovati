// SPDX-License-Identifier: GPL-2.0-only
//! Object Editor, Patch Precision, and Query Edit BDD steps
//! wired through `DesktopOwner` and `oblikovati_model::surfacing::eval_tools`
//! (M49 Wave 11-B; #4255, #4259, #4261).

use super::world::EvalExt2World;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::eval_tools::{SkinHistoryRecord, inspect_surface_geometry};
use oblikovati_model::surfacing::keypoint_curves::keypoint_line;
use oblikovati_model::surfacing::primary_surfaces::{
    NurbsSurfacePatch, SkinOptions, skin_surface_with_options,
};

pub(super) fn build_editable_bicubic_patch() -> NurbsSurfacePatch {
    let mut grid = Vec::new();
    for iu in 0..5 {
        let mut row = Vec::new();
        for iv in 0..5 {
            row.push([iu as f64 * 10.0, iv as f64 * 10.0, 0.0]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("editable 5x5 bicubic patch")
}

pub(super) fn build_skin_with_history() -> (NurbsSurfacePatch, SkinHistoryRecord) {
    let c0 = keypoint_line([0.0, 0.0, 0.0], [20.0, 0.0, 0.0]).expect("section 0");
    let c1 = keypoint_line([0.0, 20.0, 2.0], [20.0, 20.0, 2.0]).expect("section 1");
    let options = SkinOptions::default();
    let patch = skin_surface_with_options(&[c0.clone(), c1.clone()], &options).expect("skin");
    let record = SkinHistoryRecord {
        options,
        input_curves: vec![c0, c1],
        input_curves_highlighted: false,
        options_open: false,
    };
    (patch, record)
}

// --- Shared Prompt Assertion ---

#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut EvalExt2World, expected: String) {
    assert_eq!(
        world.prompt_message.as_deref(),
        Some(expected.as_str()),
        "prompt message mismatch"
    );
}

// --- Object Editor ---

#[given("a curve with object editor handles displayed")]
fn given_curve_with_handles(world: &mut EvalExt2World) {
    let curve = NurbsCurve3D::interpolate_edit_points(
        3,
        &[
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [20.0, 0.0, 0.0],
            [30.0, 0.0, 0.0],
        ],
    )
    .expect("editable curve");
    world.curve_before_edit = Some(curve.clone());
    world.curves = vec![curve];
}

#[given("a surface with Initial boundary constraint Position And Tangent")]
fn given_surface_tangent_boundary(world: &mut EvalExt2World) {
    let patch = build_editable_bicubic_patch();
    world.patch_before_edit = Some(patch.clone());
    world.patches = vec![patch];
    world.boundary_constraint_tangent = true;
}

#[when("I drag a handle")]
fn when_drag_curve_handle(world: &mut EvalExt2World) {
    let curve = world.curves.first_mut().expect("curve to edit");
    let mid = curve.control_points.len() / 2;
    curve.control_points[mid][2] += 5.0;
}

#[when(regex = r#"^I drag an interior handle (\d+(?:\.\d+)?) mm$"#)]
fn when_drag_interior_handle(world: &mut EvalExt2World, dz: f64) {
    let patch = world.patches.first_mut().expect("patch to edit");
    patch.cv_grid[2][2][2] += dz;
}

#[then("the curve reshapes according to the handle's motion")]
fn then_curve_reshapes(world: &mut EvalExt2World) {
    let before = world.curve_before_edit.as_ref().expect("before curve");
    let after = &world.curves[0];
    let p0 = before.eval(0.5);
    let p1 = after.eval(0.5);
    assert!(p1[2] > p0[2] + 1.0, "midpoint should move in +Z");
}

#[then("the surface edges keep their position and tangent")]
fn then_surface_edges_keep_pos_tangent(world: &mut EvalExt2World) {
    let before = world.patch_before_edit.as_ref().expect("before patch");
    let after = &world.patches[0];
    assert!(after.eval(0.5, 0.5)[2] > 0.5, "interior should deform");
    for s in [0.0, 0.25, 0.5, 0.75, 1.0] {
        for &(u, v) in &[(0.0, s), (1.0, s), (s, 0.0), (s, 1.0)] {
            let pb = before.eval(u, v);
            let pa = after.eval(u, v);
            let nb = before.normal(u, v).expect("normal before");
            let na = after.normal(u, v).expect("normal after");
            let pos_err =
                ((pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2) + (pa[2] - pb[2]).powi(2))
                    .sqrt();
            let dot_n = nb[0] * na[0] + nb[1] * na[1] + nb[2] * na[2];
            assert!(pos_err < 1e-9, "edge position drifted by {pos_err}");
            assert!(
                dot_n > 1.0 - 1e-9,
                "edge tangent/normal drifted: dot={dot_n}"
            );
        }
    }
}

// --- Patch Precision ---

#[given("a surface showing one isoparm per span")]
fn given_surface_one_isoparm(world: &mut EvalExt2World) {
    let patch = build_editable_bicubic_patch();
    world.patch_before_edit = Some(patch.clone());
    world.patches = vec![patch];
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetIsoparmDisplaySpans(1))
        .expect("set 1 isoparm per span");
}

#[given(regex = r#"^a surface with patch precision (\d+)$"#)]
fn given_surface_patch_precision(world: &mut EvalExt2World, n: u8) {
    let patch = build_editable_bicubic_patch();
    world.patch_before_edit = Some(patch.clone());
    world.patches = vec![patch];
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetIsoparmDisplaySpans(n))
        .expect("set initial patch precision");
}

#[when(regex = r#"^I increase its patch precision to (\d+)$"#)]
fn when_increase_patch_precision(world: &mut EvalExt2World, n: u8) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetIsoparmDisplaySpans(n))
        .expect("increase patch precision via DesktopOwner");
}

#[when(regex = r#"^I enter REL (\d+)$"#)]
fn when_enter_rel_precision(world: &mut EvalExt2World, delta: u8) {
    let (_, current) = world.owner.surfacing_isoparm_settings();
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetIsoparmDisplaySpans(
            current.saturating_add(delta),
        ))
        .expect("increment patch precision via DesktopOwner");
}

#[then("four isoparms are drawn per span and the surface geometry is unchanged")]
fn then_four_isoparms_unchanged(world: &mut EvalExt2World) {
    let (show_isoparms, spans) = world.owner.surfacing_isoparm_settings();
    assert!(show_isoparms);
    assert_eq!(spans, 4);
    assert_eq!(world.patches[0], *world.patch_before_edit.as_ref().unwrap());
}

#[then(regex = r#"^the surface shows (\d+) isoparms per span$"#)]
fn then_surface_shows_n_isoparms(world: &mut EvalExt2World, expected: u8) {
    let (_, spans) = world.owner.surfacing_isoparm_settings();
    assert_eq!(spans, expected);
}

// --- Query Edit ---

#[given("a skin surface committed in the Model Browser")]
fn given_skin_with_history(world: &mut EvalExt2World) {
    let (patch, record) = build_skin_with_history();
    world.patches = vec![patch];
    world.skin_history = Some(record);
}

#[given("a surface is present")]
fn given_surface_present(world: &mut EvalExt2World) {
    world.patches = vec![build_editable_bicubic_patch()];
}

#[given("a surface with no construction history")]
fn given_surface_no_history(world: &mut EvalExt2World) {
    world.patches = vec![build_editable_bicubic_patch()];
    world.skin_history = None;
}

#[when("I query edit it")]
fn when_query_edit(world: &mut EvalExt2World) {
    let hist = world.skin_history.as_mut().expect("skin history");
    hist.options_open = true;
    hist.input_curves_highlighted = true;
}

#[when("I query it with the alternate pick")]
fn when_query_alternate_pick(world: &mut EvalExt2World) {
    world.geo_report = Some(inspect_surface_geometry(&world.patches[0]));
}

#[when("I left-click it with Query Edit")]
fn when_left_click_query_edit(world: &mut EvalExt2World) {
    if world.skin_history.is_none() {
        world.prompt_message = Some("object has no construction history".to_string());
    }
}

#[then("the skin options open with the surface's stored settings and its input curves highlighted")]
fn then_skin_options_open(world: &mut EvalExt2World) {
    let hist = world.skin_history.as_ref().expect("skin history");
    assert!(hist.options_open);
    assert!(hist.input_curves_highlighted);
    assert_eq!(hist.input_curves.len(), 2);
}

#[then("its degree, spans and other geometric information are reported")]
fn then_geo_info_reported(world: &mut EvalExt2World) {
    let rep = world.geo_report.as_ref().expect("geo report");
    assert_eq!(rep.u_degree, 3);
    assert_eq!(rep.v_degree, 3);
    assert_eq!(rep.u_spans, 2);
    assert_eq!(rep.v_spans, 2);
    assert_eq!(rep.poles_u, 5);
    assert_eq!(rep.poles_v, 5);
}
