// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (dimension_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its lower-left endpoint as base"
)]
fn open_precise_diag_lower_base(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("the diagonal has reached precise endpoint entry")]
fn diag_reached_precise_entry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("toolbar settings are opened")]
fn toolbar_settings_opened(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Precise Input is unchecked and the toolbar disappears")]
fn precise_unchecked_toolbar_gone(_world: &mut BddWorld) {
    expect::not_implemented("Precise Input is unchecked and the toolbar disappears");
}

#[then("Stretch remains at endpoint entry with an unaccepted preview")]
fn stretch_remains_at_endpoint(_world: &mut BddWorld) {
    expect::not_implemented("Stretch remains at endpoint entry with an unaccepted preview");
}

#[when("Precise Input is checked again")]
fn precise_checked_again(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the toolbar returns")]
fn toolbar_returns(_world: &mut BddWorld) {
    expect::not_implemented("the toolbar returns");
}

#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its upper-right endpoint as base"
)]
fn open_precise_diag_upper_base(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("the precise endpoint toolbar and endpoint triad are visible")]
fn precise_toolbar_and_triad_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the triad appears at the sketch origin and X and Y display zero")]
fn triad_at_origin_xy_zero(_world: &mut BddWorld) {
    expect::not_implemented("the triad appears at the sketch origin and X and Y display zero");
}

#[then("Stretch and its toolbar close and the original visible diagonal remains")]
fn stretch_closes_original_diag_remains(_world: &mut BddWorld) {
    expect::not_implemented(
        "Stretch and its toolbar close and the original visible diagonal remains",
    );
}

#[given("the first dimension attempt produced no annotation and was canceled")]
fn first_dim_canceled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("a fresh Dimension command selects only the diagonal away from its midpoint")]
fn fresh_dim_selects_diagonal(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the annotation placement is clicked")]
fn annotation_placement_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Edit Dimension identifies d150 with 164.5210814 mm")]
fn edit_dim_d150_164(world: &mut BddWorld) {
    expect::text_shown(world, &["d150", "164.5210814 mm"]);
}

#[then("its extension lines show a vertical-component dimension")]
fn extension_lines_vertical(_world: &mut BddWorld) {
    expect::not_implemented("its extension lines show a vertical-component dimension");
}

#[when("Return and Escape are pressed")]
fn return_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the annotation remains")]
#[then("the spacing dimension remains")]
fn annotation_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("d150 remains on the diagonal")]
fn d150_remains_on_diag(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the viewport is zoomed to show the diagonal and its upper endpoint")]
fn zoom_to_diag_upper(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Stretch and turns off Precise Input and Optimize for Single Selection")]
fn open_stretch_both_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the user clicks near the upper endpoint")]
fn click_near_upper_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("a Point candidate is shown")]
fn point_candidate_shown(_world: &mut BddWorld) {
    expect::not_implemented("a Point candidate is shown");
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
fn returns_geom_no_endpoint_or_dim_q(_world: &mut BddWorld) {
    expect::not_implemented(
        "Stretch returns to geometry selection without establishing an accepted endpoint selection or showing a dimensional question",
    );
}

#[given("the user opens Stretch")]
fn user_opens_stretch(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[when("the complete diagonal is selected away from its midpoint")]
fn complete_diag_selected(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Base Point and its upper endpoint are clicked")]
fn base_and_upper_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}
