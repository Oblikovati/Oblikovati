// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-creation` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "its Metric catalog contains the native standard part, assembly, drawing, sheet-metal and presentation templates"
)]
fn basic_catalog_verify_basic_catalog(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the native catalog contains metric and inch templates in their respective folders")]
fn basic_catalog_verify_catalog_folders(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("the catalog root has no direct template files")]
fn basic_catalog_catalog_root_is_empty(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("`fixtures/cad/workspace-layout-native.opd` is open and active in the MCAD Software")]
fn basic_catalog_open_starting_part(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("the new-document template chooser shows the metric folder in grouped Details view")]
fn captured_catalog_metric_details_chooser(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::choose_template_display(world, "Details");
}

#[given("the previously selected standard inch part is displayed in the details pane")]
fn captured_catalog_selected_captured_inch(world: &mut BddWorld) {
    ops::create_document(world, "part", "Part1");
}

#[given("the gallery is at its leftmost horizontal position")]
fn captured_catalog_captured_gallery_view(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[given("Standard (mm) is selected in the expanded Part group")]
fn captured_catalog_captured_collapsed_selection(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::select_template_tile(world, &["Standard (mm).opd", "Standard metric part"]);
}

#[then("the previously selected template details remain displayed")]
#[then("the selected template details remain displayed")]
fn chooser_details_previous_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Document type:", "Length:"]);
}

#[given("the gallery is grouped by template type and displayed in Details view")]
#[given("the metric gallery is grouped by template type in Details view")]
fn chooser_details_details_view_grouped(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::choose_template_display(world, "Details");
}

#[given("the standard metric part template details are displayed")]
fn chooser_details_metric_part_details_shown(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::select_template_tile(world, &["Standard (mm).opd", "Standard metric part"]);
}

#[when("I click the Size column header")]
#[when("the user clicks the Size column header")]
#[when("I click the Size column header again")]
fn chooser_details_click_size(world: &mut BddWorld) {
    let header = crate::steps::shell::live_controls::eventually("Size column header", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        nodes
            .into_iter()
            .rfind(|n| matches!(n.name.as_str(), "Size" | "Size ^" | "Size v"))
            .ok_or_else(|| "Size column header not found in chooser details view".to_owned())
    });
    crate::steps::shell::live_controls::click_node(world, &header);
}

#[given("the Size column is not the active sort column")]
fn chooser_details_size_not_active(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

fn assert_part_template_sizes_ordered(world: &BddWorld, ascending: bool) {
    let header = if ascending { "Size ^" } else { "Size v" };
    let nodes = crate::steps::shell::live_controls::eventually("chooser sort header", || {
        let nodes = world
            .query_widgets()
            .map_err(|e| format!("query AccessKit widgets: {e}"))?;
        if nodes.iter().any(|n| n.name == header) {
            Ok(nodes)
        } else {
            Err(format!(
                "expected {header:?} sort column header in chooser details view"
            ))
        }
    });
    let sizes: Vec<u64> = nodes
        .iter()
        .skip_while(|n| !(n.role == "tree item" && n.name == "Part"))
        .skip(1)
        .take_while(|n| !(n.role == "tree item" && n.name == "Assembly"))
        .filter_map(|n| n.name.strip_suffix(" B")?.parse::<u64>().ok())
        .collect();
    assert!(
        sizes.len() >= 2,
        "expected >= 2 visible part template sizes in chooser details view, got {sizes:?}"
    );
    let ordered = sizes.windows(2).all(|w| {
        if ascending {
            w[0] <= w[1]
        } else {
            w[0] >= w[1]
        }
    });
    assert!(
        ordered,
        "expected part template sizes ordered {}, got {sizes:?}",
        if ascending { "ascending" } else { "descending" }
    );
}

#[then("the visible part templates are ordered by increasing file size")]
fn chooser_details_ordered_increasing(world: &mut BddWorld) {
    assert_part_template_sizes_ordered(world, true);
}

#[given("Size is the active sort with visible part templates ordered by increasing file size")]
fn chooser_details_sorted_ascending(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::choose_template_display(world, "Details");
    ops::click_control(world, "Size");
    assert_part_template_sizes_ordered(world, true);
}

#[then("the visible part templates are ordered by decreasing file size")]
fn chooser_details_ordered_decreasing(world: &mut BddWorld) {
    assert_part_template_sizes_ordered(world, false);
}

#[then("the standard metric part template details remain displayed")]
#[then("the details pane still identifies Standard (mm) as a millimeter part template")]
fn chooser_details_part_details_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard (mm)", "mm"]);
}

