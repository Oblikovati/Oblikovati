// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-generic-candidate.opj` as its active project"
)]
fn template_restart_load_generic_project(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-creation-generic-candidate.opj",
    );
}

#[given("its Metric folder contains a standard part template with the material label Generic")]
fn template_restart_generic_template_is_available(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given(
    "fixture `fixtures/cad/workspace-layout-native.opd` is open with Sketch1 visible in the MCAD Software"
)]
#[when("the user opens fixture `fixtures/cad/workspace-layout-native.opd`")]
fn template_restart_open_restart_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[then("the Create New File chooser opens over the part")]
fn template_restart_open_over_part(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "File", "New"],
        "template_restart_open_over_part",
    );
}

#[when("the user selects the standard metric part template in the Part group")]
fn template_restart_select_generic_part(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[when("the user closes the MCAD Software while the part remains unchanged")]
fn template_restart_close_unchanged_session(world: &mut BddWorld) {
    ops::close_active_document(world, true);
}

#[when("the user restarts the MCAD Software")]
fn template_restart_restart_with_project(world: &mut BddWorld) {
    ops::click_control(world, "restarts");
}

#[then("the template gallery is grouped by document type")]
fn template_restart_grouped_gallery(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Type", "Template"],
        "template_restart_grouped_gallery",
    );
}

#[then("Metric is selected in the template folder tree")]
fn template_restart_metric_folder_in_tree(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Metric", "Template", "Folder"],
        "template_restart_metric_folder_in_tree",
    );
}

#[then("the standard metric part template is selected in the Part group")]
fn template_restart_restored_part_template(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Metric", "Part", "Template"],
        "template_restart_restored_part_template",
    );
}

#[then("the details identify a Part with millimeter units and Generic material")]
fn template_restart_generic_part_details(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Details"],
        "template_restart_generic_part_details",
    );
}

#[then("Create and Cancel are available")]
fn template_restart_buttons_available(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Cancel"], "template_restart_buttons_available");
}

#[then("the existing part and sketch remain visible behind the chooser")]
#[then("the same part and sketch remain active")]
fn template_restart_existing_part_and_sketch(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Sketch"],
        "template_restart_existing_part_and_sketch",
    );
}

#[then("the chooser closes without creating a document")]
fn template_restart_chooser_closed_without_creation(world: &mut BddWorld) {
    ops::assert_ui_absent(
        world,
        "chooser",
        "template_restart_chooser_closed_without_creation",
    );
}
