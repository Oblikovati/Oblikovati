// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::format_picture::{Curve, select};
use super::format_tool;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no property assignment is made")]
fn no_property_assignment_made(world: &mut BddWorld) {
    trace::is_unchanged(world);
    select(world, Curve::Line(0));
    format_tool::shows(world, ["Dashed", "Default", "0.61 mm"]);
}

#[given("the user expands the Format panel")]
#[given("an editable sketch with the Format panel expanded")]
fn expand_the_format_panel(world: &mut BddWorld) {
    format_tool::open(world);
}

#[when("the user open the color dropdown")]
fn open_color_dropdown(world: &mut BddWorld) {
    format_tool::drop_list(world, format_tool::COLOR);
}

#[then("Default, Black, Red, Yellow, Green, Cyan, Blue, Magenta, White and Select are offered")]
fn color_dropdown_entries_offered(world: &mut BddWorld) {
    format_tool::offers(
        world,
        &[
            "Default", "Black", "Red", "Yellow", "Green", "Cyan", "Blue", "Magenta", "White",
            "Select",
        ],
    );
}

#[then("the Color dialog shows Basic colors, Custom colors, OK, Cancel and Define Custom Colors")]
fn color_dialog_basic_controls(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::text_shown(
        world,
        &[
            "Basic colors",
            "Custom colors",
            "OK",
            "Cancel",
            "Define Custom Colors",
        ],
    );
}

#[when("the user expand Define Custom Colors")]
fn expand_define_custom_colors(world: &mut BddWorld) {
    format_tool::define_colors(world);
}

#[then("a color spectrum and luminance slider are displayed")]
fn color_spectrum_and_luminance_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Color Field", "Brightness"]);
}

#[then("Hue, Sat, Lum, Red, Green and Blue fields and Add to Custom Colors are available")]
fn color_fields_and_add_available(world: &mut BddWorld) {
    let fields = ["Hue", "Saturation", "Luminance", "Red", "Green", "Blue"];
    expect::widget_enabled(world, &fields, true);
    expect::widget_enabled(world, &["Add to Custom Colors"], true);
}

#[then("the Color dialog closes without a new color choice")]
fn color_dialog_closes_no_choice(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], false);
    expect::field_value(world, format_tool::COLOR, "Default");
}

#[when("the user open and scroll the line-weight dropdown through its full captured range")]
fn open_and_scroll_line_weight_range(world: &mut BddWorld) {
    format_tool::drop_list(world, format_tool::WEIGHT);
}

#[then("Default and 0.00, 0.05, 0.10, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30 and 0.36 mm are offered")]
fn weights_range_1(world: &mut BddWorld) {
    format_tool::offers(
        world,
        &[
            "Default", "0.00 mm", "0.05 mm", "0.10 mm", "0.13 mm", "0.15 mm", "0.18 mm", "0.20 mm",
            "0.25 mm", "0.30 mm", "0.36 mm",
        ],
    );
}

#[then("0.41, 0.51, 0.53, 0.61, 0.71, 0.79, 0.89, 0.99, 1.07 and 1.19 mm are offered")]
fn weights_range_2(world: &mut BddWorld) {
    format_tool::offers(
        world,
        &[
            "0.41 mm", "0.51 mm", "0.53 mm", "0.61 mm", "0.71 mm", "0.79 mm", "0.89 mm", "0.99 mm",
            "1.07 mm", "1.19 mm",
        ],
    );
}

#[then("1.40, 1.57, 2.01, 2.79 and 3.99 mm are offered")]
fn weights_range_3(world: &mut BddWorld) {
    let rows = ["1.40 mm", "1.57 mm", "2.01 mm", "2.79 mm", "3.99 mm"];
    format_tool::offers(world, &rows);
}

#[then("the list is dismissed without selecting a weight")]
fn weight_list_dismissed_without_selecting(world: &mut BddWorld) {
    format_tool::list_is_open(world, false);
    format_tool::shows(world, ["Default"; 3]);
}

