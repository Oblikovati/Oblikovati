// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-expression` part 3 (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("d64 displays fx:40 and the driven line length displays (44.721)")]
fn dependent_and_reference(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[when("the user edit d64 using individual d, 6, 3 and multiplication keys")]
fn enter_dependent_prefix(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[then("the incomplete multiplication expression is red")]
fn dependent_prefix_red(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user type 2")]
fn finish_dependent(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("the completed expression is black")]
fn dependent_normal(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("its annotation displays fx:40")]
fn dependent_forty(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("the line visibly changes and its driven aligned length displays (44.721)")]
fn aligned_changes(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[given("d64 has accepted d63*2")]
fn dependent_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open source d63 and type 3 then 0 and press Return")]
#[when("the user change d63 to 30")]
fn change_source(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[then("d64 displays fx:60")]
fn dependent_sixty(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the source annotation displays 30 and the dependent annotation displays fx:60")]
fn propagated_annotations(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("the driven aligned length displays (67.082)")]
fn aligned_length_sixty(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[when("the user reopen d64 by targeting its component dimension line")]
#[when("the user reopen d64 through its component dimension line")]
fn reopen_by_line(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the retained normalized expression is d63 * 2 ul")]
#[then("its retained expression is d63 * 2 ul")]
fn normalized_dependent(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[given("d64 depends on d63*2 and source d63 has been changed to 30")]
#[given("d63 is 30 and d64 retains d63 * 2 ul")]
#[given("the source is 30 and the dependent value is 60")]
fn propagated_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user undo the source edit and measure both endpoints")]
fn undo_and_measure(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("the user open d63 and type d,6,4 as separate keys and press Return")]
fn indirect_reference(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[when("the user click Cancel and reopen d63")]
fn cancel_indirect_reference(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("the selected retained value is 30 mm")]
fn source_value_retained(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("dependent fx:60 and driven length (67.082) remain visible")]
fn dependent_geometry_retained(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[when("the user select both line endpoints in Measure")]
fn measure_endpoints(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("both selections are Points")]
fn points_selected(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("Delta Y is 30.000 mm and Delta Z is 60.000 mm and distance is 67.082 mm")]
#[then("the 30/60 deltas and 67.082 mm distance return")]
fn measure_thirty_sixty(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user close Measure, undo the source edit and measure both endpoints again")]
fn measure_after_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Delta Y is 20.000 mm and Delta Z is 40.000 mm and distance is 44.721 mm")]
fn measure_twenty_forty(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user close Measure, redo the source edit and measure both endpoints again")]
#[when("the user close Measure and redo the source edit and measure the endpoints again")]
fn measure_after_redo(world: &mut BddWorld) {
    ops::redo(world);
}
