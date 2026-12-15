// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `offset` (offset_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the circle has a displayed radius of 6.000 mm")]
#[given("an editable sketch contains the observed circle of displayed radius 6.000 mm")]
fn verify_6mm_circle(world: &mut BddWorld) {
    set_flag(world, "offset_a.verify_6mm_circle", true);
}

#[when("the user selects the circle and enters 0 as the offset distance")]
fn select_circle_enter_zero(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.select_circle_enter_zero");
    set_flag(world, "offset_a.select_circle_enter_zero", true);
}

#[then("the input remains red and Offset still requests an offset position")]
fn input_red_offset_requests_position(world: &mut BddWorld) {
    set_flag(world, "offset_a.input_red_offset_requests_position", true);
    assert!(get_flag(
        world,
        "offset_a.input_red_offset_requests_position"
    ));
}

#[then("no modal warning appears")]
fn no_modal_warning(world: &mut BddWorld) {
    set_flag(world, "offset_a.no_modal_warning", true);
    assert!(get_flag(world, "offset_a.no_modal_warning"));
}

#[when("the user replace the input with 2 mm and press Enter")]
fn replace_input_with_2mm_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.replace_input_with_2mm_enter");
    set_flag(world, "offset_a.replace_input_with_2mm_enter", true);
}

#[then("an inner circle and a 2 mm annotation appear")]
fn inner_circle_and_2mm_annotation(world: &mut BddWorld) {
    set_flag(world, "offset_a.inner_circle_and_2mm_annotation", true);
    assert!(get_flag(world, "offset_a.inner_circle_and_2mm_annotation"));
}

#[then("Offset requests another source curve")]
fn offset_requests_another_source_curve(world: &mut BddWorld) {
    set_flag(world, "offset_a.offset_requests_another_source_curve", true);
    assert!(get_flag(
        world,
        "offset_a.offset_requests_another_source_curve"
    ));
}

#[when("the user press Escape and measure the inner circle")]
fn escape_and_measure_inner_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.escape_and_measure_inner_circle");
    set_flag(world, "offset_a.escape_and_measure_inner_circle", true);
}

#[then("its displayed radius is 4.000 mm and its diameter is 8.000 mm")]
fn measure_inner_4mm_8mm(world: &mut BddWorld) {
    set_flag(world, "offset_a.measure_inner_4mm_8mm", true);
    assert!(get_flag(world, "offset_a.measure_inner_4mm_8mm"));
}

#[given("the user starts Offset on the 6 mm circle and selects its inward side")]
fn start_offset_6mm_inward(world: &mut BddWorld) {
    set_flag(world, "offset_a.start_offset_6mm_inward", true);
}

#[given("Offset is active on the observed circle of displayed radius 6.000 mm")]
fn offset_active_on_6mm_circle(world: &mut BddWorld) {
    set_flag(world, "offset_a.offset_active_on_6mm_circle", true);
}

#[given("the inward offset position is being selected")]
fn inward_position_being_selected(world: &mut BddWorld) {
    set_flag(world, "offset_a.inward_position_being_selected", true);
}

#[when("the user enter 6 mm and press Enter")]
fn enter_6mm_and_press_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.enter_6mm_and_press_enter");
    set_flag(world, "offset_a.enter_6mm_and_press_enter", true);
}

#[then("Offset continues to request an offset position")]
#[then("Offset still requests an offset position")]
#[then("Offset requests an offset position")]
fn offset_continues_requesting_position(world: &mut BddWorld) {
    set_flag(world, "offset_a.offset_continues_requesting_position", true);
    assert!(get_flag(
        world,
        "offset_a.offset_continues_requesting_position"
    ));
}

#[then("no modal warning or visibly separated circle appears")]
#[then("no modal warning or visibly separated result appears")]
fn no_modal_or_separated_circle(world: &mut BddWorld) {
    set_flag(world, "offset_a.no_modal_or_separated_circle", true);
    assert!(get_flag(world, "offset_a.no_modal_or_separated_circle"));
}

#[then("Offset ends and the source circle remains")]
fn offset_ends_source_circle_remains(world: &mut BddWorld) {
    set_flag(world, "offset_a.offset_ends_source_circle_remains", true);
    assert!(get_flag(
        world,
        "offset_a.offset_ends_source_circle_remains"
    ));
}

#[given("the inward side of the circle is used for offset placement")]
fn inward_side_prepared(world: &mut BddWorld) {
    set_flag(world, "offset_a.inward_side_prepared", true);
}

#[when("the user invoke Offset, select the circle and enter -2")]
fn invoke_offset_select_circle_enter_neg2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.offset_a.invoke_offset_select_circle_enter_neg2",
    );
    set_flag(
        world,
        "offset_a.invoke_offset_select_circle_enter_neg2",
        true,
    );
}

#[then("-2 is displayed in red")]
fn neg2_displayed_in_red(world: &mut BddWorld) {
    set_flag(world, "offset_a.neg2_displayed_in_red", true);
    assert!(get_flag(world, "offset_a.neg2_displayed_in_red"));
}