#[given("the user selects the lower circle and applies Dashed and Red")]
fn select_lower_circle_dashed_red(world: &mut BddWorld) {
    select(world, Curve::LowerCircle);
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
    format_tool::choose(world, format_tool::COLOR, "Red");
}

#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as the line type definition file"
)]
#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a candidate definition file"
)]
fn scenario_lines_available(world: &mut BddWorld) {
    ops::stage_file(world, "fixtures/cad/geometry-format/scenario-lines.lin");
}

#[when("the user open Format line type Other and click Load")]
fn open_format_other_and_click_load(world: &mut BddWorld) {
    format_tool::open_other(world);
    format_tool::open_load(world);
}

#[then("Load Line Types shows a definition file and available line types")]
fn load_dialog_shows_file_and_types(world: &mut BddWorld) {
    expect::text_shown(world, &["Definition file", "Standard line types"]);
    expect::text_shown(world, &["Available line types", "CENTER"]);
}

#[then("OK is disabled until a line type is selected")]
fn load_ok_disabled(world: &mut BddWorld) {
    format_tool::no_row_is_selected(world);
    format_tool::can_accept(world, false);
}

#[when("the user browses to `fixtures/cad/geometry-format/scenario-lines.lin` and opens it")]
fn browse_to_scenario_lines_and_open(world: &mut BddWorld) {
    format_tool::browse(world);
    format_tool::open_file(world, format_tool::LIN_FILE);
}

#[when("the user selects BORDER and accepts Load")]
fn select_border_and_accept_load(world: &mut BddWorld) {
    format_tool::choose_row(world, "BORDER");
    format_tool::can_accept(world, true);
    format_tool::click_front(world, "OK");
}

#[then("Select Line Type contains the highlighted BORDER definition")]
fn select_lt_contains_border(world: &mut BddWorld) {
    expect::panel_open(world, &[format_tool::LOAD_TYPES], false);
    expect::panel_open(world, &[format_tool::SELECT_TYPE], true);
    format_tool::row_is_selected(world, "BORDER");
}

#[when("the user accept that selection and later reselect the circle after Undo and Redo")]
fn accept_selection_undo_redo_reselect(world: &mut BddWorld) {
    format_tool::click_front(world, "OK");
    expect::field_value(world, format_tool::LINE_TYPE, "BORDER");
    ops::undo(world);
    expect::field_value(world, format_tool::LINE_TYPE, "Dashed");
    ops::redo(world);
    format_tool::clear(world);
    select(world, Curve::LowerCircle);
}

#[then("the ribbon displays BORDER with Red color and Default weight")]
fn ribbon_displays_border_red_default(world: &mut BddWorld) {
    format_tool::shows(world, ["BORDER", "Red", "Default"]);
}

#[given(
    "the user selects the lower circle and loads and applies BORDER from `fixtures/cad/geometry-format/scenario-lines.lin`"
)]
fn select_lower_circle_load_apply_border(world: &mut BddWorld) {
    select(world, Curve::LowerCircle);
    format_tool::apply_loaded(world, "BORDER");
}

#[given("the just-accepted loaded line type is represented as Other in the ribbon")]
fn loaded_lt_represented_as_other(world: &mut BddWorld) {
    format_tool::drop_list(world, format_tool::LINE_TYPE);
    format_tool::row_is_selected(world, "Other");
    ops::tap_key(world, "Escape");
    format_tool::list_is_open(world, false);
}

#[when("the user reopen the line type menu and choose the current Other entry")]
fn reopen_lt_menu_choose_current_other(world: &mut BddWorld) {
    format_tool::drop_list(world, format_tool::LINE_TYPE);
    format_tool::choose_row(world, "Other");
}

#[then("the menu closes without opening Select Line Type")]
fn menu_closes_no_select_lt(world: &mut BddWorld) {
    format_tool::list_is_open(world, false);
    expect::panel_open(world, &[format_tool::SELECT_TYPE], false);
}
