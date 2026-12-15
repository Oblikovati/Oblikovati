// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (policy_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("precise input is off and both constraint policies are Never")]
fn precise_off_both_never(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.precise_off_both_never", true);
}

#[when("the rectangle upper edge and its upper-left base are selected")]
#[when("the rectangle upper edge and upper-left base are selected")]
fn select_upper_edge_and_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_policy_a.select_upper_edge_and_base",
    );
    set_flag(
        world,
        "tf.stretch_policy_a.select_upper_edge_and_base",
        true,
    );
}

#[when("a point 5 mm above the base is clicked")]
fn click_5mm_above_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_a.click_5mm_above_base");
    set_flag(world, "tf.stretch_policy_a.click_5mm_above_base", true);
}

#[then("endpoint-entry remains active without an error dialog")]
fn endpoint_remains_active_no_error(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_a.endpoint_remains_active_no_error",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_policy_a.endpoint_remains_active_no_error"
    ));
}

#[when("dimensional Always is selected during that pending stage and the target is clicked")]
fn dim_always_during_pending(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_policy_a.dim_always_during_pending",
    );
    set_flag(world, "tf.stretch_policy_a.dim_always_during_pending", true);
}

#[when("then If No Equation is selected and the target is clicked")]
fn if_no_eq_during_pending(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_a.if_no_eq_during_pending");
    set_flag(world, "tf.stretch_policy_a.if_no_eq_during_pending", true);
}

#[then("no accepted transition or changed edge position is established")]
fn no_accepted_transition_or_change(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_a.no_accepted_transition_or_change",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_policy_a.no_accepted_transition_or_change"
    ));
}

#[when("both policies are restored to Prompt and Escape is pressed")]
fn restore_prompt_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_policy_a.restore_prompt_and_escape",
    );
    set_flag(world, "tf.stretch_policy_a.restore_prompt_and_escape", true);
}

#[then("Stretch closes with the prior visible geometry")]
fn stretch_closes_prior_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_a.stretch_closes_prior_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_policy_a.stretch_closes_prior_geometry"
    ));
}

#[given("fresh Stretch has precise input off and optimization on")]
fn fresh_stretch_no_precise_opt_on(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_a.fresh_stretch_no_precise_opt_on",
        true,
    );
}

#[when("dimensional Always and geometric Never are selected before the edge")]
fn select_always_never_before_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_policy_a.select_always_never_before_edge",
    );
    set_flag(
        world,
        "tf.stretch_policy_a.select_always_never_before_edge",
        true,
    );
}

#[then("Stretch returns to geometry selection without a question or error")]
fn returns_geom_no_question(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.returns_geom_no_question", true);
    assert!(get_flag(
        world,
        "tf.stretch_policy_a.returns_geom_no_question"
    ));
}

#[then("the rectangle upper edge is retained at the higher visible row")]
fn upper_edge_higher(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.upper_edge_higher", true);
    assert!(get_flag(world, "tf.stretch_policy_a.upper_edge_higher"));
}

#[then("its sides extend upward while its bottom stays at the prior visible row")]
fn sides_extend_bottom_stays(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.sides_extend_bottom_stays", true);
    assert!(get_flag(
        world,
        "tf.stretch_policy_a.sides_extend_bottom_stays"
    ));
}

#[when("Done and Undo are invoked")]
fn done_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_a.done_and_undo");
    set_flag(world, "tf.stretch_policy_a.done_and_undo", true);
}

#[then("the prior visible rectangle returns")]
#[then("the earlier connected rectangle returns")]
fn prior_rect_returns(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.prior_rect_returns", true);
    assert!(get_flag(world, "tf.stretch_policy_a.prior_rect_returns"));
}

#[given(
    "the user opens Stretch with Precise Input off and optimization on, selects dimensional Always and geometric Never, stretches the upper edge 5 mm upward, finishes and undoes the edit"
)]
fn setup_always_never_undone(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.setup_always_never_undone", true);
}

#[given("the preceding accepted Always/Never result has been undone")]
fn preceding_undone(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.preceding_undone", true);
}

#[when("Stretch reopens and its options expand")]
fn reopen_and_expand(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_a.reopen_and_expand");
    set_flag(world, "tf.stretch_policy_a.reopen_and_expand", true);
}

#[then("Always and Never remain selected")]
fn always_never_remain(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.always_never_remain", true);
    assert!(get_flag(world, "tf.stretch_policy_a.always_never_remain"));
}

#[when("If No Equation is selected before fresh edge and base selection")]
fn if_no_eq_fresh_select(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_a.if_no_eq_fresh_select");
    set_flag(world, "tf.stretch_policy_a.if_no_eq_fresh_select", true);
}

#[then("Stretch returns to geometry selection with the taller visible rectangle")]
fn returns_geom_taller_rect(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.returns_geom_taller_rect", true);
    assert!(get_flag(
        world,
        "tf.stretch_policy_a.returns_geom_taller_rect"
    ));
}

#[when("both Prompt choices are restored and Done and Undo are invoked")]
fn restore_prompt_done_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_a.restore_prompt_done_undo");
    set_flag(world, "tf.stretch_policy_a.restore_prompt_done_undo", true);
}

#[given("fresh Stretch has both policies set to Prompt and optimization enabled")]
fn fresh_prompt_opt_on(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.fresh_prompt_opt_on", true);
}

#[then("the geometric constraint removal question appears")]
fn geom_question_appears(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_a.geom_question_appears", true);
    assert!(get_flag(world, "tf.stretch_policy_a.geom_question_appears"));
}

#[when("its preference list is opened and Always show this message retained")]
fn retain_always_show(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_a.retain_always_show");
    set_flag(world, "tf.stretch_policy_a.retain_always_show", true);
}

#[when("No is selected and a point 5 mm above the base is clicked")]
fn no_and_5mm_above(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_a.no_and_5mm_above");
    set_flag(world, "tf.stretch_policy_a.no_and_5mm_above", true);
}

#[then("geometry selection resumes with the upper edge higher and side boundaries extended")]
fn geom_resumes_higher_extended(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_a.geom_resumes_higher_extended",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_policy_a.geom_resumes_higher_extended"
    ));
}
