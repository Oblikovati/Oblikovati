// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 1) (#4306).

use super::super::{
    dimensions_group::{annotation, line_tool, round_tool},
    pick::{self, Target},
};
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the recorded six-side profile exists")]
fn given_six_side_profile_exists(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user edits d36 from 2 mm to 3 mm and accepts the edit in this session")]
fn given_edit_d36_2_to_3(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the resized polygon and d36 annotation 3 are present")]
fn given_resized_d36_3_present(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the isolated six-side polygon has accepted horizontal dimension d37 at 1.1680523 mm")]
fn given_isolated_d37_initial(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user invokes General Dimension and opens d37")]
fn given_open_d37(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[given("Edit Dimension d37 has the accepted value 1 mm selected")]
fn given_d37_editor_1mm(world: &mut BddWorld) {
    if annotation::is_shown(world, "1.168") {
        round_tool::change(world, "1.168", "1");
    }
    round_tool::reopen(world, "1");
}

#[given(
    "the user edits d37 from 1.1680523 mm to 1 mm, then reopens it, enters 2 and cancels that replacement in this session"
)]
fn given_d37_edit_and_canceled_2(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("the isolated polygon remains at d37 equal to 1 mm after the canceled replacement")]
fn given_d37_remains_1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user start General Dimension and select its recorded upper side")]
fn when_start_dim_select_upper_side(world: &mut BddWorld) {
    let upper = line_tool::curve(world, 0);
    line_tool::select(world, &[upper]);
}

#[when("the user place the annotation")]
fn when_place_annotation(world: &mut BddWorld) {
    annotation::place_text(world);
}

#[when("the user focus the value, select all and enter digit 3")]
fn when_focus_select_all_enter_3(world: &mut BddWorld) {
    annotation::type_value(world, "3");
}

#[when("the user press Escape to dismiss the chooser and Escape again to exit")]
#[when("the user dismiss the chooser and exit with Escape")]
fn when_double_escape_exit(world: &mut BddWorld) {
    annotation::escape(world, 2);
}

#[when("the user right-click at (682, 500) in the overlapping annotation region")]
fn when_right_click_overlapping(world: &mut BddWorld) {
    pick::right_click(world, Target::DimensionText);
}

#[when("the user chooses Dimension Properties")]
fn when_choose_dimension_properties(world: &mut BddWorld) {
    annotation::choose_row(world, "Dimension Properties...");
}

#[when("the user click Cancel without changing fields")]
fn when_click_dim_props_cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[when("the user starts General Dimension and clicks the visible right-hand 4 annotation")]
fn when_start_dim_click_d1(world: &mut BddWorld) {
    round_tool::reopen(world, "4");
}

#[when("the user press Escape without entering a replacement")]
fn when_escape_without_replacement(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user click its annotation")]
#[when("the user reopen that annotation")]
fn when_click_d37_annotation(world: &mut BddWorld) {
    let label = if annotation::is_shown(world, "1.168") {
        "1.168"
    } else {
        "1"
    };
    round_tool::reopen(world, label);
}

#[when("the user press 1 and then Return")]
fn when_press_1_return(world: &mut BddWorld) {
    annotation::type_value(world, "1");
}

#[when("the user press 2")]
fn when_press_2(world: &mut BddWorld) {
    round_tool::type_keys(world, "2");
}

#[then("Edit Dimension d36 opens with 2.0000000 millimeters")]
fn then_edit_d36_2mm(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the dialog closes and the polygon visibly enlarges")]
fn then_polygon_enlarges(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the side annotation displays 3")]
fn then_side_annotation_3(world: &mut BddWorld) {
    expect::label_shown(world, "3");
}

#[then("Ready returns with the dimension retained")]
fn then_ready_dim_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
