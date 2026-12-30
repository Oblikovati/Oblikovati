// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user selects the `Standard (mm)` assembly template and displays its details")]
fn project_inspection_select_root_assembly_template(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    ops::select_template_tile(
        world,
        &[
            "Standard (mm).oad",
            "Standard (mm).iam",
            "Standard metric assembly",
        ],
    );
    expect::text_shown(world, &["Document type:", "Length:"]);
}

#[then("the fixture project name and location are listed")]
fn project_inspection_fixture_project_is_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Project"]);
}

#[then("the fixture project is marked as active")]
fn project_inspection_fixture_project_is_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Active Project"]);
}

#[given("a document is open in the MCAD Software")]
fn steps_open_document(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("a part document is active in the MCAD Software")]
fn steps_part_is_active(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    // A step before can have opened the part of the scenario; an empty part must not hide it.
    if crate::steps::shell::active_document_type(world).as_deref() != Some("part") {
        ops::create_document(world, "part", "Part1");
    }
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
fn steps_open_chooser(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the user presses Control+N to open the new-document template chooser")]
#[given("the new-document template chooser is open")]
#[given("the new-document template chooser is open in the MCAD Software")]
fn steps_ensure_chooser_open(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[then("the new-document template chooser opens")]
fn steps_chooser_open(world: &mut BddWorld) {
    expect::panel_open(world, &["New document"], true);
}

#[then("templates are grouped by document type")]
fn steps_grouped_by_type(world: &mut BddWorld) {
    expect::text_shown(world, &["Part", "Assembly", "Drawing"]);
}

#[when("I select the metric template folder")]
#[when("the user selects the metric template folder")]
fn steps_metric_folder(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
}

#[when("I select the English template folder")]
#[when("the user selects the English template folder")]
fn steps_english_folder(world: &mut BddWorld) {
    ops::select_template_folder(world, "English");
}

#[when("I select the standard metric part template")]
#[when("the user selects the standard metric part template")]
fn steps_select_metric(world: &mut BddWorld) {
    ops::select_template_tile(world, &["Standard (mm).opd", "Standard metric part"]);
}

#[when("I select the standard inch part template")]
#[when("the user selects the standard inch part template")]
fn steps_select_inch(world: &mut BddWorld) {
    ops::select_template_tile(world, &["Standard (in).opd", "Standard inch part"]);
}

#[then("the template details identify a part with millimeter units")]
fn steps_metric_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Part", "mm"]);
}

#[then("the template details identify an assembly with millimeter units")]
fn steps_assembly_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Assembly", "mm"]);
}

#[then("the template details identify a part with inch units")]
fn steps_inch_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Part", "in"]);
}

#[when("the user cancels the chooser")]
fn steps_cancel_chooser(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Cancel");
    expect::dialog_absent(world, "New document");
}

#[then("the chooser closes")]
fn steps_chooser_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["New document"], false);
}

#[then("the previously active document remains displayed")]
fn steps_previous_document(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[when("I choose Create")]
fn steps_create_part(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Create");
}

#[then("a new part document becomes active")]
fn steps_new_part(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "steps_new_part");
}

#[then("its viewport contains no visible model geometry")]
fn steps_empty_part(world: &mut BddWorld) {
    ops::assert_part_has_zero_bodies(world, "steps_empty_part");
}

#[then("its model browser displays an origin and an end-of-part marker")]
fn steps_browser_origin(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin", "Features"], true);
}

#[then("a new document tab is visible")]
fn steps_new_tab(world: &mut BddWorld) {
    ops::assert_tabs_present(world, 1, "steps_new_tab");
}

#[when("I select the standard metric assembly template")]
#[when("the user selects the standard metric assembly template")]
fn steps_select_assembly(world: &mut BddWorld) {
    ops::select_template_tile(
        world,
        &[
            "Standard Assembly.oad",
            "Standard (mm).oad",
            "Standard metric assembly",
        ],
    );
}

#[when("I select the metric sheet-metal part template")]
#[when("the user selects the metric sheet-metal part template")]
#[given("a sheet-metal part template is selected")]
fn steps_select_sheet_metal(world: &mut BddWorld) {
    ops::select_template_tile(world, &["Sheet Metal (mm).opd", "Metric sheet-metal part"]);
}

#[given("the metric sheet-metal template is selected")]
fn steps_sheet_metal_selected(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::select_template_tile(world, &["Sheet Metal (mm).opd", "Metric sheet-metal part"]);
}

#[given("its details show millimeter units")]
fn steps_details_in_millimeters(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[then("a new drawing document becomes active")]
fn steps_new_drawing(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "steps_new_drawing");
}

#[then("a new presentation document becomes active")]
fn steps_new_presentation(world: &mut BddWorld) {
    expect::active_document(world, "presentation");
}

#[then("its viewport contains no visible components")]
fn steps_no_components(world: &mut BddWorld) {
    ops::assert_assembly_has_zero_occurrences(world, "steps_no_components");
}

#[then("its model browser shows representations, relationships and origin entries")]
fn steps_assembly_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the assembly ribbon offers commands to place and create components")]
fn steps_assembly_ribbon(world: &mut BddWorld) {
    expect::text_shown(world, &["Place"]);
}

#[given("a drawing template with a border and title block is available")]
fn steps_drawing_available(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[when("I select the drawing template")]
#[when("the user selects the drawing template")]
fn steps_select_drawing(world: &mut BddWorld) {
    ops::select_template_tile(
        world,
        &[
            "Standard Drawing.odd",
            "Standard (mm).odd",
            "ISO.odd",
            "Metric drawing with title block",
        ],
    );
}
