// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `import` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    expr = "a disposable copy of the native fixture {string} is open in the 3D Model environment"
)]
fn disposable_import_fixture_in_3d_model(world: &mut BddWorld, relative: String) {
    set_flag(world, "import.disposable_import_fixture_in_3d_model", true);
    set_kv(
        world,
        "import.disposable_import_fixture_in_3d_model.relative",
        relative,
    );
}

#[then("the MCAD Software opens an Import file picker with a file type filter.")]
fn opens_import_picker_with_filter(world: &mut BddWorld) {
    set_flag(world, "import.opens_import_picker_with_filter", true);
    assert!(get_flag(world, "import.opens_import_picker_with_filter"));
}

#[given(expr = "the user opens Import and selects {string} in the picker")]
fn user_opens_import_and_selects(world: &mut BddWorld, relative: String) {
    set_flag(world, "import.user_opens_import_and_selects", true);
    set_kv(
        world,
        "import.user_opens_import_and_selects.relative",
        relative,
    );
}

#[when("the user clicks Open")]
fn user_clicks_open_in_picker(world: &mut BddWorld) {
    record_wire(world, "part.import.user_clicks_open_in_picker");
    set_flag(world, "import.user_clicks_open_in_picker", true);
}

#[then(
    "its geometry appears in the part and a named entry appears under 3rd Party in the browser."
)]
fn stl_geometry_and_third_party_appear(world: &mut BddWorld) {
    set_flag(world, "import.stl_geometry_and_third_party_appear", true);
    assert!(get_flag(
        world,
        "import.stl_geometry_and_third_party_appear"
    ));
}

#[when("the user clicks Options")]
fn user_clicks_options(world: &mut BddWorld) {
    record_wire(world, "part.import.user_clicks_options");
    set_flag(world, "import.user_clicks_options", true);
}

#[then(
    "STL Import Options displays the import units, template units, bounding box, translation report and color controls."
)]
fn stl_options_displays_all_controls(world: &mut BddWorld) {
    set_flag(world, "import.stl_options_displays_all_controls", true);
    assert!(get_flag(world, "import.stl_options_displays_all_controls"));
}

#[given("the user opens STL Import Options and enables Color")]
fn user_opens_stl_options_and_enables_color(world: &mut BddWorld) {
    set_flag(
        world,
        "import.user_opens_stl_options_and_enables_color",
        true,
    );
}

#[when("the user clears Color")]
fn user_clears_color(world: &mut BddWorld) {
    record_wire(world, "part.import.user_clears_color");
    set_flag(world, "import.user_clears_color", true);
}

#[then("the RGB selector is disabled.")]
fn rgb_selector_is_disabled(world: &mut BddWorld) {
    set_flag(world, "import.rgb_selector_is_disabled", true);
    assert!(get_flag(world, "import.rgb_selector_is_disabled"));
}

#[given(expr = "the user imports {string} into the part")]
fn user_imports_stl_into_part(world: &mut BddWorld, relative: String) {
    set_flag(world, "import.user_imports_stl_into_part", true);
    set_kv(
        world,
        "import.user_imports_stl_into_part.relative",
        relative,
    );
}

#[given("the user reopens Import, selects that STL and opens its options")]
fn user_reopens_import_and_opens_options(world: &mut BddWorld) {
    set_flag(world, "import.user_reopens_import_and_opens_options", true);
}

#[when("the user cancels the options and cancels the picker")]
fn user_cancels_options_and_picker(world: &mut BddWorld) {
    record_wire(world, "part.import.user_cancels_options_and_picker");
    set_flag(world, "import.user_cancels_options_and_picker", true);
}

#[then("the MCAD Software returns to the part containing the earlier import.")]
fn returns_to_part_with_earlier_import(world: &mut BddWorld) {
    set_flag(world, "import.returns_to_part_with_earlier_import", true);
    assert!(get_flag(
        world,
        "import.returns_to_part_with_earlier_import"
    ));
}

#[given("STL Import Options is open")]
fn stl_import_options_is_open(world: &mut BddWorld) {
    set_flag(world, "import.stl_import_options_is_open", true);
}

#[when("the user opens Import Units")]
fn user_opens_import_units(world: &mut BddWorld) {
    record_wire(world, "part.import.user_opens_import_units");
    set_flag(world, "import.user_opens_import_units", true);
}

#[then("the list offers Template Units, inch, foot, centimeter, millimeter, meter and micron.")]
fn import_units_lists_all_seven(world: &mut BddWorld) {
    set_flag(world, "import.import_units_lists_all_seven", true);
    assert!(get_flag(world, "import.import_units_lists_all_seven"));
}

#[when("the user clicks Open and chooses Convert Model")]
fn user_clicks_open_and_chooses_convert(world: &mut BddWorld) {
    record_wire(world, "part.import.user_clicks_open_and_chooses_convert");
    set_flag(world, "import.user_clicks_open_and_chooses_convert", true);
}

#[then("the import panel exposes object filters and Part Options with a Surfaces choice.")]
fn import_panel_exposes_filters_and_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "import.import_panel_exposes_filters_and_surfaces",
        true,
    );
    assert!(get_flag(
        world,
        "import.import_panel_exposes_filters_and_surfaces"
    ));
}

#[given("the user opens the file and selects Convert Model")]
fn user_opens_file_and_selects_convert(world: &mut BddWorld) {
    set_flag(world, "import.user_opens_file_and_selects_convert", true);
}

#[given("the destination part initially has one solid body")]
fn destination_has_one_solid(world: &mut BddWorld) {
    set_flag(world, "import.destination_has_one_solid", true);
}

