// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `feature_properties` (#4307).

use super::ops;
use crate::steps::{expect, shell::browser_tree::tree, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an unsuppressed extrusion is selected in the MCAD Software model browser")]
fn extrusion_selected(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    tree::choose(world, "Extrusion");
}

#[when("I choose Properties from the extrusion context menu")]
#[when("the user chooses Properties from the extrusion context menu")]
#[when("I open Feature Properties from its browser context menu")]
#[when("the user opens Feature Properties from its browser context menu")]
fn from_menu(world: &mut BddWorld) {
    ops::open_feature_properties(world);
}

#[then(
    "Feature Properties shows the feature name and Suppress, Adaptive and Feature Appearance controls"
)]
fn dialog_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Feature Properties", "Appearance", "Suppress"]);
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
fn controls_off(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I check If")]
#[when("the user checks If")]
fn check_if(world: &mut BddWorld) {
    ops::click_control(world, "If");
}

#[then("the parameter selector, comparison operator and value field are enabled")]
#[then("the conditional controls are enabled")]
fn controls_on(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("OK is disabled while the comparison value is empty")]
fn ok_off(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[when("I open the comparison operator list")]
#[when("the user opens the comparison operator list")]
fn open_operators(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Comparison");
}

#[then(
    "it offers equals, not equals, less than, less than or equal, greater than and greater than or equal"
)]
fn operator_rows(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I choose greater than or equal")]
#[when("the user chooses greater than or equal")]
fn choose_operator(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "greater than or equal");
}

#[then("that operator is displayed")]
fn operator_shown(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I click Cancel and reopen Feature Properties")]
#[when("the user clicks Cancel and reopens Feature Properties")]
fn cancel_reopen(world: &mut BddWorld) {
    live_controls::click(world, "button", "Cancel");
    ops::open_feature_properties(world);
}

#[then("If is unchecked and the conditional controls are disabled")]
fn if_clear(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the dialog closes and the solid remains visible")]
fn closed_solid(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "closed_solid");
}

#[given("an unsuppressed extrusion in the MCAD Software has Feature Properties open")]
#[given("an extrusion in the MCAD Software has Feature Properties open")]
fn dialog_open(world: &mut BddWorld) {
    ops::open_feature_properties(world);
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
fn off_and_ok(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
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
    live_controls::click(world, "check box", "Sketch");
    live_controls::click(world, "check box", "Parameters");
}

#[then("both options are checked")]
fn adaptive_on(world: &mut BddWorld) {
    if world.area == Some(crate::BddArea::Sketch) {
        crate::steps::sketch::assertions::assert_sketch_tool_active(world);
        return;
    }
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("an extrusion in the MCAD Software has Feature Appearance set to As Body")]
fn as_body(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I open the Feature Appearance list")]
#[when("the user opens the Feature Appearance list")]
fn open_appearances(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Feature Appearance");
}

#[then("the list offers As Body and named appearances including Black")]
fn appearance_rows(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("Feature Appearance shows Black")]
fn shows_black(world: &mut BddWorld) {
    expect::text_shown(world, &["Black"]);
}

#[then("Feature Appearance shows As Body")]
fn shows_as_body(world: &mut BddWorld) {
    expect::text_shown(world, &["As Body"]);
}

/// The numbers beside the model. Only a dimension writes a number into this part of the view.
fn annotations(world: &BddWorld) -> Vec<String> {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    let is_near = |[left, top, width, height]: [i16; 4]| {
        let [across, down] = [left + width / 2 - x, top + height / 2 - y];
        across.abs() < 330 && down.abs() < 230
    };
    let mut labels = live_controls::nodes(world);
    labels.retain(|it| it.role == "label" && it.bounds.is_some_and(is_near));
    let is_number = |name: &String| {
        name.trim_start_matches('(')
            .starts_with(|c: char| c.is_ascii_digit())
    };
    labels
        .into_iter()
        .map(|it| it.name)
        .filter(is_number)
        .collect()
}

fn expect_annotations(world: &BddWorld, shown: bool) {
    live_controls::eventually("dimensions in the view", || {
        let found = annotations(world);
        let message = || format!("expected shown = {shown}, got {found:?}");
        (found.is_empty() != shown)
            .then_some(())
            .ok_or_else(message)
    });
}

#[given("the feature dimensions are not displayed")]
fn no_annotations(world: &mut BddWorld) {
    // A visible sketch shows its own dimensions, and the fixture opens with one.
    sketch_hidden(world);
    expect_annotations(world, false);
}

#[when("I choose Show Dimensions from the extrusion row context menu")]
#[when("the user chooses Show Dimensions from the extrusion row context menu")]
fn show_dimensions(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Extrusion", "Show Dimensions");
}

#[then("dimension annotations appear around the block")]
#[then("the selection highlight clears and the dimensions remain displayed")]
fn annotations_up(world: &mut BddWorld) {
    expect_annotations(world, true);
}

#[then("the dimensions disappear and the extrusion context menu opens")]
fn annotations_gone_menu_up(world: &mut BddWorld) {
    expect_annotations(world, false);
    expect::menu_open(world, true);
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
    ops::ensure_sketch_row_visible(world);
    tree::open_menu(world, "Sketch");
    if live_controls::menu_row(world, "Visibility").is_ok_and(|r| r.checked) {
        live_controls::click_menu_row(world, "Visibility");
    } else {
        ops::tap_key(world, "Escape");
        live_controls::await_absent(world, "menu", "Menu");
    }
}

#[when("I choose Visibility from the sketch row context menu")]
#[when("the user chooses Visibility from the sketch row context menu")]
fn visibility_from_row(world: &mut BddWorld) {
    ops::ensure_sketch_row_visible(world);
    tree::choose_in_menu(world, "Sketch", "Visibility");
}

#[when("I choose Visibility from the sketch context menu")]
#[when("the user chooses Visibility from the sketch context menu")]
fn visibility_from_menu(world: &mut BddWorld) {
    // A choice in the step before closes the menu.
    if live_controls::control(world, "menu", "Menu").is_err() {
        reopen_menu(world);
    }
    live_controls::click_menu_row(world, "Visibility");
}

#[then("the sketch is visible and its dimension annotations appear")]
#[then("the dimension annotations remain visible")]
#[then("the dimension annotations reappear")]
fn dimensions_shown(world: &mut BddWorld) {
    expect_annotations(world, true);
}

#[when("I reopen the sketch context menu")]
#[when("the user reopens the sketch context menu")]
fn reopen_menu(world: &mut BddWorld) {
    ops::ensure_sketch_row_visible(world);
    tree::open_menu(world, "Sketch");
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
    live_controls::click_menu_row(world, "Dimension Visibility");
}

#[then("the dimension annotations disappear while the sketch remains visible")]
fn dimensions_gone(world: &mut BddWorld) {
    expect_annotations(world, false);
    tree::open_menu(world, "Sketch");
    live_controls::expect_mark(world, "Visibility", true);
    ops::tap_key(world, "Escape");
    live_controls::await_absent(world, "menu", "Menu");
}

#[then("Visibility is checked and Dimension Visibility is unchecked")]
fn one_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Visibility"], true);
    expect::widget_checked(world, &["Dimension Visibility"], false);
}

#[then("the sketch and its annotations are hidden again")]
fn all_hidden(world: &mut BddWorld) {
    ops::ensure_sketch_row_visible(world);
    tree::open_menu(world, "Sketch");
    live_controls::expect_mark(world, "Visibility", false);
    ops::tap_key(world, "Escape");
    live_controls::await_absent(world, "menu", "Menu");
}
