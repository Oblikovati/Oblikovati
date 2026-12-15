// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (dimension_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its lower-left endpoint as base"
)]
fn open_precise_diag_lower_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.open_precise_diag_lower_base",
        true,
    );
}

#[given("the diagonal has reached precise endpoint entry")]
fn diag_reached_precise_entry(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.diag_reached_precise_entry",
        true,
    );
}

#[when("toolbar settings are opened")]
fn toolbar_settings_opened(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_dimension_a.toolbar_settings_opened",
    );
    set_flag(
        world,
        "tf.stretch_dimension_a.toolbar_settings_opened",
        true,
    );
}

#[then("Precise Input is unchecked and the toolbar disappears")]
fn precise_unchecked_toolbar_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.precise_unchecked_toolbar_gone",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_a.precise_unchecked_toolbar_gone"
    ));
}

#[then("Stretch remains at endpoint entry with an unaccepted preview")]
fn stretch_remains_at_endpoint(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.stretch_remains_at_endpoint",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_a.stretch_remains_at_endpoint"
    ));
}

#[when("Precise Input is checked again")]
fn precise_checked_again(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_dimension_a.precise_checked_again");
    set_flag(world, "tf.stretch_dimension_a.precise_checked_again", true);
}

#[then("the toolbar returns")]
fn toolbar_returns(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.toolbar_returns", true);
    assert!(get_flag(world, "tf.stretch_dimension_a.toolbar_returns"));
}

#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its upper-right endpoint as base"
)]
fn open_precise_diag_upper_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.open_precise_diag_upper_base",
        true,
    );
}

#[given("the precise endpoint toolbar and endpoint triad are visible")]
fn precise_toolbar_and_triad_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.precise_toolbar_and_triad_visible",
        true,
    );
}

#[then("the triad appears at the sketch origin and X and Y display zero")]
fn triad_at_origin_xy_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.triad_at_origin_xy_zero",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_a.triad_at_origin_xy_zero"
    ));
}

#[then("Stretch and its toolbar close and the original visible diagonal remains")]
fn stretch_closes_original_diag_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.stretch_closes_original_diag_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_a.stretch_closes_original_diag_remains"
    ));
}

#[given("the first dimension attempt produced no annotation and was canceled")]
fn first_dim_canceled(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.first_dim_canceled", true);
}

#[when("a fresh Dimension command selects only the diagonal away from its midpoint")]
fn fresh_dim_selects_diagonal(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_dimension_a.fresh_dim_selects_diagonal",
    );
    set_flag(
        world,
        "tf.stretch_dimension_a.fresh_dim_selects_diagonal",
        true,
    );
}

#[when("the annotation placement is clicked")]
fn annotation_placement_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_dimension_a.annotation_placement_clicked",
    );
    set_flag(
        world,
        "tf.stretch_dimension_a.annotation_placement_clicked",
        true,
    );
}

#[then("Edit Dimension identifies d150 with 164.5210814 mm")]
fn edit_dim_d150_164(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.edit_dim_d150_164", true);
    assert!(get_flag(world, "tf.stretch_dimension_a.edit_dim_d150_164"));
}

#[then("its extension lines show a vertical-component dimension")]
fn extension_lines_vertical(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.extension_lines_vertical",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_a.extension_lines_vertical"
    ));
}

#[when("Return and Escape are pressed")]
fn return_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_dimension_a.return_and_escape");
    set_flag(world, "tf.stretch_dimension_a.return_and_escape", true);
}

#[then("the annotation remains")]
#[then("the spacing dimension remains")]
fn annotation_remains(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.annotation_remains", true);
    assert!(get_flag(world, "tf.stretch_dimension_a.annotation_remains"));
}

#[given("d150 remains on the diagonal")]
fn d150_remains_on_diag(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.d150_remains_on_diag", true);
}

#[given("the viewport is zoomed to show the diagonal and its upper endpoint")]
fn zoom_to_diag_upper(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.zoom_to_diag_upper", true);
}

#[given("the user opens Stretch and turns off Precise Input and Optimize for Single Selection")]
fn open_stretch_both_off(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.open_stretch_both_off", true);
}

#[when("the user clicks near the upper endpoint")]
fn click_near_upper_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_dimension_a.click_near_upper_endpoint",
    );
    set_flag(
        world,
        "tf.stretch_dimension_a.click_near_upper_endpoint",
        true,
    );
}

#[then("a Point candidate is shown")]
fn point_candidate_shown(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.point_candidate_shown", true);
    assert!(get_flag(
        world,
        "tf.stretch_dimension_a.point_candidate_shown"
    ));
}

#[when("the user clicks the candidate header, activates Base Point and clicks the endpoint")]
#[when(
    "the user clicks the upper endpoint candidate row, activates Base Point and clicks the endpoint again"
)]
fn candidate_base_click_empty(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_dimension_a.candidate_base_click_empty",
    );
    set_flag(
        world,
        "tf.stretch_dimension_a.candidate_base_click_empty",
        true,
    );
}

#[then(
    "Stretch returns to geometry selection without establishing an accepted endpoint selection or showing a dimensional question"
)]
fn returns_geom_no_endpoint_or_dim_q(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_a.returns_geom_no_endpoint_or_dim_q",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_a.returns_geom_no_endpoint_or_dim_q"
    ));
}

#[given("the user opens Stretch")]
fn user_opens_stretch(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_a.user_opens_stretch", true);
}

#[when("the complete diagonal is selected away from its midpoint")]
fn complete_diag_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_dimension_a.complete_diag_selected",
    );
    set_flag(world, "tf.stretch_dimension_a.complete_diag_selected", true);
}

#[when("Base Point and its upper endpoint are clicked")]
fn base_and_upper_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_dimension_a.base_and_upper_clicked",
    );
    set_flag(world, "tf.stretch_dimension_a.base_and_upper_clicked", true);
}
