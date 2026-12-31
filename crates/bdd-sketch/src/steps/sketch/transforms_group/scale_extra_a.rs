// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (extra_steps part a) (#4306).

use super::{done_button, ops, rotate_state, rotate_tool, scale_tool, shift_tool};
use crate::steps::expect;
use crate::steps::sketch::{assertions, curve_format, dimensions_group::annotation};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Scale is open before geometry selection")]
fn scale_open_before_geometry(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    shift_tool::asks_for_geometry(world, scale_tool::SCALE);
    rotate_state::note(world);
}

#[when("the user choose Parameters from the factor menu")]
fn choose_parameters_from_factor_menu(world: &mut BddWorld) {
    scale_tool::open_menu(world);
    ops::click_ui(world, "Parameters");
}

#[then("Parameters displays its model parameter table")]
fn parameters_displays_table(world: &mut BddWorld) {
    expect::panel_open(world, &["Parameters"], true);
    expect::text_shown(world, &["Model Parameters"]);
}

#[then("Scale returns with a blank factor and a dimension-reference instruction")]
fn scale_returns_blank_factor_dim_ref(world: &mut BddWorld) {
    scale_tool::is_blank(world);
    expect::status(world, &["dimension"]);
}

#[when("the user click the 25 ± 1 mm spacing dimension d69 between the two separate lines")]
fn click_spacing_dim_d69(world: &mut BddWorld) {
    scale_tool::click_spacing(world);
}

#[then("the factor contains red d69")]
fn factor_contains_red_d69(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "d69");
    expect::red_text(world, "Factor");
}

#[when("the user press slash and click the same dimension")]
fn press_slash_click_d69(world: &mut BddWorld) {
    scale_tool::press_to(world, "/", "d69/");
    scale_tool::click_spacing(world);
}

#[then("the factor contains black d69/d69")]
fn factor_contains_black_d69_over_d69(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "d69/d69");
    expect::normal_text(world, "Factor");
}

#[when("the user click Select and select the ellipse and its center as base")]
fn click_select_ellipse_and_center(world: &mut BddWorld) {
    scale_tool::pick_ellipse(world);
}

#[then("Apply is enabled and the ellipse retains its visible size")]
fn apply_enabled_ellipse_retains_size(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    scale_tool::ellipse_preview_is_drawn(world, 1.0, true);
}

#[then(
    "an error says the selected geometry could not be scaled and refers to Constraint Settings for Sketch Edit Tools"
)]
fn error_could_not_be_scaled(world: &mut BddWorld) {
    scale_tool::tells_failure(world);
}

#[when("the user cancel the error")]
fn user_cancel_error(world: &mut BddWorld) {
    scale_tool::dismiss_failure(world);
}

#[then("Scale returns to geometry selection with a blank factor and disabled Apply")]
fn scale_returns_geom_blank_disabled(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, scale_tool::SCALE);
    scale_tool::is_blank(world);
}

#[then("the status returns to Ready with the visible ellipse unchanged")]
fn status_ready_ellipse_unchanged(world: &mut BddWorld) {
    scale_tool::is_closed(world);
    rotate_state::is_at(world, 0);
    scale_tool::ellipse_has_size(world, 1.0);
}

#[given(
    "the user opens Scale, enters d69/d69 by selecting the 25 ± 1 mm spacing dimension twice with a slash between them"
)]
fn setup_d69_over_d69(world: &mut BddWorld) {
    scale_open_before_geometry(world);
    choose_parameters_from_factor_menu(world);
    done_button::close_parameters(world);
    click_spacing_dim_d69(world);
    press_slash_click_d69(world);
    factor_contains_black_d69_over_d69(world);
}

#[given(
    "the user selects the ellipse and its center, attempts Apply and dismisses the scaling error"
)]
fn setup_select_ellipse_apply_dismiss(world: &mut BddWorld) {
    scale_tool::pick_ellipse(world);
    rotate_tool::apply(world);
    scale_tool::tells_failure(world);
    scale_tool::dismiss_failure(world);
}

#[given("the user closes Scale and reopens it before geometry selection")]
fn close_and_reopen_scale(world: &mut BddWorld) {
    scale_tool::finish(world);
    rotate_state::is_at(world, 0);
    scale_open_before_geometry(world);
}

#[when("the user open the factor menu")]
fn user_open_factor_menu(world: &mut BddWorld) {
    scale_tool::open_menu(world);
}

#[then("history includes d69/d69 despite its previous Apply failure")]
fn history_includes_d69_over_d69(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "d69/d69");
}

#[when("the user choose Select Feature Dimension and click the d69 spacing annotation")]
fn choose_feature_dim_click_d69(world: &mut BddWorld) {
    scale_tool::choose_feature_dimension(world);
    scale_tool::click_spacing(world);
}

#[then("the factor stays blank and the status requests a feature followed by a dimension")]
fn factor_blank_status_feature_dim(world: &mut BddWorld) {
    scale_tool::is_blank(world);
    expect::status(world, &["feature", "dimension"]);
}

#[when("the user click Sketch Rectangular Pattern1 in the browser")]
fn click_pattern_in_browser(world: &mut BddWorld) {
    let row = world.click_widget_with_role("Sketch Rectangular Pattern1", "tree item");
    row.expect("click the pattern in the browser");
}

#[then("the factor remains blank without a new displayed dimension set")]
fn factor_remains_blank_no_dim_set(world: &mut BddWorld) {
    scale_tool::is_blank(world);
    rotate_state::is_at(world, 0);
    annotation::shown(world, &[scale_tool::SPACING]);
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Scale closes while the feature-selection status instruction persists")]
fn scale_closes_feature_selection_persists(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], false);
    expect::status(world, &["feature"]);
}

#[given("the user opens Scale with the dimension-governed oblique line visible")]
fn open_scale_oblique_visible_step(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    scale_tool::shows_first_dimensions(world);
}

#[when("the user set dimensional relaxation to If No Equation and geometric breaking to Never")]
fn set_if_no_equation_and_never(world: &mut BddWorld) {
    rotate_tool::show_policies(world);
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "If No Equation");
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Never");
}

#[when("the user select the line and its left endpoint as base and enter 2")]
fn select_oblique_left_enter_2(world: &mut BddWorld) {
    scale_tool::pick_line_about_left_end(world, 0);
    scale_tool::enter(world, &["2"]);
}

#[then("the preview shows changed dimension values and driven length 90.169")]
fn preview_changed_dims_if_no_eq(world: &mut BddWorld) {
    annotation::shown(world, &["(90.169)"]);
    annotation::absent(world, "(67.082)");
    rotate_state::is_at(world, 0);
}
