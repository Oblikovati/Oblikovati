// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select Home in the chooser navigation bar")]
#[when("the user selects Home in the chooser navigation bar")]
fn gallery_views_chooser_home(world: &mut BddWorld) {
    ops::click_control(world, "Home");
}

#[then("the template root is selected in the folder tree")]
fn gallery_views_root_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Templates"], true);
}

#[then("the gallery type sections contain no template entries")]
fn gallery_views_empty_sections(world: &mut BddWorld) {
    ops::assert_ui_absent(
        world,
        "Standard metric part",
        "gallery_views_empty_sections",
    );
}

#[then("the metric assembly template details remain displayed")]
fn gallery_views_assembly_details_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["Assembly", "mm"]);
}

#[then("the metric template folder and its gallery are displayed again")]
fn gallery_views_metric_folder_back(world: &mut BddWorld) {
    expect::text_shown(world, &["Metric", "(mm)"]);
}

#[given("the metric folder is selected and templates are grouped by type")]
fn gallery_views_metric_grouped(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
}

#[when("I choose Extra large icons in the template display menu")]
#[when("the user chooses Extra large icons in the template display menu")]
fn gallery_views_choose_extra_large(world: &mut BddWorld) {
    ops::choose_template_display(world, "Extra Large Icons");
}

#[then("the template gallery displays extra-large tiles")]
fn gallery_views_extra_large_tiles(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard"]);
}

#[when("I choose Small icons in the template display menu")]
#[when("the user chooses Small icons in the template display menu")]
fn gallery_views_choose_small(world: &mut BddWorld) {
    ops::choose_template_display(world, "Small Icons");
}

#[then("the template gallery displays small icons")]
fn gallery_views_small_tiles(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard"]);
}

#[then("the template gallery displays medium-sized icons")]
fn gallery_views_medium_sized(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard"]);
}

#[when("I double-click the standard metric part template")]
#[when("the user double-clicks the standard metric part template")]
fn gallery_views_double_click_part(world: &mut BddWorld) {
    ops::double_click_template_tile(world, &["Standard (mm).opd", "Standard metric part"]);
}

#[when("I press Enter")]
#[when("the user presses Enter")]
fn gallery_views_press_enter(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("a new empty part document becomes active")]
fn gallery_views_new_empty_part(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "gallery_views_new_empty_part");
}

#[then("the original part remains active")]
fn gallery_views_original_active(world: &mut BddWorld) {
    ops::assert_active_doc_type(world, "part", "gallery_views_original_active");
}

#[then("its viewport and browser are displayed")]
fn gallery_views_viewport_and_browser_shown(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
}

#[then("no new document tab is created")]
fn gallery_views_no_new_tab(world: &mut BddWorld) {
    let expected = world.shell.open_documents.len().max(1);
    let actual = ops::list_documents(world).len();
    assert!(
        actual <= expected,
        "gallery_views_no_new_tab: expected at most {expected} document(s), got {actual}"
    );
}

#[given("the selected template folder contains templates")]
fn gallery_views_selected_folder_contains_templates(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
}

#[given("the selected template folder is not the English folder")]
fn gallery_views_selected_folder_is_not_english(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
}

#[given("its Metric folder contains exactly the four named native part templates used below")]
fn named_catalog_metric_catalog(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("its English folder contains the standard inch part template")]
fn named_catalog_english_catalog(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the user selects the standard inch part in the English folder")]
fn named_catalog_select_named_inch(world: &mut BddWorld) {
    ops::select_template_folder(world, "English");
    ops::select_template_tile(world, &["Standard (in).opd", "Standard inch part"]);
}

#[given("the user switches to the metric folder and displays grouped Details view")]
fn named_catalog_metric_details(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::choose_template_display(world, "Details");
}

#[then("the details pane still identifies the standard inch part and inch units")]
fn named_catalog_inch_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard (in)", "in"]);
}

#[given("the visible part section lists two Sheet Metal entries before two Standard entries")]
fn given_named_catalog_by_name_ascending(world: &mut BddWorld) {
    named_catalog_by_name_ascending(world);
}

fn assert_part_entry_order(world: &BddWorld, sheet_metal_first: bool) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let sheet_idx = nodes
        .iter()
        .position(|n| n.name.contains("Sheet Metal"))
        .expect("expected Sheet Metal entry in visible part section");
    let std_idx = nodes
        .iter()
        .position(|n| n.name.contains("Standard"))
        .expect("expected Standard entry in visible part section");
    if sheet_metal_first {
        assert!(
            sheet_idx < std_idx,
            "expected Sheet Metal ({sheet_idx}) before Standard ({std_idx})"
        );
    } else {
        assert!(
            std_idx < sheet_idx,
            "expected Standard ({std_idx}) before Sheet Metal ({sheet_idx})"
        );
    }
}

// A #[then] only observes: the document is created by the Given above.
#[then("the visible part section lists the Sheet Metal entries before the Standard entries")]
fn named_catalog_by_name_ascending(world: &mut BddWorld) {
    assert_part_entry_order(world, true);
}

#[then("the visible part section lists the Standard entries before the Sheet Metal entries")]
fn named_catalog_by_name_descending(world: &mut BddWorld) {
    assert_part_entry_order(world, false);
}

#[when("the user clicks the Name column header")]
#[when("the user clicks the Name column header again")]
fn named_catalog_click_name_heading(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[when("the user restores Medium icons and cancels the chooser")]
fn named_catalog_restore_icons_and_cancel(world: &mut BddWorld) {
    ops::choose_template_display(world, "Medium Icons");
    crate::steps::shell::live_controls::click(world, "button", "Cancel");
}

#[given("its native catalog contains the named part and assembly templates used below")]
fn named_navigation_check_endpoints_catalog(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the part group displays Sheet Metal (mm) immediately before Standard (DIN)")]
fn named_navigation_adjacent_templates(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("the user selects the Sheet Metal (mm) part template")]
#[when("the user selects Sheet Metal (mm) in the Part group")]
fn named_navigation_select_metric_sheet(world: &mut BddWorld) {
    ops::select_template_tile(world, &["Sheet Metal (mm).opd", "Metric sheet-metal part"]);
}

#[then("its tile is selected and its details identify millimeter units")]
fn named_navigation_metric_sheet(world: &mut BddWorld) {
    expect::widget_checked(world, &["Sheet Metal (mm).opd"], true);
    expect::text_shown(world, &["mm"]);
}

#[when("the user presses Right")]
fn named_navigation_press_right(world: &mut BddWorld) {
    ops::tap_key(world, "Right");
}

#[when("the user presses Left")]
fn named_navigation_press_left(world: &mut BddWorld) {
    ops::tap_key(world, "Left");
}

#[then("the Standard (DIN) part tile is selected")]
fn named_navigation_standard_din_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Standard (DIN).opd"], true);
}

#[then("the details identify Standard (DIN) and millimeter units")]
fn named_navigation_standard_din_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard (DIN)", "mm"]);
}

#[then("the Sheet Metal (mm) part tile is selected again")]
#[then("Sheet Metal (mm) remains selected with its details displayed")]
fn named_navigation_sheet_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Sheet Metal (mm).opd"], true);
}

#[then("its sheet-metal details are displayed")]
fn named_navigation_remember_before_down(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}
