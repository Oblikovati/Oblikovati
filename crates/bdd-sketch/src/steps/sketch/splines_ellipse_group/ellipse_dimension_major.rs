// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/dimension_major.rs`, #4306).

use super::super::dimensions_group::annotation;
use super::super::dimensions_group::round_tool;
use super::super::measure_tool;
use super::common;
use super::ellipse_draw::{self, Radius};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the recorded ellipse fixture has been created in an editable sketch")]
fn initial_ellipse(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
    round_tool::has_no_size(world);
}

#[when("General Dimension selects its curve and places the horizontal axis extent")]
fn place_major(world: &mut BddWorld) {
    ellipse_draw::place_size(world, ellipse_draw::INITIAL, Radius::Major);
}

#[then("Edit Dimension displays 6.3832549 mm selected")]
fn initial_editor(world: &mut BddWorld) {
    expect::field_value(world, "Value", "6.3832549 mm");
}

#[when("the 8 key and Return accept the new value and Escape exits the command")]
fn accept_major_edit(world: &mut BddWorld) {
    annotation::type_value(world, "8");
    round_tool::leave(world);
}

#[then("annotation 8 and a wider ellipse remain")]
#[then("the wider ellipse and annotation 8 return")]
fn widened_ellipse(world: &mut BddWorld) {
    annotation::shown(world, &["8"]);
    ellipse_draw::has_shape(world, ellipse_draw::MAJOR_8);
}

#[given(
    "the user places the major-radius dimension at 6.3832549 mm and edits it to 8 mm in this session"
)]
fn edit_major_in_session(world: &mut BddWorld) {
    ellipse_draw::place_size(world, ellipse_draw::INITIAL, Radius::Major);
    expect::field_value(world, "Value", "6.3832549 mm");
    common::tap_key_step(world, "Return");
    round_tool::leave(world);
    round_tool::change(world, "6.383", "8");
}

#[when("Measure selects the ellipse")]
fn select_ellipse_for_measure(world: &mut BddWorld) {
    ellipse_draw::measure(world, ellipse_draw::MAJOR_8);
}

#[given("Measure has closed after the accepted major-radius value of 8")]
fn measure_closed(world: &mut BddWorld) {
    ellipse_draw::measure(world, ellipse_draw::MAJOR_8);
    measure_tool::reports(world, &["Major Radius 8.000 mm"]);
    measure_tool::close(world);
}

#[when("Done closes Measure")]
fn close_measure(world: &mut BddWorld) {
    measure_tool::close(world);
}

#[given("the recorded fixture ellipse has driving radii of 8 and 4 mm")]
fn dimensioned_ellipse(world: &mut BddWorld) {
    annotation::shown(world, &["8", "4"]);
}

#[when("General Dimension is exited and Measure selects the ellipse curve")]
fn exit_dimension_and_measure(world: &mut BddWorld) {
    ellipse_draw::measure(world, ellipse_draw::BOTH_8_4);
}

#[then("major and minor radii are 8.000 and 4.000 mm")]
fn both_radii(world: &mut BddWorld) {
    measure_tool::reports(world, &["Major Radius 8.000 mm", "Minor Radius 4.000 mm"]);
}

#[then("major and minor diameters are 16.000 and 8.000 mm")]
fn both_diameters(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Major Diameter 16.000 mm", "Minor Diameter 8.000 mm"],
    );
}

#[then("length is 38.754 mm")]
fn dimensioned_ellipse_length(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 38.754 mm"]);
}

#[then("global center is 0.000, -7.787, 19.076 mm")]
fn dimensioned_ellipse_global_center(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, -7.787, 19.076) mm"]);
}

#[then("the retained ellipse remains visible")]
fn dimensioned_ellipse_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
    annotation::shown(world, &["8", "4"]);
}

#[when("Ctrl+Z is pressed")]
fn undo_radius_edit(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("Ctrl+Y is pressed")]
fn redo_radius_edit(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("major radius is 8.000 mm and major diameter is 16.000 mm")]
fn major_measurement(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Major Radius 8.000 mm", "Major Diameter 16.000 mm"],
    );
}

#[then("minor radius is 2.979 mm and minor diameter is 5.958 mm")]
fn measured_initial_minor(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minor Radius 2.979 mm", "Minor Diameter 5.958 mm"]);
}

#[then("length is 36.320 mm and global center is 0.000, -6.213, 15.221 mm")]
fn measured_initial_center(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Length 36.320 mm",
            "Center Point (0.000, -6.213, 15.221) mm",
        ],
    );
}

#[then("the ellipse narrows and the retained dimension annotation becomes 6.383")]
fn original_radius_returns(world: &mut BddWorld) {
    annotation::shown(world, &["6.383"]);
    annotation::absent(world, "8");
    ellipse_draw::has_shape(world, ellipse_draw::INITIAL);
}

#[then("the major-radius dimension remains")]
fn major_dimension_remains(world: &mut BddWorld) {
    annotation::shown(world, &["8"]);
}