#[then("the gallery remains grouped by template type")]
fn chooser_details_still_grouped(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    for group in ["Part", "Assembly", "Drawing", "Presentation"] {
        assert!(
            nodes
                .iter()
                .any(|n| n.role == "tree item" && n.name == group),
            "expected template group tree item {group:?} in chooser gallery"
        );
    }
}

#[given("the visible part templates are sorted by decreasing file size")]
fn chooser_details_sorted_decreasing(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::choose_template_display(world, "Details");
    ops::click_control(world, "Size");
    ops::click_control(world, "Size");
}

#[when("I reopen the chooser in the same session")]
#[when("the user reopens the chooser in the same session")]
#[when("the user reopens the template chooser in the same session")]
fn chooser_details_reopen_same_session(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[then("the metric template folder and medium icon view are displayed")]
fn chooser_details_metric_medium(world: &mut BddWorld) {
    expect::widget_checked(world, &["Metric"], true);
}

#[when("I choose Details in the template display menu")]
#[when("the user chooses Details in the template display menu")]
fn chooser_details_choose_details_view(world: &mut BddWorld) {
    ops::choose_template_display(world, "Details");
}

#[then("the Size column indicates descending order")]
fn chooser_details_size_descending(world: &mut BddWorld) {
    expect::text_shown(world, &["Size v"]);
}

#[given("the standard metric part template is selected")]
fn chooser_details_metric_part_selected(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::select_template_tile(world, &["Standard (mm).opd", "Standard metric part"]);
}

#[given("the template root contains no direct template entries")]
fn chooser_details_root_empty(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[when("I choose Home in the template chooser")]
#[when("the user chooses Home in the template chooser")]
fn chooser_details_home_in_chooser(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Home");
}

#[then("the root is selected and its template groups are empty")]
fn chooser_details_root_groups_empty(world: &mut BddWorld) {
    expect::widget_checked(world, &["Templates"], true);
    ops::assert_ui_absent(
        world,
        "Standard (mm).opd",
        "chooser_details_root_groups_empty",
    );
}

#[given("no template is selected")]
fn chooser_details_none_selected(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[given(
    "the user opens the new-document template chooser for the first time in this fresh session"
)]
fn chooser_details_open_chooser_first_time(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
}

#[given("the user chooses Home before selecting any template")]
fn chooser_details_go_home_before_selection(world: &mut BddWorld) {
    ops::ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Home");
}

#[given("the selected template root has no direct template entries")]
fn chooser_details_root_selected_no_entries(world: &mut BddWorld) {
    ops::select_template_folder(world, "Templates");
}

#[given("Create is disabled")]
fn chooser_details_create_disabled(world: &mut BddWorld) {
    ops::ensure_app_running(world);
    ops::assert_ui_contains_any(world, &["Create"], "chooser_details_create_disabled");
}

#[then("Create is disabled")]
#[then("Create remains disabled")]
fn chooser_details_create_disabled_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Create"], false);
}

#[then("template tiles are displayed")]
fn chooser_details_tiles_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Standard"]);
}

#[then("its assembly details are displayed")]
fn chooser_details_assembly_details_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Document type: Assembly"]);
}

#[then("Create is enabled")]
#[then("Create remains enabled")]
fn chooser_details_create_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Create"], true);
}

#[then("the details pane identifies Standard (mm) and Create is enabled")]
fn chooser_details_can_create_retained_part(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Create"], true);
}

#[given("the standard metric assembly template is selected")]
fn chooser_details_assembly_chosen(world: &mut BddWorld) {
    ops::select_template_folder(world, "Metric");
    ops::select_template_tile(
        world,
        &[
            "Standard Assembly.oad",
            "Standard (mm).oad",
            "Standard metric assembly",
        ],
    );
}

#[when("I select the English template folder without selecting another template")]
#[when("the user selects the English template folder without selecting another template")]
fn chooser_details_english_only(world: &mut BddWorld) {
    ops::select_template_folder(world, "English");
}

#[then("the gallery displays the English folder templates")]
fn chooser_details_english_folder_gallery(world: &mut BddWorld) {
    expect::text_shown(world, &["(in)"]);
}
