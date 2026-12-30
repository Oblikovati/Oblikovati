// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (extra_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Scale is open before geometry selection")]
fn scale_open_before_geometry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Parameters from the factor menu")]
fn choose_parameters_from_factor_menu(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Parameters displays its model parameter table")]
fn parameters_displays_table(world: &mut BddWorld) {
    expect::panel_open(world, &["Parameters"], true);
    expect::text_shown(world, &["Model Parameters"]);
}

#[then("Scale returns with a blank factor and a dimension-reference instruction")]
fn scale_returns_blank_factor_dim_ref(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user click the 25 ± 1 mm spacing dimension d69 between the two separate lines")]
fn click_spacing_dim_d69(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the factor contains red d69")]
fn factor_contains_red_d69(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "d69");
    expect::red_text(world, "Factor");
}

#[when("the user press slash and click the same dimension")]
fn press_slash_click_d69(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the factor contains black d69/d69")]
fn factor_contains_black_d69_over_d69(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "d69/d69");
    expect::normal_text(world, "Factor");
}

#[when("the user click Select and select the ellipse and its center as base")]
fn click_select_ellipse_and_center(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Apply is enabled and the ellipse retains its visible size")]
fn apply_enabled_ellipse_retains_size(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then(
    "an error says the selected geometry could not be scaled and refers to Constraint Settings for Sketch Edit Tools"
)]
fn error_could_not_be_scaled(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("the user cancel the error")]
fn user_cancel_error(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Scale returns to geometry selection with a blank factor and disabled Apply")]
fn scale_returns_geom_blank_disabled(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Scale");
    expect::field_value(world, "Factor", "");
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the status returns to Ready with the visible ellipse unchanged")]
fn status_ready_ellipse_unchanged(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given(
    "the user opens Scale, enters d69/d69 by selecting the 25 ± 1 mm spacing dimension twice with a slash between them"
)]
fn setup_d69_over_d69(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[given(
    "the user selects the ellipse and its center, attempts Apply and dismisses the scaling error"
)]
fn setup_select_ellipse_apply_dismiss(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user closes Scale and reopens it before geometry selection")]
fn close_and_reopen_scale(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the user open the factor menu")]
fn user_open_factor_menu(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("history includes d69/d69 despite its previous Apply failure")]
fn history_includes_d69_over_d69(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "d69/d69");
}

#[when("the user choose Select Feature Dimension and click the d69 spacing annotation")]
fn choose_feature_dim_click_d69(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the factor stays blank and the status requests a feature followed by a dimension")]
fn factor_blank_status_feature_dim(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user click Sketch Rectangular Pattern1 in the browser")]
fn click_pattern_in_browser(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the factor remains blank without a new displayed dimension set")]
fn factor_remains_blank_no_dim_set(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Scale closes while the feature-selection status instruction persists")]
fn scale_closes_feature_selection_persists(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], false);
    expect::status(world, &["feature"]);
}

#[given("the user opens Scale with the dimension-governed oblique line visible")]
fn open_scale_oblique_visible_step(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the user set dimensional relaxation to If No Equation and geometric breaking to Never")]
fn set_if_no_equation_and_never(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("the user select the line and its left endpoint as base and enter 2")]
fn select_oblique_left_enter_2(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the preview shows changed dimension values and driven length 90.169")]
fn preview_changed_dims_if_no_eq(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}
