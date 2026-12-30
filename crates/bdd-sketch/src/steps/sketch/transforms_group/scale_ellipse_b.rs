// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (ellipse_steps part b) (#4306).

use super::{
    ops, rotate_picks, rotate_state, rotate_tool, scale_tool, shift_precise, shift_tool,
    stretch_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("0 is entered in X then Tab then 0 in Y then Return")]
fn enter_0_tab_0_return(world: &mut BddWorld) {
    shift_precise::replace(world, "X", "0");
    stretch_tool::tab_to(world, "Y", "0");
    ops::tap_key(world, "Return");
    rotate_tool::note_center(world, rotate_picks::ORIGIN);
}

#[then("the base is accepted without a question or error")]
fn base_accepted_no_error(world: &mut BddWorld) {
    expect::no_dialog_except(world, &[scale_tool::SCALE, "Precise Input"]);
    expect::status(world, &["factor"]);
}

#[then("Scale Factor is selected zero and Apply is enabled")]
fn factor_selected_zero_apply_enabled(world: &mut BddWorld) {
    scale_tool::is_at_zero(world);
}

#[when("factor 2 is entered and Apply then Done are clicked")]
fn factor_2_apply_done(world: &mut BddWorld) {
    scale_tool::enter(world, &["2"]);
    scale_tool::apply_exact(world, 2.0);
    scale_tool::finish(world);
}

#[given("the user opens Scale and selects the ellipse and its center")]
fn open_scale_with_recent_factor(world: &mut BddWorld) {
    // The menu of Factor offers recent values only after a scale in the same run.
    scale_tool::leave_recent_factor(world);
    open_scale_select_ellipse_and_center(world);
}

#[given("the user opens Scale and selects the ellipse and its visible center")]
fn open_scale_select_ellipse_and_center(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    scale_tool::pick_ellipse(world);
}

#[when("2 then slash are entered")]
fn enter_2_then_slash(world: &mut BddWorld) {
    scale_tool::enter(world, &["2", "/"]);
}

#[then("the incomplete expression is red and Apply is disabled")]
fn incomplete_expr_red_disabled(world: &mut BddWorld) {
    scale_tool::refuses(world, "2/");
}

#[when("the final 2 is entered")]
fn enter_final_2(world: &mut BddWorld) {
    scale_tool::press_to(world, "2", "2/2");
}

#[then("2/2 is normal, Apply is enabled and the preview has the original visible size")]
fn two_over_two_normal_preview_original(world: &mut BddWorld) {
    expect::normal_text(world, scale_tool::FACTOR);
    expect::widget_enabled(world, &["Apply"], true);
    scale_tool::ellipse_preview_is_drawn(world, 1.0, true);
}

#[when("the factor menu is opened")]
fn open_factor_menu(world: &mut BddWorld) {
    scale_tool::open_menu(world);
}

#[then("Measure, Select Feature Dimension, Parameters and recent values are offered")]
fn factor_menu_offers_items(world: &mut BddWorld) {
    let rows = [
        "Measure",
        "Select Feature Dimension",
        "Parameters",
        "Recent",
    ];
    expect::text_shown(world, &rows);
}

#[then("the menu closes while Scale retains 2/2")]
fn menu_closes_retains_2_over_2(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::field_value(world, scale_tool::FACTOR, "2/2");
}

#[then("a tooltip reports factor 1.000 ul and the status requests a dimension reference")]
fn tooltip_1_ul_status_dim_ref(world: &mut BddWorld) {
    world
        .hover_widget(scale_tool::FACTOR)
        .expect("point at the factor");
    expect::text_shown(world, &["1.000 ul"]);
    expect::status(world, &["dimension"]);
}

#[then("the field remains 2/2")]
fn field_remains_2_over_2(world: &mut BddWorld) {
    expect::field_value(world, scale_tool::FACTOR, "2/2");
}

#[then("Scale closes without a visibly changed ellipse")]
fn scale_closes_ellipse_unchanged(world: &mut BddWorld) {
    scale_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[when("2 then slash then 1 are entered separately")]
fn enter_2_slash_1_separately(world: &mut BddWorld) {
    scale_tool::enter(world, &["2", "/"]);
    scale_tool::refuses(world, "2/");
    scale_tool::press_to(world, "1", "2/1");
}

#[then("incomplete 2/ disables Apply and complete 2/1 enables it")]
fn incomplete_disables_complete_enables(world: &mut BddWorld) {
    expect::normal_text(world, scale_tool::FACTOR);
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("the completed expression previews an enlarged ellipse")]
fn completed_expr_previews_enlarged(world: &mut BddWorld) {
    scale_tool::ellipse_preview_is_drawn(world, 2.0, true);
}

#[then("the factor clears without a question or error and geometry selection resumes")]
fn factor_clears_geom_resumes(world: &mut BddWorld) {
    scale_tool::is_scaled(world, 2.0);
    scale_tool::is_blank(world);
    shift_tool::asks_for_geometry(world, scale_tool::SCALE);
}

#[then("the enlarged ellipse remains")]
fn enlarged_ellipse_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    scale_tool::ellipse_has_size(world, 2.0);
}
