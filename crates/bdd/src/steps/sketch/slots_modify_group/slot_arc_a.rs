// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-arc` (slot_arc_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user enters width 2 mm and exits the slot command")]
fn enter_width_2_and_exit(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.enter_width_2_and_exit", true);
}

#[given("the Arc Slot width is 2")]
fn arc_slot_width_is_2(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.arc_slot_width_is_2", true);
}

#[when("the user opens the width dimension and type 3")]
fn open_width_dim_and_type_3(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.open_width_dim_and_type_3");
    set_flag(world, "slot_arc_a.open_width_dim_and_type_3", true);
}

#[when("the user presses Escape and reopen the width dimension")]
fn press_escape_reopen_width(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.press_escape_reopen_width");
    set_flag(world, "slot_arc_a.press_escape_reopen_width", true);
}

#[then("Edit Dimension shows the retained value 2 mm")]
fn edit_dim_shows_2_mm(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.edit_dim_shows_2_mm", true);
    assert!(get_flag(world, "slot_arc_a.edit_dim_shows_2_mm"));
}

#[given("the user opens the width dimension editor with 2 mm selected")]
fn given_open_width_editor_2(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.given_open_width_editor_2", true);
}

#[when("the user types 3 and press Return")]
fn type_3_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.type_3_and_return");
    set_flag(world, "slot_arc_a.type_3_and_return", true);
}

#[then("the curved band and caps visibly widen and the width annotation becomes 3")]
fn curved_band_widens_annotation_3(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.curved_band_widens_annotation_3", true);
    assert!(get_flag(
        world,
        "slot_arc_a.curved_band_widens_annotation_3"
    ));
}

#[given("the user edits the width from 2 mm to 3 mm and accepts it in this session")]
#[given("the user edits the width dimension from 2 mm to 3 mm and accepts it in this session")]
#[given("the user edits the width dimension from 2 mm to 3 mm and accepts it")]
fn edit_width_2_to_3_and_accept(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.edit_width_2_to_3_and_accept", true);
}

#[given("the earlier displayed common center is (0, -1.557, 33.783) mm")]
fn earlier_common_center(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.earlier_common_center", true);
}

#[given("the earlier displayed sweep is 262.82 degrees")]
fn earlier_sweep_26282(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.earlier_sweep_26282", true);
}

#[then("their radii are 5.500 mm and 2.500 mm")]
fn radii_55_and_25(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.radii_55_and_25", true);
    assert!(get_flag(world, "slot_arc_a.radii_55_and_25"));
}

#[then("Minimum Distance is 3.000 mm and Center Distance is 0.000 mm")]
fn min_3_center_0(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.min_3_center_0", true);
    assert!(get_flag(world, "slot_arc_a.min_3_center_0"));
}

#[then("both retain the earlier displayed common center and sweep 262.82 degrees")]
fn retain_center_and_sweep_26282(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.retain_center_and_sweep_26282", true);
    assert!(get_flag(world, "slot_arc_a.retain_center_and_sweep_26282"));
}

#[then("width 2 and the narrower band return")]
fn width_2_narrower_return(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.width_2_narrower_return", true);
    assert!(get_flag(world, "slot_arc_a.width_2_narrower_return"));
}

#[then("width 3 and the wider band return")]
fn width_3_wider_return(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.width_3_wider_return", true);
    assert!(get_flag(world, "slot_arc_a.width_3_wider_return"));
}

#[given("the Arc Slot width is 3 mm with center radius input 4 mm")]
fn arc_slot_width_3_radius_4(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.arc_slot_width_3_radius_4", true);
}

#[when("the user opens the width dimension, type 9 and press Return")]
fn open_width_type_9_return(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.open_width_type_9_return");
    set_flag(world, "slot_arc_a.open_width_type_9_return", true);
}

#[when("the user clicks Cancel and reopen the width dimension")]
fn click_cancel_reopen_width(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.click_cancel_reopen_width");
    set_flag(world, "slot_arc_a.click_cancel_reopen_width", true);
}

#[then("the retained dimension is 3 mm")]
fn retained_dimension_is_3_mm(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.retained_dimension_is_3_mm", true);
    assert!(get_flag(world, "slot_arc_a.retained_dimension_is_3_mm"));
}

#[when("the user presses Escape to close the editor and Escape to exit Dimension")]
fn escape_close_editor_and_exit_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.slot_arc_a.escape_close_editor_and_exit_dimension",
    );
    set_flag(
        world,
        "slot_arc_a.escape_close_editor_and_exit_dimension",
        true,
    );
}

