// SPDX-License-Identifier: GPL-2.0-only
//! Dynamo, comment and Feature Modifier steps (#4304).

use crate::steps::advanced_surfacing::{
    audit::collections::{add_flat_patch, body_box},
    domain_checks::create_keypoint_line,
    eval::blackbox::ensure_part_doc,
    geometry_probe::{edge_poles, gaps, largest},
    locator_text::{assert_label_at, assert_label_count},
    shared::{add_named_feature, click_ui_widget, create_cv_curve, send_key, start_named_tool},
    tool_picks::{accept, begin, keep_features, made, new_features},
    tool_windows::{enter, open_tool},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const DYNAMO: &str = "Dynamo";
const PLAYER: &str = "Dynamo Player";
const EDIT_COMMENT: &str = "Edit Comment";
const COMMENTED: &str = "CommentedSrf";
const MODIFIER: &str = "Feature Modifier";
const SOURCE: &str = "ModifierSource";
const REFERENCE: &str = "ModifierReference";
const TARGETS: [&str; 3] = ["ModifierTarget1", "ModifierTarget2", "ModifierTarget3"];
/// Height in cm of each target surface above the reference.
const RAISES: [f64; 3] = [1.0, 2.0, 3.0];

/// The tool is available only with an installed runtime.
#[given("the visual-programming environment is installed")]
fn given_dynamo_installed(world: &mut BddWorld) {
    ensure_part_doc(world);
    keep_features(world);
    open_tool(world, DYNAMO);
}

#[when("I open it from the tool and run a script that creates a curve")]
fn when_run_dynamo_script_creates_curve(world: &mut BddWorld) {
    for button in ["Launch", "Send"] {
        click_ui_widget(world, button);
    }
}

#[then("the curve appears in the scene")]
fn then_curve_appears_in_scene(world: &mut BddWorld) {
    let curve = made(world);
    let poles = edge_poles(world, &curve, 0);
    assert!(poles.len() > 1, "poles of {curve:?}: {poles:?}");
}

#[given("no visual-programming runtime is installed")]
fn given_no_dynamo_runtime(world: &mut BddWorld) {
    ensure_part_doc(world);
    open_tool(world, DYNAMO);
}

#[then("Send is disabled and Status is Disconnected")]
fn then_send_disabled_status_disconnected(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Send"], false);
    expect::text_shown(world, &["Disconnected"]);
}

#[given("a script input expecting a curve")]
fn given_script_input_expecting_curve(world: &mut BddWorld) {
    add_flat_patch(world, COMMENTED, [0.0, 10.0], [0.0, 10.0]);
    open_tool(world, PLAYER);
    click_ui_widget(world, "Curve");
}

#[when("I pick a surface for it")]
fn when_pick_surface_for_script_input(world: &mut BddWorld) {
    click_ui_widget(world, COMMENTED);
}

#[then("the pick is rejected")]
fn then_pick_is_rejected(world: &mut BddWorld) {
    expect::red_text(world, "curve");
    expect::widget_enabled(world, &["Run"], false);
}

#[given("a surface without a comment")]
fn given_surface_without_comment(world: &mut BddWorld) {
    add_flat_patch(world, COMMENTED, [0.0, 10.0], [0.0, 10.0]);
}

/// Start the tool, pick the surface, and replace its comment.
fn comment(world: &mut BddWorld, text: &str) {
    start_named_tool(world, EDIT_COMMENT);
    click_ui_widget(world, COMMENTED);
    enter(world, "Comment", text);
}

#[when(regex = r#"^I add the comment "([^"]+)"$"#)]
fn when_add_comment(world: &mut BddWorld, text: String) {
    comment(world, &text);
}

/// The tool reads the comment again from the surface.
#[then("the comment is stored with the surface and can be displayed next to it")]
fn then_comment_stored_and_displayed(world: &mut BddWorld) {
    let middle = [5.0, 5.0, 0.0];
    assert_label_at(world, "check radius", middle);
    start_named_tool(world, EDIT_COMMENT);
    click_ui_widget(world, COMMENTED);
    expect::field_value(world, "Comment", "check radius");
}

#[given("an object with a comment")]
fn given_object_with_comment(world: &mut BddWorld) {
    given_surface_without_comment(world);
    comment(world, "check radius");
}

#[when("I edit the comment to empty text and confirm")]
fn when_edit_comment_empty(world: &mut BddWorld) {
    comment(world, "");
}

#[then("the object has no comment attribute")]
fn then_object_has_no_comment(world: &mut BddWorld) {
    assert_label_count(world, "check radius", 0);
    start_named_tool(world, EDIT_COMMENT);
    click_ui_widget(world, COMMENTED);
    expect::field_value(world, "Comment", "");
    send_key(world, "Escape");
}

/// The target has its second CV 1 cm higher than the reference.
#[given("a source curve, a reference curve and a target curve")]
fn given_feature_modifier_curves(world: &mut BddWorld) {
    let row = |y: f64, rise: f64| [[0.0, y, 0.0], [3.0, y, rise], [6.0, y, 0.0], [9.0, y, 0.0]];
    create_cv_curve(world, SOURCE, &row(0.0, 0.0));
    create_cv_curve(world, REFERENCE, &row(5.0, 0.0));
    create_cv_curve(world, TARGETS[0], &row(5.0, 1.0));
}

/// Give the source, the reference and the `targets` to the tool.
fn modify(world: &mut BddWorld, targets: &[&str]) {
    begin(world, MODIFIER);
    let slots = [
        ("Add Source Objects", SOURCE),
        ("Add Source Reference", REFERENCE),
    ];
    for (slot, name) in slots {
        click_ui_widget(world, slot);
        click_ui_widget(world, name);
    }
    click_ui_widget(world, "Add Target References");
    for target in targets {
        click_ui_widget(world, target);
    }
}

#[when("I apply the feature modifier")]
fn when_apply_feature_modifier(world: &mut BddWorld) {
    modify(world, &TARGETS[..1]);
    accept(world);
}

#[then("a copy of the source is created and deformed by the reference-to-target difference")]
fn then_deformed_copy_created(world: &mut BddWorld) {
    let copy = edge_poles(world, &made(world), 0);
    let mut expected = edge_poles(world, SOURCE, 0);
    expected[1][2] += 1.0;
    let gap = largest(&gaps(&copy, &expected));
    assert!(gap < 1e-3, "expected the CVs {expected:?}, got {copy:?}");
}

#[given("a source feature, a reference surface and three target surfaces")]
fn given_feature_modifier_three_targets(world: &mut BddWorld) {
    create_keypoint_line(world, SOURCE, [2.0, 5.0, 0.0], [8.0, 5.0, 0.0]);
    let levels = TARGETS.iter().zip(RAISES);
    for (name, z) in [(&REFERENCE, 0.0)].into_iter().chain(levels) {
        let row = |y: f64| [[0.0, y, z], [5.0, y, z], [10.0, y, z]];
        let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
        add_named_feature(world, "networkSurface", args, name);
    }
}

#[when("I update with Multiple Outputs on")]
fn when_update_multiple_outputs_on(world: &mut BddWorld) {
    modify(world, &TARGETS);
    expect::widget_checked(world, &["Multiple Outputs"], true);
    accept(world);
}

/// Each target is higher than the reference, thus each copy has the height of its target.
#[then("three deformed copies are created")]
fn then_three_deformed_copies_created(world: &mut BddWorld) {
    let copies = new_features(world);
    let mut heights: Vec<f64> = copies
        .iter()
        .map(|name| body_box(world, name)[1][2])
        .collect();
    heights.sort_by(f64::total_cmp);
    let is_same = heights.len() == RAISES.len()
        && heights
            .iter()
            .zip(RAISES)
            .all(|(read, wanted)| (read - wanted).abs() < 1e-3);
    assert!(is_same, "expected copies at {RAISES:?} cm, got {heights:?}");
}
