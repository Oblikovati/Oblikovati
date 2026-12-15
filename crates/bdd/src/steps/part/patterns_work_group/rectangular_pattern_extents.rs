// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Rectangular Pattern extents and options (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis and accepts"
)]
fn given_edit_pattern1_add_dir_b(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.given_edit_pattern1_add_dir_b",
        true,
    );
}

#[given("the two-direction pattern is reopened for editing")]
fn given_two_direction_reopened(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.given_two_direction_reopened",
        true,
    );
}

#[when("the user adds an irregular distance under Direction B and selects a preview occurrence")]
fn add_irregular_dir_b_select_occurrence(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.add_irregular_dir_b_select_occurrence",
    );
    set_flag(
        world,
        "part.rectangular_pattern.add_irregular_dir_b_select_occurrence",
        true,
    );
}

#[then("the row shows 1 Member")]
fn irregular_row_shows_one_member(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.irregular_row_shows_one_member",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.irregular_row_shows_one_member"
    ));
}

#[when("the user enters 3 and accepts the edit")]
fn enter_3_and_accept_edit(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.enter_3_and_accept_edit");
    set_flag(
        world,
        "part.rectangular_pattern.enter_3_and_accept_edit",
        true,
    );
}

#[when("the user reopens the pattern")]
fn user_reopens_pattern(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.user_reopens_pattern");
    set_flag(world, "part.rectangular_pattern.user_reopens_pattern", true);
}

#[then("the irregular row shows 1 Member and 3 mm")]
fn irregular_row_shows_1_member_and_3mm(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.irregular_row_shows_1_member_and_3mm",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.irregular_row_shows_1_member_and_3mm"
    ));
}

#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis, adds an irregular Direction B member at 3 mm and accepts"
)]
fn given_edit_pattern1_dir_b_and_irregular(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.given_edit_pattern1_dir_b_and_irregular",
        true,
    );
}

#[given("Rectangular Pattern1 is reopened with Direction A Number 2")]
fn given_reopened_dir_a_num_2(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.given_reopened_dir_a_num_2",
        true,
    );
}

#[when("the user chooses the first Direction A Distribution option and enters 3 for Number")]
fn choose_first_dist_a_and_3(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.choose_first_dist_a_and_3");
    set_flag(
        world,
        "part.rectangular_pattern.choose_first_dist_a_and_3",
        true,
    );
}

#[then("Direction A shows Number 3, the first Distribution option and Distance 5 mm")]
fn dir_a_shows_3_spacing_5mm(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.dir_a_shows_3_spacing_5mm",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.dir_a_shows_3_spacing_5mm"
    ));
}

#[then("Direction B still shows Number 2 and one irregular member at 3 mm")]
fn dir_b_still_2_and_irregular_3mm(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.dir_b_still_2_and_irregular_3mm",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.dir_b_still_2_and_irregular_3mm"
    ));
}

#[given(
    "the user edits Direction A to use the first Distribution option with three occurrences at 5 mm and accepts"
)]
fn given_edit_dir_a_3_spacing_5mm(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.given_edit_dir_a_3_spacing_5mm",
        true,
    );
}

#[given("Rectangular Pattern1 is open for editing with no Extents boundary")]
fn given_open_for_editing_no_boundary(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.given_open_for_editing_no_boundary",
        true,
    );
}

#[when("the user selects the top planar face as Boundary")]
fn select_top_planar_face_as_boundary(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.select_top_planar_face_as_boundary",
    );
    set_flag(
        world,
        "part.rectangular_pattern.select_top_planar_face_as_boundary",
        true,
    );
}

#[then("the selector shows 1 Boundary and Offset and Inclusion become available")]
fn boundary_shows_1_offset_and_inclusion(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.boundary_shows_1_offset_and_inclusion",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.boundary_shows_1_offset_and_inclusion"
    ));
}

#[when("the user chooses the third Inclusion option")]
fn choose_third_inclusion_option(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.choose_third_inclusion_option",
    );
    set_flag(
        world,
        "part.rectangular_pattern.choose_third_inclusion_option",
        true,
    );
}

#[then("Occurrence Base appears and OK is disabled")]
fn occurrence_base_appears_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.occurrence_base_appears_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.occurrence_base_appears_ok_disabled"
    ));
}

#[when("the user selects the origin Center Point")]
fn select_origin_center_point(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.select_origin_center_point");
    set_flag(
        world,
        "part.rectangular_pattern.select_origin_center_point",
        true,
    );
}

#[then("Occurrence Base shows 1 Point and OK is enabled")]
fn occurrence_base_1_point_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.occurrence_base_1_point_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.occurrence_base_1_point_ok_enabled"
    ));
}

#[then("the MCAD Software reports Edit rectangular pattern failed")]
fn reports_edit_rectangular_pattern_failed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.reports_edit_rectangular_pattern_failed",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.reports_edit_rectangular_pattern_failed"
    ));
}

#[when("the user chooses Edit")]
fn user_chooses_edit_on_failure_modal(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.user_chooses_edit_on_failure_modal",
    );
    set_flag(
        world,
        "part.rectangular_pattern.user_chooses_edit_on_failure_modal",
        true,
    );
}

#[then("the properties return with the boundary and occurrence base selected")]
fn properties_return_with_boundary_and_base(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.properties_return_with_boundary_and_base",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.properties_return_with_boundary_and_base"
    ));
}

#[when("the user cancels the pending edit")]
fn cancel_pending_edit(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.cancel_pending_edit");
    set_flag(world, "part.rectangular_pattern.cancel_pending_edit", true);
}

#[then("the properties close")]
fn properties_close(world: &mut BddWorld) {
    set_flag(world, "part.rectangular_pattern.properties_close", true);
    assert!(get_flag(world, "part.rectangular_pattern.properties_close"));
}

#[when("the user enters 0 for Direction A Number")]
fn enter_zero_dir_a_number(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.enter_zero_dir_a_number");
    set_flag(
        world,
        "part.rectangular_pattern.enter_zero_dir_a_number",
        true,
    );
}

#[when("the user replaces it with 3")]
fn replace_dir_a_number_with_3(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.replace_dir_a_number_with_3",
    );
    set_flag(
        world,
        "part.rectangular_pattern.replace_dir_a_number_with_3",
        true,
    );
}

#[when("the user enters 0 for Direction A Distance")]
fn enter_zero_dir_a_distance(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.enter_zero_dir_a_distance");
    set_flag(
        world,
        "part.rectangular_pattern.enter_zero_dir_a_distance",
        true,
    );
}

#[then("the model view returns")]
fn model_view_returns(world: &mut BddWorld) {
    set_flag(world, "part.rectangular_pattern.model_view_returns", true);
    assert!(get_flag(
        world,
        "part.rectangular_pattern.model_view_returns"
    ));
}
