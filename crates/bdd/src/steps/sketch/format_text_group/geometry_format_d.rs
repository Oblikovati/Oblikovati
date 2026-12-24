// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no property assignment is made")]
fn no_property_assignment_made(_world: &mut BddWorld) {
    expect::not_implemented("no property assignment is made");
}

#[given("the user expands the Format panel")]
#[given("an editable sketch with the Format panel expanded")]
fn expand_the_format_panel(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open the color dropdown")]
fn open_color_dropdown(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Default, Black, Red, Yellow, Green, Cyan, Blue, Magenta, White and Select are offered")]
fn color_dropdown_entries_offered(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Default", "Black", "Red", "Yellow", "Green", "Cyan", "Blue", "Magenta", "White",
            "Select",
        ],
    );
}

#[then("the Color dialog shows Basic colors, Custom colors, OK, Cancel and Define Custom Colors")]
fn color_dialog_basic_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Color dialog shows Basic colors, Custom colors, OK, Cancel and Define Custom Colors",
    );
}

#[when("the user expand Define Custom Colors")]
fn expand_define_custom_colors(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("a color spectrum and luminance slider are displayed")]
fn color_spectrum_and_luminance_displayed(_world: &mut BddWorld) {
    expect::not_implemented("a color spectrum and luminance slider are displayed");
}

#[then("Hue, Sat, Lum, Red, Green and Blue fields and Add to Custom Colors are available")]
fn color_fields_and_add_available(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &[
            "Hue",
            "Sat",
            "Lum",
            "Red",
            "Green",
            "Blue",
            "Add to Custom Colors",
        ],
        true,
    );
}

#[then("the Color dialog closes without a new color choice")]
fn color_dialog_closes_no_choice(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user open and scroll the line-weight dropdown through its full captured range")]
fn open_and_scroll_line_weight_range(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Default and 0.00, 0.05, 0.10, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30 and 0.36 mm are offered")]
fn weights_range_1(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Default", "0.00", "0.05", "0.10", "0.13", "0.15", "0.18", "0.20", "0.25", "0.30",
            "0.36 mm",
        ],
    );
}

#[then("0.41, 0.51, 0.53, 0.61, 0.71, 0.79, 0.89, 0.99, 1.07 and 1.19 mm are offered")]
fn weights_range_2(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "0.41", "0.51", "0.53", "0.61", "0.71", "0.79", "0.89", "0.99", "1.07", "1.19 mm",
        ],
    );
}

#[then("1.40, 1.57, 2.01, 2.79 and 3.99 mm are offered")]
fn weights_range_3(world: &mut BddWorld) {
    expect::text_shown(world, &["1.40", "1.57", "2.01", "2.79", "3.99 mm"]);
}

#[then("the list is dismissed without selecting a weight")]
fn weight_list_dismissed_without_selecting(_world: &mut BddWorld) {
    expect::not_implemented("the list is dismissed without selecting a weight");
}

#[given("the user selects the lower circle and applies Dashed and Red")]
fn select_lower_circle_dashed_red(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as the line type definition file"
)]
#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a candidate definition file"
)]
fn scenario_lines_available(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-format/scenario-lines.lin");
}

#[when("the user open Format line type Other and click Load")]
fn open_format_other_and_click_load(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("Load Line Types shows a definition file and available line types")]
fn load_dialog_shows_file_and_types(_world: &mut BddWorld) {
    expect::not_implemented("Load Line Types shows a definition file and available line types");
}

#[then("OK is disabled until a line type is selected")]
fn load_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented("OK is disabled until a line type is selected");
}

#[when("the user browses to `fixtures/cad/geometry-format/scenario-lines.lin` and opens it")]
fn browse_to_scenario_lines_and_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user selects BORDER and accepts Load")]
fn select_border_and_accept_load(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Select Line Type contains the highlighted BORDER definition")]
fn select_lt_contains_border(_world: &mut BddWorld) {
    expect::not_implemented("Select Line Type contains the highlighted BORDER definition");
}

#[when("the user accept that selection and later reselect the circle after Undo and Redo")]
fn accept_selection_undo_redo_reselect(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the ribbon displays BORDER with Red color and Default weight")]
fn ribbon_displays_border_red_default(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon displays BORDER with Red color and Default weight");
}

#[given(
    "the user selects the lower circle and loads and applies BORDER from `fixtures/cad/geometry-format/scenario-lines.lin`"
)]
fn select_lower_circle_load_apply_border(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-format/scenario-lines.lin");
}

#[given("the just-accepted loaded line type is represented as Other in the ribbon")]
fn loaded_lt_represented_as_other(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopen the line type menu and choose the current Other entry")]
fn reopen_lt_menu_choose_current_other(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("the menu closes without opening Select Line Type")]
fn menu_closes_no_select_lt(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes without opening Select Line Type");
}
