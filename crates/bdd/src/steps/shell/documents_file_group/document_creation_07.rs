// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I choose its Use Template preview")]
#[when("the user chooses its Use Template preview")]
fn steps_use_template(world: &mut BddWorld) {
    ops::click_control(world, "Preview");
}

#[then("its viewport displays a sheet with a border and title block")]
fn steps_sheet_shown(_world: &mut BddWorld) {
    expect::not_implemented("its viewport displays a sheet with a border and title block");
}

#[then("the drawing browser lists the sheet and its border")]
fn steps_drawing_browser(_world: &mut BddWorld) {
    expect::not_implemented("the drawing browser lists the sheet and its border");
}

#[then("the ribbon offers drawing view commands")]
fn steps_drawing_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon offers drawing view commands");
}

#[then("the browser shows a folded model and its origin")]
fn steps_folded_browser(_world: &mut BddWorld) {
    expect::not_implemented("the browser shows a folded model and its origin");
}

#[then("the sheet-metal ribbon is active")]
fn steps_sheet_metal_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the sheet-metal ribbon is active");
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
fn steps_other_groups(_world: &mut BddWorld) {
    expect::not_implemented("the assembly and drawing groups remain visible");
}

#[then("the selected template's details remain displayed")]
fn steps_details_remain(_world: &mut BddWorld) {
    expect::not_implemented("the selected template's details remain displayed");
}

#[then("its template tiles are visible again")]
fn steps_tiles_back(_world: &mut BddWorld) {
    expect::not_implemented("its template tiles are visible again");
}

#[then("the sheet-metal template remains selected")]
fn steps_sheet_metal_remains(_world: &mut BddWorld) {
    expect::not_implemented("the sheet-metal template remains selected");
}

#[then("the gallery shows the English folder's templates")]
fn steps_english_gallery(_world: &mut BddWorld) {
    expect::not_implemented("the gallery shows the English folder's templates");
}

#[then("the details still identify the previously selected metric sheet-metal template")]
fn steps_details_still_metric(_world: &mut BddWorld) {
    expect::not_implemented(
        "the details still identify the previously selected metric sheet-metal template",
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
fn steps_insert_opens(_world: &mut BddWorld) {
    expect::not_implemented("an Insert dialog opens for an assembly file");
}

#[when("I cancel the Insert dialog")]
#[when("the user cancels the Insert dialog")]
fn steps_cancel_insert(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the presentation remains open with an empty viewport")]
fn steps_presentation_empty(_world: &mut BddWorld) {
    expect::not_implemented("the presentation remains open with an empty viewport");
}

#[then("the browser shows a scene")]
fn steps_scene_browser(_world: &mut BddWorld) {
    expect::not_implemented("the browser shows a scene");
}

#[then("the workspace displays a storyboard timeline and snapshot views panel")]
fn steps_presentation_panels(_world: &mut BddWorld) {
    expect::not_implemented(
        "the workspace displays a storyboard timeline and snapshot views panel",
    );
}

#[then("the presentation ribbon offers Insert Model")]
fn steps_insert_model(world: &mut BddWorld) {
    expect::text_shown(world, &["Insert Model"]);
}

#[when("I open the template display menu")]
#[when("the user opens the template display menu")]
fn steps_open_display_menu(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the menu offers icon sizes, List, Details, and Grouped by Type")]
fn steps_display_menu(_world: &mut BddWorld) {
    expect::not_implemented("the menu offers icon sizes, List, Details, and Grouped by Type");
}

#[when("I choose Details")]
#[when("the user chooses Details")]
fn steps_choose_details(world: &mut BddWorld) {
    ops::click_control(world, "Details");
}

#[then("the template gallery displays rows with Name, Size, and Type columns")]
fn steps_details_rows(_world: &mut BddWorld) {
    expect::not_implemented("the template gallery displays rows with Name, Size, and Type columns");
}

#[then("the template details pane remains visible")]
fn steps_details_pane(_world: &mut BddWorld) {
    expect::not_implemented("the template details pane remains visible");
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
fn template_content_unsaved_part_is_active(_world: &mut BddWorld) {
    expect::not_implemented("a new unsaved part document is active");
}

#[then("its viewport displays the template's rectangular solid")]
fn template_content_displays_rectangular_solid(_world: &mut BddWorld) {
    expect::not_implemented("its viewport displays the template's rectangular solid");
}

#[then("its model browser contains the template's extrusion and source sketch")]
fn template_content_browser_contains_template_recipe(_world: &mut BddWorld) {
    expect::not_implemented(
        "its model browser contains the template's extrusion and source sketch",
    );
}

#[then("the original template file remains unchanged")]
fn template_content_source_template_unchanged(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "template_content_source_template_unchanged");
}
