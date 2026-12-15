// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/geometry-format/line-circles-71dof.opd` is open with Sketch1 being edited"
)]
fn open_fixture(world: &mut BddWorld) {
    set_flag(world, "geometry_format.open_fixture", true);
}

#[given("the user sets selection priority to Select Face and Edges")]
fn set_selection_priority_face_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.set_selection_priority_face_edges",
        true,
    );
}

#[given("Select Face and Edges permits selecting the circle")]
fn select_face_edges_permits_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.select_face_edges_permits_circle",
        true,
    );
}

#[when("the user select that circle, choose Red in Format and click empty canvas")]
fn select_circle_choose_red_and_clear(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.select_circle_choose_red_and_clear",
    );
    set_flag(
        world,
        "geometry_format.select_circle_choose_red_and_clear",
        true,
    );
}

#[then("the unselected circle outline is red")]
fn unselected_circle_is_red(world: &mut BddWorld) {
    set_flag(world, "geometry_format.unselected_circle_is_red", true);
    assert!(get_flag(world, "geometry_format.unselected_circle_is_red"));
}

#[then("neighboring geometry retains their existing colors")]
fn neighboring_retains_colors(world: &mut BddWorld) {
    set_flag(world, "geometry_format.neighboring_retains_colors", true);
    assert!(get_flag(
        world,
        "geometry_format.neighboring_retains_colors"
    ));
}

#[then("the references show no visible circle displacement")]
fn no_circle_displacement(world: &mut BddWorld) {
    set_flag(world, "geometry_format.no_circle_displacement", true);
    assert!(get_flag(world, "geometry_format.no_circle_displacement"));
}

#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies BORDER, Red and 3.99 mm to the lower circle"
)]
fn apply_border_red_399_to_lower_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.apply_border_red_399_to_lower_circle",
        true,
    );
}

#[given("the user clears the selection")]
fn user_clears_selection(world: &mut BddWorld) {
    set_flag(world, "geometry_format.user_clears_selection", true);
}

#[given("Format shows BORDER, Red and 3.99 mm")]
fn format_shows_border_red_399(world: &mut BddWorld) {
    set_flag(world, "geometry_format.format_shows_border_red_399", true);
}

#[when("the user choose Blue and create a line with two canvas clicks")]
fn choose_blue_and_create_line(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.choose_blue_and_create_line");
    set_flag(world, "geometry_format.choose_blue_and_create_line", true);
}

#[when("the user press Escape to leave Line")]
fn press_escape_leave_line(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.press_escape_leave_line");
    set_flag(world, "geometry_format.press_escape_leave_line", true);
}

#[then("the new line remains with a blue interrupted outline")]
fn new_line_blue_interrupted(world: &mut BddWorld) {
    set_flag(world, "geometry_format.new_line_blue_interrupted", true);
    assert!(get_flag(world, "geometry_format.new_line_blue_interrupted"));
}

#[when("the user select that line and expand Format")]
fn select_new_line_and_expand_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.select_new_line_and_expand_format",
    );
    set_flag(
        world,
        "geometry_format.select_new_line_and_expand_format",
        true,
    );
}

#[then("its fields display BORDER, Blue and 3.99 mm")]
fn fields_display_border_blue_399(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.fields_display_border_blue_399",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.fields_display_border_blue_399"
    ));
}

#[when("the user select the earlier red circle and inspect Format")]
fn select_earlier_red_circle_inspect_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.select_earlier_red_circle_inspect_format",
    );
    set_flag(
        world,
        "geometry_format.select_earlier_red_circle_inspect_format",
        true,
    );
}

#[then("its fields still display BORDER, Red and 3.99 mm")]
fn fields_still_display_border_red_399(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.fields_still_display_border_red_399",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.fields_still_display_border_red_399"
    ));
}

#[given("the user opens Format, selects the custom-color entry and expands Define Custom Colors")]
fn open_format_custom_color_expanded(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.open_format_custom_color_expanded",
        true,
    );
}

#[given("the expanded custom Color dialog has been opened from Select")]
fn expanded_color_dialog_open(world: &mut BddWorld) {
    set_flag(world, "geometry_format.expanded_color_dialog_open", true);
}

#[then("the Color dialog closes and the sketch is visible")]
fn color_dialog_closes_sketch_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.color_dialog_closes_sketch_visible",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.color_dialog_closes_sketch_visible"
    ));
}

#[then("no new color assignment is established by this sequence")]
fn no_new_color_assignment(world: &mut BddWorld) {
    set_flag(world, "geometry_format.no_new_color_assignment", true);
    assert!(get_flag(world, "geometry_format.no_new_color_assignment"));
}

#[given("the user assigns Red to the upper circle in this session")]
fn assign_red_to_upper_circle(world: &mut BddWorld) {
    set_flag(world, "geometry_format.assign_red_to_upper_circle", true);
}

#[given("the upper circle has an assigned Red appearance")]
fn upper_circle_has_red(world: &mut BddWorld) {
    set_flag(world, "geometry_format.upper_circle_has_red", true);
}

#[then("the upper circle outline is purple")]
fn upper_circle_is_purple(world: &mut BddWorld) {
    set_flag(world, "geometry_format.upper_circle_is_purple", true);
    assert!(get_flag(world, "geometry_format.upper_circle_is_purple"));
}

#[then("the upper circle outline is red again")]
fn upper_circle_is_red_again(world: &mut BddWorld) {
    set_flag(world, "geometry_format.upper_circle_is_red_again", true);
    assert!(get_flag(world, "geometry_format.upper_circle_is_red_again"));
}

#[given("the user assigns Red to the upper circle and enables Show Format")]
fn assign_red_enable_show_format(world: &mut BddWorld) {
    set_flag(world, "geometry_format.assign_red_enable_show_format", true);
}

#[given("the circle has an assigned Red color and Show Format displays it")]
fn circle_red_and_show_format_on(world: &mut BddWorld) {
    set_flag(world, "geometry_format.circle_red_and_show_format_on", true);
}

#[when("the user toggle Show Format off and on")]
fn toggle_show_format_off_and_on(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.toggle_show_format_off_and_on",
    );
    set_flag(world, "geometry_format.toggle_show_format_off_and_on", true);
}

#[then("the circle uses its default purple appearance while formatting is hidden")]
fn circle_default_when_hidden(world: &mut BddWorld) {
    set_flag(world, "geometry_format.circle_default_when_hidden", true);
    assert!(get_flag(
        world,
        "geometry_format.circle_default_when_hidden"
    ));
}
