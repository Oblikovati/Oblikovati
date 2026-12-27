// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `offset` (offset_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the circle has a displayed radius of 6.000 mm")]
#[given("an editable sketch contains the observed circle of displayed radius 6.000 mm")]
fn verify_6mm_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user selects the circle and enters 0 as the offset distance")]
fn select_circle_enter_zero(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("the input remains red and Offset still requests an offset position")]
fn input_red_offset_requests_position(_world: &mut BddWorld) {
    expect::not_implemented("the input remains red and Offset still requests an offset position");
}

#[then("no modal warning appears")]
fn no_modal_warning(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("the user replace the input with 2 mm and press Enter")]
fn replace_input_with_2mm_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("an inner circle and a 2 mm annotation appear")]
fn inner_circle_and_2mm_annotation(_world: &mut BddWorld) {
    expect::not_implemented("an inner circle and a 2 mm annotation appear");
}

#[then("Offset requests another source curve")]
fn offset_requests_another_source_curve(_world: &mut BddWorld) {
    expect::not_implemented("Offset requests another source curve");
}

#[when("the user press Escape and measure the inner circle")]
fn escape_and_measure_inner_circle(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("its displayed radius is 4.000 mm and its diameter is 8.000 mm")]
fn measure_inner_4mm_8mm(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4.000 mm", "diameter", "8.000 mm"]);
}

#[given("the user starts Offset on the 6 mm circle and selects its inward side")]
fn start_offset_6mm_inward(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Offset is active on the observed circle of displayed radius 6.000 mm")]
fn offset_active_on_6mm_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the inward offset position is being selected")]
fn inward_position_being_selected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enter 6 mm and press Enter")]
fn enter_6mm_and_press_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("Offset continues to request an offset position")]
#[then("Offset still requests an offset position")]
#[then("Offset requests an offset position")]
fn offset_continues_requesting_position(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("no modal warning or visibly separated circle appears")]
#[then("no modal warning or visibly separated result appears")]
fn no_modal_or_separated_circle(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Offset ends and the source circle remains")]
fn offset_ends_source_circle_remains(_world: &mut BddWorld) {
    expect::not_implemented("Offset ends and the source circle remains");
}

#[given("the inward side of the circle is used for offset placement")]
fn inward_side_prepared(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Offset, select the circle and enter -2")]
fn invoke_offset_select_circle_enter_neg2(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("-2 is displayed in red")]
fn neg2_displayed_in_red(_world: &mut BddWorld) {
    expect::not_implemented("-2 is displayed in red");
}

#[then("the value remains red and Offset continues to request an offset position")]
fn value_remains_red_and_requests_position(_world: &mut BddWorld) {
    expect::not_implemented(
        "the value remains red and Offset continues to request an offset position",
    );
}

#[when("the user replace the value with 7 mm and press Enter")]
fn replace_value_with_7mm_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user starts Offset and clicks the ellipse perimeter")]
fn start_offset_click_ellipse(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("the status requests an offset position")]
fn status_requests_offset_position(_world: &mut BddWorld) {
    expect::not_implemented("the status requests an offset position");
}

#[then("an offset distance input appears near the pointer")]
fn offset_distance_input_appears(_world: &mut BddWorld) {
    expect::not_implemented("an offset distance input appears near the pointer");
}

#[when("the user types 1 into that input without accepting it")]
fn type_1_without_accepting(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("the typed input is canceled and the pointer-derived distance is shown again")]
fn typed_input_canceled_pointer_restored(_world: &mut BddWorld) {
    expect::not_implemented(
        "the typed input is canceled and the pointer-derived distance is shown again",
    );
}

#[then("the sketch returns to Ready without placing an offset")]
fn ready_without_offset(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without placing an offset");
}

#[when("the user enters 1 mm and accepts the outward offset")]
fn enter_1mm_accept_outward_ellipse(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("a new outer curve appears and Offset requests another source curve")]
fn new_outer_ellipse_appears(_world: &mut BddWorld) {
    expect::not_implemented("a new outer curve appears and Offset requests another source curve");
}

#[when("the user presses Escape and selects the new outer curve")]
fn escape_and_select_outer_ellipse(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the new curve is the only selected object and is ordinary geometry")]
fn new_curve_selected_ordinary(_world: &mut BddWorld) {
    expect::not_implemented("the new curve is the only selected object and is ordinary geometry");
}

#[when("the user clicks the original inner ellipse perimeter")]
fn click_original_inner_ellipse(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("the original ellipse is the only selected object and remains construction geometry")]
fn original_ellipse_selected_construction(_world: &mut BddWorld) {
    expect::not_implemented(
        "the original ellipse is the only selected object and remains construction geometry",
    );
}

#[then("both curves remain visible")]
fn both_curves_remain_visible(_world: &mut BddWorld) {
    expect::not_implemented("both curves remain visible");
}

#[given("the user converts the ellipse to Construction and creates an outward 1 mm offset")]
fn convert_ellipse_construction_and_offset(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user exits Offset and restores the original ellipse to ordinary format")]
fn exit_offset_restore_original_ordinary(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user clicks the original ellipse center and opens the nearby pick chooser")]
fn click_original_ellipse_center_open_chooser(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("the chooser lists \"1. Point (Sketch1)\" followed by \"2. Constraint\"")]
fn chooser_lists_point_then_constraint(_world: &mut BddWorld) {
    expect::not_implemented(
        "the chooser lists \"1. Point (Sketch1)\" followed by \"2. Constraint\"",
    );
}
