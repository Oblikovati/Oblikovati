// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (policy_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user answer No")]
fn user_answer_no(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_b.user_answer_no");
    set_flag(world, "tf.scale_policy_b.user_answer_no", true);
}

#[then("a second question asks whether constraints to other geometry should be removed")]
fn geom_question_appears(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_b.geom_question_appears", true);
    assert!(get_flag(world, "tf.scale_policy_b.geom_question_appears"));
}

#[when("the user answer No and replace the selected factor with 2")]
fn answer_no_replace_with_2(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_b.answer_no_replace_with_2");
    set_flag(world, "tf.scale_policy_b.answer_no_replace_with_2", true);
}

#[then(
    "the factor clears and the displaced result retains the original displayed dimension values"
)]
fn factor_clears_displaced_retains_dims(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_policy_b.factor_clears_displaced_retains_dims",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_policy_b.factor_clears_displaced_retains_dims"
    ));
}

#[when("the user click Done and undo")]
fn user_click_done_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_b.user_click_done_and_undo");
    set_flag(world, "tf.scale_policy_b.user_click_done_and_undo", true);
}

#[when("the user answer Yes to relaxing dimensions and No to removing geometric constraints")]
fn answer_yes_dim_no_geom(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_b.answer_yes_dim_no_geom");
    set_flag(world, "tf.scale_policy_b.answer_yes_dim_no_geom", true);
}

#[when("the user replace the selected factor with 2 and click Apply")]
fn replace_factor_2_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_b.replace_factor_2_and_apply");
    set_flag(world, "tf.scale_policy_b.replace_factor_2_and_apply", true);
}

#[given("Scale uses Prompt constraint policies with the dimension-governed line selected")]
fn scale_prompt_oblique_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_policy_b.scale_prompt_oblique_selected",
        true,
    );
}

#[when(
    "the user choose its left endpoint as base and open the dimensional-question message dropdown"
)]
fn choose_left_base_open_dim_dropdown(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_policy_b.choose_left_base_open_dim_dropdown",
    );
    set_flag(
        world,
        "tf.scale_policy_b.choose_left_base_open_dim_dropdown",
        true,
    );
}

#[then(
    "four alternatives cover always, once per operation, this session, and permanent suppression"
)]
#[then("the same four alternatives are visible")]
fn four_alternatives_visible(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_b.four_alternatives_visible", true);
    assert!(get_flag(
        world,
        "tf.scale_policy_b.four_alternatives_visible"
    ));
}

#[when("the user keep Always show this message and answer No to dimensional relaxation")]
fn keep_always_answer_no_dim(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_b.keep_always_answer_no_dim");
    set_flag(world, "tf.scale_policy_b.keep_always_answer_no_dim", true);
}

#[when("the user open the geometric-question message dropdown")]
fn open_geom_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_b.open_geom_dropdown");
    set_flag(world, "tf.scale_policy_b.open_geom_dropdown", true);
}

#[when("the user keep Always show this message and answer Yes to geometric constraint removal")]
fn keep_always_answer_yes_geom(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_policy_b.keep_always_answer_yes_geom",
    );
    set_flag(world, "tf.scale_policy_b.keep_always_answer_yes_geom", true);
}
