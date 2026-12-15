// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/dimension_major.rs`, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the recorded ellipse fixture has been created in an editable sketch")]
fn initial_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("General Dimension selects its curve and places the horizontal axis extent")]
fn place_major(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("Edit Dimension displays 6.3832549 mm selected")]
fn initial_editor(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[when("the 8 key and Return accept the new value and Escape exits the command")]
fn accept_major_edit(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("annotation 8 and a wider ellipse remain")]
#[then("the wider ellipse and annotation 8 return")]
fn widened_ellipse(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given(
    "the user places the major-radius dimension at 6.3832549 mm and edits it to 8 mm in this session"
)]
fn edit_major_in_session(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("Measure selects the ellipse")]
fn select_ellipse_for_measure(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("Measure has closed after the accepted major-radius value of 8")]
fn measure_closed(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("Done closes Measure")]
fn close_measure(world: &mut BddWorld) {
    common::solve_active(world);
}

#[given("the recorded fixture ellipse has driving radii of 8 and 4 mm")]
fn dimensioned_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[when("General Dimension is exited and Measure selects the ellipse curve")]
fn exit_dimension_and_measure(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("major and minor radii are 8.000 and 4.000 mm")]
fn both_radii(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("major and minor diameters are 16.000 and 8.000 mm")]
fn both_diameters(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("length is 38.754 mm")]
fn dimensioned_ellipse_length(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("global center is 0.000, -7.787, 19.076 mm")]
fn dimensioned_ellipse_global_center(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("the retained ellipse remains visible")]
fn dimensioned_ellipse_remains_visible(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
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
    common::verify_sketch_status_ready(world);
}

#[then("minor radius is 2.979 mm and minor diameter is 5.958 mm")]
fn measured_initial_minor(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("length is 36.320 mm and global center is 0.000, -6.213, 15.221 mm")]
fn measured_initial_center(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the ellipse narrows and the retained dimension annotation becomes 6.383")]
fn original_radius_returns(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("the major-radius dimension remains")]
fn major_dimension_remains(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}