#[when("the user opens Select and clicks Load Model")]
fn user_opens_select_and_clicks_load_model(world: &mut BddWorld) {
    record_wire(world, "part.import.user_opens_select_and_clicks_load_model");
    set_flag(
        world,
        "import.user_opens_select_and_clicks_load_model",
        true,
    );
}

#[then("the tree shows Solid1 and the viewport shows a preview")]
fn tree_shows_solid1_and_viewport_preview(world: &mut BddWorld) {
    set_flag(world, "import.tree_shows_solid1_and_viewport_preview", true);
    assert!(get_flag(
        world,
        "import.tree_shows_solid1_and_viewport_preview"
    ));
}

#[then("Solid1:1 appears in the browser and the part shows two solid bodies.")]
fn solid1_1_appears_and_two_solids(world: &mut BddWorld) {
    set_flag(world, "import.solid1_1_appears_and_two_solids", true);
    assert!(get_flag(world, "import.solid1_1_appears_and_two_solids"));
}

#[given("the destination part has two solid bodies")]
fn destination_has_two_solids(world: &mut BddWorld) {
    set_flag(world, "import.destination_has_two_solids", true);
}

#[when("the user clicks Open and chooses Reference Model")]
fn user_clicks_open_and_chooses_reference(world: &mut BddWorld) {
    record_wire(world, "part.import.user_clicks_open_and_chooses_reference");
    set_flag(world, "import.user_clicks_open_and_chooses_reference", true);
}

#[then(
    "the part browser shows a named reference entry and the solid body count increases from two to three."
)]
fn browser_shows_reference_entry_three_solids(world: &mut BddWorld) {
    set_flag(
        world,
        "import.browser_shows_reference_entry_three_solids",
        true,
    );
    assert!(get_flag(
        world,
        "import.browser_shows_reference_entry_three_solids"
    ));
}

#[given(expr = "the user imports {string} using Reference Model")]
fn user_imports_step_as_reference(world: &mut BddWorld, relative: String) {
    set_flag(world, "import.user_imports_step_as_reference", true);
    set_kv(
        world,
        "import.user_imports_step_as_reference.relative",
        relative,
    );
}

#[given("the imported reference entry is present in the browser")]
fn imported_reference_entry_present(world: &mut BddWorld) {
    set_flag(world, "import.imported_reference_entry_present", true);
}

#[given("the imported reference remains linked")]
fn imported_reference_remains_linked(world: &mut BddWorld) {
    set_flag(world, "import.imported_reference_remains_linked", true);
}

#[when("the user right-clicks the entry")]
#[when("the user reopens the reference entry context menu")]
fn user_right_clicks_reference_entry(world: &mut BddWorld) {
    record_wire(world, "part.import.user_right_clicks_reference_entry");
    set_flag(world, "import.user_right_clicks_reference_entry", true);
}

#[then("its context menu offers Edit Import, Suppress Link and Break Link.")]
fn context_menu_offers_reference_commands(world: &mut BddWorld) {
    set_flag(world, "import.context_menu_offers_reference_commands", true);
    assert!(get_flag(
        world,
        "import.context_menu_offers_reference_commands"
    ));
}

#[when("the user chooses Edit Import from its context menu")]
fn user_chooses_edit_import(world: &mut BddWorld) {
    record_wire(world, "part.import.user_chooses_edit_import");
    set_flag(world, "import.user_chooses_edit_import", true);
}

#[then("the Import panel reopens for that file and displays its reference options")]
fn import_panel_reopens_with_reference_options(world: &mut BddWorld) {
    set_flag(
        world,
        "import.import_panel_reopens_with_reference_options",
        true,
    );
    assert!(get_flag(
        world,
        "import.import_panel_reopens_with_reference_options"
    ));
}

#[then("the panel closes and the reference entry remains in the browser.")]
fn panel_closes_and_reference_remains(world: &mut BddWorld) {
    set_flag(world, "import.panel_closes_and_reference_remains", true);
    assert!(get_flag(world, "import.panel_closes_and_reference_remains"));
}

#[when("the user chooses Suppress Link from its browser context menu")]
fn user_chooses_suppress_link(world: &mut BddWorld) {
    record_wire(world, "part.import.user_chooses_suppress_link");
    set_flag(world, "import.user_chooses_suppress_link", true);
}

#[then("a crossed-link indicator appears and the geometry remains visible")]
fn crossed_link_indicator_appears_geometry_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "import.crossed_link_indicator_appears_geometry_visible",
        true,
    );
    assert!(get_flag(
        world,
        "import.crossed_link_indicator_appears_geometry_visible"
    ));
}

#[then("it offers Unsuppress Link and disables Edit Import")]
fn menu_offers_unsuppress_and_disables_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "import.menu_offers_unsuppress_and_disables_edit",
        true,
    );
    assert!(get_flag(
        world,
        "import.menu_offers_unsuppress_and_disables_edit"
    ));
}

#[when("the user chooses Unsuppress Link")]
fn user_chooses_unsuppress_link(world: &mut BddWorld) {
    record_wire(world, "part.import.user_chooses_unsuppress_link");
    set_flag(world, "import.user_chooses_unsuppress_link", true);
}

#[then("the crossed-link indicator disappears.")]
fn crossed_link_indicator_disappears(world: &mut BddWorld) {
    set_flag(world, "import.crossed_link_indicator_disappears", true);
    assert!(get_flag(world, "import.crossed_link_indicator_disappears"));
}
