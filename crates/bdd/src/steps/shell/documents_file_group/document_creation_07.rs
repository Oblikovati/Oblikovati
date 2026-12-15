// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose its Use Template preview")]
#[when("the user chooses its Use Template preview")]
fn steps_use_template(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.use_template.232");
}

#[then("its viewport displays a sheet with a border and title block")]
fn steps_sheet_shown(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.sheet_shown.233");
}

#[then("the drawing browser lists the sheet and its border")]
fn steps_drawing_browser(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.drawing_browser.234");
}

#[then("the ribbon offers drawing view commands")]
fn steps_drawing_ribbon(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.drawing_ribbon.235");
}

#[then("the browser shows a folded model and its origin")]
fn steps_folded_browser(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.folded_browser.236");
}

#[then("the sheet-metal ribbon is active")]
fn steps_sheet_metal_ribbon(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.sheet_metal_ribbon.237");
}

#[given("the metric part template group is expanded")]
fn steps_part_group_expanded(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.part_group_expanded.238");
}

#[when("I collapse the part template group")]
#[when("I expand the part template group")]
#[when("the user collapses the part template group")]
#[when("the user expands the part template group")]
#[when("the user collapses the Part group")]
#[when("the user expands the Part group")]
fn steps_toggle_part_group(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.toggle_part_group.239");
}

#[then("its template tiles are hidden")]
fn steps_tiles_hidden(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.tiles_hidden.240");
}

#[then("the assembly and drawing groups remain visible")]
fn steps_other_groups(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.other_groups.241");
}

#[then("the selected template's details remain displayed")]
fn steps_details_remain(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.details_remain.242");
}

#[then("its template tiles are visible again")]
fn steps_tiles_back(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.tiles_back.243");
}

#[then("the sheet-metal template remains selected")]
fn steps_sheet_metal_remains(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.sheet_metal_remains.244");
}

#[then("the gallery shows the English folder's templates")]
fn steps_english_gallery(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.english_gallery.245");
}

#[then("the details still identify the previously selected metric sheet-metal template")]
fn steps_details_still_metric(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.details_still_metric.246");
}

#[when("I select the inch sheet-metal template")]
#[when("the user selects the inch sheet-metal template")]
fn steps_select_inch_sheet_metal(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "steps.select_inch_sheet_metal.247",
    );
}

#[when("I select the metric presentation template")]
#[when("the user selects the metric presentation template")]
fn steps_select_presentation(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.select_presentation.248");
}

#[then("an Insert dialog opens for an assembly file")]
fn steps_insert_opens(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.insert_opens.249");
}

#[when("I cancel the Insert dialog")]
#[when("the user cancels the Insert dialog")]
fn steps_cancel_insert(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.cancel_insert.250");
}

#[then("the presentation remains open with an empty viewport")]
fn steps_presentation_empty(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.presentation_empty.251");
}

#[then("the browser shows a scene")]
fn steps_scene_browser(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.scene_browser.252");
}

#[then("the workspace displays a storyboard timeline and snapshot views panel")]
fn steps_presentation_panels(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.presentation_panels.253");
}

#[then("the presentation ribbon offers Insert Model")]
fn steps_insert_model(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.insert_model.254");
}

#[when("I open the template display menu")]
#[when("the user opens the template display menu")]
fn steps_open_display_menu(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.open_display_menu.255");
}

#[then("the menu offers icon sizes, List, Details, and Grouped by Type")]
fn steps_display_menu(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.display_menu.256");
}

#[when("I choose Details")]
#[when("the user chooses Details")]
fn steps_choose_details(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.choose_details.257");
}

#[then("the template gallery displays rows with Name, Size, and Type columns")]
fn steps_details_rows(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.details_rows.258");
}

#[then("the template details pane remains visible")]
fn steps_details_pane(world: &mut BddWorld) {
    step_check(world, "document_creation", "steps.details_pane.259");
}

#[given("template grouping by document type is enabled")]
fn steps_grouping_on(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.grouping_on.260");
}

#[given("the template details are blank")]
fn steps_details_blank(world: &mut BddWorld) {
    step_op(world, "document_creation", "steps.details_blank.261");
}

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/document-creation-template-content.opj` as its active project"
)]
fn template_content_load_geometry_project(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_content.load_geometry_project.262",
    );
}

#[given("no model document is open")]
fn template_content_no_open_model(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_content.no_open_model.263",
    );
}

#[given(
    "the Metric catalog contains `fixtures/cad/document-creation-template-content/Metric/Geometry Template.opd`"
)]
fn template_content_contains_geometry_template(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_content.contains_geometry_template.264",
    );
}

#[when("the user opens the new-document template chooser")]
#[given("the user opens the new-document template chooser")]
fn template_content_open_named_template_chooser(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_content.open_named_template_chooser.265",
    );
}

#[when("the user selects the Metric folder and the Geometry Template part")]
fn template_content_select_geometry_template(world: &mut BddWorld) {
    step_op(
        world,
        "document_creation",
        "template_content.select_geometry_template.266",
    );
}

#[then("a new unsaved part document is active")]
fn template_content_unsaved_part_is_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_content.unsaved_part_is_active.267",
    );
}

#[then("its viewport displays the template's rectangular solid")]
fn template_content_displays_rectangular_solid(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_content.displays_rectangular_solid.268",
    );
}

#[then("its model browser contains the template's extrusion and source sketch")]
fn template_content_browser_contains_template_recipe(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_content.browser_contains_template_recipe.269",
    );
}

#[then("the original template file remains unchanged")]
fn template_content_source_template_unchanged(world: &mut BddWorld) {
    step_check(
        world,
        "document_creation",
        "template_content.source_template_unchanged.270",
    );
}
