// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-diameter` part 2 (#4306).

use super::super::{measure_tool, pick::Target};
use super::{annotation, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the restored annotation menu is open")]
fn restored_annotation_menu_open(world: &mut BddWorld) {
    annotation::right_click(world, "50");
    expect::menu_open(world, true);
}

#[then("annotation and diameter line disappear while the purple arc remains visible")]
#[then("annotation and line disappear with the arc retained")]
fn annotation_and_line_disappear_arc_retained(world: &mut BddWorld) {
    round_tool::text_gone(world, "50", "arc");
}

#[then("annotation 50 and its line return")]
fn annotation_50_and_line_return(world: &mut BddWorld) {
    annotation::shown(world, &["50"]);
}

#[when("Diameter is explicitly chosen and placed")]
fn diameter_explicitly_chosen_and_placed(world: &mut BddWorld) {
    round_tool::place_size(world, Target::ArcNearStart, "Diameter");
}

#[when("expression recovery accepts 50")]
fn expression_recovery_accepts_50(world: &mut BddWorld) {
    round_tool::type_keys(world, "/");
    ops::tap_key(world, "Return");
    ops::click_ui(world, "OK");
    annotation::type_value(world, "50");
}

#[given("the separate circle is available")]
fn separate_circle_available(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[when("D selects its curve and places the annotation")]
fn d_selects_circle_and_places(world: &mut BddWorld) {
    round_tool::select(world, Target::CirclePerimeter);
    annotation::place_text(world);
}

#[when("6 then Return are performed")]
fn six_then_return(world: &mut BddWorld) {
    annotation::type_value(world, "6");
}

#[then("annotation 6 remains and the circle shrinks")]
#[then("the circle visibly shrinks and its annotation shows 6")]
fn annotation_6_and_circle_shrinks(world: &mut BddWorld) {
    round_tool::shows_size(world, "6", ("circle", 3.0));
}

#[when("Measure selects the circle")]
#[when("the user open Measure and select that circle")]
fn measure_selects_circle(world: &mut BddWorld) {
    round_tool::measure(world, Target::CirclePerimeter);
}

#[then("Diameter is 6.000 mm and Radius is 3.000 mm")]
fn measure_diameter_6_radius_3(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 6.000 mm", "Radius 3.000 mm"]);
}

#[then("its diameter is 6.000 mm and its radius is 3.000 mm")]
fn measure_diameter_6_radius_3_2(world: &mut BddWorld) {
    measure_diameter_6_radius_3(world);
}

#[given("the circle already has a driving diameter")]
#[given("the circle already has driving diameter d45 equal to 6 mm")]
#[given("diameter d45 equals 6 mm")]
fn circle_has_driving_diameter_6(world: &mut BddWorld) {
    round_tool::shows_size(world, "6", ("circle", 3.0));
}

#[when("another diameter placement is attempted")]
fn another_diameter_attempted(world: &mut BddWorld) {
    round_tool::select(world, Target::CirclePerimeter);
    annotation::place_text(world);
}

#[then("Create Diameter Dimension reports Sketch dimension already exists with Cancel")]
fn create_diameter_reports_duplicate_with_cancel(world: &mut BddWorld) {
    round_tool::exists_already(world, "Create Diameter Dimension");
}

#[then("Ready is displayed with the original annotation retained")]
#[then("the MCAD Software returns to Ready with the original annotation retained")]
fn ready_with_original_annotation(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    round_tool::shows_size(world, "6", ("circle", 3.0));
}

#[given("d45 is reopened with 6 mm selected")]
fn d45_reopened_6_selected(world: &mut BddWorld) {
    round_tool::reopen(world, "6");
    round_tool::editor_holds(world, "d45", "6 mm");
}

#[when("8 then Escape are performed")]
fn eight_then_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "8");
    annotation::escape(world, 1);
}

#[then("the tentative value is discarded and the editor closes")]
fn tentative_discarded_editor_closes(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    round_tool::shows_size(world, "6", ("circle", 3.0));
}

#[when("d45 is reopened")]
#[when("the user click the annotation again")]
fn d45_reopened(world: &mut BddWorld) {
    annotation::click(world, "6");
}

#[then("6 mm is selected")]
fn six_mm_selected(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d45", "6 mm");
}

#[when("Escape twice is performed")]
fn escape_twice(world: &mut BddWorld) {
    annotation::escape(world, 2);
}

#[given(
    "the user places d45 at its initial 7.9079750 mm value and then edits it to 6 mm in this session"
)]
fn place_d45_initial_then_edit_6(world: &mut BddWorld) {
    round_tool::make(world, (Target::CirclePerimeter, "Diameter"), "6");
}

#[then("annotation 7.908 and the larger circle return")]
#[then("the circle enlarges and the annotation reads 7.908")]
fn annotation_7908_and_larger_circle(world: &mut BddWorld) {
    round_tool::shows_size(world, "7.908", ("circle", 3.953_987_5));
}

#[then("the annotation disappears while the circle remains")]
#[then("the annotation disappears while the larger circle remains")]
fn annotation_disappears_circle_remains(world: &mut BddWorld) {
    round_tool::text_gone(world, "7.908", "circle");
    round_tool::has_radius(world, "circle", 3.953_987_5);
}

#[then("annotation 7.908 returns")]
fn annotation_7908_returns(world: &mut BddWorld) {
    annotation::shown(world, &["7.908"]);
}

#[then("annotation 6 and the smaller circle return")]
#[then("the smaller circle and annotation 6 return")]
fn annotation_6_and_smaller_circle(world: &mut BddWorld) {
    round_tool::shows_size(world, "6", ("circle", 3.0));
}
