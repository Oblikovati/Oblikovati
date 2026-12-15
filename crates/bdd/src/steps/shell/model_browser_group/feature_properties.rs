// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `feature_properties` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("an unsuppressed extrusion is selected in the MCAD Software model browser")]
fn extrusion_selected(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "extrusion_selected");
}

#[when("I choose Properties from the extrusion context menu")]
#[when("the user chooses Properties from the extrusion context menu")]
#[when("I open Feature Properties from its browser context menu")]
#[when("the user opens Feature Properties from its browser context menu")]
fn from_menu(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "from_menu");
}

#[then(
    "Feature Properties shows the feature name and Suppress, Adaptive and Feature Appearance controls"
)]
fn dialog_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "dialog_rows");
}

#[given("Always and If are unchecked")]
#[then("Always and If are unchecked")]
fn both_clear(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "both_clear");
}

#[then("the conditional suppression controls are disabled")]
#[then("the conditional controls are disabled")]
fn controls_off(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "controls_off");
}

#[when("I check If")]
#[when("the user checks If")]
fn check_if(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "check_if");
}

#[then("the parameter selector, comparison operator and value field are enabled")]
#[then("the conditional controls are enabled")]
fn controls_on(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "controls_on");
}

#[then("OK is disabled while the comparison value is empty")]
fn ok_off(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "ok_off");
}

#[when("I open the comparison operator list")]
#[when("the user opens the comparison operator list")]
fn open_operators(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "open_operators");
}

#[then(
    "it offers equals, not equals, less than, less than or equal, greater than and greater than or equal"
)]
fn operator_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "operator_rows");
}

#[when("I choose greater than or equal")]
#[when("the user chooses greater than or equal")]
fn choose_operator(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "choose_operator");
}

#[then("that operator is displayed")]
fn operator_shown(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "operator_shown");
}

#[when("I click Cancel and reopen Feature Properties")]
#[when("the user clicks Cancel and reopens Feature Properties")]
fn cancel_reopen(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "cancel_reopen");
}

#[then("If is unchecked and the conditional controls are disabled")]
fn if_clear(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "if_clear");
}

#[then("the dialog closes and the solid remains visible")]
fn closed_solid(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "closed_solid");
}

#[given("an unsuppressed extrusion in the MCAD Software has Feature Properties open")]
#[given("an extrusion in the MCAD Software has Feature Properties open")]
fn dialog_open(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "dialog_open");
}

#[when("I check Always")]
#[when("the user checks Always")]
#[when("I check Always again")]
#[when("the user checks Always again")]
fn check_always(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "check_always");
}

#[then("Always is checked and If is unchecked")]
fn always_only(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "always_only");
}

#[then("If is checked and Always is unchecked")]
fn if_only(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "if_only");
}

#[then("the conditional controls are disabled and OK is enabled")]
fn off_and_ok(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "off_and_ok");
}

#[given("the Adaptive Sketch and Parameters options are unchecked")]
#[then("Sketch and Parameters are unchecked")]
fn adaptive_clear(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "adaptive_clear");
}

#[given("From/To Planes is disabled for this extrusion")]
#[then("From/To Planes remains disabled")]
fn from_to_off(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "from_to_off");
}

#[when("I check Sketch and Parameters")]
#[when("the user checks Sketch and Parameters")]
fn check_adaptive(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "check_adaptive");
}

#[then("both options are checked")]
fn adaptive_on(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "adaptive_on");
}

#[given("an extrusion in the MCAD Software has Feature Appearance set to As Body")]
fn as_body(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "as_body");
}

#[when("I open the Feature Appearance list")]
#[when("the user opens the Feature Appearance list")]
fn open_appearances(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "open_appearances");
}

#[then("the list offers As Body and named appearances including Black")]
fn appearance_rows(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "appearance_rows");
}

#[then("Feature Appearance shows Black")]
fn shows_black(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "shows_black");
}

#[then("Feature Appearance shows As Body")]
fn shows_as_body(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "shows_as_body");
}

#[given("the feature dimensions are not displayed")]
fn no_annotations(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "no_annotations");
}

#[when("I choose Show Dimensions from the extrusion row context menu")]
#[when("the user chooses Show Dimensions from the extrusion row context menu")]
fn show_dimensions(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "show_dimensions");
}

#[then("dimension annotations appear around the block")]
#[then("the selection highlight clears and the dimensions remain displayed")]
fn annotations_up(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "annotations_up");
}

#[then("the dimensions disappear and the extrusion context menu opens")]
fn annotations_gone_menu_up(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "annotations_gone_menu_up");
}

#[then("the context menu closes and the shaded block remains visible")]
#[then("the shaded solid remains visible")]
fn menu_gone_block_stays(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "menu_gone_block_stays");
}

#[given("the MCAD Software has a rectangular dimensioned sketch consumed by an extrusion")]
fn consumed_sketch(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "consumed_sketch");
}

#[given("the sketch is hidden and its Dimension Visibility setting is enabled")]
fn sketch_hidden(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "sketch_hidden");
}

#[when("I choose Visibility from the sketch row context menu")]
#[when("the user chooses Visibility from the sketch row context menu")]
fn visibility_from_row(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "visibility_from_row");
}

#[when("I choose Visibility from the sketch context menu")]
#[when("the user chooses Visibility from the sketch context menu")]
fn visibility_from_menu(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "visibility_from_menu");
}

#[then("the sketch is visible and its dimension annotations appear")]
#[then("the dimension annotations remain visible")]
#[then("the dimension annotations reappear")]
fn dimensions_shown(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "dimensions_shown");
}

#[when("I reopen the sketch context menu")]
#[when("the user reopens the sketch context menu")]
fn reopen_menu(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "reopen_menu");
}

#[then("Visibility and Dimension Visibility are checked")]
fn both_checked(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "both_checked");
}

#[when("I choose Dimension Visibility")]
#[when("the user chooses Dimension Visibility")]
#[when("I choose Dimension Visibility again")]
#[when("the user chooses Dimension Visibility again")]
fn choose_dimension_visibility(world: &mut BddWorld) {
    step_op(world, "mb.feature_props", "choose_dimension_visibility");
}

#[then("the dimension annotations disappear while the sketch remains visible")]
fn dimensions_gone(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "dimensions_gone");
}

#[then("Visibility is checked and Dimension Visibility is unchecked")]
fn one_checked(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "one_checked");
}

#[then("the sketch and its annotations are hidden again")]
fn all_hidden(world: &mut BddWorld) {
    step_check(world, "mb.feature_props", "all_hidden");
}
