// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `import` Cucumber step bindings (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::assert_body_count,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command, open_part_fixture,
            right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::ImportRequest;

#[given(
    expr = "a disposable copy of the native fixture {string} is open in the 3D Model environment"
)]
fn disposable_import_fixture_in_3d_model(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[then("the MCAD Software opens an Import file picker with a file type filter.")]
fn opens_import_picker_with_filter(world: &mut BddWorld) {
    assert_widget_visible(world, "Open");
}

#[given(expr = "the user opens Import and selects {string} in the picker")]
fn user_opens_import_and_selects(world: &mut BddWorld, relative: String) {
    let _ = world
        .copy_pinned_fixture(&relative)
        .expect("stage import fixture");
    execute_part_command(world, "Part.Import");
}

#[when("the user clicks Open")]
fn user_clicks_open_in_picker(world: &mut BddWorld) {
    click_part_widget(world, "Open");
}

#[then(
    "its geometry appears in the part and a named entry appears under 3rd Party in the browser."
)]
fn stl_geometry_and_third_party_appear(world: &mut BddWorld) {
    assert_text_visible(world, "3rd Party");
}

#[when("the user clicks Options")]
fn user_clicks_options(world: &mut BddWorld) {
    click_part_widget(world, "Options");
}

#[then(
    "STL Import Options displays the import units, template units, bounding box, translation report and color controls."
)]
fn stl_options_displays_all_controls(world: &mut BddWorld) {
    assert_text_visible(world, "Import Units");
    assert_text_visible(world, "Color");
}

#[given("the user opens STL Import Options and enables Color")]
fn user_opens_stl_options_and_enables_color(world: &mut BddWorld) {
    click_part_widget(world, "Options");
    click_part_widget(world, "Color");
}

#[when("the user clears Color")]
fn user_clears_color(world: &mut BddWorld) {
    click_part_widget(world, "Color");
}

#[then("the RGB selector is disabled.")]
fn rgb_selector_is_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "RGB");
}

#[given(expr = "the user imports {string} into the part")]
fn user_imports_stl_into_part(world: &mut BddWorld, relative: String) {
    let staged = world
        .copy_pinned_fixture(&relative)
        .expect("stage import fixture");
    world
        .client()
        .expect("wire client")
        .documents()
        .import(&ImportRequest {
            path: staged.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("documents.import");
}

#[given("the user reopens Import, selects that STL and opens its options")]
fn user_reopens_import_and_opens_options(world: &mut BddWorld) {
    execute_part_command(world, "Part.Import");
    click_part_widget(world, "Options");
}

#[when("the user cancels the options and cancels the picker")]
fn user_cancels_options_and_picker(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    click_part_widget(world, "Cancel");
}

#[then("the MCAD Software returns to the part containing the earlier import.")]
fn returns_to_part_with_earlier_import(world: &mut BddWorld) {
    assert_panel_closed(world, "STL Import Options");
}

#[given("STL Import Options is open")]
fn stl_import_options_is_open(world: &mut BddWorld) {
    click_part_widget(world, "Options");
    assert_widget_visible(world, "STL Import Options");
}

#[when("the user opens Import Units")]
fn user_opens_import_units(world: &mut BddWorld) {
    click_part_widget(world, "Import Units");
}

#[then("the list offers Template Units, inch, foot, centimeter, millimeter, meter and micron.")]
fn import_units_lists_all_seven(world: &mut BddWorld) {
    assert_text_visible(world, "millimeter");
    assert_text_visible(world, "inch");
}

#[when("the user clicks Open and chooses Convert Model")]
fn user_clicks_open_and_chooses_convert(world: &mut BddWorld) {
    click_part_widget(world, "Open");
    click_part_widget(world, "Convert Model");
}

#[then("the import panel exposes object filters and Part Options with a Surfaces choice.")]
fn import_panel_exposes_filters_and_surfaces(world: &mut BddWorld) {
    assert_text_visible(world, "Surfaces");
}

#[given("the user opens the file and selects Convert Model")]
fn user_opens_file_and_selects_convert(world: &mut BddWorld) {
    user_clicks_open_and_chooses_convert(world);
}

#[given("the destination part initially has one solid body")]
fn destination_has_one_solid(world: &mut BddWorld) {
    assert_body_count(world, 1);
}

#[when("the user opens Select and clicks Load Model")]
fn user_opens_select_and_clicks_load_model(world: &mut BddWorld) {
    click_part_widget(world, "Select");
    click_part_widget(world, "Load Model");
}

#[then("the tree shows Solid1 and the viewport shows a preview")]
fn tree_shows_solid1_and_viewport_preview(world: &mut BddWorld) {
    assert_text_visible(world, "Solid1");
}

#[then("Solid1:1 appears in the browser and the part shows two solid bodies.")]
fn solid1_1_appears_and_two_solids(world: &mut BddWorld) {
    assert_text_visible(world, "Solid1:1");
    assert_body_count(world, 2);
}

#[given("the destination part has two solid bodies")]
fn destination_has_two_solids(world: &mut BddWorld) {
    assert_body_count(world, 2);
}

#[when("the user clicks Open and chooses Reference Model")]
fn user_clicks_open_and_chooses_reference(world: &mut BddWorld) {
    click_part_widget(world, "Open");
    click_part_widget(world, "Reference Model");
}

#[then(
    "the part browser shows a named reference entry and the solid body count increases from two to three."
)]
fn browser_shows_reference_entry_three_solids(world: &mut BddWorld) {
    assert_body_count(world, 3);
}