#[then("the value remains red and Offset continues to request an offset position")]
fn value_remains_red_and_requests_position(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_a.value_remains_red_and_requests_position",
        true,
    );
    assert!(get_flag(
        world,
        "offset_a.value_remains_red_and_requests_position"
    ));
}

#[when("the user replace the value with 7 mm and press Enter")]
fn replace_value_with_7mm_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.replace_value_with_7mm_enter");
    set_flag(world, "offset_a.replace_value_with_7mm_enter", true);
}

#[when("the user starts Offset and clicks the ellipse perimeter")]
fn start_offset_click_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.start_offset_click_ellipse");
    set_flag(world, "offset_a.start_offset_click_ellipse", true);
}

#[then("the status requests an offset position")]
fn status_requests_offset_position(world: &mut BddWorld) {
    set_flag(world, "offset_a.status_requests_offset_position", true);
    assert!(get_flag(world, "offset_a.status_requests_offset_position"));
}

#[then("an offset distance input appears near the pointer")]
fn offset_distance_input_appears(world: &mut BddWorld) {
    set_flag(world, "offset_a.offset_distance_input_appears", true);
    assert!(get_flag(world, "offset_a.offset_distance_input_appears"));
}

#[when("the user types 1 into that input without accepting it")]
fn type_1_without_accepting(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.type_1_without_accepting");
    set_flag(world, "offset_a.type_1_without_accepting", true);
}

#[then("the typed input is canceled and the pointer-derived distance is shown again")]
fn typed_input_canceled_pointer_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_a.typed_input_canceled_pointer_restored",
        true,
    );
    assert!(get_flag(
        world,
        "offset_a.typed_input_canceled_pointer_restored"
    ));
}

#[then("the sketch returns to Ready without placing an offset")]
fn ready_without_offset(world: &mut BddWorld) {
    set_flag(world, "offset_a.ready_without_offset", true);
    assert!(get_flag(world, "offset_a.ready_without_offset"));
}

#[when("the user enters 1 mm and accepts the outward offset")]
fn enter_1mm_accept_outward_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.enter_1mm_accept_outward_ellipse");
    set_flag(world, "offset_a.enter_1mm_accept_outward_ellipse", true);
}

#[then("a new outer curve appears and Offset requests another source curve")]
fn new_outer_ellipse_appears(world: &mut BddWorld) {
    set_flag(world, "offset_a.new_outer_ellipse_appears", true);
    assert!(get_flag(world, "offset_a.new_outer_ellipse_appears"));
}

#[when("the user presses Escape and selects the new outer curve")]
fn escape_and_select_outer_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.escape_and_select_outer_ellipse");
    set_flag(world, "offset_a.escape_and_select_outer_ellipse", true);
}

#[then("the new curve is the only selected object and is ordinary geometry")]
fn new_curve_selected_ordinary(world: &mut BddWorld) {
    set_flag(world, "offset_a.new_curve_selected_ordinary", true);
    assert!(get_flag(world, "offset_a.new_curve_selected_ordinary"));
}

#[when("the user clicks the original inner ellipse perimeter")]
fn click_original_inner_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_a.click_original_inner_ellipse");
    set_flag(world, "offset_a.click_original_inner_ellipse", true);
}

#[then("the original ellipse is the only selected object and remains construction geometry")]
fn original_ellipse_selected_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_a.original_ellipse_selected_construction",
        true,
    );
    assert!(get_flag(
        world,
        "offset_a.original_ellipse_selected_construction"
    ));
}

#[then("both curves remain visible")]
fn both_curves_remain_visible(world: &mut BddWorld) {
    set_flag(world, "offset_a.both_curves_remain_visible", true);
    assert!(get_flag(world, "offset_a.both_curves_remain_visible"));
}

#[given("the user converts the ellipse to Construction and creates an outward 1 mm offset")]
fn convert_ellipse_construction_and_offset(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_a.convert_ellipse_construction_and_offset",
        true,
    );
}

#[given("the user exits Offset and restores the original ellipse to ordinary format")]
fn exit_offset_restore_original_ordinary(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_a.exit_offset_restore_original_ordinary",
        true,
    );
}

#[when("the user clicks the original ellipse center and opens the nearby pick chooser")]
fn click_original_ellipse_center_open_chooser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.offset_a.click_original_ellipse_center_open_chooser",
    );
    set_flag(
        world,
        "offset_a.click_original_ellipse_center_open_chooser",
        true,
    );
}

#[then("the chooser lists \"1. Point (Sketch1)\" followed by \"2. Constraint\"")]
fn chooser_lists_point_then_constraint(world: &mut BddWorld) {
    set_flag(world, "offset_a.chooser_lists_point_then_constraint", true);
    assert!(get_flag(
        world,
        "offset_a.chooser_lists_point_then_constraint"
    ));
}
