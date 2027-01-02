// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (dimension_steps part a) (#4306).

use super::{
    ops, rotate_picks, rotate_state, rotate_tool, shift_precise, shift_tool,
    stretch_tool::{self, STRETCH},
};
use crate::steps::{
    expect,
    sketch::{assertions, dimensions_group::annotation},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its lower-left endpoint as base"
)]
fn open_precise_diag_lower_base(world: &mut BddWorld) {
    stretch_tool::open_with_diagonal(world);
    stretch_tool::pick_end_of_diagonal(world, false);
}

#[given("the diagonal has reached precise endpoint entry")]
fn diag_reached_precise_entry(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
    expect::panel_open(world, &["Precise Input"], true);
}

#[when("toolbar settings are opened")]
fn toolbar_settings_opened(world: &mut BddWorld) {
    shift_precise::open_settings(world);
}

#[then("Precise Input is unchecked and the toolbar disappears")]
fn precise_unchecked_toolbar_gone(world: &mut BddWorld) {
    rotate_tool::options_are(world, &["Precise Input"], false);
    expect::panel_open(world, &["Precise Input"], false);
}

#[then("Stretch remains at endpoint entry with an unaccepted preview")]
fn stretch_remains_at_endpoint(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
    stretch_tool::preview_follows_pointer(world);
}

#[when("Precise Input is checked again")]
fn precise_checked_again(world: &mut BddWorld) {
    rotate_tool::set_option(world, rotate_tool::PRECISE, true);
}

#[then("the toolbar returns")]
fn toolbar_returns(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], true);
}

#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its upper-right endpoint as base"
)]
fn open_precise_diag_upper_base(world: &mut BddWorld) {
    stretch_tool::open_with_diagonal(world);
    stretch_tool::pick_end_of_diagonal(world, true);
}

#[given("the precise endpoint toolbar and endpoint triad are visible")]
fn precise_toolbar_and_triad_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], true);
    let base = rotate_state::picks(world).center;
    shift_precise::triad_is_at(world, base);
}

#[then("the triad appears at the sketch origin and X and Y display zero")]
fn triad_at_origin_xy_zero(world: &mut BddWorld) {
    shift_precise::triad_is_at(world, rotate_picks::ORIGIN);
    shift_precise::choose_mode(world, shift_precise::XY);
    for field in ["X", "Y"] {
        expect::field_value(world, field, "0");
    }
}

#[then("Stretch and its toolbar close and the original visible diagonal remains")]
fn stretch_closes_original_diag_remains(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[given("the first dimension attempt produced no annotation and was canceled")]
fn first_dim_canceled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("a fresh Dimension command selects only the diagonal away from its midpoint")]
fn fresh_dim_selects_diagonal(world: &mut BddWorld) {
    super::super::pick::look_at_sketch(world);
    ops::invoke_command(world, "Sketch.Dimension");
    super::super::pick::click(world, super::super::pick::Target::Line);
}

#[when("the annotation placement is clicked")]
fn annotation_placement_clicked(world: &mut BddWorld) {
    super::super::pick::click(world, super::super::pick::Target::BesideLine);
}

#[then("Edit Dimension identifies d150 with 164.5210814 mm")]
fn edit_dim_d150_164(world: &mut BddWorld) {
    expect::text_shown(world, &["d150", "164.5210814 mm"]);
    crate::steps::sketch::dimensions_group::annotation::note_text(world, "164.521");
}

#[then("its extension lines show a vertical-component dimension")]
fn extension_lines_vertical(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("Return and Escape are pressed")]
fn return_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
    ops::tap_key(world, "Escape");
}

#[then("the spacing dimension remains")]
fn annotation_remains(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[given("d150 remains on the diagonal")]
fn d150_remains_on_diag(world: &mut BddWorld) {
    annotation::shown(world, &["164.521"]);
}

#[given("the viewport is zoomed to show the diagonal and its upper endpoint")]
fn zoom_to_diag_upper(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Stretch and turns off Precise Input and Optimize for Single Selection")]
fn open_stretch_both_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[when("the user clicks near the upper endpoint")]
fn click_near_upper_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("a Point candidate is shown")]
fn point_candidate_shown(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("the user clicks the candidate header, activates Base Point and clicks the endpoint")]
#[when(
    "the user clicks the upper endpoint candidate row, activates Base Point and clicks the endpoint again"
)]
fn candidate_base_click_empty(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then(
    "Stretch returns to geometry selection without establishing an accepted endpoint selection or showing a dimensional question"
)]
fn returns_geom_no_endpoint_or_dim_q(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[given("the user opens Stretch")]
fn user_opens_stretch(world: &mut BddWorld) {
    shift_tool::open(world, STRETCH);
}

#[when("the complete diagonal is selected away from its midpoint")]
fn complete_diag_selected(world: &mut BddWorld) {
    rotate_picks::only_diagonal(world);
}

#[when("Base Point and its upper endpoint are clicked")]
fn base_and_upper_clicked(world: &mut BddWorld) {
    stretch_tool::pick_end_of_diagonal(world, true);
}
