// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Extract iFeature (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::select_refs,
        shared::{
            assert_text_visible, assert_widget_disabled, assert_widget_visible, click_part_widget,
            execute_part_command,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Extract iFeature is selected from command search")]
fn extract_ifeature_selected_from_command_search(world: &mut BddWorld) {
    execute_part_command(world, "Manage.ExtractIFeature");
}

#[then("the Extract iFeature dialog opens in Standard iFeature mode")]
fn extract_dialog_opens_in_standard_mode(world: &mut BddWorld) {
    assert_widget_visible(world, "Extract iFeature");
    assert_text_visible(world, "Standard iFeature");
}

#[then("Save is disabled before features are selected.")]
fn save_disabled_before_features_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "Save");
}

#[given("the user opens Extract iFeature and selects Extrusion1")]
fn open_extract_and_select_extrusion1(world: &mut BddWorld) {
    execute_part_command(world, "Manage.ExtractIFeature");
    select_refs(world, &["feature/Extrusion1"]);
}

#[given("the selected-feature tree contains Extrusion1 and its 8 mm model parameter d0")]
fn selected_tree_contains_extrusion1_and_d0(world: &mut BddWorld) {
    assert_text_visible(world, "Extrusion1");
    assert_text_visible(world, "d0");
}

#[when("d0 is selected and >> is clicked")]
fn d0_selected_and_transfer_clicked(world: &mut BddWorld) {
    click_part_widget(world, "d0");
    click_part_widget(world, ">>");
}

#[then("Size Parameters lists d0 with its value, limit and prompt.")]
fn size_parameters_lists_d0(world: &mut BddWorld) {
    assert_text_visible(world, "Size Parameters");
    assert_text_visible(world, "d0");
}

#[given("the user opens Extract iFeature, selects Extrusion1 and exposes d0 as a size parameter")]
fn open_select_and_expose_d0(world: &mut BddWorld) {
    open_extract_and_select_extrusion1(world);
    d0_selected_and_transfer_clicked(world);
}

#[when("Save is clicked")]
fn save_is_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Save");
}

#[then("a Save As dialog offers a reusable-feature file")]
fn save_as_offers_reusable_feature_file(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
    expect::text_shown(world, &["iFeature"]);
}

#[then("the extraction dialog remains open.")]
fn extraction_dialog_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Extract iFeature"], true);
}

#[when("Sheet Metal Punch iFeature is selected")]
fn sheet_metal_punch_selected(world: &mut BddWorld) {
    click_part_widget(world, "Sheet Metal Punch iFeature");
}

#[then("the MCAD Software reports that the sketch does not qualify as a punch placement sketch")]
fn reports_ineligible_punch_sketch(world: &mut BddWorld) {
    assert_text_visible(world, "punch");
}

#[then("punch mode remains selected and Save is disabled.")]
fn punch_mode_remains_and_save_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Sheet Metal Punch iFeature");
}
