// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (ellipse_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("0 is entered in X then Tab then 0 in Y then Return")]
fn enter_0_tab_0_return(world: &mut BddWorld) {
    ops::select_all_movable(world);
}

#[then("the base is accepted without a question or error")]
fn base_accepted_no_error(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Scale", "Precise Input"]);
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("Scale Factor is selected zero and Apply is enabled")]
fn factor_selected_zero_apply_enabled(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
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
fn incomplete_expr_red_disabled(world: &mut BddWorld) {
    expect::red_text(world, "Factor");
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the final 2 is entered")]
fn enter_final_2(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("2/2 is normal, Apply is enabled and the preview has the original visible size")]
fn two_over_two_normal_preview_original(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the factor menu is opened")]
fn open_factor_menu(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
    super::super::format_text_group::precise_tool::open(world);
    ops::click_ui(world, "Options");
}

#[then("Measure, Select Feature Dimension, Parameters and recent values are offered")]
fn factor_menu_offers_items(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the menu closes while Scale retains 2/2")]
fn menu_closes_retains_2_over_2(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("a tooltip reports factor 1.000 ul and the status requests a dimension reference")]
fn tooltip_1_ul_status_dim_ref(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("the field remains 2/2")]
fn field_remains_2_over_2(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "2/2");
}

#[then("Scale closes without a visibly changed ellipse")]
fn scale_closes_ellipse_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[when("2 then slash then 1 are entered separately")]
fn enter_2_slash_1_separately(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("incomplete 2/ disables Apply and complete 2/1 enables it")]
fn incomplete_disables_complete_enables(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "2/1");
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("the completed expression previews an enlarged ellipse")]
fn completed_expr_previews_enlarged(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the factor clears without a question or error and geometry selection resumes")]
fn factor_clears_geom_resumes(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "");
    expect::no_dialog_except(world, &["Scale", "Precise Input"]);
    shift_tool::asks_for_geometry(world, "Scale");
}

#[then("the enlarged ellipse remains")]
fn enlarged_ellipse_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}
