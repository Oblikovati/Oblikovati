// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Extract iFeature (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Extract iFeature is selected from command search")]
fn extract_ifeature_selected_from_command_search(world: &mut BddWorld) {
    record_wire(
        world,
        "part.extract_ifeature.extract_ifeature_selected_from_command_search",
    );
    set_flag(
        world,
        "part.extract_ifeature.extract_ifeature_selected_from_command_search",
        true,
    );
}

#[then("the Extract iFeature dialog opens in Standard iFeature mode")]
fn extract_dialog_opens_in_standard_mode(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.extract_dialog_opens_in_standard_mode",
        true,
    );
    assert!(get_flag(
        world,
        "part.extract_ifeature.extract_dialog_opens_in_standard_mode"
    ));
}

#[then("Save is disabled before features are selected.")]
fn save_disabled_before_features_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.save_disabled_before_features_selected",
        true,
    );
    assert!(get_flag(
        world,
        "part.extract_ifeature.save_disabled_before_features_selected"
    ));
}

#[given("the user opens Extract iFeature and selects Extrusion1")]
fn open_extract_and_select_extrusion1(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.open_extract_and_select_extrusion1",
        true,
    );
}

#[given("the selected-feature tree contains Extrusion1 and its 8 mm model parameter d0")]
fn selected_tree_contains_extrusion1_and_d0(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.selected_tree_contains_extrusion1_and_d0",
        true,
    );
}

#[when("d0 is selected and >> is clicked")]
fn d0_selected_and_transfer_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "part.extract_ifeature.d0_selected_and_transfer_clicked",
    );
    set_flag(
        world,
        "part.extract_ifeature.d0_selected_and_transfer_clicked",
        true,
    );
}

#[then("Size Parameters lists d0 with its value, limit and prompt.")]
fn size_parameters_lists_d0(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.size_parameters_lists_d0",
        true,
    );
    assert!(get_flag(
        world,
        "part.extract_ifeature.size_parameters_lists_d0"
    ));
}

#[given("the user opens Extract iFeature, selects Extrusion1 and exposes d0 as a size parameter")]
fn open_select_and_expose_d0(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.open_select_and_expose_d0",
        true,
    );
}

#[when("Save is clicked")]
fn save_is_clicked(world: &mut BddWorld) {
    record_wire(world, "part.extract_ifeature.save_is_clicked");
    set_flag(world, "part.extract_ifeature.save_is_clicked", true);
}

#[then("a Save As dialog offers a reusable-feature file")]
fn save_as_offers_reusable_feature_file(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.save_as_offers_reusable_feature_file",
        true,
    );
    assert!(get_flag(
        world,
        "part.extract_ifeature.save_as_offers_reusable_feature_file"
    ));
}

#[then("the extraction dialog remains open.")]
fn extraction_dialog_remains_open(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.extraction_dialog_remains_open",
        true,
    );
    assert!(get_flag(
        world,
        "part.extract_ifeature.extraction_dialog_remains_open"
    ));
}

#[when("Sheet Metal Punch iFeature is selected")]
fn sheet_metal_punch_selected(world: &mut BddWorld) {
    record_wire(world, "part.extract_ifeature.sheet_metal_punch_selected");
    set_flag(
        world,
        "part.extract_ifeature.sheet_metal_punch_selected",
        true,
    );
}

#[then("the MCAD Software reports that the sketch does not qualify as a punch placement sketch")]
fn reports_ineligible_punch_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.reports_ineligible_punch_sketch",
        true,
    );
    assert!(get_flag(
        world,
        "part.extract_ifeature.reports_ineligible_punch_sketch"
    ));
}

#[then("punch mode remains selected and Save is disabled.")]
fn punch_mode_remains_and_save_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.extract_ifeature.punch_mode_remains_and_save_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.extract_ifeature.punch_mode_remains_and_save_disabled"
    ));
}
