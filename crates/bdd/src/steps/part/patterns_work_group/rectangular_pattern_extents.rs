// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Rectangular Pattern (irregular, distribution, extents, validation) (#4305).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::{
                pattern_panel::{self, OCCURRENCE_BASE},
                rectangular_pattern::{
                    MEMBER_DISTANCE, PANEL, PATTERN, direction_b_shows_two,
                    given_pattern1_open_for_editing, look_at_the_source, set_direction_b_x_2_5mm,
                },
            },
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const NUMBER_A: &str = "Direction 1 Count";
const DISTANCE_A: &str = "Direction 1 Spacing";
const DISTRIBUTION_A: &str = "Direction 1 Distribution";
/// A selection field that takes one item, and has it.
const ONE: &str = "1/1";

fn accept(world: &mut BddWorld) {
    panel::accept(world, PANEL.title);
    panel::healthy(world, PATTERN);
}

#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis and accepts"
)]
fn given_edit_pattern1_add_dir_b(world: &mut BddWorld) {
    given_pattern1_open_for_editing(world);
    set_direction_b_x_2_5mm(world);
    accept(world);
}

#[given("the two-direction pattern is reopened for editing")]
#[given("Rectangular Pattern1 is open for editing with no Extents boundary")]
#[when("the user reopens the pattern")]
fn user_reopens_pattern(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    if nodes.iter().any(|n| n.name == "Sketch Driven Pattern1") {
        panel::reopen(world, "Sketch Driven Pattern1", "Sketch Driven Pattern");
    } else {
        given_pattern1_open_for_editing(world);
    }
}

#[when("the user adds an irregular distance under Direction B and selects a preview occurrence")]
fn add_irregular_dir_b_select_occurrence(world: &mut BddWorld) {
    look_at_the_source(world);
    pattern_panel::add_irregular(world, "Irregular Distance 2", MEMBER_DISTANCE);
    // Direction B is the X axis, and the seed has the highest place along Y.
    let discs = pattern_panel::raised_discs(world);
    let place = |disc: &_| {
        let [x, y, _] = pattern_panel::disc_middle(world, disc);
        x + y
    };
    let next = discs.iter().max_by(|a, b| place(a).total_cmp(&place(b)));
    pattern_panel::select_member(world, next.expect("four raised discs"));
}

#[then("the row shows 1 Member")]
fn irregular_row_shows_one_member(world: &mut BddWorld) {
    pattern_panel::one_member(world, MEMBER_DISTANCE, "5 mm");
}

#[when("the user enters 3 and accepts the edit")]
fn enter_3_and_accept_edit(world: &mut BddWorld) {
    panel::enter(world, MEMBER_DISTANCE, "3 mm");
    accept(world);
}

#[then("the irregular row shows 1 Member and 3 mm")]
fn irregular_row_shows_1_member_and_3mm(world: &mut BddWorld) {
    pattern_panel::one_member(world, MEMBER_DISTANCE, "3 mm");
}

#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis, adds an irregular Direction B member at 3 mm and accepts"
)]
fn given_edit_pattern1_dir_b_and_irregular(world: &mut BddWorld) {
    given_edit_pattern1_add_dir_b(world);
    user_reopens_pattern(world);
    add_irregular_dir_b_select_occurrence(world);
    enter_3_and_accept_edit(world);
}

#[given("Rectangular Pattern1 is reopened with Direction A Number 2")]
fn given_reopened_dir_a_num_2(world: &mut BddWorld) {
    user_reopens_pattern(world);
    panel::field_holds(world, NUMBER_A, "2");
}

#[when("the user chooses the first Direction A Distribution option and enters 3 for Number")]
fn choose_first_dist_a_and_3(world: &mut BddWorld) {
    look_at_the_source(world);
    pattern_panel::remember_preview(world);
    panel::choose(world, DISTRIBUTION_A, "Spacing");
    panel::enter(world, NUMBER_A, "3");
}

#[then("Direction A shows Number 3, the first Distribution option and Distance 5 mm")]
fn dir_a_shows_3_spacing_5mm(world: &mut BddWorld) {
    panel::field_holds(world, NUMBER_A, "3");
    panel::field_holds(world, DISTRIBUTION_A, "Spacing");
    panel::field_holds(world, DISTANCE_A, "5 mm");
}

#[then("Direction B still shows Number 2 and one irregular member at 3 mm")]
fn dir_b_still_2_and_irregular_3mm(world: &mut BddWorld) {
    direction_b_shows_two(world);
    irregular_row_shows_1_member_and_3mm(world);
}

#[given(
    "the user edits Direction A to use the first Distribution option with three occurrences at 5 mm and accepts"
)]
fn given_edit_dir_a_3_spacing_5mm(world: &mut BddWorld) {
    user_reopens_pattern(world);
    choose_first_dist_a_and_3(world);
    accept(world);
}

#[when("the user selects the top planar face as Boundary")]
fn select_top_planar_face_as_boundary(world: &mut BddWorld) {
    pattern_panel::select_boundary_with_discs(world);
}

#[then("the selector shows 1 Boundary and Offset and Inclusion become available")]
fn boundary_shows_1_offset_and_inclusion(world: &mut BddWorld) {
    panel::field_holds(world, "Boundary", ONE);
    pattern_panel::extents_shown(world);
}

#[when("the user chooses the third Inclusion option")]
fn choose_third_inclusion_option(world: &mut BddWorld) {
    pattern_panel::by_occurrence_base(world);
}

#[then("Occurrence Base appears and OK is disabled")]
fn occurrence_base_appears_ok_disabled(world: &mut BddWorld) {
    pattern_panel::needs_occurrence_base(world);
}

#[when("the user selects the origin Center Point")]
fn select_origin_center_point(world: &mut BddWorld) {
    panel::pick_row(world, OCCURRENCE_BASE, "Center Point");
}

#[then("Occurrence Base shows 1 Point and OK is enabled")]
fn occurrence_base_1_point_ok_enabled(world: &mut BddWorld) {
    panel::field_holds(world, OCCURRENCE_BASE, ONE);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the MCAD Software reports Edit rectangular pattern failed")]
fn reports_edit_rectangular_pattern_failed(world: &mut BddWorld) {
    PANEL.edit_failed(world);
}

#[then("the properties return with the boundary and occurrence base selected")]
fn properties_return_with_boundary_and_base(world: &mut BddWorld) {
    panel::field_holds(world, "Boundary", ONE);
    panel::field_holds(world, OCCURRENCE_BASE, ONE);
}

#[when("the user cancels the pending edit")]
fn cancel_pending_edit(world: &mut BddWorld) {
    panel::cancel(world, PANEL.title);
}

#[then("the properties close")]
#[then("the model view returns")]
fn properties_close(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::solid_visible(world);
}

#[when("the user enters 0 for Direction A Number")]
fn enter_zero_dir_a_number(world: &mut BddWorld) {
    panel::enter(world, NUMBER_A, "0");
}

#[when("the user replaces it with 3")]
fn replace_dir_a_number_with_3(world: &mut BddWorld) {
    panel::enter(world, NUMBER_A, "3");
}

#[when("the user enters 0 for Direction A Distance")]
fn enter_zero_dir_a_distance(world: &mut BddWorld) {
    panel::enter(world, DISTANCE_A, "0 mm");
}
