// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the command Center to Center Slot in the live window, and its fixtures (#4430).

use super::{
    super::{measure_tool, primitives_group::rect_tool},
    common, slot_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:slot-center-to-center/[^`]+|ellipse/empty-yz)\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_fixture(world: &mut BddWorld, fixture: String, right: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[given(
    regex = r"^`(fixtures/cad/slot-center-to-center/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_readonly_slot_fixture(world: &mut BddWorld, fixture: String, right: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[when("the user selects Center to Center Slot and supply two centers and a width point")]
fn selects_center_to_center_slot_and_supply(world: &mut BddWorld) {
    slot_tool::draw(world);
}

#[then(
    "a closed-looking slot with straight sides, rounded caps and construction centerline remains"
)]
#[then("the slot and construction centerline are committed")]
fn a_closed_looking_slot_with_straight_sides(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
}

#[then("tangent and parallel glyphs are visible at commitment")]
fn tangent_and_parallel_glyphs_are_visible_at(world: &mut BddWorld) {
    slot_tool::glyphs_are_shown(world);
}

#[given("the user starts Center to Center Slot and selects two distinct centers")]
fn starts_center_to_center_slot_and_selects(world: &mut BddWorld) {
    slot_tool::start(world);
    slot_tool::click_start(world);
    slot_tool::click_end(world);
}

#[when("the user accepts the width")]
fn accepts_width(world: &mut BddWorld) {
    slot_tool::click_side(world);
}

#[then("the command returns to Select start center point")]
#[then("the prompt returns to Select start center point without a failure dialog")]
fn command_returns_to_select_start_center_point(world: &mut BddWorld) {
    slot_tool::asks_for_start(world);
}

#[then("the accepted profile remains and Ready is shown")]
fn accepted_profile_remains_and_ready_is_shown(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    expect::status(world, &["Ready"]);
}

#[when("the user starts Center to Center Slot and select its start center")]
fn starts_center_to_center_slot_and_select(world: &mut BddWorld) {
    slot_tool::start(world);
    slot_tool::click_start(world);
}

#[given("the user starts Center to Center Slot and selects its start center")]
#[given("the user starts Center to Center Slot and selects a start center")]
fn starts_center_to_center_slot_and_selects_2(world: &mut BddWorld) {
    slot_tool::start(world);
    slot_tool::click_start(world);
}

#[then("the prompt changes to Select end center point")]
fn prompt_changes_to_select_end_center_point(world: &mut BddWorld) {
    slot_tool::asks_for_end(world);
}

#[then("Ready returns without a retained slot or centerline")]
fn ready_returns_without_a_retained_slot_or(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    slot_tool::nothing_new(world);
}

#[then("the solver readout remains 186 dimensions needed")]
fn solver_readout_remains_186_dimensions_needed(world: &mut BddWorld) {
    slot_tool::needs(world, 186);
}

#[when("the user selects a distinct end center")]
fn selects_a_distinct_end_center(world: &mut BddWorld) {
    slot_tool::click_end(world);
}

#[then("the prompt changes to Select point on slot with one size field")]
fn prompt_changes_to_select_point_on_slot(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
}

#[then("the partial profile and centerline are discarded")]
fn partial_profile_and_centerline_are_discarded(world: &mut BddWorld) {
    slot_tool::nothing_new(world);
}

#[then("the baseline solver readout returns")]
fn baseline_solver_readout_returns(world: &mut BddWorld) {
    slot_tool::needs_as_before(world);
}

#[given("the user starts Center to Center Slot")]
fn starts_center_to_center_slot(world: &mut BddWorld) {
    slot_tool::start(world);
}

#[when("the user selects the start and end centers")]
fn selects_start_and_end_centers(world: &mut BddWorld) {
    slot_tool::click_start(world);
    slot_tool::click_end(world);
}

#[when("the user presses 3 and Enter in the point-on-slot field separately")]
fn presses_3_and_enter_in_point_on(world: &mut BddWorld) {
    rect_tool::keys(world, &["3", "Return"]);
}

#[when("the user presses Escape and Ctrl+Z")]
fn presses_escape_and_ctrl_z(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::undo_step(world);
}

#[then("the new slot disappears and the readout returns from 190 to 186")]
fn new_slot_disappears_and_readout_returns_from(world: &mut BddWorld) {
    slot_tool::nothing_new(world);
    slot_tool::needs(world, 186);
}

#[then("the slot and centerline return with readout 190")]
fn slot_and_centerline_return_with_readout_190(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    slot_tool::needs(world, 190);
}

#[given(
    "the user creates a Center to Center Slot with width 3 mm and exits the command in this session"
)]
fn creates_a_center_to_center_slot_with(world: &mut BddWorld) {
    slot_tool::draw_with_width(world, "3");
    slot_tool::leave(world);
}

#[given("the user undoes and redoes the creation")]
fn undoes_and_redoes_creation(world: &mut BddWorld) {
    rect_tool::undo_and_redo(world);
}

#[when("the user opens Measure and select the cap as a Curve away from point snaps")]
fn opens_measure_and_select_cap_as_a(world: &mut BddWorld) {
    slot_tool::measure_caps(world, 1);
}

#[then("its Radius is 1.500 mm and Diameter is 3.000 mm")]
fn its_radius_is_1_500_mm_and(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 1.500 mm", "Diameter 3.000 mm"]);
}

#[then("its arc Length is 4.712 mm and Angle is 180.00 degrees")]
fn its_arc_length_is_4_712_mm(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 4.712 mm", "Angle 180.00 deg"]);
}
