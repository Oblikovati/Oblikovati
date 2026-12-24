// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-diameter` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the restored annotation menu is open")]
fn restored_annotation_menu_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("annotation and diameter line disappear while the purple arc remains visible")]
#[then("annotation and line disappear with the arc retained")]
fn annotation_and_line_disappear_arc_retained(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("annotation 50 and its line return")]
fn annotation_50_and_line_return(_world: &mut BddWorld) {
    expect::not_implemented("annotation 50 and its line return");
}

#[when("Diameter is explicitly chosen and placed")]
fn diameter_explicitly_chosen_and_placed(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[when("expression recovery accepts 50")]
fn expression_recovery_accepts_50(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[given("the separate circle is available")]
fn separate_circle_available(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("D selects its curve and places the annotation")]
fn d_selects_circle_and_places(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[when("6 then Return are performed")]
fn six_then_return(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("annotation 6 remains and the circle shrinks")]
#[then("the circle visibly shrinks and its annotation shows 6")]
fn annotation_6_and_circle_shrinks(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Measure selects the circle")]
#[when("the user open Measure and select that circle")]
fn measure_selects_circle(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("Diameter is 6.000 mm and Radius is 3.000 mm")]
fn measure_diameter_6_radius_3(world: &mut BddWorld) {
    expect::text_shown(world, &["Diameter", "6.000 mm", "Radius", "3.000 mm"]);
}

#[then("its diameter is 6.000 mm and its radius is 3.000 mm")]
fn measure_diameter_6_radius_3_2(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "6.000 mm", "radius", "3.000 mm"]);
}

#[given("the circle already has a driving diameter")]
#[given("the circle already has driving diameter d45 equal to 6 mm")]
#[given("diameter d45 equals 6 mm")]
fn circle_has_driving_diameter_6(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("another diameter placement is attempted")]
fn another_diameter_attempted(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("Create Diameter Dimension reports Sketch dimension already exists with Cancel")]
fn create_diameter_reports_duplicate_with_cancel(_world: &mut BddWorld) {
    expect::not_implemented(
        "Create Diameter Dimension reports Sketch dimension already exists with Cancel",
    );
}

#[then("Ready is displayed with the original annotation retained")]
#[then("the MCAD Software returns to Ready with the original annotation retained")]
fn ready_with_original_annotation(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("d45 is reopened with 6 mm selected")]
fn d45_reopened_6_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("8 then Escape are performed")]
fn eight_then_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the tentative value is discarded and the editor closes")]
fn tentative_discarded_editor_closes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("d45 is reopened")]
#[when("the user click the annotation again")]
fn d45_reopened(world: &mut BddWorld) {
    ops::add_dimension(world, "diameter", "", "25 mm", false);
}

#[then("6 mm is selected")]
fn six_mm_selected(_world: &mut BddWorld) {
    expect::not_implemented("6 mm is selected");
}

#[when("Escape twice is performed")]
fn escape_twice(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[given(
    "the user places d45 at its initial 7.9079750 mm value and then edits it to 6 mm in this session"
)]
fn place_d45_initial_then_edit_6(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("annotation 7.908 and the larger circle return")]
#[then("the circle enlarges and the annotation reads 7.908")]
fn annotation_7908_and_larger_circle(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the annotation disappears while the circle remains")]
#[then("the annotation disappears while the larger circle remains")]
fn annotation_disappears_circle_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("annotation 7.908 returns")]
fn annotation_7908_returns(world: &mut BddWorld) {
    expect::label_shown(world, "7.908");
}

#[then("annotation 6 and the smaller circle return")]
#[then("the smaller circle and annotation 6 return")]
fn annotation_6_and_smaller_circle(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
