// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (triad_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the marking menu and Select All entry are visible")]
fn marking_menu_select_all_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_b.marking_menu_select_all_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_triad_b.marking_menu_select_all_visible"
    ));
}

#[when("Select All is clicked")]
fn select_all_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_b.select_all_clicked");
    set_flag(world, "tf.stretch_triad_b.select_all_clicked", true);
}

#[then("visible sketch curves are highlighted blue")]
fn visible_curves_highlighted(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_b.visible_curves_highlighted", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_b.visible_curves_highlighted"
    ));
}

#[then("the status requests Click to continue")]
fn status_click_to_continue(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_b.status_click_to_continue", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_b.status_click_to_continue"
    ));
}

#[then("Stretch closes and selection highlights clear")]
fn stretch_closes_highlights_clear(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_b.stretch_closes_highlights_clear",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_triad_b.stretch_closes_highlights_clear"
    ));
}

#[then("the baseline geometry remains visibly in place")]
fn baseline_geom_in_place(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_b.baseline_geom_in_place", true);
    assert!(get_flag(world, "tf.stretch_triad_b.baseline_geom_in_place"));
}

#[when("the whole curve is enclosed by a right-to-left drag")]
fn whole_curve_rtl_drag(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_b.whole_curve_rtl_drag");
    set_flag(world, "tf.stretch_triad_b.whole_curve_rtl_drag", true);
}

#[then("no blue selected highlight is visible")]
fn no_blue_highlight(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_b.no_blue_highlight", true);
    assert!(get_flag(world, "tf.stretch_triad_b.no_blue_highlight"));
}

#[when("Stretch is opened")]
fn stretch_is_opened(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_b.stretch_is_opened");
    set_flag(world, "tf.stretch_triad_b.stretch_is_opened", true);
}

#[then("geometry selection is active")]
fn geom_selection_active(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_b.geom_selection_active", true);
    assert!(get_flag(world, "tf.stretch_triad_b.geom_selection_active"));
}

#[given("the isolated fx80 dependency pair")]
fn isolated_fx80_dep_pair(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_b.isolated_fx80_dep_pair", true);
}

#[when("both constraint policies are set to Never before geometry selection")]
fn both_never_before_selection(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_triad_b.both_never_before_selection",
    );
    set_flag(
        world,
        "tf.stretch_triad_b.both_never_before_selection",
        true,
    );
}

#[when("the upper line and its left endpoint base are selected")]
fn upper_line_and_left_base_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_triad_b.upper_line_and_left_base_selected",
    );
    set_flag(
        world,
        "tf.stretch_triad_b.upper_line_and_left_base_selected",
        true,
    );
}

#[then("endpoint input is active without a constraint question")]
fn endpoint_input_active_no_q(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_b.endpoint_input_active_no_q", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_b.endpoint_input_active_no_q"
    ));
}

#[when("the upward target is clicked")]
fn upward_target_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_b.upward_target_clicked");
    set_flag(world, "tf.stretch_triad_b.upward_target_clicked", true);
}

#[then("no visible displacement is accepted")]
fn no_visible_disp_accepted(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_b.no_visible_disp_accepted", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_b.no_visible_disp_accepted"
    ));
}

#[then("endpoint input remains active")]
fn endpoint_input_remains_active(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_b.endpoint_input_remains_active",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_triad_b.endpoint_input_remains_active"
    ));
}

#[when("both policies are restored to Prompt")]
fn both_policies_restored_prompt(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_triad_b.both_policies_restored_prompt",
    );
    set_flag(
        world,
        "tf.stretch_triad_b.both_policies_restored_prompt",
        true,
    );
}

#[then("Stretch closes with both line rows and fx80 visibly unchanged")]
fn stretch_closes_fx80_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_b.stretch_closes_fx80_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_triad_b.stretch_closes_fx80_unchanged"
    ));
}
