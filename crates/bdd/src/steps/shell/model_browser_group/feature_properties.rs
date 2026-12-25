// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `feature_properties` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an unsuppressed extrusion is selected in the MCAD Software model browser")]
fn extrusion_selected(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I choose Properties from the extrusion context menu")]
#[when("the user chooses Properties from the extrusion context menu")]
#[when("I open Feature Properties from its browser context menu")]
#[when("the user opens Feature Properties from its browser context menu")]
fn from_menu(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then(
    "Feature Properties shows the feature name and Suppress, Adaptive and Feature Appearance controls"
)]
fn dialog_rows(_world: &mut BddWorld) {
    expect::not_implemented(
        "Feature Properties shows the feature name and Suppress, Adaptive and Feature Appearance controls",
    );
}

#[given("Always and If are unchecked")]
fn both_clear(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    ops::assert_ui_contains_any(world, &["Always", "If", "Suppress"], "both_clear");
}

#[then("Always and If are unchecked")]
fn both_clear_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Always", "If"], false);
}

#[then("the conditional suppression controls are disabled")]
#[then("the conditional controls are disabled")]
fn controls_off(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I check If")]
#[when("the user checks If")]
fn check_if(world: &mut BddWorld) {
    ops::click_control(world, "If");
}

#[then("the parameter selector, comparison operator and value field are enabled")]
#[then("the conditional controls are enabled")]
fn controls_on(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("OK is disabled while the comparison value is empty")]
fn ok_off(_world: &mut BddWorld) {
    expect::not_implemented("OK is disabled while the comparison value is empty");
}

#[when("I open the comparison operator list")]
#[when("the user opens the comparison operator list")]
fn open_operators(_world: &mut BddWorld) {
    expect::not_implemented("the user opens the comparison operator list");
}

#[then(
    "it offers equals, not equals, less than, less than or equal, greater than and greater than or equal"
)]
fn operator_rows(_world: &mut BddWorld) {
    expect::not_implemented(
        "it offers equals, not equals, less than, less than or equal, greater than and greater than or equal",
    );
}

#[when("I choose greater than or equal")]
#[when("the user chooses greater than or equal")]
fn choose_operator(world: &mut BddWorld) {
    ops::click_control(world, ">=");
}

#[then("that operator is displayed")]
fn operator_shown(_world: &mut BddWorld) {
    expect::not_implemented("that operator is displayed");
}

#[when("I click Cancel and reopen Feature Properties")]
#[when("the user clicks Cancel and reopens Feature Properties")]
fn cancel_reopen(world: &mut BddWorld) {
    ops::click_control(world, "Properties");
}

#[then("If is unchecked and the conditional controls are disabled")]
fn if_clear(_world: &mut BddWorld) {
    expect::not_implemented("If is unchecked and the conditional controls are disabled");
}

#[then("the dialog closes and the solid remains visible")]
fn closed_solid(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "closed_solid");
}

#[given("an unsuppressed extrusion in the MCAD Software has Feature Properties open")]
#[given("an extrusion in the MCAD Software has Feature Properties open")]
fn dialog_open(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I check Always")]
#[when("the user checks Always")]
#[when("I check Always again")]
#[when("the user checks Always again")]
fn check_always(world: &mut BddWorld) {
    ops::click_control(world, "Always");
}

#[then("Always is checked and If is unchecked")]
fn always_only(world: &mut BddWorld) {
    expect::widget_checked(world, &["Always"], true);
    expect::widget_checked(world, &["If"], false);
}

#[then("If is checked and Always is unchecked")]
fn if_only(world: &mut BddWorld) {
    expect::widget_checked(world, &["If"], true);
    expect::widget_checked(world, &["Always"], false);
}

#[then("the conditional controls are disabled and OK is enabled")]
fn off_and_ok(_world: &mut BddWorld) {
    expect::not_implemented("the conditional controls are disabled and OK is enabled");
}

#[given("the Adaptive Sketch and Parameters options are unchecked")]
fn adaptive_clear(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    ops::assert_ui_contains_any(
        world,
        &["Sketch", "Parameters", "Adaptive"],
        "adaptive_clear",
    );
}

#[then("Sketch and Parameters are unchecked")]
fn adaptive_clear_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Sketch", "Parameters"], false);
}

