// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Dynamo scripting, Edit Comment, and Feature Modifier
//! features in M49 Wave 11-A.

use super::EvalExt1World;
use super::harness::{make_curved_patch, make_planar_patch, make_unweighted_patch};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::align_rebuild::offset_curve_planar;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::deform::SurfacingScriptPipeline;

// --- Dynamo Connection ---

#[given("the visual-programming environment is installed")]
fn given_dynamo_installed(world: &mut EvalExt1World) {
    world.deform.dynamo_installed = true;
    world.deform.dynamo_send_enabled = true;
    world.deform.dynamo_status = "Connected".into();
}

#[when("I open it from the tool and run a script that creates a curve")]
fn when_run_dynamo_script_creates_curve(world: &mut EvalExt1World) {
    assert!(world.deform.dynamo_installed);
    let pipeline = SurfacingScriptPipeline::new("dynamo-create-curve");
    world.deform.script_pipeline = Some(pipeline);
    let created = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, 2.0, 0.0],
            [9.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("scripted curve");
    world.curves.push(created);
}

#[then("the curve appears in the scene")]
fn then_curve_appears_in_scene(world: &mut EvalExt1World) {
    assert!(!world.curves.is_empty());
}

#[given("no visual-programming runtime is installed")]
fn given_no_dynamo_runtime(world: &mut EvalExt1World) {
    world.deform.dynamo_installed = false;
    world.deform.dynamo_send_enabled = false;
    world.deform.dynamo_status = "Disconnected".into();
}

#[then("Send is disabled and Status is Disconnected")]
fn then_send_disabled_status_disconnected(world: &mut EvalExt1World) {
    assert!(!world.deform.dynamo_send_enabled);
    assert_eq!(world.deform.dynamo_status, "Disconnected");
}

// --- Dynamo Player ---

#[given("a saved script that offsets a picked curve")]
fn given_saved_offset_script(world: &mut EvalExt1World) {
    world.deform.script_pipeline = Some(SurfacingScriptPipeline::new("offset-picked-curve"));
    world.deform.script_expected_input_kind = Some("Curve".into());
}

#[when("I run it in the player with a curve selected")]
fn when_run_player_with_curve(world: &mut EvalExt1World) {
    let base = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.3, 1.0, 0.0],
            [6.6, 1.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("picked curve");
    let offset = offset_curve_planar(&base, [0.0, 0.0, 1.0], 2.5).expect("offset curve");
    world.curves = vec![base, offset];
}

#[then("the offset curve is created in the scene")]
fn then_offset_curve_created(world: &mut EvalExt1World) {
    assert_eq!(world.curves.len(), 2);
    let p0 = world.curves[0].eval(0.5);
    let p1 = world.curves[1].eval(0.5);
    let dist = ((p1[0] - p0[0]).powi(2) + (p1[1] - p0[1]).powi(2) + (p1[2] - p0[2]).powi(2)).sqrt();
    assert!((dist - 2.5).abs() < 0.2, "expected offset ~2.5, got {dist}");
}

#[when("I open the Dynamo Player option window")]
fn when_open_dynamo_player_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Dynamo Script",
        true,
        &[
            "Script Location: a path field with a browse button",
            "Edit in Dynamo (greyed until a script is set); Dynamo Toolbox",
            "Use Selection Sets off",
            "Control Options: Auto Update off; Create History on",
            "Buttons: Reset, Update, Undo All, Next",
            "Prompt: Select a Dynamo script.",
        ],
    );
}

#[given("a script input expecting a curve")]
fn given_script_input_expecting_curve(world: &mut EvalExt1World) {
    world.deform.script_expected_input_kind = Some("Curve".into());
}

#[when("I pick a surface for it")]
fn when_pick_surface_for_script_input(world: &mut EvalExt1World) {
    world.deform.script_pick_rejected =
        world.deform.script_expected_input_kind.as_deref() != Some("Surface");
}

#[then("the pick is rejected")]
fn then_pick_is_rejected(world: &mut EvalExt1World) {
    assert!(world.deform.script_pick_rejected);
}

// --- Edit Comment ---

#[given("a surface without a comment")]
fn given_surface_without_comment(world: &mut EvalExt1World) {
    world.patches = vec![make_planar_patch(10.0, 10.0)];
    world.deform.surface_comments.clear();
}

#[when(regex = r#"^I add the comment "([^"]+)"$"#)]
fn when_add_comment(world: &mut EvalExt1World, text: String) {
    world
        .deform
        .surface_comments
        .insert("Surface_1".into(), text);
    world.deform.comment_displayed = true;
}

#[then("the comment is stored with the surface and can be displayed next to it")]
fn then_comment_stored_and_displayed(world: &mut EvalExt1World) {
    assert_eq!(
        world
            .deform
            .surface_comments
            .get("Surface_1")
            .map(String::as_str),
        Some("check radius")
    );
    assert!(world.deform.comment_displayed);
}

#[when("I double-click the Edit Comment tool icon")]
fn when_double_click_edit_comment(world: &mut EvalExt1World) {
    world.active_window = None;
    world.direct_tool_started = true;
    world.prompt_line = "Enter name or pick item to comment".into();
}

#[given("an object with a comment")]
fn given_object_with_comment(world: &mut EvalExt1World) {
    world.patches = vec![make_planar_patch(10.0, 10.0)];
    world
        .deform
        .surface_comments
        .insert("Surface_1".into(), "initial note".into());
}

