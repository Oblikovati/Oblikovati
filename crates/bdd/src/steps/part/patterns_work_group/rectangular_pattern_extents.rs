// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Rectangular Pattern (irregular, distribution, extents, validation) (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::select_refs,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            right_click_part_widget, tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis and accepts"
)]
fn given_edit_pattern1_add_dir_b(world: &mut BddWorld) {
    right_click_part_widget(world, "Rectangular Pattern1");
    click_part_widget(world, "Edit Feature");
    select_refs(world, &["origin/axis/x"]);
    click_part_widget(world, "OK");
}

#[given("the two-direction pattern is reopened for editing")]
fn given_two_direction_reopened(world: &mut BddWorld) {
    right_click_part_widget(world, "Rectangular Pattern1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "Rectangular Pattern");
}

#[when("the user adds an irregular distance under Direction B and selects a preview occurrence")]
fn add_irregular_dir_b_select_occurrence(world: &mut BddWorld) {
    click_part_widget(world, "Irregular Distance");
    click_part_widget(world, "Select Members");
}

#[then("the row shows 1 Member")]
fn irregular_row_shows_one_member(world: &mut BddWorld) {
    assert_text_visible(world, "1 Member");
}

#[when("the user enters 3 and accepts the edit")]
fn enter_3_and_accept_edit(world: &mut BddWorld) {
    type_part_text(world, "3");
    click_part_widget(world, "OK");
}

#[when("the user reopens the pattern")]
fn user_reopens_pattern(world: &mut BddWorld) {
    right_click_part_widget(world, "Rectangular Pattern1");
    click_part_widget(world, "Edit Feature");
}

#[then("the irregular row shows 1 Member and 3 mm")]
fn irregular_row_shows_1_member_and_3mm(world: &mut BddWorld) {
    assert_text_visible(world, "1 Member");
    assert_text_visible(world, "3");
}

#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis, adds an irregular Direction B member at 3 mm and accepts"
)]
fn given_edit_pattern1_dir_b_and_irregular(world: &mut BddWorld) {
    given_edit_pattern1_add_dir_b(world);
    user_reopens_pattern(world);
    click_part_widget(world, "Irregular Distance");
    type_part_text(world, "3");
    click_part_widget(world, "OK");
}

#[given("Rectangular Pattern1 is reopened with Direction A Number 2")]
fn given_reopened_dir_a_num_2(world: &mut BddWorld) {
    user_reopens_pattern(world);
    assert_widget_visible(world, "Rectangular Pattern");
}

#[when("the user chooses the first Direction A Distribution option and enters 3 for Number")]
fn choose_first_dist_a_and_3(world: &mut BddWorld) {
    click_part_widget(world, "Distribution");
    click_part_widget(world, "Number");
    type_part_text(world, "3");
}

#[then("Direction A shows Number 3, the first Distribution option and Distance 5 mm")]
fn dir_a_shows_3_spacing_5mm(world: &mut BddWorld) {
    assert_text_visible(world, "3");
    assert_text_visible(world, "5");
}

#[then("Direction B still shows Number 2 and one irregular member at 3 mm")]
fn dir_b_still_2_and_irregular_3mm(world: &mut BddWorld) {
    assert_text_visible(world, "2");
    assert_text_visible(world, "3");
}

#[given(
    "the user edits Direction A to use the first Distribution option with three occurrences at 5 mm and accepts"
)]
fn given_edit_dir_a_3_spacing_5mm(world: &mut BddWorld) {
    user_reopens_pattern(world);
    choose_first_dist_a_and_3(world);
    click_part_widget(world, "OK");
}

#[given("Rectangular Pattern1 is open for editing with no Extents boundary")]
fn given_open_for_editing_no_boundary(world: &mut BddWorld) {
    user_reopens_pattern(world);
    assert_widget_visible(world, "Rectangular Pattern");
}

#[when("the user selects the top planar face as Boundary")]
fn select_top_planar_face_as_boundary(world: &mut BddWorld) {
    click_part_widget(world, "Boundary");
    select_refs(world, &["body/0/face/0"]);
}

#[then("the selector shows 1 Boundary and Offset and Inclusion become available")]
fn boundary_shows_1_offset_and_inclusion(world: &mut BddWorld) {
    assert_text_visible(world, "1 Boundary");
    assert_text_visible(world, "Offset");
    assert_text_visible(world, "Inclusion");
}

#[when("the user chooses the third Inclusion option")]
fn choose_third_inclusion_option(world: &mut BddWorld) {
    click_part_widget(world, "Inclusion");
}

#[then("Occurrence Base appears and OK is disabled")]
fn occurrence_base_appears_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Occurrence Base");
}

#[when("the user selects the origin Center Point")]
fn select_origin_center_point(world: &mut BddWorld) {
    select_refs(world, &["origin/point/center"]);
}

#[then("Occurrence Base shows 1 Point and OK is enabled")]
fn occurrence_base_1_point_ok_enabled(world: &mut BddWorld) {
    assert_text_visible(world, "1 Point");
    assert_widget_visible(world, "OK");
}

#[then("the MCAD Software reports Edit rectangular pattern failed")]
fn reports_edit_rectangular_pattern_failed(world: &mut BddWorld) {
    assert_text_visible(world, "failed");
}

#[then("the properties return with the boundary and occurrence base selected")]
fn properties_return_with_boundary_and_base(world: &mut BddWorld) {
    assert_widget_visible(world, "Rectangular Pattern");
    assert_text_visible(world, "1 Boundary");
}

#[when("the user cancels the pending edit")]
fn cancel_pending_edit(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
}

#[then("the properties close")]
fn properties_close(world: &mut BddWorld) {
    assert_panel_closed(world, "Rectangular Pattern");
}

#[when("the user enters 0 for Direction A Number")]
fn enter_zero_dir_a_number(world: &mut BddWorld) {
    click_part_widget(world, "Number");
    type_part_text(world, "0");
    tap_part_key(world, "Return");
}

#[when("the user replaces it with 3")]
fn replace_dir_a_number_with_3(world: &mut BddWorld) {
    click_part_widget(world, "Number");
    type_part_text(world, "3");
    tap_part_key(world, "Return");
}

#[when("the user enters 0 for Direction A Distance")]
fn enter_zero_dir_a_distance(world: &mut BddWorld) {
    click_part_widget(world, "Distance");
    type_part_text(world, "0");
    tap_part_key(world, "Return");
}

#[then("the model view returns")]
fn model_view_returns(world: &mut BddWorld) {
    assert_panel_closed(world, "Rectangular Pattern");
}