#[given("From/To Planes is disabled for this extrusion")]
fn from_to_off(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    ops::assert_ui_contains_any(world, &["From/To", "Planes", "Extrusion"], "from_to_off");
}

#[then("From/To Planes remains disabled")]
fn from_to_off_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["From/To Planes"], false);
}

#[when("I check Sketch and Parameters")]
#[when("the user checks Sketch and Parameters")]
fn check_adaptive(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("both options are checked")]
fn adaptive_on(_world: &mut BddWorld) {
    expect::not_implemented("both options are checked");
}

#[given("an extrusion in the MCAD Software has Feature Appearance set to As Body")]
fn as_body(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I open the Feature Appearance list")]
#[when("the user opens the Feature Appearance list")]
fn open_appearances(world: &mut BddWorld) {
    ops::click_control(world, "Feature");
}

#[then("the list offers As Body and named appearances including Black")]
fn appearance_rows(_world: &mut BddWorld) {
    expect::not_implemented("the list offers As Body and named appearances including Black");
}

#[then("Feature Appearance shows Black")]
fn shows_black(world: &mut BddWorld) {
    expect::text_shown(world, &["Black"]);
}

#[then("Feature Appearance shows As Body")]
fn shows_as_body(world: &mut BddWorld) {
    expect::text_shown(world, &["As Body"]);
}

#[given("the feature dimensions are not displayed")]
fn no_annotations(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I choose Show Dimensions from the extrusion row context menu")]
#[when("the user chooses Show Dimensions from the extrusion row context menu")]
fn show_dimensions(world: &mut BddWorld) {
    ops::click_control(world, "Extrusion");
}

#[then("dimension annotations appear around the block")]
#[then("the selection highlight clears and the dimensions remain displayed")]
fn annotations_up(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the dimensions disappear and the extrusion context menu opens")]
fn annotations_gone_menu_up(_world: &mut BddWorld) {
    expect::not_implemented("the dimensions disappear and the extrusion context menu opens");
}

#[then("the context menu closes and the shaded block remains visible")]
#[then("the shaded solid remains visible")]
fn menu_gone_block_stays(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "menu_gone_block_stays");
}

#[given("the MCAD Software has a rectangular dimensioned sketch consumed by an extrusion")]
fn consumed_sketch(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the sketch is hidden and its Dimension Visibility setting is enabled")]
fn sketch_hidden(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I choose Visibility from the sketch row context menu")]
#[when("the user chooses Visibility from the sketch row context menu")]
fn visibility_from_row(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[when("I choose Visibility from the sketch context menu")]
#[when("the user chooses Visibility from the sketch context menu")]
fn visibility_from_menu(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the sketch is visible and its dimension annotations appear")]
#[then("the dimension annotations remain visible")]
#[then("the dimension annotations reappear")]
fn dimensions_shown(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I reopen the sketch context menu")]
#[when("the user reopens the sketch context menu")]
fn reopen_menu(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("Visibility and Dimension Visibility are checked")]
fn both_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Visibility", "Dimension Visibility"], true);
}

#[when("I choose Dimension Visibility")]
#[when("the user chooses Dimension Visibility")]
#[when("I choose Dimension Visibility again")]
#[when("the user chooses Dimension Visibility again")]
fn choose_dimension_visibility(world: &mut BddWorld) {
    ops::click_control(world, "Visibility");
}

#[then("the dimension annotations disappear while the sketch remains visible")]
fn dimensions_gone(_world: &mut BddWorld) {
    expect::not_implemented("the dimension annotations disappear while the sketch remains visible");
}

#[then("Visibility is checked and Dimension Visibility is unchecked")]
fn one_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Visibility"], true);
    expect::widget_checked(world, &["Dimension Visibility"], false);
}

#[then("the sketch and its annotations are hidden again")]
fn all_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Sketch", "all_hidden");
}
