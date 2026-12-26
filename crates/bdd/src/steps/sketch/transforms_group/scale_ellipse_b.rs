// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (ellipse_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("0 is entered in X then Tab then 0 in Y then Return")]
fn enter_0_tab_0_return(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the base is accepted without a question or error")]
fn base_accepted_no_error(_world: &mut BddWorld) {
    expect::not_implemented("the base is accepted without a question or error");
}

#[then("Scale Factor is selected zero and Apply is enabled")]
fn factor_selected_zero_apply_enabled(_world: &mut BddWorld) {
    expect::not_implemented("Scale Factor is selected zero and Apply is enabled");
}

#[when("factor 2 is entered and Apply then Done are clicked")]
fn factor_2_apply_done(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[given("the user opens Scale and selects the ellipse and its center")]
#[given("the user opens Scale and selects the ellipse and its visible center")]
fn open_scale_select_ellipse_and_center(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("2 then slash are entered")]
fn enter_2_then_slash(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the incomplete expression is red and Apply is disabled")]
fn incomplete_expr_red_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the incomplete expression is red and Apply is disabled");
}

#[when("the final 2 is entered")]
fn enter_final_2(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("2/2 is normal, Apply is enabled and the preview has the original visible size")]
fn two_over_two_normal_preview_original(_world: &mut BddWorld) {
    expect::not_implemented(
        "2/2 is normal, Apply is enabled and the preview has the original visible size",
    );
}

#[when("the factor menu is opened")]
fn open_factor_menu(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Measure, Select Feature Dimension, Parameters and recent values are offered")]
fn factor_menu_offers_items(_world: &mut BddWorld) {
    expect::not_implemented(
        "Measure, Select Feature Dimension, Parameters and recent values are offered",
    );
}

#[then("the menu closes while Scale retains 2/2")]
fn menu_closes_retains_2_over_2(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes while Scale retains 2/2");
}

#[then("a tooltip reports factor 1.000 ul and the status requests a dimension reference")]
fn tooltip_1_ul_status_dim_ref(_world: &mut BddWorld) {
    expect::not_implemented(
        "a tooltip reports factor 1.000 ul and the status requests a dimension reference",
    );
}

#[then("the field remains 2/2")]
fn field_remains_2_over_2(_world: &mut BddWorld) {
    expect::not_implemented("the field remains 2/2");
}

#[then("Scale closes without a visibly changed ellipse")]
fn scale_closes_ellipse_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("Scale closes without a visibly changed ellipse");
}

#[when("2 then slash then 1 are entered separately")]
fn enter_2_slash_1_separately(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("incomplete 2/ disables Apply and complete 2/1 enables it")]
fn incomplete_disables_complete_enables(_world: &mut BddWorld) {
    expect::not_implemented("incomplete 2/ disables Apply and complete 2/1 enables it");
}

#[then("the completed expression previews an enlarged ellipse")]
fn completed_expr_previews_enlarged(_world: &mut BddWorld) {
    expect::not_implemented("the completed expression previews an enlarged ellipse");
}

#[then("the factor clears without a question or error and geometry selection resumes")]
fn factor_clears_geom_resumes(_world: &mut BddWorld) {
    expect::not_implemented(
        "the factor clears without a question or error and geometry selection resumes",
    );
}

#[then("the enlarged ellipse remains")]
fn enlarged_ellipse_remains(_world: &mut BddWorld) {
    expect::not_implemented("the enlarged ellipse remains");
}
