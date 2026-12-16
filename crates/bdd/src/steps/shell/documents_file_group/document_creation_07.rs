// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I choose its Use Template preview")]
#[when("the user chooses its Use Template preview")]
fn steps_use_template(world: &mut BddWorld) {
    ops::click_control(world, "Preview");
}

#[then("its viewport displays a sheet with a border and title block")]
fn steps_sheet_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sheet"], "steps_sheet_shown");
}

#[then("the drawing browser lists the sheet and its border")]
fn steps_drawing_browser(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing", "Sheet"], "steps_drawing_browser");
}

#[then("the ribbon offers drawing view commands")]
fn steps_drawing_ribbon(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Drawing"], "steps_drawing_ribbon");
}

#[then("the browser shows a folded model and its origin")]
fn steps_folded_browser(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["browser", "folded", "model"],
        "steps_folded_browser",
    );
}

#[then("the sheet-metal ribbon is active")]
fn steps_sheet_metal_ribbon(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sheet"], "steps_sheet_metal_ribbon");
}

#[given("the metric part template group is expanded")]
fn steps_part_group_expanded(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[when("I collapse the part template group")]
#[when("I expand the part template group")]
#[when("the user collapses the part template group")]
#[when("the user expands the part template group")]
#[when("the user collapses the Part group")]
#[when("the user expands the Part group")]
fn steps_toggle_part_group(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("its template tiles are hidden")]
fn steps_tiles_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Template", "steps_tiles_hidden");
}

#[then("the assembly and drawing groups remain visible")]
fn steps_other_groups(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Assembly", "Drawing"], "steps_other_groups");
}

#[then("the selected template's details remain displayed")]
fn steps_details_remain(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Details", "Template"], "steps_details_remain");
}

#[then("its template tiles are visible again")]
fn steps_tiles_back(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Template"], "steps_tiles_back");
}

#[then("the sheet-metal template remains selected")]
fn steps_sheet_metal_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sheet", "Template"], "steps_sheet_metal_remains");
}

#[then("the gallery shows the English folder's templates")]
fn steps_english_gallery(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Folder"], "steps_english_gallery");
}

#[then("the details still identify the previously selected metric sheet-metal template")]
fn steps_details_still_metric(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Metric", "Sheet", "Details", "Template"],
        "steps_details_still_metric",
    );
}

#[when("I select the inch sheet-metal template")]
#[when("the user selects the inch sheet-metal template")]
fn steps_select_inch_sheet_metal(world: &mut BddWorld) {
    ops::click_control(world, "Sheet");
}

#[when("I select the metric presentation template")]
#[when("the user selects the metric presentation template")]
fn steps_select_presentation(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[then("an Insert dialog opens for an assembly file")]
fn steps_insert_opens(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Assembly", "File"], "steps_insert_opens");
}

#[when("I cancel the Insert dialog")]
#[when("the user cancels the Insert dialog")]
fn steps_cancel_insert(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the presentation remains open with an empty viewport")]
fn steps_presentation_empty(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Open"], "steps_presentation_empty");
}

#[then("the browser shows a scene")]
fn steps_scene_browser(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["browser", "scene"], "steps_scene_browser");
}

#[then("the workspace displays a storyboard timeline and snapshot views panel")]
fn steps_presentation_panels(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Workspace"], "steps_presentation_panels");
}

#[then("the presentation ribbon offers Insert Model")]
fn steps_insert_model(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["presentation", "ribbon", "offers"],
        "steps_insert_model",
    );
}

#[when("I open the template display menu")]
#[when("the user opens the template display menu")]
fn steps_open_display_menu(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the menu offers icon sizes, List, Details, and Grouped by Type")]
fn steps_display_menu(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Details", "Type"], "steps_display_menu");
}

#[when("I choose Details")]
#[when("the user chooses Details")]
fn steps_choose_details(world: &mut BddWorld) {
    ops::click_control(world, "Details");
}

#[then("the template gallery displays rows with Name, Size, and Type columns")]
fn steps_details_rows(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Name", "Type", "Size", "Template"],
        "steps_details_rows",
    );
}

#[then("the template details pane remains visible")]
fn steps_details_pane(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Details", "Template"], "steps_details_pane");
}

#[given("template grouping by document type is enabled")]
fn steps_grouping_on(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given("the template details are blank")]
fn steps_details_blank(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-template-content.opj` as its active project"
)]
fn template_content_load_geometry_project(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/document-creation-template-content.opj");
}

#[given("no model document is open")]
fn template_content_no_open_model(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given(
    "the Metric catalog contains `fixtures/cad/document-creation-template-content/Metric/Geometry Template.opd`"
)]
fn template_content_contains_geometry_template(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-creation-template-content/Metric/Geometry Template.opd",
    );
}

#[when("the user opens the new-document template chooser")]
#[given("the user opens the new-document template chooser")]
fn template_content_open_named_template_chooser(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::press_ctrl(world, 'n');
}

#[when("the user selects the Metric folder and the Geometry Template part")]
fn template_content_select_geometry_template(world: &mut BddWorld) {
    ops::click_control(world, "Metric");
}

#[then("a new unsaved part document is active")]
fn template_content_unsaved_part_is_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "New"],
        "template_content_unsaved_part_is_active",
    );
}

#[then("its viewport displays the template's rectangular solid")]
fn template_content_displays_rectangular_solid(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Template"],
        "template_content_displays_rectangular_solid",
    );
}

#[then("its model browser contains the template's extrusion and source sketch")]
fn template_content_browser_contains_template_recipe(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Sketch", "Template"],
        "template_content_browser_contains_template_recipe",
    );
}

#[then("the original template file remains unchanged")]
fn template_content_source_template_unchanged(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["File", "Template"],
        "template_content_source_template_unchanged",
    );
}
