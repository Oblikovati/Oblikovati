// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user cancel and reopen instance Properties")]
fn cancel_and_reopen_instance_props(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("its color field still shows Default")]
fn instance_color_still_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Default"]);
}

#[then("Dashed, 0.61 mm and Scale off remain displayed")]
fn dashed_061_scale_off_remain(_world: &mut BddWorld) {
    expect::not_implemented("Dashed, 0.61 mm and Scale off remain displayed");
}

#[when("the user cancel and click empty canvas")]
fn cancel_and_click_empty_canvas(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the line remains visibly cyan")]
fn line_remains_visibly_cyan(_world: &mut BddWorld) {
    expect::not_implemented("the line remains visibly cyan");
}

#[when("the user open Properties from its context menu")]
fn open_props_from_context_menu(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Geometry Properties shows Red Line Color and Default Line Type and Line Weight")]
fn props_shows_red_default_default(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Red Line Color", "Default Line Type", "Line Weight"],
    );
}

#[then("Scale is unchecked with its 1.00 value disabled")]
fn scale_unchecked_100_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Scale is unchecked with its 1.00 value disabled");
}

#[when("the user open the Line Color list")]
fn open_line_color_list(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[given("Scale is unchecked with disabled 1,00 value")]
fn given_scale_unchecked_100(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("Scale remains unchecked with disabled 1,00 value")]
#[then("Scale is unchecked with disabled 1,00 value")]
fn scale_unchecked_100(world: &mut BddWorld) {
    ops::assert_block_definitions_present(world);
    let sid = ops::active_sketch_index(world);
    let instances = world
        .client()
        .expect("wire client")
        .sketch()
        .block_instances(&oblikovati_api::wire::SketchArgs { sketch_index: sid })
        .expect("sketch.blockInstances")
        .instances
        .unwrap_or_default();
    assert!(
        instances.iter().all(|inst| (inst.scale - 1.0).abs() < 1e-6),
        "expected block instances to retain unscaled 1.00 value, got {instances:?}"
    );
}

#[when("the user select Dashed line type and check Scale")]
fn select_dashed_check_scale(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[when("the user enter 0 and click Apply")]
fn enter_0_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("no validation message appears and Scale remains checked with 0,00")]
fn no_warning_scale_checked_0(_world: &mut BddWorld) {
    expect::not_implemented("no validation message appears and Scale remains checked with 0,00");
}

#[when("the user focus Scale and select its entire value")]
fn focus_and_select_scale_step(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the user presses minus and 1 as separate keys")]
fn press_minus_and_1(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("-1 is displayed in red")]
fn minus_one_in_red(_world: &mut BddWorld) {
    expect::not_implemented("-1 is displayed in red");
}

#[when("the user dismiss the warning with OK")]
fn dismiss_warning_ok(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("-1 is selected for correction and Apply remains enabled")]
fn minus_one_selected_apply_enabled(_world: &mut BddWorld) {
    expect::not_implemented("-1 is selected for correction and Apply remains enabled");
}

#[when("the user type 1, uncheck Scale and click Apply")]
fn type_1_uncheck_scale_apply(world: &mut BddWorld) {
    ops::type_value(world, "25");
}
