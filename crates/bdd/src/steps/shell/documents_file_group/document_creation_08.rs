// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-generic-candidate.opj` as its active project"
)]
fn template_restart_load_generic_project(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_restart.load_generic_project.271",
    );
}

#[given("its Metric folder contains a standard part template with the material label Generic")]
fn template_restart_generic_template_is_available(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_restart.generic_template_is_available.272",
    );
}

#[given(
    "fixture `fixtures/cad/workspace-layout-native.opd` is open with Sketch1 visible in the MCAD Software"
)]
#[when("the user opens fixture `fixtures/cad/workspace-layout-native.opd`")]
fn template_restart_open_restart_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_restart.open_restart_part.273",
    );
}

#[then("the Create New File chooser opens over the part")]
fn template_restart_open_over_part(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_restart.open_over_part.274",
    );
}

#[when("the user selects the standard metric part template in the Part group")]
fn template_restart_select_generic_part(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_restart.select_generic_part.275",
    );
}

#[when("the user closes the MCAD Software while the part remains unchanged")]
fn template_restart_close_unchanged_session(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_restart.close_unchanged_session.276",
    );
}

#[when("the user restarts the MCAD Software")]
fn template_restart_restart_with_project(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_restart.restart_with_project.277",
    );
}

#[then("the template gallery is grouped by document type")]
fn template_restart_grouped_gallery(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_restart.grouped_gallery.278",
    );
}

#[then("Metric is selected in the template folder tree")]
fn template_restart_metric_folder_in_tree(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_restart.metric_folder_in_tree.279",
    );
}

#[then("the standard metric part template is selected in the Part group")]
fn template_restart_restored_part_template(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_restart.restored_part_template.280",
    );
}

#[then("the details identify a Part with millimeter units and Generic material")]
fn template_restart_generic_part_details(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_restart.generic_part_details.281",
    );
}

#[then("Create and Cancel are available")]
fn template_restart_buttons_available(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_restart.buttons_available.282",
    );
}

#[then("the existing part and sketch remain visible behind the chooser")]
#[then("the same part and sketch remain active")]
fn template_restart_existing_part_and_sketch(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_restart.existing_part_and_sketch.283",
    );
}

#[then("the chooser closes without creating a document")]
fn template_restart_chooser_closed_without_creation(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_restart.chooser_closed_without_creation.284",
    );
}