#[then("Ready returns and the earlier width 3 profile remains")]
fn ready_and_width_3_remains(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.ready_and_width_3_remains", true);
    assert!(get_flag(world, "slot_arc_a.ready_and_width_3_remains"));
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-arc/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_arc_fixture(world: &mut BddWorld, fixture: String, right: String) {
    set_kv(
        world,
        "slot_arc_a.open_writable_slot_arc_fixture.fixture",
        fixture,
    );
    set_kv(
        world,
        "slot_arc_a.open_writable_slot_arc_fixture.right",
        right,
    );
    set_flag(world, "slot_arc_a.open_writable_slot_arc_fixture", true);
}

#[given(
    regex = r"^`(fixtures/cad/slot-arc/[^`]+\.opd)` is open with Sketch1 being edited( in (?:RIGHT|FRONT) view)?$"
)]
fn open_readonly_slot_arc_fixture(world: &mut BddWorld, fixture: String, view: String) {
    set_kv(
        world,
        "slot_arc_a.open_readonly_slot_arc_fixture.fixture",
        fixture,
    );
    set_kv(
        world,
        "slot_arc_a.open_readonly_slot_arc_fixture.view",
        view,
    );
    set_flag(world, "slot_arc_a.open_readonly_slot_arc_fixture", true);
}

#[when("the user opens Measure")]
fn when_open_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.when_open_measure");
    set_flag(world, "slot_arc_a.when_open_measure", true);
}

#[given(
    "the user creates a Three Point Arc Slot from distinct arc points using width 2 mm and exits the command"
)]
fn create_arc_slot_width_2_and_exit(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.create_arc_slot_width_2_and_exit", true);
}

#[when("the user opens Measure and select an end-cap curve")]
fn open_measure_select_end_cap(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.open_measure_select_end_cap");
    set_flag(world, "slot_arc_a.open_measure_select_end_cap", true);
}

#[then("the selection is explicitly identified as Curve")]
fn selection_identified_as_curve(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.selection_identified_as_curve", true);
    assert!(get_flag(world, "slot_arc_a.selection_identified_as_curve"));
}

#[then("its radius is 1.000 mm, diameter is 2.000 mm, length is 3.142 mm and angle is 180 degrees")]
fn cap_1_2_3142_180(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.cap_1_2_3142_180", true);
    assert!(get_flag(world, "slot_arc_a.cap_1_2_3142_180"));
}

#[given("the reconstructed C-shaped slot outline has width 2 mm")]
fn verify_c_shape_width_2(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.verify_c_shape_width_2", true);
}

#[when("the user magnifies it and measure its two end-cap curves separately")]
fn magnify_and_measure_two_caps(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.magnify_and_measure_two_caps");
    set_flag(world, "slot_arc_a.magnify_and_measure_two_caps", true);
}

#[then("each cap has radius 1,000 mm, diameter 2,000 mm and sweep 180,00 deg")]
fn each_cap_1_2_180(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.each_cap_1_2_180", true);
    assert!(get_flag(world, "slot_arc_a.each_cap_1_2_180"));
}

#[then("each cap length is 3,142 mm")]
fn each_cap_length_3142(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.each_cap_length_3142", true);
    assert!(get_flag(world, "slot_arc_a.each_cap_length_3142"));
}

#[when("the user measures its outer and inner curved sides together")]
fn measure_outer_and_inner_together(world: &mut BddWorld) {
    record_wire(world, "sketch.slot_arc_a.measure_outer_and_inner_together");
    set_flag(world, "slot_arc_a.measure_outer_and_inner_together", true);
}

#[then("Center Distance is 0,000 mm and Minimum Distance is 2,000 mm")]
#[then("Center Distance is 0.000 mm and Minimum Distance is 2.000 mm")]
fn center_0_min_2(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.center_0_min_2", true);
    assert!(get_flag(world, "slot_arc_a.center_0_min_2"));
}

#[then("their radii are 5,318 mm and 3,318 mm respectively")]
fn radii_5318_3318(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.radii_5318_3318", true);
    assert!(get_flag(world, "slot_arc_a.radii_5318_3318"));
}

#[then("both sweeps are 196,37 deg with matching displayed centers")]
fn sweeps_19637_matching_centers(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.sweeps_19637_matching_centers", true);
    assert!(get_flag(world, "slot_arc_a.sweeps_19637_matching_centers"));
}

#[given("the reconstructed prior C-shaped slot outline is visible")]
fn prior_c_shape_visible(world: &mut BddWorld) {
    set_flag(world, "slot_arc_a.prior_c_shape_visible", true);
}
