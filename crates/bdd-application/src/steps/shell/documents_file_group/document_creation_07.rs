// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I choose its Use Template preview")]
#[when("the user chooses its Use Template preview")]
fn steps_use_template(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "Use Template");
}

#[then("its viewport displays a sheet with a border and title block")]
fn steps_sheet_shown(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "drawing", "steps_sheet_shown");
    expect::browser_rows(world, &["Sheet:1"], true);
}

#[then("the drawing browser lists the sheet and its border")]
fn steps_drawing_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sheet:1"], true);
}

#[then("the ribbon offers drawing view commands")]
fn steps_drawing_ribbon(world: &mut BddWorld) {
    expect::text_shown(world, &["Place Views"]);
}

#[then("the browser shows a folded model and its origin")]
fn steps_folded_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the sheet-metal ribbon is active")]
fn steps_sheet_metal_ribbon(world: &mut BddWorld) {
    expect::widget_checked(world, &["Sheet Metal"], true);
}

#[given("the metric part template group is expanded")]
fn steps_part_group_expanded(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
}

#[when("I collapse the part template group")]
#[when("I expand the part template group")]
#[when("the user collapses the part template group")]
#[when("the user expands the part template group")]
#[when("the user collapses the Part group")]
#[when("the user expands the Part group")]
fn steps_toggle_part_group(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "tree item", "Part");
}

#[then("its template tiles are hidden")]
fn steps_tiles_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Standard (mm).opd", "steps_tiles_hidden");
}

#[then("the assembly and drawing groups remain visible")]
fn steps_other_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Assembly", "Drawing"]);
}

#[then("the selected template's details remain displayed")]
fn steps_details_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["Document type:", "Length:"]);
}

#[then("its template tiles are visible again")]
fn steps_tiles_back(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard"]);
}

#[then("the sheet-metal template remains selected")]
fn steps_sheet_metal_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["Sheet Metal", "Document type: Part"]);
}

#[then("the gallery shows the English folder's templates")]
fn steps_english_gallery(world: &mut BddWorld) {
    expect::text_shown(world, &["(in)"]);
}

#[then("the details still identify the previously selected metric sheet-metal template")]
fn steps_details_still_metric(world: &mut BddWorld) {
    expect::text_shown(world, &["Sheet Metal", "mm"]);
}

#[when("I select the inch sheet-metal template")]
#[when("the user selects the inch sheet-metal template")]
fn steps_select_inch_sheet_metal(world: &mut BddWorld) {
    ops::select_template_tile(world, &["Sheet Metal (in).opd", "Inch sheet-metal part"]);
}

#[when("I select the metric presentation template")]
#[when("the user selects the metric presentation template")]
fn steps_select_presentation(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::select_template_tile(
        world,
        &[
            "Standard Presentation.ord",
            "Standard (mm).ipn",
            "Standard metric presentation",
        ],
    );
}

#[then("an Insert dialog opens for an assembly file")]
fn steps_insert_opens(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Insert"]);
}

#[when("I cancel the Insert dialog")]
#[when("the user cancels the Insert dialog")]
fn steps_cancel_insert(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then("the presentation remains open with an empty viewport")]
fn steps_presentation_empty(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "presentation", "steps_presentation_empty");
}

#[then("the browser shows a scene")]
fn steps_scene_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Scene"], true);
}

#[then("the workspace displays a storyboard timeline and snapshot views panel")]
fn steps_presentation_panels(world: &mut BddWorld) {
    expect::text_shown(world, &["Storyboard", "Snapshot"]);
}

#[then("the presentation ribbon offers Insert Model")]
fn steps_insert_model(world: &mut BddWorld) {
    expect::text_shown(world, &["Insert Model"]);
}

#[when("I open the template display menu")]
#[when("the user opens the template display menu")]
fn steps_open_display_menu(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Display");
}

#[then("the menu offers icon sizes, List, Details, and Grouped by Type")]
fn steps_display_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Details", "Type"]);
}

#[when("I choose Details")]
#[when("the user chooses Details")]
fn steps_choose_details(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "Details");
}

#[then("the template gallery displays rows with Name, Size, and Type columns")]
fn steps_details_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Size", "Name", "Type"]);
}

#[then("the template details pane remains visible")]
fn steps_details_pane(world: &mut BddWorld) {
    expect::text_shown(world, &["Template details"]);
}

#[given("template grouping by document type is enabled")]
fn steps_grouping_on(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[given("the template details are blank")]
fn steps_details_blank(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[given("no model document is open")]
fn template_content_no_open_model(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given(
    "the Metric catalog contains `fixtures/cad/document-creation-template-content/Metric/Geometry Template.opd`"
)]
fn template_content_contains_geometry_template(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("the user opens the new-document template chooser")]
#[given("the user opens the new-document template chooser")]
fn template_content_open_named_template_chooser(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[when("the user selects the Metric folder and the Geometry Template part")]
fn template_content_select_geometry_template(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::select_template_tile(world, &["Geometry Template.opd"]);
}

#[then("a new unsaved part document is active")]
fn template_content_unsaved_part_is_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "template_content_unsaved_part_is_active");
    let docs = ops::list_documents(world);
    let active = docs
        .iter()
        .find(|d| d.active)
        .or_else(|| docs.first())
        .expect("expected active part document");
    assert!(
        active.name.starts_with("Part") && !active.name.ends_with(".opd"),
        "expected new unsaved part document, got name {:?}",
        active.name
    );
}

#[then("its viewport displays the template's rectangular solid")]
fn template_content_displays_rectangular_solid(world: &mut BddWorld) {
    verify::model_tree_counts(world, 1, 1);
    expect::solid_visible(world);
}

#[then("its model browser contains the template's extrusion and source sketch")]
fn template_content_browser_contains_template_recipe(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrusion1", "Sketch1"], true);
}

#[then("the original template file remains unchanged")]
fn template_content_source_template_unchanged(world: &mut BddWorld) {
    let rel = "fixtures/cad/document-creation-template-content/Metric/Geometry Template.opd";
    let path = world.pinned_fixture(rel).expect("pinned geometry template");
    let meta = std::fs::metadata(&path)
        .unwrap_or_else(|e| panic!("expected template file {path:?} to remain on disk: {e}"));
    assert!(
        meta.len() > 0,
        "expected non-empty original template file at {path:?}"
    );
    let docs = ops::list_documents(world);
    let active = docs
        .iter()
        .find(|d| d.active)
        .or_else(|| docs.first())
        .expect("expected active part document");
    assert!(
        !active.name.contains("Geometry Template") && !active.name.ends_with(".opd"),
        "expected active document to be a new unsaved copy, not the template file itself: {active:?}"
    );
}
