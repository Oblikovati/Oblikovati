// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-expression` part 3 (#4306, #4430).

use super::super::measure_tool;
use super::{annotation, expression_tool, line_tool, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("d64 displays fx:40 and the driven line length displays (44.721)")]
fn dependent_and_reference(world: &mut BddWorld) {
    annotation::shown(world, &["fx:40", "(44.721)"]);
    line_tool::is_long(world, 0, 44.721);
}

#[when("the user edit d64 using individual d, 6, 3 and multiplication keys")]
fn enter_dependent_prefix(world: &mut BddWorld) {
    expression_tool::open(world, "50");
    annotation::note_shape(world);
    round_tool::type_keys(world, "d63*");
}

#[then("the incomplete multiplication expression is red")]
fn dependent_prefix_red(world: &mut BddWorld) {
    expect::field_value(world, "Value", "d63*");
    expect::red_text(world, "Value");
}

#[when("the user type 2")]
fn finish_dependent(world: &mut BddWorld) {
    world.type_text("2").expect("type into the value editor");
}

#[then("the completed expression is black")]
fn dependent_normal(world: &mut BddWorld) {
    expect::field_value(world, "Value", "d63*2");
    expect::normal_text(world, "Value");
}

#[then("its annotation displays fx:40")]
fn dependent_forty(world: &mut BddWorld) {
    annotation::shown(world, &["fx:40"]);
}

#[then("the line visibly changes and its driven aligned length displays (44.721)")]
fn aligned_changes(world: &mut BddWorld) {
    annotation::shape_changed(world);
    annotation::shown(world, &["(44.721)"]);
    line_tool::spans(world, 0, [20.0, 40.0]);
}

#[given("d64 has accepted d63*2")]
fn dependent_line(world: &mut BddWorld) {
    annotation::shown(world, &["20", "fx:40"]);
    line_tool::spans(world, 0, [20.0, 40.0]);
}

#[when("the user open source d63 and type 3 then 0 and press Return")]
#[when("the user change d63 to 30")]
fn change_source(world: &mut BddWorld) {
    expression_tool::set(world, "20", "30");
}

#[then("d64 displays fx:60")]
fn dependent_sixty(world: &mut BddWorld) {
    annotation::shown(world, &["fx:60"]);
}

#[then("the source annotation displays 30 and the dependent annotation displays fx:60")]
fn propagated_annotations(world: &mut BddWorld) {
    annotation::shown(world, &["30", "fx:60"]);
}

#[then("the driven aligned length displays (67.082)")]
fn aligned_length_sixty(world: &mut BddWorld) {
    annotation::shown(world, &["(67.082)"]);
    line_tool::is_long(world, 0, 67.082);
}

#[when("the user reopen d64 by targeting its component dimension line")]
#[when("the user reopen d64 through its component dimension line")]
fn reopen_by_line(world: &mut BddWorld) {
    expression_tool::open_by_line(world, "d64");
}

#[then("the retained normalized expression is d63 * 2 ul")]
#[then("its retained expression is d63 * 2 ul")]
fn normalized_dependent(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d64", "d63 * 2 ul");
}

#[given("d64 depends on d63*2 and source d63 has been changed to 30")]
#[given("d63 is 30 and d64 retains d63 * 2 ul")]
#[given("the source is 30 and the dependent value is 60")]
fn propagated_line(world: &mut BddWorld) {
    annotation::shown(world, &["30", "fx:60"]);
    line_tool::spans(world, 0, [30.0, 60.0]);
}

#[when("the user open d63 and type d,6,4 as separate keys and press Return")]
fn indirect_reference(world: &mut BddWorld) {
    expression_tool::open(world, "30");
    expression_tool::try_to_accept(world, "d64");
}

#[when("the user click Cancel and reopen d63")]
fn cancel_indirect_reference(world: &mut BddWorld) {
    expression_tool::cancel_and_reopen(world, "30");
}

#[then("the selected retained value is 30 mm")]
fn source_value_retained(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d63", "30 mm");
}

#[then("dependent fx:60 and driven length (67.082) remain visible")]
fn dependent_geometry_retained(world: &mut BddWorld) {
    annotation::shown(world, &["fx:60", "(67.082)"]);
}

#[when("the user select both line endpoints in Measure")]
fn measure_endpoints(world: &mut BddWorld) {
    expression_tool::measure_ends(world);
}

#[then("both selections are Points")]
fn points_selected(world: &mut BddWorld) {
    line_tool::two_points_measured(world);
}

#[then("Delta Y is 30.000 mm and Delta Z is 60.000 mm and distance is 67.082 mm")]
#[then("the 30/60 deltas and 67.082 mm distance return")]
fn measure_thirty_sixty(world: &mut BddWorld) {
    expression_tool::ends_measured(world, ["30.000", "60.000", "67.082"]);
}

#[then("Delta Y is 20.000 mm and Delta Z is 40.000 mm and distance is 44.721 mm")]
fn measure_twenty_forty(world: &mut BddWorld) {
    expression_tool::ends_measured(world, ["20.000", "40.000", "44.721"]);
}

#[when("the user undo the source edit and measure both endpoints")]
fn undo_and_measure(world: &mut BddWorld) {
    ops::undo(world);
    expression_tool::look(world);
    annotation::shown(world, &["20"]);
    expression_tool::measure_ends(world);
}

#[when("the user close Measure, undo the source edit and measure both endpoints again")]
fn measure_after_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    undo_and_measure(world);
}

#[when("the user close Measure, redo the source edit and measure both endpoints again")]
#[when("the user close Measure and redo the source edit and measure the endpoints again")]
fn measure_after_redo(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::redo(world);
    expression_tool::look(world);
    annotation::shown(world, &["30"]);
    expression_tool::measure_ends(world);
}
