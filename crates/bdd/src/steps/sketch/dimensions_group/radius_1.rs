// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 1 (#4306).

use super::super::{measure_tool, pick::Target};
use super::{annotation, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the arc has a free radius and fixed radial guide directions")]
fn guided_arc_ready(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    round_tool::radius_is_free(world);
}

#[when("General Dimension places its radius")]
fn place_guided_arc_radius(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
    annotation::place_text(world);
}

#[when("4 then Return are performed")]
#[when("the user press 4 then Return")]
fn press_4_then_return(world: &mut BddWorld) {
    annotation::type_value(world, "4");
}

#[then("annotation 4 remains and the arc shrinks")]
#[then("the arc shrinks and the radius annotation displays 4")]
fn annotation_4_and_arc_shrinks(world: &mut BddWorld) {
    round_tool::shows_size(world, "4", ("arc", 4.0));
}

#[when("Measure selects the arc")]
fn measure_selects_arc(world: &mut BddWorld) {
    round_tool::measure(world, Target::ArcNearStart);
}

#[then("Radius is 4.000 mm and Diameter is 8.000 mm")]
#[then("displayed Radius is 4.000 mm and Diameter is 8.000 mm")]
fn measure_radius_4_diameter_8(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.000 mm", "Diameter 8.000 mm"]);
}

#[then("Length is 9.885 mm and Angle is 141.59 degrees")]
#[then("displayed Length is 9.885 mm and Angle is 141.59 degrees")]
fn measure_length_9_885_angle_141_59(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 9.885 mm", "Angle 141.59 deg"]);
}

#[given("the user opens General Dimension and selects d44 to reopen its editor")]
fn reopen_d44_via_general_dimension(world: &mut BddWorld) {
    round_tool::reopen(world, "4");
}

#[given("the existing d44 is reopened")]
fn existing_d44_reopened(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d44", "4 mm");
}

#[when("6 then Escape are performed")]
fn type_6_then_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "6");
    annotation::escape(world, 1);
}

#[then("the editor closes without accepting the tentative value")]
fn editor_closes_without_accepting(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    round_tool::shows_size(world, "4", ("arc", 4.0));
}

#[when("the annotation is reopened")]
#[when("the user click the d44 annotation again")]
fn reopen_d44_annotation(world: &mut BddWorld) {
    annotation::click(world, "4");
}

#[then("4 mm is selected")]
fn four_mm_selected(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d44", "4 mm");
}

#[given("the user starts General Dimension and selects the arc")]
fn start_dimension_and_select_arc(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
}

#[given("an arc is selected")]
fn an_arc_is_selected(world: &mut BddWorld) {
    expect::status(world, &["Click the place of the text"]);
}

#[when("Radius is explicitly chosen through the menu")]
fn choose_radius_through_menu(world: &mut BddWorld) {
    round_tool::open_types(world);
    annotation::choose_row(world, "Radius");
    round_tool::preview_shown(world, "18.98");
}

#[then("the preview disappears and Ready is displayed with the arc retained")]
fn preview_disappears_ready_arc_retained(world: &mut BddWorld) {
    round_tool::preview_gone(world);
    expect::sketch_has(world, "arc", 1);
}

#[given(
    "the user creates d44 at its initial 7.1535111 mm radius, edits it to 4 mm and measures the arc"
)]
fn create_edit_and_measure_guided_d44(world: &mut BddWorld) {
    round_tool::make(world, (Target::ArcNearStart, "Radius"), "4");
    round_tool::measure(world, Target::ArcNearStart);
}

#[when("the user close Measure and undo the radius edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
    round_tool::has_radius(world, "arc", 7.153_511_1);
}

#[when("the user reopen Measure and select the arc")]
fn reopen_measure_and_select_arc(world: &mut BddWorld) {
    round_tool::measure(world, Target::ArcNearStart);
}

#[then("displayed Radius is 7.154 mm and Diameter is 14.307 mm")]
fn measure_radius_7_154(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 7.154 mm", "Diameter 14.307 mm"]);
}

#[then("displayed Length is 17.677 mm and Angle is 141.59 degrees")]
fn measure_length_17_677(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 17.677 mm", "Angle 141.59 deg"]);
}

#[when("the user close Measure and redo the radius edit")]
fn close_measure_and_redo(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::redo(world);
    round_tool::has_radius(world, "arc", 4.0);
}

#[then("the displayed center remains 0.000 then 25.905 then 24.025 mm")]
fn measure_center_25_905_24_025(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 25.905, 24.025) mm"]);
}

#[given("an arc exists in the active sketch")]
#[given("a three-point arc exists in the active sketch")]
fn arc_exists_in_sketch(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[when("Radius is explicitly selected and its preview canceled")]
fn radius_selected_and_canceled(world: &mut BddWorld) {
    round_tool::select_size(world, Target::ArcNearStart, "Radius");
    round_tool::preview_shown(world, "18.98");
    round_tool::leave(world);
}

#[when("General Dimension is reentered and its annotation placed")]
fn reenter_dimension_and_place(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
    annotation::place_text(world);
}

#[given("placement opens d73 with 18.9802037 mm selected")]
fn d73_opens_18_9802037(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d73", "18.9802037 mm");
}

#[then("d73 opens with 18.9802037 mm selected")]
fn d73_opens_18_9802037_2(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d73", "18.9802037 mm");
}

#[when("the user press D and select the arc curve away from its midpoint")]
fn press_d_and_select_arc(world: &mut BddWorld) {
    round_tool::select(world, Target::ArcNearStart);
}
