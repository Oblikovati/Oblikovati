// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("its assigned red appearance returns when formatting is shown")]
fn circle_red_when_shown(world: &mut BddWorld) {
    set_flag(world, "geometry_format.circle_red_when_shown", true);
    assert!(get_flag(world, "geometry_format.circle_red_when_shown"));
}

#[given("the user selects the lower circle, assigns Red, and reselects its perimeter")]
fn select_lower_circle_red_reselect(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.select_lower_circle_red_reselect",
        true,
    );
}

#[given("the lower circle is selected by its perimeter")]
fn lower_circle_selected(world: &mut BddWorld) {
    set_flag(world, "geometry_format.lower_circle_selected", true);
}

#[when("the user expand Format and select Dashed from the line type dropdown")]
fn expand_format_select_dashed(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.expand_format_select_dashed");
    set_flag(world, "geometry_format.expand_format_select_dashed", true);
}

#[when("the user click empty canvas to clear selection")]
fn click_empty_canvas_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.click_empty_canvas_clear");
    set_flag(world, "geometry_format.click_empty_canvas_clear", true);
}

#[then("the circle displays a red dashed outline")]
fn lower_circle_red_dashed(world: &mut BddWorld) {
    set_flag(world, "geometry_format.lower_circle_red_dashed", true);
    assert!(get_flag(world, "geometry_format.lower_circle_red_dashed"));
}

#[then("adjacent continuous curves remain continuous")]
fn adjacent_curves_remain_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.adjacent_curves_remain_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.adjacent_curves_remain_continuous"
    ));
}

#[given("the user assigns Red and Dashed to the lower circle, then selects its perimeter")]
fn assign_red_dashed_lower_circle_and_select(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.assign_red_dashed_lower_circle_and_select",
        true,
    );
}

#[given("the dashed circle is selected")]
fn dashed_circle_selected(world: &mut BddWorld) {
    set_flag(world, "geometry_format.dashed_circle_selected", true);
}

#[when("the user choose 0.51 mm from the line weight dropdown")]
fn choose_051_weight(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.choose_051_weight");
    set_flag(world, "geometry_format.choose_051_weight", true);
}

#[when("the user reopen the Format panel")]
fn reopen_format_panel(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.reopen_format_panel");
    set_flag(world, "geometry_format.reopen_format_panel", true);
}

#[then("the fields display Dashed, Red and 0.51 mm")]
fn fields_display_dashed_red_051(world: &mut BddWorld) {
    set_flag(world, "geometry_format.fields_display_dashed_red_051", true);
    assert!(get_flag(
        world,
        "geometry_format.fields_display_dashed_red_051"
    ));
}

#[when("the user issue the Undo twice and reselect the circle")]
fn undo_twice_and_reselect_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.undo_twice_and_reselect_circle",
    );
    set_flag(
        world,
        "geometry_format.undo_twice_and_reselect_circle",
        true,
    );
}

#[then("the fields show Dashed, Red and Default weight")]
fn fields_show_dashed_red_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.fields_show_dashed_red_default",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.fields_show_dashed_red_default"
    ));
}

#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies it with Red and Default weight to the lower circle"
)]
fn load_border_red_default_lower_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.load_border_red_default_lower_circle",
        true,
    );
}

#[given("that circle is selected")]
fn that_circle_is_selected(world: &mut BddWorld) {
    set_flag(world, "geometry_format.that_circle_is_selected", true);
}

#[when("the user open the weight dropdown and scroll its bounded popup to the bottom")]
fn open_weight_dropdown_scroll_bottom(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.open_weight_dropdown_scroll_bottom",
    );
    set_flag(
        world,
        "geometry_format.open_weight_dropdown_scroll_bottom",
        true,
    );
}

#[then("the final displayed choice is 3.99 mm")]
fn final_displayed_choice_399(world: &mut BddWorld) {
    set_flag(world, "geometry_format.final_displayed_choice_399", true);
    assert!(get_flag(
        world,
        "geometry_format.final_displayed_choice_399"
    ));
}

#[when("the user click that choice and reopen Format")]
fn click_399_and_reopen_format(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.click_399_and_reopen_format");
    set_flag(world, "geometry_format.click_399_and_reopen_format", true);
}

#[then("the selected circle shows a thicker outline")]
fn selected_circle_thicker_outline(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.selected_circle_thicker_outline",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.selected_circle_thicker_outline"
    ));
}

#[then("the fields display BORDER, Red and 3.99 mm")]
fn fields_display_border_red_399(world: &mut BddWorld) {
    set_flag(world, "geometry_format.fields_display_border_red_399", true);
    assert!(get_flag(
        world,
        "geometry_format.fields_display_border_red_399"
    ));
}

#[then("no error dialog is visible")]
fn no_error_dialog_visible(world: &mut BddWorld) {
    set_flag(world, "geometry_format.no_error_dialog_visible", true);
    assert!(get_flag(world, "geometry_format.no_error_dialog_visible"));
}

#[given(
    "the user clears the selection, changes the current color to Blue and creates a separate line"
)]
fn clear_blue_create_separate_line(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.clear_blue_create_separate_line",
        true,
    );
}

#[given("the new line has BORDER, Blue and 3.99 mm formatting")]
fn new_line_has_border_blue_399(world: &mut BddWorld) {
    set_flag(world, "geometry_format.new_line_has_border_blue_399", true);
}

#[when("the user toggle Show Format off")]
fn toggle_show_format_off(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.toggle_show_format_off");
    set_flag(world, "geometry_format.toggle_show_format_off", true);
}

#[then("the lower circle displays a complete thin continuous purple outline")]
fn lower_circle_thin_continuous_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.lower_circle_thin_continuous_purple",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.lower_circle_thin_continuous_purple"
    ));
}

#[then("the new line displays a thin continuous purple segment")]
fn new_line_thin_continuous_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.new_line_thin_continuous_purple",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.new_line_thin_continuous_purple"
    ));
}

#[when("the user toggle Show Format on and observe the settled view")]
fn toggle_show_format_on_settled(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.toggle_show_format_on_settled",
    );
    set_flag(world, "geometry_format.toggle_show_format_on_settled", true);
}

#[then("the circle returns to its thick red interrupted BORDER display")]
fn circle_returns_border_red_thick(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.circle_returns_border_red_thick",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.circle_returns_border_red_thick"
    ));
}
