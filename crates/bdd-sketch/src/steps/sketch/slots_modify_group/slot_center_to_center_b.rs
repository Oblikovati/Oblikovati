// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the command Center to Center Slot in the live window: the typed sizes (#4430).

use super::{
    super::{
        measure_tool, pick,
        primitives_group::{rect_measure, rect_tool},
    },
    slot_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Measure closes and the slot remains")]
fn measure_closes_and_slot_remains(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
    slot_tool::is_drawn(world);
}

#[given("Sketch1 is empty")]
fn sketch1_is_empty(world: &mut BddWorld) {
    slot_tool::is_empty(world);
}

#[when("the user chooses Center to Center Slot and click the origin")]
fn chooses_center_to_center_slot_and_click(world: &mut BddWorld) {
    slot_tool::start(world);
    slot_tool::click_origin(world);
}

#[when("the user enters length 10, press Tab, enter angle 0, and press Return")]
fn enters_length_10_press_tab_enter_angle(world: &mut BddWorld) {
    rect_tool::keys(world, &["10", "Tab", "0", "Return"]);
}

#[when("the user enters width 4 and press Return, then Escape")]
fn enters_width_4_and_press_return_then(world: &mut BddWorld) {
    rect_tool::keys(world, &["4", "Return"]);
    slot_tool::asks_for_start(world);
    slot_tool::leave(world);
}

#[when("the user enters width 4 and press Return")]
fn enters_width_4_and_press_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["4", "Return"]);
}

#[when("the user enters longitudinal length 10 and angle 0 using separate key presses")]
fn enters_longitudinal_length_10_and_angle_0(world: &mut BddWorld) {
    rect_tool::keys(world, &["1", "0", "Tab", "0", "Return"]);
}

#[then("the committed profile is visible and the status reads Fully Constrained")]
fn committed_profile_is_visible_and_status_reads(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    expect::text_shown(world, &["Fully Constrained"]);
}

#[then("the slot is vertical in the recorded Right view")]
fn slot_is_vertical_in_recorded_right_view(world: &mut BddWorld) {
    slot_tool::is_vertical_in_view(world);
}

#[when("the user measures both cap curves away from their midpoint snaps")]
#[when("the user opens Measure and select both cap Curves")]
#[when("the user opens Measure and selects both cap Curves")]
fn measures_both_cap_curves_away_from_their(world: &mut BddWorld) {
    slot_tool::measure_caps(world, 2);
}

#[then("both curves report radius 2 mm, diameter 4 mm, length 6.283 mm, and angle 180 degrees")]
fn both_curves_report_radius_2_mm_diameter(world: &mut BddWorld) {
    slot_tool::both_caps_report(
        world,
        &[
            "Radius 2.000 mm",
            "Diameter 4.000 mm",
            "Length 6.283 mm",
            "Angle 180.00 deg",
        ],
    );
}

#[then("their centers are (0, 0, 0) mm and (0, 10, 0) mm")]
fn their_centers_are_0_0_0_mm(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Point (0.000, 0.000, 0.000) mm",
            "Center Point (0.000, 10.000, 0.000) mm",
        ],
    );
}

#[then("Center Distance and Minimum Distance are 10 mm and Maximum Distance is 14 mm")]
fn center_distance_and_minimum_distance_are_10(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Distance 10.000 mm",
            "Minimum Distance 10.000 mm",
            "Maximum Distance 14.000 mm",
        ],
    );
}

#[given(
    "the user creates a Center to Center Slot at the origin with center spacing 10 mm, angle 0 degrees and width 4 mm"
)]
fn creates_a_center_to_center_slot_at(world: &mut BddWorld) {
    slot_tool::start(world);
    slot_tool::click_origin(world);
    rect_tool::keys(world, &["10", "Tab", "0", "Return", "4", "Return"]);
    slot_tool::asks_for_start(world);
}

#[given("the user exits the command and opens Measure on the isolated slot")]
fn exits_command_and_opens_measure_on_isolated(world: &mut BddWorld) {
    slot_tool::leave(world);
    pick::look_at_sketch(world);
    measure_tool::open(world);
}

#[when("the user clicks the lower cap at its middle point")]
fn clicks_lower_cap_at_its_middle_point(world: &mut BddWorld) {
    slot_tool::click_lower_cap_middle(world);
}

#[then("Selection 1 is Middle Point with position (0, -2, 0) mm")]
fn selection_1_is_middle_point_with_position(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Selection 1: Middle Point",
            "Point (0.000, -2.000, 0.000) mm",
        ],
    );
}

#[when("the user clicks empty canvas and then select the cap away from its middle point")]
fn clicks_empty_canvas_and_then_select_cap(world: &mut BddWorld) {
    rect_measure::clear_with_canvas(world);
    slot_tool::measure_caps(world, 1);
}

#[then("Selection 1 is Curve and its radius and diameter are displayed")]
fn selection_1_is_curve_and_its_radius(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Selection 1: Curve", "Radius 2.000 mm", "Diameter 4.000 mm"],
    );
}

#[when("the user enters 0 and press Return")]
fn enters_0_and_press_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("the zero expression appears red and Select end center point remains active")]
fn zero_expression_appears_red_and_select_end(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Length", "Select end center point");
}

#[then("no completed slot or modal warning appears")]
fn no_completed_slot_or_modal_warning_appears(world: &mut BddWorld) {
    slot_tool::no_warning_and_nothing_new(world);
}

#[then("the pointer preview returns while end-center selection remains active")]
fn pointer_preview_returns_while_end_center_selection(world: &mut BddWorld) {
    slot_tool::asks_for_end(world);
    slot_tool::length_follows_pointer(world);
}

#[given(
    "the user starts Center to Center Slot, selects a start center and clicks the same requested screen position again"
)]
fn starts_center_to_center_slot_selects_a(world: &mut BddWorld) {
    slot_tool::start(world);
    slot_tool::click_start(world);
    slot_tool::click_beside_start(world);
}

#[given("the repeated-screen-position click has advanced to Select point on slot")]
fn repeated_screen_position_click_has_advanced_to(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
}

#[then("the width expression remains red and Select point on slot remains active")]
fn width_expression_remains_red_and_select_point(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Width", "Select point on slot");
}