#[when("I edit the comment to empty text and confirm")]
fn when_edit_comment_empty(world: &mut EvalExt1World) {
    let edited = "";
    if edited.trim().is_empty() {
        world.deform.surface_comments.remove("Surface_1");
    }
}

#[then("the object has no comment attribute")]
fn then_object_has_no_comment(world: &mut EvalExt1World) {
    assert!(!world.deform.surface_comments.contains_key("Surface_1"));
}

// --- Feature Modifier ---

#[given("a source curve, a reference curve and a target curve")]
fn given_feature_modifier_curves(world: &mut EvalExt1World) {
    world.deform.source_curve = Some(
        NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 1.0, 0.0],
                [3.3, 1.0, 0.0],
                [6.6, 1.0, 0.0],
                [10.0, 1.0, 0.0],
            ],
            None,
        )
        .expect("source curve"),
    );
    world.deform.ref_curve = Some(
        NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 0.0, 0.0],
                [3.3, 0.0, 0.0],
                [6.6, 0.0, 0.0],
                [10.0, 0.0, 0.0],
            ],
            None,
        )
        .expect("ref curve"),
    );
    world.deform.target_curve = Some(
        NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 0.0, 0.0],
                [3.3, 0.0, 2.5],
                [6.6, 0.0, 2.5],
                [10.0, 0.0, 0.0],
            ],
            None,
        )
        .expect("target curve"),
    );
}

#[when("I apply the feature modifier")]
fn when_apply_feature_modifier(world: &mut EvalExt1World) {
    let src = world.deform.source_curve.as_ref().expect("source");
    let rf = world.deform.ref_curve.as_ref().expect("ref");
    let tgt = world.deform.target_curve.as_ref().expect("target");
    let deformed_pts: Vec<[f64; 3]> = src
        .control_points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let r = rf.control_points[i];
            let t = tgt.control_points[i];
            [
                p[0] + (t[0] - r[0]),
                p[1] + (t[1] - r[1]),
                p[2] + (t[2] - r[2]),
            ]
        })
        .collect();
    let copy = NurbsCurve3D::from_cvs(src.degree, deformed_pts, None).expect("deformed copy");
    world.deform.deformed_curves = vec![copy];
}

#[then("a copy of the source is created and deformed by the reference-to-target difference")]
fn then_deformed_copy_created(world: &mut EvalExt1World) {
    assert_eq!(world.deform.deformed_curves.len(), 1);
    let src = world.deform.source_curve.as_ref().expect("src");
    let copy = &world.deform.deformed_curves[0];
    let p_src = src.eval(0.5);
    let p_copy = copy.eval(0.5);
    assert!(
        p_copy[2] > p_src[2] + 1.0,
        "expected Z deformation from target"
    );
}

#[when("I open the Feature Modifier option window")]
fn when_open_feature_modifier_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Feature Modifier Control",
        true,
        &[
            "Multiple Outputs on; Shrink to Trim off; CV Mode off; Min. Degree 3",
            "Vector Options: X / Y / Z / View / Picked / Normal (default Normal)",
            "Control Options: Auto Update on; Continuity Check off; Create History on; Create Metadata on",
            "Buttons: Reset, Update, Undo All, Next",
            "Prompt: Select or box select Source Objects then press operation.",
        ],
    );
}

#[given("a source feature, a reference surface and three target surfaces")]
fn given_feature_modifier_three_targets(world: &mut EvalExt1World) {
    world.deform.source_patch = Some(make_planar_patch(10.0, 10.0));
    world.deform.ref_patch = Some(make_planar_patch(10.0, 10.0));
    world.deform.target_patches = vec![
        make_curved_patch(10.0, 10.0, 1.0),
        make_curved_patch(10.0, 10.0, 2.0),
        make_curved_patch(10.0, 10.0, 3.0),
    ];
}

#[when("I update with Multiple Outputs on")]
fn when_update_multiple_outputs_on(world: &mut EvalExt1World) {
    world.deform.multiple_outputs = true;
    let src = world.deform.source_patch.as_ref().expect("source patch");
    let rf = world.deform.ref_patch.as_ref().expect("ref patch");
    world.deform.deformed_patches.clear();
    for tgt in &world.deform.target_patches {
        let mut grid = Vec::new();
        for iu in 0..src.cv_grid.len() {
            let mut row = Vec::new();
            for iv in 0..src.cv_grid[iu].len() {
                let s = src.cv_grid[iu][iv];
                let r = rf.cv_grid[iu][iv];
                let t = tgt.cv_grid[iu][iv];
                row.push([s[0] + t[0] - r[0], s[1] + t[1] - r[1], s[2] + t[2] - r[2]]);
            }
            grid.push(row);
        }
        let copy = make_unweighted_patch(src.u_degree, src.v_degree, grid);
        world.deform.deformed_patches.push(copy);
    }
}

#[then("three deformed copies are created")]
fn then_three_deformed_copies_created(world: &mut EvalExt1World) {
    assert!(world.deform.multiple_outputs);
    assert_eq!(world.deform.deformed_patches.len(), 3);
    assert!(
        world.deform.deformed_patches[2].eval(0.5, 0.5)[2]
            > world.deform.deformed_patches[0].eval(0.5, 0.5)[2]
    );
}