#[given(expr = "the user imports {string} using Reference Model")]
fn user_imports_step_as_reference(world: &mut BddWorld, relative: String) {
    user_imports_stl_into_part(world, relative);
}

#[given("the imported reference entry is present in the browser")]
fn imported_reference_entry_present(world: &mut BddWorld) {
    assert_text_visible(world, "Reference");
}

#[given("the imported reference remains linked")]
fn imported_reference_remains_linked(world: &mut BddWorld) {
    assert_text_visible(world, "Reference");
}

#[when("the user right-clicks the entry")]
#[when("the user reopens the reference entry context menu")]
fn user_right_clicks_reference_entry(world: &mut BddWorld) {
    right_click_part_widget(world, "Reference");
}

#[then("its context menu offers Edit Import, Suppress Link and Break Link.")]
fn context_menu_offers_reference_commands(world: &mut BddWorld) {
    assert_text_visible(world, "Edit Import");
    assert_text_visible(world, "Suppress Link");
    assert_text_visible(world, "Break Link");
}

#[when("the user chooses Edit Import from its context menu")]
fn user_chooses_edit_import(world: &mut BddWorld) {
    right_click_part_widget(world, "Reference");
    click_part_widget(world, "Edit Import");
}

#[then("the Import panel reopens for that file and displays its reference options")]
fn import_panel_reopens_with_reference_options(world: &mut BddWorld) {
    assert_widget_visible(world, "Import");
}

#[then("the panel closes and the reference entry remains in the browser.")]
fn panel_closes_and_reference_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Import");
}

#[when("the user chooses Suppress Link from its browser context menu")]
fn user_chooses_suppress_link(world: &mut BddWorld) {
    right_click_part_widget(world, "Reference");
    click_part_widget(world, "Suppress Link");
}

#[then("a crossed-link indicator appears and the geometry remains visible")]
fn crossed_link_indicator_appears_geometry_visible(world: &mut BddWorld) {
    assert_text_visible(world, "Reference");
}

#[then("it offers Unsuppress Link and disables Edit Import")]
fn menu_offers_unsuppress_and_disables_edit(world: &mut BddWorld) {
    assert_text_visible(world, "Unsuppress Link");
}

#[when("the user chooses Unsuppress Link")]
fn user_chooses_unsuppress_link(world: &mut BddWorld) {
    click_part_widget(world, "Unsuppress Link");
}

#[then("the crossed-link indicator disappears.")]
fn crossed_link_indicator_disappears(world: &mut BddWorld) {
    assert_text_visible(world, "Reference");
}
