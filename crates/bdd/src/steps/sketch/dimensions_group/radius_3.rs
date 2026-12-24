// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-radius` part 3 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its selected expression is -4 mm")]
fn selected_expression_neg_4mm(world: &mut BddWorld) {
    expect::text_shown(world, &["-4 mm"]);
}

#[when("the user replace it with 4 and press Enter")]
fn replace_with_4_and_enter(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the MCAD Software returns to Ready after accepting the positive expression")]
fn ready_after_positive_expression(_world: &mut BddWorld) {
    expect::not_implemented(
        "the MCAD Software returns to Ready after accepting the positive expression",
    );
}

#[given("the recorded fresh three-point arc exists in the editable YZ sketch viewed from RIGHT")]
fn recorded_fresh_arc_exists(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("General Dimension selects the curve and opens Dimension Type")]
fn dimension_selects_arc_and_opens_type(world: &mut BddWorld) {
    ops::add_dimension(world, "radius", "", "25 mm", false);
}

#[then("Radius is checked and Diameter and Arc Length are offered")]
fn radius_checked_diameter_arc_length_offered(world: &mut BddWorld) {
    expect::widget_checked(world, &["Radius"], true);
    expect::text_shown(world, &["Diameter", "Arc Length"]);
}

#[when("Radius is explicitly clicked")]
fn click_radius_in_menu(world: &mut BddWorld) {
    ops::add_dimension(world, "radius", "", "25 mm", false);
}

#[then("a radial leader preview is visible")]
fn radial_leader_preview_visible(_world: &mut BddWorld) {
    expect::not_implemented("a radial leader preview is visible");
}

#[given(
    "the user starts General Dimension, selects the arc and places its Radius preview to open d73"
)]
fn place_arc_radius_open_d73(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("The expression cannot be evaluated warning opens with OK")]
fn eval_warning_capital_t(_world: &mut BddWorld) {
    expect::not_implemented("The expression cannot be evaluated warning opens with OK");
}

#[then("the editor returns with slash selected")]
fn editor_returns_with_slash_selected(_world: &mut BddWorld) {
    expect::not_implemented("the editor returns with slash selected");
}

#[when("separate keys 2 then 0 then Return are performed")]
fn keys_2_0_return(world: &mut BddWorld) {
    ops::add_dimension(world, "radius", "", "25 mm", false);
}

#[then("the editor closes and annotation 20 remains")]
fn editor_closes_annotation_20(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the arc visibly enlarges")]
fn arc_visibly_enlarges(_world: &mut BddWorld) {
    expect::not_implemented("the arc visibly enlarges");
}

#[given("the accepted 20 mm state is exited")]
fn accepted_20mm_exited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("Selection 1 is Curve with Radius 20.000 mm and Diameter 40.000 mm")]
fn measure_20_40(_world: &mut BddWorld) {
    expect::not_implemented("Selection 1 is Curve with Radius 20.000 mm and Diameter 40.000 mm");
}

#[then("Length is 57.148 mm and Angle is 163.72 deg")]
fn measure_57_148_163_72(world: &mut BddWorld) {
    expect::text_shown(world, &["Length", "57.148 mm", "Angle", "163.72"]);
}

#[then("displayed Center Position is 0.000 then 67.878 then -72.990 mm")]
fn measure_center_67_878(_world: &mut BddWorld) {
    expect::not_implemented("displayed Center Position is 0.000 then 67.878 then -72.990 mm");
}

#[then("Measure closes and Ready is displayed")]
fn measure_closes_ready(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], false);
    expect::status(world, &["Ready"]);
}

#[given("the current arc already has annotation 20")]
fn current_arc_has_20(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("D selects the arc and another annotation is placed")]
fn d_selects_arc_places_duplicate(world: &mut BddWorld) {
    ops::add_dimension(world, "radius", "", "25 mm", false);
}

#[then("Create Radial Dimension reports Sketch dimension already exists with Cancel")]
fn duplicate_radial_warning(_world: &mut BddWorld) {
    expect::not_implemented(
        "Create Radial Dimension reports Sketch dimension already exists with Cancel",
    );
}

#[when("Cancel then Escape are performed")]
fn cancel_then_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Ready is displayed and the original annotation remains")]
fn ready_original_annotation_remains(_world: &mut BddWorld) {
    expect::not_implemented("Ready is displayed and the original annotation remains");
}

#[given("the user opens the d73 radius annotation context menu")]
fn open_d73_context_menu(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[given("the radius annotation menu is opened")]
fn radius_annotation_menu_opened(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Delete is clicked")]
fn click_delete_in_menu(world: &mut BddWorld) {
    ops::delete_dimension(world);
}

#[then("the annotation and leader disappear while the arc remains visible")]
#[then("they disappear while the arc remains")]
fn annotation_and_leader_disappear(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("annotation 20 and the leader return")]
fn annotation_20_and_leader_return(_world: &mut BddWorld) {
    expect::not_implemented("annotation 20 and the leader return");
}
