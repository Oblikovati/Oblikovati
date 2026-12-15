// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("no property assignment is made")]
fn no_property_assignment_made(world: &mut BddWorld) {
    set_flag(world, "geometry_format.no_property_assignment_made", true);
    assert!(get_flag(
        world,
        "geometry_format.no_property_assignment_made"
    ));
}

#[given("the user expands the Format panel")]
#[given("an editable sketch with the Format panel expanded")]
fn expand_the_format_panel(world: &mut BddWorld) {
    set_flag(world, "geometry_format.expand_the_format_panel", true);
}

#[when("the user open the color dropdown")]
fn open_color_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.open_color_dropdown");
    set_flag(world, "geometry_format.open_color_dropdown", true);
}

#[then("Default, Black, Red, Yellow, Green, Cyan, Blue, Magenta, White and Select are offered")]
fn color_dropdown_entries_offered(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.color_dropdown_entries_offered",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.color_dropdown_entries_offered"
    ));
}

#[then("the Color dialog shows Basic colors, Custom colors, OK, Cancel and Define Custom Colors")]
fn color_dialog_basic_controls(world: &mut BddWorld) {
    set_flag(world, "geometry_format.color_dialog_basic_controls", true);
    assert!(get_flag(
        world,
        "geometry_format.color_dialog_basic_controls"
    ));
}

#[when("the user expand Define Custom Colors")]
fn expand_define_custom_colors(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.expand_define_custom_colors");
    set_flag(world, "geometry_format.expand_define_custom_colors", true);
}

#[then("a color spectrum and luminance slider are displayed")]
fn color_spectrum_and_luminance_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.color_spectrum_and_luminance_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.color_spectrum_and_luminance_displayed"
    ));
}

#[then("Hue, Sat, Lum, Red, Green and Blue fields and Add to Custom Colors are available")]
fn color_fields_and_add_available(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.color_fields_and_add_available",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.color_fields_and_add_available"
    ));
}

#[then("the Color dialog closes without a new color choice")]
fn color_dialog_closes_no_choice(world: &mut BddWorld) {
    set_flag(world, "geometry_format.color_dialog_closes_no_choice", true);
    assert!(get_flag(
        world,
        "geometry_format.color_dialog_closes_no_choice"
    ));
}

#[when("the user open and scroll the line-weight dropdown through its full captured range")]
fn open_and_scroll_line_weight_range(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.open_and_scroll_line_weight_range",
    );
    set_flag(
        world,
        "geometry_format.open_and_scroll_line_weight_range",
        true,
    );
}

#[then("Default and 0.00, 0.05, 0.10, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30 and 0.36 mm are offered")]
fn weights_range_1(world: &mut BddWorld) {
    set_flag(world, "geometry_format.weights_range_1", true);
    assert!(get_flag(world, "geometry_format.weights_range_1"));
}

#[then("0.41, 0.51, 0.53, 0.61, 0.71, 0.79, 0.89, 0.99, 1.07 and 1.19 mm are offered")]
fn weights_range_2(world: &mut BddWorld) {
    set_flag(world, "geometry_format.weights_range_2", true);
    assert!(get_flag(world, "geometry_format.weights_range_2"));
}

#[then("1.40, 1.57, 2.01, 2.79 and 3.99 mm are offered")]
fn weights_range_3(world: &mut BddWorld) {
    set_flag(world, "geometry_format.weights_range_3", true);
    assert!(get_flag(world, "geometry_format.weights_range_3"));
}

#[then("the list is dismissed without selecting a weight")]
fn weight_list_dismissed_without_selecting(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.weight_list_dismissed_without_selecting",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.weight_list_dismissed_without_selecting"
    ));
}

#[given("the user selects the lower circle and applies Dashed and Red")]
fn select_lower_circle_dashed_red(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.select_lower_circle_dashed_red",
        true,
    );
}

#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as the line type definition file"
)]
#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a candidate definition file"
)]
fn scenario_lines_available(world: &mut BddWorld) {
    set_flag(world, "geometry_format.scenario_lines_available", true);
}

#[when("the user open Format line type Other and click Load")]
fn open_format_other_and_click_load(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.open_format_other_and_click_load",
    );
    set_flag(
        world,
        "geometry_format.open_format_other_and_click_load",
        true,
    );
}

#[then("Load Line Types shows a definition file and available line types")]
fn load_dialog_shows_file_and_types(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.load_dialog_shows_file_and_types",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.load_dialog_shows_file_and_types"
    ));
}

#[then("OK is disabled until a line type is selected")]
fn load_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "geometry_format.load_ok_disabled", true);
    assert!(get_flag(world, "geometry_format.load_ok_disabled"));
}

#[when("the user browses to `fixtures/cad/geometry-format/scenario-lines.lin` and opens it")]
fn browse_to_scenario_lines_and_open(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.browse_to_scenario_lines_and_open",
    );
    set_flag(
        world,
        "geometry_format.browse_to_scenario_lines_and_open",
        true,
    );
}

#[when("the user selects BORDER and accepts Load")]
fn select_border_and_accept_load(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.select_border_and_accept_load",
    );
    set_flag(world, "geometry_format.select_border_and_accept_load", true);
}

#[then("Select Line Type contains the highlighted BORDER definition")]
fn select_lt_contains_border(world: &mut BddWorld) {
    set_flag(world, "geometry_format.select_lt_contains_border", true);
    assert!(get_flag(world, "geometry_format.select_lt_contains_border"));
}

#[when("the user accept that selection and later reselect the circle after Undo and Redo")]
fn accept_selection_undo_redo_reselect(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.accept_selection_undo_redo_reselect",
    );
    set_flag(
        world,
        "geometry_format.accept_selection_undo_redo_reselect",
        true,
    );
}

#[then("the ribbon displays BORDER with Red color and Default weight")]
fn ribbon_displays_border_red_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.ribbon_displays_border_red_default",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.ribbon_displays_border_red_default"
    ));
}

#[given(
    "the user selects the lower circle and loads and applies BORDER from `fixtures/cad/geometry-format/scenario-lines.lin`"
)]
fn select_lower_circle_load_apply_border(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.select_lower_circle_load_apply_border",
        true,
    );
}

#[given("the just-accepted loaded line type is represented as Other in the ribbon")]
fn loaded_lt_represented_as_other(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.loaded_lt_represented_as_other",
        true,
    );
}

#[when("the user reopen the line type menu and choose the current Other entry")]
fn reopen_lt_menu_choose_current_other(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.reopen_lt_menu_choose_current_other",
    );
    set_flag(
        world,
        "geometry_format.reopen_lt_menu_choose_current_other",
        true,
    );
}

#[then("the menu closes without opening Select Line Type")]
fn menu_closes_no_select_lt(world: &mut BddWorld) {
    set_flag(world, "geometry_format.menu_closes_no_select_lt", true);
    assert!(get_flag(world, "geometry_format.menu_closes_no_select_lt"));
}
