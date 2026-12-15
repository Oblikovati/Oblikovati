// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/assembly-template-fixture.opj` as its active project"
)]
fn project_inspection_load_assembly_template_project(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "project_inspection.load_assembly_template_project.194",
    );
}

#[given("the user selects the `Standard (mm)` assembly template and displays its details")]
fn project_inspection_select_root_assembly_template(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "project_inspection.select_root_assembly_template.195",
    );
}

#[then("the fixture project name and location are listed")]
fn project_inspection_fixture_project_is_listed(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "project_inspection.fixture_project_is_listed.196",
    );
}

#[then("the fixture project is marked as active")]
fn project_inspection_fixture_project_is_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "project_inspection.fixture_project_is_active.197",
    );
}

#[given("a document is open in the MCAD Software")]
fn steps_open_document(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.open_document.198");
}

#[given("a part document is active in the MCAD Software")]
fn steps_part_is_active(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.part_is_active.199");
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with `Sketch1` visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is active with `Sketch1` visible in the MCAD Software"
)]
fn steps_open_part_with_visible_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "steps.open_part_with_visible_sketch.200",
    );
}

#[when("I press Control+N")]
#[when("the user presses Control+N")]
#[given("the user presses Control+N to open the new-document template chooser")]
fn steps_open_chooser(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.open_chooser.201");
}

#[given("the new-document template chooser is open")]
#[given("the new-document template chooser is open in the MCAD Software")]
fn steps_ensure_chooser_open(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.ensure_chooser_open.202");
}

#[then("the new-document template chooser opens")]
fn steps_chooser_open(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.chooser_open.203");
}

#[then("templates are grouped by document type")]
fn steps_grouped_by_type(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.grouped_by_type.204");
}

#[when("I select the metric template folder")]
#[when("the user selects the metric template folder")]
fn steps_metric_folder(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.metric_folder.205");
}

#[when("I select the English template folder")]
#[when("the user selects the English template folder")]
fn steps_english_folder(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.english_folder.206");
}

#[when("I select the standard metric part template")]
#[when("the user selects the standard metric part template")]
fn steps_select_metric(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.select_metric.207");
}

#[when("I select the standard inch part template")]
#[when("the user selects the standard inch part template")]
fn steps_select_inch(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.select_inch.208");
}

#[then("the template details identify a part with millimeter units")]
fn steps_metric_details(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.metric_details.209");
}

#[then("the template details identify an assembly with millimeter units")]
fn steps_assembly_details(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.assembly_details.210");
}

#[then("the template details identify a part with inch units")]
fn steps_inch_details(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.inch_details.211");
}

#[when("I cancel the chooser")]
#[when("the user cancels the chooser")]
fn steps_cancel_chooser(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.cancel_chooser.212");
}

#[then("the chooser closes")]
fn steps_chooser_closed(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.chooser_closed.213");
}

#[then("the previously active document remains displayed")]
fn steps_previous_document(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.previous_document.214");
}

#[when("I choose Create")]
#[when("the user chooses Create")]
fn steps_create_part(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.create_part.215");
}

#[then("a new part document becomes active")]
fn steps_new_part(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.new_part.216");
}

#[then("its viewport contains no visible model geometry")]
fn steps_empty_part(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.empty_part.217");
}

#[then("its model browser displays an origin and an end-of-part marker")]
fn steps_browser_origin(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.browser_origin.218");
}

#[then("a new document tab is visible")]
fn steps_new_tab(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.new_tab.219");
}

#[when("I select the standard metric assembly template")]
#[when("the user selects the standard metric assembly template")]
fn steps_select_assembly(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.select_assembly.220");
}

#[when("I select the metric sheet-metal part template")]
#[when("the user selects the metric sheet-metal part template")]
#[given("a sheet-metal part template is selected")]
fn steps_select_sheet_metal(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.select_sheet_metal.221");
}

#[given("the metric sheet-metal template is selected")]
fn steps_sheet_metal_selected(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.sheet_metal_selected.222");
}

#[given("its details show millimeter units")]
fn steps_details_in_millimeters(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "steps.details_in_millimeters.223",
    );
}

#[then("a new assembly document becomes active")]
fn steps_new_assembly(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.new_assembly.224");
}

#[then("a new drawing document becomes active")]
fn steps_new_drawing(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.new_drawing.225");
}

#[then("a new presentation document becomes active")]
fn steps_new_presentation(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.new_presentation.226");
}

#[then("its viewport contains no visible components")]
fn steps_no_components(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.no_components.227");
}

#[then("its model browser shows representations, relationships and origin entries")]
fn steps_assembly_browser(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.assembly_browser.228");
}

#[then("the assembly ribbon offers commands to place and create components")]
fn steps_assembly_ribbon(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.assembly_ribbon.229");
}

#[given("a drawing template with a border and title block is available")]
fn steps_drawing_available(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.drawing_available.230");
}

#[when("I select the drawing template")]
#[when("the user selects the drawing template")]
fn steps_select_drawing(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.select_drawing.231");
}
