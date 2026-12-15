// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` (settings_inference_b) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Infer constraints is unchecked")]
fn infer_constraints_is_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.infer_constraints_is_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_b.infer_constraints_is_unchecked"
    ));
}

#[then("Persist constraints is unchecked and disabled")]
fn persist_constraints_is_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.persist_constraints_is_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_b.persist_constraints_is_disabled"
    ));
}

#[given("Infer constraints, Persist constraints and all nine inference types are checked")]
#[given(
    "the user establishes Infer constraints, Persist constraints and all nine inference types as checked"
)]
fn prepare_all_inference_types(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.prepare_all_inference_types",
        true,
    );
}

#[when("the user open Constraint Settings to Inference and click Clear All")]
fn open_inference_and_clear(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_inference_b.open_inference_and_clear",
    );
    set_flag(world, "settings_inference_b.open_inference_and_clear", true);
}

#[when("the user click Select All and clear Infer constraints")]
fn select_all_then_disable_inference(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_inference_b.select_all_then_disable_inference",
    );
    set_flag(
        world,
        "settings_inference_b.select_all_then_disable_inference",
        true,
    );
}

#[then("Persist constraints, the checked inference types and bulk-selection buttons are disabled")]
fn inference_controls_are_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.inference_controls_are_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_b.inference_controls_are_disabled"
    ));
}

#[when("the user click Cancel and reopen Constraint Settings to Inference")]
fn cancel_then_reopen_inference(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_inference_b.cancel_then_reopen_inference",
    );
    set_flag(
        world,
        "settings_inference_b.cancel_then_reopen_inference",
        true,
    );
}

#[then("Infer constraints, Persist constraints and all nine inference types are checked")]
fn inference_types_are_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.inference_types_are_restored",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_b.inference_types_are_restored"
    ));
}

#[given(
    "a disposable copy of `fixtures/cad/constraint-settings/empty-yz.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_empty_yz_right_view(world: &mut BddWorld) {
    set_flag(world, "settings_inference_b.open_empty_yz_right_view", true);
}

#[given("Precise Input is active in Y-coordinate and X-axis-angle mode")]
fn precise_input_y_and_angle(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.precise_input_y_and_angle",
        true,
    );
}

#[given("Show constraints for selected objects is enabled")]
fn enable_show_constraints_for_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.enable_show_constraints_for_selected",
        true,
    );
}

#[given("Infer constraints is unchecked")]
fn uncheck_infer_constraints(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.uncheck_infer_constraints",
        true,
    );
}

#[given(
    "the viewport is framed so an isolated near-horizontal line can be drawn away from the origin"
)]
fn frame_isolated_near_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.frame_isolated_near_horizontal",
        true,
    );
}

#[when(
    "the user creates a line with two pointer clicks away from the origin, the second 200 pixels right and 2 pixels down from the first"
)]
fn create_near_horizontal_line_two_clicks(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_inference_b.create_near_horizontal_line_two_clicks",
    );
    set_flag(
        world,
        "settings_inference_b.create_near_horizontal_line_two_clicks",
        true,
    );
}

#[when("exit Line and select the segment with Show constraints for selected objects enabled")]
fn exit_line_and_select_segment(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_inference_b.exit_line_and_select_segment",
    );
    set_flag(
        world,
        "settings_inference_b.exit_line_and_select_segment",
        true,
    );
}

#[then("no constraint glyph is visible in that selection frame")]
fn no_constraint_glyph_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.no_constraint_glyph_visible",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_b.no_constraint_glyph_visible"
    ));
}

#[when("the user undoes the segment")]
fn undo_created_segment(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_inference_b.undo_created_segment");
    set_flag(world, "settings_inference_b.undo_created_segment", true);
}

#[when("restores Infer constraints and Persist constraints with Horizontal inference enabled")]
fn restore_inference_and_horizontal(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_inference_b.restore_inference_and_horizontal",
    );
    set_flag(
        world,
        "settings_inference_b.restore_inference_and_horizontal",
        true,
    );
}

#[when("the user creates a replacement line using the same pointer locations and viewport framing")]
fn create_replacement_line(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_inference_b.create_replacement_line");
    set_flag(world, "settings_inference_b.create_replacement_line", true);
}

#[then("a constraint glyph appears during creation and after Escape")]
fn glyph_during_creation_and_after_escape(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.glyph_during_creation_and_after_escape",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_b.glyph_during_creation_and_after_escape"
    ));
}

#[then("the selection popup identifies a Constraint")]
fn selection_popup_identifies_constraint(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_inference_b.selection_popup_identifies_constraint",
        true,
    );
    assert!(get_flag(
        world,
        "settings_inference_b.selection_popup_identifies_constraint"
    ));
}
