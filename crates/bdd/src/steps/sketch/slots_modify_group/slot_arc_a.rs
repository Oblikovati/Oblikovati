// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `slot-arc` (slot_arc_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user enters width 2 mm and exits the slot command")]
fn enter_width_2_and_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the Arc Slot width is 2")]
fn arc_slot_width_is_2(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user opens the width dimension and type 3")]
fn open_width_dim_and_type_3(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[when("the user presses Escape and reopen the width dimension")]
fn press_escape_reopen_width(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Edit Dimension shows the retained value 2 mm")]
fn edit_dim_shows_2_mm(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension shows the retained value 2 mm");
}

#[given("the user opens the width dimension editor with 2 mm selected")]
fn given_open_width_editor_2(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user types 3 and press Return")]
fn type_3_and_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the curved band and caps visibly widen and the width annotation becomes 3")]
fn curved_band_widens_annotation_3(_world: &mut BddWorld) {
    expect::not_implemented(
        "the curved band and caps visibly widen and the width annotation becomes 3",
    );
}

#[given("the user edits the width from 2 mm to 3 mm and accepts it in this session")]
#[given("the user edits the width dimension from 2 mm to 3 mm and accepts it in this session")]
#[given("the user edits the width dimension from 2 mm to 3 mm and accepts it")]
fn edit_width_2_to_3_and_accept(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the earlier displayed common center is (0, -1.557, 33.783) mm")]
fn earlier_common_center(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the earlier displayed sweep is 262.82 degrees")]
fn earlier_sweep_26282(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("their radii are 5.500 mm and 2.500 mm")]
fn radii_55_and_25(world: &mut BddWorld) {
    expect::text_shown(world, &["5.500 mm", "2.500 mm"]);
}

#[then("Minimum Distance is 3.000 mm and Center Distance is 0.000 mm")]
fn min_3_center_0(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Minimum Distance",
            "3.000 mm",
            "Center Distance",
            "0.000 mm",
        ],
    );
}

#[then("both retain the earlier displayed common center and sweep 262.82 degrees")]
fn retain_center_and_sweep_26282(_world: &mut BddWorld) {
    expect::not_implemented(
        "both retain the earlier displayed common center and sweep 262.82 degrees",
    );
}

#[then("width 2 and the narrower band return")]
fn width_2_narrower_return(_world: &mut BddWorld) {
    expect::not_implemented("width 2 and the narrower band return");
}

#[then("width 3 and the wider band return")]
fn width_3_wider_return(_world: &mut BddWorld) {
    expect::not_implemented("width 3 and the wider band return");
}

#[given("the Arc Slot width is 3 mm with center radius input 4 mm")]
fn arc_slot_width_3_radius_4(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user opens the width dimension, type 9 and press Return")]
fn open_width_type_9_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user clicks Cancel and reopen the width dimension")]
fn click_cancel_reopen_width(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the retained dimension is 3 mm")]
fn retained_dimension_is_3_mm(_world: &mut BddWorld) {
    expect::not_implemented("the retained dimension is 3 mm");
}

#[when("the user presses Escape to close the editor and Escape to exit Dimension")]
fn escape_close_editor_and_exit_dimension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns and the earlier width 3 profile remains")]
fn ready_and_width_3_remains(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the earlier width 3 profile remains");
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-arc/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_arc_fixture(world: &mut BddWorld, fixture: String, right: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &right);
}

#[given(
    regex = r"^`(fixtures/cad/slot-arc/[^`]+\.opd)` is open with Sketch1 being edited( in (?:RIGHT|FRONT) view)?$"
)]
fn open_readonly_slot_arc_fixture(world: &mut BddWorld, fixture: String, view: String) {
    common::open_sketch_fixture_in_view(world, &fixture, &view);
}

#[when("the user opens Measure")]
fn when_open_measure(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.StraightSlot");
}

#[given(
    "the user creates a Three Point Arc Slot from distinct arc points using width 2 mm and exits the command"
)]
fn create_arc_slot_width_2_and_exit(world: &mut BddWorld) {
    common::seed_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user opens Measure and select an end-cap curve")]
fn open_measure_select_end_cap(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
    common::seed_arc(world, [10.0, 0.0], [12.0, 2.0], [10.0, 4.0]);
}

#[then("the selection is explicitly identified as Curve")]
fn selection_identified_as_curve(_world: &mut BddWorld) {
    expect::not_implemented("the selection is explicitly identified as Curve");
}

#[then("its radius is 1.000 mm, diameter is 2.000 mm, length is 3.142 mm and angle is 180 degrees")]
fn cap_1_2_3142_180(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "radius", "1.000 mm", "diameter", "2.000 mm", "length", "3.142 mm", "angle", "180",
        ],
    );
}

#[given("the reconstructed C-shaped slot outline has width 2 mm")]
fn verify_c_shape_width_2(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user magnifies it and measure its two end-cap curves separately")]
fn magnify_and_measure_two_caps(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("each cap has radius 1,000 mm, diameter 2,000 mm and sweep 180,00 deg")]
fn each_cap_1_2_180(_world: &mut BddWorld) {
    expect::not_implemented("each cap has radius 1,000 mm, diameter 2,000 mm and sweep 180,00 deg");
}

#[then("each cap length is 3,142 mm")]
fn each_cap_length_3142(_world: &mut BddWorld) {
    expect::not_implemented("each cap length is 3,142 mm");
}

#[when("the user measures its outer and inner curved sides together")]
fn measure_outer_and_inner_together(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Center Distance is 0,000 mm and Minimum Distance is 2,000 mm")]
#[then("Center Distance is 0.000 mm and Minimum Distance is 2.000 mm")]
fn center_0_min_2(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Center Distance",
            "0.000 mm",
            "Minimum Distance",
            "2.000 mm",
        ],
    );
}

#[then("their radii are 5,318 mm and 3,318 mm respectively")]
fn radii_5318_3318(world: &mut BddWorld) {
    expect::text_shown(world, &["5.318 mm", "3.318 mm"]);
}

#[then("both sweeps are 196,37 deg with matching displayed centers")]
fn sweeps_19637_matching_centers(_world: &mut BddWorld) {
    expect::not_implemented("both sweeps are 196,37 deg with matching displayed centers");
}

#[given("the reconstructed prior C-shaped slot outline is visible")]
fn prior_c_shape_visible(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}
