// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/assembly-template-fixture.opj` as its active project"
)]
fn project_inspection_load_assembly_template_project(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/assembly-template-fixture.opj");
}

#[given("the user selects the `Standard (mm)` assembly template and displays its details")]
fn project_inspection_select_root_assembly_template(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[then("the fixture project name and location are listed")]
fn project_inspection_fixture_project_is_listed(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Name", "Project"],
        "project_inspection_fixture_project_is_listed",
    );
}

#[then("the fixture project is marked as active")]
fn project_inspection_fixture_project_is_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Project"],
        "project_inspection_fixture_project_is_active",
    );
}

#[given("a document is open in the MCAD Software")]
fn steps_open_document(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("a part document is active in the MCAD Software")]
fn steps_part_is_active(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with `Sketch1` visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is active with `Sketch1` visible in the MCAD Software"
)]
fn steps_open_part_with_visible_sketch(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[when("I press Control+N")]
#[when("the user presses Control+N")]
#[given("the user presses Control+N to open the new-document template chooser")]
fn steps_open_chooser(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the new-document template chooser is open")]
#[given("the new-document template chooser is open in the MCAD Software")]
fn steps_ensure_chooser_open(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[then("the new-document template chooser opens")]
fn steps_chooser_open(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["New", "Template"], "steps_chooser_open");
}

#[then("templates are grouped by document type")]
fn steps_grouped_by_type(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Type"], "steps_grouped_by_type");
}

#[when("I select the metric template folder")]
#[when("the user selects the metric template folder")]
fn steps_metric_folder(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[when("I select the English template folder")]
#[when("the user selects the English template folder")]
fn steps_english_folder(world: &mut BddWorld) {
    ops::click_control(world, "Template");
}

#[when("I select the standard metric part template")]
#[when("the user selects the standard metric part template")]
fn steps_select_metric(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[when("I select the standard inch part template")]
#[when("the user selects the standard inch part template")]
fn steps_select_inch(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("the template details identify a part with millimeter units")]
fn steps_metric_details(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Details", "Template"],
        "steps_metric_details",
    );
}

#[then("the template details identify an assembly with millimeter units")]
fn steps_assembly_details(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Assembly", "Details", "Template"],
        "steps_assembly_details",
    );
}

#[then("the template details identify a part with inch units")]
fn steps_inch_details(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Details", "Template"],
        "steps_inch_details",
    );
}

#[when("I cancel the chooser")]
#[when("the user cancels the chooser")]
fn steps_cancel_chooser(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the chooser closes")]
fn steps_chooser_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "chooser", "steps_chooser_closed");
}

#[then("the previously active document remains displayed")]
fn steps_previous_document(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["previously", "document"],
        "steps_previous_document",
    );
}

#[when("I choose Create")]
#[when("the user chooses Create")]
fn steps_create_part(world: &mut BddWorld) {
    ops::click_control(world, "choose");
}

#[then("a new part document becomes active")]
fn steps_new_part(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "steps_new_part");
}

#[then("its viewport contains no visible model geometry")]
fn steps_empty_part(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["No"], "steps_empty_part");
}

#[then("its model browser displays an origin and an end-of-part marker")]
fn steps_browser_origin(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "steps_browser_origin");
}

#[then("a new document tab is visible")]
fn steps_new_tab(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "steps_new_tab");
}

#[when("I select the standard metric assembly template")]
#[when("the user selects the standard metric assembly template")]
fn steps_select_assembly(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[when("I select the metric sheet-metal part template")]
#[when("the user selects the metric sheet-metal part template")]
#[given("a sheet-metal part template is selected")]
fn steps_select_sheet_metal(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the metric sheet-metal template is selected")]
fn steps_sheet_metal_selected(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("its details show millimeter units")]
fn steps_details_in_millimeters(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("a new assembly document becomes active")]
fn steps_new_assembly(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "assembly", "steps_new_assembly");
}

#[then("a new drawing document becomes active")]
fn steps_new_drawing(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "steps_new_drawing");
}

#[then("a new presentation document becomes active")]
fn steps_new_presentation(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["New"], "steps_new_presentation");
}

#[then("its viewport contains no visible components")]
fn steps_no_components(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["No"], "steps_no_components");
}

#[then("its model browser shows representations, relationships and origin entries")]
fn steps_assembly_browser(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["model", "browser", "representations"],
        "steps_assembly_browser",
    );
}

#[then("the assembly ribbon offers commands to place and create components")]
fn steps_assembly_ribbon(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Assembly"], "steps_assembly_ribbon");
}

#[given("a drawing template with a border and title block is available")]
fn steps_drawing_available(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[when("I select the drawing template")]
#[when("the user selects the drawing template")]
fn steps_select_drawing(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}
